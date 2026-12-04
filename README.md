<p align="center">
  <img src="assets/branding/app-icon.png" width="96" height="96" alt="CLANNAD 重制版应用图标">
</p>

<h1 align="center"><img src="assets/branding/clannad-wordmark.png" width="188" alt="CLANNAD" align="middle"> 重制版</h1>

<p align="center"><strong>学园篇 · After Story</strong><br>从樱花坡道上的相遇开始</p>

<p align="center">
  <a href="#开始游玩">开始游玩</a>　·　<a href="#阅读与鉴赏">阅读与鉴赏</a>　·　<a href="#高清素材">4× 高清素材</a>　·　<a href="#从源码构建">从源码构建</a>
</p>

《CLANNAD》是一部从校园延伸到家庭的视觉小说。本项目用 Rust 重写剧情引擎和游戏界面，以重绘的背景、立绘和事件 CG 呈现原作的故事、选择与配音。

## 开始游玩

**[下载 v2.0.0 游戏安装包][game-release]**。已提供 Linux、Windows 和 Android 版本。标准版自带剧情、字体和音画，可以离线游玩；高清美术扩展包可选装。

游戏包使用 **7z 分卷**。只需下载自己平台对应的全部分卷，放在同一个文件夹并保留文件名，再用支持 7z 分卷的解压工具打开 `.7z.001`。解压会还原出原始安装包，随后按下表安装或启动。

| 平台 | 分卷文件名中的平台标识 / 卷数 | 还原原包后如何使用 |
| --- | --- | --- |
| **Linux · x86_64** | `linux-x86_64`：`.001` 至 `.009`，共 9 卷 | 完整解压 `.tar.gz`，在解压目录运行 `./clannad-remake`。执行权限丢失时，先运行 `chmod +x clannad-remake`。 |
| **Windows · x64** | `windows-x64`：`.001` 至 `.009`，共 9 卷 | 在 Windows 10 / 11 x64 上完整解压 ZIP，双击 `clannad-remake.exe`，保留同目录的 `standard.pak` 和其余文件。 |
| **Android · ARM64** | `android-arm64`：`.001` 至 `.007`，共 7 卷 | 在 Android 7.0 及以上的 64 位 ARM 设备上点开还原出的 APK，按系统提示安装。 |
| **macOS** | 暂未提供发行包 | 见下方源码构建说明。 |

下载后可用 `SHA256SUMS.txt` 校验分卷，用 `ORIGINAL-SHA256SUMS.txt` 校验还原后的 APK、ZIP 或 TAR.GZ。发行页还提供离线说明 `INSTALL-zh-CN.txt`。GitHub 自动提供的 **Source code** 用于源码构建。

Windows 的 `standard.pak` 超过 4 GiB，请解压到 NTFS 或 exFAT 磁盘，更新时一起替换同一版本的 EXE 和 PAK。[Windows 使用说明][windows-guide]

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

在 **[高清美术扩展包发行页][hd-release]** 下载 4× 高清素材。同版本共 **11 个独立 ZIP**，可以分别使用；下载全部 11 个可安装完整素材。

桌面版把下载的高清 ZIP 逐个解压到下表的目录，合并同名文件夹；如果 `assets/` 不存在，先创建这个文件夹。完成后应能在该目录中找到 `art-upscaled/4x/manifest.json`。

| 运行方式 | 高清 ZIP 的解压位置 |
| --- | --- |
| Linux / Windows 便携包 | 可执行文件同级的 `assets/` |
| macOS 本地打包的应用 | 在 Finder 对 `CLANNAD.app` 选择「显示包内容」，进入 `Contents/MacOS/`，创建或打开 `assets/` |
| 桌面源码开发版 | 仓库根目录的 `assets/` |

桌面版重启后，在 **Config → 显示与画面 → 高清素材** 中切换。个别高清图缺失或过期时，该图会使用标准版。

Android 在同一设置页点击「选择资源包」，通过系统文件选择器一次选择一个或多个同版本 ZIP。导入成功后立即启用，重新启动游戏会恢复访问。无需解压或复制整包，请保留选中的原 ZIP；文件无法访问、单图缺失、损坏或过期时使用标准素材。已导入后显示高清开关与资源状态；缺少分包或素材过期时显示「资源不完整」，可用「补充资源包」保留原选择并追加同版本分包。资源齐全时使用「更换资源包」重新选择。[美术素材目录](assets/art/README.md)

## 从源码构建

平台源码分支：[Linux（main）][linux] · [Windows][windows] · [Android][android] · [macOS][macos]。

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

