# CLANNAD 重制

在原有 `clannad-remake` 目录中重写的 Rust 桌面视觉小说原型。旧 Ren'Py 框架、脚本、素材与发行包已移除。

当前开发主线是 **Linux 原生版**，重点验证 Wayland / X11、原声音频播放、窗口缩放、存档和桌面运行包。Windows 与 macOS 只保留平台适配和打包位置，最后接入。

目前可以连续游玩完整第一章（4月14日，含雪原序章）和第二章开头的坂道、教室两个场景。首页“继续游戏”提供进度恢复、存档浏览和41个检查入口。范围、分支及演出适配见 [章节制作说明](docs/chapters-v5.md)。全量原作分析和后续设计见 [设计底稿入口](docs/design/README.md)。

当前优先完成第一章对照验收：[逐场静态核对表](docs/chapter-one-audit.md)、[原版与重制观察账本](docs/chapter-one-observations.md)。9首现用配乐已接入原循环点，日期显示、强调字号和环境声使用已按原脚本校正。

## 本次约定

- 保留《CLANNAD》的人物与剧情。当前有 **477段原中文台词**：第一章299段，第二章前两场178段；包括录音带选择、七种多周目即兴变化及椋的道歉／无视分支。
- **沿用原作音频**：接入9首配乐（含首页）、124段原配音，保留3项音效资源。新增语音使用完整九位编号，避免跨场景重名。来源与哈希见 `assets/audio/provenance.json`。
- 程序、剧情执行、界面、存档与回退逻辑重新编写。
- **以原图为重绘依据**：十张开场画面之外，新增11张16:9背景与34张透明角色差分，分别用于渚、春原和椋。采用当代日系动画画风。原始生成PNG保持不变，透明立绘通过绘制位置统一各表情构图。另有两张日期过场插画，记录见 `assets/art/calendar-v1/`。提示词、参考和哈希见 `assets/art/chapter-provenance.json`；早期开场记录见 `art-prompts.json`。
- **沿用最初重制版的画风**（2026-11-14确认）：以目前已接入游戏的重制图为后续制作的风格参考，搁置进一步重新设计画风。春原的 `sunohara-modern-v1`、`v2` 仅保留为风格试验预览，不替换现用CG，也不作为后续人物制作基准。
- 新程序自行实现运行逻辑。开发工具可以只读提取原图、脚本、文本、配置和音频；运行包使用已嵌入的资源，无须安装原游戏。

## 技术结构

| 部分 | 当前实现 |
|---|---|
| 窗口、输入、DPI | winit 0.30 |
| GPU 图层合成 | wgpu 30 + 自写 WGSL 着色器 |
| 中文排版 | glyphon 0.12 / cosmic-text，嵌入公开来源的 Noto Serif CJK SC |
| 音频混音与播放 | rodio 0.23 |
| 剧情与分支 | 自写 Rust 状态机 + 新 JSON 剧情文件 |
| 存档 | 带版本与故事标识的 JSON，原子替换，系统用户数据目录 |

`src/story.rs` 与 `src/persistence.rs` 独立于窗口和 GPU。场景引用经过启动校验，分支停留、回退与存档恢复都有测试。界面在统一逻辑坐标系中绘制，缩放与命中检测共用同一视口换算。

`src/direction.rs` 执行带源位置的876条章节事件及GAN帧，共享逻辑时钟处理台词、等待、转场、角色差分、震动和音频包络。条件跳转、选项和变量参与执行及存档，检查跳转重放原条件路径来重建画面与声音。它是当前章节范围的编译执行器，尚非完整原引擎解释器。

## 启动和操作

已有本机程序时直接执行 `./launch.sh`，也可以打开 `dist` 中的本机运行包。

Linux 可通过 `--wayland` 或 `--x11` 显式选择窗口后端，例如 `./launch.sh --wayland`；不传参数时自动选择。

标题页“开始游戏”从雪原序章开始，可连续读完当前范围。“继续游戏”中的“第一章”“第二章”“分支检查”可以分页跳转，暂停菜单也可进入“章节检查”。检查跳转和自动结束不会覆盖正常快速存档；主动按F5或保存到某个槽位仍会写入所选存档。检查存档保留其检查状态。两章列表各提供一个完整日期标题入口，详见 [日期过场](docs/date-calendar.md)。

开发时可用 `--shot snow`、`road`、`gate`、`sky`、`nagisa-a`～`nagisa-e`、`uphill`，也可用任意剧情节点，例如 `./launch.sh --shot chapter1.02210` 或 `./launch.sh --shot chapter2.03030`。

- 首页：方向键上下选择，回车确认；首次点击或确认跳过入场动画。
- 阅读时，空格、回车或点击：显示完整句子 / 推进。
- 左方向键或退格：回退一句。
- 右键或 Esc：菜单 / 返回。
- F5、F9：快速存档 / 快速读取。
- H：隐藏或显示对话框。F11：切换全屏。
- 对话框下方提供历史、原声重听、自动阅读、存档、读取和设置。
- 在“设置 → 显示 → 字体设置”中使用两个独立的下拉列表选择游戏字体和 UI 字体，列表支持滚轮与方向键浏览、Esc收起，支持即时预览与恢复默认。游戏字体用于对话、姓名、选项、历史正文及剧情字幕，UI 字体用于菜单、按钮和提示。选择立即生效并独立保存在用户数据目录的 `saves/font-settings.json`，重启后保留；字体不可用时回退到内嵌的思源宋体。
- 环境设置分为显示、阅读、声音、角色语音和系统五页，提供窗口大小、转场与文本窗动画、浓度、日期、自动阅读三档、未读快进、六路声音及20组角色配音、滚轮和后台静音等控制。按住Ctrl或点击“快进”跳过已读文字；允许未读快进可在阅读页开启。字体另有独立粗体与描边。所有设置自动保存，“恢复所有设置”同时重置字体。原版对照、默认值及当前范围见 [设置说明](docs/settings.md)。
- 关闭正常阅读的窗口或返回标题时，会写入快速存档；标题页“继续游戏”中的“继续上次”恢复它。

