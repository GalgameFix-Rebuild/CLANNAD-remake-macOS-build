# 系统路由、配置顺序与未接入的模板

日期：2026-11-14。覆盖 `VE-CFG-001/002/003`。依据原始源码、官方 DAT、同一 PE 的定点反汇编、完整调用图，以及原引擎配置路由 H 正对照。机器数据由 [analyze_system_routes.py](../../tools/analyze_system_routes.py) 生成，保存在 [system-routes.json](../../reference/model/system-routes.json)。没有修改原游戏、原配置或存档，也没有改动编译器双轨模型。

## 保存入口：错名确实存在，但暂停菜单绕过它

官方 Gameexe 的第 47 行是 `SAVE_SCENE="_system_loadload",00`。当前官方安装仅有 `SceneZH.pck`；其 228 个场景、提取的源码和 compiled 目录均不存在 `_system_loadload`，存在的是 `_system_loadsave`。这不是大小写差异。

| 入口 | 实际路径 | 配置错名的影响 |
| --- | --- | --- |
| 原脚本暂停菜单“保存” | `_system_cancel.ss:196` → `farcall(_system_loadsave,1,1,0)` | 绕过 `SAVE_SCENE` |
| 原脚本暂停菜单“读取” | `_system_cancel.ss:203` → `farcall(_system_loadsave,1,0,0)` | 同样直接调用 |
| 标题“读取” | `_system_title.ss:592` → `syscom.call_load_menu` → `LOAD_SCENE` | 目标 `_system_loadsave,0` 存在 |
| `syscom.call_save_menu` 及走同一 native helper 的原生保存入口 | 非空 `SAVE_SCENE` → 场景名查找 | 原配置会进入“场景不存在”分支，不会自动换成 loadsave 或内置保存窗 |

前两条的参数由官方 `_system_cancel.dat` 直接确认，不只依据源码；完整源码 / compiled 对应性已在 [编译兼容审计](compiler-compatibility.md) 中确认。

```mermaid
flowchart TD
    A[暂停菜单保存] --> B[直接调用 loadsave Z01，mode=1]
    C[syscom.call_save_menu] --> D{SAVE_SCENE 名称非空？}
    D -->|是| E[按配置名称精确查场景]
    E -->|原 loadload 缺失| F[场景不存在的错误分支]
    D -->|否| G[内置保存对话框]
```

PE SHA-256 为 `116a1b6ab5902bb6dc49e25086b1ef6f07d941dbb090b497fb7a158e997dea2d`。关键链条：

- VM 分支 `0x5662D0` 清除 force-builtin 标志后调用 `0x6603B0`。
- 保存 helper 从全局配置对象 `0xBAC510` 取 `+0xF4` 的名称、`+0x10C` 的标签。已有可保存上下文时，名称非空即调用 `0x65D6A0`。
- 查找函数 `0x6980B0` 先通过 `0x6AE650 → 0x6AE600` 将 ASCII `A..Z` 转为小写，再查 map；没有拼写修正或模糊匹配。未找到返回 `-1`。
- `0x65D6DE` 的失败分支报告 `.ss が見つかりませんでした。`。调用失败后没有跳到内置保存函数。
- 内置保存函数 `0x6601B0` 仅由名称为空或 force-builtin 路径选择。它与“非空但目标不存在”的处理不同。

启动脚本只开关系统菜单许可等运行标志，没有改写场景配置。`@SET_SYSTEMMENU_OFF/ON` 不是路由修正，也不会把 `_system_loadload` 改成 `_system_loadsave`。原生配置字段与这些许可标志分开保存。

H 正对照：[system-routes-v1](../../reference/verification/harness-v1/runs/system-routes-v1/manifest.json) 把 SAVE/LOAD 分别指定为 `probe,Z10` / `probe,Z11`，执行两个原生调用。结果 `Z[1902]=10`、`Z[1903]=110`，证明分别进入配置标签并返回，且原始文件 hash 未变。这个正对照与 PE 失败分支共同裁决了配置是否实际被读取；本报告没有把缺失目标的负向截图说成已采集，也没有把 H 当成正式暂停菜单的 N 路径录像。

结论是一个分支明确的原作缺陷：自定义暂停保存不受影响；走配置的 native 保存路径会使用错名。不能因为暂停菜单能保存，就判断 SAVE_SCENE 未使用或被悄悄修正。

## 配置按顺序执行，空 hook 跳过

原引擎 `0x6AD780` 从前往后按换行切分文本；`0x68DD58` 将行索引置 0，`0x68DE67` 递增，`0x68DE79` 继续向前遍历。命中的普通字段直接写回同一配置对象。例如 FONT.NAME 命中后的 `0x68EFD4` 无条件覆盖 `+0xBBA8`，没有“已有值就忽略”的判断。

