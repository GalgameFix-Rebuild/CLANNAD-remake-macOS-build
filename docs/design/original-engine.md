# 原作引擎与系统设计审计

初次审计日期：2026-11-13。目标是为全量剧本、演出数据和后续重制提供可追溯的原作证据。2026-11-14补证见 [接口与DAT对应检查](compiler-compatibility.md)、[TCC结构及渲染链](tone-curves.md)、[音频循环](audio-semantics.md)、[属性事件](property-events.md) 及 [问题处理账本](resolution-status.md)。相关结论已按新证据修订；重制方案由 `reconstruction.md` 定义。

## 证据范围与状态

本次审计覆盖 `reference/original/config/Gameexe.ini`，全部 `_system*.ss/.inc`、`_CL_forCLANNAD.ss/.inc` 的模块、命令与配置结构，并交叉核对 `_CL_sys01.inc`、相关 `seen*.ss`、GAN 分析文件、CG 表和本地 `siglus_ssu` 的格式/API 表。核心集合为 **26 个文件、14,756 行**（16 个 `.ss`、10 个 `.inc`，含空文件）；不是 26 条运行路径。

证据用语：

- **已确认（静态）**：文件赋值、宏展开、调用参数或可直接读取的数据。
- **推断**：多个调用点支持的运行行为，尚无原引擎对照轨迹。
- **未知**：本地脚本只调用原生 primitive，未恢复其内部实现，或配置/源码存在歧义。
- **建议**：重制应采用的保真数据要求，不等于原引擎事实。

初次审计没有运行原游戏；新增的有限H探针不代表执行全部分支，也没有恢复完整渲染器、存档格式或所有原生算法。源文件中有其他作品移植留下的模板和注释：`_system_adv.inc:25–26` 明确提醒大量内容未使用。出现命令不等于从正式入口可达；注释中的旧命令不能当作有效演出。

以下脚本路径均相对于 `reference/original/scripts/source/`，配置行号相对于 `reference/original/config/Gameexe.ini`。行号对应本次审计时的原始文件，保留文件换行和 BOM 不改动。关键目录：[脚本](../../reference/original/scripts/source/)、[配置](../../reference/original/config/Gameexe.ini)、[动画](../../reference/original/animation/)、[配置附属数据](../../reference/original/config/support/)。

## 模块覆盖清单

| 文件 | 行数 | 入口/承担职责 | 审计边界 |
| --- | ---: | --- | --- |
| `_CL_forCLANNAD.inc` | 1222 | 剧情宏、BC/FG、日期、音频、特殊演出、姓名、成就 | 宏调用链及副作用；特殊 seen 模块需全量 IR 继续追踪 |
| `_CL_forCLANNAD.ss` | 1159 | 23 个 command；数据库文本、转场包装、日历、歌词、日期 | 逐类核对；原生调用算法未恢复 |
| `_system_adv.inc` | 723 | 对象分区、状态别名、演出宏、速度/等待枚举 | 包含其他作品模板，保留可达性区别 |
| `_system_adv.ss` | 1007 | 16 个 command；转场、人物、背景、对象、电影、排字 | 参数/状态操作已恢复；native primitive 待验证 |
| `_system_start.ss` | 115 | `#z00` 启动、首次设置、品牌画面、进入标题 | 静态入口链 |
| `_system_title.ss` | 1099 | 标题主循环、开始/After Story/系统/鉴赏 | 模式切换与权限恢复 |
| `_system_common.inc` | 41 | excall/按钮共用命令声明；样例声明 | 样例与正式入口区分 |
| `_system_common.ss` | 200 | excall 生命周期、快存快读、样例 | 暂停地震有明确实现；其他时钟暂停未知 |
| `_system_cancel.inc` | 0 | 空 | 不补造定义 |
| `_system_cancel.ss` | 563 | 暂停菜单、存读档/快进/自动/回选项/标题 | 调用与按钮可用条件 |
| `_system_config.inc` | 2 | 配置模块声明 | 声音/角色声音包含同类 UI 结构 |
| `_system_config.ss` | 1477 | 12 个 command；窗口、字体、演出速度、文本、自动、系统开关 | 配置读取、重置、预览、按钮状态 |
| `_system_config_sound.ss` | 1512 | 9 个 command；总音量/BGM/配音/PCM/系统 SE/电影 | 六总线、开关、BGM 淡低功能 |
| `_system_config_voice.ss` | 1303 | 9 个 command；角色音量、开关、试听 | 角色组与声音号不可合并 |
| `_system_dialog.inc` | 18 | 九类对话框与按钮编号 | 存读档/退出/进度确认 |
| `_system_dialog.ss` | 533 | 9 个 command；确认框、免提示设置、场景选择 | 一般场景与 excall 场景分支 |
| `_system_language.inc` | 75 | `mes`、选择文本、多消息、R/PAGE、语言枚举 | 原注释文字不等于最终显示文字 |
| `_system_language.ss` | 365 | 5 个 command；语言选择、分页位掩码、调试字幕 | 调试键/其他语言分支部分被注释 |
| `_system_loadsave.inc` | 2 | 存读档模式声明 | 内容少，主体为 `.ss` |
| `_system_loadsave.ss` | 982 | 存读档主循环、列表/缩略图/元信息、两个 command | native 序列化内容未知 |
| `_system_bklog_load.inc` | 1 | 历史读档命令声明 | — |
| `_system_bklog_load.ss` | 18 | `$msgbk_btn_load` | 确认后调用原生历史读档 |
| `_system_load_after.ss` | 11 | 读档后钩子模板 | 实际主体 return；配置未绑定 |
| `_system_messagewindow_button.inc` | 3 | 文本窗按钮命令声明 | — |
| `_system_messagewindow_button.ss` | 325 | 10 个 command；按钮显示、锁定、弹出、菜单、分享 | 自动监视启动语句被注释，不能宣称默认启用 |
| `_system_omake.ss` | 2000 | CG/音乐鉴赏主循环、资源名映射、三个 command | CG 表、曲目既听标志、特殊缺番处理 |

