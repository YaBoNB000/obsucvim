# Stage 3：V15 Execution Kernel Families — 架构设计

> 状态：**设计完成、原型未验证**（本文件是设计与评审材料，不含任何
> Family A/B 的实测性能或正确性结论；所有性能表述均为待证伪假设）。
> 基线提交：`099719530f2cdcbab412a10f1e694e2139443aaa`。
> 范围：`--preset v15` 产品线执行内核。legacy 预设
> （low/medium/high/vm/max）不在本阶段范围，保持现状。

## 0. 术语与内核边界

- **K0**：现有 v15 执行内核（本文件 §1 盘点对象），是正确性与性能的
  对照基线，也是两个 Family 的回滚目标。
- **Kernel（内核）**：生成产物内 per-prototype 的执行机制——运行时
  取指/解码、dispatch、handler 执行、控制转移、帧/寄存器状态处理。
- **Runtime services（运行时服务）**：proto 线格式解码（load-time）、
  字符串密封解码与缓存策略、宿主 API 绑定（`resolve_call`/`callcap`）、
  guard/canary 与完整性检查。服务由各 Family 共享；共享服务不构成
  「包装」——只有把**执行步进**委托给另一 Family 作为常规路径才算
  包装（文档化的 per-prototype 回退除外，且回退必须显式、可测试、
  永不静默出错，见 §6.2）。
- **Family A**：优化型解释内核——保留 K0 的执行组织（trampoline +
  chunk 步进 + 逐指令 dispatch），消除其结构性开销。
- **Family B**：块编译线程化内核——执行单位是基本块，控制流在
  load-time 编译为闭包图，无中央 dispatch 循环。与 A 的结构性差异
  见 §5 对照表。

## 1. 现有内核 K0 盘点（source review）

### 1.1 编译期（Rust 生成器）

```
Luau AST
  └─ compiler.rs: 每 proto 发射 Instr{op,a,b,c,d}（isa.rs:239；44 个
     opcode，isa.rs:3-48；操作数角色唯一真源 OpMeta，isa.rs:969-，
     Stage 1/1.1 约束继续有效）
  └─ leaders 计算（compiler.rs:728-766，1-based 分支目标+fallthrough）
     → 基本块边界；fuse.rs 超指令融合（纯数据搬运相邻对白名单，
     确定性、零 rng；跳入禁忌 (i+2)∉leaders；目标经映射重写）
  └─ 编码：per-build wire opcode 置换；操作数按 SA/SB/SC/SD 四 lane
     掩码流 + W 分离存储；常量池（密封字符串 strseal 逐字面量
     (seed,step)；池身份 (cipher,seed,step) 三元组，P0-A 修复）
  └─ 序列化：per-proto 乱序 sections + per-proto tag 布局
     （proto_layout.rs）；--ccpd（v15 默认开）时 code section 由
     CCPD 目录 + 每基本块 4 份边上下文 payload 变体取代规范流
     （ccpd.rs / runtime_mask.rs 的 CFG EdgeId）
```

### 1.2 装载期（生成产物内）

section 解码器由已验证的状态机 IR 生成（state_machine.rs），解码出
EP（executable proto）记录：块表 `bs/bl/bo/bm`、密钥流、字符串池
`S`、upvalue 描述 `us`、形参数 `np`、`dispatchS`、常量→proto
链接 `km`（template.rs:3158 一带），并做完整性校验和。

### 1.3 运行期执行模型

```
makefn(pf, V, upsf, S) → 宿主闭包（捕获解码后的 upvalue 来源）
  调用 VM 闭包 → 进入 run（每次 VM 调用 = 一次宿主递归调用）

run = trampoline:  while true do
    E.callx ~= nil → XE1..XE4 之一（调用执行器）
    否则           → XC1..XC4 轮转（ti % 4，chunk 执行器）
    E.pn 递增 + 完整性计数（pn/pd/pg/md）+ 每 128 轮 CLK 计时抽查
    E.done 置位 → 清理帧窗口，return U(outputs...)
  end
```

