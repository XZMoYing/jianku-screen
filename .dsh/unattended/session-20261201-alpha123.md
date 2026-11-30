# 会话日志：2026-12-01 alpha.123（弹窗双层边框毛刺清零、纯平移动效与 720p/1x 光学居中）

- 时间：2026-12-01（Asia/Shanghai）
- 分支：`rewrite/cap-foundation`
- 冻结提交：`82355ea`（标签 `next-v0.2.0-alpha.123-candidate`）
- 安装版本：`0.2.0-alpha.123` / `2026.123.0`（`/Applications/Jianku Screen Next.app`，PID `26933`）
- 回滚版本：`0.2.0-alpha.122` / `2026.122.0`（`/Applications/.jianku-next-update-kcBslW/previous.app`）
- 签名：`JiankuLocalSign`（`H"aba7e0bd3dcc33aac18042d416fbe9d78e588d93"`）

## 完成内容

1. 在 `expressive.css` 清零 `.jk-menu-surface [role="listbox"]` / `[role="menu"]` 内层边框、圆角、模糊与阴影，彻底解决外层 `PopperContent` 与内层列表叠画双层玻璃框导致的圆角与底栏毛刺。
2. 精简 `.jk-menu-surface` 为干净单线细框与中性悬浮影，去掉 `scale(0.985)` 改为纯 `opacity + translate3d`（`140ms` 进 / `100ms` 出），并清除 `PresetsDropdown` 与截图编辑器 5 个弹窗残留的 Tailwind 双动画类。
3. 修正 `MenuItemList` 类名合并顺序（`space-y-0.5` 默认紧凑间距），并将 `720p` 与 `1x` 触发器切换为无衬线 `tabular-nums` + 光学对称边距，实现横纵居中。
4. 通过 Biome 0 错误、卫生守卫 4/4、本地化 0 错配、`tsc` 0 错误、DOM 357/357，并完成签名构建、严格验签、6 二进制 SHA-256 比对、原子安装与后台启动。
