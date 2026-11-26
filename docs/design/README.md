# 全量剧本、演出与设计底稿

本目录保存原作全量分析、重制规格和早期验证记录（基线 `aaec418`）。当前游戏已接入学园篇及 After Story 至尾声，逐章实现与验收范围见[章节制作记录](../chapters-v5.md)。

## 阅读顺序

| 文件 | 回答的问题 |
|---|---|
| [原系统审计](original-engine.md) | 原作实际有哪些系统、状态、副作用、演出包装和原生依赖？证据在哪里？ |
| [问题处理账本](resolution-status.md) | 本轮哪些未知已有静态/原引擎证据，哪些子项仍待验证？ |
| [接口兼容](compiler-compatibility.md)、[系统路由](system-routes.md) | 两名adapter、全量DAT对应、保存入口和配置/模板规则 |
| [音频](audio-semantics.md)、[调色](tone-curves.md)、[属性事件](property-events.md) | 已恢复的具体原生数据合同、实现顺序及运行证据边界 |
| [重制设计基准](reconstruction.md) | 新程序如何表达剧本、时钟、显示对象、音频、输入和完整存档？ |
| [验证计划](verification-plan.md) | 哪些原生行为尚未确认？如何逐项观测、记录并验收？ |
| [覆盖快照](coverage.json) | 本次全量静态分析及资源严格校验的精确计数和未完成门槛是什么？ |
| [开场验证样本](../opening-direction.md) | 解析与运行时在有限片段上实际实现、测试了什么？ |
| [第一章静态对照表](../chapter-one-audit.md)、[运行观察账本](../chapter-one-observations.md) | 全日剧情哪些指令已逐行核对，哪些行为有原版运行证据，哪些仍待验收？ |

`coverage.json` 是 `tools/verify_foundation.py --write-baseline` 产生的设计检查点。`integrity_ok` 只表示资料身份与交叉统计一致；`full_faithfulness_ready` 单独表达是否已经满足完整语义与运行对照门槛。当前后者为 false，不能从“全量源码有模型”推导出“全部演出已经还原”。

## 全量资料入口

大型模型位于 `reference/model/`，不进入 Git；分析工具和本目录设计进入 Git。原始资料位于 `reference/original/`，官方安装目录保持只读。

| 派生资料 | 内容与边界 |
|---|---|
| `script-catalog.json` | 239 个原始文件的身份、行数、标签、原始与展开结构计数、编译状态 |
| `scripts/<文件名>.json` | 原始定义/标签/表达式引用/控制流、宏展开后的完整编译器树、绑定和源位置；失败文件保留回退树及诊断 |
| `script-callgraph.json` | 全局声明、定义候选、潜在调用及场景迁移；不是已执行路线图 |
| `script-reference-checks.json` | 跨场景和本地标签引用检查，区分解析成功、动态表达式与缺失目标 |
| `script-diagnostics.json` | 原始宏片段警告与编译诊断；不把未展开宏的花括号警告当作运行故障 |
| `lexical-audit.json` | 相邻宏边界修正的23处源位置、文本ID及编译前端交叉证据 |
| `resource-catalog.json` | 全部图片/图块、GAN、配乐、配音、音效、影片、数据库、CG表和曲线，含哈希、引用及反向依赖 |
| `resource-diagnostics.json` | 缺失字面名、动态表达式、大小写匹配、默认图块疑问；不作为删除“未使用”资源的依据 |
| `bound-element-inventory.json` | 全量已绑定语法元素的观察数和来源。包括属性/下标/命令，不能将其统计为执行指令或语义完成数 |
| `foundation-status.json` | 统一完整性校验、中文文本ID检查、来源指纹、开场样本一致性和未完成门槛 |
| `verification-case-index.json` | 验证计划中全部用例ID和规格位置；是计划索引，不能替代原版观测记录 |

文本数据库和静态中日台词对照仍位于 `reference/original/localization/`、`catalog/dialogue.csv`。台词对照是浏览资料，运行模型须使用控制流与状态动态解析姓名、称呼和资源，不能将所有路线展平。

## 重建与检查

先按 [原资料提取说明](../original-reference.md) 建立参考库。开发工具使用锁定的 `siglus-ssu 0.5.8`，不会成为 Rust 运行程序的依赖。

```bash
.build-deps/media-venv/bin/python tools/parse_gan.py --verify-ssu
.build-deps/media-venv/bin/python tools/catalog_scripts.py
.build-deps/media-venv/bin/python tools/catalog_resources.py --verify-content
python3 tools/parse_opening_direction.py
.build-deps/media-venv/bin/python tools/verify_foundation.py --write-baseline
```

剧本模型保留完整展开树，体积明显大于原始源码，生成需要数分钟。资源严格模式重新读取全部已知载荷，验证图片、原始声音容器条目与导出OGG字节。普通缓存模式可用于日常查阅，但冻结设计基准前应重新执行严格模式；统一检查会拒绝把缓存模式当成完整载荷校验。

统一检查的退出码只反映数据完整性。即使它返回成功，原始未适配诊断、显式adapter后的有效状态、动态目标、原生算法和运行对照仍按独立状态保留。当前228SS的有效绑定及官方DAT对应检查已通过；整体保真仍按账本的剩余边界验收。

## 已确定的重制约束

- 保留原作剧情、人物和原声音频，代码与UI重新实现；原图用于重绘参考。
- 美术沿用最初重制版、目前已接入游戏的画风，后续图像保持人物与场景风格连续；重新设计画风的工作搁置。春原两张现代画风试验图仅供预览，不接入游戏、不作为制作基准（2026-11-14确认）。
- 使用 Rust 工程，Linux 为日常开发平台。Windows 便携包和 Android 离线 APK 的交付条件见[功能待办](../../TODO.md)，macOS 保留构建入口。
- 原1280×960坐标保留在证据模型中；16:9适配在独立资源与布局映射层处理。
- 原始源码、宏展开、静态推断、原版运行证据和重制实现分别标记，不混用结论。
- 未确认的原生行为先完成验证规格与证据记录，再决定实现；未知指令不能静默退化为普通淡化或固定台词。

原引擎行为的观测优先级见[验证计划](verification-plan.md)。其中的证据范围和章节实机复查分别记录。
