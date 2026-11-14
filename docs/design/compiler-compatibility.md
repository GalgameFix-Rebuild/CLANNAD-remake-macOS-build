# 编译名称兼容与源码 / DAT 对照

日期：2026-11-14。范围：`VE-BUILD-001/002` 的静态部分（T）。本报告没有执行游戏；原引擎的输入消费、求值顺序和原生算法以对应 N/H 探针记录为准。

结论：保留 SSU 的主 profile 0，仅为 `keylist` 增加 `clear`、`next` 两个同码名称，可让全部 228 个 SS 获得 typed AST。已安装的 native 编译后端实际重编译全部场景，与官方包的 228 个场景逐项规范化比较，全部为 `same`。原引擎 profile 和历史编译器 build 仍为 `unknown`；这里确定的是可复现的接口和编译数据对应关系。

证据：[机器报告](../../reference/verification/compiler-compat/report.json)、[执行日志](../../reference/verification/compiler-compat/run.log)、[native 编译日志](../../reference/verification/compiler-compat/native-build.log)、[工具](../../tools/resolve_compiler_compat.py)。原始游戏、源码和存档均未修改。编译输入是 `reference/verification/compiler-compat/native-input/` 中的副本。

## 官方 DAT 的直接证据

输入是官方提取的 `_system_language.ss` / `_system_language.dat`：

- 源码 SHA-256：`59fa40592e4baf6289a8a762d7fd1cd98d8a287bb8cf4164b12d9ec53374e533`。
- DAT SHA-256：`5d91c0b4387ad4a7db143c8de4ad2e030a2d3fef693458f73e253ebe3ad2f389`。

| 源位置 | 原文 | scn 偏移 | DAT 文件偏移 | 元素 code |
| --- | --- | --- | --- | --- |
| `_system_language.ss:223` | `key.clear` | `0x967` | `0xB87` | `3` |
| `_system_language.ss:247` | `key.next` | `0xA77` | `0xC97` | `5` |

两处都是 `CD_ELM_POINT`、`CD_PUSH int(10),24`、`CD_PUSH int(10),3/5`、`CD_COMMAND`、`CD_POP void(0)`。24 是 `global.key` 的属性 code；由该属性链及固定表得到父 form `keylist(1511)`。命令参数表 ID 为 0、参数数为 0、无 named 参数、返回 `void(0)`、无 read flag。

元素 code 3/5 与 VM opcode 分开记录；这里命令的 VM opcode 是 `CD_COMMAND=0x30`。DAT 中没有保存 `clear` 或 `__clear` 的原始拼写。反汇编显示的 `keylist.__clear/__next` 来自所选 profile 的名称表，不能反过来当作原游戏采用该拼写或该 profile 的证据。

## profile 矩阵与最小 adapter

工具对 profile 0–10 分别实际编译了独立的 `key.clear`、`key.next` 最小例和完整 `_system_language.ss`，不只查询名称表。

| profile | 表中名称 | 未适配最小例 / 原模块 |
| --- | --- | --- |
| 0、1、10 | `__clear` / `__next` | MA 无法绑定 `clear` / `next`；原模块停在 223 行 |
| 2–9 | `clear` / `next` | CA/LA/SA/MA/BS 编译通过 |

所有表对这两项均声明：父 form `keylist(1511)`、命令类型 1、owner/group 0、元素 code 3/5、返回 `void(0)`、签名 `0:;`。其他 profile 仍存在别的差异，例如字符串 XOR 参数；不能因为该模块通过就整体切换 profile。

adapter ID 为 `profile0-keylist-clear-next-v1`。它只在当前分析进程的 `SYSTEM_ELEMENT_DEFS` 末尾追加以下两项：

```text
(1, keylist, void, clear, 0, 0, 3, "0:;")
(1, keylist, void, next,  0, 0, 5, "0:;")
```