- chunk 执行器每轮执行有界步数链（`CHAIN_BUDGET = 16`，
  template.rs:2224 一带）后返回 trampoline。
- chunk 内步进：从 lane 流取指、解掩码、解析 wire opcode →
  handler。legacy 路径用 per-build 随机比较 dispatch 树
  （dispatch_tree.rs，未命中走有界 fail-closed 回退）；v15 路径把
  handler 体分解为 micro-op 配方、分布到随机 shard，经
  `micro_variant_dispatch` 路由（template.rs:2431-）——handler 语义
  存在**第二层解释**。
- handler 签名 `(E, a, b, c, d)`，源码在 `handlers/*.rs`。
- 寄存器文件：`V[S[logical]]` 双层索引（per-frame 槽位置换 `S` +
  溢出表 `O`）；状态集中在单表 `E`（`rb/cs` 帧基址与步长、
  `ww/w0..w3` 窗口、`bq/bch`、`sc` 字符串缓存、`vd`、`callx`、
  `done` 等字符串键字段）。
- 调用：handler 把参数 marshaling 进新表，经
  `resolve_call`/`callcap` 处理普通函数/元方法/self；多返回值走
  `(out, nout)` 表 + `lastbase/lastn` 侧通道，vararg 走
  `vargs/vargc` 帧字段（handlers/call.rs、ret.rs）。
- 字符串：`LoadStr` 按 `(seed, step)` 密钥流解码密封密文；
  per-frame 缓存按**池索引**键存取，operand 高位带 cached
  （0x8000）/clear-after-use（0x4000）标志（handlers/loadstr.rs）。
- 错误：宿主 Luau 错误直接穿透 chunk/trampoline（VM 层无 catch；
  用户 `pcall` 是普通宿主调用）。GC：宿主 GC，状态均为普通表，
  无显式安全点（chunk 边界即天然让出点）。协程：依赖宿主递归
  语义（语料 `coroutine` 覆盖）。

### 1.4 K0 成本假设（结构证据，**未实测归因**）

| # | 假设 | 结构依据 | 原型阶段验证方法 |
|---|---|---|---|
| H1 | trampoline 往返 + chunk 调用开销被 16 步链摊薄但仍可观 | §1.3 循环结构 | 消融：调 CHAIN_BUDGET / 直通计数对照 |
| H2 | 逐步取指 = 4 lane 读 + 解掩码算术 + wire→handler 解析 | §1.3 步进路径 | A1 预解码消融 |
| H3 | handler 体的 micro 解释（第二层 dispatch）放大单步成本 | template.rs micro shard 系统 | A2 baked handler 消融 |
| H4 | `V[S[i]]` 双层索引 + `E` 字符串键访问构成热路径税 | handlers 全系 | A3 物理槽消融 |
| H5 | 调用 marshalling 的逐调用表分配与槽搬运是 call-dense 热点 | handlers/call.rs | 基线对照 + B 可选直连调用实验 |
| H6 | 表操作经槽映射寄存器 + 通用 handler 是 big-table 热点 | handlers/gettab/settab | 基线对照 + A2 消融 |

K0 系统级基线（本轮实测，HEAD `0997195`，含全部混淆运行时开销，
**非** dispatch 隔离测量）：v15 相对 stock Luau 减速 14.6×–24.7×
（轻载），`functions` 188×、`stress_bigtable` ~2000× 为异常热点；
详见 decision-record §2。H1–H6 的归因必须在原型阶段以消融实验证明
或证伪，不得直接引用为结论。

## 2. Family A：优化型解释内核（Optimized Interpreter Kernel）

### 2.1 架构概览

保留 K0 的全部组织与线格式，只替换「逐步取指与 handler 到达方式」：