机器报告保留了全部 80 个重复 key 的赋值位置和顺序。当前官方中文配置的最终字体默认是：

| key | 最终赋值 |
| --- | --- |
| `FONT_FILE.CNT` | 1 |
| `FONT_FILE.000.NAME` | `NotoSansMonoCJKsc-Regular.otf` |
| `CONFIG.FONT.TYPE` | 3 |
| `CONFIG.FONT.NAME` | `Noto Sans Mono CJK SC Regular` |
| `CONFIG.FONT.FUTOKU` | 0 |
| `CONFIG.FONT.SHADOW` | 1 |

前面的默认字体、JP 字体随后被 SC 段覆盖；这些段不是按系统语言二选一的条件分支。这是 Gameexe 默认值的结论；用户 `config.sav`、字体存在性和实际绘制字体选择另有后续路径。

配置需要保留执行顺序，不能简单预处理为“同 key 只保留最后一整条”：数组 CNT/resize 有顺序副作用；SAVE/LOAD/LOAD_AFTER 的两个参数会写名称和标签，而仅字符串形式只覆盖名称，不重置先前标签。对应标签字段的构造默认值才是 0。当前三项路由没有这种重复组合冲突。

`LOAD_AFTER_CALL` 第 749 行为空串。native 后置路径在 `0x624964` 检查配置 `+0x13C` 的字符串长度，为 0 就直接跳过 `0x624971..0x624987` 的 hook 调用。不会因目录里存在 `_system_load_after` 就自动调用它。该随包场景本身也只返回；`T_mwnd_btn_load_after` 的调用被注释，官方 DAT 中没有对应命令。

因此空 hook 的行为已能静态确定为“不调用”，无需给它补一个猜测的默认文件名。

## 初始化与按钮监视属于未接入模板

完整展开调用图中：

- `$obj_initialize` 及 `$messageWindow_buttonControl_init` 只有 `_system_adv.inc` 的未展开 `@STARTSEEN` 宏体引用，没有 expanded / adapted 调用。
- `$messageWindow_button_check` 没有活动的调用或回调字符串引用。
- `_system_messagewindow_button.ss:88` 的 `frame_action_ch[...].start(...)` 被注释，官方 compiled 模块没有 start/start_real 注册。
- `T_mwnd_btn_load_after` 没有活动调用；空 LOAD_AFTER_CALL 也不会把它接入。

这些代码保存在包内，并不等于 CLANNAD 已启用对应全局清理和自动鼠标监视功能。上述负向结论限定于随包静态代码和显式回调注册；没有把任意外部注入或动态构造的函数名算作已证明不存在。

模板本身的行为也已从官方 `_system_adv.dat` 核实，不能按注释猜成 base+count：

| 源码段 | 原始比较 / 状态 | 如果按随包列表大小调用，会尝试 init 的 back.object |
| --- | --- | --- |
| `:718–722` size 列表倒序 | 初始大小 30 | 29 到 0 |
| `:724–728` costume 列表倒序 | 初始大小 30 | 29 到 0 |
| `:730–734` extra 列表倒序 | get_size 返回值被 `CD_POP int` 丢弃；没有赋给 cnt。前循环结束 cnt=-1，第三循环先减到 -2 | 空 |
| `:741` BG | `0 <= i < 10` | 0 到 9 |
| `:746` CHAR | `10 <= i < 30` | 10 到 29 |
| `:751` FG | 从 40 开始，要求 `<10` | 空 |
| `:756` EF | 从 50 开始，要求 `<20` | 空 |

三个列表在官方 PCK 中均为 form 21、size 30；该大小条件下共有 90 次 init 调用，去重后只覆盖 0–29。这里描述的是被调用时的对象索引选择，不代替 native init 对全部字段副作用的验证。

这些问题已经区分为“未接入的随包模板及其确定行为”，而不是悬而未决地推测正式开场会清空 FG/EF 或自动隐藏按钮。没有修改原模板，也没有将空范围改成推测的 40–49 / 50–69。

## 重制设计基线

保存 / 读取动作依据已确认的脚本参数接入对应视图，原配置错名作为原作缺陷单独保留；若修正，记录为设计修复。配置按顺序更新对应字段，空 hook 保持不调用。未被正式脚本接入的初始化与监视模板不自动加入重制执行流。

重现只读审计：

```bash
.build-deps/media-venv/bin/python tools/analyze_system_routes.py --self-test
.build-deps/media-venv/bin/python tools/analyze_system_routes.py
```

工具针对上述 PE hash 检查关键原始字节、字符串和 compiled 参数，再输出证据。它复用现有 H 产物，不自行启动游戏。
