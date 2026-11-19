# 角色绘制指导

本文件统一记录琴美、春原、风子与芳野祐介的绘制要求，适用于后续章节新增、重绘和修正的独立立绘、完整事件CG、背景内人物及特殊演出。**约束跟随人物，不限于 `CGKT`、`CGSH`、`CGFU`、`CGYS` 文件；人物与背景画在同一张图中时，人物部分必须执行同一套要求。**记录文字层面的画法原则、角色要求与制作流程，具体造型和绘制细节留给当前任务发挥。

## 1. 原则与发挥空间

后续制作不指定现有重绘图作为固定视觉模板，也不默认把当前版本送入模型作画风参考。以本文件的文字要求、角色辨识度及当前场景需求指导生成；具体线条组织、发束结构、衣料表现和绘制细节可以自然发挥。

当前任务明确指定某张图为修改对象时，再使用那张图。需要核对原角色时，可使用对应资源的原版图；不用额外附上其他已生成立绘来限制画法。

发丝采用精细而不冗杂的适中密度，保留层次与体积。不要逐轮套用历史提示词中的线条削减百分比。

### 适用范围与原版资源线索

| 角色 | 独立立绘的常见前缀 | 完整事件CG的原版线索 | 必须一并覆盖 |
|---|---|---|---|
| 琴美 | `CGKT…` | `FGKT…`，如图书室 `FGKT01A/B/C`、书店 `FGKT02A`～`F` | 其他资源中实际可辨认的琴美，包括背景、合照、回忆及特殊演出 |
| 春原 | `CGSH…` | 当前提取目录未见 `FGSH…` 系列；从实际出场脚本、事件CG注释及画面确认 | 其他前缀下实际出现的春原，及 `CGSH30` 等特殊演出；不能因没有 `FGSH…` 而漏掉 |
| 风子 | `CGFU…` | `FGFU…`，如 `FGFU01A/B` | 其他资源中实际可辨认的风子，包括背景、合照、回忆及特殊演出 |
| 芳野祐介 | `CGYS…` | 结合实际原图与出场脚本确认，不假定存在某个事件CG前缀 | 其他资源中实际可辨认的芳野，包括完整事件CG及背景内人物；戴帽图按帽子遮挡单独判断 |

前缀匹配忽略大小写，仅用于筛选候选；原版脚本中的“イベントＣＧ”注释和CG鉴赏表可辅助确认用途。`FG` 不是严格的“含人物”开关，`BG` 也不保证无人；例如 `BG021A` 已画入老师和学生。角色归属结合原图与脚本确认，不能把匿名路人认作上述角色，也不能因为文件归为背景就省略其中实际出现的角色。

一张CG中出现多名角色时，分别执行每名角色已有的要求。这些画法不能只用于画面中的独立人物层；也不能把某人的脸型、发型或服装要求套到其他人物上。事件CG不强制拆层，保持合成一张的形式也必须检查人物。

## 2. 每张输入图各司其职

| 输入 | 用途 | 不能带入的内容 |
|---|---|---|
| 当前任务指定的修改图（如有） | 明确本次要改进的对象，保留指定的表情、姿势、服装与构图 | 需要改进的油亮发丝、杂乱细线与布料反光 |
| 对应资源的原版图 | 核对身份、原有差分含义、服装细节与演出用途 | 低分辨率、旧式油亮高光与像素瑕疵 |

输入按实际任务选择，不固定三图组合：

- 新增立绘：以对应原版或当前场景与角色设定为依据，按文字原则绘制。
- 重绘已有资源：使用本次指定的修改图，必要时补充原版作身份核对。
- 局部修改：以指定图片为底图，仅修改指定问题，保留已经满意的部分。

有输入图片时先实际查看，在提示词中写清图号和用途。不能根据资源名或`B`后缀猜测本张穿什么、做什么表情。原版路径从 [章节素材清单](../assets/art/chapter-provenance.json) 的对应资源记录查找；未收录资源按 [原素材参考说明](original-reference.md) 提取。

### 制作前必须确认的范围

