# 第一章演出对照验收

范围：雪原序章（`seen6900 Z00`）及4月14日全日（`seen0414 Z00`），直到跳转4月15日。

**本表是源码与导出演出数据的逐行静态核对（T），不等于原版自然播放（N）验收通过。** 原版采集与剩余问题见[观察账本](chapter-one-observations.md)。

## 可重复检查

```bash
python3 tools/audit_chapter_one.py --check
```

当前：574条有效源行，299段台词，546条导出演出事件。完整逐行映射、输入SHA-256及诊断写入 `artifacts/chapter-one-audit.json`。

工具直接读原脚本与导出JSON，不调用章节编译器。分别检查台词编号、背景与人物绑定、转场编号及毫秒数、配音编号及演员、异步配乐淡出、固定与可点击等待、完整日期宏和时间经过宏。分支各自保留源位置，不将不同路线拼接成一条实际游玩记录。

## 场景及合成顺序

每一行是原始脚本中的一次画面提交或复合过场；人物表情差分也单列，便于定位漏图或错图。`wipe=脚本编号/引擎编号`。

| 原脚本位置 | 原资源与时序 | 静态映射 |
|---|---|---|
| `seen6900.ss:13` | SIRO; wipe=4/0; 2000ms | 已核对 |
| `seen6900.ss:22` | BG300; wipe=4/0; 2000ms | 已核对 |
| `seen6900.ss:60` | KURO; wipe=4/0; 2000ms | 已核对 |
| `seen0414.ss:64` | BG031; wipe=4/0; 2000ms | 已核对 |
| `seen0414.ss:89` | BG033; wipe=4/0; 2000ms | 已核对 |
| `seen0414.ss:104` | KURO; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:140` | FGNG01A; wipe=4/0; 2000ms | 已核对 |
| `seen0414.ss:156` | FGNG01B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:170` | FGNG01C; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:197` | FGNG01D; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:209` | FGNG01E; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:216` | BG011; wipe=4/0; 2000ms | 已核对 |
| `seen0414.ss:225` | SIRO; wipe=4/0; 2000ms | 已核对 |
| `seen0414.ss:227` | SIRO + FGMS32; wipe=3/0; 1000ms | 已核对 |
| `seen0414.ss:229` | SIRO; wipe=3/0; 1000ms | 已核对 |
| `seen0414.ss:230` | SIRO + FGMS33; wipe=3/0; 1000ms | 已核对 |
| `seen0414.ss:232` | SIRO + FGMS34; wipe=3/0; 1000ms | 已核对 |
| `seen0414.ss:234` | SIRO; wipe=3/0; 1000ms | 已核对 |
| `seen0414.ss:241` | 0414 / SCLAB00 / SCLAP00 / SCLA0414_ZH; 4800ms | 已核对 |
| `seen0414.ss:246` | KURO; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:258` | BG021A; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:281` | BG021H; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:299` | BG033Y; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:309` | BG031Y; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:320` | KURO; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:330` | BG008Y; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:338` | BG010Y; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:349` | BG031N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:359` | KURO; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:364` | BG034N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:388` | BG045N; wipe=2/101; 1500ms | 已核对 |
| `seen0414.ss:404` | BG045N + CGSH24B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:413` | BG045N + CGSH10B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:420` | BG045N + CGSH11B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:431` | BG045N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:435` | BG045N + CGSH23B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:440` | BG045N + CGSH16B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:454` | BG045N + CGSH23B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:462` | BG046N; wipe=2/101; 1500ms | 已核对 |
| `seen0414.ss:469` | BG046N + CGSH23B; wipe=20/1; 0ms | 已核对 |
| `seen0414.ss:475` | BG046N + CGSH16B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:483` | BG046N + CGSH23B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:489` | BG046N + CGSH16B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:496` | BG046N + CGSH18B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:503` | BG046N + CGSH13B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:508` | BG046N + CGSH10B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:514` | BG046N + CGSH23B; wipe=20/1; 0ms | 已核对 |
| `seen0414.ss:520` | BG046N + CGSH27B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:531` | BG046N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:536` | BG046N + CGSH23B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:542` | BG046N + CGSH23B; wipe=20/1; 0ms | 已核对 |
| `seen0414.ss:548` | BG046N + CGSH26B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:560` | BG046N → KURO → BG046N; 1000+1000ms; portraits cleared | 已核对 |
| `seen0414.ss:568` | BG046N + CGSH23B; wipe=20/1; 0ms | 已核对 |
| `seen0414.ss:574` | BG046N + CGSH16B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:579` | BG046N + CGSH15B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:588` | BG046N + CGSH16B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:597` | BG046N + CGSH23B; wipe=20/1; 0ms | 已核对 |
| `seen0414.ss:603` | BG046N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:609` | BG046N + CGSH23B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:618` | BG046N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:628` | BG046N + CGSH23B; wipe=20/1; 0ms | 已核对 |
| `seen0414.ss:634` | BG046N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:640` | BG046N + CGSH17B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:645` | BG046N → KURO → BG046N; 1000+1000ms; portraits cleared | 已核对 |
| `seen0414.ss:655` | BG046N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:657` | BG046N + CGSH18B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:666` | BG046N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:671` | BG046N + CGSH18B; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:677` | BG046N; wipe=0/0; 500ms | 已核对 |
| `seen0414.ss:808` | KURO; wipe=4/0; 2000ms | 已核对 |

## 核对边界

- 所有映射通过仅表示没有本工具所检查的漏项；不证明原引擎像素、实际输入优先级或音频设备时序。
- wipe101使用确定性溶解；quake013使用原周期/幅度的确定性位移；窗口、日期底板与文字使用16:9重绘布局。这些是已声明适配。
- 同曲再次MPLAY、文字等待、连点、快进、自动播放、暂停和存读档仍须分别保留原版自然路径或最小探针的运行证据。
- 剧情分支和存档可达性另由现有Rust/Python测试验证；此表不把那些测试计为原版自然剧情观测。
