# CLANNAD remake 功能待办

对照官方简体中文版，记录剧情章节之外的功能缺口。以下按建议的处理顺序排列。

## 优先修复

- [x] **让「影片声音」控制片头动画。** 片头使用影片音量和静音开关，返回剧情后，配乐使用背景音乐音量。[混音实现](src/audio.rs)

## 阅读与分支

- [x] **从历史中的指定台词继续。** 点击行首箭头，台词和场景倒放至目标句，再从该句继续。可跳过回溯动画。行内的语音按钮仍可单独重听。[前端原型](../ui-preview/history/index.html) · [原版历史回跳](reference/original/scripts/source/_system_bklog_load.ss) · [当前历史页](src/ui/history.rs)

## 鉴赏与通关反馈

- [x] **CG 鉴赏。** 从标题页的 Extras 进入，按原版顺序浏览全部 68 组、174 张 CG（含差分）。左侧选择场景，右侧可轮播、点缩略图或放大对照。背景随当前 CG 切换，保留光玉和自适应文字颜色。剧情中看过的差分会持久记录。[鉴赏目录](assets/cg-gallery/catalog.json) · [原版 CG 表](reference/original/localization/cgmodetbl.dbs.csv) · [前端原型](../ui-preview/cg-gallery/index.html)
- [x] **音乐鉴赏。** 从标题页的 Extras 进入，原版 45 首曲目支持播放、暂停、续播、切歌和进度拖动，可按已听记录筛选。[原版音乐室](reference/original/scripts/source/_system_omake.ss)
- [x] **标题页光玉演出。** 树下光玉随永久进度逐颗出现，集齐 13 颗后播放同步光效和铃声。运行 `python3 tools/preview_title_lights.py 13` 可用临时进度预览，颗数可选 0 到 13。[原版标题脚本](reference/original/scripts/source/_system_title.ss) · [标题绘制](src/ui/title.rs)
- [ ] **真结局标题背景。** 有汐的树林重制图就绪后，按真结局旗标切换背景。After Story 沿用常驻入口。[原版标题脚本](reference/original/scripts/source/_system_title.ss)
- [ ] **按路线选择片尾名单。** 接入原版的片尾分支。先核对琴美线的 `SR_NAME2` 和使用 `SR_NAME3` 的普通路线，分别从结局进入，确认显示各自的署名图。[原版片尾分支](reference/original/scripts/source/seen9999.ss) · [当前片尾绘制](src/ui/stage.rs)
- [x] **本地成就系统。** 从标题页的 Extras 查看 22 项成就，沿用已审阅的三栏界面。正常游玩解锁时，白底提示立即从左下角滑入并淡入，完整显示 2 秒后向左滑出并淡出。记录保存在本地，章节复查不触发解锁。[前端弹窗预览](../ui-preview/achievements/notice.html) · [本地实现](src/ui/achievements.rs)

## 延后制作

- [ ] **4 月 14 日坡道相遇的动态 CG。** 前端已保留风吹头发的样片，待发丝边缘、嘴型和循环衔接都能稳定保留原画效果后再评估。