1. 先列出本轮剧情实际使用的资源，包括独立立绘、完整事件CG及背景。利用上述原版前缀、脚本注释和已确认的出场信息筛选人物候选，避免在全素材库中盲找；可疑资源再查看原图和调用位置。
2. `FGKT…`、`FGFU…` 等候选在确认内容前，必须保留在人物核对范围内，不能仅按普通背景提示词直接生成。确认无对应人物时，在本轮制作记录中说明即可；不能为了符合前缀而凭空添加人物。
3. 对含上述任一角色的资源，在现有制作记录中写清资源编号、实际出现的角色、图片形式（独立立绘或完整画面）、原版依据，以及本张表情、姿势、服装和道具。此记录用于说明制作范围，不把它当作原版自带的语义标记。
4. 提示词必须明确写出各个实际人物的身份与差分保持要求、发束和高光原则、布料材质及现场受光。完整CG须把人物要求与背景要求分别写清；只有“精美背景”“人物更精细”等泛化描述不满足要求。
5. 批量制作先分别核对具有代表性的立绘和事件CG，再处理同批其他差分。立绘代表图通过不能代替CG代表图，代表图通过也不能代替后续逐张成图检查。

## 3. 必须保持的视觉要求

共同画法：

- 干净、利落、有粗细变化的轮廓；内部线条精细但克制，强调人物动态与轮廓。
- 头发以大、中发束建立体积和前后遮挡，配少量有意安排的渐细发丝。高光随发束曲面变化，按角色要求控制强弱与宽窄，保留层次；芳野须保留下述可见光泽，不能一律压成哑光。
- 去掉密集平行排线、细长白亮条和油亮金属感；也不能简化成没有层次的平涂大块。
- 眼睛精致、有表现力，表情自然且有张力；保持本张五官比例和角色辨识度，不套通用美少女或美少年模板。
- 不把“更美型、更可爱”理解为再次放大眼睛、缩下巴或统一微笑。闭眼、瞪眼、小瞳孔、咬牙、哭泣、害羞等差分必须保留原意。
- 核对实际背景的窗户、太阳与室内灯光方向，人物的主光、高光和投影必须与之相符。同一立绘跨场景共用而光线不同，可在 `assets/art/scene-lighting/` 制作局部光照变体，按背景选择；不要用适合某一镜头的强方向光覆盖所有场景。


角色与服装：

| 对象 | 核对重点 |
|---|---|
| 琴美 | 紫色长双马尾、中分刘海与露额关系、粉色球形发饰；原有脸型、眼睛与安静神态。手势和手指数目保持正确。 |
| 琴美现有校服 | 奶油色水手服、白领片与红／酒红边、深蓝高领内搭、袖口、纽扣与校徽；高领保留柔软层次。 |
| 春原 | 金色、不对称侧分刘海及本张原有发型轮廓、蓝眼睛、少年男性五官；保留调皮或夸张表情，不女性化。 |
| 春原校服 | 奶油色外套、翻领、蓝金校徽、银色纽扣、酒红领带及条纹衬衫，按本张可见内容保留。 |
| 春原便服 | 白色开领长袖衬衫、门襟、纽扣及浅紫蓝细竖条纹；条纹是服装设计，不能当作杂线删掉，也不能额外加外套或领带。 |
| 风子 | 灰棕发色、原有刘海覆盖范围、两侧长发、后发长度和轮廓；保留原有脸型、年龄感、琥珀棕眼睛与角色辨识度。 |
| 风子现有校服 | 奶油色水手服、白领片与酒红边、深蓝高领、纽扣、袖口，以及本张可见的淡紫色背后蝴蝶结。 |
| 芳野祐介 | 蓝黑色短发、侧分与刘海遮挡、成年男性脸型及本张头部角度；保留眼睛开闭、视线、眉嘴情绪和露耳关系，不统一成少年脸或微笑。 |
| 芳野现有工作服 | 浅蓝灰工作外套、翻折衣领、黑色圆领内搭、胸前翻盖口袋与金色纽扣、袖侧拉链口袋及拉链头；按本张可见细节保留，衣料保持柔软、低反光。 |

这些服装描述只用于对应服装。未来出现新衣服时，以那张原图为准，不能强行换成现有校服或便服。

### 通用立绘的光照与场景版本

本节适用于所有角色的立绘，包括渚。目标是在制作时减少受光冲突和后续返工，按本轮剧情实际使用的光照组合检查。