```
装载期（EP 构建后，每 proto 一次）:
  canonical 指令流 ──预解码──► D[i] = {h=handler函数, a,b,c,d(已折叠)}
  （CCPD 开启时按 (block, edge) 首次进入惰性解码并缓存，见 §2.4）
运行期:
  trampoline（不变，含完整性/计时检查）
    └─ chunk 执行器步进: local ins = D[pc]; ins.h(E, ins) 风格直达
       hot op → baked handler 体（与 chunk 同函数内联生成）
       cold op → K0 micro/handler 路由（同一 chunk 步内）
```

模块边界：新增生成器模块 `kernel_a.rs`（预解码发射 + baked
handler 发射）；`handlers/*.rs` 仍是**唯一语义源**，baked 与 micro
两条路径都由同一 body 模板生成；`compiler.rs`/`isa.rs`/线格式零
改动。

### 2.2 指令生命周期

编译器输出、线格式、装载解码与 K0 完全一致（§1.1–1.2）。差异始于
EP 构建之后：A 为每个 proto 物化解码记录数组 `D`（见 §2.3），
运行期 chunk 步进直接消费 `D`，不再做 lane 解掩码与 dispatch
树比较。super-insn 融合记录在预解码时展开为其规范语义（融合是
存储层优化，A 的 `D` 以融合后记录为单位、handler 即融合 handler，
与 K0 语义一致；不得在 A 内二次融合）。

### 2.3 状态模型

- `D[i] = {h, a, b, c, d}`：`h` 为装载时解析定的 handler 函数；
  寄存器类 operand 在预解码时按 OpMeta 角色折叠为物理槽号
  （仅 `RegRead/RegWrite/RegRange/RegBase` 类 lane 可折叠；
  `CallBase` 等 frame-base 间接寻址**不可**折叠，遵循 Stage 1.1
  定案：直接寄存器与 frame-base 间接索引不可合并；`CallM` 的 c
  与 `CallE` 的 c 语义不同、绝不共用）。
- `E`、`V`、帧窗口、多返回值侧通道与 K0 相同（`S` 仅保留给未
  折叠的溢出槽 `O` 记录）。
- 所有权：`D` 归 proto（EP 记录持有），帧间共享只读；`E/V` 仍
  per-invocation。

### 2.4 控制流模型

与 K0 一致：pc 为整数，跳转 handler 改写 pc；trampoline 负责
chunk 轮转、调用执行器与终止。CCPD 惰性预解码：块首次按某
EdgeId 进入时，用该边上下文解码出 canonical 记录并缓存到
`EP` 的块槽（解码结果与边无关——边只影响存储编码），内存上界 =
指令总数一份；超过可配置上限的 proto 整 proto 回退 K0 步进
（显式标记，见 §2.5）。

### 2.5 慢路径策略

- 指令级：cold op（Call 家族、Closure、Canary、>64B 字符串解码
  等）走 K0 既有 micro/handler 路由——慢路径就是 K0 路径本身，
  无语义分叉点。
- proto 级：预解码超限或含 A 不支持构造的 proto 整 proto 用 K0
  步进执行；kernel 标签 per-proto 记录，spike 构建提供计数钩子
  供测试断言「回退发生且结果正确」。
- fast/slow 语义一致性：两条路径同源生成（§2.1）；原型阶段用
  「同 proto 双路径差分」测试强制验证（prototype-plan §3）。

### 2.6 正确性策略

与 K0 做 per-workload 差分（stdout+stderr+退出码，见
prototype-plan §3）；P0-A/P0-B 固定种子回归为硬门禁；baked
handler 与 micro handler 的同源性由生成期结构保证 + 双路径
差分测试兜底。

### 2.7 性能假设（待证伪）

- 预期消除 H2（逐步解码+dispatch）、H3 的 hot 部分（baked
  内联）、H4 的大部分（物理槽直访）。
- **不**预期消除 H1（trampoline 为产品完整性需求，刻意保留）、
  H5（调用 marshalling 不变）。
