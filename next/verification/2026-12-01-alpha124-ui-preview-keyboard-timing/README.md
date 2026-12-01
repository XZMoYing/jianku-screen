# 2026-12-01 · alpha.124 验收报告（音频防重载、右侧栏切页提速、网格错位与细节放大、主界面展开统一、预览 2D 防灰屏与键盘计时联动）

- **版本**：`0.2.0-alpha.124`（`CFBundleVersion: 2026.124.0`）
- **源码冻结提交**：`5708d21`（标签 `next-v0.2.0-alpha.124-candidate`）
- **安装路径**：`/Applications/Jianku Screen Next.app`（`JiankuLocalSign` 固定签名，`H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"`）
- **回滚版本**：`0.2.0-alpha.123`（`/Applications/.jianku-next-update-FoarXG/previous.app`；已清理更旧的 `alpha.122` 回滚目录）
- **后台进程**：已启动（PID `87582`）

## 本轮修复内容

1. **编辑页左侧栏点击「音频」偶发整页重载闪屏**
   - `AudioLibrary.tsx` 改用 `library.latest` 替代会向上抛出 SolidJS `<Suspense>` 的 `library()` 读取，让本地骨架屏生效而不穿透到编辑器根级 `<Suspense>`。
   - `MaterialsTools.tsx` 外层补齐局部 `<Suspense>` 边界，隔离音频库与系统字体资源的挂起。
2. **编辑页 / 主界面右侧属性栏切换掉帧**
   - `ConfigSidebar.tsx` 与 `CaptureAppearance.tsx` 的 `<MotionSwitch>` 统一改为与左栏同款的 `kind="subpage"` + 显式 `order` 方向序，去除 `kind="page"` 在 WKWebView 上带来的整栏 `filter: blur(2.2px)` 与 `querySelectorAll` + `getBoundingClientRect()` 强制同步回流及 20+ 子区块并发动画。
3. **背景「网格」第二行元素错位遮挡下方控件，且纹理缩小后无法分辨**
   - `expressive.css` 将 `.jk-background-thumb > img` 与 `.jk-desktop-background > img/video` 改为 `position: absolute; inset: 0`，并为 `.jk-background-grid` 增加 `grid-auto-rows: max-content; align-items: start;`，彻底规避 WebKit Flex + CSS Grid + `aspect-ratio` 的行高撑爆错位。
   - `src-tauri/src/background_materials.rs` 的 `prepare_background_media` 对 `pattern-*.png` 缩略图改为无损 PNG 细节局部裁切（`224×140` 偏移 `(32, 20)`，缓存键升级 `pattern-detail-v2`），完整背景图保持 `2560×1600` 原图不变，6 套网格纹理在缩略卡内清晰可辨。
4. **主界面点击「窗口」展开无过渡动画与控件统一**
   - `workspace.css` 注册 `@property --jk-controls-height` 并对 `.jk-resizable-workspace` 同步过渡 `--jk-controls-height` 与 `flex-basis`（`360ms var(--jk-spatial)`），拖拽分割条时（`[data-resizing="true"]`）自动关闭过渡保持跟手。
   - `new-main/index.tsx` 移除置于 `<MotionSwitch>` 之外的裸 `<Show><WindowCaptureOptions /></Show>`：打开窗口列表时作为 `variant === "window"` 面板内容随 `<MotionSwitch kind="subpage">` 统一进出；主视图选中窗口目标时通过统一 CSS Grid 折叠过渡（`.jk-disclosure-collapse`）平滑展开；`WindowCaptureOptions.tsx` 卡片样式统一至 `--jk-*` 语义令牌。
5. **主界面预览舞台在底栏升起缩小并切换窗口返回后偶发白灰空白**
   - `CaptureStage.tsx` 将 `<= 960px` 预渲染 RGBA 预览画布由易在 WKWebView 窗口失焦/缩小时丢失 IOSurface 交换链的 WebGPU `OffscreenCanvas` Worker 切换为主线程持久位图 2D `<canvas>`（`CanvasRenderingContext2D` + 复用 `ImageData`），并同时监听 DOM `focus`/`pageshow`/`visibilitychange`、Tauri 原生 `getCurrentWindow().onFocusChanged` 与 `ResizeObserver`/`transitionend`，切回即重绘缓存帧并在后台断连时自动无感重连。
6. **键盘显示开始和消失时间不随数值和轨道调整变化**
   - `crates/rendering/src/layers/keyboard.rs` 修正 `collect_spawned_keycaps`：严格遵循轨道段 `[segment.start, segment.end]` 窗口，修复原先 `(spawn + linger).max(segment.end)` 导致缩短轨道右缘或调低停留时长无法提前消失的问题；并将淡出收敛至 `expire_time` 内完成（到段尾即彻底消失）。
   - `keyboard-timing.ts` 修正 `rebaseKeyboardSegmentAfterTrim`（向左拉早开始边缘不再残留前置死区；向内裁剪单键片段不再清空 `displayText`），新增 `applyLingerDurationToKeyboardSegments`。
   - `KeyboardTab.tsx` 调整「停留时长」滑块时实时同步更新轨道已有按键片段的结束时间，并为「开始时间 / 结束时间」输入框增加范围校验与防 NaN 保护。

## 自动化与构建校验结果

- `node scripts/jianku-config.test.mjs`：**3/3 通过**
- `node scripts/jianku-hygiene.test.mjs`：**4/4 通过**
- `node scripts/jianku-localization-audit.mjs`：**0 占位符错配**
- `cargo fmt --all -- --check`：**通过**
- Biome（13 个修改文件）：**0 错误**
- `bunx tsc --noEmit`：**0 错误**
- Vitest DOM 套件（`vitest.interface.config.ts`）：**21/21 文件，357/357 用例通过**
- Vitest 键盘计时套件（`keyboard-timing.test.ts`）：**20/20 用例通过**（含 3 项新增回归测试）
- Rust `cap-rendering` `layers::keyboard::tests`：**8/8 通过**（含新增裁剪/拉长边界测试）
- Rust `cap-desktop` `background_materials::tests`：**1/1 通过**
- 签名与二进制一致性：`codesign --verify --deep --strict` 通过，Designated Requirement 与 `JiankuLocalSign`（`H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"`）一致，6 个二进制 SHA-256 与构建产物完全一致。

## 仍需用户实机/视觉核验

- 编辑页点击「音频」不再闪屏重载、右侧栏 6 页切换流畅无掉帧、「网格」6 卡无错位且纹理清晰。
- 主界面点击「窗口」及全部展开栏平滑过渡；缩小预览并切换其他应用窗口返回后，示意画面始终保持正常显示。
- 编辑器中拖动键盘轨道左右边界、修改「开始/结束时间」或拖动「停留时长」滑块时，预览中的按键出现与消失时间即时同步变化。
