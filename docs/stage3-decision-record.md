# Stage 3：设计评审与 Go / No-Go 决策记录

> 决策时点：设计评审完成、原型实现开始前。
> 基线提交：`099719530f2cdcbab412a10f1e694e2139443aaa`（下称 HEAD）。
> 状态标记：**设计完成、原型未验证**。本记录中的性能表述除 §2
> 的 K0 基线外，均为待证伪假设，不是实测结论。

## 1. 决策摘要

| 决策项 | 结论 |
|---|---|
| 进入原型实现（prototype-plan 的有限 spike） | **GO（附条件，§5）** |
| 进入完整实现 / 替换默认内核 | **NO-GO**（原型证据尚不存在） |
| 主线选型（任务书结果 1–4） | **暂不选择**，待原型报告后在本记录增补裁定 |

理由：§4 的 Go 门槛（原型实现级）已由设计包满足；§9
的完整实现级门槛（原型证明核心假设、差分无未解释偏差、慢
路径已验证、性能足以支持选型、独立实现计划与风险评审）目前
一条实测证据都没有。不得因已投入设计工作而默认推进任一
Family（任务书 §7）。

## 2. 本地执行证据（K0 基线，HEAD 上实跑）

环境：本沙箱 Linux 6.1.158+ x86_64、rustc 1.88.0、Luau
0.735；release 二进制 SHA-256
`213c50c55ba5e808a4642b141d3e38db8cff5bd830d4407c6a49fe83593962ef`。

| 命令 | 结果 |
|---|---|
| `cargo build --release`（cwd `engine/`） | 成功（增量 0.01s，源码与二进制一致） |
| `python3 engine/tests/capability_manifest_test.py` | 13 PASS / 0 FAIL（含 P0-A 34/38、P0-B 1234 回归） |
| `bash engine/tests/print_size_gate.sh` | PASS：六种子 122,790–129,170B，最大 ≤200,000B；stdout=`6`/rc=0，luau-compile 全过 |
| `BENCH_MODES="v15 v15_noguard" BENCH_ROUNDS=3 bash engine/tests/bench_presets.sh` | 全行 stdout 等价 PASS、退出码 0；数值见下表 |

K0 benchmark 基线（3 轮中位数，v15 模式；减速 = 相对 stock
Luau 同脚本）：

| workload | 原脚本 ms | K0 ms | 减速 | Peak RSS |
|---|---:|---:|---:|---:|
| basics | 2.52 | 41.21 | 16.4× | 11.0 MB |
| strings | 2.21 | 51.06 | 23.1× | 11.0 MB |
| functions | 2.66 | 501.47 | 188.2× | 49.0 MB |
| control | 2.67 | 53.09 | 19.9× | 12.0 MB |
| tables | 2.73 | 49.89 | 18.3× | 11.5 MB |
| coroutine | 2.45 | 43.69 | 17.9× | 11.2 MB |
| real_algo | 2.53 | 57.90 | 22.9× | 11.5 MB |
| stress_bigtable | 3.74 | 7314.86 | 1957.4× | 11.6 MB |

解读约束：这是**含全部混淆运行时**（guard、解码、完整性）的
系统级基线，不是内核 dispatch 隔离测量；`functions` 与
`stress_bigtable` 的异常倍数提示存在与 dispatch 无关的病理
（H5/H6），必须先归因再用于选型。`1289dc0..0997195` 仅改测试
与文档、引擎源码未变，故 HANDOFF §21 在 `1289dc0` 实跑的全量
电池（run_tests 192/0、multiseed FAIL=0 等）对当前 HEAD 的
引擎行为仍然成立；本轮已在 HEAD 复跑 capability 与体积门禁
（上表）。远端 CI：**无 CI 证据**（仓库无 `.github/workflows`，
未声称 CI 通过）。

## 3. 设计评估（七维度，证据类别标注）