原 `__clear/__next` 定义继续保留；不修改源码、不替换原成员、不改变 form/code/参数/返回、不调用 `set_profile(2)`。入口检查底层定义是否精确匹配，退出时恢复原表对象，异常退出也恢复。自检覆盖增加项数量、原对象恢复及异常路径。全部代码和表前后 hash 在机器报告内。

## 实际编译身份与全量比较

使用已有 `siglus-ssu 0.5.8`。报告记录 Python 可执行文件、`compiler.py`、`const.py`、工具文件和实际加载 native extension 的路径、大小及 SHA-256。native extension SHA-256 为 `a47daa1ea0b7e05aa25ed3cf7e60fbf946b88518924d60f25285f675a78e91ef`。

native 构建在隔离副本上运行，观察到后端返回 `handled=true, ok=true`，没有以“扩展可导入”代替实际执行身份，也没有落入 Python 编译 fallback。输入为 11 个 INC、228 个 SS；生成的 PCK 和输入 manifest 留在证据目录。

两条静态编译路径相互核对：

| 比较 | 结果 |
| --- | --- |
| profile 0 + 两个别名的 native 构建，对照官方 228 个 DAT | 228 `same`，0 `text_only` / `real_diff` / `INCOMPLETE` |
| Python CA/LA/SA/MA/BS 编译的 `_system_language`，对照官方 DAT | `same` |
| 同模块的 native 与 Python 编译结果 | `same` |

全量比较使用官方 PCK 与新 PCK 各自的全局属性、命令路由上下文。`compare_scn_payload` 比较规范化字节码、标签、属性与路由元数据、read flags 和逻辑字符串。4 个 DAT 字节完全一致；其余 224 个以规范化结果判断，不把字符串池物理顺序等容器差异直接当作执行差异。逐场景原始 / 生成 hash 和结果均在报告中，没有只抽取成功样本。

这证明本次提取的源码、包含环境和生成的编译数据具有对应关系；没有证明每个模板分支实际可达、配置路由都有效、native primitive 算法已复现，也不能据此识别历史原编译器的版本或 build。

## 双轨模型与审计

只更新 `_system_language.ss.json` 和小型汇总 / 调用图，未重写另外 227 个 SS 的大 AST。

- `expanded_compiler` 原样保留：profile 0 的 `syntax_ast_unbound`、原 MA 诊断、完整 SA 树及 217 个未绑定语法元素。其规范化 SHA-256 仍为 `6f62ce4cafb9db65534ebca196e3adfbff12f18b28205151e2210ba28c3bc3de`。
- 新增 `adapted_compiler`：`typed_ast`、`const_profile=0`，含 53 个编译器 `ET_COMMAND` 元素、完整 typed 树及 `compatibility_adapter` 的证据身份。
- catalog schema 为 2。`compiler_status/counts/diagnostics` 保持原始未适配审计；`effective_compiler_status/effective_counts` 单独统计显式适配后的结果。有效结果为 228 个 `typed_ast` 与 11 个 INC 定义模型。
- 调用图保留原 raw / expanded 边；新增边以 `provenance.frontend=adapted_compiler`、`adapter_id` 和证据 hash 标明来源。原诊断没有被成功结果覆盖掉。

这些元素和边是潜在静态结构，不是执行次数。原始宏中刻意留下的 4 个花括号警告仍保留在原始审计；全量展开、编译和 DAT 比较已通过。

## 重现

已有基础模型时：

```bash
.build-deps/media-venv/bin/python tools/resolve_compiler_compat.py --self-test
.build-deps/media-venv/bin/python tools/resolve_compiler_compat.py --apply-model
```

第二条重新生成 profile 矩阵、native 全量构建、官方 DAT 对照证据，再选择性更新一个模型与小型索引。源码或工具改变后应重新采集证据。`--reuse-report --apply-model` 复用已存证据，并检查工具 / cataloger 身份、package 版本和全量源 hash。

以后确实需要重建全量基础模型时，可使用 `tools/catalog_scripts.py --compiler-compat`：先生成未适配审计，再加入独立 adapter 结果。普通运行继续输出未适配基线，兼容过程始终显式。