- **通用立绘优先采用柔和、较中性的光照。**保留头发、脸部和衣料的体积，避免把强烈夕阳金边、单侧窗光或彩色主光固定画进跨场景共用的PNG。明确为特定镜头制作的图片按该镜头的实际光源绘制。
- **按光照类型选择代表镜头。**从本轮剧情引用中归纳室内日光、室外日光、阴天、夜晚、夕阳等实际出现的类型；同类中若左右窗光或主光方向明显不同，应分开核对。无需逐句检查，也不遍历“所有立绘 × 所有背景”。
- **同一姿势的表情差分复用场景检查。**每组选择能看清脸、头发和衣料的代表表情核对背景受光，其余表情逐张查看是否出现异常高光或偏色。转身、明显改变姿势、服装材质或受光方向时另选代表，不直接沿用原结论。
- **发现明显冲突时再制作场景光照版本。**不为每张立绘预制完整的天气、时间及左右光照套图。需要时在 `assets/art/scene-lighting/` 保存变体，按实际背景选择，并保留对应表情、姿势、服装和道具；共用基础图继续服务其他适合的场景。
- **复用已有检查记录，只复核受影响的组合。**在本轮现有记录中说明覆盖的立绘、背景／光照类型和代表镜头，关联所用图片哈希。新增组合，或图片、背景光源、姿势及资源绑定发生变化时，补查受影响的部分；未变化的组合沿用已有证据。

上述抽查只减少共用立绘与不同背景之间的重复光照检查。每张成图的身份、表情、发束、布料、手部及道具仍须核对；完整事件CG有自己的镜头、姿势和遮挡，仍按每张实际画面检查人物与环境受光，不能用立绘代表镜头代替。

### 芳野祐介：发流、层次与光泽

- **参考各有用途。**当前资源的原版用于核对身份、表情、姿势与服装；局部修改以指定图片为底图，仅改指定问题。下表是用户选定的画法样例及本轮游戏版本，不固定为后续每次生图的输入。任务需要附画法参考时至多选一张，明确只借鉴发色、发束组织或光泽，不转移参考图的表情、头部角度、姿势和服装；不把三张混合成新的统一造型。
- **发流服从头部结构。**结合当前头部角度、头骨体积、侧分和遮挡组织发根。可见的分缝汇合处不等于头骨最高点，不硬性规定所有差分的屏幕坐标。避免全部发束集中在明显黑点形成放射状发旋、打结、双峰或生硬凹口；局部优化不随意重塑已认可的整头轮廓。
- **保留清楚的大、中发束。**用交叠、暗部间隙和少量渐细发丝表达前后层次；发丝密度适中，发尾有变化。避免密集平行细线、相同粗细的亮丝、僵硬塑料片，也避免模糊厚涂、灰雾和没有层次的整块头发。
- **保留必要的银蓝光泽。**蓝黑发色应有可辨的亮部、中间调和深色遮挡。高光沿发束曲面有宽窄、强弱和错落，允许适当成片亮部；避免刻意的完整亮环、等距白条、每束同样发亮和整头统一抛光。不能为了去油亮而把光泽全部压掉。
- **严格保持本张差分。**保留成年男性的五官比例、眼睛开闭、视线、眉形、嘴形和情绪，以及刘海覆盖、头部倾斜、露耳、身体比例、抱臂／手势、可见手指、服装和道具。闭眼微笑、担忧睁眼、平静睁眼与说话差分分别核对，不再次统一美化。
- **戴帽图按实际遮挡判断。**不套用无帽图的完整头顶，也不凭空补出被帽子遮住的发根；保留帽子形状、位置和可见发束。2026-11-16本轮只替换六张无帽立绘，八张戴帽立绘保留现用图。
- **与场景一起核对。**通用图采用柔和、较中性的受光，按上节复用代表光照检查；完整事件CG中的芳野仍须按实际镜头执行同样的人物要求，并核对环境光源。

2026-11-16选定版本（审阅名称对应固定PNG，后生成的版本不自动优先）：

| 资源 | 用户选定／沿用的版本 | 原始PNG来源 |
|---|---|---|
| `CGYS12` | 光泽与发束优化 | `assets/art/style-trials/yoshino-hair-balanced-v2/CGYS12.png` |
| `CGYS14` | 上一版发顶测试 | `assets/art/style-trials/yoshino-crown-fix-v1/CGYS14.png` |
| `CGYS15` | 发顶修正前 | `assets/art/style-trials/yoshino-hair-batch-v1/CGYS15.png` |
| `CGYS10/11/16` | 沿用此前整组的光泽与发束优化 | `assets/art/style-trials/yoshino-hair-batch-v1/` 中各自的PNG |

