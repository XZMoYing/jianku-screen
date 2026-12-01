# 2026-12-01 · alpha.125 验收报告（预览重写防空白、设备栏防左截断、添轨汉化、剪映式复制粘贴、主轨缩略图条、缩放/3D 13 套动画曲线含动态模糊适配与全屏预览卡顿优化）

- **版本**：`0.2.0-alpha.125`（`CFBundleVersion: 2026.125.0`）
- **源码冻结提交**：`aaf1778`（标签 `next-v0.2.0-alpha.125-candidate`）
- **安装路径**：`/Applications/Jianku Screen Next.app`（`JiankuLocalSign` 固定签名，`H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"`）
- **回滚版本**：`0.2.0-alpha.124`（`/Applications/.jianku-next-update-sMdRUR/previous.app`；已清理更旧的 `alpha.123` 回滚目录）
- **后台进程**：已启动（PID `10988`）

## 本轮修复与新增功能

1. **彻底重写主界面预览舞台（根除缩小 + 切窗返回偶发白灰空白）**
   - 定位根本原因：`workspace.css` 中 `.jk-stage-canvas` 使用了 `container-type: size`，`.jk-stage-gpu` 使用了 `min(100cqw, calc(100cqh * ...))`；在 macOS WKWebView 中，底栏升起缩小舞台并切换窗口返回时，Container Query `100cqh` 偶发坍缩为 `0px`。
   - 彻底移除 `container-type: size` 与 `cqw/cqh` 尺寸计算，改用标准 Flexbox `max-width: 100%; max-height: 100%; object-fit: contain;`。
   - 重写 `CaptureStage.tsx`：静息暂停态直接将渲染帧转为原生 PNG Blob URL 呈现在 `<img>`（`.jk-stage-poster`）中，仅在点击「播放动效」时切换至实时 2D `<canvas>`，彻底免疫 WKWebView Canvas/容器查询失效。
2. **修复主屏幕「设备与声音」设备名左侧截断**
   - 根因：`.jk-motion-text` 全局居中 `justify-content: center` 在窄容器内溢出时双向裁切，导致 `FaceTime高清摄像头` 与 `MacBook Air麦克风` 左侧字符被切掉。
   - `expressive.css` 对 `.jk-device-open .jk-motion-text` 与 `.text-left > .jk-motion-text` 改为 `justify-content: flex-start; width: 100%;` 并添加平滑右侧渐隐遮罩（`mask-image`），确保左侧起首文字始终完整可见，仅在右侧自然渐隐。
3. **补齐「添加轨道」未汉化提示文案**
   - `zh-CN.json` 补充 `"Choose a track to add to your timeline."` → `"选择要添加到时间线的轨道。"` 与 `"Record with a camera to use scenes."` → `"需要同时录制摄像头才能使用场景布局。"`。
4. **剪映专业版同款元素与属性复制粘贴快捷键**
   - 新增 `timeline-clipboard.ts`（含 5 项单测）并接入 `Timeline/index.tsx`（输入框编辑态自动避让，支持一步 `⌘Z` 撤销与 Toast 提示）：
     - **`⌘C / Ctrl+C` + `⌘V / Ctrl+V`**：复制/粘贴选中的文本、遮罩、缩放、3D 镜头、图形标注、图片、样式、音频、按键、场景片段，按播放头智能落位（多轨类型自动分配不冲突轨道，单轨类型自动顺延至不重叠空位）并自动选中新片段。
     - **`⌘⇧C / Ctrl+Shift+C` + `⌘⇧V / Ctrl+Shift+V`**：复制选中元素的全部视觉、样式、效果、动画与曲线属性，批量粘贴到同类型选中元素（保留目标元素的时间段、文字内容或媒体来源，并按目标时长等比缩放遮罩/3D 关键帧时间）。
