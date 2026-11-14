# 原生语义验证计划

版本：1；建立日期：2026-11-14。依据：[原系统审计](original-engine.md)、[重制设计基准](reconstruction.md)。本文件定义验证规格；原引擎实验由独立探针执行并关联账本，不将静态参数、命令名称、解析器profile或设计建议写成已观测行为。

## 状态、优先级与完成规则

稳定用例ID使用 `VE-领域-三位编号`，后续不复用、不因更换fixture或优先级而改名。每个ID可有多个 `variant`，variant保存明确参数，不以“同类已测”代替覆盖。本文件保留完整验证规格；各子项的实际进展见 [问题处理账本](resolution-status.md)。已有有限T/H证据的variant单独验收，其余维持designed，重制实现验收仍未完成。

| 优先级 | 含义 | 放行条件 |
| --- | --- | --- |
| P0 | 影响指令绑定、分支/状态、通用时序、合成或存档，可能污染后续全量设计 | 已使用范围内完成原版语义观测与规格裁决；未完成时只保留原指令/参数和显式unknown，禁止依赖猜测继续量产迁移 |
| P1 | 影响特殊演出、系统界面或某类资源 | 在迁移首个依赖场景前完成；可独立于不依赖该特性的场景推进 |
| P2 | 当前仅见模板/未证明可达、边缘兼容或未使用字段 | 先做可达性归因；证明未使用可登记unused，不等于算法已验证；一旦发现正式路径使用即提升优先级 |

状态只能按证据变化：`designed → fixture_ready → captured → specified → implementation_checked`。遇到资料缺失记 `needs_fixture`，观测与源码不同记 `conflict`，结论被新证据否定记 `reopened`；这些状态不等于完成。`unused` 必须附完整引用/动态引用审查范围，不能由一次grep无命中或模板注释直接得出。

`captured` 仅表示原版样本已取得；`specified` 需要结论、适用范围、原始证据、反例/误差以及对源码矛盾的裁决；`implementation_checked` 另需在重制验证模式重放并比较。记录经独立复核后即可验收，不要求重复运行没有差异的全部样本。任何新重绘素材的审美验收不计入原生语义验收。

本次计划对应的静态模型基线见`reference/model/foundation-status.json`：239文件、314,390行，227 typed_ast、11 inc定义、1 syntax_ast_unbound；1778条raw/expanded迁移引用观察均resolved，不能作为唯一运行调用数。资源另有14个缺失静态名称和166个动态表达式，不能混成“所有引用已完全解析”。精确来源指纹见[覆盖快照](coverage.json)的`source_model_fingerprint`字段；`integrity_ok=true`、`full_faithfulness_ready=false`、开场`original_runtime_comparison_complete=false`。新增证据包括双名adapter后的228SS有效绑定、全228场景DAT对应检查，以及原引擎H实验；具体范围以账本为准，不能将局部variant升级为整项完成。

## 通用执行协议

### 两类证据，分别标记

**N：原版自然路径**。从隔离的官方版测试profile及已知存档进入真实剧情/菜单，用输入日志复现；记录入口、选择、配置、前置profile文件哈希和源位置。当前用户旧版的备份存档不能直接作为官方版语义fixture。

**H：原引擎最小探针**。后续在独立实验副本中，用同一原引擎执行最少的已绑定指令及已知资源；保持官方安装及原始源码不变。探针源码、编译器身份、profile、全部改动及输出哈希进入记录。必须先通过 `VE-BUILD-001/002` 规定的绑定核对；未建立兼容探针时该variant保持needs_fixture。H只能证明该实验调用的语义，不能证明对应探针在正式游戏可达；至少一个N样本用于核对实际使用的宏/配置组合。

静态编译比较用 **T** 标记，不能伪装成N/H运行结果。N观察不依赖最小探针编译成功，可独立采集。不能只选择“编译报错最少的profile”就称其为原版环境。

### 每次运行必须固定并记录

1. 原引擎可执行文件、Gameexe及依赖资源的SHA-256；游戏版本/启动方式、语言、实际1280×960内容区、显示刷新率、录屏帧率/丢帧、音频采样率/延迟、窗口/全屏、平台与兼容层版本。
2. 初始profile/存档的原文件哈希、配置页照片和选择日志；每个variant从同一隔离基线的副本开始。跨会话行为另做进程关闭/重开，不把“同进程读档”当成持久化证明。
3. 输入按事件记录：单击/按下/抬起/滚轮/失焦/打开菜单，采用相对明确视觉或音频标记的时间；记录输入时刻与可观测响应时刻。未知快捷键先通过原版UI/配置确认，不能预设Ctrl/Space/Enter彼此等价。
4. 视频、无损音频、源位置/serial、固定采样时刻截图、操作日志、观测表、误差与失败原因。读取不到内存状态时，使用分支结果、资源名、已听/CG按钮和存档元信息作为代理，并标注proxy，不能伪造内部变量数值。
5. 默认variant关闭自动/快进，演出速度normal，保持原配置的no_wipe/skip_wipe/no_mwnd等值；随后单因素改变，再运行交互组合。界面禁止保存/跳过/弹菜单也应记录，不能把强行调用的H结果当作N允许的行为。

建议证据保存在 `reference/verification/<run_id>/`，体积较大的视频、音频、profile不进入Git；可提交的用例规格只引用其哈希与摘要。此路径是后续产物约定，本次没有建立或采集这些资料。

### 采样与比较

- 时间事件至少记录开始前一帧、首个变化帧、25%/50%/75%、最后变化帧及结束后一帧；0ms/短于一帧事件记录命令顺序和可见帧，不能由录屏“没看到”证明未执行。
- 固定输入分别放在事件开始前、约25%、结束前一帧、结束后一帧；长按另记down/up，检查同一输入是否跨多个等待或推进下一句。
- 音频以波形/RMS包络与相关性寻找播放、循环、停止、淡低和seek，不用扬声器听感推断字段单位。区分录音链延迟与引擎调度时间。
- 对照原算法时优先用原资源或H的已知色块/网格；不得拿新重绘图片的像素差异反推原blend/TCC。原作色彩管理和滤镜状态应固定。
- 以下容差是**验收方法建议**：视觉/输入边界落入原版多次运行的测量区间，最大额外放宽为一录屏帧加已测采集误差；音频按采样/缓冲误差给区间。发生系统性偏移先查时钟/采集链，不能随意放大容差。逻辑分支、银行地址、解锁/回退结果、对象存活与输入是否消费必须精确一致。

