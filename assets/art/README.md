# 美术素材目录

标准美术随当前桌面程序嵌入，4× 高清图由可选包在运行时加载。下文列出源图、清单和玩家安装路径。

## 当前正式读取范围

构建时从明确列入的目录读取 PNG，以文件名作为章节资源编号。范围包括学园篇、After Story 和片尾等演出目录，资源编号须唯一。下表摘录早期制作目录，完整列表见[构建脚本](../../build.rs)。

| 目录 | 该批次 PNG 数 | 内容 |
|---|---:|---|
| `chapter-one/` | 21 | 早期章节背景及春原差分 |
| `chapter-two/` | 78 | 早期章节背景、角色差分及事件CG |
| `april16-18/` | 221 | 4月16日至18日新增背景、差分、事件CG及日期插画 |
| `april19-21/` | 132 | 4月19日至21日新增44张背景、7张事件CG、78张透明差分及3张日期插画 |
| `april22/` | 44 | 4月22日新增12张背景及32张透明差分；日期复用周二插画 |
| `april23-25/` | 84 | 9张背景、63张透明差分和12张完整事件CG，含美佐枝22—25日补全的4张差分 |
| `april26/` | 56 | 48张透明人物差分和8张背景，含公子、芽衣、整理后宿舍、伊吹家及幻想世界天空 |
| `april27/` | 19 | 17张透明人物差分和2张背景，包含渚便服、芽衣、风子、秋生、早苗及客厅／商店街 |
| `april28/` | 13 | 6张透明人物差分、4张背景及琴美小提琴事件CG的3种差分 |
| `april29/` | 99 | 93张透明人物差分、5张背景和芽衣超市事件CG |
| `april30/` | 16 | 8张剧情立绘、5张双子便当事件CG和3张春原变脸演出差分 |
| `may01-02/` | 39 | 13张透明差分、14张事件CG、9张新背景、1张光玉演出底图及2个开场背景资源链接 |
| `may03/` | 43 | 33张透明差分、8张事件CG与2张新背景，按资源复用已有章节源文件 |
| `may04-06/` | 93 | 70张透明差分、17张完整FG画面及6张新背景 |
| `may07/` | 2 | 1张无人物体育馆背景、1张杏的校服差分 |
| `may08/` | 12 | 6张智代眼镜差分、4张背景、2张完整事件CG |
| `calendar-v1/` | 2 | 4月14日、15日日期插画 |
| `scene-lighting/` | 6 | 按背景选择的场景光照变体：渚在明亮走廊中的六张右侧窗光差分 |

此外，`opening-v3/`、`opening-v4/`、`title-v1/` 及根目录的 `hill.png` 由 `src/render.rs` 显式嵌入；首页标识等图片位于 `assets/branding/`。未使用的早期 `nagisa.png` 已清理。

目录按章节和制作批次划分。以表中早期批次为例，琴美75张透明立绘分布在 `april16-18/`、`april19-21/`、`april22/`、`april23-25/` 及 `april28/29/30`、`may01-02/`、`may04-06/` 对应目录，另外16张事件CG `FGKT01A/B/C`、`FGKT02A`～`F`、`FGKT03A/B/C`、`FGKT03A2/B2/C2`、`FGKT05` 分布在 `chapter-two/`、`april19-21/` 、`april28/`、`may01-02/` 与 `may08/`；两类图片需要分别更新人物画法。春原42张（含演出用 `CGSH30` 与三张变脸差分）分布为 `chapter-one/` 11张、`chapter-two/` 21张、`april16-18/` 4张、`april19-21/` 2张、`april23-25/` 1张、`april30/` 3张。查找现用资源以清单中的 `resource` 和 `output` 为准，不根据所在章节猜测版本。

含琴美、春原、风子或芳野祐介的图片均须执行[角色绘制指导](../../docs/character-sprite-guide.md)，包括完整事件CG、其他前缀的背景内人物和特殊演出。制作前利用 `CGKT/CGSH/CGFU/CGYS`、`FGKT/FGFU` 等原版命名及脚本信息筛选；当前未见 `FGSH` 系列，春原在其他图片中的出现需按原图与脚本确认。芳野事件CG也按原图与脚本确认，不猜测前缀。前缀不是人物有无的保证。整幅图的人物要求须单独写入提示词，分别检查背景、逐名人物画法与实际游戏显示，并把结论关联到现用图片哈希；不能以更新立绘代替更新事件CG。

所有角色的通用立绘优先使用柔和、较中性的光照，按实际使用的光照类型选择代表镜头核对；同姿势表情复用场景检查，变化部分另查，发现明显冲突时再制作场景光照版本。未变化的组合复用原检查记录，不预制所有光照套图。具体范围与逐张画法检查的区别见[角色绘制指导](../../docs/character-sprite-guide.md)“通用立绘的光照与场景版本”。

## 清单与制作历史

