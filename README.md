# CLANNAD 重制

基于 Rust 的《CLANNAD》视觉小说重制版，保留原作剧情、分支和配音，重新制作美术与游戏界面。

当前开发和验证以 **Linux 原生版**为主。Windows 10/11 x64 的交付目标是便携 ZIP，标准资源全部内置于 `clannad-remake.exe`，玩家解压后双击即可离线游玩。Android 计划交付离线签名 APK。两者都待实机验收。macOS 保留构建与打包入口。各平台进度见[功能待办](TODO.md)。

学园篇从雪原序章接到各角色结局。After Story 已接入 90 节，涵盖育儿篇、秋生线、真结局与尾声，可从标题的「After Story」直接进入。真结局在一家人给汐唱《团子大家族》时接入动画，片后按剧情条件进入尾声或返回标题。[章节制作与增量验收](docs/chapters-v5.md)

标题的「Extras」收录音乐鉴赏、CG 鉴赏、剧情时间线、制作人员和本地成就。时间线连通学园篇与 After Story，单击查看详情，双击从节点正式游玩。也可直接运行 `./launch.sh --timeline`。[玩家剧情时间线](docs/timeline.md)

第一章对照验收记录：[逐场静态核对表](docs/chapter-one-audit.md)、[原版与重制观察账本](docs/chapter-one-observations.md)。循环配乐已接入原循环点，棒球片尾曲按原作单次播放，日期显示、强调字号和环境声使用已按原脚本校正。

## 剧情与素材

- 当前剧本有 101,384 个消息节点。时间线将它们归入 6,700 个场景，另有 310 个选择节点、7,993 条连接。条件分支和共享剧情按玩家的变量与调用栈执行。[剧情数据](assets/story/opening.json) · [时间线数据](assets/story/timeline.json)
- 剧情沿用原配音、配乐与音效。片头与真结局动画受「影片声音」控制。[音频来源](assets/audio/provenance.json) · [播放与设置](docs/settings.md)
- 程序、剧情执行、界面、存档与回退逻辑重新编写。
- 日常内容与界面迭代使用开发版复查。需要对外打包或验证发布配置时构建 `release`，按需生成压缩发行包。
- 背景、事件 CG、角色差分和日期插画以原图为重绘依据。跨章节复用同一素材，立绘按透明边界和角色相对身高定位。[章节美术清单](assets/art/chapter-provenance.json) · [早期开场记录](docs/opening-eight-scenes.md)
- **沿用最初重制版的画风**（2026-11-14确认）：保持现用重制画风；具体输入图按角色制作指导选择，搁置进一步重新设计画风。春原的 `sunohara-modern-v1`、`v2` 仅保留为风格试验预览，不替换现用CG，也不作为后续人物制作基准。
- 琴美、春原、风子及芳野祐介的制作要求适用于立绘、完整事件 CG、背景内人物和特殊演出。具体画法及差分要求见[角色绘制指导](docs/character-sprite-guide.md)。
- **画面遵循实际场景**（2026-11-15确认）：按真实时间、天气和光照提高细节、清晰度与自然光影，不额外添加梦幻樱花、光斑或辉光；保留角色身份和现用画风。
- 新程序自行实现运行逻辑。开发工具可以只读提取原图、脚本、文本、配置和音频；运行包使用已嵌入的资源，无须安装原游戏。

## 技术结构

| 部分 | 当前实现 |
|---|---|
| 窗口、输入、DPI | winit 0.30 |
| GPU 图层合成 | wgpu 30 + 自写 WGSL 着色器 |
| 中文排版 | glyphon 0.12 / cosmic-text，默认使用内嵌思源黑体 Noto Sans CJK SC，保留思源宋体可选 |
| 音频混音与播放 | rodio 0.23 |
| 剧情与分支 | 自写 Rust 状态机 + 新 JSON 剧情文件 |
| 存档 | 带版本与故事标识的 JSON，原子替换，系统用户数据目录 |

`src/story.rs` 与 `src/persistence.rs` 独立于窗口和 GPU。场景引用经过启动校验，分支停留、回退与存档恢复都有测试。界面在统一逻辑坐标系中绘制，缩放与命中检测共用同一视口换算。

