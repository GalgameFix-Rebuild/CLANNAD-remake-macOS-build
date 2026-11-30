<p align="center">
  <img src="assets/branding/app-icon.png" width="96" height="96" alt="CLANNAD 重制版应用图标">
</p>

<h1 align="center"><img src="assets/branding/clannad-wordmark.png" width="188" alt="CLANNAD" align="middle"> 重制版</h1>

<p align="center"><strong>学园篇 · After Story</strong><br>从樱花坡道上朋也与渚的相遇 到 </p>

<p align="center">
  <a href="#开始游玩">开始游玩</a>　·　<a href="#阅读与鉴赏">阅读与鉴赏</a>　·　<a href="#高清素材">4× 高清素材</a>　·　<a href="#从源码构建">从源码构建</a>
</p>

《CLANNAD》是一部从校园延伸到家庭的视觉小说。本项目用 Rust 重写剧情引擎和游戏界面，以重绘的背景、立绘和事件 CG 呈现原作的故事、选择与配音。学园篇可走到各角色结局，After Story 的 90 节已接至尾声。

## 开始游玩

各平台游戏安装包尚未上传至[发行页][releases]。4× 高清素材包可选装。标准版自带剧情、字体和音画，可以离线游玩。使用源码时，请选对应的平台分支。

| 平台 | 启动方式 |
| --- | --- |
| **[Linux][linux]** | 完整解压 `.tar.gz`，在解压目录运行 `./clannad-remake` |
| **[Windows][windows]** | 在 Windows 10 / 11 x64 上解压整个 ZIP，双击 `clannad-remake.exe` |
| **[Android][android]** | 在 Android 7.0 及以上的 64 位 ARM 设备上安装 APK，横屏游玩 |
| **[macOS][macos]** | 「暂未适配」 |

Windows 的 `standard.pak` 超过 4 GiB，请解压到 NTFS 或 exFAT 磁盘，更新时一起替换同一版本的 EXE 和 PAK。[Windows 使用说明][windows-guide]

**Android 版开发已基本完成。** 单个 APK 支持离线游玩、横屏触控、存读档和 4× 高清 ZIP 导入。调试包约 4 GB，安装或升级建议预留约 10 GB 空间。后续重点是优化高清素材的加载性能，并在中低端真机上验证快进、转场和音画同步。[Android 移植进度][android-status]

<details>
<summary><strong>Windows 11 提示「智能应用控制已阻止」怎么办？</strong></summary>

**Windows 11 会阻止游戏运行，提示「智能应用控制已阻止」**

Windows 11 的智能应用控制（Smart App Control，简称 SAC）默认不信任任何第三方开发者，被阻止启动是正常的。

可以关闭 SAC，就能正常启动游戏，如果不信任我的打包，可以自己编译一份；

打开「Windows 安全中心 → 应用和浏览器控制 → 智能应用控制设置」，选择「关闭」，然后应该就能启动游戏。

如果你确定自己不需要 Windows Defender 的安全防护，你还可以把 windows Defender 关闭； 

</details>

## 阅读与鉴赏

**第一次游玩，选 New Game。** 学园篇从雪原序章开始，你在对话中做出的选择会改变之后遇见的人和经历的故事。想直接进入后日谈，可以在标题页选择 **After Story**。下次启动时，从 **Load** 恢复手动或快速存档。

| 在哪里 | 可以做什么 |
| --- | --- |
| **Config → 文本与字体** | 在简体中文、日文和中日双语之间切换，分别调整两种语言的字号。[文字与声音设置](docs/settings.md) |
| **阅读工具条 → 历史** | 找回刚刚读过的台词，重听那句配音，或从该句继续阅读。 |
| **Extras → 剧情时间线** | 在一张图上查看两篇的 6,700 个场景和 310 处选择。单击看详情，双击从节点游玩。 |
| **Extras → 音乐鉴赏 / CG 鉴赏** | 重听配乐，查看同一场景的不同 CG。Extras 也收录制作人员与本地成就。 |

<details>
<summary><strong>常用操作与存档位置</strong></summary>

| 桌面操作 | 默认按键 |
| --- | --- |
| 补全当前台词 / 推进下一句 | 单击或 Enter |
| 选择分支 | ↑ / ↓ 选中后按 Enter，或单击选项 |
| 回退一句 | ← 或 Backspace |
| 快速存档 / 快速读档 | F5 / F9 |
| 打开菜单 / 返回 | 右键或 Esc |
| 隐藏 / 显示对话框 | H 或空格 |
| 切换全屏 | F11 |

Android 可轻点台词推进，点选分支，用系统返回键打开菜单或返回上一级。在时间线上，单指拖动浏览，双指缩放。

桌面版在正常阅读时返回标题或关闭窗口，会写入快速存档。各平台的存档位置如下。

- **Linux** 默认使用 `~/.local/share/clannad-remake/saves`。设置了 `XDG_DATA_HOME` 时，存档位于该目录下的 `clannad-remake/saves`。
- **Windows** 使用 `%LOCALAPPDATA%\springhill\clannad-remake\data\saves`。
- **macOS** 使用 `~/Library/Application Support/org.springhill.clannad-remake/saves`。
- **Android** 使用应用私有目录。用同一签名的 APK 覆盖安装可保留进度。

</details>

## 高清素材

桌面版可以选装 **4× 高清美术包**。把所有高清 ZIP 解压到下表的目录，合并同名文件夹。完成后应能在该目录中找到 `art-upscaled/4x/manifest.json`。