另外，`_CL_sys01.inc:302–379` 定义跨路线状态和成就，`:637–732` 定义音乐既听副作用与别名。它属于剧本宏语义的必要依赖，不计入上面的 26 个核心文件。

## 启动与系统调用边界

| 流程 | 直接证据 | 行为 |
| --- | --- | --- |
| 启动 | Gameexe `:43`；`_system_start.ss:1–36` | `_system_start,00`；先关系统菜单和自动模式；首次启动设置自动逐字等待 70、最小等待 300，写首次标志 |
| 标题 | Gameexe `:44`；`_system_start.ss:113` | 跳转 `_system_title,00` |
| 系统入口 | Gameexe `:45–48` | cancel/config/save/load 场景表；SAVE_SCENE 文本是 `_system_loadload`，见下述未知项 |
| 新游戏 | `_system_title.ss:539–560` | PCM 停止、BGM 2000ms 淡出；开启菜单/历史/保存权限；`farcall(seen0414,00)`；返回时关闭这些权限 |
| After Story | `_system_title.ss:562–588` | 进度加载提示后调用 `seen6800,00`，有同类权限边界 |
| 系统页 | `_system_title.ss:591–613` | load/config；CG 为 `_system_omake,00`，音乐为 `,10` |
| 子界面场景 | `_system_common.ss:16–45,54–83` | capture 缩略图，保存/设置 quake_stop，`excall.alloc`；退出 `excall.free` 并还原地震、释放 capture |
| 对话框 | `_system_dialog.ss:60–100` | 若对应 G 免提示位开启直接返回 yes；依据 `excall.is_excall` 使用对应场景；结果/加载提示保留 3000ms 后退出 |

标题本身也是演出系统使用者：`_system_title.ss:181–193` 根据演出速度设置文本窗开关时间；`:372–377` 先瞬时切入准备画面，再等待前景蒙版事件。不能把系统界面实现为与故事无关的静态图片。

**未知/矛盾**：Gameexe `:47` 的 `_system_loadload` 在当前 source 中不存在，而 `:48` 是存在的 `_system_loadsave`。暂停菜单明确直接调用 `_system_loadsave,01`（`_system_cancel.ss:193–204`），说明至少这条路径不依赖该配置名称；新增PE证据确认配置非空时按该名称查找，缺失会报错，不会自动纠正或转入内置保存窗；H正对照确认SAVE/LOAD各进入指定标签。正式暂停菜单直接farcall绕过该配置，详见系统路由补证。Gameexe `:749` 的 `LOAD_AFTER_CALL` 为空，不能因存在 `_system_load_after.ss` 就自动调用它。

## 剧情、分支与状态

### 控制流必须保留的层级

剧情文件使用标签、jump/gosub/farcall/return、条件、switch、循环、选择表达式和宏。`@HAIKEI=` 的 `=` 是宏名称组成部分（`_CL_forCLANNAD.inc:87`），不是普通赋值语法。宏可展开为多条命令及状态写入，不能按每行一个 cue 处理。

`STARTSEEN` 宏调用对象初始化、扩展效果设置、窗口默认及按钮初始化，清砂尘抑制变量（`_system_adv.inc:639–646`）；`ENDSEEN` 包含 CLOSE/CLEAR、PCM 多通道 2000ms 停止、BGM 3000ms 停止、停地震及黑转场（`:649–659`）。这些边界有副作用，不能因文本为空而删除。

特殊演出通过远调用形成共享模块，不全在 GAN 文件里。例如 `_CL_forCLANNAD.inc` 的智代连击 `:721–754 → seen9071`、风子技能 `:814–823 → seen9070/9074`、光玉 `:947–950 → seen9079`、同步小物/图像消息 `:1128–1162 → seen9080`、育儿插页 `:1187 → seen9082`、特殊春原演出 `:1201–1202 → seen9073`。完整模型需保留调用参数、共享寄存器、返回位置与异步任务，不能把这些调用仅译为“切换背景”。