- [chapter-provenance.json](chapter-provenance.json)：章节素材的编号、现用路径、尺寸、哈希与来源，含角色差分、背景、完整 CG 和日期插画。
- [第17—19章便当CG的杏形象修正](style-trials/kyou-picnic-identity-v3/provenance.json)：按用户指定的现用重制立绘统一 `FGKY04A`～`J` 十张中杏的脸型、紫眼与发型；保留双人／单人、表情、椋与场景，修正前版本留作对照。成图仍在 `april30/` 和 `may01-02/`，逐项检查见[验证记录](style-trials/kyou-picnic-identity-v3/verification.json)。
- [第19章春原受伤CG形象修正](style-trials/sunohara-injured-identity-v1/provenance.json)：校准 `FGSB01A/B` 中春原的脸型、蓝眼与金发，保留绷带、朋也和各自的对话／大笑及光照差分；成图仍在 `may01-02/`，检查见[验证记录](style-trials/sunohara-injured-identity-v1/verification.json)。
- [5月7日验证记录](may07-verification.json)：第二十四章、两张新增PNG、368段原配音、日期导航、受击配音绑定及八份旧边界存档的增量验证。完整提示词和输入记录见 [may07/provenance.json](may07/provenance.json)。
- [5月4—6日验证记录](may04-06-verification.json)：第21—23章、93张新增PNG、2,615段原配音、新日导航与11份旧结束存档续接（10份5月3日版、1份5月2日版）的增量验证；原始提示词、输入哈希与实际尺寸见 [may04-06/provenance.json](may04-06/provenance.json)。新图继续只保存一份正式原件。
- [5月3日验证记录](may03-verification.json)：第二十章、43张新增原图、977段新增原配音、日期／分支、文字特效及5月2日存档续接的增量验证。美术原始提示词与实际输入见 [may03/provenance.json](may03/provenance.json)，未另存审阅页副本。
- [5月1—2日验证记录](may01-02-verification.json)：第十八、十九章、37张新图与2张背景复用、跨月日期、OP、芽衣线片尾／光玉及4月30日存档续接的增量验证。
- [4月30日验证记录](april30-verification.json)：第十七章、16张新增素材、周三日期页与有纪宁隐藏日期、春原变脸和旧存档续接的增量验证。
- [4月29日验证记录](april29-verification.json)：第十六章、99张新增素材、星期二日期页、棒球片尾与使用光演出、旧存档续接的增量验证。
- [4月28日验证记录](april28-verification.json)：第十五章、13张新增素材、星期一日历与旧存档续接的增量检查。
- [4月27日验证记录](april27-verification.json)：第十四章、17张透明差分与2张背景、星期日历、旧存档续接及原生运行验证。
- [4月26日验证记录](april26-verification.json)：第十三章、48张透明差分与8张背景、路线日期、旧存档续接及原生运行验证。
- [美佐枝22日至25日补全记录](misae-april22-25-verification.json)：4张新增立绘、旧存档续接、日期及原生镜头的补全验证。
- [4月23日至25日验证记录](april23-25-verification.json)：80张新增图片的逐张检查、原生截图、资源哈希与光照代表镜头；包含本轮剧情及存档回归结果。
- [4月22日验证记录](april22-verification.json)：44张新增素材的逐张画法、原生渲染绑定、截图与哈希，及本轮章节、存档与运行检查结果。
- [calendar-v1/provenance.json](calendar-v1/provenance.json)：另外2张日期插画的来源与哈希。它们已进入构建，但不在上述1048张清单中。
- [scene-lighting/provenance.json](scene-lighting/provenance.json)：独立的场景光照变体及其适用背景、生成输入与哈希。目前六张 `CGNG*_WINDOW_RIGHT` 仅在明亮走廊 `BG018` 中替代对应的渚 `CGNG13Z/16/16Z/17Z/31/33` 绘制；剧情、存档仍使用原资源编号。坂道及其他场景继续使用各自原图。此清单与章节素材分开，基础立绘审阅页对应761张差分。
- [chapter-layout.tsv](chapter-layout.tsv)：角色透明边界及屏幕布局。图像大小与角色在屏幕中的大小分开管理。
- `style-trials/`：保留当前成图、最新预览及生成记录；被替换的试验图片清理掉。这里不直接参与游戏构建，也不自动作为生图参考。
- [琴美新增素材修正记录](style-trials/kotomi-april19-21-matte-v1/provenance.json)：4月19日至21日新增的10张透明立绘与6张书店事件CG，修正杂乱发丝、硬质高光及衣料塑料感；现用PNG仍位于 `april19-21/`，生成原始字节和逐张提示词保存在该修订目录。[最终验证记录](style-trials/kotomi-april19-21-matte-v1/verification.json)记录本轮测试、22个原生入口及运行包哈希。
- 芳野六张无帽立绘接入 `april19-21/`：`CGYS12` 使用“光泽与发束优化”，`CGYS14` 使用“上一版发顶测试”，`CGYS15` 使用“发顶修正前”；`CGYS10/11/16` 沿用此前整组优化。八张戴帽图不变，逐张来源及哈希见章节清单，画法约束与版本路径见角色指导的芳野小节。[最终验证记录](style-trials/yoshino-hair-batch-v1/verification.json)记录94项Rust测试、8个原生镜头、存读档、实际合成截图与运行包哈希。
- `archive/`：仅保留历史文字来源记录，旧PNG已清理，不参与游戏构建。记录中的旧路径与输入哈希表示生成时来源。
- `reference/original/` 位于工程根目录：原作提取资料，不是当前重绘成图目录，也不进入运行包。
- `art-review/` 位于工程根目录：个人审阅页只保存代码与路径、布局索引，直接引用本目录及原素材提取目录中的图片，不另存图片副本。历史对照引用其已有原件；原先页面独有的8张历史图已移动到 `style-trials/review-history/`，没有新增拷贝。
- `artifacts/` 位于工程根目录：任务暂存、检查截图和日志。旧发布缓存需同步，避免把正式图覆盖回历史版本。

正式读取目录中，同一资源只放一张现用PNG；原版对照单独保留，被替换的旧成图和中间图默认不再留存。优化测试按用户要求引用上一次重绘的原件及哈希，供前后比较；同一原件不再为页面另存一份，也不放入正式读取目录。审阅页默认显示原版与最新重绘，并保留上述用户要求的对照版本。历史目录与现用图字节一致时，以符号链接共享同一原件；今后替换该现用图前，先将旧原件移到历史目录并转接已有历史链接，确保对照仍指向旧版本。改图后同步来源清单与布局，并重新构建程序。不要在正式目录里添加带 `-old`、`-2x` 或 `-test` 后缀的替代图：构建会把它们视为不同资源。

## 可选 4× 高清包

保留当前成图，超分结果另放工程内的平行目录，沿用相同相对路径和资源编号。例如：

```text
assets/
  art/                         当前正式成图与已有制作记录
    chapter-one/
    chapter-two/
    april16-18/
    ...
  art-upscaled/                高清拓展输出，独立于当前成图
    4x/                        玩家安装时保持同一路径
      manifest.json
      chapter-one/
      chapter-two/
      april16-18/
      ...
```

固定采用 AnimeSharp 整图超分，宽高各4倍，成品使用无损WebP。沿用 `assets/art/` 之后的相对目录和文件名，扩展名改为 `.webp`。只处理正式使用的重绘图，按源文件SHA256去重。不同编号及显式源路径通过清单共享同一个输出。

桌面高清包 ZIP 的顶层是 `art-upscaled/`。玩家将它解压到游戏目录里的 `assets/`，如该目录不存在则先创建。解压后清单位于可执行文件同级的 `assets/art-upscaled/4x/manifest.json`。在工程内用 Cargo 开发构建时，也可从工程根目录的同一路径加载。Android 直接从 ZIP 读取高清图仍在[移植计划](../../TODO.md)中。

高清生成、校验和审阅工具仅在本地保留，不随仓库分发。已有本地工具的入口为 `python3 tools/upscale_assets.py --help`：支持清单、子集、待处理项筛选、环境准备、直接上传、既有结果复用、云端断点推理、增量回传、校验、审阅索引和资源包打包。源文件直接从现用目录上传，不在本地创建图片上传副本。推理、WebP编码和解码像素校验在云端执行，本地进行传输哈希核对。2026年11月25日，1621张整图WebP已全部制作并回传，合计19770356580 bytes，本地源图与成品哈希核对通过；审阅索引已更新为全部素材。

`manifest.json`保存模型哈希、参数签名、资源编号别名、显式路径映射，以及各成品的输入／输出哈希、尺寸、透明状态和无损校验结果。技术完成与用户审美确认分别记录。源图再次重绘后，旧结果按输入哈希识别为过期，只重新处理受影响的图片。

高清资源目录只保留正式 `4x/`，整个 `assets/art-upscaled/` 被Git忽略。本地 `upscale-review/` 并列展示原作、现用重绘和4×高清，直接引用已有文件，不生成图片副本。性能实验文字记录位于被Git忽略的 `artifacts/upscale/experiment-records/`，与玩家资源包分开保存。

