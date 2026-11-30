# 会话日志：2026-11-30 alpha.120（6 套仿真 3D 键帽预设实装）

- 时间：2026-11-30（Asia/Shanghai）
- 分支：`rewrite/cap-foundation`
- 冻结提交：`263d248`（标签 `next-v0.2.0-alpha.120-candidate`）
- 安装版本：`0.2.0-alpha.120` / `2026.120.0`（`/Applications/Jianku Screen Next.app`，PID `57275`）
- 回滚版本：`0.2.0-alpha.119` / `2026.119.0`（`/Applications/.jianku-next-update-dOXTOA/previous.app`）
- 签名：`JiankuLocalSign`（`H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"`）

## 完成内容

1. 根据用户确认的设计稿参数，全量实装 6 套仿真 3D 键帽预设（默认 `sapphire-glass` 柔雾液态玻璃；全部 6 套保留）及可调参数默认值：`springCurve = bouncy`（Q弹果冻）、`size = 45`（45px）、`maxWidth = 600`（600px）、`lingerDuration = 3.0`（3.0s）。
2. 新建 `keycap.wgsl` Instanced 3D 键帽着色器并重写 `crates/rendering/src/layers/keyboard.rs`，实现逐键独立弹簧弹出、组合键拆分与超宽平滑左移渐隐（预览与导出一致）。
3. 重写 `KeyboardTab.tsx` 为莱卡 `.jk-ed-card` 面板：2×3 预设卡片仅展示微型示例键帽与预设名（不含小字介绍）；保留曲线、按键大小、显示区最大宽度、停留时长、位置与字体/行为全量调节。
4. 修复 `crates/project/src/keyboard.rs` 对历史 `0.8s` 默认旧工程的迁移兼容，确保 `cap-project` 35/35 全通过。
5. 通过 `cap-rendering` 7/7、`export_typescript_bindings` 1/1、Biome 0 错误、卫生守卫 4/4、本地化 0 错配、`tsc` 0 错误、DOM 357/357，并完成签名构建、严格验签、6 二进制 SHA-256 一致性校验、原子安装与后台启动。

## 遗留与边界

- 保留未跟踪原型目录 `ui-drafts-2026-11/` 供用户随时查阅。
- 真实录屏/导出画面的仿真键帽视觉观感与手感待用户在实机应用中直接体验验收。