- 可证伪预测：指令/分支密集型收益最大；call-dense（`functions`
  基线 188×）改善有限——若实测 call-dense 大幅改善而指令密集
  无改善，则 H2/H3 假设被证伪，须重新归因。

### 2.8 体积与资源影响

- 产物：预解码在装载期发生，产物字节码不变；baked handler 使
  chunk 执行器源码变大（hot 集越大越显著）——按 §6.4 仅作诊断
  记录，`print(6)` 200KB 门禁不变。
- 运行时内存：每 proto 一份 `D` 数组（约 5 字段/指令的表）；
  CCPD 惰性解码同上界。`functions` 基线 RSS ~50MB 提示需监控
  预解码的内存增量。

### 2.9 平台约束

纯生成 Luau 源码层改动，无宿主/编译器新依赖；Luau 200 寄存器
（local）上限对 baked chunk 的局部变量预算有约束，沿用 v15.rs
叶函数分段 `do...end` 的既有经验控制单函数体量。

### 2.10 风险清单

- R-A1：baked 与 micro 双路径语义漂移（同源生成 + 双路径差分
  缓解）。
- R-A2：预解码内存膨胀（上限 + per-proto 回退缓解）。
- R-A3：CCPD 惰性解码缓存键错误导致边上下文串话（解码结果
  canonical 化 + P0-A 式池隔离断言缓解；字符串池仍走
  (cipher,seed,step) 身份，A 不改动）。
- R-A4：hot 集选择错误导致体积涨而性能无收益（hot 集由原型
  阶段实测数据定版，不预设）。

### 2.11 回滚方案

`--kernel a` 为实验开关，默认 `k0`；关闭即逐字节回到 K0 发射
路径（生成期分支，不影响已生成产物语义）。删除 A 发射模块即
完全回滚，无线格式迁移。

### 2.12 Family A 必答（任务书 §4.A）

1. 主要成本：H1–H6（§1.4，结构证据 + 待消融验证）。
2. fast path：§2.7 所列 hot 集（原型阶段以实测收敛）；cold 回
   K0 路由（§2.5）。
3. handler 访问状态：经 `E` 与折叠后物理槽直访 `V`（§2.3）。
4. 避免语义分叉：单语义源生成 + 双路径差分（§2.5–2.6）。
5. 代码膨胀控制：hot 集数据驱动、chunk 体量沿用叶分段经验、
   预解码内存上限（§2.8–2.9）。

## 3. Family B：块编译线程化内核（Block-Compiled Threaded Kernel）

### 3.1 架构概览

执行单位是**基本块**。装载期在 EP 解码之后，把每个 proto 的
canonical 块流编译为一组 Luau 闭包 `blk(F)`；运行期控制转移是
闭包间的尾调用（tail call），**没有中央取指/dispatch 循环**：

```
装载期: EP(canonical blocks, leaders 已知)
  └─ 块编译器: 每块 → 闭包 blk_j(F)；块内指令 baked 为直通代码
     （operand 预解析：物理槽、常量引用、跳转目标=闭包引用）
运行期: makefn → 宿主闭包; 调用时建帧 F, return entry_blk(F)
  块尾控制转移:
    fallthrough/跳转  → return next_blk(F)          （尾调用）
    条件分支          → return (c and blkT or blkF)(F)
    调用（块在调用点切分）→ 先存续延 F.ret={blk=resume, ...}
                            再进入被调用方入口
    Return            → 有 F.ret 则 return F.ret.blk(Fcaller)
                        否则置 F.done 并返回宿主调用点
```

模块边界：新增生成器模块 `kernel_b.rs`（块编译器 + 帧/续延
发射）；复用 EP 解码、字符串与宿主服务、handler body 模板
（语义源共享，组织不同）。trampoline 在 B 中不存在；K0 的
完整性/计时检查改以「每 N 次块转移在帧计数器上抽查」的等价
钩子重新落户（§3.4），guard 语义不得静默丢失。