## Fixture目录与准备门槛

这些是待建立的定位规格，不是已经存在的原版存档。每个N fixture升为fixture_ready前必须有可重复操作日志和基线profile哈希；路线尚未抵达时明确缺fixture。

| Fixture | 定位与前置内容 | 可复用观测 |
| --- | --- | --- |
| F-OPEN | 标题新游戏→`seen0414.ss,#Z00`；姓名初始`:13–14`；天空`:111–142`，serial00000260/00000290/00000320；CG切换`:139–170` | 并行GAN、固定/可跳等待、音频fade、0.5/2秒转场、称呼、窗口恢复 |
| F-CALENDAR | F-OPEN继续至`seen0414.ss:241`的`@カレンダー`；篇章/日期由`:26–30`设置为学园篇4月14日周一/SDTA0414 | 保存点、负TR、属性事件、日期对象100 |
| F-CC | 在`seen0415.ss:347`、serial00004410前建立存档；命令为CC+mes+BUP_TIME(CGSH23,1328)+RET；记录到达选择 | 文本异步、点击trigger、配音与立绘时点 |
| F-NAME-TCC | `seen0415.ss:1973–2022`对应分支；夕明/夕暗/基本色以及`:2018–2020`的渚名称/称呼变化 | TCC、姓名状态及load回退 |
| F-MULTI | `seen3418.ss:513–514`，serial02009900/02009910；建立前后两个N检查点 | 多说话人、分页、语音/历史单元；四槽variant另用H |
| F-RAIN | `seen3513.ss,#Z00:637–655`，BG082，rain_out/rain_in；另`:1190–1201`的5000ms播放/停止 | PCM替换/循环/淡出、雨视觉归因 |
| F-GALLERY | 标题CG/音乐菜单；`_system_omake.ss,#Z00/#Z10`；一份未解锁、一份明确解锁目标项目的profile | cgtable、曲目Z、seek暂停、菜单配置 |
| F-ROUTE | 原版合法路线存档，分别位于首次平台/本地解除前后；例`seen6514.ss,#Z01:714`、`seen6900.ss:63`；记录全部前置标志代理 | G跨周目、成就幂等、重新开始/读档/进程重启 |
| F-END | 根据全量调用图建立进入`seen9083.ss`字幕演出、`seen9081.ss`电影演出的N入口；不得只跳到定义所在文件 | GAN保持/循环/清理、movie等待、字幕和音画时钟 |
| F-HARNESS | H参数化实验场景：清楚标号的色块/网格、两个缓冲、父子节点、两个声道、带来源的真实宏 | 缺少可控自然路径时的原生参数矩阵；每个variant记录实际探针源码 |

## 编译、配置与基础语言

### VE-BUILD-001 — profile命名兼容性（P0，T；N/H复核）

**证据**：`_system_language.ss:223`为`key.clear`，`:247`为`key.next`；本地`siglus_ssu/const.py:2547,4718,23963`与`:6875–6876…21818–21819`存在profile差异。静态表中profile0/1/10的keylist code3/5命名为`__clear/__next`，2–9为`clear/next`。主模型当前报告profile0无法绑定223行clear，不能据此认定游戏使用哪个引擎版本。

**执行**：T保存原文件哈希，用固定工具版本对profile0–10逐一编译同一最小clear/next例与原模块，收集完整诊断、绑定form/code/签名；与随包compiled中的相应调用及上下文核对，不修改原源码。若需兼容别名，仅在显式adapter或实验输入内实现，并记录before/after。N以标题启动的多语言frame_action和0键路径核对键消费；H在兼容绑定建立后分别调用clear/next。

**观测/实现边界**：记录名称差异、opcode是否相同、read-flag/签名/调用约定是否相同，以及键状态前后变化；“某profile能编译”与“原版此primitive运行语义一致”分开。禁止全局静默重命名后掩盖原诊断。

**验收**：每个profile诊断可重现，源行→绑定/原compiled调用证据齐全，adapter适用范围明确；若无法确定原profile，保持engine_profile=unknown并记录有限兼容映射，不能标“已识别原引擎版本”。依赖：H类输入实验使用此前提；N自然记录可先做。

### VE-BUILD-002 — 源码、宏、编译数据与模板可达性（P0，T/N）

**证据**：`_system_adv.inc:25–26`的模板警示；`_CL_forCLANNAD.inc:87`含`=`的宏名；`_CL_sys01.inc:589–682`有注释旧定义与有效副作用定义；源码与`reference/original/scripts/compiled/`均在本地。

**执行**：T固定定义顺序/包含环境/编译profile，比较代表模块的规范化调用、标签/返回、参数、read标志和数据引用；不能因源行号、符号名或容器头不同直接要求字节一致。对全部动态/未绑定引用列明表达式与状态依赖。N记录F-OPEN/F-GALLERY真实调用结果，区分模板中存在与正式路径实际使用。

**观测/边界**：预处理展开链、重载选择、注释排除、源码/compiled差异、未证明可达代码；未知native仍保留原调用。**验收**：所有不一致有稳定诊断与来源，任何“unused”有全量静态引用+动态依赖范围说明；编译成功不升级为运行等价。

当前模型的四个`RAW_UNMATCHED_OPEN`位于`_CL_forCLANNAD.inc:834,837,839,842`，宏可跨定义产生/消费界定符，应核展开结果而非直接补括号。14个缺失资源名称/166动态表达式逐条附有效调用来源与可达性；GAN默认图`MN_SLA_XD00`缺失、STMCMB01默认图中65–69号pattern缺失分别关联VE-GFX-006/007，先查运行时绑定贴图，不直接宣判正式游戏缺资源。

### VE-VM-001 — 表达式、银行、缺省值与分支语义（P0，T/H/N）

**证据**：`_CL_forCLANNAD.ss:8–11`整数除法选择DB，`:470–501`计数/列表访问；`_system_adv.ss:64–85,130–140`的连续case；`_system_adv.inc:188–260`银行别名；Gameexe`:506–508`容量。