每次鼠标点击结束后，控制台立即输出一组定位日志，以空行结束：点击动作与结果、剧情节点/台词及原脚本行号、当前演出事件与等待、实际背景/CG和重绘文件、转场及GAN图层、配乐/配音/环境声的资源名、原始来源和播放状态。日志区分转场前后画面、声音暂停/结束/设备不可用，并报告缺失动画。可用 `./launch.sh 2>&1 | tee session.log` 保存完整输出。

自动阅读、存读档和错误提示统一显示在对话框右上方，紧贴游戏画面右边缘。常规提示为32px高的浅色细长条，背景从左侧透明雾白渐变至右侧淡蓝，使用深蓝文字。提示在320ms内从右边缘完整滑入，停留后260ms滑出淡隐，整体约3秒；长提示最多三行，完整错误仍写入点击日志。提示不拦截操作，也不跟随场景震动。

重制程序自行管理存档，未实现原引擎存档导入。不同故事修订版使用各自的存档子目录，早期样片存档保留。当前章节采用原转场时间，wipe 101、quake 013、窗口形态和光效以确定性的原生效果适配；音频设备端时序、原生fade/duck曲线和范围外章节仍需后续工作。

## 构建

安装 Rust 1.94 或更高版本。依赖版本锁定在 `Cargo.lock`。

Linux：`bash tools/build.sh build --locked`。通常需要 ALSA 开发包；本机已有 ALSA 运行库时，脚本也可建立私有链接支持，不修改系统目录。

Windows / macOS：`cargo build --release --locked`。

测试：`bash tools/build.sh test --locked`；章节编译检查：`python3 -m unittest discover -s tools -p 'test_*chapters.py'`。`python3 tools/verify_chapters.py` 使用独立Xvfb窗口和临时存档点击41个入口，检查选项存读档并保存截图。`./launch.sh --smoke-test` 验证真实GPU、音频、开场和菜单。

打包：`python tools/package.py --profile release`。当前机器可使用 `--profile debug` 对已优化的开发程序去除调试符号并打包。

`.github/workflows/desktop.yml` 默认只编译和测试 Linux。预留的 `enable_future_platforms` 手动选项默认关闭，最后进入移植阶段时再开启 Windows 和 macOS。目前仅在本机 Linux 验证；其他平台不能视为已测试。打包工具预留 macOS `.app` 与 Windows `.exe` 的分支。正式对外发行的签名与安装程序需在对应系统上另行准备。

## 素材制作与来源

美术：内置 image_gen 重绘的前八张图位于 `assets/art/opening-v3/`，新增两张位于 `assets/art/opening-v4/`。环境对应 `BG300`、`BG031`、`BG033`、`BG080`、`BG011`，人物事件 CG 对应 `FGNG01A`～`E`。对话、姓名和制作人员署名由 Rust 绘制，未烘焙进图像。开场 Key 标识使用原版 `SPSCKEY10` 透明贴图，包含 “presented by” 和图形 Logo，按原 GAN 时序显隐并保持贴图比例；来源与哈希见 `assets/branding/provenance.json`。首页按原版 `STT_BG00` 重绘树林背景，位于 `assets/art/title-v1/`；字标、片假名和版权标识使用原版透明贴图，五项初始菜单由 Rust 绘制。入场、菜单操作、来源与实现范围见 [标题首页](docs/title-screen.md)。此前全身立绘保留在素材目录，人物镜头使用完整事件 CG。早期生成记录分别保存在 `assets/art/archive/`。镜头表及美术说明见 [开场场景](docs/opening-eight-scenes.md)，提取工作流程见 [原素材参考说明](docs/original-reference.md)。

字体：正文 Regular 来自 [Noto CJK 官方仓库](https://github.com/notofonts/noto-cjk)的独立字体文件；首页菜单嵌入 Noto Serif CJK SC SemiBold（600 字重），从系统 `fonts-noto-cjk-extra` 字体包提取简体中文独立字面，来源及哈希见 `assets/fonts/semibold-provenance.json`。OFL 许可附于 `assets/fonts/OFL.txt`，未从游戏目录复制。

章节制作：`tools/compile_chapters.py` 从原脚本、官方中文表和已复核序章生成生产剧情与演出，并穷举64组原条件／选择组合验证全部台词可达。`tools/import_chapter_audio.py` 导入新增原音频，`tools/catalog_chapter_art.py` 校验生成图片及透明立绘的绘制位置。`tools/import_opening.py` 与 `tools/parse_opening_direction.py` 只重建 `prologue.json` 序章回归基线；随后运行章节编译器更新生产文件。

原资料：`tools/extract_reference.py` 解包完整图片、原脚本与编译场景、官方中文数据库、声音、动画数据和影片；`tools/index_reference.py` 建立文本编号、原配音及图片的静态对照。分支、跳转和计时指令保留在原脚本中，对照表不等于可执行的完整新剧本。参考库不进入 Git 和运行包；详细路径、重跑命令和验证限制见 [原素材参考说明](docs/original-reference.md)。