`src/direction.rs` 执行 199,885 条演出事件。台词、等待、转场、角色差分及音频包络共用剧情时钟。存档保留分支条件与调用栈，章节检查可重建对应的画面和声音。

## 启动和操作

`./launch.sh` 优先启动已构建的开发版，只有发行版时也可以直接启动。用 `./launch.sh --release` 指定已有的发行版。

Linux 可通过 `--wayland` 或 `--x11` 显式选择窗口后端，例如 `./launch.sh --wayland`；不传参数时自动选择。

标题的「New Game」从雪原序章开始。「Load」直接打开读档界面，可读取手动存档和快速存档。双击剧情时间线左下角节点总数中的「节点」两字，可进入原来的「继续游戏」界面。7,679 个检查入口按 38 组编排，涵盖学园篇日期、早期分支、立绘检查和 After Story。检查跳转和自动结束保留正常游玩的快速存档，主动保存会写入所选槽位。[章节检查目录](assets/story/checkpoints.json)

开发时可用 `--shot snow`、`road`、`gate`、`sky`、`nagisa-a`～`nagisa-e`、`uphill`，也可用任意剧情节点，例如 `./launch.sh --shot chapter1.02210` 或 `./launch.sh --shot chapter2.03030`。

- 首页：方向键上下选择，回车确认；首次点击或确认跳过入场动画。
- 阅读时，回车或点击：显示完整句子 / 推进。
- 分支选项使用靠近对话框上沿、36px高的浅蓝半透明条，居中显示游戏字体；鼠标悬浮渐变高亮，也可用上下方向键选择、回车确认。移入或切换选项播放约94ms的原版S00“喀哒”声，同一选项内移动不会重复播放；声音受总音量、系统音效及后台静音控制。未选中选项时，连续按推进键不会误选。
- 左方向键或退格：回退一句。
- 右键或 Esc：菜单 / 返回。
- F5、F9：快速存档 / 快速读取。
- 空格或 H：隐藏或显示对话框。F11：切换全屏。
- 阅读工具条可打开历史、时间线、存读档和设置，也可重听配音或切换自动阅读。快进中点击游戏窗口任意位置即可恢复正常阅读。
- “文本与字体”是紧接“显示”的一级设置页，可选择仅中文、仅日文、双语中文主体或双语日文主体。双语时，主体在下方使用较大字号，副文本在上方使用较小字号。对话、姓名、选项、历史和开场文字过场同步切换；日文直接取自官方文本表。中文、日文、界面各有字体下拉列表、粗体、描边和阴影，文字、描边及阴影颜色均可独立设置，支持色块与RGB滑块实时预览。样式保存在 `saves/font-settings.json`，字幕模式保存在 `saves/settings.json`，重启后恢复；旧设置默认保持仅中文。
- 环境设置分为显示、文本与字体、阅读、声音、角色语音和系统六页，提供窗口大小、转场与文本窗动画、浓度、日期、自动阅读三档、未读快进、六路声音及20组角色配音、滚轮和后台静音等控制。按住Ctrl或点击“快进”跳过已读文字；允许未读快进可在阅读页开启。字体、语言和颜色样式在“文本与字体”页统一调整。数值使用可拖动滑块，声音页提供音乐、语音和混合试听；Tab / Shift+Tab、方向键与回车可操作整个设置菜单。所有设置自动保存，各页恢复默认和系统页“恢复所有设置”均需确认，后者同时重置字体和窗口设置。原版对照、默认值及当前范围见 [设置说明](docs/settings.md)。
- 关闭正常阅读的窗口或返回标题时，会写入快速存档；标题页「Load」中的「双击读取快速存档」可恢复它。

鼠标点击日志记录操作结果、剧情节点、原脚本位置、演出事件和当前画面。默认音频摘要列出正在播放的资源。排查音频时可运行 `./launch.sh --verbose-audio 2>&1 | tee session.log` 记录各声道的来源、播放位置和音量。