游戏启动时识别清单并默认使用已安装的高清素材。「环境设置」中的「显示与画面」可以关闭高清。手动关闭后会记住设置。点击缺失的高清包选项时会提示安装。安装或移除高清包后，重新启动游戏。

游戏核对标准源图和高清文件哈希。单张文件缺失、损坏或过期时，该画面使用标准重绘。存读档卡片始终使用标准重绘。

高清图由后台按需解码，并按游戏窗口尺寸限制上传分辨率和显存缓存。画面位置、裁切和透明立绘大小沿用标准资源的布局。

## 双子便当人物修订

`april30/FGKY04A/B/C/E/F.png` 于2026-11-19按用户要求重新绘制人物结构：调整眼睛与脸部比例、颈肩和坐姿连接，重做发束与衣料，保留五种表情及原场景道具。修改前PNG、生成输入、完整提示词和最终生成记录见 [本轮来源清单](style-trials/fujibayashi-picnic-anatomy-v2/provenance.json)。对照页保留修改前版本；正式目录每个资源仍只有一张现用PNG。

## 5月1—2日与影片素材

`may01-02/provenance.json` 保存本批完整提示词、输入用途、原始输出路径与哈希；37张新PNG均来自内置 image_gen，未裁切或重新编码。琴美演奏、智代做饭、双子便当及春原与朋也事件CG按各自原版逐张区分动作与表情，双子后续五张沿用本轮已改善的人物结构。`BG031/BG033` 的清单直接引用已有开场重绘，运行时编号通过符号链接绑定同一原文件，不另存PNG。

OP沿用原作影片，离线转为 `assets/cinematics/op00/` 的4,566张960×720 JPEG和原声轨，按原29.97fps、4:3比例居中播放；这是原影片导入，不是AI重绘影片。片尾三张原始字幕图位于 `assets/cinematics/credits/`，来源见 `assets/cinematics/provenance.json`。影片与字幕通过独立目录嵌入，不列为新绘章节PNG。光玉使用新绘手掌底图和原生动态光效。

2026-11-20：`may04-06/` 接入70张透明人物差分、17张完整FG画面和6张背景。`build.rs` 将该目录纳入正式读取；同一资源跨章节继续复用旧路径。`FGFU10` 仅为原作无人物的特殊荒原背景，琴美本轮32张为便服立绘，未额外生成旧章节CG。

- [5月8日验证记录](may08-verification.json)：第二十五章、新增12张PNG、512段配音、电话铃与敲门声保存时钟、短结局和七份旧边界存档。完整提示词见 [may08/provenance.json](may08/provenance.json)。

- [5月9日验证记录](may09-verification.json)：第二十六章沿用77项已有美术，没有新增PNG或页面图片副本；实际路径和哈希见 [may09-reuse.json](may09-reuse.json)。

- [5月10日验证记录](may10-verification.json)：第二十七章，新增7张背景和14张渚的居家服差分，全部为内置 image_gen 原始PNG；提示词、输入哈希和原件路径见 [may10/provenance.json](may10/provenance.json)。体育馆人物调色使用原TCC40，庭院保留椅子状态与日光差别。其余美术复用旧路径，对照页没有图片副本。

- [5月11日验证记录](may11-verification.json)：第二十八章、30张新增原始PNG（14背景、12完整CG、4透明差分）、921段原配音、七处选择和受影响存档的增量检查。提示词与输入哈希见 [may11/provenance.json](may11/provenance.json)，185项当日资源的复用见 [may11-reuse.json](may11-reuse.json)。

- [5月12日验证记录](may12-verification.json)：第二十九章、25张新增原始PNG（4背景、8琴美完整CG、13透明差分）、312段原配音、两首新配乐、加算白幕及跨章存档接口的增量检查。提示词／输入哈希见 [may12/provenance.json](may12/provenance.json)，当日65项资源复用见 [may12-reuse.json](may12-reuse.json)。

- [5月13日增量验证](may13-verification.json)：第三十章，22张新图、580段原配音、旅行箱书信、琴美夏日尾声及旧存档续接。提示词见 [may13/provenance.json](may13/provenance.json)，复用见 [may13-reuse.json](may13-reuse.json)。

- [5月14日增量验证](may14-verification.json)：第三十一章、41张新图、748段原配音、智代／渚结尾及跨章续接。提示词见 [may14/provenance.json](may14/provenance.json)，章节复用见 [may14-reuse.json](may14-reuse.json)。

- [5月15日增量验证](may15-verification.json)：第三十二章、1张新背景、225段原配音与两条日线续接。提示词见 [may15/provenance.json](may15/provenance.json)，章节复用见 [may15-reuse.json](may15-reuse.json)。

- [5月16日增量验证](may16-verification.json)：第三十三章、12张新图、379段原配音、风子条件选择及场景半透明合成。提示词见 [may16/provenance.json](may16/provenance.json)，复用见 [may16-reuse.json](may16-reuse.json)。

- [5月17日增量验证](may17-verification.json)：第三十四章、31张新图、213段原配音、风子条件结局及杏原作结尾。提示词见 [may17/provenance.json](may17/provenance.json)，复用见 [may17-reuse.json](may17-reuse.json)。

- [5月18日增量验证](may18-verification.json)：第三十五章、10张新图、160段原配音、风子婚礼与原作结尾。提示词见 [may18/provenance.json](may18/provenance.json)，复用见 [may18-reuse.json](may18-reuse.json)。

- 学园篇路线收尾：55张新PNG位于 `school-routes/`；4背景、46立绘与5完整CG，原生字幕直接排字。来源见 [school-routes/provenance.json](school-routes/provenance.json)，检查记录见 [school-routes-verification.json](school-routes-verification.json)。

- After Story 开篇：新增空雪地背景 `after01/BG315.png`，另28项直接复用现有路径。来源见 [after01/provenance.json](after01/provenance.json)，增量检查见 [after01-verification.json](after01-verification.json)。

- After Story 4月5日：`after02/` 新增周一日期插画 `SCLBP00` 与卧室空前景差分 `BG003N1H`，另15项复用旧路径。来源见 [after02/provenance.json](after02/provenance.json)，检查见 [after02-verification.json](after02-verification.json)。

- After Story 4月6日：`after03/` 新增周二插画 `SCLBP01` 和加入团子玩偶的卧室差分 `BG004AN1`；其余3项立绘复用已有源文件。来源见 [after03/provenance.json](after03/provenance.json)，检查见 [after03-verification.json](after03-verification.json)。

- After Story 4月7日：`after04/SCLBP02.png` 为唯一新图，其余6项人物／房间资源直接复用已有文件。来源见 [after04/provenance.json](after04/provenance.json)，检查见 [after04-verification.json](after04-verification.json)。