现用文件仍位于 `assets/art/april19-21/`，具体版本以章节清单的来源与SHA-256为准。审阅页保留优化前及各轮测试供比较；保留对照不等于把它们作为后续固定生图模板。

### 风子：头顶与刘海的衔接

- 先按当前头部角度判断头骨体积、发旋和分缝，建立合理的发根分布。发束沿头部曲面自然向前进入刘海，前额头发与头顶属于同一个连续发型。
- 去掉把两者截开的横向锯齿边、扇贝状接缝、横线和发帽状补片。不要仅模糊分界线；需要重建该处的发束走向、遮挡与明暗。
- 让部分头顶发束的轮廓自然延续到刘海，用错落的交叠和顺着发流的渐细线条表现前后关系。避免整排发根同时从一条边落下，也不要把全部发丝挤到单一交点。
- 高光和阴影随发束曲面连续变化，衔接处不能突然换方向或明度，形成另一块贴片。
- 保留清楚的大、中发束层次及适量精细发丝。避免密集油亮白线、僵硬棱面、没有细节的平涂大块，以及模糊厚涂。
- 保持风子的灰棕发色、刘海覆盖范围、两侧长发、后发长度及整体轮廓。允许局部调整发根几何以修复结构，不借此重新设计发型。

### 风子：各差分需要保留的内容

- 脸型、五官关系、年龄感、琥珀棕眼睛、肤色、腮红和角色辨识度。
- 本张眼睛的开闭、视线、眉形和情绪，以及嘴的形状、大小和开合。闭眼不变睁眼，小嘴不改大笑，惊讶或担忧不统一成微笑。“更生动”默认只细化表现；改变表情须有明确要求。
- 喜剧差分中有意使用的网纹闭眼、特殊高光及夸张嘴形，保留其原有演出含义，不能当成画错而改掉。
- 头部角度、露出的耳朵、身体比例、肩线、手势及构图。不同资源按自己的姿势处理，不能从资源名或后缀猜测内容。
- 服装、袖口及背后蝴蝶结按本张可见内容保留；新增服装以该张原图为准。
- 持木海星的差分保留完整五角形、木纹、大小、朝向、双手握法、可见手指及遮挡关系。原图没有道具时不添加道具。

**演出立绘单独核对。**例如CGSH30是全身Q版踢腿／跌落小人，圆脸有意留白，头发短而竖起。必须保留空白脸、巨大正对镜头的鞋底、双手双脚、透视和姿势，不能补五官、改成长刘海或普通半身像。其余新演出图也按自身原图判断，不照搬这个空白脸特例。

**完整覆盖检查同时包括事件CG。**排查某角色是否全部更新时，还要检查人物与背景合在一张图中的事件CG、背景内可辨认的人物及特殊演出，不能只统计透明立绘或按文件名前缀判断。例如琴美的 `FGKT01A/B/C`、`FGKT02A`～`F` 是完整事件CG，替换 `CGKT` 立绘不会自动更新其中的人物；风子的 `FGFU` 也必须单独处理。改进这类CG时保留镜头、背景、人物表情和道具动作，仅按本次要求调整人物画法。对未修改的现有图片，说明本轮是否涉及，不以更新某张独立立绘为由宣称全部CG已同步。

## 4. 可复用提示词

将花括号内容替换为实际要求；按本次实际输入填写或删除图片说明，不自动追加现有重绘图。不要把条件选项或未经确认的服装描述原样交给生图工具。