自动阅读、存读档和错误提示统一显示在对话框右上方，紧贴游戏画面右边缘。常规提示为32px高的浅色细长条，背景从左侧透明雾白渐变至右侧淡蓝，使用深蓝文字。提示在320ms内从右边缘完整滑入，停留后260ms滑出淡隐，整体约3秒；长提示最多三行，完整错误仍写入点击日志。提示不拦截操作，也不跟随场景震动。

存档保存在重制版自己的用户数据目录。旧版重制存档按演出修订迁移，已扩展章节的边界存档按实际分支续接。原引擎存档导入尚未实现。

## 构建

安装 Rust 1.94 或更高版本、Node.js 18 或更高版本、Python 3 和 FFmpeg（含 ffprobe）。构建时用 Node.js 生成时间线布局，用 FFmpeg 把两段 TV 结局视频转换为可定位到单帧的游戏资源。转换结果缓存在 Cargo 构建目录，运行游戏只需原生程序。依赖版本锁定在 `Cargo.lock`。

Linux 的日常开发构建用 `bash tools/build.sh build --locked`。x86_64下仅本项目通过工作区编译包装器使用medium代码模型，避免内嵌音画超过2GB时的相对寻址溢出；第三方依赖复用既有缓存。配音使用有序编号表，避免编译两万余条字符串匹配分支。通常需要 ALSA 开发包；本机已有 ALSA 运行库时，脚本也可建立私有链接支持，不修改系统目录。

Linux 发行包附带程序图标、使用说明和可选的桌面入口安装工具。在解压目录运行 `python3 tools/install_linux_desktop.py` 可注册应用菜单和任务栏图标，兼容 Wayland 与 X11；移动目录后重新运行此命令。源码目录也可使用此工具。

Windows 和 macOS 的手动 CI 使用 `cargo build --release --locked` 构建发行配置。Windows 移植需先验证包含完整标准资源的发行版可执行文件，再用便携 ZIP 在 Windows 10/11 上检查首次启动、音画和存读档。[平台计划](TODO.md)

日常章节采用增量复查，复用旧章节的记录和编译缓存。装有本地复查工具时，可用 `python3 -m unittest discover -s tools -p 'test_april30_chapters.py'` 检查4月30日的续接和时间线，用 `python3 tools/verify_chapters.py --groups 18 --skip-smoke` 在独立Xvfb窗口和临时存档中检查游戏。Rust 定向测试可用 `bash tools/build.sh test --locked april30` 运行。

需要准备发行包时，先运行 `bash tools/build.sh build --release --locked`，再运行 `python tools/package.py --profile release`。本地原生复查脚本 `tools/verify_chapters.py` 可通过 `--release` 指定发行版。

推送和 PR 默认在 Linux 校验时间线导出、运行 `school_ending_completion` 定向测试并构建开发版。手动运行可用 `build_release` 构建并归档发行包，`enable_future_platforms` 可把 Windows、macOS 加入矩阵。Android 的编译和签名流程待接入。[构建工作流](.github/workflows/desktop.yml)

## 素材制作与来源

剧情编译、素材提取和历史章节复查的 Python 脚本在本地维护。以下制作命令需要备好对应的本地工具。

桌面 4× 高清包默认随安装启用。将 ZIP 顶层的 `art-upscaled/` 解压到可执行文件同级的 `assets/`，重启游戏后可在「Config → 显示与画面 → 高清素材」切换。缺失或过期的单张高清图会回退到标准图，存读档缩略图始终使用标准图。[美术素材目录](assets/art/README.md)

美术对照、高清对照和界面原型分别在本地 `art-review/`、`upscale-review/`、`ui-preview/` 维护。浅克隆包含游戏源码、正式资源和构建工具。

制作含琴美、春原、风子或芳野祐介的图片时，按原版命名和脚本定位人物，再核对其在立绘、完整 CG 或背景中的画法与表情。[角色绘制指导](docs/character-sprite-guide.md)

