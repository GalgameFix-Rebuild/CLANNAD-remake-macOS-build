# 美术演进画廊

面向玩家展示同一素材的三个阶段：原作素材、项目现用重绘、AnimeSharp 4× 高清图。保留地址 `http://127.0.0.1:4173/upscale-review/`。

默认三图并排；“重绘与高清细节”只比较后两个阶段。拖动与缩放同步，双击可查看局部，“高清 1:1”按设备像素显示4×图。原作4:3与重绘宽屏保持各自比例；透明立绘按可见主体边界对齐。缺少原版资料的素材会明确标注，不使用重绘图冒充。

素材库支持类型、角色、关键词筛选，每页9项。复制链接可保留素材、对比方式和移动端阶段选择。移动端默认显示重绘，通过三个阶段标签切换。

## 数据来源

```bash
python3 tools/prepare_upscale_review.py
```

也可运行 `python3 tools/upscale_assets.py review`。生成器读取：

- `art-review/data.js` 中的原作引用、人物可见边界及现用素材元数据。
- `assets/art-upscaled/4x/manifest.json` 中已完成的高清素材。
- 首页原图的既有来源记录。

只生成 `data.json`，不复制或重编码图片。源图哈希按文件大小与修改时间缓存于 Git 忽略的 `artifacts/upscale/showcase-source-cache.json`；源图变化后不展示不匹配的高清图。

## 加载方式

每次只加载当前画面的三个阶段；素材库只创建当前页的图片。拖动绘制合并到动画帧，缓存目标上限192 MiB。适应窗口时使用内存中的低分辨率显示层，放大后切回实际高清像素，不产生磁盘缩略图。完成后的目录不进行定时轮询。

图片仍由已有 `reference/original/`、`assets/art/` 和 `assets/art-upscaled/4x/` 文件提供。前端代码和索引不包含图片字节。公开部署时需要另行提供这些静态文件或配置对应图床地址；本轮只在本地运行。

`assets/art-upscaled/` 与 `reference/` 被 Git 忽略。不要把高清图片加入 Git。
