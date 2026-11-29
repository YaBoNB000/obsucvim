# Stage 3：最小原型（Spike）与评估计划

> 状态：**计划完成、原型未实现**。本文件定义 spike 的范围、测试
> 矩阵与 benchmark 方法；执行须以 decision-record 的 Go 决策为
> 前提。基线提交：`099719530f2cdcbab412a10f1e694e2139443aaa`。

## 1. 目标与非目标

目标：以最小实现验证/证伪 kernel-design §1.4 的成本假设
H1–H6 与两个 Family 的核心架构主张（A：预解码+baked 热路径；
B：块闭包尾调用 + 续延纪律），为「选 A / 选 B / 双保留 / 均不
采用」的决策提供实测证据。

非目标：不实现全部产品功能；不替换默认内核；不追求 spike 的
产物体积最优；不以 spike 数字外推完整 VM 性能（每项结果须
标注可外推范围）。

## 2. 原型范围

### 2.0 Spike-0（A/B 共同前置）

- handler body 模板参数化：使同一 `handlers/*.rs` 语义源可生成
  (a) K0 micro 路由体、(b) A baked 体、(c) B 块内直通体三种
  形态；生成期断言三者对同一组金样输入的产物片段等价
  （片段级单测，不跑 VM）。
- 实验开关：生成器新增 `--kernel k0|a|b`（默认 `k0`），产物头
  注释标注 kernel 与 seed（仅测试构建；产品构建沿用既有
  注释策略）。

### 2.1 Family A spike

真实实现：
- 装载期预解码 `D`（含 CCPD 惰性块解码 + 上限回退）。
- baked 热集 v1：`Move, LoadK, LoadNil, Add, Sub, Mul, Div,
  Mod, Pow, Idiv, Unm, Not, Len, Lt, Le, Gt, Ge, Eq, Ne,
  Jmp, Jf, Jt, GetTab, SetTab, NewTab, TabN, Concat`。
- 物理槽折叠（限 OpMeta `RegRead/RegWrite/RegRange/RegBase`
  lane，溢出槽保留 `O` 路径）。

回退（走 K0 路由/步进，非 stub）：`Call, CallE, CallM, CallT,
Closure, LoadStr, MkStr, GetGlobal, SetGlobal, GetUp, SetUp,
VarArgTab, VarArgC, VarArgTabN, Return, Nop, Canary`——即调用/
闭包/字符串先期不进 fast path，H5 不在 A spike 的验证范围。

未覆盖语义：无（回退路径保证全语义）；但「A 全覆盖」不等于
「A fast path 全覆盖」，报告须区分两者。

### 2.2 Family B spike

真实实现：
- 块编译器：消费 canonical 块流，44 op 中除 `Canary` 外全部
  生成块内直通代码；跳转目标编译期解析为闭包引用；调用点
  块切分 + 续延存帧；`Return` 续延弹栈。
- 帧对象 `F`（design §3.3 全字段）、块图 side-table
  `(proto_idx, block_idx) → 源指令区间` 诊断映射。
- 完整性抽查钩子：`F.steps` 每 1024 次块转移执行与 K0
  trampoline 等价的进度检查（计时抽查同周期）。

回退（per-proto → A/K0 解释执行，非 stub）：块编译失败、
单块 local 预算超限且分段后仍超限、含 `Canary` 的 proto。
回退须经计数钩子可观测，测试断言回退发生且结果正确。

暂定 stub：无功能 stub；不支持的构造一律走回退，禁止返回
近似结果。

未覆盖/待证：yield 穿越 B 帧的续延重入（专项测试 §3.3 若
失败，B spike 结论降级为「yield 场景不可用」，不得隐藏）；
B→B 直连调用（可选 stretch，不 Blocker）。

### 2.3 结果可外推性声明（填写模板，原型报告必填）

每项 spike 结论须标注：覆盖的 opcode/构造、未覆盖项、回退
占比（测试钩子计数）、不得外推的场景（如：未测 `LoadStr`
热路径时不得宣称字符串 workload 结论）。

## 3. 正确性测试矩阵

### 3.1 差分方法（所有行通用）