### 3.2 指令生命周期

编译器输出与线格式与 K0/A 完全一致；CCPD 在 B 中仍是**存储**
编码：块编译器消费的是边上下文解码后的 canonical 块记录，
执行组织与存储编码正交。super-insn 融合记录作为块内直通代码
的原子单元发射（融合对不跨块，leaders 规则已保证）。块内不再
有逐指令 dispatch；块边界即唯一的控制转移点，也是调试钩子与
完整性抽查的唯一插入点。

### 3.3 状态模型

显式帧对象（per-invocation 独占，块间传递）:

```lua
F = {
  V  = <物理槽寄存器数组>,        -- 槽号在块编译期解析
  U  = <upvalue cells>,            -- 与 K0 makefn 捕获一致
  va = <vararg pack>, nv = <vararg 计数>,
  ret = <续延 {blk, dstbase, nres} 或 nil>,
  sc = <字符串缓存>,               -- 键=池索引；池身份三元组不变
  ep = <EP 引用>,                  -- 常量/字符串池、块图
  steps = <块转移计数>,            -- 完整性/计时抽查用
  done = nil, out = nil,           -- 终止与结果
}
```

所有权规则（B 的核心纪律）：**任何在调用后仍需存活的状态必须
在 `F` 中**；块闭包不得把帧状态藏在宿主栈/local 里跨越调用点。
PC 的表示 = 「当前块闭包」本身，无整数 pc（块内为直通代码）。

### 3.4 控制流模型

- 跳转/循环：尾调用转移；Luau  proper tail call 保证宿主栈不
  随块转移增长。分支目标在块编译期解析为闭包引用，运行时无
  目标算术（Jmp/Jf/Jt 的 b operand 在编译期消费）。
- 调用/返回：§3.1 的续延机制；调用点即块切分点。VM→VM 调用经
  宿主闭包 ABI 进入被调用方（与 A/K0 proto 可互调用：参数/结果
  以普通值跨界，帧私有）。可选扩展（非核心主张）：B→B 已知
  proto 直连调用跳过参数表 marshalling，原型阶段单独评估。
- 错误：宿主错误沿尾调用链穿透——帧状态在堆上（`F`），无宿主
  栈状态需清理，与 K0「VM 层无 catch」语义一致；`pcall` 等由
  宿主调用路径承担，与 K0 相同。
- yield：协程 yield 发生在宿主调用内时宿主栈展开到协程边界；
  因续延已在调用前存入 `F`，恢复入口（makefn 级别检查
  `F.state == "suspended"` 后跳回 `F.resume` 块）可重入。
  元方法回调重入 VM 闭包时经 makefn 建新帧（与 K0 一致）。
  这是 B 的头号语义风险（§3.10 R-B1），须有专项测试
  （语料 `coroutine` + yield 穿越 VM 调用链的定向用例）。
- 完整性：块转移计数 `F.steps` 每 N 次触发与 K0 trampoline
  等价的进度/计时检查（N 为可测参数）；不得以性能为由删除。

### 3.5 慢路径策略

- proto 级回退：块编译失败或命中不支持模式（见下）的 proto
  整体由 A/K0 解释执行，宿主闭包 ABI 使回退在调用边界不可见；
  回退显式（kernel 标签 per-proto），spike 构建提供计数钩子。
- 预期需要回退/特殊处理的模式（原型阶段逐项确认，不得静默）：
  块闭包捕获导致单函数 local 数逼近 Luau 200 上限的大块
  （沿用 v15.rs 叶分段经验把块编译为分段闭包）；Canary 等
  guard 专用 op 先期走 K0 handler 路由（经服务调用，不是
  执行委托的常规路径——仅限单个 guard op 且须在原型报告中
  列明）；其余 44 op 目标全部块内支持。
