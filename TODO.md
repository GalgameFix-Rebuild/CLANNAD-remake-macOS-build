# CLANNAD remake 功能与发布待办

更新至 2026-12-04。记录共用功能、各平台适配与验收，以及发布和下载服务的后续工作。Linux、Windows、Android 已发布 v2.0.0；macOS 保持实验性。已有安装包与实机验收分别记录，不把发布包存在视为所有验收已完成。

## 优先修复

- [x] **让「影片声音」控制片头动画。** 片头使用影片音量和静音开关，返回剧情后，配乐使用背景音乐音量。[混音实现](src/audio.rs)

## 阅读与分支

- [x] **从历史中的指定台词继续。** 点击行首箭头，台词和场景倒放至目标句，再从该句继续。可跳过回溯动画。行内的语音按钮仍可单独重听。[当前历史页](src/ui/history.rs)

- [x] **从游戏定位时间线。** 从剧情进入时间线时，自动定位当前节点并显示明确高亮，保留目录浏览、拖动和缩放。[时间线实现](src/ui/timeline.rs)

## 鉴赏与通关反馈

- [x] **CG 鉴赏。** 从标题页的 Extras 进入，按原版顺序浏览全部 68 组、174 张 CG（含差分）。左侧选择场景，右侧可轮播、点缩略图或放大对照。背景随当前 CG 切换，保留光玉和自适应文字颜色。剧情中看过的差分会持久记录。[鉴赏目录](assets/cg-gallery/catalog.json)
- [x] **音乐鉴赏。** 从标题页的 Extras 进入，原版 45 首曲目支持播放、暂停、续播、切歌和进度拖动，可按已听记录筛选。
- [x] **标题页光玉演出。** 树下光玉随永久进度逐颗出现，集齐 13 颗后播放同步光效和铃声。[标题绘制](src/ui/title.rs)
- [x] **真结局标题背景。** 看过真结局后，标题切换至有汐的树林重制图。After Story 沿用常驻入口。
- [x] **按路线选择片尾名单。** 智代、杏、风子使用 `SR_NAME1`，琴美使用 `SR_NAME2`，其余路线使用 `SR_NAME3`。美佐枝片尾先显示樱花与本地化字卡。[当前片尾绘制](src/ui/stage.rs)
- [x] **本地成就系统。** 从标题页的 Extras 查看 22 项成就，沿用已审阅的三栏界面。正常游玩解锁时，白底提示立即从左下角滑入并淡入，完整显示 2 秒后向左滑出并淡出。记录保存在本地，章节复查不触发解锁。[本地实现](src/ui/achievements.rs)

## Linux 发行包验收

- [ ] **补充干净环境兼容性记录。** 用发行包在未安装开发工具的 Linux 环境启动，确认依赖、X11／Wayland、中文路径、存读档，以及标准与高清两种素材配置；记录实际验证的发行版。检查可选桌面入口与图标安装流程。[发行包说明](packaging/linux/README.txt)

## Windows 平台适配

