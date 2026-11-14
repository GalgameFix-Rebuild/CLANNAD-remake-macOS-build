# CLANNAD 重制

在原有 `clannad-remake` 目录中重写的 Rust 桌面视觉小说原型。旧 Ren'Py 框架、脚本、素材与发行包已移除。

当前开发主线是 **Linux 原生版**，重点验证 Wayland / X11、原声音频播放、窗口缩放、存档和桌面运行包。Windows 与 macOS 只保留平台适配和打包位置，最后接入。

当前优先级是先完成全量原作资料解析与设计基准，再继续内容制作。全量模型、覆盖检查和验证顺序见 [设计底稿入口](docs/design/README.md)，设计边界与数据模型见 [重制设计基准](docs/design/reconstruction.md) 和 [原系统审计](docs/design/original-engine.md)。现有开场作为解析和调度验证样本，详见 [开场演出时间轴](docs/opening-direction.md)。

## 本次约定

- 保留《CLANNAD》的人物与剧情。当前已迁移雪原序章与坂道初遇的 **89 句原中文台词**，覆盖十个重制镜头，至樱花坂道的文本编号 680；后续剧情尚未接入。
- **沿用原作音频**：当前接入 4 首配乐、13 段原配音，保留 3 项音效资源。首页使用 `BGM30` 与选择音效 `TRET`；序章使用 `BGM26A`，上学路使用 `BGM01`，初遇使用 `BGM02A`，来源与哈希见 `assets/audio/provenance.json`。
- 程序、剧情执行、界面、存档与回退逻辑重新编写。
- **以原图为重绘依据**：当前十张开场画面已按原图重绘为 16:9，采用细线条、自然光影和更协调人物比例的当代日系动画画风。五张近景 CG 共享同一基准图，保持角色和背景连贯，参考文件、哈希与完整提示词保留在 `art-prompts.json`。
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

`src/direction.rs` 消费带源位置的开场事件流及GAN帧，使用共享逻辑时钟区分台词门控、固定等待和可中断等待，执行500/2000ms转场、异步音乐淡出与并行图层。存档保存演出光标、窗口、动画和音乐包络，菜单暂停时音频同时暂停；该层是有限开场验证样本，尚非完整原引擎解释器。

## 启动和操作

已有本机程序时直接执行 `./launch.sh`，也可以打开 `dist` 中的本机运行包。

Linux 可通过 `--wayland` 或 `--x11` 显式选择窗口后端，例如 `./launch.sh --wayland`；不传参数时自动选择。

标题页“开始游戏”从雪原序章开始；暂停菜单“场景回看”可直接进入十个镜头。开发时也可用 `--shot snow`、`road`、`gate`、`sky`、`nagisa-a`～`nagisa-e`、`uphill` 直接检查指定镜头。

- 首页：方向键上下选择，回车确认；首次点击或确认跳过入场动画。
- 阅读时，空格、回车或点击：显示完整句子 / 推进。
- 左方向键或退格：回退一句。
- 右键或 Esc：菜单 / 返回。
- F5、F9：快速存档 / 快速读取。
- H：隐藏或显示对话框。F11：切换全屏。
- 对话框下方提供历史、原声重听、自动阅读、存档、读取和设置。
- 关闭正在阅读的窗口时，会写入快速存档；标题页“读取存档”中的“读取快速存档”可恢复它。

每次鼠标点击结束后，控制台立即输出一组定位日志，以空行结束：点击动作与结果、剧情节点/台词及原脚本行号、当前演出事件与等待、实际背景/CG和重绘文件、转场及GAN图层、配乐/配音/环境声的资源名、原始来源和播放状态。日志区分转场前后画面、声音暂停/结束/设备不可用，并报告缺失动画。可用 `./launch.sh 2>&1 | tee session.log` 保存完整输出。

重制程序自行管理存档，未实现原引擎存档导入。不同故事修订版使用各自的存档子目录，保留早期样片的存档。当前开场已执行解析出的等待、转场、音乐淡出和署名/天空GAN时序；重绘资源的图块差异、光效形状、原生算法及完整后续章节仍需核对和迁移。

## 构建

安装 Rust 1.94 或更高版本。依赖版本锁定在 `Cargo.lock`。

Linux：`bash tools/build.sh build --locked`。通常需要 ALSA 开发包；本机已有 ALSA 运行库时，脚本也可建立私有链接支持，不修改系统目录。

Windows / macOS：`cargo build --release --locked`。

测试：`bash tools/build.sh test --locked --lib`；桌面运行检查：`./launch.sh --smoke-test`。后者在独立临时目录验证真实 GPU 绘制、音频初始化、剧情推进、存档恢复与菜单，然后退出。

打包：`python tools/package.py --profile release`。当前机器可使用 `--profile debug` 对已优化的开发程序去除调试符号并打包。

`.github/workflows/desktop.yml` 默认只编译和测试 Linux。预留的 `enable_future_platforms` 手动选项默认关闭，最后进入移植阶段时再开启 Windows 和 macOS。目前仅在本机 Linux 验证；其他平台不能视为已测试。打包工具预留 macOS `.app` 与 Windows `.exe` 的分支。正式对外发行的签名与安装程序需在对应系统上另行准备。

## 素材制作与来源

美术：内置 image_gen 重绘的前八张图位于 `assets/art/opening-v3/`，新增两张位于 `assets/art/opening-v4/`。环境对应 `BG300`、`BG031`、`BG033`、`BG080`、`BG011`，人物事件 CG 对应 `FGNG01A`～`E`。对话、姓名和制作人员署名由 Rust 绘制，未烘焙进图像。开场 Key 标识使用原版 `SPSCKEY10` 透明贴图，包含 “presented by” 和图形 Logo，按原 GAN 时序显隐并保持贴图比例；来源与哈希见 `assets/branding/provenance.json`。首页按原版 `STT_BG00` 重绘树林背景，位于 `assets/art/title-v1/`；字标、片假名和版权标识使用原版透明贴图，五项初始菜单由 Rust 绘制。入场、菜单操作、来源与实现范围见 [标题首页](docs/title-screen.md)。此前全身立绘保留在素材目录，人物镜头使用完整事件 CG。早期生成记录分别保存在 `assets/art/archive/`。镜头表及美术说明见 [开场场景](docs/opening-eight-scenes.md)，提取工作流程见 [原素材参考说明](docs/original-reference.md)。

字体：从 [Noto CJK 官方仓库](https://github.com/notofonts/noto-cjk)下载的独立字体文件，OFL 许可附于 `assets/fonts/OFL.txt`，未从游戏目录复制。

音频：`tools/import_audio.py` 导入当前片段所需原声音频。`tools/import_opening.py` 从官方中日台词对照中导入有明确范围的开场原文、声音编号和源代码行号，显式指定当前十个镜头及音乐。不是通用的原引擎解释器。

原资料：`tools/extract_reference.py` 解包完整图片、原脚本与编译场景、官方中文数据库、声音、动画数据和影片；`tools/index_reference.py` 建立文本编号、原配音及图片的静态对照。分支、跳转和计时指令保留在原脚本中，对照表不等于可执行的完整新剧本。参考库不进入 Git 和运行包；详细路径、重跑命令和验证限制见 [原素材参考说明](docs/original-reference.md)。
