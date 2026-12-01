# 会话日志 · 2026-12-01 · 0.2.0-alpha.125

- **构建与安装**：`0.2.0-alpha.125`（`2026.125.0`，冻结提交 `aaf1778`，标签 `next-v0.2.0-alpha.125-candidate`）已由 `JiankuLocalSign` 固定签名并原子安装至 `/Applications/Jianku Screen Next.app`（后台启动 PID `10988`）；`0.2.0-alpha.124` 保留于 `/Applications/.jianku-next-update-sMdRUR/previous.app`，清理更旧的 `alpha.123` 回滚目录。
- **修复与新增**：
  1. 彻底重写 `CaptureStage.tsx` 与 `.jk-stage-canvas` 布局（移除导致 WKWebView 坍缩的 `container-type: size` 与 `cqw/cqh`，暂停态使用原生 PNG Blob `<img>` 展示）。
  2. 修复主界面「设备与声音」长名称左侧截断（`expressive.css` 左对齐 + 右侧渐隐遮罩）。
  3. 汉化「添加轨道」悬浮默认提示与场景轨道不可用提示（`zh-CN.json`）。
  4. 实装剪映专业版同款 `⌘C/⌘V` 元素复制粘贴与 `⌘⇧C/⌘⇧V` 属性复制粘贴（`timeline-clipboard.ts` + `Timeline/index.tsx`）。
  5. 为主视频轨 `ClipTrack.tsx` 新增虚拟化 `<ClipFilmstrip>` 画面缩略图条并保留底部音频波形。
  6. 为缩放（`ZoomEasing` 13 套）与 3D 运镜（12 套）新增可视化 SVG 动画曲线选择器（`MotionCurvePicker.tsx`、`zoom_spring.rs`、`three-d.ts`、`three-d-panel.tsx`、`ConfigSidebar.tsx`），完整保留 GPU 动态模糊适配。
  7. 优化编辑页全屏预览进入/退出卡顿（`Editor.tsx` + `Player.tsx` + `expressive.css` 全屏切换期间先隐藏非预览面板并去除大阴影）。
- **验证摘要**：config 3/3、hygiene 4/4、i18n 0 错配、`tsc` 0 错误、DOM 357/357、`timeline-clipboard` 5/5、`three-d` 95/95、`preview-fullscreen` 8/8、Rust `zoom_spring` 曲线与模糊单测通过、`export_typescript_bindings` 通过、严格验签与 6 二进制 SHA-256 全部一致。
- **证据**：[alpha.125 验收报告](../../next/verification/2026-12-01-alpha125-preview-rewrite-filmstrip-clipboard-curves/README.md)