**执行**：T建立实际使用运算符/类型/缺省值清单。H用无副作用标记输出测试正负整数除法、比较、短路与优先级、连续case是否贯穿、未初始化局部/列表、调用参数/返回/递归栈、仅在正式源码实际使用时的边界/溢出；每项一变量。N以F-OPEN数据库选择、转场速度和F-MULTI输出校对。

**观测/边界**：原银行地址不可合并；未初始化值不能由Rust默认值替代为原事实。**验收**：每个已用表达式类别有明确规格/样本；模板异常的“修复”与兼容原行为分开；未使用的危险边界不必人为扩展为正式功能。

### VE-CFG-001 — `_system_loadload`缺失入口（P0，T/N）

**证据**：Gameexe`:47–48`的SAVE_SCENE=`_system_loadload`,00，LOAD_SCENE=`_system_loadsave`,00；`_system_cancel.ss:193–204`直接farcall`_system_loadsave,01`。

**执行**：T检查完整包/compiled/module表是否确无loadload，保留拼写。N从标题与故事分别使用原版提供的保存入口、暂停菜单save、已确认的保存快捷入口，记录每次进入的界面/slot结果；入口不可用也是结果，不强造快捷键。区分配置路由和直接farcall。

**观测/边界**：是否走缺失配置、引擎内置回退、不可达或外部注册；在未有证据时重制路由只明确实现已确认入口。**验收**：每条用户可达保存路径有操作和结果，缺名的正式影响得到裁决；不能自行改名后称原配置已解析无误。

### VE-CFG-002 — 重复配置、语言码与空hook（P1，T/N/H）

**证据**：Gameexe字体覆盖`:161–163,1360–1363,1514–1517`；LOAD_AFTER_CALL`:749`为空；`_system_load_after.ss:1–9`；`_CL_forCLANNAD.ss:1018–1044`资源语言es与`_system_language.ss:97–127,172–177`的sp差异。

**执行**：T保留全部重复赋值及顺序。N分别记录受支持语言的实际字体、资源后缀、回读行为；未提供该语言的原版环境记needs_fixture。H用可见标记测试重复配置优先级、空hook和缺省值，只对已存在接口实验。

**观测/边界**：语言ID、DB列和资源后缀不共用一个猜测映射；读档后不自动运行未注册hook。**验收**：有效配置生成规则与语言支持范围有原版证据；不支持的locale保持显式不支持，不能借 fallback 得出sp=es结论。

### VE-CFG-003 — 初始化循环与被注释的UI监视（P1；未使用variant可P2，T/N/H）

**证据**：`_system_adv.inc:128–150`base/max；`_system_adv.ss:713–758`的初始化循环；`_system_messagewindow_button.ss:43–88`中自动frame_action启动被注释；`_system_common.inc:10–11`的回想宏也是注释。

**执行**：T比较有效compiled中的循环上界与callback注册；查所有调用。N在F-OPEN进入/离开菜单、移鼠标至文本窗上方/下方，检查按钮自动显示、锁定和残余对象；H在各分区放可识别节点后调用原初始化函数。

**观测/边界**：确切被清的object集合、按钮监视是否真的注册；回想只有证明正式入口后才纳入功能。**验收**：解释base/max语义与空区间，不按推测改base+count；默认UI行为与实际注册一致，模板特性明确归类。

## 时序与输入

### VE-TIME-001 — 并行任务、real时钟与首末帧（P0，N/H）

**证据**：`seen0414.ss:111–140`的900/6250/2500ms等待及音乐淡出；`seen9076.ss:265–274`并行GAN；`_system_adv.inc:661–675`real counter与异步文本；`_system_config.ss:1321–1335`预览计时。

**执行**：N在F-OPEN无输入录完整天空和MFADE2500+TIMEWAIT2500；H同时启动普通/real counter、属性事件、GAN、音频fade并设独立时间标记，各自完成后只等待其中一个。再加入不同长度的前置等待。

**观测/边界**：同一逻辑区间是否重叠、首帧执行时刻、任务完成与脚本解除阻塞的先后、real/普通时间关系。**验收**：记录出的任务起止与等待依赖可构成因果图，后续调度器不能累加并行fade和等待；每类时钟独立规格，不预先认定都用同一个wall clock。

### VE-TIME-002 — 点击、wait_key与全局快进优先级（P0，N/H）

**证据**：`_system_adv.ss:47–60,166–170`的wait/key_skip；`_system_adv.inc:117–120`；Gameexe`:166–167,202–220`；`_system_cancel.ss:207–224,374–404`。

**执行**：F-OPEN的TIMEWAIT900、TIMEWAIT_KEY6250、FG00(004)分别无输入/单击/按键/长按；H对wait none/key/time三类覆盖。矩阵包含read_skip开关、既读/未读、skip_unread、skip_wipe/no_wipe、auto，先单变量再必要交互；输入放在25%与结束边界。记录快捷输入的实际UI映射。

**观测/边界**：补全文字、跳过等待、结束转场、下一句推进是否分别发生，输入是否被消费/延续，多个并行任务是否各自快进。**验收**：形成明确优先级表，覆盖等待种类×输入模式的已用组合；不能由key_skip=1推出任意配置均可点过，不能用一次点击无响应推出不支持。

### VE-TIME-003 — 演出速度与实参未使用（P0，N/H）

**证据**：`_system_adv.ss:118–140`实际取actionSpeed_ch，setting参数被注释；`_system_title.ss:181–193`另取actionSpeed_mw；Gameexe窗口开关时间`:818–821`。

**执行**：H用同一dat_wipe调用，分别只改变ch/bg/fg/mw设置，再测试normal/high/disable；显式time为0、正数、负数。N从配置页进入F-OPEN，比较2秒FG、500msFG、文本窗开关。

**观测/边界**：默认值与显式覆盖顺序、整数除2舍入、速度0ms时是否仍刷新场景。**验收**：以实际读取的设置驱动包装层，独立定义窗口速度；不得按形参名称“纠正”成背景设置后称兼容原作。

### VE-TIME-004 — 文本异步与skip trigger的作用域（P0，N/H）