### 已识别状态银行与别名

| 状态 | 原始证据 | 可确认内容与限制 |
| --- | --- | --- |
| 容量 | Gameexe `:506–508` | FLAG 2000、GLOBAL_FLAG 2000、CALL_FLAG 50；未证明这些配置与每一种 A/C/F/G/Z 银行一一对应 |
| F 工作数据 | `_CL_forCLANNAD.inc:144–232` | 选择结果 F1089、章节 F1108、日期 F1109–1112、背景/显示/坐标/人物色/窗口工作数据 |
| S 资源名 | 同文件 `:228–232,297–301` | 背景、三人物、日期等当前/暂存资源名；动态拼接后才能解析最终资源 |
| C 工作数据 | 同文件 `:314–330` | 标题闲置定时器、歌词进度、多消息 serial；`_system_adv.inc:209–214` 还有位置/缩放表 |
| G 跨路线数据 | `_CL_sys01.inc:302–351` | G0 光玉，G1–15 各路线清除，G20 周目，G21+事件，G40–45 影片/结局状态，G50–63 跨路线遭遇条件 |
| G 成就数据 | `_CL_sys01.inc:354–377` | base=101，G101–122 解除位，G123 数量；必须与平台 achievement 调用并列保留 |
| G 姓名知晓 | `_CL_forCLANNAD.inc:334–337` | G1600/1601，汐/胜平身份揭示 |
| G 系统数据 | `_system_adv.inc:231–260` | 章节已读 G1900+、READ_COMPLETE G1909、文本窗锁 G1920、演出/自动速度 G1950–1954、免提示 G1960–1968 |
| Z 既听音乐 | `_CL_sys01.inc:637–732` | 实际 MPLAY 特化宏写 Z300–345；音乐鉴赏读取同一银行（`_system_omake.ss:1114–1125`） |
| 姓名/称呼银行 | `_CL_forCLANNAD.inc:340–438` | `＊Ａ/＊Ｂ` 为主角姓/名；`％Ａ…％Ｆ` 为人物名或关系称呼，通过 `namae(...)` 运行时改变 |

原生 API 表仅证明 a/c/f/g/z 为不同 intlist（本地 `siglus_ssu/const.py:1318–1326`），不证明它们的保存、读档回滚、进程退出写盘时机。脚本中的“全局”注释和用途支持 G、Z 承载跨局元数据的判断；**普通/快速存读档的原参数H对照已确认**：A–F/S/namae_local恢复槽位值，G/Z/M/namae_global保留读取前当前值；其他回退形式仍需单独验证。不可把所有银行当作一个随槽位覆盖的字典。

日期不是装饰文字：`@カレンダー` 先 `savepoint` 再 `$calendar`（`_CL_forCLANNAD.inc:53–54`）；`$calendar` 根据篇章、月日、星期选图片和本地化文件（`_CL_forCLANNAD.ss:600–675`），含 1000ms 等待、透明度/位移事件、800ms 定时节点、2000ms 等待（`:689–718`）。日期角标由 `$disp_date` 和 DNAME_DATE 生成在对象100（`:1132–1143`）。

### 文本数据库、姓名和语言

1. `@mes(serial,name,jpn)` 实际调用 `$mes(serial,get_scene_name,get_line_no)`（`_system_language.inc:15`）；源文件内的日文和姓名实参不能代替正式译文数据库。
2. `$dbs_select` 按 `serial / 1_000_000` 选择数据库；再在列500查 serial，列50取说话者，语言列取正文（`_CL_forCLANNAD.ss:4–11,38–50,117`）。Gameexe `:513–541` 注册 text00–20、text22/23、name_replace、cgmodetbl、config_table、config_parts；21号未注册，不能直接按连续表号生成表。
3. 说话者先查 name_replace（24），根据动态 `namae` 银行替换；中文说话者再查 text23（`_CL_forCLANNAD.ss:49–112`）。正文还处理音乐符号 emoji 及姓名/称呼（`:120–377`），例如女孩/古河/渚、伊吹老师、主角姓+同学/名+君。不同路线状态会改变同一 serial 的最终显示。
4. `@名前＿渚＿女の子/古河/渚` 与各关系称呼宏修改 `namae`（`_CL_forCLANNAD.inc:358–381`）。`:386–387,411–412` 明说部分老式直接 PRINT 宏未实际使用，实际由 `$mes` 处理。原始宏与实际调用路径应分别记录。
5. `$mes_sel` 除返回本地化选择字符串，还拼接 CURRENT_STR、维护 serial/文件/行号；excall 中有排除分支（`_CL_forCLANNAD.ss:391–428`）。`$mes_par` 缓存 serial、组合姓名并用 `multi_msg` 输出（`:431–550`）。不能将选择项或多说话人段落无条件降为普通消息。
6. 语言枚举/分页位定义见 `_system_language.inc:43–74`，`$check_language` 见 `.ss:97–127`。`RET` 可按位掩码决定 R 或 PAGE，并清 CURRENT_SERIAL（`.ss:160–201`）。R/PAGE 的原生“等待/分页/历史写入”全部细节尚未执行验证。
7. 资源语言后缀由 `$filename_translate` 添加（`_CL_forCLANNAD.ss:1016–1045`）。这里西语用 `es`，而 `$check_language/$set_R_PAGE` 有 `sp`；作为源数据差异保留，不自行统一为事实。日文字幕调试 frame_action 的语言键大部分被注释（`_system_language.ss:225–245`）。