- After Story 4月8日：`after05/SCLBP03.png` 为唯一新图，其余7项人物／卧室资源读取已有文件。来源见 [after05/provenance.json](after05/provenance.json)，检查见 [after05-verification.json](after05-verification.json)。

- After Story 4月10日：`after06/` 新增周六插画 `SCLBP05` 和白天卧室 `BG004A`，另15项人物／背景复用原文件。来源见 [after06/provenance.json](after06/provenance.json)，检查见 [after06-verification.json](after06-verification.json)。

- After Story 4月12日：日历 `SCLBP00`、外景 `BG001` 与渚 `CGNG32` 全部复用已有文件，无新增图片。路径见 [after07-reuse.json](after07-reuse.json)，增量检查见 [after07-verification.json](after07-verification.json)。

- After Story 4月13日：原作纯黑场旁白，无图片或配音；素材目录保留零图片章节，不复制原件。见 [after08-reuse.json](after08-reuse.json) 与 [after08-verification.json](after08-verification.json)。

- After Story 4月14日：夕景、夜间卧室和渚的4项表情差分共6项，全部读取已有原件，无新增图片。见 [after09-reuse.json](after09-reuse.json) 与 [after09-verification.json](after09-verification.json)。

- After Story 渚·后日：店内、古河家外景和渚的5项表情差分共7项，全部读取已有原件，无新增图片。见 [after10-reuse.json](after10-reuse.json) 与 [after10-verification.json](after10-verification.json)。

- After Story 开始工作的契机：新增公园 `after11/BG038.png` 与空房近景 `after11/BG044Z.png`，保留原始PNG；其余40项读取已有原件。来源和提示词见 [after11/provenance.json](after11/provenance.json)，增量检查见 [after11-verification.json](after11-verification.json)。

- After Story 翌日的坦白：22项美术全部读取已有原件，公园直接复用 `after11/BG038.png`，无新增图片。见 [after12-reuse.json](after12-reuse.json) 与 [after12-verification.json](after12-verification.json)。

- After Story 5月5日：新增 `after13` 的4张背景及渚睡衣抱手差分，共5张PNG；其余20项读取已有原件，周三日历插画复用 `SCLBP02`。见 [provenance.json](after13/provenance.json)、[after13-reuse.json](after13-reuse.json) 与 [after13-verification.json](after13-verification.json)。

- After Story 5月6日：新增 `after14` 的清晨／夕阳房间、事务所与工作街道4张背景，其余25项直接复用已有原件，周四日历读取 `SCLBP03`；人物夕阳使用原24号色调曲线。见 [provenance.json](after14/provenance.json)、[after14-reuse.json](after14-reuse.json) 与 [after14-verification.json](after14-verification.json)。

- After Story 5月7日：新增 `after15` 的公寓夕阳外观、熄灯房间及周五日历插画 `SCLBP04`，其余17项复用已有原件。见 [provenance.json](after15/provenance.json)、[after15-reuse.json](after15-reuse.json) 与 [after15-verification.json](after15-verification.json)。

- After Story 5月8日：15项美术全部读取已有原件，周六日历复用 `SCLBP05`，无新增图片。见 [after16-reuse.json](after16-reuse.json) 与 [after16-verification.json](after16-verification.json)。

- After Story 5月9日：新增 `after17` 的秋生两张表情、渚三张真实差分及周日日历插画 `SCLBP06`，其余40项直接复用。B组保持统一竖幅，抱手差分共用姿势母图，无审阅页图片副本。见 [provenance.json](after17/provenance.json)、[after17-reuse.json](after17-reuse.json) 与 [after17-verification.json](after17-verification.json)。

- After Story 5月10日：4项美术全部读取已有原件，周一日历复用 `SCLBP00`，无新增图片。见 [after18-reuse.json](after18-reuse.json) 与 [after18-verification.json](after18-verification.json)。

- After Story 5月11日：新增3张天气背景 `BG049C/BG049R/BG048C` 与周二停车场历图 `SCLBP07`，其余12项及全部人物立绘直接复用。天气差分保留现有构图，所有新图均无人，无审阅页PNG副本。见 [provenance.json](after19/provenance.json)、[after19-reuse.json](after19-reuse.json) 与 [after19-verification.json](after19-verification.json)。

- After Story 5月12日：新增阴雨新居 `BG044C`、收起低桌的 `BG044CH` 与雨天坂道 `BG012R`，其余5项及全部人物立绘直接复用。两张新居都保留右侧扎起的窗帘；新图均无人，无审阅页PNG副本。见 [provenance.json](after20/provenance.json)、[after20-reuse.json](after20-reuse.json) 与 [after20-verification.json](after20-verification.json)。

- After Story 5月13日：新增安装后路灯街道 `BG049`、对应夜景 `BG049N` 与夜间事务所 `BG048N1`，保留原作中远处路灯安装的真实差异；其余18项及全部人物立绘直接复用。新图均无人，无审阅页PNG副本。见 [provenance.json](after21/provenance.json)、[after21-reuse.json](after21-reuse.json) 与 [after21-verification.json](after21-verification.json)。

- After Story 5月14日：新增夕阳街道 `BG049Y` 与夕阳事务所 `BG048Y`，其余8项及全部人物立绘直接复用。原人物夕阳色调5与3分别核对，新图均无人，无审阅页PNG副本。见 [provenance.json](after22/provenance.json)、[after22-reuse.json](after22-reuse.json) 与 [after22-verification.json](after22-verification.json)。

- After Story 5月15日：10项美术全部直接读取已有正式源文件，周六日历复用 `SCLBP05`；无新增PNG和审阅页图片副本。见 [after23-reuse.json](after23-reuse.json) 与 [after23-verification.json](after23-verification.json)。

- After Story 5月16日：新增商店街施工脚手架背景 `BG035A` 与早苗疑问差分 `CGSN25E`，其余28项读取已有正式源文件；周日历图复用 `SCLBP06`，没有审阅页PNG副本。见 [provenance.json](after24/provenance.json)、[after24-reuse.json](after24-reuse.json) 与 [after24-verification.json](after24-verification.json)。

- After Story 5月17日：11项美术全部直接读取已有正式源文件，周一历图复用 `SCLBP00`；无新增PNG和审阅页图片副本。见 [after25-reuse.json](after25-reuse.json) 与 [after25-verification.json](after25-verification.json)。

- After Story 5月18日：11项美术全部直接读取已有正式源文件，周二历图复用 `SCLBP07`；芳野便服沿用原夕阳色调3，渚保留原作近景差分，无新增PNG和审阅页图片副本。见 [after26-reuse.json](after26-reuse.json) 与 [after26-verification.json](after26-verification.json)。

- After Story 5月19日：街道 `BG049`、芳野戴帽立绘 `CGYS10H` 和周三历图 `SCLBP02` 共3项，全部直接读取已有正式源文件；没有新增PNG和审阅页图片副本。见 [after27-reuse.json](after27-reuse.json) 与 [after27-verification.json](after27-verification.json)。