v2.0.0 已提供 Windows 10/11 x64 便携 ZIP。完整解压后必须保留同目录的 `clannad-remake.exe`、`standard.pak` 及其余随附文件，标准音画按需从资源包读取。高清包独立选装。[Windows 使用说明](https://github.com/MuRongxin/CLANNAD-remake/blob/windows_platform/docs/windows.md)

- [x] **标准资源与便携包。** 已实现 EXE 配套 `standard.pak`、版本与长度检查，以及整包校验；已生成并发布便携 ZIP。[标准包读取](https://github.com/MuRongxin/CLANNAD-remake/blob/windows_platform/src/windows_pack.rs)
- [ ] **确认 Windows 原生构建与运行。** 已接入 MSVC 构建检查，仍需记录 Windows 原生 DirectX 12、WASAPI 和本地存档的验证结果。[构建工作流](.github/workflows/desktop.yml)
- [ ] **Windows 10/11 干净系统验收。** 在未安装开发工具的系统中，从中文路径断网启动，检查窗口缩放、全屏和键鼠操作；抽查序章、After Story、分支、转场、音画同步、跨重启存读档和高清回退。

已有 Wine 断网测试记录覆盖中文路径启动、序章与选项、配音、After Story 跨重启读档和高清回退；该环境使用 Vulkan，原生 Windows 验收继续单独保留。

## Android 平台适配

v2.0.0 已提供 ARM64 单 APK，最低 Android 7.0（API 24），标准音画随包交付。模拟器验证与真机性能验收分别记录，旧机验收目标保留小米 MIX 2。

- [x] **原生入口与生命周期。** 已复用 Rust 剧情、分支、绘制、音频和存档，接入 Android 渲染、音频与应用私有目录；已有 Android 11 模拟器后台恢复和跨进程读档记录。[运行入口](https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/src/runtime.rs)
- [x] **横屏与触控。** 已接入触摸、时间线双指缩放、系统返回与安全区处理；Android 保留高清切换，使用移动端设置和操作布局。[屏幕布局](https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/src/render/layout.rs)
- [x] **单 APK 打包与安装。** 完整标准资源去重后随 APK 交付，已有 Android 7.1.1 安装与原生库加载、Android 11 模拟器运行记录，并已发布安装包。[APK 构建](https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/packaging/android/build.py)
- [x] **高清 ZIP 导入与恢复。** 通过系统文件选择器选择多个同版本 ZIP，保留访问权限并按需读取，不复制或整包解压；支持重启恢复、补充缺包、更换资源包和标准图回退，存读档缩略图使用标准版。[安卓导入](https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/packaging/android/HdArtwork.java) · [高清读取](https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/src/render/hd_art/android.rs)
- [ ] **高清加载性能验收与优化。** 在真机测量连续快进和多图转场的帧耗时、内存峰值；核对按显示尺寸解码、预取、过期请求取消、每帧纹理上传量和缓存上限。高清图尚未准备好时继续使用标准图。[纹理缓存](https://github.com/MuRongxin/CLANNAD-remake/blob/android_platform/src/render/textures.rs)
- [ ] **Android 真机验收。** 检查离线启动、剧情推进、分支、转场、音画同步、触控、安全区、切后台恢复、跨重启存读档，以及高清导入、切换、补包与回退。

## macOS 平台适配

`macos_platform` 保持实验性，当前正式 Release 未提供 macOS 附件。已配置原生构建检查、应用打包和可选发行构建；当前使用临时本地签名。[源码分支](https://github.com/MuRongxin/CLANNAD-remake/tree/macos_platform) · [发布流程](.github/RELEASING.md)

- [x] **准备实验性构建与打包入口。** 已有 macOS 分支、原生构建检查，以及可选 Apple Silicon 应用包的发行流程。
- [ ] **macOS 实机验收。** 记录 Apple Silicon 上的构建、离线启动、剧情与影片、音频、存读档、窗口操作和高清包读取结果。
- [ ] **确认正式分发方式。** 明确签名、公证和安装说明，验证发行包后再决定公开提供 macOS 下载。

## 发布与下载服务

- [x] **发布 Linux、Windows、Android 游戏包。** v2.0.0 已提供三个平台的完整标准资源包；GitHub 附件采用 7z 分卷，下载同平台全部分卷后还原原始 APK、ZIP 或 TAR.GZ。[游戏发布页](https://github.com/MuRongxin/CLANNAD-remake/releases/tag/v2.0.0)
- [x] **独立发布高清美术扩展包。** 已发布 11 个独立 ZIP，每包自带 `art-upscaled/4x/` 目录。桌面版解压到游戏的 `assets/`，Android 在游戏内导入原 ZIP。[高清包发布页](https://github.com/MuRongxin/CLANNAD-remake/releases/tag/art-4x-20261126)
- [x] **提供独立 P2P 下载入口。** 三个平台原始游戏包与高清包各用独立磁力，服务器已配置做种、下载入口和开机自启。
- [x] **下载服务器端口监控与邮件通知。** 已部署每 60 秒查询映射的自动监控；变化后更新服务器配置和磁力／种子辅助地址，保留资源哈希，验证下载并发送邮件。
- [x] **保存 P2P 参考统计。** 已每 15 分钟保存 Tracker 完成计数、节点数和服务器上传量的私有历史快照；v1/v2 分开记录，不合并为唯一下载人数，也不包含 GitHub 下载。
- [x] **接入自动打包发布配置。** 已配置各平台固定源提交、签名校验、草稿 Release、分卷、校验文件与成功后公开的流程。[发布说明](.github/RELEASING.md)
- [ ] **完整验收自动发布流程。** 记录正式签名配置、完整构建试跑、附件下载与校验、失败任务重试及最终公开结果；保留现有正确签名与版本对应关系。
- [ ] **接通专题站下载信息自动同步。** 服务器能自动更新磁力和种子，但专题站链接与附件仍是静态文件，需要人工同步并重新发布。接入固定的 HTTPS 下载信息／种子入口，验证端口变化后的网页获取流程；接通前保留人工同步步骤。
- [ ] **落实备用做种与版本保留。** 复用已有原始包准备本地或其他备用做种节点，验证租赁服务器停止后仍有完整来源；新版本使用独立资源目录和种子，保留仍需分发的旧版本。

## 延后制作

- [ ] **4 月 14 日坡道相遇的动态 CG。** 待发丝边缘、嘴型和循环衔接能稳定保留原画效果后再评估。
- [ ] **片尾滚动字幕的后续调整。** 按用户要求暂缓；恢复时再核对最终内容、署名与实际演出。