**建议/门槛**：输出文本数据时同时保存原 serial、原说话者模板、正文控制符、替换表达式、语言及源位置；使用不依赖平台的 resolver 在故事状态下求最终文本。静态 `serial → 最终中文字符串` 只能作为预览缓存，不可成为全量运行模型。

## 画面、图层、转场和时间

### 场景与对象

原作使用 `front`、`back`、`excall.stage`、`screen.effect`、对象的 child 树、order/layer、wipe_copy/wipe_erase。场景准备、切入、显示、释放是不同操作。

| 分区 | `_system_adv.inc` 位置 | 说明 |
| --- | --- | --- |
| BG base0/max10 | `:128–129` | 背景/辅助背景 |
| 立绘 base10/max30 | `:131–132` | 根据字符资源名映射人物；不是三个固定槽位 |
| FG base40/max10 | `:134–135` | 事件 CG/大图 |
| EF base50/max20 | `:137–138` | 特效、演出图、定时节点 |
| TELOP base70/max10 | `:140–141` | 字幕/调试文字 |
| DIALOG base90/max10 | `:148–149` | 对话框 |
| DATE100 | `:150` | 日期；保存配置与0–99不同，见存档节 |

这里 max 常量原注释称“最大数”，不是统一的结束索引。`$obj_initialize` 中循环上界原样使用这些常量（`_system_adv.ss:740–758`），部分区间不符合 base+count 形式；不能凭表格自动修正成“原作真实清空范围”。需结合编译后代码及调用状态判断模板残留/缺陷。

`$bg_set` 在 back 建背景、layer=-10、wipe_copy=1，并清立绘复制标志（`_system_adv.ss:528–558`）。`$chr_set` 按文件名2–3位映射角色、pose00标记抹除、特殊站位继承 front 的 X、春原变形等级追加 X0/X1/X2，设置色调曲线和 wipe_copy（`:248–370`）。`$obj_set` 根据图样数量构建四块拼接 child 或单 child，以原中心(640,480)布置；`$obj_pos` 同时动画化位置、中心与 scale，`$obj_wait` 可独立等待 all_eve（`:565–705`）。必须保留原图 pattern/cut、锚点和父子变换。

### 转场表与等待语义

`@BC00` 和 `@FG00` 定义于 `_CL_forCLANNAD.inc:90–93`。具体处理在 `_CL_forCLANNAD.ss:772–832`，都会调用 `$dat_wipe(disp_no,0,@wipe_wait_key,@actionSpeed_bg,@window_close)`；FG 额外清人物、禁日期。实际转场定义主要在 **脚本表** `_system_adv.ss`，不能把 `BC00(004)` 当作 Gameexe 的第四种特效。

| 显示号 | 原生 wipe号 | 默认毫秒 | 证据行（`_system_adv.ss`） |
| --- | ---: | ---: | --- |
| 00 | 000 | 500 | 64；旁边“0.3秒”注释过时，以赋值500为准 |
| 01 | 100 | 1000 | 65；额外参数2,6 |
| 02 | 101 | 1500 | 66；额外参数0,2,20 |
| 03 | 000 | 1000 | 67 |
| 04 | 000 | 2000 | 68 |
| 05 | 000 | 5000 | 69 |
| 06 | 060 | 800 | 70；额外参数5 |
| 07 | 070 | 1000 | 71；额外参数0,8,8 |
| 08/09/10 | 000 | 300/200/100 | 72–74 |
| 11/20 | 001 | 0 | 75,81 |
| 12/13 | 221 | 2000/3000 | 76–77；参数不同，不能仅按时间归并 |
| 14/15 | 220 | 4000/6000 | 78–79；参数不同 |
| 16 | 214 | 1500 | 80 |
| 21/30/31/50 | 000 | 200/300/500/200 | 82–85 |

`:87` 注释说以下段落本作不使用，但表仍包含方向性100/110、mask_wipe900（`_ef_ryusen03/04`）、slide200、爆炸模糊241等（`:89–111`）。是否被所有正式/调试路径引用，应由全量控制流索引判定，不能因注释而丢失定义，也不能宣称都已还原。