**证据**：`_system_adv.inc:661–675`的set_msg_async_mode_on_once/set_skip_trigger、stock_delay；`seen0415.ss:347`同一行CC/mes/BUP_TIME/RET。

**执行**：F-CC无点击、揭字中单击、1328ms前后单击、持续输入四变体；H加两段不同delay的BUP_TIME、紧接下一个R和下一条普通消息，保证独立立绘标记。

**观测/边界**：消息和立绘是否并发、stock_delay计算、点击加速持续到哪个R、一次性模式是否泄漏下一条。**验收**：给出trigger开始/清除点和输入门控，不将其实现为全局永久skip或强制串行等待。

### VE-TIME-005 — excall、暂停菜单、失焦与最小化（P0，N/H）

**证据**：`_system_common.ss:16–45,54–83`明确保存/停止quake；其他时钟无同等脚本操作；`_system_config.ss:643–734`有sleep等设置。

**执行**：F-OPEN天空、F-RAIN循环环境声、F-CALENDAR事件中分别尝试打开菜单，停留3秒后返回；同处失焦/最小化3秒。被禁止的时刻记录权限；H对普通/real counter、GAN/eve、BGM/PCM/KOE同时加标记，以sleep0/1复测已允许组合。

**观测/边界**：各类时钟/音频是否停、是否追赶、是否重启，capture是否包含窗口/特效；保留菜单内时钟。**验收**：逐任务类型给暂停策略，而不是“游戏统一暂停”一句话；恢复画面和声音不无依据地前跳。

## 合成、对象与资源

### VE-GFX-001 — front/back、disp与wipe_copy/erase（P0，N/H）

**证据**：`_system_adv.ss:528–558`建back背景并清人物copy；`:324–360`立绘erase/copy；`_CL_forCLANNAD.ss:772–832`BC/FG顺序；`_system_common.ss:116–146`excall wipe。

**执行**：N在F-OPEN人物CG切换及菜单返回逐帧观察。H给front/back不同标号色块，在disp、瞬时wipe、普通wipe前后单独切换copy/erase及创建顺序；包含只写属性未disp、重复disp、空back和with_low_order参数。

**观测/边界**：何时可见、哪些对象转移/继承/删除、父子复制、窗口是否参与、同帧提交顺序。**验收**：以节点存活/缓冲归属和像素证据建立场景提交规则，不能把front/back合并成唯一背景后掩盖差异。

### VE-GFX-002 — object order/layer、父子继承与裁剪（P0，N/H）

**证据**：`_system_adv.ss:550–552`背景layer-10；`_system_omake.ss:201`set_clip；Gameexe`:604,766–778`excall/order及窗口层；`_CL_forCLANNAD.ss:1101–1104`字幕order。

**执行**：H用相互覆盖且有唯一颜色的根/child、不同order/layer/相等值、剪裁框，放在文本窗和filter前后；改变父属性与子属性一次一项。N核对F-GALLERY滚动剪裁、F-OPEN光晕和文本窗遮挡。

**观测/边界**：比较键次序、同序号稳定次序、parent限制、坐标/alpha继承、clip是否变换、excall与screen层关系。**验收**：恢复一张可测试的排序/继承表，含负layer和同键情况；不能把对象编号当全部Z序。

### VE-GFX-003 — 坐标、中心、scale与图块定位（P0，N/H）

**证据**：`_system_adv.ss:591–637,674–691`图块与center/scale操作；`seen9076.ss:199–214`天空/阳光/光晕坐标；`seen9081.ss:91–92`电影scale2000。

**执行**：H画带中心/四角标记的单图与多图块，分别改pos、center、scale、父子变换、负坐标、资源内offset，测试1000/2000等原参数；N跟踪F-OPEN天空边缘及光晕轨迹。先在原1280×960测，16:9是后续单独映射。

**观测/边界**：scale单位、变换顺序、中心符号、图块局部offset/裁切、整数取整。**验收**：原坐标到屏幕定位有可计算公式和点测，原数据保留；不以16:9拉伸是否好看来裁决原变换。

### VE-GFX-004 — 有符号TR与属性插值（P0，N/H）

**证据**：`_CL_forCLANNAD.ss:702–709`从tr=-250到255；`seen9070.ss:238–263,284–297`0↔255显示/隐藏。

**执行**：F-CALENDAR记录部件首次可见及包络；H同色图块用raw_tr=-250/-1/0/1/128/255/256，分别恒值和到255/0的事件，覆盖源码实际使用的speed；测试事件中途被新事件/直接赋值覆盖。

**观测/边界**：储存值、插值曲线与渲染夹取的先后，延迟、首末采样与事件check/wait完成。**验收**：支持raw有符号轨迹，明确渲染边界；不能把负起点先变0使淡入时长改变。GAN字节TR与object.tr分开。

### VE-GFX-005 — 加算、普通alpha与filter顺序（P0，N/H）

**证据**：`_CL_forCLANNAD.inc:1005–1020`blend1加算；`_system_adv.inc:596–618`白/红flash；`:678–690`filter；`seen9076.ss:203–214`阳光/光晕。

**执行**：H对已知RGB/alpha图块，叠在黑、灰、白、饱和底色上，用blend0/1、不同TR及filter，采样中心和透明边缘；N在F-OPEN及`seen0415.ss:202`sepia段核对。

**观测/边界**：straight/premultiplied、源alpha/TR参与方式、clamp、gamma/线性、tonecurve/filter/加算次序、effect begin/end_layer。**验收**：所有实用blend/滤镜组合有数值样本支持；不能仅靠“看起来更亮”命名公式。

### VE-GFX-006 — init/create/change_file/free与多cut（P0，N/H）

**证据**：`_system_adv.ss:565–654`单cut与四cut分支；`seen9076.ss:308–317`init清理；原脚本使用change_file、load_gan、start_gan等独立操作。

**执行**：H先设置非默认pos/center/TR/layer/blend/child/GAN，再逐项init/create/change_file/free并读可见标记；同资源用1/多pattern及缺失pattern，资源失败另标结果。N核对F-OPEN PSC_END与后续CG无残留。

**观测/边界**：哪些状态重置/保留、load_gan是否换贴图、create的disp参数、子节点寿命、get_pat_cnt与get_size取谁。**验收**：生命周期状态表完整，运行时贴图不被GAN默认图名静默替换；模板四cut路径仅在实际使用范围实现并明确范围。

