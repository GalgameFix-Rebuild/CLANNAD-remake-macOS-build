# 原版配乐循环区间

游戏按 PCM 采样帧记录曲目位置。循环播放时，首次使用 `[start,end)`，随后重复 `[loop,end)`。一个采样帧包含每个声道各一个样本。原配置的 `99999999` 按音频的实际长度截取。[原版音频规格](design/audio-semantics.md)

下表摘录最初 9 首的区间。当前清单有 51 项，包含片头声轨，音乐鉴赏室另有自己的曲目表。[播放区间](../assets/audio/music-loops.json) · [音乐鉴赏目录](../assets/audio/music-room.json)

| 运行主题 | 原资源 | 首次终点frame | 循环重入frame |
|---|---|---:|---:|
| fantasy | BGM26A | 8,577,804 | 1,359,742 |
| town | BGM01 | 10,828,441 | 242,553 |
| nagisa | BGM02A | 5,354,900 | 273,390 |
| title | BGM30 | 3,216,066 | 0 |
| BGM08A | BGM08A | 3,774,572 | 142,699 |
| BGM08C | BGM08C | 4,469,286 | 161,965 |
| BGM10 | BGM10 | 3,147,521 | 197,885 |
| BGM10B | BGM10B | 6,144,510 | 305,062 |
| BGM14 | BGM14 | 4,276,296 | 393,629 |

清单中的 50 项使用 44,100 Hz 双声道，片头 `OP00` 使用 48,000 Hz 双声道。片头与真结局动画均受「影片声音」控制。真结局动画另用片段自带的连续声轨。[混音实现](../src/audio.rs)

## 播放与恢复

`src/audio/music.rs` 在首次载入时把当前一曲解码为PCM，确认实际声道、采样率、完整frame数与原NWA一致。播放器按整数frame读这个缓冲区，到达exclusive end直接回到loop；不依赖编码器分包seek，也不重复播放前奏。缓存只保留当前一曲，切曲时释放上一曲；同曲读档复用PCM分配。例如 `BGM01` 的 PCM 约占 82.6 MiB。

构建解码器时显式声明byte length、seekable和gapless。仅用默认 `Decoder::try_from(Cursor)` 时，当前解码器会在部分OGG结尾保留编码填充；例如BGM26A多116 frames。显式声明后，现用配乐完整解码长度均精确等于原NWA frame数。

存档仍记录运行时的累计毫秒。恢复时先用整数运算换算到累计frame：首次区间内取 `start+elapsed`，超出首次区间后取 `loop+(elapsed-(end-start))%(end-loop)`。不再对整曲长度取余，也不会把恢复点之后的尾段当作新的循环。若rodio在左右声道之间调用seek，保留下一sample的声道顺序。

## 验证与边界

```bash
bash tools/build.sh test --locked audio:: -- --nocapture
```

合成双声道PCM测试覆盖不同首次/循环起点、循环起点早于首次起点、多个完整循环、读档恢复、多轮seek、声道顺序和非法区间。当时的 26 曲测试完整解码并核对原frame数、声道和采样率，再把循环后的输出与独立线性解码取得的原循环位置样本比较。元数据核对还检查原配置、OGG哈希和ffprobe的granule frame数，结果保存在 `artifacts/music-playback-verification.json`。

该次验收覆盖当时的 26 首曲目及其循环和恢复映射。OGG 使用有损转码，音频设备延迟、配音压低配乐及原生淡入淡出曲线按原版音频验证计划另行验收。

## 同曲重复播放的有限原引擎验证

`seen0414.ss:691,710` 两次调用 `@MPLAY(＠春原)`。使用固定原EXE、原BGM10B完整配置和现有隔离harness验证，完成标志均已观察，原EXE/PCK/config前后哈希不变。以下为H位置getter结果，不是自然剧情N对照。

| H样本 | 操作与观察 | 有限结论 |
|---|---|---|
| `audio-replay-same-v1` | play后请求等待2000ms，重复play前/后 `get_play_pos` 都为66591；再请求等待2000ms后为133623 | 正在播放且没有stop/fade的同曲调用保留当前位置 |
| `audio-replay-fade-v1` | stop(1000)后请求等待200ms，play前65268、play后立即0，再等1500ms后40572 | 被测stop进行中再次play同曲会从0重启 |
| 同一fade样本后半 | 第二次stop(1000)后等1500ms，play前/后均0，再等1000ms后29547 | 完成停止后重新play从0开始并继续推进 |

第一个样本录了独立null sink输出，但完整录音未通过既定相关性验收：开头0.5秒模板最高NCC约0.950，短窗的源/捕获偏移不恒定。因此不以该录音宣称连续PCM、无dropout或2000ms的实际输出时序正确，也不通过重新对齐来隐藏中断。第二样本未请求录音，仅验收保存到原引擎全局寄存器的位置读数；它也不证明fade音量曲线或设备延迟。

探针源码为 `tools/probes/audio-replay-same.ss` 与 `audio-replay-fade.ss`。复核工具检查全部输入与快照哈希、原BGM10B配置/资源、完成标志、源码调用次序及位置读数：

```bash
python3 tools/verify_audio_replay.py reference/verification/harness-v1/runs/audio-replay-same-v1
python3 tools/verify_audio_replay.py reference/verification/harness-v1/runs/audio-replay-fade-v1 --fade
```

每组原始输入、manifest、global.sav、result及分析位于各自的 `reference/verification/harness-v1/runs/<样本名>/`；第一组另保留未经编辑的 `audio.wav`。不把getter语义扩大为完整音频保真结论。
