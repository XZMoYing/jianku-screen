# 2026-12-01 alpha.123 验收：清除弹窗双层边框毛刺、纯平移干脆动效与 720p/1x 光学居中

## 1. 交付版本与构建身份

- 版本：`0.2.0-alpha.123`（`CFBundleVersion: 2026.123.0`）
- 冻结提交：`82355ea`（标签 `next-v0.2.0-alpha.123-candidate`）
- 签名：`JiankuLocalSign`（`ABA7E0BD3DCC33AAC18042D416FBE9D78E588D93`，登录钥匙串固定签名，Designated Requirement 一致，权限无感延续）
- 安装路径：`/Applications/Jianku Screen Next.app`（后台已启动，PID `26933`）
- 回滚路径：`/Applications/.jianku-next-update-kcBslW/previous.app`（`0.2.0-alpha.122` / `2026.122.0`；已清理更早的 `alpha.121` 备份）

## 2. 变更摘要

1. **根除所有下拉菜单双层边框 / 内阴影毛刺**
   - 在 [`expressive.css`](../../../next/cap/apps/desktop/src/styles/expressive.css) 为 `.jk-menu-surface [role="listbox"]` 与 `.jk-menu-surface [role="menu"]` 清零内层 `border`、`border-radius`、`background`、`backdrop-filter` 与 `box-shadow`，彻底消除此前外层 `PopperContent` 与内层 `KSelect.Listbox` 叠画双层圆角框和底部提示横线处毛刺缺口的问题。
   - 精简 `.jk-menu-surface` 为干净单线细描边 + 中性柔和悬浮影（去除红边 `--jk-rim-sapphire` 内阴影）。
2. **去除 WebKit `scale()` 合成层收尾像素跳动并清零双动画**
   - 将 `.jk-menu-surface` 进出场动画改为纯 `opacity + translate3d`（`140ms` 进场、`100ms` 退场，去除 `scale(0.985)`），避免 WKWebView 在 `backdrop-filter` 合成层结束缩放时出现收尾抖动。
   - 清除 [`PresetsDropdown.tsx`](../../../next/cap/apps/desktop/src/routes/editor/PresetsDropdown.tsx) 与截图编辑器 5 个弹窗（`RoundingPopover` / `PaddingPopover` / `BorderPopover` / `ShadowPopover` / `AnnotationConfig`）残留的 Tailwind `animate-in`/`zoom-in-95`/`slide-in-from-left-1` 冲突类。
3. **修复 `720p` / `1x` 光学居中与列表紧凑间距**
   - [`Player.tsx`](../../../next/cap/apps/desktop/src/routes/editor/Player.tsx) 中 `720p` 与 `1x` 触发器由带偏下基线的 `font-mono`（SF Mono）切换为无衬线 `tabular-nums`，`720p` 使用光学对称内边距 `pl-3 pr-2`，`1x` 下拉项同步居中；`.jk-chip-btn` 去除不对称顶高光 `--jk-rim`。
   - [`ui.tsx`](../../../next/cap/apps/desktop/src/routes/editor/ui.tsx) 修正 `MenuItemList` 类名顺序（默认 `space-y-0.5` 在前、`props.class` 在后），使 9 项清晰度列表紧凑排布不再顶出底边。

## 3. 自动化与安装包验证记录

| 检查项 | 结果 | 备注 |
| --- | --- | --- |
| `bunx biome check` | **0 错误** | 10 个改动文件全通过 |
| `node --test scripts/jianku-hygiene.test.mjs` | **4/4 通过** | 三层样式、无重复顶层选择器、无旧紫、Markdown 相对链接完整 |
| `node scripts/jianku-localization-audit.mjs` | **0 错配** | 占位符一致 |
| `bunx tsc --noEmit` | **0 错误** | 全前端类型通过 |
| `vitest run --config vitest.interface.config.ts` | **21/21 文件，357/357 用例通过** | 全套界面与交互单测通过 |
| `codesign --verify --deep --strict` + DR | **通过** | `certificate root = H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"` |
| 6 个核心二进制 SHA-256 一致性 | **6/6 一致** | 安装包与源码构建产物逐一比对一致 |

## 4. 覆盖边界与待实机观察项

- 下拉菜单边缘锐利度、`720p`/`1x` 光学居中与展开收起顺滑度，需用户在 `/Applications/Jianku Screen Next.app` 中直接目视与交互确认。