- 动态行为（元方法、动态调用窗口 CallM 的运行时参数窗）：
  块内 baked 代码调用与 K0 相同的 `resolve_call`/`callcap`
  服务，语义不分叉。

### 3.6 正确性策略

与 K0 差分（prototype-plan §3 全矩阵）；额外 B 专项：yield 穿越
调用链、错误穿过续延链后帧状态一致性、深递归（尾调用栈深）、
回退 proto 与 B proto 互调用。块图与 leaders 的一致性在生成期
由 verifier 断言（块边界 = leaders 集合，复用 compiler 既有
leaders 数据，不另算一套）。

### 3.7 性能假设（待证伪）

- 预期消除 H1（无 trampoline 往返；完整性抽查摊薄到块粒度）、
  H2、H3（块内零 dispatch）、H4（物理槽）。
- H5 默认不变（marshalling 同 K0）；B→B 直连为可选增量。
- 代价：装载期块编译时间与闭包内存；分支密集型可能因闭包
  调用开销（每次块转移一次函数调用）抵消收益——可证伪预测：
  B 在指令密集/大块 workload 收益最大，在细碎分支 workload
  可能不优于 A。原型 benchmark 必须包含能证伪该预测的
  workload（prototype-plan §4）。

### 3.8 体积与资源影响

- 产物：块闭包以源码形式发射，产物体积预计增长（块内 baked
  代码 + 闭包骨架）；按 §6.4 仅诊断记录，`print(6)` 门禁不变
  ——注意 `print(6)` 产物仍须 ≤200,000B：B 的固定骨架成本必须
  在 spike 中首先验证（小 proto 是 B 固定成本的最坏情形）。
- 运行时：每块一闭包（per-proto 一次，帧间共享）；帧对象 `F`
  per-invocation。装载时间预计上升，须单独报告（冷启动）。

### 3.9 平台约束

依赖 Luau proper tail call 与闭包语义（Luau 0.735 已验证语料
环境）；200 local 上限是块编译的主要工程约束（§3.5）；
生成代码仍为纯 Luau 源码，无新宿主依赖。

### 3.10 风险清单

- R-B1：yield/错误穿越续延链的语义偏差（专项测试 + 续延纪律
  缓解；是 B 的 go/no-go 关键项）。
- R-B2：块编译装载成本与闭包内存（冷启动测量 + per-proto
  回退缓解）。
- R-B3：调试可观测性下降（块图 side-table `(proto, block)` 映射
  + 可选块入口钩子，spike 须交付块级定位手段）。
- R-B4：完整性/计时检查重新落户时被弱化（等价性清单逐项对照
  K0 trampoline 检查，guard 门禁套件回归）。
- R-B5：与 CCPD 边上下文的装载期交互（块编译只消费 canonical
  记录；CCPD 差分套件 ccpd_diff 等须在 B 开启时回归）。

### 3.11 回滚方案

`--kernel b` 实验开关，默认 `k0`；per-proto 回退使 B 可按 proto
灰度；删除 `kernel_b.rs` 发射路径即完全回滚，线格式与编译器
契约不变。

### 3.12 Family B 必答（任务书 §4.B）

1. 执行单元：基本块（leaders 界定，§3.1）。
2. 控制流：块编译期解析为闭包引用，尾调用转移，无运行时
   目标算术（§3.4）。
3. 调用/返回/错误/yield：续延存帧、宿主错误穿透、yield 续延
   重入（§3.4）。
4. 与字节码/调试/常量池协作：同线格式与 EP；块图 side-table
   供诊断；常量池与字符串池经 `F.ep` 共享（§3.3、§3.6）。
5. 动态行为回退：宿主服务同 K0；proto 级回退（§3.5）。
6. GC 交互：状态全在堆对象 `F`/EP 中，宿主 GC 自然管理；
   无宿主栈藏匿状态（§3.3 纪律）。

## 4. 与现有系统的兼容性（任务书 §3.3）