当前 Linux `main` 开发版优先读取程序同级或启动目录下的 `assets/audio/` 文件。本地缺少对应音频时，可从玩家自己的原版安装目录读取：

```bash
./launch.sh --original-audio "/path/to/CLANNAD"
```

本地音频不全且没有可用的原版位置时，游戏会显示目录引导。支持手动输入、粘贴路径、系统文件夹选择和从 Steam 安装记录自动查找；后台核验通过后自动记住位置并进入标题，无需再次确认。位置保存在当前用户的游戏配置目录中，不写入项目或原版目录。

只需指定安装根目录，程序会按资源编号递归查找音乐、语音、音效和片头音轨，不要求固定的子目录名称。目前支持官方中文版的 NWA／OVK；原版片头音轨读取需要 FFmpeg。本地文件齐全时不会访问原版目录；不齐时由原版补齐。默认直接读取原版资源。勾选「游戏资源加速」后，核验通过即可游玩。游戏在后台将所需资源导入 remake 目录下的 `assets/audio/imported/current/`，片头只复制音轨。复制期间继续从原版读取。中途退出会保留原版位置和导入选择，下次启动清理残留并在进入游戏后重新复制。全部成功后自动切换，当前播放继续。再次启动按文件大小、修改时间和资源绑定复用核验记录。默认构建不嵌入原版游戏音频，公开源码和默认发行包也不包含这些音频。本地完整工程中已有的音频可继续作为外部文件使用。

需要验证原版来源时，加上 `--force-original-audio`；`--check-original-audio` 会自动强制使用原版并执行完整音频检查。`--check-audio-setup` 仅执行无窗口的启动资源核验；`--setup-original-audio` 忽略本地音频并显示目录引导，便于实测，不必移动现有音频文件。游戏过程中来源失效会暂停推进，重新选择并核验后恢复当前节点。这些参数和窗口适用于当前 Linux `main` 构建，旧发行包和其他平台分支尚未更新。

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

## 重制版的画面与系统设计

重绘保留了原作的取景和人物神态。初遇渚的坡道上，晨光穿过粉白的樱花，路面上的树影泛着蓝紫色。

- **对白与原声**　中日双语对白上下排在同一个对话框里。你可以把更熟悉的语言放在下方作为主文本，分别调整两种文字的字号。想再听一遍某句对白时，点开历史记录，就能重听那一句的原作配音。
- **分支与回溯**　两条路线汇入同一段剧情时，时间线上只画一个场景，却会分别记住你从哪条路来到这里。回到先前的选择，试试另一个回答，原先走过的路线仍会留在图上。
- **标题与收藏**　故事里收集到的光玉会在标题画面的树下逐颗亮起。音乐室可以只列出旅途中听过的曲子，CG 鉴赏也会记住同一场景中你看过的不同画面。

[game-release]: https://github.com/MuRongxin/CLANNAD-remake/releases/tag/v2.0.0
[hd-release]: https://github.com/MuRongxin/CLANNAD-remake/releases/tag/art-4x-20261126
[linux]: https://github.com/MuRongxin/CLANNAD-remake/tree/main
[windows]: https://github.com/MuRongxin/CLANNAD-remake/tree/windows_platform
[android]: https://github.com/MuRongxin/CLANNAD-remake/tree/android_platform
[macos]: https://github.com/MuRongxin/CLANNAD-remake/tree/macos_platform
[windows-guide]: https://github.com/MuRongxin/CLANNAD-remake/blob/windows_platform/docs/windows.md
[windows-signing]: https://github.com/MuRongxin/CLANNAD-remake/blob/windows_platform/docs/windows-signing.md
[android-build]: https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/packaging/android/build.py
[macos-package]: https://github.com/MuRongxin/CLANNAD-remake/blob/macos_platform/tools/package.py

欢迎提交修复和改进。目标分支、验证命令与 PR 说明见[贡献指南](CONTRIBUTING.md)。

维护者可通过 GitHub Actions 自动构建游戏包：推送版本标签后生成 Linux、Windows 和 Android 包，完成后发布 Release；macOS 可在手动运行时选入。[自动打包、签名与发布配置](.github/RELEASING.md)

## 免责声明

本项目是玩家制作的《CLANNAD》非官方重制作品。原作的角色、剧本、美术、配音、音乐及标识的相关权利归各自权利人所有。请支持正版《CLANNAD》。

转载、改编或再分发本仓库及发行包中的第三方素材时，请遵守各项素材的许可条款，并在需要时向相应权利人取得授权。