### VE-GFX-007 — GAN帧边界、保持/循环/覆盖与Z（P0；无使用证据的非零Z为P2，N/H/T）

**证据**：38份GAN的PAT/X/Y/WAIT/TR/Z；`seen9077.ss:45,57,69`单次/循环；`seen9083.ss:53–68`淡入后停留再淡出；KEY10数据5592ms与`seen9076.ss:202`注释5608ms不同。

**执行**：N用F-OPEN/F-END记录首帧、WAIT边界、完成后停留和显式init；H对SSHREN00的单次/循环、中途start新set、停止/重开、坐标与pattern=-1叠加，检查首轮/循环接缝；T比较5592/5608差异的原compiled等待值。非零Z只在可绑定实验中单独探测，不能外推到全零原作样本。

**观测/边界**：离散采样/是否隐含插值、图块空态、last state、循环重置、相对/绝对坐标、贴图绑定、Z是否影响当前渲染。**验收**：已用set每类边界有证据，注释/数据冲突明确采用依据；全零Z可保留unknown字段，不能写成已恢复深度。

### VE-GFX-008 — shake/quake、effect范围和结束相位（P1，N/H）

**证据**：Gameexe`:1238–1261`effect/shake/quake；`_CL_forCLANNAD.ss:970–984`只具体实现shake13/7；`seen0414.ss:460–463`FULLQUAKE_PAT013→STOP。

**执行**：N截F-OPEN后续震动；H用棋盘边框，分别调用实际配置的shake/quake、start_wait/nowait/loop/end及screen/object/effect叠加；菜单期间与关闭后的行为关联VE-TIME-005。

**观测/边界**：编号/波形/幅度方向、次数/终止参数、残余偏移、边缘填充、作用层、是否阻塞。**验收**：已用编号及参数有轨迹与停止规则；未实现编号不能由原函数的调试提示补造效果。

### VE-GFX-009 — TCC文件、曲线与合成顺序（P0，T/N/H）

**证据**：Gameexe`:579`、`config/support/tcdata.tcc`；`_system_adv.ss:344–359`颜色状态→10/11/20…25/30/40；F-NAME-TCC的夕明/暗/基本色。

**执行**：T保留二进制哈希、验证文件结构候选和每通道表长度，不能把解析成功当视觉验证。N同一人物在原夕/基本场景采样。H将RGB灰阶/单通道ramp分别设曲线10/11/20/25/30/40，再与alpha/filter组合；确保输入和capture色彩空间已记录。

**观测/边界**：曲线索引、通道排列、查表/插值、超界处理、应用在纹理/混合之前还是之后。**验收**：所有已使用曲线有结构校验，代表曲线有RGB采样和组合验证；未恢复前保留raw编号及二进制依赖，不能用经验调色替代为原事实。

### VE-GFX-010 — 雪、雨、樱花等视觉来源归因（P1，T/N；确认native后H）

**证据**：`seen3513.ss:637–655`仅BG082与雨声；`_system_adv.inc:182,197,646`砂尘模板变量；本地API表有create_weather/type_a/type_b，但当前源码文本未见这些调用。

**执行**：T从全量有效调用/动态资源、图片cut、GAN、影片和compiled操作码反查每类代表片段。N录F-RAIN静止停留与镜头切换；雪/樱花先建立具体源入口和fixture，缺入口记needs_fixture，不能凭剧情文字定位完成。若证明native，H再逐项改变cnt/pat/move/sin/real_time等实用参数。

**观测/边界**：是否真正运动、是否烘焙在图/影片、随机种子与重开分布、循环、暂停、层级；同名雨声音不构成雨粒证据。**验收**：每个已用环境视觉有明确生成者/资源/生命周期；只有证明native才进入对应算法实现，静态效果无需强行新增粒子。

## 转场算法矩阵

所有wipe用例均依赖VE-TIME-002/003及VE-GFX-001。H输入采用不同标号的前/后棋盘和纯色，先用原1280×960；按源码的 **显示号、原生号、完整option数组、时间、wait/key_skip、窗口状态** 定义variant，而非只按原生号归并。正式N使用点由全量模型反查，未证明使用的表项保留P2，不靠`:87`注释直接裁掉。

### VE-WIPE-001 — 000/001与0ms提交（P0，N/H）

**证据**：`_system_adv.ss:64,67–69,72–75,81–85`；F-OPEN的FG00(004)和(000)。**执行**：H复现全部不同duration与001的0ms，再测试同帧前后命令及窗口关闭；N取F-OPEN两个FG。**观测**：是否为交叉淡化、亮度/alpha曲线、001是否仅交换、提交/等待结束帧。**实现/验收**：原生号与显示号分别存，0/500/2000等数值按来源保留；每种算法与0ms顺序有帧证据，不能用注释“0.3秒”覆盖实际500ms。

### VE-WIPE-002 — 100/101/110方向族（P1；模板未用variant为P2，N/H）

**证据**：`_system_adv.ss:65–66,93–100`；N候选`seen0416.ss:43`的BC00(002)，须记录到达条件。**执行**：H按显示号01/02及58/59/56/53/52/51/54/57逐一运行原option，另只改一个方向/分区参数。**观测**：边缘/中心传播、分块、方向、加速度、源/目标哪一面运动。**实现/验收**：每个实际用到的方向与参数具有独立variant轨迹，不能依名称猜“从上/从下”或把101当100别名。

### VE-WIPE-003 — 060/070/214（P1，N/H）

**证据**：`_system_adv.ss:70–71,80`；N候选`seen0416.ss:616`的BC00(007)。**执行**：H保留显示号06/07/16原option与800/1000/1500ms，采样边缘和中央；N复核至少一段实际使用。**观测**：区域覆盖顺序、矩形/旋转的真实几何、是否有源图位移、最终对齐。**实现/验收**：几何与时序有足够中间帧拟合；原注释仅作候选，不作为算法定义。

### VE-WIPE-004 — 220/221及参数不同的分块效果（P1，N/H）