等待枚举定义见 `_system_adv.inc:117–120`；`$dat_wipe` 在 `.ss:47–60` 将其映射为 `wait/key_skip`：time→1/-1，none→0/0，key→1/1。显式时间参数覆盖表值，负数强制0（`:118–127`）。速度分支**实际读取 actionSpeed_ch**，normal不变/high减半/disable归零（`:130–140`），尽管调用者传入的是 background speed；原代码此差异应显式保留/裁决。

窗口需关闭时先 CLOSE（`:145–147`）；自动窗口切换逻辑已固定返回-1，不能按注释恢复为启用（`:149–159`）；最后调用原生 wipe/mask_wipe 并传全部 option（`:166–170`）。`wait=1,key_skip=1` 确定有等待意图，不足以证明在当前全局配置下任意点击都能结束。Gameexe `:202–208` 的 no_wipe/skip_wipe/no_mwnd 和原生 skip/key 合并优先级需运行对照。

`$keika00` 保存背景后“黑→原背景”两次转场，人物暂存置空；`$keika01/02/03` 也为两段切换，使用不同显示号（`_CL_forCLANNAD.ss:854–939`）。不可把“经过时间”一律译成单次500ms交叉淡化。

### GAN、属性事件与其他运动

已导出的38个GAN是资源动画集合，**不等于全部演出**。脚本还大量使用 `x/y/scale/tr/center_*_eve`、counter、frame_action、shake/quake、movie、对象复制、延时和循环。`@CC` 会启动 real counter、一次性文本异步模式和点击快进触发（`_system_adv.inc:661–675`）；等待和文本推进不能共享一个简单布尔开关。

- GAN 中 PAT_NO、X、Y、WAIT、TR、Z 字段可读取；全38文件的19,954帧里 Z 都为0，**未证明 Z 的通用运行含义**。保留原字段，不命名成已确认“深度”。GAN parser 的 TR 字节解码不等于通用对象属性的取值范围。
- TR 的正向透明度已由脚本显示/隐藏实现交叉确认：0不可见、255完整显示（`seen9070.ss:238–263,284–297`；`_CL_forCLANNAD.ss:790,822`）。blend1在脚本注释中明确为加算（`_CL_forCLANNAD.inc:1005–1020`；`_system_title.ss:774–775`）。精确色彩空间、clamp、alpha与加算公式未知。
- **负TR的入口必须区分**：日历源码先 `tr=-250` 再到255（`_CL_forCLANNAD.ss:702–709`），但新增原生/H证据表明普通TR赋值夹取到0–255。事件命名start和target走独立未夹取路径，可保留有符号值；普通getter读目标，渲染读独立current。不能从源码负值推断普通属性确实存为-250，详见属性事件补证。
- `start_gan(0,0)` 注释支持单次、`(0,1)`支持循环（`seen9077.ss:45,69`）。完成后保持末态是强推断：`seen9083.ss:53–60` 等淡入结束后再停留2400ms才发淡出，SPAPA00末帧TR255。未恢复 native 的替换/停止/卸载/保存规则。
- 白闪/红闪分别使用加算/正常blend，front与back都设置，再给tr_eve（`_system_adv.inc:596–618`）。quake的幅度/方向/循环原样传入；`$fullquake_pat` 只具体实现编号13和7，其他编号调试提示（`_CL_forCLANNAD.ss:970–984`）。

开场的已核对示例（用来约束图层模型，不能代表其他场景）：`seen9076.ss:199–214` 将 SPSCKEY00天空放(0,-480)、KEY10字幕放(395,376)、KEY20阳光放(0,-139)且加算、KEY30镜头光晕放(443,398)且加算；`:265–274` 并行开始四个GAN并显示；`:308–317` 的PSC_END显式清相应对象。KEY00运动数据把Y从0推到480，叠加初始-480最后为0。KEY10真实数据5592ms，源码5608ms注释相差16ms。BG080是独立图，`seen0414.ss:117–118` 的原直接显示行已被注释，不能用BG080替代整套天空/光晕层。

### TCC 数据恢复与尚待验证的环境依赖

Gameexe `:579` 指向 `tcdata.tcc`；本地副本在 `reference/original/config/support/tcdata.tcc`。立绘色调从 `キャラ色0…10` 映射到 TCC 编号10/11/20…25/30/40（`_system_adv.ss:344–359`）。新增补证已解出全部10条RGB LUT、文件布局、RGB上传顺序和着色器中的合成顺序，完整roundtrip及独立解析校验通过。GPU实际采样状态、行边界/舍入与像素等价仍待验证；仅整数查表不能等同完整原调色。

本地 `siglus_ssu/const.py:1744–1752,1925–1943` 的 API 表确实有 `create_weather`、`set_weather_param_type_a/b`，含数量、pattern、移动、正弦、活动时间/尺度等参数。**当前全部 `.ss/.inc` 文本搜索未找到这些 API 调用**；API 表来自解析器通用定义，不能据此断言这版雪雨由原生粒子生成。

