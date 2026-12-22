# 简库镜传 Next 品牌资产

用户确认的第二版原稿完整保存在 `jianku-next-logo-approved.png`。保留浅色圆角底、紫色连接画框与克制的蓝、黄绿、薄荷绿内缘。

2026-10-13 按用户反馈修正 Dock 图标外部的白色矩形。本轮使用内置生图工具编辑已有图像，要求只去除圆角图标外的底色和外围光晕，保留图标内部造型与配色。工具生成的透明候选原图保存在 `jianku-next-icon-cutout-generated.png`；批准原稿不被覆盖。

项目内导出脚本裁取生成图的圆角底，填补图标内部的透明孔洞，并用 `jianku-next-icon-mask.svg` 裁出边界。生产图标 `jianku-next-icon.png` 使用 1024×1024 画布，圆角外透明，圆角内为不透明底板。

2026-12-04 用内置图片生成工具为新版桌面界面调整 Logo 配色。双画框和中央折带采用石墨灰，左侧画框内沿采用朱红，圆角底板采用暖白。生成原图保存于 [jianku-next-icon-vermilion-generated.png](jianku-next-icon-vermilion-generated.png)。以生产图标导出应用内 Logo 和 Tauri 打包图标。

`jianku-next-tray.svg` 是独立绘制的单色矢量标记，保留两个画框与连接形状，供 macOS 顶栏使用。应用内的 `icons/jianku/tray.svg` 从此源复制；54×54 PNG 是三倍密度原生模板图标，macOS 以 18 点显示并按菜单栏明暗自动着色。录制时保留明确的停止图标，停止后恢复品牌标记。

可从 `next/cap` 执行 `node scripts/jianku-brand-assets.mjs` 重建生产 PNG、ICNS、ICO、界面、macOS 模板托盘与 Windows 彩色托盘/NSIS/WiX 24-bit BMP 安装包美术资产，并同步根目录 `icons/` 与 `icons/macos/`。脚本读取项目内源资产与遮罩，不依赖生图服务或会话缓存。移动端应用仍未实施。

## 2026-12-04 生成提示词

```text
Use case: precise-object-edit. Edit the supplied production logo of the macOS app 简库镜传 Next. Change its palette only to match the app's warm paper, graphite and signal vermilion interface. Preserve the exact geometry, proportions, position, generous margins, rounded ivory tile silhouette, two unequal interlocking screen frames (the larger upper-left trapezoidal screen and the smaller lower-right screen), the single folded ribbon in the center, and which parts overlap. Keep the same continuous folded-ribbon silhouette and the same open screen interiors. Recolor the broad purple ribbon and both screen frames to matte graphite (#282A2E), shading softly to warm charcoal (#191A1C) and restrained gunmetal (#4B4D52) to retain the original folds and their 3D readability. Replace ONLY the existing cyan/lime/mint inner channel on the large left frame with a vivid but controlled signature vermilion (#D13212, brighter accents near #FF6644), end to end along the same track. The two open interiors and the rounded tile retain a warm paper/ceramic color (#F4F3EF through #FBFAF7), the same soft highlights and subtle relief; keep the tile opaque. Square centered app icon. True transparent alpha outside the tile, with a clean cutout and no external glow. Color replacement only: preserve the optical weights and literal contours at every edge, especially the inner left red channel, the center fold, right opening and tile silhouette. No purple, blue or green color cast, no typography, no extra elements. Produce a single crisp icon.
```