5. **主视频轨道片段同时显示画面缩略图条 + 音频波形**
   - `ClipTrack.tsx` 新增虚拟化 `<ClipFilmstrip>`，复用 Rust `commands.getClipThumbnail`（按 0.5s 桶量化缓存 + 最多 3 路并发限流），在每个主视频片段上横向平铺对应时刻的画面缩略图，底部叠绘音频波形，顶部保留柔和对比蒙版以确保标题与倍速标签清晰易读。
6. **缩放与 3D 运镜支持 13 套可视化动画曲线预设（完整适配动态模糊）**
   - `crates/project/src/configuration.rs` 为 `ZoomSegment` 增加 `easing: ZoomEasing`（默认 `default` 物理弹簧，完全向后兼容旧工程），新增 `none`（无）、`easeIn`（缓入）、`quadIn`（二次方缓入）、`cubicIn`（三次方缓入）、`easeOut`（缓出）、`quadOut`（二次方缓出）、`cubicOut`（三次方缓出）、`easeInOut`（缓动）、`quadInOut`（二次方缓动）、`cubicInOut`（三次方缓动）、`backOut`（回弹离开）、`linear`（线性）。
   - `crates/rendering/src/zoom_spring.rs` 实现参数化缓动积分并以 125 Hz 采样写入 `ZoomTransformTimeline`，自动将每条曲线的瞬时速度传递给现有 GPU 动态模糊管线（`none` 硬切则标记 `snapped` 抑制拖影），同时保证 `backOut` 回弹不越界（`amount >= 1.0`）。
   - `three-d.ts` 扩展 3D 运镜曲线至全部 12 套（同样由 `camera3d.rs` 自动驱动 3D 动态模糊），新增可视化 SVG 曲线网格组件 `MotionCurvePicker.tsx` 并接入单/多缩放段设置与 3D 镜头面板。
7. **优化编辑页全屏预览进入与退出卡顿**
   - `Editor.tsx` 在进入/退出全屏期间（`previewFullscreen() || fullscreenBusy()`）先隐藏全部非预览面板（素材栏、属性栏、时间线与分割条），避免 macOS 原生全屏空间缩放动画过程中每帧重排重绘整套编辑器 DOM 与波形/缩略图。
   - `Player.tsx` 与 `expressive.css` 在全屏态关闭大尺寸画布阴影与圆角并启用 `contain: strict`。

## 自动化与构建校验结果

- `node scripts/jianku-config.test.mjs`：**3/3 通过**
- `node scripts/jianku-hygiene.test.mjs`：**4/4 通过**
- `node scripts/jianku-localization-audit.mjs`：**0 占位符错配**
- `cargo fmt --all` + `export_typescript_bindings`：**通过**（自动更新 `tauri.ts`）
- `bunx tsc --noEmit`：**0 错误**
- Vitest DOM 套件（`vitest.interface.config.ts`）：**21/21 文件，357/357 用例通过**
- Vitest 专项单测：`timeline-clipboard.test.ts` **5/5**、`three-d.test.ts` **95/95**、`preview-fullscreen.test.ts` **8/8** 全部通过
- Rust `cap-rendering` `zoom_spring::tests::parametric_easing_curves_shape_zoom_velocity_and_preserve_motion_blur_signal`：**通过**
- 签名与二进制一致性：`codesign --verify --deep --strict` 通过，Designated Requirement 与 `JiankuLocalSign`（`H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"`）一致，6 个二进制 SHA-256 与构建产物完全一致。

## 仍需用户实机/视觉核验

- 主界面缩小预览并多次切换窗口返回，确认静态 `<img>` 与「播放动效」实时画布始终稳定显示。
- 主界面「设备与声音」长名称左侧完整、右侧自然渐隐；「添加轨道」空白悬浮提示已为中文。
- 复杂工程中测试文本/遮罩/缩放等片段的 `⌘C/⌘V`、`⌘⇧C/⌘⇧V`、主轨视频缩略图+波形观感、各动画曲线的动态模糊效果，以及全屏预览进入/退出流畅度。