**证据**：`_system_adv.ss:76–79`显示号12–15，其option不一致。**执行**：H为四组原数组分别建variant，格线上标号，逐一改变500与8、mode0与1等有实用证据的字段；N入口从全量引用索引建立。**观测**：网格数量/方向/步进、块内几何、延时分布、边界填充。**实现/验收**：四种定义不能只由时长区分；每个已用字段有观测支持，无N入口时不宣称正式路线已验证。

### VE-WIPE-005 — mask_wipe900与mask资源（P1；若证明未用为P2，T/N/H）

**证据**：`_system_adv.ss:103–104,169–170`的`_ef_ryusen03/04`。**执行**：T验证mask资源/图块；H用两mask及已知渐变mask观察水平/垂直对齐、阈值/柔边；N仅在全量有效调用证明使用后建立fixture。**观测**：mask通道、坐标尺度、翻转、阈值与time关系、source/target混合。**实现/验收**：真实mask参与输出、全参数可追踪；不能以普通wipe替代后标完成，未用项可登记unused保留原定义。

### VE-WIPE-006 — 200/241、低order与option6（P1/P2按可达性，T/N/H）

**证据**：`_system_adv.ss:89,106–111`包含显示号72的option6=251、方向slide200、241爆炸模糊的8个option；`_system_common.ss:116–146`另有with_low_order。**执行**：T先做可达性；H标定源中心、屏幕边缘及低order节点，对原数组和0ms/默认时间运行。**观测**：滑动/模糊中心和采样、参数单位、option6是否控制order、未初始化option对其他wipe的影响。**实现/验收**：只对有证据的字段命名，未用算法不阻塞其他场景，但保留明确unsupported/unused；不能将通用option数组截短为六项。

## 音频与影片

### VE-AUDIO-001 — BGM三整数、单位与循环接点（P0，T/N/H）

**证据**：Gameexe`:1271–1283`，BGM01=`0,99999999,242553`等；`_CL_forCLANNAD.inc:238–241`play/play_oneshot。**执行**：T列所有51条字段和实际codec/采样率/长度；N在F-GALLERY对BGM01和另一个非零第三字段曲目录到至少两个循环；H仅改变一个字段，含0和已知可听标记的原格式合法音频，play与oneshot分别测。**观测**：首次起点、循环起止、单位是帧/样本/其他、sentinel99999999及codec映射。**实现/验收**：字段名/单位有测量和反例支持，所有条目换算有效且不越界；不得从时长猜样本单位或默认整曲循环。

### VE-AUDIO-002 — PCM/系统SE通道、替换与fade等待（P0，N/H）

**证据**：`_CL_forCLANNAD.inc:603–615`、`_system_adv.inc:623–627,649–657`；F-RAIN。**执行**：N录rain_out→rain_in、5000ms停止；H同通道/不同通道同时play、loop、stop、play during fade、PCMSTOP100ms、wait_key与wait_fade_key，并加入UI se.play。**观测**：通道抢占/叠加、总线归属、fade曲线、loop接点、wait完成、系统SE是否干扰环境声。**实现/验收**：按原通道保持独立状态与包络；播放/停止不隐式增加脚本阻塞，特殊stop默认100ms有证据。

### VE-AUDIO-003 — 音量曲线、配音ducking与停止优先级（P0，N/H）

**证据**：Gameexe`:144–153,214,462–485`；`_system_config_sound.ss:597–617`；`_system_config_voice.ss:629–636,815–858`。**执行**：N在F-OPEN配乐+长配音，调整总/BGM/KOE及BGMFADE开关；H已知稳态音频以0/64/128/192/255组合采样，并测voice替换、推进/skip、koe_dont_stop开关和角色组mute。**观测**：增益映射/叠乘、duck下降/恢复时点与曲线、UI试听是否同样触发、总线mute是否继续计时。**实现/验收**：混音和状态优先级分开规格；角色组“其他”映射保持，不将所有音频合成一个增益。

### VE-AUDIO-004 — 音乐鉴赏的暂停、seek与继续（P1，N/H）

**证据**：`_system_omake.ss:1731–1752`get_play_pos/stop/play(start_pos)，`:1885`从0重播。**执行**：F-GALLERY在可见播放标记后暂停3秒再恢复，跨第一次循环再做，重复暂停，停止后再开始；H用已知时标声音核对get_play_pos/start_pos单位，近曲尾seek并录后续循环。**观测**：位置单位/重定位误差、停止是否fade、恢复首个样本、循环是否回真实loop起点。**实现/验收**：暂停恢复与停止重播明确区分，定位点不变成新永久循环起点；失败seek明确记录，不能吞错后记恢复成功。

### VE-AUDIO-005 — 配音wait、auto、揭字与重播（P0，N/H）

**证据**：`_CL_forCLANNAD.inc:51,639,650–652`；`_system_config.ss:1318–1335`预览公式；`_system_messagewindow_button.ss:14`配音重播按钮。**执行**：F-OPEN选长短两句带voice与无voice句，normal/auto、不同逐字/最小等待、配音mute、揭字时点击、配音播完后点击；H对koe_wait/koe_wait_key和换句显式等待分别测。**观测**：auto从消息开始/揭字完成/voice结束哪一时刻计，max/加和关系、重播是否重置auto计时、点击是否只结束声等待。**实现/验收**：真实故事规则与配置样例预览分开，给出所有实用组合的推进时间和声音状态。

### VE-AUDIO-006 — movie、ready_only、loop及音画时钟（P1，N/H）

**证据**：`_system_adv.ss:766–788`准备/恢复播放；`seen9081.ss:91–124`ready_only、scale2000、155900ms可跳等待及后续GAN；`_CL_forCLANNAD.ss:1051–1067`闲置影片模板。**执行**：F-END自然播放/中途按键/菜单/失焦变体，记录前置G条件；H对create_movie[_loop]/resume/wait_movie[_key]/释放逐项测，movie与音乐/字幕同时打时标。**观测**：首帧准备、音频总线、循环/auto-free、等待与视频完成差异、skip时字幕/音频清理。**实现/验收**：区分电影时钟和脚本等待，闲置影片模板需可达性证明；有声电影不产生未说明的双重音轨。

## 保存、回退与跨周目数据

