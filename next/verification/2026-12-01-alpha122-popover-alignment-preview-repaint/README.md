# 2026-12-01 alpha.122 验收：720p/1x 居中与菜单动效统一、主界面示意画布防消失加固

## 1. 交付版本与构建身份

- 版本：`0.2.0-alpha.122`（`CFBundleVersion: 2026.122.0`）
- 冻结提交：`85d3a68`（标签 `next-v0.2.0-alpha.122-candidate`）
- 签名：`JiankuLocalSign`（`ABA7E0BD3DCC33AAC18042D416FBE9D78E588D93`，登录钥匙串固定签名，Designated Requirement 一致，权限无感延续）
- 安装路径：`/Applications/Jianku Screen Next.app`（后台已启动，PID `99911`）
- 回滚路径：`/Applications/.jianku-next-update-p79OAt/previous.app`（`0.2.0-alpha.121` / `2026.121.0`；已清理更早的 `alpha.120` 备份）

## 2. 变更摘要

1. **修复 `720p` 与 `1x` 文字未居中**
   - 在 [`expressive.css`](../../../next/cap/apps/desktop/src/styles/expressive.css) 将 `.jk-motion-text` 从 `display: inline-block; padding: 1px 0; vertical-align: bottom;` 修正为 `display: inline-flex; align-items: center; justify-content: center; line-height: 1.25; vertical-align: middle;`，并为内部字形轨道补齐 `justify-content: inherit`，消除垂直偏下毛刺。
   - 在 [`Player.tsx`](../../../next/cap/apps/desktop/src/routes/editor/Player.tsx) 修正清晰度触发器（`justify-center` + `inline-flex items-center justify-center leading-none`，并加上与智能字幕一致的旋转箭头过渡）和倍速触发器（`inline-flex items-center justify-center leading-none`）。
2. **统一所有弹出选项卡动效，根治拖沓与抖动（对齐智能字幕下拉交互）**
   - 为窄触发器宽菜单的 Kobalte `KSelect`（[`Player.tsx`](../../../next/cap/apps/desktop/src/routes/editor/Player.tsx) 清晰度与倍速、[`AspectRatioSelect.tsx`](../../../next/cap/apps/desktop/src/routes/editor/AspectRatioSelect.tsx) 画幅比例）显式设置 `sameWidth={false}` 与 `gutter={6}`，避免 Kobalte 默认 `sameWidth: true` 与 `min-w-60`/`w-24` 冲突引起 `floating-ui` 帧间跳动；清晰度菜单采用 `placement="bottom-end"` 与 `max-h-[min(460px,calc(100vh-140px))]`。
   - 升级 [`expressive.css`](../../../next/cap/apps/desktop/src/styles/expressive.css) 的 `.jk-menu-surface` 为单轨干脆过渡（`150ms cubic-bezier(0.2, 0, 0, 1)` 进场、`110ms` 退场），使用 Kobalte 动态锚点 `transform-origin` 并区分向上展开（`data-side="top"`）与向下展开方向。
   - 清理 [`ui.tsx`](../../../next/cap/apps/desktop/src/routes/editor/ui.tsx) 覆盖动态原点的静态 `origin-*` 类，并移除 [`FrameButton.tsx`](../../../next/cap/apps/desktop/src/routes/editor/FrameButton.tsx) 与 [`ClipTrack.tsx`](../../../next/cap/apps/desktop/src/routes/editor/Timeline/ClipTrack.tsx) 上残留的 Tailwind `animate-in`/`zoom-in-95` 双动画冲突。
3. **根治主界面「画面示意」偶发消失（点击播放才恢复）**
   - 在 [`frame-worker.ts`](../../../next/cap/apps/desktop/src/utils/frame-worker.ts) 补齐 WebGPU NV12 路径的最后一帧缓存（`lastNv12FrameData` / `lastWebGpuFormat`），使 `repaint` 在 RGBA 与 NV12 两条 WebGPU 管线上均可靠生效。
   - 在 [`CaptureStage.tsx`](../../../next/cap/apps/desktop/src/components/CaptureStage.tsx) 为 `schedule()` 增加 `rescheduleNeeded` 并发防丢队列；在 `ResizeObserver` 触发即时 + `120ms` + `420ms`（覆盖 `380ms` `--jk-spatial` 展开录制库过渡）多节点重绘，并接入 `transitionend`、`window.focus`、`pageshow`、`visibilitychange` 与静默状态 `1500ms` 轻量保活重绘（仅复绘 Worker 内存缓存帧，零 Rust 渲染开销），防止 macOS WKWebView 回收静默 `OffscreenCanvas` 纹理。

## 3. 自动化与安装包验证记录

| 检查项 | 结果 | 备注 |
| --- | --- | --- |
| `bunx biome check` | **0 错误** | 9 个改动文件全通过 |
| `node --test scripts/jianku-hygiene.test.mjs` | **4/4 通过** | 三层样式、无重复顶层选择器、无旧紫、Markdown 相对链接完整 |
| `node scripts/jianku-localization-audit.mjs` | **0 错配** | 占位符一致 |
| `bunx tsc --noEmit` | **0 错误** | 全前端类型通过 |
| `vitest run --config vitest.interface.config.ts` | **21/21 文件，357/357 用例通过** | 全套界面与交互单测通过 |
| `codesign --verify --deep --strict` + DR | **通过** | `certificate root = H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"` |
| 6 个核心二进制 SHA-256 一致性 | **6/6 一致** | 安装包与源码构建产物逐一比对一致 |

## 4. 覆盖边界与待实机观察项

- `720p` / `1x` 居中视觉、菜单弹出跟手度以及主界面展开录制库/切换窗口后示意画面的长期稳定性，需用户在 `/Applications/Jianku Screen Next.app` 中实际交互验收。