已找到的雨场景 `seen3513.ss:637–651` 是BG082与 `PCMPLAYLOOP(rain_out/rain_in)`，`:1190–1201` 有5000ms声音渐变，未见同段雨滴生成指令。砂尘只有模板状态/抑制定义（`_system_adv.inc:182,197,646`），不能当作已启用粒子系统。雪、雨、樱花等视觉需继续以全量编译调用、资源图样、电影和原引擎画面逐项归因；可能属于图像、GAN、脚本属性循环或native，但当前没有足够证据定案。

## 文本窗口与界面

Gameexe `:766–778` 配置11个窗口，默认窗口0、选择窗口2，窗口内filter/框/阴影/描边/文字有独立层级。窗口0在原1280×960中位于(0,750)，大小1280×200，正文偏移(252,38)、22×3字、字号36、行距10、ruby9；姓名窗位于(240,-55)，大小310×60（`:787–816`）。这些是原作坐标证据，不是16:9重制设计。

窗口0/1/2开关动画type1、300ms（`:818–821,858–861,898–901`）；10号为type4、250ms（`:914–917`）。`WIN_ANM_MOD_SET/TIME_SET` 原宏将开和关的读取先后写到同一个暂存值（`_CL_forCLANNAD.inc:61–82`），可能是旧源码缺陷/依赖默认相等；不能暗中修正后称为原行为。`$size_set` 将传入字号缩放115%并取整，0恢复默认（`_CL_forCLANNAD.ss:571–590`）。

文本窗按钮包括快进、自动、重播配音、历史、锁定、菜单（`_system_messagewindow_button.ss:8–19`）。初始化当前明确显示快进/自动/重播/历史（`:69–74`）；hover监视函数存在，启动该frame_action的语句被注释（`:87–88`）。popup/lock有独立显式入口（`:170–224`），不能因为存在监视代码就让重制默认自动淡隐。

## 音频、声道、循环与淡出

| 类型 | 原始证据 | 已确认语义 |
| --- | --- | --- |
| BGM | `_CL_forCLANNAD.inc:238–241` | MPLAY→bgm.play；MFADE/MSTOP→bgm.stop(time)；MPLAYONESHOT→play_oneshot；播放与停止不自动插入等待 |
| PCM/环境音 | 同文件 `:603–615` | 每通道音量、play/play_loop、stop(time)、check、wait_key；PCMSTOP默认100ms，非瞬停 |
| 系统SE | `_system_adv.inc:623–627` | SE宏实际走pcmch指定通道；SE_LOOP/STOP/WAIT/FADEWAIT分别映射原生调用；与UI `se.play(number)`分离 |
| 配音 | `_CL_forCLANNAD.inc:51,639,650–652` | KOE携带声音号与角色号；KOE2远调用；koe_wait_key/koe_wait不同等待 |
| 角色组 | Gameexe `:462–485` | 64个角色声音配置槽；“其他”组关联018/020/022/023/025；角色音量组不等同于资源编号 |
| 混音配置 | `_system_config_sound.ss:597–617` | 总/BGM/KOE/PCM/SE/MOV分别0–255配置；还有各自onoff和BGM配音淡低开关 |
| 角色混音 | `_system_config_voice.ss:629–636,815–858` | per-character音量及启停；试听使用EXKOE路径（`:690–728`） |
| 鉴赏暂停 | `_system_omake.ss:1731–1752` | 存get_play_pos，stop，恢复用play(start_pos)，不是可直接假定的native pause |

Gameexe `:144–153` 的默认总/BGM/KOE/PCM/SE为192，MOV128，BGMFADE音量192且on；`:214` 的KOE_DONT_STOP为0。音量曲线是线性振幅还是原生非线性、配音淡低进入/退出时间、换句与skip时配音停止优先级，仍未知。

Gameexe `:1271` 配置51个BGM条目；每条有逻辑名、资源名和三个整数，例如BGM01的 `0,99999999,242553`（`:1273`）。原始数值仍保留；新增PE调用链已确认三字段依次为每声道frame的首次start、exclusive end、loop restart。51曲NWA/WAV范围与解码校验通过，两组原引擎录音验证2秒/1.5秒首轮及1秒回环。EOF、音频尾部、oneshot/seek等完整边界仍独立验证，详见音频规格。

**MPLAY是带状态副作用的宏**：`_CL_sys01.inc:637–682` 中有效特化定义把曲名映射为BGM并写 `Z[300…345]=1`。例如标题BGM30→Z300、町BGM01→Z303，末端BGM32A→Z345。`:589–634` 的另一组映射已注释，不可混入。音乐页按 `Z[300+index]` 启用按钮（`_system_omake.ss:1114–1125`），上一首/下一首也跳过未既听曲目（`:1650–1657,1805–1812`）。只提取BGM文件名会破坏鉴赏解锁。

## 输入、快进、自动与系统设置

