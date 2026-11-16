# 开场十个场景

此页记录已完成的十张开场CG。后续完整第一章及第二章前两场新增11张背景和34张人物差分，详见 [章节制作说明](chapters-v5.md)。

在同一个 Rust 桌面工程内实现，Linux 原生为当前开发主线。保留原剧情、原中文与原声，先按用户提供的八个原版截图重制，再按原剧本顺序推进 FGNG01E 和 BG011 两个镜头；逻辑画布为 16:9。图片使用内置 image_gen 参考干净原图绘制；字幕与制作人员署名在程序里绘制。

## 镜头与素材

| 场景回看 | 原素材 | 新图 | 对应台词位置 |
|---|---|---|---|
| 白色世界 | BG300 | `assets/art/opening-v3/snow.png` | `prologue.1000160` |
| 上学的路 | BG031 | `assets/art/opening-v3/road.png` | `hill.00040` |
| 空荡的校门 | BG033 | `assets/art/opening-v3/gate.png` | `hill.00160` |
| 仰望天空 | BG080 | `assets/art/opening-v3/sky.png` | `hill.sigh` |
| 树下的女孩 | FGNG01A | `assets/art/opening-v3/nagisa-a.png` | `hill.girl` |
| 轻轻点头 | FGNG01B | `assets/art/opening-v3/nagisa-b.png` | `hill.nod` |
| 你喜欢这所学校吗 | FGNG01C | `assets/art/opening-v3/nagisa-c.png` | `hill.question` |
| 惊讶的回眸 | FGNG01D | `assets/art/opening-v3/nagisa-d.png` | `hill.surprised` |
| 风起时的渚 | FGNG01E | `assets/art/opening-v4/nagisa-e.png` | `hill.breeze` |
| 樱花坂道 | BG011 | `assets/art/opening-v4/uphill.png` | `hill.uphill` |

新图接近 16:9：除风起镜头为 1671×941 外，其余为 1672×941，均保留生成器的原始PNG字节；运行时逻辑画布为精确的 1280×720，窗口保持等比显示。以原 4:3 画面的场景结构、视点和情绪为依据向两侧扩展，未直接拉伸旧图片。

## 美术与界面

采用当代日系视觉小说风格：细腻线条、协调的五官和眼睛比例、柔和自然光影、细致的材质和有层次的景深。保留渚的棕色短发、两根长发束、红色发夹、琥珀色眼睛，以及奶黄色外套、白色双酒红条纹水手领和深蓝高领内衫。

2026-11-15 根据用户确认的樱花画风更新渚的全部五张开场CG，覆盖4月14日36段使用这些画面的台词。采用通透琥珀眼睛、暖红棕发色、金红逆光和丰富的樱花光影，分别保留沉默、闭眼点头、轻声发问、惊讶回眸与风起的表情和动作。A使用已确认的新图，B/C/D以新A保持连续性，E以新D延续回眸；旧版本仅作为各镜头表情及动作参考。完整本次提示词与实际输入哈希见 [制作记录](../assets/art/style-trials/nagisa-sakura-preview-v1/provenance.json)，正式来源清单同步更新。

同日为4月15日“坂道再会”更新共用的 `BG011` 坂道背景，保留道路、石墙和树列透视，光色与新渚画风衔接；本页“樱花坂道”镜头也使用该新背景。记录见 [坂道再会制作记录](../assets/art/style-trials/nagisa-april15-sakura-v1/provenance.json)。

先生成 A 作为人物与背景基准，再以同一基准和原 B/C/D 分别制作表情，避免每个镜头换一张脸。四个表情依次是沉默犹豫、闭眼低头、轻声发问和惊讶回头。完整提示词、输入参考、连续性基准和文件哈希见 `assets/art/opening-v3/provenance.json`，根目录 `art-prompts.json` 同步保存。新增 E 镜头以上一张 D 重绘图作为连续性基准，保留背景和人物设计，参照原 E 图加入风中的发梢与花瓣；BG011 参照原图重绘向右上方延伸的樱花坂道、左侧石墙与两侧绿篱，记录位于 `assets/art/opening-v4/provenance.json`。

阅读界面延续原作蓝色对话带，改为半透明深蓝底、柔和上沿、独立姓名框、浅色正文与收敛的底部操作栏。颜色为深蓝 `#061124`、雾蓝 `#BED1EC`、浅白 `#F2F6FE`，保留樱花粉和植被绿给画面。默认使用嵌入的 Noto Sans CJK SC（思源黑体），以 27 像素正文和 1.5 倍行距阅读。画面和人物是视觉重点，界面提供稳定对比度。

## 剧情、声音与范围

`assets/story/opening.json` 包含 89 句原中文：`seen6900` 文本编号 1000020～1000230，加 `seen0414` 文本编号 20～680。每句保留源行号与文本编号，包含 13 段渚的原配音。演出由 `assets/direction/opening.json` 的原始事件流驱动，包含序章前三句白场、之后雪原、小镇前后的黑场及PSC天空动画。当前是有限片段的解析验证样本，通用Siglus解释、原生算法与重绘映射差异仍需核对，详见 [开场演出解析](opening-direction.md)。

音乐顺序为 `BGM26A`（幻想のテーマ）、`BGM01`（町）、`BGM02A`（渚）。序章暂停自然环境循环音。已有原语音未重新生成。制作人员署名来自 `seen9076.ss` 的原始定义。

音频设备在图形资源解码和上传完成后才启动，避免冷启动时同时加载多张新图影响实时播放。直接进入指定镜头时，窗口准备好后再开始该镜头的配乐与配音。

当前接到樱花坂道的“好了，该走了。”（680）。新增四句无配音，继续使用 BGM02A；FGNG01E 采用源 effect 0（500ms），BG011 采用源 effect 4（2000ms）。原有 150 项演出事件逐项不变，追加六项。片段在后续白场、标题卡和教室剧情之前结束。v3 存档保留在原位置；v4 的故事标识为 `clannad-original-opening-ten-shots-v4`，存档按故事标识单独存储，不把旧时间轴快照直接套到新版本。存档恢复和回退依据当前节点同时恢复画面与音乐。

## 检查与启动

```bash
bash tools/build.sh test --locked --all-targets
bash tools/build.sh build --locked
./launch.sh --x11 --smoke-test
./launch.sh --wayland --smoke-test
./launch.sh --shot nagisa-c
```

暂停菜单中的“场景回看”可直接进入十个镜头，也可用 `--gallery`；新增命令为 `--shot nagisa-e` 和 `--shot uphill`。运行检查覆盖真实 GPU 绘制、全部十张图、原声播放、回退、保存恢复和回看菜单。Windows 和 macOS 的移植预留保持，当前未在这两个系统验证。
