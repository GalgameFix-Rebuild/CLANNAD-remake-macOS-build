# 风子立绘重绘指导

适用于伊吹风子（`CGFU`）后续新增立绘及已有差分重绘。采用已经确认的修正方法：让头顶、发根与刘海形成连续结构，保留每张原有的身份、表情、姿势与道具。

本文件以文字说明画法，不指定现有成图为固定参考，也不默认附加其他角色或其他差分图片。输入由本次任务决定：修改某张图时，以那张图为修改对象；需要核对身份、差分含义时再查看对应原版。

## 头顶与刘海的衔接

- 先按当前头部角度判断头骨体积、发旋和分缝，建立合理的发根分布。发束沿头部曲面自然向前进入刘海，前额头发与头顶属于同一个连续发型。
- 去掉把两者截开的横向锯齿边、扇贝状接缝、横线和发帽状补片。不要仅模糊分界线；需要重建该处的发束走向、遮挡与明暗。
- 让部分头顶发束的轮廓自然延续到刘海，用错落的交叠和顺着发流的渐细线条表现前后关系。避免整排发根同时从一条边落下，也不要把全部发丝挤到单一交点。
- 高光和阴影随发束曲面连续变化，衔接处不能突然换方向或明度，形成另一块贴片。
- 保留清楚的大、中发束层次及适量精细发丝。避免密集油亮白线、僵硬棱面、没有细节的平涂大块，以及模糊厚涂。
- 保持风子的灰棕发色、刘海覆盖范围、两侧长发、后发长度及整体轮廓。允许局部调整发根几何以修复结构，不借此重新设计发型。

## 各差分需要保留的内容

- 脸型、五官关系、年龄感、琥珀棕眼睛、肤色、腮红和角色辨识度。
- 本张眼睛的开闭、视线、眉形和情绪，以及嘴的形状、大小和开合。闭眼不变睁眼，小嘴不改大笑，惊讶或担忧不统一成微笑。“更生动”默认只细化表现；改变表情须有明确要求。
- 喜剧差分中有意使用的网纹闭眼、特殊高光及夸张嘴形，保留其原有演出含义，不能当成画错而改掉。
- 头部角度、露出的耳朵、身体比例、肩线、手势及构图。不同资源按自己的姿势处理，不能从资源名或后缀猜测内容。
- 奶油色水手服、白领片和酒红边、深蓝高领、纽扣、袖口，以及本张可见的淡紫色背后蝴蝶结。新增服装以该张原图为准。
- 持木海星的差分保留完整五角形、木纹、大小、朝向、双手握法、可见手指及遮挡关系。原图没有道具时不添加道具。

## 提示词模板

替换花括号，并按实际输入补全图号与用途。先实际查看图片，准确写出该张的表情、姿势和道具；不用固定多图组合。

```text
Use case: identity-preserve.
Asset type: one transparent CLANNAD Fuko Ibuki sprite, {RESOURCE}.
{ACTUAL_INPUT_ROLES}
Edit the crown-to-fringe hair structure of this exact variant.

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

{CANVAS_AND_FRAMING}. Same scale, position, crop and complete visible parts.
Genuine transparent alpha PNG, clean antialiased edges and clear exterior.
No backdrop, painted checkerboard, haze, floating specks, added effects,
text, UI, logo or watermark.
```

## 保存、接入与检查

1. 默认使用内置 `image_gen`，每个资源单独调用，开启透明背景。保存完整提示词、实际输入用途、路径与哈希，以及原始生成文件、真实尺寸和输出哈希。
2. 生成PNG原样复制进工程，不用本地图像脚本裁切、补色、抠图或重新编码。保留原版对照与最新成图，清理被替换的旧成图及中间图；制作记录可保留。修改像素交给生图工具，尺寸、透明范围和哈希可以只读检查。
3. 先逐张核对发根连续性及表情、道具和手部，再接入游戏。局部问题只做针对性修改，不顺带改变其他已经满意的部分。
4. 正式素材与制作记录按[素材目录说明](../assets/art/README.md)管理。章节清单的 `reference` 保留对应原版供布局工具使用；生成底图另记 `generation_reference`，并同步现用哈希、尺寸及发布缓存。已清理旧输入时，历史路径与哈希作为生成时记录保留。
5. 运行 `python3 tools/catalog_chapter_art.py` 更新GPU布局，重新构建原生程序。在真实背景中检查人物大小、位置、头顶完整性和透明叠加，按H隐藏对话框核对全图。超分输出使用独立层，不覆盖当前成图。
6. 按[审阅页说明](../art-review/README.md)更新原版与最新图来源，只运行 `python3 art-review/prepare.py`并清理旧图；不因追加图片调整页面结构。需要游戏内审阅时，在现有“立绘检查”分组补上实际出场节点。