| 边界 | Family A | Family B |
|---|---|---|
| 前端/IR | 不变 | 不变 |
| 字节码/指令编码/常量池 | 不变（消费同一 EP） | 不变（消费同一 EP canonical 块） |
| CCPD / super-insn | CCPD 惰性预解码（§2.4）；融合记录原子消费 | CCPD 为存储编码、块编译消费 canonical 记录；融合原子消费 |
| 字符串密封/缓存 | 不变；池三元组身份不变（P0-A） | 不变；`F.sc` 同策略（P0-A） |
| VM 状态/帧/错误 | `E/V` 与 K0 同构 | 显式帧 `F`；宿主闭包 ABI 使跨 kernel 调用不可见 |
| 构建/测试/诊断 | `--kernel` 开关；既有门禁全回归 | 同左 + 块图 side-table 诊断 |

迁移策略：无需迁移——两个 Family 都是**生成期**选择，产物自带
运行时；已生成产物不受影响；不存在跨版本线格式兼容面
（proto_layout.rs 既有兼容性说明同理）。

## 5. 两 Family 结构差异对照（可验证判据）

| 维度 | K0（基线） | Family A | Family B |
|---|---|---|---|
| 执行单位 | 指令（chunk 内步进） | 指令（预解码记录） | **基本块** |
| dispatch | lane 解码 + 比较树/micro 路由 | handler 函数直达（装载解析） | **无 dispatch**：闭包图边 |
| PC 表示 | 整数 pc / `E.pn` | 整数 pc | **当前块闭包本身** |
| 控制转移 | handler 改 pc，trampoline 轮转 | 同 K0 | **尾调用** `return next(F)` |
| 状态所有权 | 共享表 `E` + trampoline | 同 K0（+只读 `D`） | **显式帧对象 `F`**，块间传递 |
| 调用/返回 | marshalling + 侧通道 + 宿主递归 | 同 K0 | 续延存帧 + 宿主闭包 ABI |
| 解码时机 | 逐步运行时 | 装载期（CCPD 惰性） | 装载期块编译 |
| trampoline | 有（完整性落户） | 有（保留） | 无（检查改落户块计数） |

**非包装判据**：B 在常规路径上从不调用 A/K0 的步进函数；
A 的全部改动都在 K0 执行组织之内。两者共享的是线格式、装载
解码与运行时**服务**（字符串、宿主调用），以及 handler body
模板这一**语义定义源**——共享语义源是防止语义分叉的要求，
不是执行委托。若原型证明 B 的续延纪律成本吞噬收益、或 A 的
消融已覆盖主要成本，应按 decision-record 的规则以证据关闭
其一，不得因已投入而保留。

## 6. 语义覆盖与回退总表（摘要；全矩阵见 prototype-plan §3）

| 语义面（任务书 §3.1） | K0 现状 | A 策略 | B 策略 |
|---|---|---|---|
| 调用/返回/多返回值 | marshalling + 侧通道 | 不变 | 续延 + 同一 marshalling |
| vararg / `select(i, ...)` | vargs/vargc | 不变 | `F.va/nv`；P0-A 种子硬门禁 |
| 闭包/upvalue/生命周期 | makefn 捕获 | 不变 | 同 makefn；cells 在 `F.U` |
| 字符串密封/缓存隔离 | 三元组池 + 索引缓存 | 不变（P0-B 门禁） | 不变（P0-B 门禁） |
| 分支/循环/错误传播 | pc 跳转/宿主错误 | 不变 | 尾调用图/宿主错误穿透 |
| 表/元方法/运行时类型 | 宿主服务 | 不变 | 宿主服务（同 resolve_call） |
| GC/可达性/生命周期 | 宿主 GC | 不变 | 状态全堆化（§3.3 纪律） |
| 协程 yield | 宿主递归 | 不变 | 续延重入（R-B1 专项） |
| Debug/trace/诊断 | 既有钩子 | 保持钩子可用 | 块图 side-table + 块入口钩子 |