- After Story 5月20日：11项美术全部直接读取已有正式源文件，周四历图复用 `SCLBP03`，章末蓝天复用 `BG080`；没有新增PNG和审阅页图片副本。见 [after28-reuse.json](after28-reuse.json) 与 [after28-verification.json](after28-verification.json)。

- After Story 5月21日：街道、芳野六张戴帽工作差分与周五历图 `SCLBP04` 共8项，全部直接读取已有正式源文件；没有新增PNG和审阅页图片副本。见 [after29-reuse.json](after29-reuse.json) 与 [after29-verification.json](after29-verification.json)。

- After Story 5月22日：新增日间点灯 `BG049D` 与夕阳点灯 `BG049E`，沿用现有街道母图和原路灯位置；其余8项与全部人物立绘直接复用，周六历图沿用 `SCLBP05`，无审阅页PNG副本。见 [provenance.json](after30/provenance.json)、[after30-reuse.json](after30-reuse.json) 与 [after30-verification.json](after30-verification.json)。

- After Story 5月23日：22项美术全部直接读取已有正式源文件，周日历图复用 `SCLBP06`；没有新增PNG和审阅页图片副本。早餐沿用原即时表情切换20，夕阳校门渚使用原明色调3及归零。见 [after31-reuse.json](after31-reuse.json) 与 [after31-verification.json](after31-verification.json)。

- After Story 5月24日：上班路、办公室、芳野五张工作表情与周一历图 `SCLBP00` 共8项，全部直接读取已有正式源文件；没有新增PNG和审阅页图片副本。见 [after32-reuse.json](after32-reuse.json) 与 [after32-verification.json](after32-verification.json)。

- After Story 父亲的舞台：新增渚便服闭嘴垂手 `CGNG18B` 与闭嘴双手交叠 `CGNG18BZ`，两张原始生成PNG保留各自姿势；其余26项直接读取已有源文件。原作不显示日期，无新日历及审阅页PNG副本。见 [provenance.json](after33/provenance.json)、[after33-reuse.json](after33-reuse.json) 与 [after33-verification.json](after33-verification.json)。

- After Story 六月的故事：新增夕阳商店街、四张早苗／渚差分，以及早苗与五名孩子、芳野流泪回忆和芳野唱片三张完整画面，共8张原始PNG。六个唱片逻辑资源共用 `after34/FGCD01_ZH.png`，标题与背景由游戏显示；本章共109项资源，新增13项逻辑资源、其余96项直接复用。审阅页继续直接引用原件，无PNG副本。见 [provenance.json](after34/provenance.json)、[after34-reuse.json](after34-reuse.json) 与 [after34-verification.json](after34-verification.json)。

- After Story 拜访父亲：新增渚的15张粉色花纹居家服差分，保留短袖、领口系带与银色项链，垂手／交握双手／举双拳／侧身四组姿势采用统一上半身取景；其余20项美术直接复用。新图与审阅页使用同一份原始生成PNG，生成目录位置为符号链接。见 [provenance.json](after35/provenance.json)、[after35-reuse.json](after35-reuse.json) 与 [after35-verification.json](after35-verification.json)。

- After Story 盛夏的新机会：新增13张渚的夏季校服／粉色居家服差分、1张芳野牛仔外套表情和3张夏季公寓背景，共17张原始PNG。`FGCD07` 与既有六张唱片逻辑资源共用 `after34/FGCD01_ZH.png`，游戏显示固定英文标题和浅白蓝背景；本章39项资源新增18项逻辑资源，其余21项直接复用。审阅页无图片副本，生成位置为符号链接。见 [provenance.json](after36/provenance.json)、[after36-reuse.json](after36-reuse.json) 与 [after36-verification.json](after36-verification.json)。

- After Story 盛夏的日常：新增早苗四张薄荷色无袖夏装差分、秋生一张闭眼表情、渚五张粉色居家服差分和盛夏面包店背景，共11张原始PNG；其余31项直接复用。交握双手与垂手、闭眼与开口、含羞和汗滴分别保留，人物按原剧情夜间色调显示。审阅页直接引用正式源文件，生成位置为符号链接。见 [provenance.json](after37/provenance.json)、[after37-reuse.json](after37-reuse.json) 与 [after37-verification.json](after37-verification.json)。

- After Story 暑假的来电：新增盛夏校门街道 `BG133` 与盛夏事务所 `BG148`，沿用同地点布局并按原图保留成熟绿叶、夏季窗外景色和日照。其余13项美术及全部人物立绘直接复用；泳池按原作使用过场叙述，无额外CG。审阅页直接引用两张原始生成PNG，生成位置为符号链接。见 [provenance.json](after38/provenance.json)、[after38-reuse.json](after38-reuse.json) 与 [after38-verification.json](after38-verification.json)。

- After Story 风波与求婚：新增夏季商店街 `BG135`、拘置所外景 `BG155` 与会面室隔板近景 `BG056` 三张原始PNG，保留原地点布局、夏季绿叶和实际照明。隔板为原作空景，不添加人物；其余13项背景／渚差分直接复用，安慰和求婚不添加额外CG。审阅页直接引用正式源文件，生成位置为符号链接。见 [provenance.json](after39/provenance.json)、[after39-reuse.json](after39-reuse.json) 与 [after39-verification.json](after39-verification.json)。

- After Story 秋生的考验：新增早苗八张夏装差分（五张格纹围裙、三张无围裙），以及夏季面包店外晴天／夕阳、公园晴天／雨天、熄灯电风扇房间和夏末晚霞六张背景，共14张原始PNG；其余13项直接复用。保留围裙小鸡、格纹、白色折线带及含泪／开闭眼／不同口型，通用图按原夕阳与阴雨色调显示。游戏和审阅页直接引用正式源文件，生成位置为符号链接。见 [provenance.json](after40/provenance.json)、[after40-reuse.json](after40-reuse.json) 与 [after40-verification.json](after40-verification.json)。

- After Story 秋冬的日常：新增冬季阴天商店街 `BG235`、带暖炉和格纹被炉的房间 `BG244`、叠放第二只橙色团子的 `BG244AT` 三张原始PNG；其余两项背景直接复用。保持同地点布局与冬季日照，不新增人物立绘或生日CG；游戏和审阅页直接引用正式源文件，生成位置为符号链接。见 [provenance.json](after41/provenance.json)、[after41-reuse.json](after41-reuse.json) 与 [after41-verification.json](after41-verification.json)。

- After Story 新年的家人：新增秋生10张冬季高领衫、早苗11张冬季毛衣差分与古河家冬季起居室，共22张原始PNG；其余15项直接复用。保留香烟／汗滴、垂手／交握双手、含泪及各眼口表情，背景保留暖炉与叶纹被炉被。游戏和审阅页直接引用正式源文件，生成位置为符号链接。见 [provenance.json](after42/provenance.json)、[after42-reuse.json](after42-reuse.json) 与 [after42-verification.json](after42-verification.json)。

