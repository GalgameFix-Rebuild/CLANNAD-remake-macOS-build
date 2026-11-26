# CLANNAD remake 功能待办

清单跟踪剧情章节之外的功能和移植工作。Linux 原生版已完成下列 8 项玩家功能。剩余 11 项包括 Windows 4 项、Android 6 项，以及延期的坡道动态 CG。

## 优先修复

- [x] **让「影片声音」控制片头动画。** 片头使用影片音量和静音开关，返回剧情后，配乐使用背景音乐音量。[混音实现](src/audio.rs)

## 阅读与分支

- [x] **从历史中的指定台词继续。** 点击行首箭头，台词和场景倒放至目标句，再从该句继续。可跳过回溯动画。行内的语音按钮仍可单独重听。[前端原型](../ui-preview/history/index.html) · [原版历史回跳](reference/original/scripts/source/_system_bklog_load.ss) · [当前历史页](src/ui/history.rs)

## 鉴赏与通关反馈

- [x] **CG 鉴赏。** 从标题页的 Extras 进入，按原版顺序浏览全部 68 组、174 张 CG（含差分）。左侧选择场景，右侧可轮播、点缩略图或放大对照。背景随当前 CG 切换，保留光玉和自适应文字颜色。剧情中看过的差分会持久记录。[鉴赏目录](assets/cg-gallery/catalog.json) · [原版 CG 表](reference/original/localization/cgmodetbl.dbs.csv) · [前端原型](ui-preview/cg-gallery/index.html)
- [x] **音乐鉴赏。** 从标题页的 Extras 进入，原版 45 首曲目支持播放、暂停、续播、切歌和进度拖动，可按已听记录筛选。[原版音乐室](reference/original/scripts/source/_system_omake.ss)
- [x] **标题页光玉演出。** 树下光玉随永久进度逐颗出现，集齐 13 颗后播放同步光效和铃声。运行 `python3 tools/preview_title_lights.py 13` 可用临时进度预览，颗数可选 0 到 13。[原版标题脚本](reference/original/scripts/source/_system_title.ss) · [标题绘制](src/ui/title.rs)
- [x] **真结局标题背景。** 看过真结局后，标题切换至有汐的树林重制图。After Story 沿用常驻入口。[原版标题脚本](reference/original/scripts/source/_system_title.ss)
- [x] **按路线选择片尾名单。** 智代、杏、风子使用 `SR_NAME1`，琴美使用 `SR_NAME2`，其余路线使用 `SR_NAME3`。美佐枝片尾先显示樱花与本地化字卡。[原版片尾分支](reference/original/scripts/source/seen9999.ss) · [当前片尾绘制](src/ui/stage.rs)
- [x] **本地成就系统。** 从标题页的 Extras 查看 22 项成就，沿用已审阅的三栏界面。正常游玩解锁时，白底提示立即从左下角滑入并淡入，完整显示 2 秒后向左滑出并淡出。记录保存在本地，章节复查不触发解锁。[前端弹窗预览](ui-preview/achievements/notice.html) · [本地实现](src/ui/achievements.rs)

## Windows 平台适配

首版面向 Windows 10/11 x64。玩家解压便携 ZIP 后，双击 `clannad-remake.exe` 即可离线游玩学园篇和 After Story。标准剧情、美术、字体、语音、配乐和影片全部内置于可执行文件。玩家选装的 4× 高清包使用 `assets/art-upscaled/4x/`。[现有构建](build.rs) · [高清包加载](src/render/hd_art.rs)

1. [ ] **验证完整标准资源内嵌。** 用全量素材生成 Windows x64 发行版，将 `clannad-remake.exe` 单独复制到空目录。断网后启动，抽查标准立绘、配音、配乐及真结局动画。[当前资源嵌入](build.rs)
2. [ ] **跑通 Windows x64 原生构建。** 在 Windows 上编译并启动，确认 DirectX 12 渲染、WASAPI 播放和本地存档可用。将验证通过的构建步骤接入现有 Windows CI 入口。[平台配置](platforms.json) · [构建工作流](.github/workflows/desktop.yml)
3. [ ] **生成便携 ZIP。** 归档内置完整标准资源的 `clannad-remake.exe`，随附说明与许可。4× 高清包独立分发，选装后默认启用，单图缺失时回退到标准图，存读档缩略图使用标准图。[现有打包脚本](tools/package.py)
4. [ ] **用发行包在 Windows 10 和 11 实机验收。** 在未安装开发工具的干净系统中，将发行 ZIP 解压到中文路径，断网双击启动，检查窗口缩放、全屏和键鼠操作。抽查序章和 After Story 的剧情推进、分支、转场、音画同步及跨重启存读档，并验证标准版与高清包两种配置。

## Android 平台适配

目标是直接分发内含完整标准音画的签名 APK，安装后可离线游玩，4× 高清包通过 GitHub Releases 单独提供。桌面版已有后台解码、纹理缓存、标准图回退和清单校验，可供移植复用。Android 的应用入口、包内读取、ZIP 授权导入和真机性能仍待实现或验收。[高清包加载](src/render/hd_art.rs) · [纹理缓存](src/render/textures.rs)

1. [ ] **接入 Android 原生入口。** 复用 Rust 的剧情、分支、界面绘制、音频及存档逻辑。接入 Android 窗口生命周期、Vulkan 渲染、AAudio 和应用存档目录，处理切后台后的暂停与恢复。[当前游戏入口](src/main.rs) · [存档实现](src/persistence.rs)
2. [ ] **适配横屏和触控。** 设置页仅移除「窗口／全屏」和「键鼠设置」，保留「高清／标准」切换及其余玩家功能。为现有界面适配触摸、系统返回和屏幕安全区。[显示设置](src/ui/settings.rs)
3. [ ] **验证单 APK 的资源和安装。** 沿用现有资源编号，按需从 APK 读取随包交付的标准音画。按运行清单去重并测量包体，验证完整资源能打进单个可签名、可安装的 APK。[当前资源嵌入](build.rs)
4. [ ] **发布并导入 4x 素材。** 在 GitHub Releases 按独立 ZIP 发布，每个附件小于 2 GiB。安卓玩家选择「高清」时，若尚无可用素材包，直接弹出系统文件选择器，支持一次选中多个本地 ZIP。校验后保留对原 ZIP 的访问权限，按需从包内读取图片，省去整包解压占用的空间。首次导入成功后自动启用高清，之后记住切换选择。取消选择时继续使用标准图，包无法访问或个别图片缺失时回退到标准图，存读档缩略图使用标准版。[现有高清包加载](src/render/hd_art.rs) · [GitHub Releases 限制](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)
5. [ ] **控制高清加载开销。** 在后台按实际显示尺寸解码，预取下一张已知需要的图片，快进时丢弃过期请求。控制每帧纹理上传量、解码队列和纹理缓存。高清图准备期间用标准图继续演出。[当前纹理缓存](src/render/textures.rs)
6. [ ] **在 Android 真机验收。** 验证安装、离线启动、剧情推进、分支、转场、音画同步、触控、切后台恢复及跨重启存读档。用中低端设备实测连续快进和多图转场的帧耗时、内存峰值，并检查高清导入、切换和回退。

## 延后制作

- [ ] **4 月 14 日坡道相遇的动态 CG。** 前端已保留风吹头发的样片，待发丝边缘、嘴型和循环衔接都能稳定保留原画效果后再评估。