暂停菜单切换 `syscom.read_skip_onoff_flag` 与 `auto_mode_onoff_flag`（`_system_cancel.ss:207–224`）；按钮是否可用另外查询 `check_read_skip_enable/check_auto_mode_enable`（`:374–404`）。回上一个选项调用 `return_to_sel(0,1,1)`（`:227–230`），与历史项读档不同。

配置页能调窗口/全屏、字体、演出速度、文本速度、未读快进、日期开关、滚轮推进、sleep、静音音流、wipe跳过（`_system_config.ss:440–615,1021–1273`）。全复位调用大量原生 `*_default`，然后设置G速度/免提示位和自动70/300（`:643–755`）。自动的样例预览以 `逐字等待×字数` 加最小等待建模（`:1306–1395`）；实际引擎对配音结束和等待命令的协调不能只据预览等式推定。

Gameexe默认消息速度70、nowait0（`:166–167`）；sleep0/no_wipe0/skip_wipe0/no_mwnd0/滚轮推进1/配音不断0/未读skip0/静音音流0（`:199–220`）。这些与故事临时 `script.set_message_nowait_flag`、`set_msg_async_mode_on_once`、`set_skip_trigger`、允许/禁止系统菜单是不同层。建议原输入状态中分别记录“用户模式、脚本权限、当前等待种类”，在验证优先级前不要互相覆盖。

## 存档、历史、鉴赏、进度与成就

| 功能 | 静态入口与配置 | 确认内容/未知边界 |
| --- | --- | --- |
| 手动保存 | `_system_loadsave.ss:723–733` | 覆盖/新存分别确认，再`syscom.save(slot,0,0)` |
| 手动读取 | 同文件 `:739–741` | 确认后`syscom.load(slot,0,1,1)`；附加参数的精确native语义未恢复 |
| 快存/快读 | `_system_common.ss:89–109` | 捕获缩略图→quick_save(0,0,1)→释放；quick_load(0,0,1,1) |
| 槽位 | Gameexe `:419–447` | 普通100、快速3、END0、INNER6、history100、SEL1；缩略图240×180,type0 |
| 存档元信息 | `_system_loadsave.ss:801–803,855–922` | 保存消息、年月日时分、缩略图、标题、最新槽；不是只有serial/消息下标 |
| 回溯历史 | Gameexe `:1213–1222`；`_system_bklog_load.ss:7–16` | 绑定自定义load按钮，确认后`msg_back_load(0,1,1)`；历史配音按钮另有配置 |
| 对象保存 | Gameexe `:614–631` | 共101对象；000–099显式USE/SAVE=1，100保留原生默认USE/SAVE=1；H已确认100的被测属性恢复，child/事件/counter等内容仍待验证 |
| CG鉴赏 | Gameexe `:584–585`；`_system_omake.ss:189,288–324,731–745` | `mode.cgm`与1000CG标志，cgtable取看过比例/按名标志，任一变体见过便启缩略图，只显示看过变体 |
| CG名映射 | `_system_omake.ss:791–834` | cgmodetbl数据和变体序号；FGNG17C缺番改D等特殊规则，不能按字母连续补全 |
| 音乐鉴赏 | 上节MPLAY/Z | 与CG标志分离，暂停/seek/连播另有状态 |
| 进度确认 | `_CL_forCLANNAD.inc:1168–1181`；`seen9035.ss:23–26,43,72` | 旧进度保存例程已并入一般对话框；seen9035,00仅return，01/02显示结果/加载提示，不能仅凭名字宣称另有全局存档文件 |
| 成就 | `_CL_forCLANNAD.inc:1208–1215`；`_CL_sys01.inc:354–377` | 首次解除写G位、计数+1；计数21时触发全部场景平台成就；各路线还有直接steam.set_achievement调用 |

最后一项的具体平台调用例子为 `seen6514.ss:714` 的 `ACH_NAGISA`、`seen6803.ss:650` 的 `ACH_TRUE_END`、`seen6900.ss:63` 的 `ACH_PROLOGUE`。保留原标识和本地解除状态，平台桥接应是独立接口。跨平台重制如何替换Steam属于新设计，不由原引擎证据决定。

未找到可证实的通用“剧情回想选择器”正式入口。`_system_common.inc:10–11` 的“回想中/回想标志”是注释掉的模板，CG鉴赏和影片/结局标志不等于可重播任意路线。不能把一个注释中的回想功能列为本作已恢复子系统。

## 原生 primitive 与明确验证门槛

以下是本地恢复的语义边界。识别命令名、参数和调用点不等于恢复其算法。

