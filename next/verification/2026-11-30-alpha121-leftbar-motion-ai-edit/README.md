# 2026-11-30 alpha.121 验收：左栏滚动与全分类动效统一、字幕切换动效、AI 剪辑（大模型 API + Cap CLI 协同）

## 1. 交付版本与构建身份

- 版本：`0.2.0-alpha.121`（`CFBundleVersion: 2026.121.0`）
- 冻结提交：`0f6b11d`（标签 `next-v0.2.0-alpha.121-candidate`）
- 签名：`JiankuLocalSign`（`ABA7E0BD3DCC33AAC18042D416FBE9D78E588D93`，登录钥匙串固定签名，Designated Requirement 一致，权限无感延续）
- 安装路径：`/Applications/Jianku Screen Next.app`（后台已启动，PID `76870`）
- 回滚路径：`/Applications/.jianku-next-update-RrRtV2/previous.app`（`0.2.0-alpha.120` / `2026.120.0`；已清理更早的 `alpha.119` 备份）

## 2. 变更摘要

1. **修复左栏无法上下滑动**
   - 在 [`expressive.css`](../../../next/cap/apps/desktop/src/styles/expressive.css) 新增 `.jk-motion-content.jk-motion-fill`（`flex: 1 1 0%; min-height: 0; overflow: hidden; gap: 0`）。
   - 在 [`ClipsSidebar.tsx`](../../../next/cap/apps/desktop/src/routes/editor/ClipsSidebar.tsx) 将滚动容器（`custom-scroll overscroll-contain flex-1 min-h-0 overflow-x-hidden overflow-y-auto`）统一外置到 `<MotionSwitch>` 之外（与右栏 `ConfigSidebar` 对齐），确保「素材」6 个子页、「书签」与「AI 剪辑」全部支持顺畅上下滚动。
2. **统一左栏全部切换过渡动画（含「视频 ↔ 音频」）**
   - 将原先独立于 `<MotionSwitch>` 外用 CSS `hidden` 控制的 `video` 分类合并纳入同一个 `<MotionSwitch kind="subpage" order={materialTabOrder}>`，消除此前「视频 ↔ 音频」无动画而其他分类有动画的不一致。
   - 顶部「素材 / 书签 / AI 剪辑」三段切换同样统一接入方向性 `<MotionSwitch kind="subpage" order={leftPanelOrder}>`。
3. **补齐智能字幕本地与云端切换过渡动画**
   - 在 [`CaptionsTab.tsx`](../../../next/cap/apps/desktop/src/routes/editor/CaptionsTab.tsx) 中，将「本地模型 ↔ 云端 API」的配置区、操作按钮区以及「豆包大模型 ↔ 通义千问 ↔ OpenAI 兼容」切换全部接入 `<MotionSwitch kind="subpage">` 与 `<MotionText>`。
4. **新增「AI 剪辑」页签（融合 DogSC 体验 + Cap 上游 CLI 工程协议）**
   - Rust 后端新建 [`ai_edit.rs`](../../../next/cap/apps/desktop/src-tauri/src/ai_edit.rs) 并持久化配置至 [`general_settings.rs`](../../../next/cap/apps/desktop/src-tauri/src/general_settings.rs)，导出 4 个 Tauri 命令：
     - `get_ai_edit_environment`：检测 `jianku` CLI 安装态、内置 `cap-cli` 路径及本机 `codex` / `claude` CLI。
     - `run_ai_edit_with_api`：支持 DeepSeek / 通义千问 / 豆包 Ark / OpenAI / 本地 Ollama 等 OpenAI 兼容接口，将工程上下文、字幕与书签提交给模型生成结构化 JSON 剪辑计划（裁剪片段、调速、自动/手动缩放、3D 运镜、文字标题、转场、6 套 3D 键帽预设、背景圆角阴影、音频增强/自动响度、光标、字幕、按字幕自动精简长停顿、按书签自动聚焦缩放）并安全校验应用。
     - `run_ai_edit_with_cli_agent`：基于 `jianku` / 内置 `cap-cli` 的 `project inspect` / `project config get|set` / `project validate` 协议直接调用本地 `Codex` 或 `Claude Code` 读写当前工程，执行前备份并在配置校验失败时自动回滚。
     - `load_project_config_from_disk`：支持外部终端用 CLI 修改后一键热加载回编辑器实时预览。
   - 前端新建 [`AiEditPanel.tsx`](../../../next/cap/apps/desktop/src/routes/editor/AiEditPanel.tsx)（按需懒加载接入 `ClipsSidebar` 顶部「AI 剪辑」分类），内置快捷指令 Chips、自然语言输入框（`⌘ + Enter`）、执行记录与 **`⌘Z` 一步撤销按钮**。

## 3. 自动化与安装包验证记录

| 检查项 | 结果 | 备注 |
| --- | --- | --- |
| `cargo test --lib ai_edit` | **2/2 通过** | JSON 代码块提取、时间线裁剪/调速/转场/书签缩放/键帽预设应用 |
| `cargo test --lib general_settings` | **12/12 通过** | 新增 `ai_edit` 持久化字段向后兼容 |
| `cargo test --lib export_typescript_bindings` | **1/1 通过** | 自动同步 `tauri.ts` |
| `bunx biome check` | **0 错误** | 涉及 7 个前端/配置文件 |
| `node --test scripts/jianku-hygiene.test.mjs` | **4/4 通过** | 三层样式、无重复顶层选择器、无旧紫、Markdown 相对链接完整 |
| `node scripts/jianku-localization-audit.mjs` | **0 错配** | `en.json` 补齐 55 条英文翻译 |
| `bunx tsc --noEmit` | **0 错误** | 全前端类型检查通过 |
| `vitest run --config vitest.interface.config.ts` | **21/21 文件，357/357 用例通过** | 含 `ClipsSidebar.identity.test.tsx` 全部 8 项 |
| `codesign --verify --deep --strict` + DR | **通过** | `certificate root = H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"` |
| 6 个核心二进制 SHA-256 一致性 | **6/6 一致** | 安装包与源码构建产物逐一比对一致 |

## 4. 覆盖边界与待实机观察项

- 左栏滚动流畅度、各页签切换动画手感以及真实 API Key / 本机 Codex / Claude Code 在真实工程上的自然语言剪辑效果，需用户在已安装的 `/Applications/Jianku Screen Next.app` 中实际交互体验验收。