所有SAVE用例都包含同进程读取、回标题新游戏、正常退出重启三种边界，并记录N允许执行保存的位置。基线profile分叉做A/B实验；需平台成就状态时单独记录平台与本地两层，平台不可撤回不能用于证明本地银行不可回退。

### VE-SAVE-001 — 槽位快照的对象、调用栈与异步任务范围（P0，N/H）

**证据**：Gameexe`:614–631`仅object000–099显式SAVE=1，100另设日期；`_system_loadsave.ss:723–741`；`_system_common.ss:89–109`快存快读。**执行**：N在F-OPEN/F-CALENDAR允许处存A，继续到B，读A；在动画/菜单中尝试UI存档并记录禁用。H在farcall内含双缓冲、root/child、object99/100、eve/GAN/counter、文本/音频等待时进行合法save/load。**观测**：恢复点是当前命令还是最近savepoint、栈/局部、front/back/child/对象100、任务时间和音频位置；记录没有恢复的字段。**实现/验收**：逐字段保存矩阵及允许保存时机有证据；不能默认所有字段都快照或都从当前serial重放。

### VE-SAVE-002 — G/Z/姓名跨读档、重开与周目的合并（P0，N/H）

**证据**：`_CL_sys01.inc:302–379,637–732`、`_CL_forCLANNAD.inc:334–381`；Gameexe`:506–508`只给容量。**执行**：N从未既听/未清除基线存A，播放新曲/合法达成路线或改变姓名后存B，读A、回标题新开、退出重启；检查音乐按钮、路线分支、姓名代理。H给A/C/F/G/Z/S/namae不同标记并只改一个银行，区分save/load、quickload、return_to_sel、msg_back_load。**观测**：每银行替换/并集/保留/落盘时机，副作用何时生效。**实现/验收**：持久化策略按银行/字段/回退方式细化，有明确反例；不根据G/Z字母直接推断全局不可回退。

### VE-SAVE-003 — 既读、CG标志与解锁回退（P0，T/N/H）

**证据**：`_system_adv.inc:231–240`章节既读；`_system_cancel.ss:384`原生既读快进enable；Gameexe`:584–585`mode.cgm；`_system_omake.ss:288–324,731–745`cgtable读取。**执行**：T核read-flag与text_id/调用点是否不同、CG名/变体映射。N在新句/新CG前存A，读过/显示后读A并重启，分别检查既读skip和CG菜单；同一text_id不同调用位置另建variant。H只在可绑定接口允许时读原生标志，未获得值则保留代理。**观测**：何时算“看过”（加载/创建/显示/转场完成）、既读粒度、CG变体及回退保留。**实现/验收**：既读与CG与G章节标志分开，不能用一个read set替代；解锁触发点和各回退边界精确一致。

### VE-SAVE-004 — savepoint、历史、选项回退与元信息（P0，N/H）

**证据**：`_CL_forCLANNAD.inc:53–54`日历前savepoint；Gameexe`:419–447,1213–1222`；`_system_bklog_load.ss:7–16`；`_system_cancel.ss:227–230`；`_system_loadsave.ss:801–922`元信息。**执行**：N在F-CALENDAR和最早合法选择前后保存/快存，历史项load、回上选项、普通load分别走一次；比较回到的句子/选择、对象/配音、标题/日期/消息/缩略图。H检查原生save/load参数的实用组合和history/inner/sel槽的边界。**观测**：保存点与显示点、slot轮换、历史一个条目包含几段、多次回退、缩略图是否含窗口。**实现/验收**：四种回退不合并为同一消息下标跳转；附加整数参数有已验证含义或继续raw保留，元信息有匹配证据。

### VE-SAVE-005 — 成就幂等、进度提示与鉴赏特殊映射（P1；跨路线标志部分P0，T/N/H）

**证据**：`_CL_forCLANNAD.inc:1168–1181,1208–1215`；`seen9035.ss:23–26,43,72`旧保存入口仅return/提示；`_CL_sys01.inc:354–377`22位/计数；`_system_omake.ss:810–837`缺番/顺序特殊处理。**执行**：T列出所有直接steam调用与本地宏，区分G101–122与count==21；N用F-ROUTE在同一解除点前后重进/读旧档，观察本地计数代理/平台通知；F-GALLERY检查FGNG17变体次序、FGFU05/FGNG08和实际缺番。H若提供getter再读取计数，不主动把官方平台状态当作可重置探针。**观测**：重复解除是否加计数、21阈值如何到达、提示是否实际做保存、CG缺番是否跳过/替代。**实现/验收**：平台桥接、本地状态和提示UI分层；不因命令名“进度保存”捏造额外存档文件，不替原作静默改21为22。

## 消息、姓名、多语言与窗口

### VE-TEXT-001 — R/PAGE、等待、历史条目与输入消费（P0，N/H）

**证据**：`_system_language.inc:33–38,67–74`；`_system_language.ss:160–201`位掩码分页；Gameexe消息窗与历史配置。**执行**：N在F-OPEN相邻消息和F-MULTI录揭字/推进/历史；H连续构造R、PAGE、RET(NON/ALL/单语言/两语言位)及nl/clear/close，跨auto/skip测试；语言以实际可用环境为准。**观测**：是否清页、名字保留、声音归属、R/PAGE何时阻塞、历史合并、一次点击消费。**实现/验收**：文本页、消息、历史项、语句ID分别建模；默认RET直接R的宏分支与函数分支CURRENT_SERIAL清零差异须单列，不自动“修正”。

### VE-TEXT-002 — 动态姓名、称呼与数据库查询失败（P0，T/N/H）

**证据**：`_CL_forCLANNAD.ss:38–117,120–377`；`_CL_forCLANNAD.inc:340–438`；F-OPEN女孩、F-NAME-TCC古河/称呼状态。**执行**：T核列500/50、name_replace/text23与所有替换token；N对同一状态在保存/回退/换语言前后检查姓名和正文。H使用同一serial只改namae状态，覆盖主角姓/名和关系称呼；测试已存在库中的空名字/找不到行，不临时修改原库当正式数据。**观测**：speaker/body各替换顺序、括号去除、中文称呼、未知表项fallback、同文本ID多上下文。**实现/验收**：resolver随状态求值，原模板和最终显示都可追溯；静态缓存不可成为唯一文本真相。