美术：内置 image_gen 重绘的前八张图位于 `assets/art/opening-v3/`，新增两张位于 `assets/art/opening-v4/`。环境对应 `BG300`、`BG031`、`BG033`、`BG080`、`BG011`，人物事件 CG 对应 `FGNG01A`～`E`。对话、姓名和制作人员署名由 Rust 绘制，未烘焙进图像。开场 Key 标识使用原版 `SPSCKEY10` 透明贴图，包含 “presented by” 和图形 Logo，按原 GAN 时序显隐并保持贴图比例；来源与哈希见 `assets/branding/provenance.json`。首页按原版 `STT_BG00` 重绘树林背景，位于 `assets/art/title-v1/`；字标、片假名和版权标识使用原版透明贴图，六项英文菜单由 Rust 绘制。入场、菜单操作、来源与实现范围见 [标题首页](docs/title-screen.md)。未使用的早期全身立绘已清理，当前人物镜头使用完整事件 CG。早期生成记录分别保存在 `assets/art/archive/`。镜头表及美术说明见 [开场场景](docs/opening-eight-scenes.md)，提取工作流程见 [原素材参考说明](docs/original-reference.md)。

字体：默认使用思源黑体 Noto Sans CJK SC，Regular（400）与 Bold（700）从系统 `fonts-noto-cjk` 字体包提取简体中文独立字面，来源及哈希见 `assets/fonts/sans-provenance.json`。标题英文菜单使用专用字体。保留思源宋体作为可选字体，其 Regular 来自 [Noto CJK 官方仓库](https://github.com/notofonts/noto-cjk)，SemiBold 来源见 `assets/fonts/semibold-provenance.json`。OFL 许可附于 `assets/fonts/OFL.txt`，未从游戏目录复制。

章节制作：`tools/compile_chapters.py` 从原脚本、官方中文表和已复核序章生成生产剧情与演出。学园篇按初始条件探索分支与调用栈，After Story 的逐章验收使用相应的继承进度。`tools/import_chapter_audio.py` 导入新增原音频和PCM循环点，`tools/export_stage_effects.py` 导出原人物调色表，`tools/catalog_chapter_art.py` 校验生成图片及透明立绘的绘制位置。`tools/import_opening.py` 与 `tools/parse_opening_direction.py` 只重建 `prologue.json` 序章回归基线；随后运行章节编译器更新生产文件。

原资料：`tools/extract_reference.py` 解包完整图片、原脚本与编译场景、官方中文数据库、声音、动画数据和影片；`tools/index_reference.py` 建立文本编号、原配音及图片的静态对照。分支、跳转和计时指令保留在原脚本中，对照表不等于可执行的完整新剧本。参考库不进入 Git 和运行包；详细路径、重跑命令和验证限制见 [原素材参考说明](docs/original-reference.md)。

本地美术对照页直接读取已有图片。备有 `art-review/` 和 `reference/original/` 时，可运行 `python3 art-review/prepare.py` 刷新路径、布局和哈希索引。

5月10日新增21张内置 image_gen 原始PNG（7张背景、14张渚的居家服差分），读取路径与完整提示词见 [美术来源](assets/art/may10/provenance.json)。本章110项美术继续直接读取源文件，没有新增对照页图片副本；增量验证见 [5月10日记录](assets/art/may10-verification.json)。

5月13日的22张新图与提示词位于 `assets/art/may13/`。琴美书信的多国语言字形保留原字图，66项绑定共用55个原件，未新增审阅页PNG副本。

5月14日新增41张原始PNG位于 `assets/art/may14/`，包含10背景、8完整CG、22服装／表情立绘及1工作服光玉底图。其余直接复用已有源文件。

5月15日新增夜间卧室背景 `BG003N1` 位于 `assets/art/may15/`，其余美术直接复用既有源文件。

5月16日新增12张原始PNG位于 `assets/art/may16/`，包含1夜间教室背景、8风子派对帽差分与3风子／朋也完整CG；其余继续复用已有源文件。

5月17日新增31张原始PNG位于 `assets/art/may17/`，包含杏的22张短发差分、风子两张派对帽差分、渚一张睡衣差分与6张杏／朋也完整CG；已有背景继续复用。
