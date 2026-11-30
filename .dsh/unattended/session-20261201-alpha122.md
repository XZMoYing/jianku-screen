# 会话日志：2026-12-01 alpha.122（720p/1x 居中、菜单动效统一、主界面示意防消失）

- 时间：2026-12-01（Asia/Shanghai）
- 分支：`rewrite/cap-foundation`
- 冻结提交：`85d3a68`（标签 `next-v0.2.0-alpha.122-candidate`）
- 安装版本：`0.2.0-alpha.122` / `2026.122.0`（`/Applications/Jianku Screen Next.app`，PID `99911`）
- 回滚版本：`0.2.0-alpha.121` / `2026.121.0`（`/Applications/.jianku-next-update-p79OAt/previous.app`）
- 签名：`JiankuLocalSign`（`H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"`）

## 完成内容

1. 修复 `.jk-motion-text` 基线偏下及 `Player.tsx` 中 `720p` 与 `1x` 触发器的横纵居中对齐。
2. 统一全局弹出菜单交互：窄触发器 `KSelect`（`720p` / `1x` / `AspectRatioSelect`）补齐 `sameWidth={false}` 与 `gutter={6}` 消除 `floating-ui` 跳动，升级 `.jk-menu-surface` 为 `150ms` 单轨干脆进出场并支持向上展开（`data-side="top"`），清除 `FrameButton` / `ClipTrack` 的 Tailwind 双动画冲突。
3. 修复主界面 `CaptureStage` 示意画布偶发消失：在 `frame-worker.ts` 补齐 WebGPU NV12 缓存，在 `CaptureStage.tsx` 补齐 `schedule()` 防丢队列、`420ms` 过渡尾重绘、聚焦/可见性重绘与 `1500ms` 静默保活重绘。
4. 通过 Biome 0 错误、卫生守卫 4/4、本地化 0 错配、`tsc` 0 错误、DOM 357/357，并完成签名构建、严格验签、6 二进制 SHA-256 比对、原子安装与后台启动。