- After Story 冬日的守候：新增收起被炉桌的冬季房间 `BG244A`、闭帘夜间开灯 `BG244AN1`、夕阳 `BG244AY` 和冬季夜间公寓外景 `BG241N` 四张原始PNG；八项人物立绘直接复用。保留暖炉、双团子和卷起寝具，按原公寓夕阳色调7与夜间色调9显示；游戏和审阅页直接引用正式源文件，生成位置为符号链接。见 [provenance.json](after43/provenance.json)、[after43-reuse.json](after43-reuse.json) 与 [after43-verification.json](after43-verification.json)。

- After Story 迟来的毕业典礼：新增三张双团子春季房间、渚居家服担忧、春原三张原作黑发差分、五张渚致辞CG及朋也／渚牵手CG，共13张原始PNG；33项资源直接复用。保留各眼口／泪水差分和同组姿态，完整CG按人物及樱花背景分别核对；`FGNG11` 使用最后一句之后的实际演出快照检查，`BG011` 读取既有开场源文件。审阅页无PNG副本，生成位置为符号链接。见 [provenance.json](after44/provenance.json)、[after44-reuse.json](after44-reuse.json) 与 [after44-verification.json](after44-verification.json)。

- After Story 成为家人：新增春季拘置所外景 `BG055` 一张原始PNG，保持同地点建筑、道路与树木布局，按原图保留春季绿叶与柔和日照；面会隔板与两张渚立绘共三项直接复用，隔板不添加父亲立绘。游戏和审阅页直接引用正式源文件，生成位置为符号链接。见 [provenance.json](after45/provenance.json)、[after45-reuse.json](after45-reuse.json) 与 [after45-verification.json](after45-verification.json)。

- After Story 新婚的一天：新增夜间开灯、移开低桌的公寓房间 `BG044AN1H` 一张原始PNG，沿用同房间母图、全闭窗帘、叠放双团子和下沿桃色几何纹被边；其余37项背景／人物立绘直接复用，夕阳人物按原色调显示。游戏和审阅页直接读取正式源文件，生成位置为符号链接。见 [provenance.json](after46/provenance.json)、[after46-reuse.json](after46-reuse.json) 与 [after46-verification.json](after46-verification.json)。

- After Story 新的工作：新增熄灯公寓卧室 `BG044AN2` 与夕阳房间 `BG044AY` 两张原始PNG，保持同地点布局和双团子，分别保留全闭窗帘／清空地面、右侧束起窗帘／低桌和暖色日照；其余17项直接复用，夕阳人物按原色调显示。游戏和审阅页直接读取正式源文件，生成位置为符号链接。见 [provenance.json](after47/provenance.json)、[after47-reuse.json](after47-reuse.json) 与 [after47-verification.json](after47-verification.json)。

- After Story 餐厅里的探望：新增餐厅外道路、四位原背景客人的日间餐厅、夕阳空景、秋生三张墨镜差分及渚14张便服／餐厅工作服差分，共20张原始PNG。正面垂手、交握双手与侧身各自沿用同姿势母图，55项既有资源直接复用；白烟为程序白场，回忆按原棕褐色滤镜显示。游戏与审阅页直接读取原件，生成位置为符号链接。见 [provenance.json](after48/provenance.json)、[after48-reuse.json](after48-reuse.json) 与 [after48-verification.json](after48-verification.json)。

- After Story 变迁中的小镇：17项美术全部读取既有源文件，包括事务所、芳野工作表情、渚居家服、日夜房间、旧坂道与 `BG011` 开场绑定。无新增PNG及审阅图片副本，保留原首句黑场、后续事务所与回忆场景顺序。见 [after49-reuse.json](after49-reuse.json) 与 [after49-verification.json](after49-verification.json)。

- After Story 温暖的清晨：晨间房间 `BG044AH` 和渚家居服 `CGNG10E/23E/25E` 共4项全部直接复用，保留双团子、原晨光和三种表情；没有新增PNG或审阅图片副本。见 [after50-reuse.json](after50-reuse.json) 与 [after50-verification.json](after50-verification.json)。

- After Story 新生命的消息：新增带原电风扇的古河家夏季房间、夏季夕阳校门、秋生担忧含烟及早苗无袖薄荷色上衣闭眼交握双手，共4张原始PNG；29项已有资源直接复用。保留同地点布局与同姿势人物，回忆结束恢复正常夕阳画面；游戏和审阅页直接读取原件，生成位置为符号链接。见 [provenance.json](after51/provenance.json)、[after51-reuse.json](after51-reuse.json) 与 [after51-verification.json](after51-verification.json)。

- After Story 八月上旬：新增三张双团子／电风扇夏季房间和早苗两张无袖上衣表情，共5张原始PNG；其余14项直接复用。保留白天／夕阳低桌与束帘、熄灯清空地面和蓝色格纹寝具边；早苗按原图保留眼睛开合和小嘴差异，未采用候选不存档。游戏和审阅页直接读取原件，生成位置为符号链接。见 [provenance.json](after52/provenance.json)、[after52-reuse.json](after52-reuse.json) 与 [after52-verification.json](after52-verification.json)。

- After Story 八月下旬的照料：新增三张清空地面的双团子／电风扇房间及渚两张睡衣交握双手差分，共5张原始PNG，其余9项直接复用。房间保留原桃色几何纹寝具边；夜间为开灯和闭帘。渚保留母图3:4画幅、手部及小嘴／圆口区别。游戏和审阅页读取原件，生成位置为符号链接。见 [provenance.json](after53/provenance.json)、[after53-reuse.json](after53-reuse.json) 与 [after53-verification.json](after53-verification.json)。

- After Story 自宅出产的约定：新增夜间开灯、有桌和坐垫的双团子电风扇房间、秋生无烟闭眼大笑和早苗胸前交握双手，共3张原始PNG，其余36项直接复用。游戏与审阅页读取已有原件，生成位置为符号链接。见 [provenance.json](after54/provenance.json)、[after54-reuse.json](after54-reuse.json) 与 [after54-verification.json](after54-verification.json)。

- After Story 汐的名字：25项现有美术直接复用，无新增PNG或审阅页图片副本。见 [after55-reuse.json](after55-reuse.json) 与 [after55-verification.json](after55-verification.json)。

- After Story 退不去的热：新增公寓夜间外景 `BG041N` 一张原始PNG，保留已有白天镜头与原作夜色／亮窗／灯光，其余10项直接复用。游戏与审阅页读取同一原件，生成位置为符号链接。见 [provenance.json](after56/provenance.json)、[after56-reuse.json](after56-reuse.json) 与 [after56-verification.json](after56-verification.json)。

- After Story 秋生的往事：新增清晨林地 `BG039A` 与开发施工现场 `BG139` 两张原始PNG，其余12项直接复用；保留原回忆黑底配音，不新增幼年人物CG。游戏与审阅页读取同一原件，生成位置为符号链接。见 [provenance.json](after57/provenance.json)、[after57-reuse.json](after57-reuse.json) 与 [after57-verification.json](after57-verification.json)。