```text
Use case: identity-preserve / style-transfer.
Asset type: one transparent CLANNAD visual-novel sprite, {RESOURCE}, {CHARACTER}.

IMAGE ROLES:
{ACTUAL_INPUT_IMAGES_AND_THEIR_ROLES_IF_ANY}
Use original-game images to verify character identity, expression,
costume and intentional performance stylization. For edits, preserve
the requested invariants of the edit target.
Develop the rendering from the written principles below.

REQUEST:
Clean confident thick-to-thin contours, refined but uncluttered interior
lines and coherent soft cel shading. Keep the same recognizable character.
Layered broad and medium hair locks with clear overlap shadows, selected
tapered strand accents and broad soft low-contrast highlights, matching
the character and current pose. For Yoshino, retain visible silver-blue lustre,
clear light/midtone/shadow separation and varied lock-following highlights;
no matte blurry mass, artificial highlight ring or single-point radial whorl.
No dense parallel hatching, narrow oily white
highlight ribbons, metallic sheen or featureless flat hair masses.

IDENTITY / VARIANT LOCK:
Preserve this variant's exact facial geometry, eye shape/size/openness,
gaze, pupils, brows, mouth, blush/tears/sweat and expression meaning.
Do not beautify the face again, enlarge the eyes or replace the expression
with a generic smile. Keep the original age and character identity.
{SPECIFIC_HAIR_IDENTITY_AND_EXPRESSION}

CLOTHING / POSE:
{EXACT_VISIBLE_OUTFIT_DETAILS_AND_FABRIC}
Preserve head angle, body proportions, arms, hands, fingers and all visible
accessories. Matte fabric, restrained coherent folds, clean seams and
convincing collar thickness. No new garments, accessories or props.
{PERFORMANCE_OR_CHIBI_REQUIREMENTS_IF_APPLICABLE}

LIGHTING:
For a reusable sprite, use soft restrained broadly neutral illumination
with clear form; avoid strong baked sunset rims or one-sided window light.
For a scene-specific variant, match {ACTUAL_SCENE_LIGHT_SOURCES_AND_DIRECTION}
and preserve this variant's identity, acting, costume, pose and props.

OUTPUT:
{TARGET_CANVAS_AND_FRAMING}. Preserve the target's scale, location, crop
and complete visible body parts, with a clear margin above the head.
Exactly one isolated character on genuine transparent alpha PNG.
Clean antialiased edges; no background, painted checkerboard, floating
specks, colored matte fringe, translucent haze, external shadow, bloom,
text, UI, logo, watermark or collage.
```

局部修改时缩小提示词范围，明确“只改什么、其余不变”，不要每次重新全面美化。批量制作先检查一个代表差分，再沿用相同画法处理其他资源；特殊姿势单独写约束。

### 完整事件CG或背景内人物的模板

整幅画面使用下列模板，按本张填写人物要求与背景要求；不要直接沿用透明立绘模板的透明输出要求。角色画法仍按第3节逐项写入，不能只写“遵循指导文件”而不把要求传给生成工具。

```text
Asset type: one full opaque CLANNAD event CG / background with embedded characters, {RESOURCE}.
Input images and roles: {ACTUAL_INPUT_IMAGES_AND_THEIR_ROLES_IF_ANY}.
Characters actually present: {CHARACTERS_CONFIRMED_FROM_THE_ORIGINAL_AND_SCRIPT}.

CHARACTER DRAWING REQUIREMENTS:
{EACH_PRESENT_CHARACTER_IDENTITY_HAIR_CLOTH_AND_PERFORMANCE_REQUIREMENTS}.
Continuous natural hair roots, layered large/medium locks, selected refined
strand accents, broad soft low-contrast highlights; no dense parallel scratches,
oily highlight ribbons, rigid plastic panels or featureless flat masses.
For Yoshino, retain visible silver-blue lustre and layered light/midtone/shadow
depth; vary highlights along the locks, without a complete bright ring or
single-point radial whorl. Do not dull or blur his hair into a matte mass.
Matte fabric appropriate to each visible garment, coherent folds and collar thickness.
Preserve each character's face, age, eye openness, gaze, brows, mouth, tears,
intentional comedy marks, pose, hands, costume and exact prop action.

SCENE AND COMPOSITION:
{THIS_SCENE_CAMERA_PERSPECTIVE_ENVIRONMENT_TIME_WEATHER_AND_LIGHT_SOURCES}.
Match character lighting to the scene and preserve character/object overlaps.
{FOR_TARGETED_EDITS_STATE_EXACTLY_WHAT_CHANGES_AND_WHAT_MUST_BE_PRESERVED}.

OUTPUT:
One complete opaque scene, {CANVAS_AND_FRAMING}; preserve narrative composition.
No added characters, props, UI, captions or watermark.
```

同一事件的表情与道具差分逐张填写，尤其保留剪刀／书页、进食／持物、睁眼／闭眼、哭泣／微笑的区别。普通站姿立绘不能直接替代事件CG专用的视角、姿势、透视和遮挡。