同一 workload 分别以 (源码， K0 产物， A 产物， B 产物）运行，
比较 **stdout + stderr + 退出码** 三元组；A/B 产物另过
`luau-compile`。任一不一致即 FAIL 并最小化。固定 seeds：
`{1, 7, 42, 4242, 31337, 999999}` ∪ P0 种子 `{34, 38, 1234}`；
随机化仅限生成器既有 seed 机制并记录。

### 3.2 矩阵（行 = 语义面，列 = 必须通过的载体）

| 语义面 | 载体（tests/cases 等） | A | B | 备注 |
|---|---|---|---|---|
| P0-A vararg/select | capability `P0_FALLBACK_WORKLOAD` seeds 34/38（+六种子） | ✓ | ✓ | 硬门禁，含 luau-compile |
| P0-B 密封字符串池 | `strings.lua` seeds 1234/7/42/34/38，concat 行严格 `xyz` | ✓ | ✓ | 硬门禁 |
| 调用/返回/多返回值 | `functions.lua`, `multival.lua`, `call_window_noise_test.sh` | ✓ | ✓ | 含尾调用、动态调用窗 |
| vararg 深化 | `luau_*` vararg 相关语料 + r064 canary（24 seeds） | ✓ | ✓ | |
| 闭包/upvalue/生命周期 | `functions.lua`, `stress_upvalues.lua` | ✓ | ✓ | |
| 分支/循环/控制流 | `control.lua`, `loops.lua`, `luau_continue.lua` | ✓ | ✓ | B 重点：块图边覆盖 |
| 表/元方法 | `tables.lua`, `metatables.lua`, `stress_metamethods.lua`, `stress_bigtable.lua` | ✓ | ✓ | |
| 字符串 | `strings.lua`, `stress_strings.lua`, `luau_escapes.lua` | ✓ | ✓ | A 中 LoadStr 走慢路径，须测慢路径正确性 |
| 错误传播/pcall | `errorpcall.lua`, `stress_errors.lua` | ✓ | ✓ | B 重点：错误穿续延链 |
| 协程/yield | `coroutine.lua`, `stress_coroutines.lua` + 新增 yield 穿越 VM 调用链定向用例 | ✓ | ✓★ | ★B 的 R-B1 验收项 |
| GC/生命周期压力 | `stress_*` 全组 + 大表 | ✓ | ✓ | 观察 RSS 与存活对象 |
| 回退路径 | 构造命中 §2.1/§2.2 回退条件的定向输入 | ✓ | ✓ | 断言：回退被触发（钩子计数>0）且结果与 K0 一致 |
| 双路径同源（仅 A） | 同 proto 强制全 baked / 全 micro 两构建差分 | ✓ | — | R-A1 验收项 |

全量回归（spike 合入前）：`cargo test --release`、
`run_tests.sh`、`multiseed.sh`、`capability_manifest_test.py`、
`print_size_gate.sh` 以及七门禁（vm_tamper/ccpd_diff/
payload_bounds/exit_edge/runtime_audit/guard/plaintext）在
`--kernel` 默认 `k0` 下必须保持全绿（证明默认路径未被 spike
污染）；A/B 开启时至少 capability + run_tests 子集通过。

### 3.3 B 专项（R-B1）

新增定向用例（原型阶段编写，入 `tests/cases/` 前单独存放于
spike 分支目录并在报告中登记）：(1) yield 位于 VM 函数内、
恢复后继续跨块执行；(2) yield 位于被 VM 调用的宿主回调内；
(3) 错误在深续延链抛出后由外层 `pcall` 捕获且帧状态可复用；
(4) B 帧调用回退 proto、回退 proto 再调回 B 帧。

## 4. Benchmark 计划

### 4.1 Workload 清单（任务书 §6.3 五类）

| 类别 | 现有语料 | 已知局限 | spike 补充 |
|---|---|---|---|
| 指令密集 | `real_algo.lua` | 运行时短（~50ms 级） | 循环放大变体（报告登记） |
| 分支密集 | `control.lua` | 块粒度细，正合证伪 B | 同左 |
| 调用密集 | `functions.lua`（K0 基线 188×） | 含 marshalling 噪声 | 固定 arity / vararg 两变体 |
| 表密集 | `stress_bigtable.lua`（~2000×） | 疑似病理点，先归因后比较 | 归因消融先行（H6） |
| 字符串 | `strings.lua`, `stress_strings.lua` | A 的 LoadStr 在慢路径 | 密封长串变体（>64B 分块解码） |

### 4.2 方法（可复现）

- 工具：扩展 `bench_presets.sh` 增加 `v15_ka`/`v15_kb` 模式
  （`--kernel a|b`），沿用其 3 轮中位数、RSS（ru_maxrss）、
  stdout 等价校验；spike 报告改用 7 轮并报告 min/median。
- 同机、同 release 二进制、同一 Luau 0.735；记录机器、内核
  版本、commit SHA、seed（42 默认 + 7/1234 复核）。
- 冷/稳分离：构建时间、装载+运行总时间分开报告；B 必须单列
  装载期块编译成本（以「产物启动到首输出」近似 + 生成器侧
  统计双口径）。
- 消融顺序（先归因后选型）：H6 归因（big-table）→ A 的
  A1/A2/A3 逐项开关消融 → B 全量对照。禁止只报对候选有利
  的子集；异常值须解释或标注未解释。
- 判定口径：无固定倍数门槛（任务书 §2/§6.3）；按 workload
  模式（哪些变好/变差、稳定性）支撑 decision-record 的四种
  结果选择；若 A/B 呈 workload 分化，评估 per-prototype 选择
  的成本（kernel 标签已 per-proto，技术上可行，默认不启用）。

### 4.3 资源测量

- 产物体积：每 workload 记录（诊断信息）；`print(6)` 六种子
  ≤200,000B 为唯一硬门禁（A/B 开启时同验——B 的固定骨架对
  小输入最不利，spike 首验项）。
- 运行时内存：Peak RSS（bench 工具既有口径）+ B 的块闭包
  计数/帧对象存活量（钩子统计）。

## 5. 执行顺序与评审门（原型阶段）

1. Spike-0（模板参数化 + `--kernel` 开关 + 片段金样测试）。
2. H6/H5 归因消融（决定 A 热集与 B 是否需要直连调用）。
3. A spike → §3 矩阵 + §4 benchmark → A 原型报告。
4. B spike（含 §3.3 专项）→ 同上 → B 原型报告。
5. 汇总评审：更新 decision-record，在四种结果中做出选择；
   未获「完整实现 Go」前不得动默认内核。

每步产物：代码在 `--kernel` 开关后、测试记录（含命令、SHA、
seed、退出码、通过数）、失败最小复现。回滚：默认 `k0`；
移除开关与对应生成模块即全回滚。