- After Story 难以说出口的话：新增餐厅外景、公寓夏季夕阳和保留四位原顾客的餐厅内景，共3张原始PNG；新编号 `BG107N` 与 `BG007N1` 原始解码像素一致，共用既有PNG及纹理，不另存文件。其他19个既有编号直接复用，审阅页直接读取原件。见 [provenance.json](after58/provenance.json)、[after58-reuse.json](after58-reuse.json) 与 [after58-verification.json](after58-verification.json)。

- After Story 连在一起的梦：新增夜间开灯古河家客厅 `BG102N1` 一张原始PNG，保留原白色电扇与暗蓝厨房窗户，其余19项直接复用；游戏与审阅页读取同一原件，生成位置为符号链接。见 [provenance.json](after59/provenance.json)、[after59-reuse.json](after59-reuse.json) 与 [after59-verification.json](after59-verification.json)。

- After Story 温暖的守望：新增冬日商店街 `BG249` 一张原始PNG，保留原少量静态雨夹雪和普通潮湿路面、不添加积雪，其余13项直接复用；审阅页与游戏读取同一原件，生成位置为符号链接。见 [provenance.json](after60/provenance.json)、[after60-reuse.json](after60-reuse.json) 与 [after60-verification.json](after60-verification.json)。

- After Story 变迁的街与圣诞礼物：新增医院工地 `BG239`、取走团子后的房间 `BG244D`、冬装秋生 `CGAK13C/14C/26C` 与闭眼开心的渚 `CGNG22E` 六张原始PNG，其余10项直接复用。审阅页与游戏读取同一原件，生成位置为符号链接。见 [provenance.json](after61/provenance.json)、[after61-reuse.json](after61-reuse.json) 与 [after61-verification.json](after61-verification.json)。

- After Story 新年的团聚与歌声：新增三只团子的昼夜房间 `BG244B/BG244BN1` 与深色发型冬装春原 `CGSH10D/12D/20D/25D` 六张原始PNG，其余14项直接复用；游戏与审阅页读取同一原件，生成位置为符号链接。见 [provenance.json](after62/provenance.json)、[after62-reuse.json](after62-reuse.json) 与 [after62-verification.json](after62-verification.json)。

- After Story 普通的未来：新增冬装秋生 `CGAK12C/19C/20C` 三张原始PNG，分别保留怒视咬牙、惊讶张口与平静闭嘴表情，其余七项直接复用。审阅页与游戏读取同一原件，生成位置为符号链接。见 [provenance.json](after63/provenance.json)、[after63-reuse.json](after63-reuse.json) 与 [after63-verification.json](after63-verification.json)。

- After Story 分娩之夜：两项 `BG244BN1/CGSN21` 全部直接复用，无新增或复制PNG。见 [after64-reuse.json](after64-reuse.json) 与 [after64-verification.json](after64-verification.json)。

- After Story 汐的初声：新增灰色清晨房间 `BG244BM` 与完整床边CG `FGNG15E/A/C` 四张原始PNG，保留原俯视构图、握手与寝具，不拆成立绘、不新增婴儿或医疗道具。游戏和审阅页读取同一原件，生成位置为符号链接。见 [provenance.json](after65/provenance.json)、[after65-reuse.json](after65-reuse.json) 与 [after65-verification.json](after65-verification.json)。

- After Story 不愿松开的手：新增完整床边CG `FGNG15B/D` 两张原始PNG，保留闭眼小张口／小闭嘴微笑差分、原俯视构图、握手与寝具；`FGNG15C/E` 直接复用上一章原件。游戏和审阅页读取同一原件，生成位置为符号链接。见 [provenance.json](after66/provenance.json)、[after66-reuse.json](after66-reuse.json) 与 [after66-verification.json](after66-verification.json)。

- After Story 不再后悔的相遇：新增完整回忆CG `FGNG16` 与 `FGNG17B/A/D` 四张原始PNG，保留樱花／蓝白光景、原人物姿态与表情差分；游戏与对照页共用原件，生成位置为符号链接。见 [provenance.json](after67/provenance.json)、[after67-reuse.json](after67-reuse.json) 与 [after67-verification.json](after67-verification.json)。

- After Story 流逝的岁月：新增日间房间 `BG044D` 一张原始PNG，移除原D版本没有的两只团子，七项其他美术直接复用原件。十处字幕与EC以原文本绘制，不复制图片。见 [provenance.json](after68/provenance.json)、[after68-reuse.json](after68-reuse.json)、[字幕来源](../story/after68-captions.json) 与 [after68-verification.json](after68-verification.json)。

- After Story 夏日的邀约：新增11张原始PNG（三张夏日／日夜背景、早苗白色针织衫八张表情与交握双手差分），餐厅背景直接复用。逐张检查表情、透明轮廓、交握手指及游戏实际显示；对照页直接引用源文件。见 [provenance.json](after69/provenance.json)、[after69-reuse.json](after69-reuse.json) 与 [after69-verification.json](after69-verification.json)。

- After Story 与汐独处的一天：新增四张空店／晨光／熄灯背景和汐11张水手服表情、帽子背包差分，五项已有背景直接复用。汐以原透明边界确定儿童屏幕高度，图像保持原始生成PNG；对照页“汐”分组直接引用源文件。见 [provenance.json](after70/provenance.json)、[after70-reuse.json](after70-reuse.json) 与 [after70-verification.json](after70-verification.json)。

- After Story 父女的旅程：新增列车背景 `BG061` 与汐四张表情差分，14项美术直接复用。列车原六位乘客分别检查人物结构、服装、手部及座椅遮挡；新立绘保持儿童高度。见 [provenance.json](after71/provenance.json)、[after71-reuse.json](after71-reuse.json) 与 [after71-verification.json](after71-verification.json)。

- After Story 花田里的重逢：新增六张空背景、史乃与汐四张透明差分及朋也／汐完整拥抱CG，六项美术直接复用。保持儿童高度、原表情、和服与完整CG的手部／身体结构；原图与成图直接引用，无PNG副本。见 [provenance.json](after72/provenance.json)、[after72-reuse.json](after72-reuse.json) 与 [after72-verification.json](after72-verification.json)。

- After Story 归途与家人的心意：新增三团子房间、夕阳公园与汐闭眼闭嘴帽子差分，35项美术直接复用；保持同场景结构、原表情与儿童高度。见 [provenance.json](after73/provenance.json)、[after73-reuse.json](after73-reuse.json) 与 [after73-verification.json](after73-verification.json)。

- After Story 父亲的归途：新增六张原始PNG（街景两张、直幸两张透明晨光差分与两张完整告别CG）及一项现有文件别名，另十项资源直接复用。`BG110` 原图RGBA与 `BG010` 一致，运行时共用同一文件、素材指针和纹理；`FGSB11A/B` 实际人物为直幸。见 [provenance.json](after74/provenance.json)、[after74-reuse.json](after74-reuse.json) 与 [after74-verification.json](after74-verification.json)。