| 运行方式 | 高清 ZIP 的解压位置 |
| --- | --- |
| Linux / Windows 便携包 | 可执行文件同级的 `assets/` |
| macOS 本地打包的应用 | 在 Finder 对 `CLANNAD.app` 选择「显示包内容」，进入 `Contents/MacOS/`，创建或打开 `assets/` |
| 桌面源码开发版 | 仓库根目录的 `assets/` |

桌面版重启后，在 **Config → 显示与画面 → 高清素材** 中切换。个别高清图缺失或过期时，该图会使用标准版。

Android 在同一设置页点击「选择资源包」，通过系统文件选择器一次选择一个或多个同版本 ZIP。导入成功后立即启用，重新启动游戏会恢复访问。无需解压或复制整包，请保留选中的原 ZIP；文件无法访问、单图缺失、损坏或过期时使用标准素材。已导入后显示高清开关与资源状态；缺少分包或素材过期时显示「资源不完整」，可用「补充资源包」保留原选择并追加同版本分包。资源齐全时使用「更换资源包」重新选择。[美术素材目录](assets/art/README.md) · [Android 高清包进度][android-status]

## 从源码构建

以下命令都在含有完整 `assets/` 的仓库根目录执行。共用依赖为 **Rust 1.94+、Node.js 18+、Python 3 和 FFmpeg**（含 `ffprobe`）。Node.js 生成时间线布局，FFmpeg 转换游戏内影片。展开对应平台查看命令。

<details>
<summary><strong>Linux</strong> · 日常开发与便携包</summary>

Ubuntu 的构建环境使用 `libasound2-dev`、`libxkbcommon-dev` 和 `libwayland-dev`。启动开发版：

```bash
git switch main
bash tools/build.sh build --locked
./launch.sh
```

可传入 `--wayland`、`--x11` 选择窗口后端，或用 `./launch.sh --timeline` 直接打开时间线。生成发行包：

```bash
bash tools/build.sh build --release --locked
python3 tools/package.py --profile release
```

[Linux 便携版与桌面图标说明](packaging/linux/README.txt)

</details>

<details>
<summary><strong>Windows</strong> · x64 开发版与便携 ZIP</summary>

安装 Rust x64 MSVC 工具链、Visual Studio「使用 C++ 的桌面开发」工作负载及 Windows SDK。在 PowerShell 中运行：

```powershell
git switch windows_platform
cargo run --locked --bin clannad-remake
```

校验 EXE 配套的标准资源，并生成 `dist/clannad-remake-windows-x64.zip`：

```powershell
cargo run --locked --bin clannad-remake -- --verify-resources
python tools/package.py --target x86_64-pc-windows-msvc
```

[Windows 发布者签名说明][windows-signing]

</details>

<details>
<summary><strong>Android</strong> · arm64 离线 APK</summary>

在 x86_64 Linux 上准备 JDK 17、Android SDK Platform 35、Build Tools 35.0.0、NDK r27 或更高版本、`cwebp` 和 Python 的 Pillow。构建脚本默认读取 `~/android-sdk`，也可用 `ANDROID_HOME` 和 `ANDROID_NDK_HOME` 指定路径。

```bash
git switch android_platform
rustup target add aarch64-linux-android
python3 packaging/android/build.py
adb install --wait -r dist/clannad-remake-android-arm64-debug.apk
```

最后一行使用 ADB 安装到已连接的设备。正式签名时，设置 `ANDROID_KEYSTORE` 和需要的 `ANDROID_KEY_ALIAS`，运行 `python3 packaging/android/build.py --release-key`。[APK 构建脚本][android-build]

</details>

<details>
<summary><strong>macOS</strong> · 原生构建与应用打包</summary>

在 Mac 上准备 Xcode 命令行工具和上述共用依赖，然后运行：

```bash
git switch macos_platform
cargo build --release --locked
python3 tools/package.py --profile release
```

生成的 ZIP 和包含 `CLANNAD.app` 的目录位于 `dist/` 下。[macOS 打包脚本][macos-package]

</details>

## 开发与素材文档

| 想了解的内容 | 文档 |
| --- | --- |
| 重绘背景、立绘与事件 CG | [章节美术清单](assets/art/chapter-provenance.json) |
| 原作音效与配乐 | [音频来源](assets/audio/provenance.json) |
| 字体与署名 | [思源黑体来源](assets/fonts/sans-provenance.json) · [字体许可](assets/fonts/OFL.txt) |
| 当前分支的构建与验收 | [构建工作流](.github/workflows/desktop.yml) · [功能待办](TODO.md) |

[releases]: https://github.com/MuRongxin/CLANNAD-remake/releases
[linux]: https://github.com/MuRongxin/CLANNAD-remake/tree/main
[windows]: https://github.com/MuRongxin/CLANNAD-remake/tree/windows_platform
[android]: https://github.com/MuRongxin/CLANNAD-remake/tree/android_platform
[macos]: https://github.com/MuRongxin/CLANNAD-remake/tree/macos_platform
[windows-guide]: https://github.com/MuRongxin/CLANNAD-remake/blob/windows_platform/docs/windows.md
[windows-signing]: https://github.com/MuRongxin/CLANNAD-remake/blob/windows_platform/docs/windows-signing.md
[android-status]: https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/TODO.md
[android-build]: https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/packaging/android/build.py
[macos-package]: https://github.com/MuRongxin/CLANNAD-remake/blob/macos_platform/tools/package.py

## 免责声明

本项目是玩家制作的《CLANNAD》非官方重制作品。原作的角色、剧本、美术、配音、音乐及标识的相关权利归各自权利人所有。请支持正版《CLANNAD》。

转载、改编或再分发本仓库及发行包中的第三方素材时，请遵守各项素材的许可条款，并在需要时向相应权利人取得授权。
