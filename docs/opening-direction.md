# 开场演出解析验证样本

此页记录已复核的89句序章基线，现保存为 `assets/story/prologue.json` 与 `assets/direction/prologue.json`。生产用的 `opening.json` 已扩展到477句／876条事件，详见 [章节制作说明](chapters-v5.md)。

基线 Git 提交为 `aaec418`。本样本用于验证全量分析所需的数据结构，当前项目重点已转向全量剧本、演出和设计基准；此处不代表完整原游戏已恢复。

`tools/parse_opening_direction.py` 从原始标签区段、跨场景调用及宏定义生成 `assets/direction/prologue.json`：156个顺序事件、89句台词、12次转场、7组并行演出、13次语音、3次音乐播放、2次异步淡出、7次等待及8项窗口操作。日期显示开关作为显式变量执行，余下11项姓名/日期数据/标题/成就元数据保留为明确的范围外项。调用和返回已内联，同时保留审计标记。

`tools/parse_gan.py` 导出38文件、299集合、19,954帧到 `assets/direction/animations.json`，包含原坐标、原字段、字节重建及独立工具逐帧校验记录。原图资源不足或模板绑定存在疑问的开场外项保留诊断。

此次在原有 150 项事件后追加 FGNG01E / BG011 的六项事件，边界推进至 `seen0414.ss:218` 的文本 680；后续白场和标题卡仍不在本段内。

已恢复参数及样本已实现的行为如下；原引擎运行等价另按 [处理账本](design/resolution-status.md) 验收：

- 转场编号0为500ms、4为2000ms，以 `_system_adv.ss` 中的实际赋值为准。
- `MFADE` 是异步音乐停止包络，与后置WAIT共用时钟。
- `TIMEWAIT_KEY` 结束等待时不推进其他并行任务的时钟；转场跳过只完成当前转场。原版全局SKIP开关和原生key_skip的合并规则仍需运行核对。
- 署名各对象按源位置、各自GAN起点、逐帧TR及坐标独立运行，保留对象分组复用和PSC_END清除规则。
- 天空由PSC6驱动，保留原长图纵向运动、Key标识、阳光与光晕层；没有执行被注释的BG080换图语句。Key标识直接使用原版 `SPSCKEY10` 透明贴图，包含 “presented by” 和图形Logo，按原GAN的隐藏帧、TR和显隐时间绘制；16:9适配保留原中心位置的映射与480×141比例，避免纵向压扁。来源与哈希见 `assets/branding/provenance.json`。
- 窗口开闭和临时400ms动画设置进入状态；重制样本保存等待、动画、包络和音乐位置，并采用菜单暂停演出/音频的策略。原版按任务类型的暂停及完整快照范围仍待独立对照。

新图和原图的几何/视觉适配仍有明确限制：天空两种原图块映射为同一张重绘图，采用cover/overscan保留云朵比例；阳光、光晕、署名线条和文字由新渲染器重画，保留时序与加算方式，形状并未逐像素核对；窗口动画mode保留，当前用透明度开闭实现，原生具体曲线/形态待对照。当前9首配乐的原frame循环点已接入，见[配乐播放](music-playback.md)；设备端音频时序、收集标志副作用和全部引擎primitive仍不作为本样本完成项。

```bash
python3 tools/parse_opening_direction.py
python3 -m unittest discover -s tools -p 'test_parse_opening_direction.py' -v
.build-deps/media-venv/bin/python tools/parse_gan.py --verify-ssu
bash tools/build.sh test --locked --all-targets
bash tools/build.sh build --locked
./launch.sh --x11 --smoke-test
./launch.sh --wayland --smoke-test
```

后续完整设计依据 [重制设计基准](design/reconstruction.md) 和 [原系统审计](design/original-engine.md)。