- After Story 父女的新生活：新增24张原始PNG（四背景、十张杏教师装、六张儿童汐睡衣／帽装、四张成年牡丹），其余十项直接复用；幼儿园人群、原手势／表情、儿童和动物高度、公寓三只团子及日／夕／夜光照已按本章检查。原图、正式图和审阅页继续直接读取同一份源文件。见 [provenance.json](after75/provenance.json)、[after75-reuse.json](after75-reuse.json) 与 [after75-verification.json](after75-verification.json)。

- After Story 公园里的重逢：新增14张透明PNG（十张风子便装正面／转头差分、四张儿童汐绿色格子衬衫差分），其余25项直接复用。逐张检查表情、发根、衣服及儿童高度，公园日光中的风子／芳野实际组合已查看。原图、正式图与对照页仍读取同一份源文件。见 [provenance.json](after76/provenance.json)、[after76-reuse.json](after76-reuse.json) 与 [after76-verification.json](after76-verification.json)。

- After Story 公子的婚礼与风子的来访：十张原始PNG（五张风子便装表情、三张汐便装／团子睡衣、两张无风扇公寓背景），18项既有素材直接复用。逐张核对表情、发根、服装、儿童高度、三只团子与日／夜背景，婚礼和傍晚人物显示按本章检查；原图、正式图与对照页仍直接读取源文件。见 [provenance.json](after77/provenance.json)、[after77-reuse.json](after77-reuse.json) 与 [after77-verification.json](after77-verification.json)。

- After Story 运动会前的约定：十张原始PNG（八张杏教师装表情／托腮姿势、一张汐帽装、一张不同天空日光的BG033B），23项其他素材直接复用。原表情、姿势、服装层次、儿童高度、幼儿园八位匿名成人与儿童群、芳野工作场景已按本章检查；所有引用继续读取源文件。见 [provenance.json](after78/provenance.json)、[after78-reuse.json](after78-reuse.json) 与 [after78-verification.json](after78-verification.json)。

- After Story 汐的发烧：四张原始PNG（无桌房间日光／夕阳、汐两种睡衣表情），四项其他美术直接复用。原表情、儿童高度、三只团子、小块被褥边缘与实际场景受光已按本章检查。所有引用读取源文件，无PNG副本。见 [provenance.json](after79/provenance.json)、[after79-reuse.json](after79-reuse.json) 与 [after79-verification.json](after79-verification.json)。

- After Story 父亲的决意：13项美术均使用已有PNG；BG044BN1H与原BG044BN1解码像素完全相同，清单和运行时共用同一夜间房间图及纹理，新增PNG为0。芳野既有四种工作立绘的表情、原取景、发流和光泽及本章夕阳场景按实际显示核对。见 [provenance.json](after80/provenance.json)、[after80-reuse.json](after80-reuse.json) 与 [after80-verification.json](after80-verification.json)。

- After Story 小镇与家人的牵绊：新增BG040医院外景一张原始PNG，保留原建筑、车道、树荫、八辆车与两座黄色路障；CGAK13／CGAK20直接复用。医院、秋生立绘与原黑场按本章实际显示核对，无PNG副本。见 [after81-reuse.json](after81-reuse.json) 与 [after81-verification.json](after81-verification.json)。

- After Story 雪中的旅途：新增BG233／BG241冬景、四张汐冬装立绘及FGNG18A／18B父女整幅CG，共八张原始PNG；BG244B／BG282直接复用。冬装眼口差异、幼儿身高、父女手脚及跪姿、原街景与积雪边界已按实际游戏显示核对，无PNG副本。见 [after82-reuse.json](after82-reuse.json) 与 [after82-verification.json](after82-verification.json)。

- After Story 幻想世界的告别：BG300直接复用开篇 `opening-v3/snow.png`，本章不新增PNG；SPAPA00／SPAPA10原告别文字以中日原生字形重建，并保留原淡入、延迟及独立淡出。无PNG副本。见 [after83-reuse.json](after83-reuse.json) 与 [after83-verification.json](after83-verification.json)。

- After Story 为秋生守店：新增BG001A空陈列外景、CGAK14BT／19BT／20BT无烟近景，保留原裁边及眼口区别；32项既有美术直接复用。原始生成PNG不经重编码，页面直接引用，无PNG副本。见 [after84-reuse.json](after84-reuse.json) 与 [after84-verification.json](after84-verification.json)。

- After Story 秋生的旅行：新增CGNG15E／19EZ／26EZ渚睡衣差分，保留放下手臂／胸前合手、眼口与汗珠区别；37项既有美术直接复用。原始生成PNG保持不变，页面直接引用，无PNG副本。见 [after85-reuse.json](after85-reuse.json) 与 [after85-verification.json](after85-verification.json)。

- After Story 秋生的承诺：新增BG040A／BG053N医院背景、4张秋生睡衣差分、FGSB02秋生近景与FGSB12A／B早苗含泪差分，共9张原始生成PNG；按实际人物核对成年比例、表情、颈肩／手部与叶隙光照。10项章节美术及3段既有片尾字片直接复用，页面不复制PNG。见 [after86-reuse.json](after86-reuse.json) 与 [after86-verification.json](after86-verification.json)。

- After Story 再次呼唤：FGNG16／17A／17B／17D四张CG直接引用after67现用源文件；复用既有画法基线并检查本章游戏构图。无新PNG、物理别名或页面PNG副本。见 [after87-reuse.json](after87-reuse.json) 与 [after87-verification.json](after87-verification.json)。

- After Story 小镇的奇迹：新增1张原始生成FGNG19小镇光景CG，出生背景BG244BM／渚CG FGNG15A直接复用。页面原图／现用图均引用源文件，无PNG副本。原旅途记忆影片在独立cinematics清单中维护，重复保持帧引用同一JPEG。见 [after88-reuse.json](after88-reuse.json)、[after88-verification.json](after88-verification.json) 与 [影片来源](../cinematics/memories/provenance.json)。

- After Story 献给小镇的歌：新增9张原始生成全家／列车／片尾家庭CG，16项既有美术复用。15张回忆图直接读取既有CG，并在内存应用数值淡白边缘；不另存照片PNG。8张原版文字字幕硬链接已有提取文件。页面保持直接引用，无PNG副本。见 [after89-reuse.json](after89-reuse.json)、[after89-verification.json](after89-verification.json)、[片尾来源](../cinematics/true-credits/provenance.json)。

- After Story 尾声：新增1张原始生成透明CGKO15公子胸像，保持原姿势／表情／衣领／胸袋和裁切；17项旧美术直接复用。7句最终白字用原文本与现有字体呈现，不新增文字PNG；页面继续读取原件，无PNG副本。见 [after90-reuse.json](after90-reuse.json)、[after90-verification.json](after90-verification.json)。
