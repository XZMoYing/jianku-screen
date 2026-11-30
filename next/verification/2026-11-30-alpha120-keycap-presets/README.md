# 2026-11-30 alpha.120 验收：6 套仿真 3D 键帽预设 + 独立弹簧物理与左移传送带

## 1. 交付版本与构建身份

- 版本：`0.2.0-alpha.120`（`CFBundleVersion: 2026.120.0`）
- 冻结提交：`263d248`（标签 `next-v0.2.0-alpha.120-candidate`）
- 签名：`JiankuLocalSign`（`ABA7E0BD3DCC33AAC18042D416FBE9D78E588D93`，登录钥匙串固定签名，与 `alpha.113–119` Designated Requirement 完全一致，TCC 权限无感延续）
- 安装路径：`/Applications/Jianku Screen Next.app`（后台已启动，PID `57275`）
- 回滚路径：`/Applications/.jianku-next-update-dOXTOA/previous.app`（`0.2.0-alpha.119` / `2026.119.0`；已清理更早的 `alpha.118` 备份）

## 2. 变更摘要

1. **6 套仿真 3D 键帽材质全量实装（默认 `sapphire-glass` 柔雾液态玻璃）**
   - 新增 Instanced 3D 键帽 WGSL 着色器 [`keycap.wgsl`](../../../next/cap/crates/rendering/src/shaders/keycap.wgsl)（支持最多 24 枚同屏键帽、底部投影、暗轴氛围辉光、3D 键帽斜边裙脚渐变、内凹顶面盘与高光、莱卡红点指示灯与左侧边缘渐隐遮罩）。
   - 重写渲染层 [`keyboard.rs`](../../../next/cap/crates/rendering/src/layers/keyboard.rs)：完整支持 `sapphire-glass`（柔雾液态玻璃，默认）、`pbt-mech`（PBT 客制化机械）、`mac-scissor`（Mac 剪刀脚薄膜）、`leica-alu`（莱卡阳极石墨铝）、`cream-sa`（温润奶白 SA 球帽）、`smoked-rgb`（黑透烟熏透光轴），预览与导出管线复用同一确定性渲染实现。
2. **独立逐键弹簧弹出 + 超宽流畅左移传送带**
   - 采用确定性解析欠阻尼弹簧公式 `eval_spring`（`crisp` / `balanced` / `bouncy`），每个按键保有独立弹出时刻与物理回弹轨迹，快打不会打断前一个键的放大回弹，拖动时间线和视频导出帧级一致。
   - 组合键（如 `⌘⇧4`）拆分为独立仿真键帽并错峰弹出；横向超出 `maxWidth` 时整行通过平滑左移推入视口并在左缘自然渐隐。
3. **默认参数与完整可调面板（预设卡仅展示名称与示例键帽）**
   - 工程配置 [`configuration.rs`](../../../next/cap/crates/project/src/configuration.rs)、前端状态 [`keyboard.ts`](../../../next/cap/apps/desktop/src/store/keyboard.ts) 与生成的 [`tauri.ts`](../../../next/cap/apps/desktop/src/utils/tauri.ts) 新增 `preset` / `springCurve` / `maxWidth`，默认配置对齐用户实测值：`preset = "sapphire-glass"`、`springCurve = "bouncy"`（Q弹果冻）、`size = 45`（45px）、`maxWidth = 600`（600px）、`lingerDuration = 3.0`（3.0s），所有参数均可自由调整。
   - 编辑器面板 [`KeyboardTab.tsx`](../../../next/cap/apps/desktop/src/routes/editor/KeyboardTab.tsx) 与 [`expressive.css`](../../../next/cap/apps/desktop/src/styles/expressive.css) 升级为莱卡 `.jk-ed-card` 布局；2×3 预设网格仅显示微型仿真 `⌘` + `K` 键帽样式与预设名称，无底部小字说明。
   - 旧工程迁移兼容：[`crates/project/src/keyboard.rs`](../../../next/cap/crates/project/src/keyboard.rs) 在迁移历史未持久化 `lingerDuration` 的旧工程时自动识别历史 `0.8s` 默认值，保证既有 `.cap` 工程时间线与样式不被破坏。

## 3. 自动化与安装包验证记录

| 检查项 | 结果 | 备注 |
| --- | --- | --- |
| `cargo test -p cap-project keyboard` | **35/35 通过** | 含旧工程 `0.8s` 迁移与裁剪测试 |
| `cargo test -p cap-rendering layers::keyboard` | **7/7 通过** | 含欠阻尼弹簧超调回弹、快打独立计时与超宽左移、组合键拆分、字幕避让 |
| `cargo test --lib export_typescript_bindings` | **1/1 通过** | 自动同步 `tauri.ts` |
| `bunx biome check` | **0 错误** | 涉及 5 个前端/配置文件 |
| `node --test scripts/jianku-hygiene.test.mjs` | **4/4 通过** | 三层样式、无重复顶层选择器、无旧紫、Markdown 相对链接完整 |
| `node scripts/jianku-localization-audit.mjs` | **0 错配** | 占位符校验全通过，`en.json` 补齐 15 条翻译 |
| `bunx tsc --noEmit` | **0 错误** | 全前端类型通过 |
| `vitest run --config vitest.interface.config.ts` | **21/21 文件，357/357 用例通过** | 全套编辑器与界面交互测试 |
| `codesign --verify --deep --strict` + DR | **通过** | `certificate root = H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"` |
| 6 个核心二进制 SHA-256 一致性 | **6/6 一致** | `Jianku Screen Next` / `cap-muxer` / `cap-exporter` / `cap-cli` / `jianku-android-capture` / `jianku-device-capture` |

## 4. 覆盖边界与待实机观察项

- 上述验证覆盖 Rust 渲染物理单元测试、TS 类型/DOM 测试与严格验签安装；**真实录屏后的编辑器实时预览视觉质感、快打节奏与导出视频最终观感需用户在 `/Applications/Jianku Screen Next.app` 中直接体验验收**，不将单元测试代替主观实机观感。
