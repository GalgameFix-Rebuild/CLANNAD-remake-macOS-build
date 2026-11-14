# 原版音频范围与循环语义

本次裁决对应 `VE-AUDIO-001`，并补查PCM通道配置和对象SAVE缺省值。结论来自固定原EXE的静态调用链、全部51条BGM配置、NWA头和现有WAV；本文件未把静态结论计为原版播放观测。

## 已确定的范围契约

Gameexe中每条BGM的五个字段依次是：逻辑名、资源名、**首次起点frame、终点frame（不包含该点）、循环重入frame**。三个整数的位置单位均是 **PCM sample frame，即每声道各一个sample组成的一帧**，不是毫秒，不是文件字节，不是交错双声道的标量sample总数。

此裁决只适用于已审计的 `SiglusEngine_Steam.exe`，SHA-256：

```text
116a1b6ab5902bb6dc49e25086b1ef6f07d941dbb090b497fb7a158e997dea2d
```

调用方另行决定是否循环。第三字段为0表示循环开启时从frame0重入，不表示禁用循环；`play_oneshot`不能由第三字段是否为0推断。首次起点和循环起点独立，loop不必大于等于start。

原生范围规整规则（VA `0x006DF31E–0x006DF3C0`）可以直接表达为：

```text
block_align = channels * (bits_per_sample / 8)
total_frames = decoded_pcm_bytes / block_align
end   = total_frames                 if raw_end == -1
        clamp(raw_end, 0, total_frames) otherwise
start = clamp(raw_start, 0, end)
loop  = clamp(raw_loop,  0, end)

initial_byte = start * block_align
end_byte     = end   * block_align
loop_byte    = loop  * block_align
首次区间 = [start, end)
后续区间 = [loop, end)               当调用方启用loop且loop<end
```

`99999999`不是另一种特殊EOF值。它只是大于实际长度的普通整数，按同一clamp分支变成音频总frame数；真正有独立分支的EOF值是`-1`。原配置全部51条的raw_start=0、raw_end=99999999，因此首次区间均为完整曲目，循环区间取决于各自第三字段。

## 直接原生证据

所有地址为PE32映像VA，image base为`0x00400000`。以下函数名称是审计描述名；不冒充二进制中原有调试符号。可机读报告保存每段的实际文件偏移、字节数、SHA-256及objdump反汇编。

| 证据ID | VA/关键指令范围 | 静态事实 |
| --- | --- | --- |
| `native.config_bgm` | `0x693EC9–0x693FB1`，尤其`0x693F0A–0x693F90` | 读取两字符串和三整数；每项stride60；三个整数顺序写到config的`+0xA48B8C/+0xA48B90/+0xA48B94`；第二值0会触发“结束位置为0，文件末尾应指定-1”的原错误文本 |
| `native.bgm_resolve_range` | `0x603F70–0x6040C2` | caller起点为-1时读取配置第一整数；取第二资源字符串；第二/第三整数传往播放初始化 |
| `native.range_setter_call` | `0x603E73–0x603EB5` | start/end/loop传给`0x6DF2C0`，循环启停和fade通过另外的参数/调用设置 |
| `native.wave_format` | `0x6DE54D–0x6DE604` | stream的`+4/+8/+12`写入PCM WAVEFORMATEX的声道数/位数/采样率，blockAlign由channels×bits/8得到；stream `+16`是解码字节长 |
| `native.range_clamp_and_frame_unit` | `0x6DF31E–0x6DF3C8` | 解码字节数除blockAlign求总frame；规整三整数；再逐个乘blockAlign写为byte位置；不是根据曲长“看起来像sample”猜单位 |
| `native.initial_seek` | `0x6DF0D0–0x6DF108` | 初始化将stream seek到首次byte位置并开始填播放buffer |
| `native.read_end_and_loop` | `0x6DEAD0–0x6DEB75` | 每次read长度不超过end-current，故end为exclusive；不足填buffer且loop启用时，在loop<end条件下seek到第三字段对应byte位置再读 |
| `native.nwa_stream_open` | `0x6E0D30–0x6E0D83` | NWA stream复制channels/bits/rate/解码字节长到统一stream字段 |
| `native.nwa_read_seek_tell` | `0x6E0DF0–0x6E0EA1` | NWA read将byte请求除blockAlign，读完乘回；seek/tell也经过blockAlign转换，与上层byte接口闭合 |

`C_nwa_stream`的RTTI名字为`.?AVC_nwa_stream@NT3@@`，type descriptor在`0x00B943BC`；vtable从`0x00B0506C`开始，open/read/seek/tell入口分别可定位到`0x6E0D30/0x6E0DF0/0x6E0E30/0x6E0E70`。工具检查RTTI名字与vtable地址，防止把相邻其他codec的方法混入证据。

