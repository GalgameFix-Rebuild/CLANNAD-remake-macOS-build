# 参与 CLANNAD 重制版

从自己的 fork 新建工作分支，改好后向本仓库发起 PR。一项修改只提一次，由维护者负责同步到其他适用的分支。

| 你的修改 | PR 的目标分支（base） |
| --- | --- |
| 共用剧情、界面、音频、存档、Linux 适配，或各平台共用的 README | `main` |
| Windows 启动、资源包、安装说明或打包 | `windows_platform` |
| Android 触控、生命周期、高清 ZIP 导入或 APK 打包 | `android_platform` |
| macOS 实验性适配或应用打包 | `macos_platform` |

例如，修复所有平台都能复现的存档问题，请向 `main` 提 PR。如果问题只在 Android 的系统文件选择器里出现，请从 `android_platform` 开始修改。GitHub 的 PR 页面可以更改目标分支。

## 怎样验证

- 修改**文档**时，在 GitHub 的 Preview 中查看表格、折叠块和图片，点开本次新增的链接。纯 Markdown PR 会检查改动行的格式和本地链接。
- 修改**共用代码**时，在 Linux 上运行 `bash tools/build.sh build --locked`，并运行与改动相关的测试。例如，修改学园篇结局后运行 `bash tools/build.sh test --locked --lib --bin clannad-remake school_ending_completion`。改动界面后可用 `./launch.sh` 复查。
- 修改**平台代码**时，在 PR 里写明实际测试的系统和步骤。Android 高清包可在 Linux 上运行 `python3 packaging/android/tests/check.py`，需要 JDK、Android SDK Platform 35 和 Rust。首次下载 Rust 依赖时设置 `CARGO_NET_OFFLINE=false`。Windows 和 macOS 可在对应平台运行 `cargo check --locked --bin clannad-remake`。工具链安装见 [README 的构建说明](README.md#从源码构建)。

提交时说明改了什么、在哪里验证、如何复查。界面变化可附前后截图。手头没有真机时，注明已做的编译或模拟器验证即可。

## 维护者验收

`PR acceptance` 汇总本次 PR 应运行的检查。混合提交同时检查文档与代码。平台分支的代码 PR 还会追加该平台的检查。首次贡献者如果看到工作流等待批准，由维护者查看改动后启动。检查通过后，再按 PR 中的复查步骤审阅。

仓库管理员可在 GitHub 的 **Settings → Rulesets → New ruleset → Import a ruleset** 导入[合并规则](.github/rulesets/pr-acceptance.json)，确认状态为 **Active** 后点击 **Create**。启用后，四个目标分支都要求 GitHub Actions 的 `PR acceptance` 通过。维护者跨分支同步时，也可向对应分支提交同步 PR。