### 风子发根修复的补充提示词

修复风子发根时，将下段并入通用模板的绘制要求，并按本张填写差分内容；输入图用途、画布和输出要求沿用通用模板。

```text
Edit the crown-to-fringe hair structure of this exact Fuko Ibuki variant.
Reconstruct continuous hair growth from naturally distributed roots over
the curved skull into the bangs. Remove the transverse zigzag/scalloped
attachment seam and cap-like patch. Use staggered overlapping locks,
tapered contours following the hair flow, and coherent highlights/shadows.
Redraw the underlying structure; do not merely blur the seam, replace it
with another horizontal boundary, or force every strand into one point.
Keep gray-brown color, recognizable fringe coverage, side locks, back-hair
length and silhouette. Clear large/medium lock depth, selected fine strands,
restrained highlights; no oily scratch lines, rigid facets or blurry paint.

VARIANT LOCK: {EXACT_EYE_BROW_MOUTH_EXPRESSION_POSE_AND_PROPS}
Preserve this variant's facial geometry, age, eye openness, gaze, eyebrow
angles, mouth shape/size/openness and emotional meaning. Preserve intentional
comedy marks. Keep all clothing, bows, hands, fingers and any wooden star,
including its wood grain, orientation, grip and overlaps, as supplied.
Only the hair-root structure and related hair rendering change.
```

## 5. 保存、接入与审阅

1. 默认使用内置 `image_gen`，每个资源单独生成，透明立绘开启透明背景。生成前查看本地输入；生成后把所选原始PNG复制进项目。工具连接失败时记录资源与失败原因，不能用旧图冒充已完成的新图。
2. 保持生成PNG字节不变，不用本地图像脚本裁切、补色、抠图、去边或重新编码。可只读检查尺寸、RGBA、透明范围与哈希；需要修图时交给生图工具。按任务要求指定画布，工具可能返回接近的实际尺寸；如实记录，构图和身高通过布局调整，不强行缩放文件。超分输出按[素材目录说明](../assets/art/README.md)另存独立层，不覆盖当前成图。
3. 新资源加入本轮制作目录并追加来源记录。每张立绘默认保留原版对照图与最新成图；优化测试按用户要求保留上一次重绘作为前后对照，在比较前不能覆盖或清理，且不自动作为生图参考。其余被替换成图和中间图不再留存，提示词及输入哈希等制作记录可保留。旧输入文件已清理时，记录中的路径只表示生成时来源。
4. 每张记录 `resource`、输出路径、原始生成路径、实际尺寸、RGBA情况、SHA-256、完整提示词、各输入图的用途／路径／哈希及生成工具。区分预览和已接入游戏的状态。只保存提示词而不保存输入图版本不足以复现参考关系。
5. 游戏素材按所属章节放置，更新 `assets/art/chapter-provenance.json`。其中 **`reference` 始终保留对应原版图**，布局工具会读取它；修改底图另存 `generation_reference`，不要把两者混为一谈。运行 `python3 tools/catalog_chapter_art.py` 更新透明边界和GPU布局；不改变PNG。
6. 若同一资源在 `artifacts/april16-18/`、`artifacts/april19-21/` 等批次下有 `generated/` 元数据或 `staged/` 暂存图，同步到现用版本，避免之后运行 `tools/publish_chapter_art.py` 时覆盖回旧图。布局测量后同步最新边界记录。该发布脚本会读取整批缓存，不能拿旧缓存直接重放。
7. 审阅页默认保留原始图像与最新重绘；优化测试保留用户要求的上一重绘对照。更新当前来源后运行 `python3 art-review/prepare.py`，只刷新直接引用路径与布局、哈希索引，不为页面复制原图、现用图或历史图。历史对照引用已有原件；若是唯一旧版本，在替换现用图前移动到历史目录，不再额外保留页面副本。清理旧缓存前按哈希确认对应原件，不能误删历史唯一文件。未接入游戏的最新预览使用对应资源的覆盖项。具体见 [审阅页说明](../art-review/README.md)。这是个人审阅工具，不因新增图片修改HTML/CSS/JS、增加分类或发布到云端。
8. 对新资源，在 `assets/story/art-review-checkpoints.json` 的分组6追加真实出场节点，供“继续游戏 → 立绘检查”查看。节点必须实际以人物层或完整事件CG背景绑定该资源；已有资源替换时复用原入口，缺少便捷入口的事件CG可补入同组。通过 `python3 tools/compile_chapters.py` 更新生成清单，并确认新节点有检查重放路径；编译器会校验并保留这些入口。不要只改生成的 `checkpoints.json`。