| 维度 | Family A | Family B | 证据 |
|---|---|---|---|
| 语义正确性 | 复用 K0 状态/调用模型，分叉面仅 baked 同源性（R-A1） | 续延纪律 + yield 重入为新语义面（R-B1） | Source review（design §2/§3）；无实测 |
| 性能 | 预测消除 H2/H3-hot/H4；对 H5 无效 | 预测消除 H1–H4；细碎分支可能反亏 | 假设（H1–H6 未归因）；K0 基线仅作对照 |
| 实现复杂度 | 中：预解码 + 发射参数化，不动状态模型 | 高：块编译器 + 续延 + 诊断映射 + 检查重新落户 | Source review |
| 可诊断性 | 与 K0 同级（pc 可见） | 需块图 side-table 补齐（已列入 spike 范围） | Source review |
| 兼容性 | 线格式/契约零改动 | 同左；跨 kernel 调用经宿主闭包 ABI | Source review（design §4） |
| 资源成本 | `D` 数组内存（上限+回退） | 闭包/块编译装载成本；小 proto 固定成本须首验 print(6) 门禁 | 假设；门禁为 prototype-plan §4.3 硬项 |
| 可回退性 | `--kernel` 开关，默认 k0 | 同左 + per-proto 回退 | 设计构造（开关尚未实现，属 spike-0） |

## 4. Go 门槛核对（任务书 §9，原型实现级）

| 条件 | 状态 | 依据 |
|---|---|---|
| 两 Family 结构性差异明确且可验证 | ✓ | design §5 对照表 + 非包装判据（执行单位/dispatch/PC 表示/状态所有权均不同） |
| 每方案有清晰状态模型、控制流、慢路径策略 | ✓ | design §2.3–2.5、§3.3–3.5 |
| 已识别关键语义风险及测试办法 | ✓ | R-A1–A4、R-B1–B5；prototype-plan §3 矩阵与 §3.3 专项 |
| 原型范围有限、可回滚，不要求一次性重写 | ✓ | prototype-plan §2 范围/回退；`--kernel` 默认 k0 |
| 有可复现 correctness 与 benchmark 计划 | ✓ | prototype-plan §3（差分三元组+固定种子）、§4（既有 harness 扩展） |
| P0-A、P0-B、print(6) 200KB 基线列入回归门禁 | ✓ | prototype-plan §3.2 硬门禁行、§4.3 |

完整实现级门槛（任务书 §9 第二组）：全部未满足——原型未
实现、未运行。此即 NO-GO（完整实现）的依据。

## 5. GO 附带条件（原型阶段强制）

1. spike-0（模板参数化 + `--kernel` 开关 + 片段金样）先行，
   未过不得写 A/B 执行代码。
2. H5/H6 先归因后选型；A 热集以消融数据定版，禁止预设。
3. B 的 R-B1 专项（prototype-plan §3.3）任一项失败且不可修
   时，B 结论降级或关闭，并在本记录增补，不得缩小 workload
   掩盖（任务书 §9 No-Go 条款）。
4. `print(6)` ≤200,000B 在 A/B 开启时同验；B 小 proto 固定
   成本是 spike 首验项。
5. 原型报告须含 §2.3 的可外推性声明；未覆盖语义明示。
6. 默认 `k0` 路径的全量回归（prototype-plan §3.2 末段）在
   spike 合入前全绿。

## 6. 风险总览（指向 design 的风险清单）

最高风险：R-B1（B 的 yield/续延语义）、R-A1（A 的双路径
漂移）、R-B4（完整性检查重新落户被弱化）、R-A2/R-B2（内存
与装载成本）。缓解与验收方式见 design §2.10/§3.10 与
prototype-plan §3–§4；全部风险在原型报告中逐项销账或升级，
不得静默关闭。

## 7. 评审清单（留给评审者）

- [ ] design §5 的结构差异是否成立？有无「换名 dispatch」
      嫌疑？（重点审查 B 的常规路径是否独立于 A/K0 步进）
- [ ] B 的续延纪律在 Luau 协程/元方法重入下是否自洽？
- [ ] A 的 OpMeta 角色折叠边界（design §2.3）是否违背
      Stage 1.1 定案？
- [ ] 完整性/计时检查在 B 中的等价落户清单（R-B4）是否完整？
- [ ] prototype 范围是否足够小？spike-0 是否被前置？
- [ ] benchmark 计划是否存在选择性取样风险？

## 8. 决策增补区（原型报告后填写）

（空。原型 A/B 报告产出后在此增补：实测矩阵、选型结果
1–4 之一及其证据、完整实现 Go/No-Go 的重新裁定。）