不适用项说明：本产品无独立 VM 级 debug/trace 子系统（诊断靠
生成期钩子与外部测试套件），两个 Family 均只需保持既有钩子
语义，不新增协议——此为「不适用」的明确说明而非省略。

## 7. 关键数据结构与执行流程伪代码

### 7.1 K0 步进（现状，简化）

```lua
-- trampoline（template.rs 生成）
while true do
  local cf = E.callx and XE[sel(E.callx)] or XC[ti % 4 + 1]
  cf(E)                              -- 至多 CHAIN_BUDGET 步
  integrity_step(E)                  -- pn/pd/pg/md + CLK 抽查
  if E.done then return unpack(E.out) end
end
-- chunk 内一步： lanes → 解掩码 → wire op → dispatch 树/micro 路由
--   → handler(E, a, b, c, d)；寄存器经 V[S[i]]
```

### 7.2 Family A 步进（设计）

```lua
-- 装载期：D = {} for i, ins in ipairs(canonical) do
--   D[i] = {h = handler_of(ins.op), a = fold(ins), ...} end
-- chunk 内一步：
local ins = D[pc]; pc = ins.h(E, pc, ins)   -- hot: baked 体内联于 chunk
-- cold op 的 ins.h 即 K0 路由函数，语义同源
```

### 7.3 Family B 块闭包（设计）

```lua
-- 每块一个闭包；块内直通代码（示意：两条算术 + 条件离开）
blk_7 = function(F)
  F.V[3] = F.V[1] + F.V[2]          -- 物理槽，块编译期解析
  F.V[4] = F.V[3] * F.ep.K[5]       -- 常量经 EP 引用
  F.steps = F.steps + 1
  if F.V[4] > 0 then return blk_9(F) else return blk_12(F) end
end
-- 调用点（块尾）：先存续延再进入被调用方
blk_11 = function(F)
  F.ret = {blk = blk_12, dst = 6, nres = 1}
  return callee_entry(F, args...)   -- 宿主闭包 ABI；可为 A/K0/B proto
end
```

## 8. 模块图与数据流（等效架构图）

```
                ┌──────────────────── 生成器（Rust） ───────────────────┐
 Luau 源码 ──► parser ──► compiler(Instr 流, leaders) ──► fuse(超指令)
                │            │                              │
                │     strseal(密封池)              ccpd(边变体编码)
                │            └──────────┬───────────────────┘
                │              线格式（sections, per-proto 布局）
                └──────────────────────┬───────────────────────────┘
                                       ▼  产物（自包含 Luau）
                装载: 状态机解码 ──► EP{块表, S 池, us, np, km}
                                       │
              ┌────────────────────────┼─────────────────────────┐
              ▼                        ▼                         ▼
        K0: trampoline          A: 预解码 D +             B: 块编译 blk(F)
        + chunk 步进              baked hot handler         闭包图尾调用
              └────────────────────────┼─────────────────────────┘
                                       ▼
              共享服务: resolve_call/callcap │ LoadStr 解码+缓存
                        guard/canary/完整性 │ 宿主 Luau（GC/协程/错误）
```

## 9. 设计自评与遗留问题（供评审）

1. H1–H6 均为结构假设；A/B 的收益排序可能被实测推翻（尤其
   H5 主导 `functions` 基线时，A 的预测收益有限、B 的可选直连
   调用反而关键）——原型计划已按可证伪方式编排。
2. B 的 yield 续延纪律是全设计最大单点风险；若 spike 证明
   Luau 协程语义下续延重入不可靠，B 应降级为「无 yield proto
   专用」或关闭（decision-record 预置该分支）。
3. baked handler 与 K0 handler 的同源生成需要生成器重构
   （handlers 模板参数化），是 A/B 共同的前置工程，原型计划
   将其列为 spike-0。
4. 本设计未评估 legacy 预设的内核演进（不在范围）。