| 类别/primitive | 已有证据 | 未知与完成门槛 |
| --- | --- | --- |
| `wipe/mask_wipe` 的全部编号与options | 包装表/时间/等待参数 | 每种有效使用编号需原图前/中/后帧对照；001/060/070/100/101/214/220/221/241/900等不能统一当交叉淡化；包括mask对齐、方向、合成层、copy/erase与低order |
| 属性 `*_eve` / `counter` / `frame_action` | 时间与速度参数、并行调用、real型入口 | speed枚举曲线、负TR裁切、启动首帧、同属性覆盖、real与普通时钟、快进/失焦/excall时钟、wait_key优先级需对照 |
| GAN | 38份数据、字段与脚本启动/清理点 | Z含义、坐标叠加/锚点、完成保持/停止/重开、循环边界、保存恢复；不能仅渲染第一帧就标完成 |
| TCC色调 | 全10条RGB LUT、上传/合成顺序及坐标常量已恢复 | 每次draw有效状态、邻行滤波/舍入和像素对照仍待验证 |
| 环境粒子/天气 | 通用API表；当前source无weather调用；有雨背景/环境音 | 全量有效调用与资源依赖归因，至少雪/雨/樱花各核一处；确定是native、脚本、GAN、静态图还是电影；native算法若使用须另恢复 |
| `shake/quake/effect` | 配置表和脚本强度/方向参数 | 方向编号、波形、终止相位、屏幕与对象叠加、filter范围/clip/边缘像素 |
| `bgm/pcmch/koe/mov` | 声道、资源、淡出参数、等待差异 | BGM三字段已恢复并有有限H回环对照；seek边界、跨fade替换、语音停止/ducking、PCM循环、配音结束与auto协调；电影阻塞/skip和音画时钟 |
| `syscom.save/load/*load/return_to_sel` | 槽数、入口、元信息、对象SAVE范围 | 普通/快速H已确认银行合并和被测front/back/对象100字段；call栈、任务/声音、read/CG触发和其他回溯仍待原版对照 |
| `R/PAGE/multi_msg/koe_*wait` | 宏调用及数据库内容 | 翻页、历史单元、文字异步、声音绑定、点击吞入/重入、未读skip的优先级 |
| 系统场景/配置 | 可见有效配置与直接farcall | SAVE_SCENE缺名、LOAD_AFTER空、重复配置的覆盖规则、语言sp/es差异、模板代码可达性/编译后差异 |

必须先完成副作用与持久化边界：**MPLAY既听写入、姓名/称呼运行时解析、G/Z跨路线状态、CG表变体、TCC色调、特殊wipe、天气视觉归因**。尚未恢复的功能应进入明确的unsupported列表或原生替代规范，不能静默忽略后称“演出还原完成”。

## 面向后续数据模型的建议（不是原事实）

为 `reconstruction.md` 提供以下最低保真要求，而不在本文件确定新架构：

1. 保存原始指令/表达式及宏展开链、源文件/行号、原serial、标签、参数缺省值、编译配置身份；未知命令不得丢失。每条指令关联 `read/write/call/start_async/wait` 副作用。
2. 状态地址采用 `{bank,index}`，姓名采用独立键。银行持久化策略要可显式配置，待验证后确定。原始别名、动态下标与中间表达式应可回溯。
3. 图像状态保存 scene(front/back/excall)、object路径、parent、order/layer、pattern、pos/center/scale、raw_tr、blend、TCC编号、copy/erase、事件轨道。运动状态含任务ID、起点/目标/时间/插值/等待策略，不能只保留最终背景。
4. 文本保存speaker/body模板、语言、替换状态、窗口、样式、分页、多消息、typed进度、voice绑定与已读身份。音频保存bus/channel/角色组、资源ID、raw循环字段、raw播放位置及未完成fade。
5. 快照范围涵盖指令游标、调用栈、银行、姓名、两面场景、异步任务、时钟、输入等待、声音、文本窗口；元数据(profile)与槽位(snapshot)关系需单独规格，禁止从G字母猜实现。
6. 验证记录建议使用以下可机读形式，供后续工具生成；本文件的JSON是**设计示例**，不是已产生的运行证据：

```json
{
  "case_id": "transition.bc00.04",
  "source": {"file": "_system_adv.ss", "line": 68},
  "evidence_kind": "static_source",
  "expected": {"native": "wipe", "id": 0, "duration_ms": 2000},
  "runtime_verified": false,
  "unresolved": ["global_skip_priority", "pixel_compositor"],
  "status": "parameters_recovered"
}
```

建议验收分成“资源已提取、参数已恢复、控制流/副作用已解析、原生语义已对照、重制回放已验证”五个独立状态；38 GAN或全部剧情句子已导出只能满足其中部分。原1280×960坐标保持在证据数据中，16:9拓展/重绘规则另按新设计实施并保留映射。

## 审计结论

系统包装、重要配置、脚本级转场参数、图层/文本/音频入口、跨路线标志与解锁副作用已有可追溯静态证据，足以定义全量解析器的输入要求。当前仍缺原生 primitive 的若干算法与运行边界；特别是TCC的GPU像素边界、特殊转场、天气归因、其他回退合并和跳过优先级，不应在完成验证前被记为已还原。本文件没有宣称完整路线执行覆盖或原引擎像素级等价。
