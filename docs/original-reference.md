# 原素材与剧本参考库

当前约定是保留原剧情、角色与原声音频，代码、界面及最终画面重新制作。原图用于核对与重绘，原脚本用于还原台词、分支和演出。继续使用现有 Rust 工程，先开发 Linux 原生版，Windows 和 macOS 最后接入。

官方游戏目录只读。导出库位于工程内的 `reference/original/`，排除存档、个人 Profile、Steam 配置和缓存。不会把原引擎作为重制程序的运行依赖。

## 从哪里开始看

| 资料 | 路径 |
|---|---|
| 原图，保留资源文件名 | `reference/original/images/<资源名>/` |
| 图片分类提示、源文件哈希、尺寸与导出路径 | `reference/original/catalog/images.csv` |
| 每一张导出图片的清单 | `reference/original/catalog/image-files.csv` |
| 日文原始脚本和公共宏 | `reference/original/scripts/source/` |
| 编译场景数据，供核对 | `reference/original/scripts/compiled/` |
| 官方中文数据库导出的原始 CSV | `reference/original/localization/` |
| 每个场景的中日台词、配音候选与图片引用 | `reference/original/scripts/dialogue-zh/` |
| 全部场景的台词对照 CSV | `reference/original/catalog/dialogue.csv` |
| 原配音与台词对照，每个候选一行 | `reference/original/voice-index/dialogue.csv` |
| BGM、语音、音效 | `reference/original/audio/bgm/`、`voice/`、`sfx/` |
| 原始 GAN 动画与分析结果 | `reference/original/animation/` |
| 影片 | `reference/original/video/` |
| 原引擎配置，仅作开发参考 | `reference/original/config/Gameexe.ini` |
| CG 鉴赏表分析及保留的 TCC 二进制 | `reference/original/config/support/` |
| 提取报告和对照验证 | `reference/original/extraction-report.json`、`catalog/dialogue-validation.json` |
| 全量展开剧本、调用图、资源依赖及完整性报告 | `reference/model/`，见 [设计底稿入口](design/README.md) |

有全局文本编号的数据库按列号读取：`0` 日文、`2` 简体中文、`50` 原始说话人、`500` 文本编号。不同表的列顺序不同；工具不按固定列位置猜测。没有全局编号的姓名翻译表另存为 `catalog/name-translations.json`。原有姓名变量与控制标记保留，未擅自替换成固定称呼。

## 开场参考

`reference/original/opening/坂道初遇-原剧本对照.txt` 可以直接阅读。另有 `seen0414-dialogue.csv` 和 `seen0414.json`，覆盖坂道段落的 67 处台词，编号 20～680。其中 13 处有原配音，文件名是 `z0414_0.ogg`、`z0414_20.ogg`，依此类推至 `z0414_240.ogg`。

| 原资源 | 在坂道段落中的用途 |
|---|---|
| `BG031`、`BG033` | 上学路的前段画面 |
| `FGNG01A`～`FGNG01E` | 初遇渚的原事件 CG 与表情变化 |
| `BG011` | 对话末尾走上樱花坂道的背景 |
| `BGM01` | `＠町`，开场的小镇配乐 |
| `BGM02A` | `＠渚`，初遇时切换的配乐 |

原 `seen0414.ss` 在这段之前还会调用 `seen6900` 的幻想世界场景。67 句只代表坂道段落，不能当成整部游戏的开场流程。

`BG011` 显示樱花树冠、左侧石墙及树篱、向右上方延伸的坂道，当前重绘背景沿用这些特征。`FGNG01A`～`E` 用于核对渚的发型、发夹、眼睛、制服、朝向和情绪。`cgng*` 系列也可作为立绘参考，但应结合调用它的场景核实服装与表情。

## 重绘时如何使用

1. 从原脚本和对照表确定实际使用的图片资源。先看原图，再拟定重绘要求。
2. 记录原 G00 的哈希、具体 PNG 路径与所用表情，区分事件 CG、背景和透明立绘。图片前缀分类只是浏览提示。
3. 先保留角色特征、制服和场景布局，再提高分辨率、线条和光影；4:3 转 16:9 时需单独检查扩图与裁切。
4. 新图保存为带版本的独立文件。保留生成提示词与参考记录，通过核对后再接入运行资源。

琴美、春原、风子的绘制要求按[角色绘制指导](character-sprite-guide.md)执行，适用范围由实际出场人物决定。`CGKT/CGSH/CGFU` 可筛选独立立绘，`FGKT/FGFU` 可筛选相应事件CG候选；当前提取目录未见 `FGSH` 系列，春原出现在其他资源时同样受约束。原脚本的“イベントＣＧ”注释及 `config/support/mode.cgm` 鉴赏表可辅助判断用途，但它们不提供严格的“含人物”保证，`BG` 中也可能已有画入的人物。含其中任一角色的完整CG须把人物与背景要求分别写入提示词，人物画法单独验收，不能仅按背景重绘处理。

此前 `assets/art/hill.png` 和 `nagisa.png` 已按原图参考重新生成，记录另存 `assets/art/archive/reference-v2/`。前八个开场镜头进一步重制为 `assets/art/opening-v3/` 中的完整背景与事件 CG，对应的提示词、参考与哈希见 `assets/art/opening-v3/provenance.json`。85 句原中文已迁移为可执行片段，其余完整剧本仍留在参考库。具体范围见 [开场十个场景](opening-eight-scenes.md)。旧的纯文字草稿及原始提示词另存 `assets/art/archive/text-only-v1/`。

## 对照表的边界

工具扫描原文件的静态顺序，**不执行原脚本**。`preceding_background_in_source` 和 `preceding_music_in_source` 只表示源码中前面出现的赋值，不保证经过分支和跨场景调用后仍然生效。资源事件还保留原始命令和行号，完整条件、跳转、淡入淡出和时长以 `scripts/source/` 为准。

连续多个 `@KOE` 可能分别处于不同条件分支。JSON 用 `voice_candidates` 保留这些候选；只有一个候选时才填写单值 `voice`。CSV 中多候选用 `|` 分隔，语音对照 CSV 则每个候选一行。非紧邻台词的配音关联与条件候选单独列在 `catalog/voice-pairs-requiring-review.json`，迁移时必须回查源码。

语音编号保留九位格式，例如 `041400080` 对应 `audio/voice/z0414_80.ogg`。编译场景导出的配音调用位置用于交叉核对；这个核对仍不等于完整的分支执行验证。提取出的额外未静态引用音频也保留。

## 提取与重建索引

使用项目已有 `.build-deps/media-venv` 中的 Python、Pillow 和 `siglus-ssu 0.5.8`。此工具只在开发时使用，Rust 运行程序无 Python 依赖。

重新建立开发工具环境时使用 Python 3.12 创建该虚拟环境，并安装 `tools/requirements-reference.txt`。影片校验还需要系统 `ffprobe`。

```bash
.build-deps/media-venv/bin/python tools/extract_reference.py --workers 4
.build-deps/media-venv/bin/python tools/index_reference.py
```

图片按资源分别建立清单，可中断续跑。未使用 `--trim`，保留画布、透明度和 type2 切片位置元数据。参考库尚在提取时可以用 `tools/index_reference.py --allow-incomplete` 生成临时清单，完成后重新运行默认命令。

原包、配置和引擎的哈希在提取前后比较。图片逐项检查 PNG 并记录源文件哈希。语音验证包括所有脚本引用的文件是否存在、文本编号能否解析和编译调用位置是否吻合；不代表逐段听完所有录音。参考库和日志排除在 Git 外，运行包只打包重制程序及指定说明文件。