WAVEFORMATEX的官方定义确认字段布局，PCM的blockAlign等于channels×bits/8，代表一个audio frame。原EXE对这些字段的写入与范围setter的换算一致。[Microsoft WAVEFORMATEX文档](https://learn.microsoft.com/windows/win32/api/mmreg/ns-mmreg-waveformatex)

## 51曲可机读元数据与核对

工具：[analyze_audio_semantics.py](../../tools/analyze_audio_semantics.py)。完整输出：`reference/model/audio-semantics.json`。

```bash
.build-deps/media-venv/bin/python tools/analyze_audio_semantics.py --self-test
```

默认读取官方目录的EXE/NWA、`reference/original/config/Gameexe.ini`和现有参考WAV，只写指定JSON及其原子替换临时文件，不执行原引擎、不修改原配置。可用`--game/--config/--wav-dir/--output`指定审计输入；引擎哈希不同会停止，不把这一构建的地址/契约套到其他版本。`--headers-only`明确跳过重解码，输出PCM对比状态为null，不能用于报告完整PCM通过。

每曲输出保留：配置index/两名称、三个原始数值及十进制原字面量、源行、NWA全头字段、文件哈希、frame数、blockAlign、实际时长、WAV/PCM哈希、规整后start/end/loop的frame/byte/秒、首轮/循环时长、各项验证状态。另保存解析器版本/哈希、native加速库哈希、objdump版本和完整原生证据片段。工具始终用十进制解析带前导0的数值。

本次全量核对结果：

| 项目 | 结果 |
| --- | --- |
| Gameexe BGM索引/数量 | 000–050连续，共51，名称无重复规范键 |
| 输入格式 | 51曲均44100Hz、双声道、16bit，blockAlign=4 bytes/frame |
| 总frame数/PCM字节 | 316,097,853 frames / 1,264,391,412 bytes |
| NWA结构 | scalar_sample_count、分块sample总数、解码字节数一致；offset表单调、首块定位和末块边界有效；packed_size等于文件长 |
| NWA→WAV格式/长度 | 51/51声道/采样率/位数/frame数完全一致 |
| 再次NWA解码→参考WAV PCM | 51/51完整PCM SHA-256匹配；这是同版本siglus-ssu重新解码的完整性核对，不当作第二个独立解码器 |
| 配置范围 | 51/51转换合法，0≤start≤end≤total，0≤loop<end；43曲loop非0，8曲loop为0 |
| 原版实际播放/循环接缝 | 此静态工具不执行，metadata保留runtime_verified=false；随后独立H对照结果见本文末节 |

NWA头的`sample_cnt`是交错标量sample总数；双声道时要除2才是frame数。例BGM01的NWA sample_cnt=21,656,882，PCM字节=43,313,764，而frame数=10,828,441。若误将配置242553除以88200，会把正确的5.500068秒循环点减半；若把原NWA sample_cnt直接当frame，总时长又会翻倍。

| 例曲 | 总frame / 首轮秒 | 第三原字段 / 循环起点秒 | 后续循环秒 |
| --- | --- | --- | --- |
| BGM01 | 10,828,441 / 245.542879819 | 242,553 / 5.500068027 | 240.042811791 |
| BGM02A | 5,354,900 / 121.426303855 | 273,390 / 6.199319728 | 115.226984127 |
| BGM02B | 9,533,421 / 216.177346939 | 7,840,721 / 177.794126984 | 38.383219955 |
| BGM16B | 5,894,502 / 133.662176871 | 3,012,019 / 68.299750567 | 65.362426304 |
| BGM30 | 3,216,066 / 72.926666667 | 0 / 0 | 72.926666667 |

秒数只是对原frame位置的派生表示。后续状态/资源库应保留整数frame，不将小数秒反复往返作为权威数据。压成OGG、重采样或更换解码后，需要核对新资源的解码时基与原frame映射，不能仅用编码容器表面的时长替代。

## PCM容量与对象SAVE附带裁决

PCMCH和PCMEVENT是两个独立配置计数，均为16；它们不是音乐WAV的物理声道数。Gameexe`:1329,1334`显式指定16，原生解析分别写config `+0xA4C760/+0xA4C764`（`0x693FB1–0x694043`）；同一默认初始化器在`0x68BB34–0x68BB45`也分别赋16。因此“原配置16/16”和“此构建缺省16/16”均有证据；通道抢占、duck和同通道淡出替换不由容量推导。

此前“object100没有显式SAVE，所以缺省未知”现在可由native证据消除：

- `0x68AF4A`设缺省object count=256；`0x68AF54–0x68AF75`遍历全部1024容量项，stride8，use/save两个字节同时写1，space_hide写0，object_disp_no写-1。
- `0x6922FA–0x692301`把单对象SAVE解析到同一记录的`+0x1E77D`；`0x692465–0x692478`对区间包含两端写同字段。
- Gameexe`:614,621–631`将count改为101，000–099显式USE/SAVE=1，100仅覆盖显示号0和space_hide=1。故该配置中 **object000–100均有USE/SAVE资格，object100的SAVE保留默认1**。
- `0x5F1140–0x5F1172`的对象遍历显示use/save门控，机器报告保留该片段；这只闭合配置资格，未证明存档内部包含哪些child字段、GAN游标、时钟、音频位置或完整调用栈。

这些值输出于JSON的`configuration_resolution`。默认资格与完整快照语义是不同结论，不将此发现升级为`VE-SAVE-001`所有子项都完成。

## 最小原版运行对照输入

主线程独立运行隔离原版；本节为`VE-AUDIO-001`的H实验输入规格。使用同一BGM01，不传start_pos覆盖，不加fade，固定总/BGM音量并关闭配音duck；用与参考WAV的相关性定位切点，分离录音前导/原版初始化与源音频时间。A/B已采录，测量结果见末节；C仍待验证。

| variant | 实验BGM三整数 | 静态契约预测 |
| --- | --- | --- |
| A | `0,88200,44100` | 首轮WAV[0,88200)为2秒，之后重复[44100,88200)，周期1秒 |
| B | `22050,88200,44100` | 首轮[22050,88200)为1.5秒，随后同样周期1秒 |
| C | `0,-1,44100`，或原BGM01配置 | 验证EOF分支/超长end规整；需长录音或另用已知短音频探针，不将两秒实验等同于整个EOF路径已测 |

BGM01前0.5秒已非静音；0–0.5、0.5–1、1–1.5、1.5–2秒的原WAV RMS约为-29.8/-23.5/-20.8/-18.7dBFS，适合短段相关性。A/B可快速区别frame/交错sample/毫秒假设，并区别首次起点与循环重入位置。原版音频buffer/设备延迟、听感无缝、正常play与oneshot的循环flag、seek到末尾后的行为另记录实际结果，不由本次静态read循环自动宣告通过。

## 实现边界

可以据此确定新数据字段、循环frame换算、尾端exclusive、EOF规整和此构建的配置默认值；无需再用“BGM三个字段语义未知”阻挡这一部分设计。以下A/B只闭合已测有限范围的首次起点/循环重入运行行为；EOF、停止尾处理、fade/duck曲线、暂停/恢复位置和保存音频状态仍按[验证计划](verification-plan.md)各自用例处理。原配置的循环重入点不可替换成“seek恢复点之后的尾段永久循环”，也不能将所有曲目默认从头循环。

## A/B原引擎录音对照结果

分析工具：[verify_audio_probe.py](../../tools/verify_audio_probe.py)，使用已有全局python3/numpy：

```bash
python3 tools/verify_audio_probe.py --self-test
```

结果在`reference/model/audio-runtime-verification.json`，状态为`specified_for_tested_ranges`，`runtime_verified_for_tested_ranges=true`，同时`full_audio_runtime_parity=false`。静态metadata不被改写；运行账本独立引用它的SHA-256。

H样本分别为`reference/verification/harness-v1/runs/audio-loop-zero-v1/`与`audio-loop-offset-v1/`。manifest记录Wine10.16 Staging、独立Profile/savedata、bwrap只读挂载原目录，以及原EXE/SceneZH.pck/GameexeZH.dat的前后相同哈希。验证工具再次核对manifest中全部输入文件、实际BGM01.nwa与静态资源哈希、完成标志Z1999=734921、配置中的唯一BGM000项及未覆盖start_pos的单次play调用。它只读录音；分析前后audio.wav哈希相同。

两次共同探针源码SHA-256为`994bfa3b33a4d66f18aa010b1f530c7501f67b986937421b891f7f8122778f39`，参考`BGM01.wav`的SHA-256为`1e9db04b892f563cafa4884f84cf8aceb2de71ab5e1ba92ba1526ac0bec16e35`。probe在play后等待合计6500ms再stop；输入配置分别为A=`0,88200,44100`，B=`22050,88200,44100`。

| 项目 | A：audio-loop-zero-v1 | B：audio-loop-offset-v1 |
| --- | --- | --- |
| started UTC | 2026-11-14T00:19:26.710477+00:00 | 2026-11-14T00:22:23.238969+00:00 |
| 录音长度 | 13.000秒 | 13.050秒 |
| source/Gameexe.ini SHA-256 | `50c5ed72bda26399a37f27f2861f22629bcbc83fd18c2acbffd0fb5e07fc376d` | `afc886cb0e3f1fbdc99211bb7cc2c0ce83e1a634de5d3c8766f59e5a29daee36` |
| audio.wav SHA-256 | `2bc6020031677c9255b3c9de91dad053115ece863ff4ed85c0efd902b63e1000` | `cefb937079b38ac25d3eac7f612dc478a101196a98f295c11f9918bc724a1362` |
| manifest.json SHA-256 | `e89645b97fc8f2c0a4f87667aac506e7c7b445453d8a7bd6791ae31e77dd6dea` | `b47b9a9d1ff2b2862485b7eb41db5abd07530345afd0c596de13530a0970ba62` |
| result.json SHA-256 | `b05c78d55ed5de87e263c8047bf41efbfab559584782b6363e4e920a2f8b29d0` | `a87891fb0f2bcb85a773a6246dce478566c8a02c89ebb055a7b9c62a6d3efbc6` |

### 对齐、模板与误差

录音与参考均为44100Hz双声道16bit。工具采用零均值归一化FFT相关，先以首次独有片段固定一个capture offset，再按原frame构造完整预计PCM序列。**不做弹性对齐、时间伸缩或跳过内部低相关窗口**。启动静音用实际能量门槛排除，避免FFT微小舍入误差在零能量窗口上产生伪高相关。

| 测量 | A | B |
| --- | ---: | ---: |
| 首次独有模板 | source[0,0.5) | source[0.5,1) |
| 录音offset | 268832 frames / 6.095963719s | 270540 frames / 6.134693878s |
| offset模板NCC | 0.999455409 | 0.999368007 |
| 首次end→loop边界，相对音频原点 | 2.000000000s | 1.500000000s |
| 后续边界 | 3、4、5、6秒 | 2.5、3.5、4.5、5.5秒 |
| 所测回环周期min/median/max | 1.000000000s | 1.000000000s |
| 后续完整循环数 | 4 | 4 |
| 已验0.5秒模板的最低NCC | 0.999368685 | 0.999368007 |
| 模板/边界的最大采样格偏差 | 0 frames | 0 frames |

上述offset包含录音前导、引擎首次初始化与输出链延迟，不能当作设备延迟单项。测量分辨率为1/44100秒≈22.676微秒，验收时序容差预设为2ms；“0 frames偏差”只描述本次采样格结果，不表示真实外部时钟误差为零。

对source起点0、0.5、1、1.5、2秒分别取0.5秒模板：

| source区段 | A强相关峰数（NCC≥0.985） | B强相关峰数 |
| --- | ---: | ---: |
| [0,0.5) | 1 | 0 |
| [0.5,1) | 1 | 1 |
| [1,1.5) | 5 | 6 |
| [1.5,2) | 5 | 5 |
| [2,2.5)负对照 | 0；最高0.330045396 | 0；最高0.330018399 |

B省略的[0,0.5)负对照最高NCC为0.622165617，未达到模板门槛。每次end→loop另用跨越接点的200ms拼接模板验证，A/B的五个边界NCC均约0.9994365。结果支持两次首次起点不同、end均2秒、随后回到1秒而不是回到各自首次起点；还排除了本片段中的“整数按毫秒”或“双声道交错sample计数减半”假设。

### 连续区间与停止尾部

额外以100ms窗口、50ms步长，对播放前6.3秒的左、右、mono分别比较，共375项/次；预计静音窗口检查是否实际静音，其他窗口要求NCC≥0.990，并记录实际增益。

| 连续检查 | A | B |
| --- | ---: | ---: |
| 最低NCC（含左右声道） | 0.996095871 | 0.998869331 |
| 最小/最大估计增益 | 0.995790633 / 0.999784228 | 0.998888925 / 0.999734540 |
| 失败窗口 | 0/375 | 0/375 |

这一区间未观察到dropout/underrun或时轴跳变；结论以记录的窗口和相关性分辨率为限。工具自测包含100ms内部静音注入，必须失败；错误半周期模型也必须失败；纯静音不能生成通过的相关峰。

**末端不计通过**：预先为6500ms的主动stop保留最后200ms，不用于循环合同验收。仍完整记录与该区重叠的最后0.5秒模板：A在相对6.0秒的source[1,1.5)NCC=0.939436930；B在相对6.0秒的source[1.5,2)NCC=0.971018423，均低于模板门槛，JSON明确标`not_accepted_as_pass`。其位置与stop/输出buffer尾边界相容，但本录音不能单独裁定尾部具体机制，不能声称整段6500ms无任何尾部缺口或停止时序已验证。

因此运行结论是：**固定原EXE在这两个H配置下，前6.3秒的首次范围和至少四轮后续[1,2)回环与静态契约一致**。这不是全部51首自然EOF、oneshot、暂停/seek、duck、保存恢复或停止尾处理的运行验证，也没有更改这些用例的未知状态。