## 6. 验证到实际游戏画面

生图后按文字原则检查发束层次、线条和布料表现，并结合本次任务与对应原作核对身份、表情、衣服细节、手部与构图。透明PNG预览出现细小彩边时，还要查看真实背景合成；检查实际alpha，不能仅凭预览器显示就批量修改像素。

**含琴美、春原或风子的完整画面，必须分别核对背景与人物，最后检查实际游戏显示；三项均通过才可标为完成。**背景构图、尺寸、哈希或自动测试通过，不代表人物画法通过。

- 背景：镜头、透视、时间天气、光源方向、故事物件及遮挡关系。
- 人物：逐名检查身份、脸型和年龄、表情、连续发根与发束层次、发丝密度、高光、衣料、手部和道具；同时查看头部细节与游戏实际显示大小。
- 游戏显示：使用重建后的程序核对资源绑定、整幅构图、裁切、人物与环境受光、对话框遮挡，并按H检查完整画面。

在本轮现有验证记录中，按资源及出现的角色分别记录人物检查结论、发现的问题和修正结果，并关联现用PNG的SHA-256及实际游戏截图。无对应人物时如实说明；没有实际查看或仍有问题时标为待检查／待修正，不能预填“通过”。换图后旧哈希对应的结论不能沿用。原始参考只用于身份、差分与场景核对，不能把原图中的油亮发丝或塑料质感当作必须照搬的风格。

琴美每张新增立绘及事件CG都需查看头部细节和游戏实际显示大小：发根是否连续、发束是否有大中层次、内部线条是否杂揉、高光是否变成密集亮带，以及校服是否有塑料／缎面反光。逐张记录结果；提示词中写过要求、同批代表图通过，均不能替代其余差分的成图检查。书店CG还要区分剪刀与书页动作，哭泣、闭眼及交握双手等差分单独核对。

风子还需逐张核对头顶至刘海的发根连续性、喜剧眼型，以及木海星的五角形、木纹、朝向和握法，再接入游戏。局部问题只做针对性修改，保留已经满意的部分。

芳野逐张检查发流与头部角度、发束交叠、光泽与暗部层次，再核对各张表情和工作服细节；戴帽与无帽分开检查。接入前按用户选定版本及哈希核对，不能拿最后一次生成图代替已选版本。

接入后运行 `bash tools/build.sh build --locked` 重建开发版，再通过 `./launch.sh` 在真实剧情背景检查大小、位置、完整头顶与四肢、轮廓叠加及对话框遮挡。按H查看隐藏对话框的画面。覆盖本次新增／修改的资源，普通校服、便服和特殊演出分别核对。跨背景的受光适配按第3节的实际光照类型和代表镜头检查。需要自动检查新增立绘入口时，可用 `--nodes` 指定本次涉及的剧情节点：

```bash
python3 tools/verify_chapters.py --groups 6 --nodes <剧情节点ID> --out artifacts/<本轮名称>/native
```

修改了章节素材绑定或检查入口时运行相应章节回归。替换嵌入图片后重新构建。需要生成发行包时再执行：

```bash
bash tools/build.sh build --release --locked
python3 tools/package.py --profile release
```

检查结果、截图和哈希存入本轮独立的 `artifacts/` 目录。美术接入验证与原版复杂演出逐帧验收分开记录；本文件不代表后者已完成。

## 双子便当事件CG：人物结构重绘（2026-11-19）

用户明确指出4月30日 `FGKY04A/B/C/E/F` 的人物很奇怪，要求整组大幅改善。此组应重建人物结构，不能将原图修清晰、扩成宽屏就视为完成。