### VE-TEXT-003 — multi_msg、四槽与三次循环矛盾（P0，T/N/H）

**证据**：`_CL_forCLANNAD.ss:446–498`四个serial槽，`:470`只循环cnt<3，`:541`却输出四message；`seen3418.ss:513–514`两人实际调用。**执行**：T比较compiled原循环及全部par0–3使用点。N F-MULTI连续两组消息后检查名字、分页/历史与语音。H分别输入1/2/3/4个serial、end/next组合，再立即第二组，观察残留槽；原样源码variant与明确修订variant分开。**观测**：第四项是否空/残留、para_serial3是否留下影响下一组、姓名＆组合、实际显示单元。**实现/验收**：对正式已用范围定兼容规则；若四槽未使用可限定覆盖，不擅自改成四次循环然后称恢复原行为。

### VE-TEXT-004 — 语言列、资源后缀与调试字幕键（P1，T/N/H）

**证据**：`_system_language.ss:97–154,208–259`，`:223,247`key清理/next；`_system_title.ss:167`注册start_real；`_CL_forCLANNAD.ss:1016–1045`后缀。**执行**：T区分system.get_language、fake语言、DB列和图片后缀，关联VE-BUILD-001。N在可用中文/日文环境、debug开/关下按0键、按下一句与菜单键，记录字幕和键是否被提前清除；其他语言若无环境保持needs_fixture。**观测**：200ms/30ms轮询窗口、键状态推进、字幕来源CURRENT_STR覆盖、调试功能实际可达性。**实现/验收**：生产输入不因调试callback吞键，原版真实语言范围有证据；通用API profile名不当作locale或引擎版本。

### VE-TEXT-005 — 文本窗动画的保存/恢复宏（P1，N/H）

**证据**：`_CL_forCLANNAD.inc:61–82`同一变量连续保存open/close；Gameexe`:818–821`默认相同；`seen0414.ss:119–123`改type1/time400后恢复。**执行**：N在F-OPEN记录400ms窗口及后一句恢复；H人为设置不同open/close type/time后执行原set/reset宏，与直接原生set/get分别比，另含速度high/disable。**观测**：宏覆盖是否在compiled仍存在、get值/最终时长、默认相等掩盖的差异。**实现/验收**：原宏兼容行为和新设计修复分别标记；不因默认样本无差异就宣称两个保存值均正确。

### VE-TEXT-006 — ruby、emoji、字符串长度与排版边界（P1，T/N/H）

**证据**：Gameexe`:787–816`字数/行距/ruby/姓名窗；`_CL_forCLANNAD.ss:120–129`音乐符号emoji，`:571–590`字号115%取整；`_system_config.ss:1318–1325`按cnt计时。**执行**：T列原控制符/emoji/ruby使用点；N选择含实际控制符的句子及字体配置页；H以CJK/ASCII/组合字符和控制符测cnt/len、行尾换行、字号0/奇数/小数换算、姓名窗与多语言长句。**观测**：字符计数单位、控制符是否占revealing时间/宽度、fallback字体与ruby基线。**实现/验收**：语义控制符完整，不在显示字符串上粗暴strip；美术字体替换另列适配决定，不能要求新字体逐像素等于原字体。

## 用例结果记录契约

每个variant必须有以下字段；JSON仅为待执行记录示例，`null`表示未测，不是通过。`case_id`取本文件ID，`fixture_id`取已建立的fixture或独立探针名；同一case可有多个run。来源使用完整相对路径和行范围，不能只写一个模糊的场景标题。

```json
{
  "schema_version": 1,
  "case_id": "VE-BUILD-001",
  "priority": "P0",
  "status": "designed",
  "variant": {"const_profile": 0, "member": "key.clear"},
  "evidence_mode": "T",
  "source": [{"path": "reference/original/scripts/source/_system_language.ss", "lines": [223, 247]}],
  "fixture_id": "F-HARNESS",
  "fixture_sha256": null,
  "engine_sha256": null,
  "config_sha256": null,
  "tool_identity": null,
  "input_log_sha256": null,
  "observations": [],
  "artifacts": [],
  "measurement_uncertainty": null,
  "native_conclusion": null,
  "implementation_boundary": "retain original member and unresolved binding",
  "implementation_check": null,
  "review": null
}
```

一次运行结束时按以下顺序更新：附原始产物和哈希→填观测，不覆盖失败/冲突→给有限适用范围的结论→裁决是否需要设计适配→再记录重制比较。结论变更保留旧版本与反证。不可用空视频、只有编译exit0、只有截图最后一帧或只剩人工印象的记录升级为specified。

## 执行次序与覆盖账本

1. 先建立证据契约、F-OPEN/F-GALLERY自然样本和VE-BUILD-001/002、VE-VM-001静态基线；不等待H兼容问题解决才采集独立N资料。
2. P0第一组：VE-TIME-001…005、VE-GFX-001…007/009、VE-WIPE-001、VE-AUDIO-001/002/003/005、VE-SAVE-001…004、VE-TEXT-001/002/003。同一录屏可关联多个ID，但各自观测/结论不合并。
3. P1按全量引用图选择最早依赖场景：特殊wipe、震动、环境、movie、鉴赏seek、窗口/语言/排版；未证明正式使用的variant先做T可达性而非盲跑。
4. 静态矛盾由对应ID闭环：profile→BUILD-001，源码/compiled/模板→BUILD-002，loadload→CFG-001，重复配置/空hook/sp-es→CFG-002，初始化/监视→CFG-003，actionSpeed形参与实读→TIME-003，5592/5608→GFX-007，max/base→CFG-003，三循环四槽→TEXT-003，open/close暂存覆盖→TEXT-005，成就21/22→SAVE-005。

全量引用索引如发现新native调用、不同option组合、不同银行保存策略或矛盾，新增variant或新增ID，不能把新情况塞进已通过的旧case而保留通过状态。覆盖账本应同时给出：case/variant状态、静态使用点数量、已绑定N fixture、H探针范围、未知项和依赖阻塞。本计划保留44个大用例；部分variant已有T/H证据，运行覆盖不再为0。实际已确定与剩余项见问题处理账本，原版自然路径和重制实现验收仍分别保留。
