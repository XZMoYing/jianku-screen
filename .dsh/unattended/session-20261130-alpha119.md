# 2026-11-30 会话日志（0.2.0-alpha.119 常驻可拖左栏、弹窗与可见度修复、云端字幕 API 与按键 HTML 设计稿）

- **时间**：2026-11-30 21:19–21:56（Asia/Shanghai）
- **代码冻结**：`403e68a`（标签 `next-v0.2.0-alpha.119-candidate`）
- **交付**：
  1. 交互式 HTML 仿真键帽设计稿 `ui-drafts-2026-11/keycap-presets-lab.html`（6 套材质 + 独立弹簧弹出 + 满宽左移挤出，未合入软件待确认）。
  2. 软件 `0.2.0-alpha.119`（`2026.119.0`）：常驻可拖拽左栏（素材/书签切换 + 右栏同款胶囊折展动效与 `<MotionText>`）、Tooltip 全局浅底白字可见度修复、弹出菜单去抖动、预览清晰度下拉高度修复、缩放锁定提示条出现/消失过渡、`快捷键显示`→`键盘操作显示`，以及字幕云端 API（豆包 Flash / 通义千问 / OpenAI 兼容）。
- **验证**：Biome 0 错误、样式卫生 4/4、本地化占位符 0 错配、`tsc` 0 错误、`editor-layout` 7/7、DOM 357/357、Rust `cloud_asr` 4/4 + `general_settings` 12/12 + `export_typescript_bindings` 1/1、`JiankuLocalSign` 严格验签与 6 二进制 SHA-256 一致、后台启动 PID `40636`。
- **回滚**：保留 `0.2.0-alpha.118`（`/Applications/.jianku-next-update-LeLszM/previous.app`）。