- 杏保留长紫发、紫眼与白色蝴蝶结；椋保留短紫发、蓝眼与白色蝴蝶结。校服的奶油色上衣、酒红领边、深蓝高领、校徽及裙装按原图核对。
- 本轮允许调整不自然的五官相对比例与颈肩结构。眼睛收敛为适中的动漫比例，眼距、颅骨、脸颊、鼻口和下颌应有可信的结构；避免巨眼、扁平娃娃脸、尖窄下巴及头身失衡，同时保留两人的辨识度和各差分的情绪含义。
- 头部角度要能连接到颈部、肩部和胸廓，身体与坐姿、骨盆和腿部透视保持一致。去掉椋耸起的鼓包肩膀、僵硬脖颈及衣服形成的空心管状躯干。衣料柔软、低反光，褶皱应服从身体和受力。
- 杏放在腿上的可见手要保留正确的五指和腕掌连接。当前这五张中椋的双手不可见，不新增胸前抓衣领等手势；后续其他差分仍按各自原图判断，不能将“手隐藏”套用到所有图片。
- 头发用大、中发束和遮挡表现体积，配适量渐细发丝与柔和、错落的高光；不保留密集亮白发丝与油亮条带。整幅CG分别检查两个人物与环境光，保留野餐布、粉色保温壶、便当和校园庭院的叙事关系。
- 同一轮差分先完成结构主图，再锁定身体、构图、服装、道具与背景制作表情变化。A为两人闭嘴微笑、椋抬眼且无汗珠；B为杏微笑、椋低头闭嘴；C为杏微笑、椋低头开口；E为杏轻微不悦、椋低头开口；F为杏惊讶圆口、椋低头开口。B/C/E/F保留椋的害羞红晕与小汗珠，不能将五张统一成同一表情。

本轮提示词与输入记录见 `assets/art/style-trials/fujibayashi-picnic-anatomy-v2/provenance.json`。记录本轮做法和审阅结果，不将某张现有成图指定为后续不同任务的固定画风输入；修改前版本仅作为对照。

2026-11-19后续修正：用户指出第17章便当CG左侧杏的形象与现用重制立绘有偏移，明确允许参照她的重制立绘。本次以 `CGKY11` 核对杏的脸型、紫眼比例、刘海、发顶和长发轮廓，修正第17章使用的 `FGKY04A/B/C/E/F`；保留本组各张情绪、坐姿、身体和手部结构，以及椋、野餐道具与庭院场景。先修正截图对应的B，再以修正后的B制作同组表情差分，不将上一版偏移的五官与发型带回。修正前的五张作为“修正前 · 杏形象”保留审阅；本次参考选择仅适用于用户明确提出的这轮任务，未将该立绘指定为其他任务的固定输入。完整提示词、输入哈希和成图路径见 `assets/art/style-trials/kyou-picnic-identity-v3/provenance.json`。随后按用户补充要求扩展到第18、19章的D/G/H/I/J，十张便当CG中的杏已使用同一校准形象。D保持杏不悦、椋低头闭嘴；G保持杏惊讶及椋抬眼开口；H/I/J仍只有杏，分别为闭嘴微笑、闭嘴不悦和小圆口惊讶，右侧不补回椋。

5月1—2日续作已补齐 `FGKY04D/G/H/I/J`：D为杏闭嘴不悦、椋低头闭嘴；G为杏惊讶圆口、椋抬眼开口；H/I/J只有杏，分别为闭嘴微笑、闭嘴不悦与小圆口惊讶。后五张与本轮前五张保持同一人物结构、衣料和野餐场景，椋离席后不残留人物轮廓或多余手部。正式图与完整提示词见 `assets/art/may01-02/provenance.json`，逐张原生画面与光照核对见 `assets/art/may01-02-verification.json`；此说明不把本组图指定为其他场景的固定画风输入。

## 春原受伤对话CG：形象修正（2026-11-19）

用户在本轮继续要求修正第19章 `FGSB01A/B` 中春原的形象。当前任务用现用校服立绘 `CGSH10` 核对其金色不对称侧分、刘海、蓝眼、脸型和少年男性辨识度；本轮的参考选择不固定为其他任务的输入。只修正春原的脸部及头发，保留朋也的前景侧脸、表情、姿势，以及课堂背景、人物身体和服装。A保留暖金日光、睁眼和小幅开口；B保留偏冷自然日光、闭眼大笑和露齿笑容，不能把A的暖光和睁眼套给B。逐张保留额头、鼻梁和脸颊绷带，B还保留额外的下颌小绷带与伤痕。校服领带、条纹衬衫、衣料和颈肩结构按各自现图保留，不女性化，也不改成另一名成年男性。完整提示词、输入哈希、前后版本和验证记录见 `assets/art/style-trials/sunohara-injured-identity-v1/`。
