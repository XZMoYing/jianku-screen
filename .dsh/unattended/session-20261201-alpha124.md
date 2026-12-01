# 会话日志 · 2026-12-01 · 0.2.0-alpha.124

- **构建与安装**：`0.2.0-alpha.124`（`2026.124.0`，冻结提交 `5708d21`，标签 `next-v0.2.0-alpha.124-candidate`）已签名（`JiankuLocalSign`）并原子安装至 `/Applications/Jianku Screen Next.app`（后台启动 PID `87582`）；`0.2.0-alpha.123` 保留于 `/Applications/.jianku-next-update-FoarXG/previous.app`，清理更旧的 `alpha.122` 回滚目录。
- **修复清单**：
  1. 编辑页左栏「音频」切页防整页重载（`AudioLibrary.tsx` 改读 `library.latest` + `MaterialsTools.tsx` 局部 `<Suspense>`）。
  2. 编辑页与主界面右侧栏切页掉帧（`ConfigSidebar.tsx`、`CaptureAppearance.tsx` `<MotionSwitch>` 统一为 `kind="subpage"` + 显式 `order`）。
  3. 背景「网格」错位与纹理放大细节预览（`expressive.css` 绝对定位缩略图 + `background_materials.rs` `224×140` 无损细节裁切）。
  4. 主界面「窗口」与全底栏展开过渡统一（`workspace.css` `@property --jk-controls-height` 过渡 + `new-main/index.tsx` 将 `<WindowCaptureOptions>` 收敛入 `<MotionSwitch>` 与统一 `.jk-disclosure-collapse` + `WindowCaptureOptions.tsx` 语义令牌统一）。
  5. 主界面预览窗缩小+切窗返回偶发空白（`CaptureStage.tsx` 改为主线程持久位图 2D `<canvas>` + Tauri 原生 `onFocusChanged` 监听与断连自愈）。
  6. 键盘显示开始/消失时间与轨道边界及停留时长实时联动（`crates/rendering/src/layers/keyboard.rs` 严守 `[segment.start, segment.end]` 并于段尾收尾淡出 + `keyboard-timing.ts` 修正左拉与单键裁剪 + `KeyboardTab.tsx` 滑块/数值联动）。
- **验证摘要**：config 3/3、hygiene 4/4、i18n 0 错配、Biome 0 错误、`tsc` 0 错误、DOM 357/357、`keyboard-timing` 20/20、Rust `layers::keyboard` 8/8、`background_materials` 1/1、严格验签与 6 二进制 SHA-256 全部一致。
- **证据**：[alpha.124 验收报告](../../next/verification/2026-12-01-alpha124-ui-preview-keyboard-timing/README.md)
