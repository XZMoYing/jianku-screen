# 2026-10-27：完整中文与跨平台无人值守队列

2026-12-26 Windows 系统音频、开场视频播放已修复相关代码并完成本机局部验证。Windows 实机回环和低配机播放待验。导出优化与向导转场仅做提案，未接入。见[本轮日志](session-20261226-audio-welcome.md)。

2026-12-25 窗口与截图专项已实现并本地验证。主窗采用原生边框并移除悬停抢焦，激活向导加入快捷键，截图接入光标采集、共用静态画面配置与区域马赛克和模糊。窗口实机层级、系统光标采集和跨平台打包仍待验。见[本轮日志](session-20261225-window-screenshot.md)。

2026-12-04 已更新新版界面的 Logo 配色和打包资产。双画框与折带改用石墨灰，左框内沿用朱红，底板用暖白。深浅底的 16px／32px 预览、1024px 透明轮廓、打包图标复现和无人值守基线检查均通过。下次打包时生效。见 [品牌资产记录](../../assets/branding/jianku-next-branding.md)。

2026-12-01 alpha.125（`2026.125.0`，冻结 `aaf1778`，标签 `next-v0.2.0-alpha.125-candidate`）已由 `JiankuLocalSign` 固定签名安装并后台启动，alpha.124 保留为回滚（`/Applications/.jianku-next-update-sMdRUR/previous.app`）。本版彻底重写主界面预览舞台（移除 WKWebView 下易坍缩的 `container-type: size` 与 `cqw/cqh`，静息态使用原生 PNG Blob `<img>`）、修复设备与声音长名称左侧截断并加右侧渐隐遮罩、汉化「添加轨道」悬浮默认提示、新增剪映专业版同款 `⌘C/⌘V` 元素复制粘贴与 `⌘⇧C/⌘⇧V` 属性批量粘贴、为主视频轨新增虚拟化画面缩略图条+音频波形、为缩放（13 套）与 3D 运镜（12 套）新增可视化 SVG 动画曲线选择器并完整保留 GPU 动态模糊适配，同时优化编辑页全屏预览进入/退出卡顿。config 3/3、hygiene 4/4、本地化 0 错配、`tsc` 0 错误、DOM 357/357、`timeline-clipboard` 5/5、`three-d` 95/95、`preview-fullscreen` 8/8、Rust `zoom_spring` 曲线与动态模糊单测、`export_typescript_bindings` 与严格验签/六二进制一致全部通过。证据 `next/verification/2026-12-01-alpha125-preview-rewrite-filmstrip-clipboard-curves/`。

2026-12-01 alpha.124（`2026.124.0`，冻结 `5708d21`，标签 `next-v0.2.0-alpha.124-candidate`）已由 `JiankuLocalSign` 固定签名安装并后台启动，alpha.123 保留为回滚（`/Applications/.jianku-next-update-FoarXG/previous.app`）。本版修复编辑页左栏「音频」触发整页 `<Suspense>` 重载闪屏、将编辑页与首页右侧栏 `<MotionSwitch>` 统一为 `kind="subpage"` 消除切页掉帧、修复背景「网格」第二行错位并将 `pattern-*` 缩略图改为 `224×140` 无损局部细节放大、用 `@property --jk-controls-height` 与 `<MotionSwitch>`/`.jk-disclosure-collapse` 统一主界面「窗口」及全部底栏展开过渡、将首页 `CaptureStage` 改为持久位图 2D `<canvas>` + 原生 `onFocusChanged` 根治缩小切窗返回偶发白灰屏，并修复键盘显示开始/消失时间不随轨道裁剪、数值编辑和停留时长滑块变化的问题。config 3/3、hygiene 4/4、本地化 0 错配、Biome 0 错误、`tsc` 0 错误、DOM 357/357、`keyboard-timing` 20/20、Rust `layers::keyboard` 8/8、`background_materials` 1/1 与严格验签/六二进制一致全部通过。证据 `next/verification/2026-12-01-alpha124-ui-preview-keyboard-timing/`。

2026-12-01 alpha.123（`2026.123.0`，冻结 `82355ea`，标签 `next-v0.2.0-alpha.123-candidate`）已由 `JiankuLocalSign` 固定签名安装并后台启动，alpha.122 保留为回滚（`/Applications/.jianku-next-update-kcBslW/previous.app`）。本版清零 `.jk-menu-surface [role="listbox"]` / `[role="menu"]` 内层叠画双层边框与阴影毛刺，精简 `.jk-menu-surface` 为干净单线细框 + 中性柔和悬浮影与纯 `opacity + translate3d`（`140ms`/`100ms`，去 `scale()` 跳变），清除 `PresetsDropdown` 与截图编辑器 5 个弹窗残留双动画，并修正 `MenuItemList` 紧凑间距顺序及 `720p`/`1x` 无衬线光学居中。Biome 0 错误、样式卫生 4/4、本地化占位符 0 错配、`tsc` 0 错误、DOM 357/357 与严格验签/六二进制一致全部通过。证据 `next/verification/2026-12-01-alpha123-clean-menu-surface/`。

2026-12-01 alpha.122（`2026.122.0`，冻结 `85d3a68`，标签 `next-v0.2.0-alpha.122-candidate`）已由 `JiankuLocalSign` 固定签名安装并后台启动，alpha.121 保留为回滚（`/Applications/.jianku-next-update-p79OAt/previous.app`）。本版修复 `.jk-motion-text` 基线偏下及编辑器 `720p` / `1x` 居中对齐，为窄触发器 `KSelect`（清晰度/倍速/画幅比例）补齐 `sameWidth={false}` 与 `gutter={6}` 消除 `floating-ui` 跳动，统一 `.jk-menu-surface` 为单轨 `150ms` 干脆进出场并清理 `FrameButton` / `ClipTrack` 双动画冲突；同时补齐 `frame-worker.ts` WebGPU NV12 帧缓存与 `CaptureStage.tsx` 并发防丢、过渡尾/聚焦/静默保活重绘，根治主界面示意画布偶发消失。Biome 0 错误、样式卫生 4/4、本地化占位符 0 错配、`tsc` 0 错误、DOM 357/357 与严格验签/六二进制一致全部通过。证据 `next/verification/2026-12-01-alpha122-popover-alignment-preview-repaint/`。

2026-11-30 alpha.121（`2026.121.0`，冻结 `0f6b11d`，标签 `next-v0.2.0-alpha.121-candidate`）已由 `JiankuLocalSign` 固定签名安装并后台启动，alpha.120 保留为回滚（`/Applications/.jianku-next-update-RrRtV2/previous.app`）。本版修复左栏面板无法上下滑动、统一左栏「视频 ↔ 音频」等 6 类素材与顶部三段切页过渡动画、补齐智能字幕「本地模型 ↔ 云端 API」与云端服务商切换过渡动画，并在左栏顶部新增「AI 剪辑」页签（融合 DogSC 自然语言剪辑与 Cap 上游 CLI 工程协议，支持 DeepSeek/千问/豆包/OpenAI/Ollama API 与本机 Codex/Claude Code + `jianku` CLI 协同、磁盘热加载与 `⌘Z` 一步撤销）。Rust `ai_edit` 2/2、`general_settings` 12/12、`export_typescript_bindings` 1/1、Biome 0 错误、样式卫生 4/4、本地化占位符 0 错配、`tsc` 0 错误、DOM 357/357 与严格验签/六二进制一致全部通过。证据 `next/verification/2026-11-30-alpha121-leftbar-motion-ai-edit/`。

2026-11-30 alpha.120（`2026.120.0`，冻结 `263d248`，标签 `next-v0.2.0-alpha.120-candidate`）已由 `JiankuLocalSign` 固定签名安装并后台启动，alpha.119 保留为回滚（`/Applications/.jianku-next-update-dOXTOA/previous.app`）。本版在预览与导出渲染管线实装全部 6 套仿真 3D 键帽质感预设（默认 `sapphire-glass` 柔雾液态玻璃）、独立逐键解析弹簧弹出（默认 `bouncy` Q弹果冻）与超宽平滑左移渐隐传送带，默认按键大小 `45px`、显示区最大宽度 `600px`、停留时长 `3.0s` 且全部可调；编辑器 `KeyboardTab` 预设卡仅展示名称与微型示例键帽（无底部小字介绍），并兼容历史 `0.8s` 旧工程迁移。Rust `cap-project` 35/35、`cap-rendering` 7/7、`export_typescript_bindings` 1/1、Biome 0 错误、样式卫生 4/4、本地化占位符 0 错配、`tsc` 0 错误、DOM 357/357 与严格验签/六二进制一致全部通过。证据 `next/verification/2026-11-30-alpha120-keycap-presets/`。

2026-11-30 alpha.119（`2026.119.0`，冻结 `403e68a`，标签 `next-v0.2.0-alpha.119-candidate`）已由 `JiankuLocalSign` 固定签名安装并后台启动，alpha.118 保留为回滚（`/Applications/.jianku-next-update-LeLszM/previous.app`）。本版完成常驻可拖拽左侧栏（内置素材/书签切换、右栏同款胶囊折展动效与 `<MotionText>`）、修复全局 Tooltip 浅底白字对比度问题、去除弹出菜单双动画抖动、修复预览清晰度菜单截断、为缩放锁定横幅与元素标签补齐出现/消失过渡、`快捷键显示`→`键盘操作显示`，并新增云端字幕 API（豆包 Flash / 通义千问 `qwen3-asr-flash` / OpenAI 兼容）。另在 `ui-drafts-2026-11/keycap-presets-lab.html` 交付 6 套仿真键盘按键交互设计稿待用户确认后合入。Biome 0 错误、样式卫生 4/4、本地化占位符 0 错配、`tsc` 0 错误、`editor-layout` 7/7、DOM 357/357、Rust `cloud_asr` 4/4 + `general_settings` 12/12 与严格验签/六二进制一致全部通过。证据 `next/verification/2026-11-30-alpha119-leftbar-popovers-cloud-asr/`。

2026-11-28 alpha.118（`2026.118.0`，冻结 `ee7c9e7`，标签 `next-v0.2.0-alpha.118-candidate`）已由 `JiankuLocalSign` 固定签名安装并后台启动，alpha.117 保留为回滚（`/Applications/.jianku-next-update-5DL6MT/previous.app`）。本版统一剪辑面板与声音面板 Leica 视觉原语（`.jk-ed-card` / `.jk-ed-icon-tile` / `.jk-ed-seg` / `.jk-ed-tile` / `.jk-ed-nudge`）：重构声音面板分区与三张人声增强卡、修复降噪描述与声道未汉化、统一 EQ 滑块与同步偏移及音频素材库、替换片段属性手写假开关、统一素材侧栏/转场/形状/图片/文字/遮罩/3D 面板并清零遮罩旧蓝色。Biome 0 错误、样式卫生 4/4、本地化占位符 0 错配、`tsc` 0 错误、DOM 357/357 与严格验签/六二进制一致全部通过。证据 `next/verification/2026-11-28-alpha118-editor-ui-unification/`。

2026-11-27 alpha.117（`2026.117.0`，冻结 `7e061c0`）已签名、归档、安装并启动，alpha.114 为回滚。剪辑逻辑与面板同包交付，合成工程验证片尾删除及末帧预览、跨轨分割及一步撤销、保存重开、选中转场的右侧类型和时长修改、移除，以及 45 帧成片。素材命令、属性切页与布局的 DOM 测试 357 项，前端逻辑 512 项，工程模型 216 项。证据见 `next/verification/2026-11-27-editor-workspace/`。

2026-11-27 alpha.114（`2026.114.0`，冻结 `9b55a42`，标签 `next-v0.2.0-alpha.114-candidate`）已由 `jianku.mjs` 自动以固定证书 `"JiankuLocalSign"` 签名安装，alpha.113 保留为回滚（`/Applications/.jianku-next-update-yVdN5k/previous.app`）。本版修复捕获来源黑色选中框点击与取消选择后的归属一致问题、为区域选择顶部工具条补齐统一圆形关闭「×」按钮并去除下方重复关闭钮、修正点击全选（⤢）后控制栏与顶部工具条重叠问题，并清除浮层模式菜单中的「实时模式」残余与旧蓝色类。`tsc` 0 错误、DOM 单测 21/21（353/353）、`jianku-hygiene.test.mjs` 4/4 与安装版严格验签/六二进制一致/后台启动全部通过。证据 `next/verification/2026-11-27-alpha114-source-and-area-overlay/`。

2026-11-27 alpha.113（`2026.113.0`，冻结 `9ff379f`，标签 `next-v0.2.0-alpha.113-candidate`）已采用登录钥匙串固定证书 `"JiankuLocalSign"`（`ABA7E0BD3DCC33AAC18042D416FBE9D78E588D93`）签名安装，alpha.112 保留为回滚（`/Applications/.jianku-next-update-ZkL1rE/previous.app`）。本版修复全部 14 项深度体验问题：首页默认预览空白、左侧栏目升降掉帧与元素重载、麦克风文案切换缺失滚动文字动效、演示放大倍率滑块统一、设置窗口阴影与圆角统一、导出完成毛刺、Material 3 Expressive 波纹导出进度环、导出资源检查弹窗全量汉化与去 Cap、录制库批量导出工程到新建文件夹，以及全设置页 Cap / Instant / Discord / 外部跳转与未汉化文案清零。`tsc` 0 错误、DOM 单测 21/21（353/353）、`general-settings` 14/14、`cap-utils` 12/12、`batch_export_projects` 1/1、`jianku-hygiene.test.mjs` 4/4 与安装版严格验签/六二进制一致/后台启动全部通过。证据 `next/verification/2026-11-27-alpha113-polish-and-signing/`。

2026-11-22 alpha.112（`2026.112.0`，冻结 `79c971f`，标签 `next-v0.2.0-alpha.112-candidate`）已打包安装，alpha.111 保留为回滚（`/Applications/.jianku-next-update-Pm0QkJ/previous.app`）。本版完成首页对照莱卡草稿逐项像素对齐（磨砂标题栏+品牌字标+明暗切换钮、去旧蓝紫图标、录屏内联红点、磨砂白 `✦ 播放动效`、外部 `ⓘ` + CNC 凹槽 `视频/截图`、无缝单框来源卡+深石墨黑激活态与右上角红灯、精简设备状态角标、3×3 壁纸外置标题、清零残留 `hideCurrentWindow`），并建立首页与编辑器统一栏位空间过渡动画（`--jk-spatial`，打开录制库/切换模式/非拖拽调整栏位平滑伸缩，仅拖拽分割条时 1:1 跟手）。`tsc` 0 错误、DOM 单测 21/21（353/353）、`jianku-hygiene.test.mjs` 4/4、本地化审计 0 占位符不匹配、安装版严格验签/六二进制一致/后台启动全部通过。证据 `next/verification/2026-11-22-alpha112-home-and-transitions/`。

2026-11-22 alpha.111（`2026.111.0`，冻结 `7e93374`，标签 `next-v0.2.0-alpha.111-candidate`）已打包安装，alpha.110 保留为回滚（`/Applications/.jianku-next-update-vapuca/previous.app`）。本版修复 `alpha.110` 上手反馈的全部 5 类出入：开关拇指飞出轨道、设置窗口隐藏主界面（改为普通独立窗口）、录制中悬浮灵动条按草稿重构并拓宽至 `432px`、编辑器迷你缩放滑块/右上角吸附按钮重叠/取景器舞台/时间线高对比卡片/工具栏静息边框与按压微光脉冲。`tsc` 0 错误、DOM 单测 21/21（353/353）、`fake_window` Rust 单测 19/19、`jianku-hygiene.test.mjs` 4/4 与安装版严格验签/六二进制一致/启动全部通过。证据 `next/verification/2026-11-22-alpha111-leica-fixes/`。

2026-11-22 alpha.110（`2026.110.0`，冻结 `4a592d6`，标签 `next-v0.2.0-alpha.110-candidate`）已打包安装，alpha.109 保留为回滚（`/Applications/.jianku-next-update-gURleg/previous.app`）。本版完成莱卡暗房 UI 统一重制、默认黑红配色（`graphite-vermilion` + 4 套精调预设 + 标题栏快捷切换点 + 清零残留蓝）、修复切换通道滑块左右回弹不对称与慢放闪现、全界面双层滚字 `MotionText` 与光学 LED `StatusLed`。`tsc` 0 错误、DOM 单测 21/21（353/353）、纯 TS 单测 89/89（787/787）、`jianku-hygiene.test.mjs` 4/4、`jianku-unattended-check.mjs` 与安装版严格验签/六二进制一致/启动全部通过；真实视觉手感与实机录屏仍待实机验收。证据 `next/verification/2026-11-22-alpha110-leica-ui/`。

2026-11-21 alpha.109（`2026.109.0`，冻结 `640aab6`，标签 `next-v0.2.0-alpha.109-candidate`）已打包安装，alpha.108 保留为回滚（`/Applications/.jianku-next-update-Gs4h7w/previous.app`）。本版全量集成 Cap `0.6.1–0.6.3`/`main`（录制防掉帧链路、光标拖动平滑对齐、坏配置备份、缩略滤波、GPU 屏幕超分增强、12 转场、保音高预览变速 `0.5x–3x`、Voice EQ + 去咔嗒声 + 硬切淡化、Turbo 并行 MP4 / GIF 画质与 5fps 480p / MP3 & WAV 音频导出、转写语气词与停顿一键清理、6 种图形/步骤标注轨道）与 DogSC `v0.2.0` 设计能力（BS.1770-4 自动响度平衡、GPU 摄像头美颜、时间线框选多段、时间尺保留选中）。8 crate `clippy -D warnings` 0 警告、`tsc` 0 错误、`jianku-unattended-check.mjs` 与安装版 5 组端到端合成导出（Turbo+增强 MP4 / 标准 MP4 / GIF / MP3 / WAV）全部通过；实机录屏掉帧复测、TCC 同步与视觉对照仍待实机验收。证据 `next/verification/2026-11-21-alpha109-upstream-sync/`。

2026-11-07 alpha.91 已安装，90 回滚。U25b1 字幕计时持久化修复（34e62e5/183d3c5）实际包重开通过：移动／两端裁剪后轨道与源母版一致并保留。证据 next/verification/2026-11-07-alpha91-caption-persistence。

2026-11-07 alpha.91 实际包 SRT 导出通过（含编辑后计时），证据 next/verification/2026-11-07-srt-export。

2026-11-07 alpha.91 实际包项目便携副本通过（自包含、无绝对路径、源工程未变、副本可打开），证据 next/verification/2026-11-07-portable-copy。

2026-11-07 alpha.91 实际包 VTT 导出通过（WEBVTT/点号毫秒/编辑后计时），证据 next/verification/2026-11-07-vtt-export。

2026-11-07 alpha.91 旧外置字幕兼容通过（无 captions 键旧工程从去扩展名同级 captions.json 迁移，旧文件只读），证据 next/verification/2026-11-07-legacy-captions。

2026-11-07 中文化与本土化源码批次：修复 15 文件 36 处明确未本地化文案（英文进中文界面/中文进英文界面），词典 zh+14/en+12，i18n/tsc/Biome/审计复跑通过；运行包中英切换核对待 alpha.92。证据 next/verification/2026-11-07-localization-batch。

2026-11-08 alpha.92 已安装，91 回滚（本地化批次合包，三处验签/六 hash 一致）。中英界面核对了首页/快捷键/反馈已修复文案；Pro 门控的集成状态、不支持分支等仍待条件复核。证据 next/verification/2026-11-08-alpha92-localization。

2026-11-08 alpha.92 首页三分栏原生实测：左右/上下拖动、左/右/上最小限制、900×700 窄窗自适应、重启布局保留、切演示后拖动状态保持均通过。复核更正：键盘调整/Home/双击复位能力已存在并实际包验证（←×2、Home、双击、↑×2、重启保持），仅缺按钮式重置与尺寸可发现性，U25c 关闭。证据 next/verification/2026-11-08-home-splitter、2026-11-08-home-splitter-keyboard。

2026-11-08 alpha.92 旧 .cap 打开补测：open -a 冷启动通过、重复打开无第二窗口且打开阶段配置未变；默认处理器不识别 .cap（仅 .jks 注册）。证据 next/verification/2026-11-08-cap-open。

2026-11-08 alpha.92 编辑器快速标签切换取帧：最终状态与最后选择一致、无整窗占位；未测点击延迟与完整动画节奏，U26 保持开放。证据 next/verification/2026-11-08-tab-switch-flicker。

2026-11-08 alpha.94 已安装，93 回滚（U22c2b4b/b4b1 关闭）。撤销历史：alpha.93 修初始污染；alpha.94 用 applyDerivedWrite 迟绑定把派生投影排除出撤销栈，实机验证打开历史为空、裁剪/字幕一步一撤、重做正常、输入框焦点拦截符合设计、保存重开后编辑保留。证据 next/verification/2026-11-08-alpha93-undo、2026-11-08-alpha94-undo。

2026-11-08 alpha.94 文本轨吸附实测：开关可 AX 切换；开启时起点边缘吸附到 0.0、关闭时 0.032842；半径 7px 内才吸附，超半径不吸附。证据 next/verification/2026-11-08-snapping-text。

2026-11-08 alpha.96 已安装，95 回滚。冷启动白屏：alpha.95 原生背板对色无效（首帧仍纯白）；alpha.96 改为前端骨架绘制后 reveal（Rust 1200ms 兜底），实包冷启动首帧 (249,250,243)/luma 246 非纯白、约 0.5s 绘制完成、热打开正常。U22c2b9b4d 关闭，b9b4 父项继续跟踪空白→骨架阶段。证据 next/verification/2026-11-08-editor-reveal。

2026-11-08 alpha.96 主窗口原生验收：置顶 layer 0↔5 且跨重启/关闭重开保持；最小化/全屏往返尺寸位置恢复；红钮关闭不退出、可重开。U21b2 关闭，U21b2b 录制浮窗置顶仍待。证据 next/verification/2026-11-08-main-window。

2026-11-08 alpha.97 已安装，96 回滚。U22c2b5t 完成：按键裁剪 9ccddfa 重基 keys/displayText（4 新单测/17 通过），实包验证左/右裁剪越界键裁掉、保留键绝对时间保持、一次撤销恢复、移动偏移不变、重开一致——项关闭。证据 next/verification/2026-11-08-keyboard-trim-keys。

2026-11-08 alpha.97 按键段分割/失焦/预览/选择删除：分割工具在播放头处正确分区 keys/displayText；失焦中断拖动无错误写入；空格播放推进；单击选中后 ⌫、Cmd+单击多选后 ⌫ 均删除成功且一次撤销恢复。过滤与导出逐键仍缺，U22c2b5p 保持开放。证据 next/verification/2026-11-08-keyboard-split。

2026-11-08 色彩契约：aac8fff 把 rgba/nv12 着色器与 cpu_yuv 解码统一为 BT.709 limited（加单测），软件/CPU 导出复测与源一致（red 252、gray 124,126,126、blue 251）；默认硬件零拷贝导出仍 red 225/gray 113/blue 239，新增 U11a2b 处理硬件转换矩阵，修后整包验证。证据 next/verification/2026-11-08-color-contract。

2026-11-08 色彩：alpha.98/99 安装包 cap-cli 硬件导出与源一致（red 251/gray≈/blue 251）；此前预览红 232 经更正为 Display P3 色值未转换的测量错误，系统截图+sRGB 复测预览 (253,2,0)≈源 252≈导出 251，预览/导出一致。U11a/U11a2/U11a2b/U11a2c 关闭；残余（gray B -4、非 709 导入、10bit/HDR/透明/广色域）转入 U11a3。证据 next/verification/2026-11-08-color-contract。

2026-11-08 编辑器交互首帧延迟采样（alpha.99）：字幕面板 4.1ms、返回编辑器 13.5ms、分割工具 136.3ms、暂停 35.7ms；交互窗口取帧最大间隔 83ms、无 >100ms；单次采样与阈值限制，不据此关闭 U26/U22 性能项。证据 next/verification/2026-11-08-interaction-latency。

2026-11-08 工程打开失败路径与 --args（alpha.99）：--args 有效工程生效、不存在路径仅首页；open -a 不存在路径被 LaunchServices 拒绝；损坏 project-config 错误页保留原文件并可恢复；缺少配置静默重建默认（建议提示）。未覆盖 Dock 拖放/应用内 .cap 选择器。证据 next/verification/2026-11-08-project-open-failures。

2026-11-08 alpha.99 快速反向拖动（3D 段，3 轮 ±80px 路径，12s/490 帧）：整窗占位/亮度突变候选 0、取帧最大间隔 66.7ms、无 >100ms；整窗统计对局部微闪不敏感，不关闭 U22 连续视频闪屏项。证据 next/verification/2026-11-08-reverse-drag-flicker。

2026-11-08 色彩附件变体：仅 YCbCrMatrix 709 会让 gray 变暗（112,115,112）；完整 matrix+primaries+transfer 最优（gray 124,126,123，B 残余 -4）。已回退仅矩阵实验；gray B -4/非 709/10bit/HDR/透明窗仍归 U11a3。证据 next/verification/2026-11-08-color-contract/attachment-variant-summary.json。

2026-11-08 alpha.99 本地诊断报告：开始诊断约 5 秒生成报告，audioDeviceProbe timed_out 但被 4s 超时隔离、UI 不阻塞；权限 denied 时同步测试跳过并提示。U10b3b 关闭，同步数值仍待屏幕权限（U10b3b3）。证据 next/verification/2026-11-08-local-diagnostic。

2026-11-08 alpha.99 应用内「打开工程」选择器可直接打开历史 .cap（NSOpenPanel 无扩展过滤，实际流程工程名命中 313 AX 节点）。U24 剩余 Dock 拖放/打开方式/自动恢复。证据 next/verification/2026-11-08-inapp-picker-cap。

2026-11-08 alpha.100 已安装（99 回滚）并核验中英文案：通用 3 描述/录制倒计时 3 seconds/反馈 Test duration 20 seconds 正确；发现 After recording/After deleting/Main window 三组下拉选项仍中文，已源码补 localize+词典待 alpha.101。证据 next/verification/2026-11-08-alpha100-localization2。

2026-11-08 alpha.101 已安装，100 回滚。下拉选项中英显示通过（Open editor/Do nothing/关闭/打开编辑器/不执行操作）；英文设置 11 页扫描无 UI 残留（仅用户工程名）。英文 “Off” 应为 Close window，源码已改待 alpha.102。证据 next/verification/2026-11-08-alpha101-localization。

2026-11-08 alpha.102 已安装，101 回滚。Close window 语义生效（Close window/关闭）；英文首页发现模式标签 视频/截图 与捕获来源 窗口/区域 仍中文，已源码 localize+词典，待 alpha.103。证据 next/verification/2026-11-08-alpha102-close-window。

2026-11-08 alpha.103 已安装，102 回滚。英文首页 CJK 残留 0（Video/Screenshots/Window/Area/Camera Only）；中文编辑器 3D 面板 外观/景深模糊/时间与高级设置/焦点/视角 已本地化、无英文遗留。余下其它编辑器面板与首页库/设备/演示/截图英文页面待扫。证据 next/verification/2026-11-08-alpha103-editor-l10n。

2026-11-08 alpha.103 补充英文扫描：编辑器选中态/录制库/截图库/演示模式仅用户内容中文，无 UI 残留；深层面板与设备/截图编辑器未覆盖。证据 next/verification/2026-11-08-alpha103-l10n-scan。

2026-11-08 alpha.104 已安装，103 回滚。中文片段标题实包验证：字幕 1/文本 1+样式/遮罩 1；按键/缩放/片段/编辑样式与英文回退未捕获。证据 next/verification/2026-11-08-alpha104-titles。

2026-11-08 Dock 拖放尝试（alpha.104）：Finder 文件拖到运行中应用 Dock 图标 3 次均未打开工程（自动化可能未触发拖动），无人工确认，U24 保持开放。证据 next/verification/2026-11-08-dock-drop-attempt。

2026-11-08 键盘过滤项（alpha.104）：显示修饰键 UI 切换+持久化通过；导出 4 变体无差异、键盘启用/禁用差 0.426；源码确认过滤项为生成期设置，渲染/导出不读取。真实录制生成期过滤未覆盖。证据 next/verification/2026-11-08-keyboard-filter。

2026-11-08 变速字幕观察（alpha.104）：timescale=1.5 下时间线 captionSegments 为母版 /1.5 派生投影、空隙保持；拖动自动化不稳定未完成回写/重开验证，U25b 保持开放。证据 next/verification/2026-11-08-caption-timescale。

2026-11-08 缩放/样式/图片原生交互（alpha.104）：修复拖动工具 ensureFrontmost；缩放移动/两端裁剪/撤销/保存重开、样式与图片移动/撤销通过。Clip/滑块分隔条未覆盖。证据 next/verification/2026-11-08-zoom-style-image。

2026-11-08 样式/图片裁剪补齐（alpha.104）：右裁剪 3.026→2.789、3.263→3.026 均撤销恢复；样式移动保存重开保留。剩余 Clip/滑块分隔条/左端裁剪/连续闪屏。证据 next/verification/2026-11-08-style-image-trim。

2026-11-08 窗口缩放/语言切换闪屏触发未验证（alpha.104）：resize-window AX 设置失败、语言 ChoiceSelect 键盘未切换，取帧恒定；需人工或其它自动化。证据 next/verification/2026-11-08-resize-lang-attempt。

2026-11-08 变速 SRT/VTT（alpha.104）：timescale=1.5 下 SRT/VTT cue 与时间线投影一致（输出时间基），4 条 cue 正确。U25b 剩外置素材便携副本/真实组合/外部 SRT 往返。证据 next/verification/2026-11-08-caption-srt-timescale。

2026-11-08 alpha.106 已安装，105 回滚。U09b3：警告对话框按钮本地化实包通过（中文 取消/继续保存、英文 Cancel/Continue，取消无副本）；三路径已于 alpha.105 通过。残余英文单复数与平台/符号链接语义，U09 不关闭。证据 next/verification/2026-11-08-alpha106-dialog-l10n。

2026-11-08 U09 源码审计：文件/路径/外部进程/子进程取消走查完成，记录 F1-F5（F1 中隐私：便携副本无确认复制外部文件），新开 U09b3 需密钥前处理，U09 不关闭。证据 docs/审计-U09-文件路径外部进程与任务取消.md。

2026-11-08 英文界面补扫（alpha.104）：截图库/截图编辑器仅用户内容中文，无 UI 残留；U07c/U08c 关闭，残余转父项 U07/U08。证据 next/verification/2026-11-08-localization-sweep-en。

2026-11-08 外置素材便携副本（alpha.104）：外置 PNG 复制进副本 assets/portable/<uuid>/、配置改相对路径无绝对残留、媒体哈希一致、副本可打开；关闭该未覆盖项。证据 next/verification/2026-11-08-portable-external-asset。

2026-11-08 timescale 复核（alpha.104）：上轮“效果轨×1.5 偏移”系像素/秒误算（该夹具 pps≈282.75）；按 282.75 复核缩放/字幕/3D/导出全部一致，U23b2c 撤回，非缺陷。证据 next/verification/2026-11-08-timescale-effect-offset。alpha.101 实际包：三组下拉选项英文显示 Open editor/Do nothing/Off（英文主窗口语义应为 Close window，已源码 localize("Close window")+zh 词典，待 alpha.102）、中文显示 关闭/打开编辑器/不执行操作；英文设置各页扫描仅用户工程名含中文，无 UI 残留。证据 next/verification/2026-11-08-alpha101-localization。

2026-11-07 alpha.89 已安装，88 回滚（诊断报告改用安装包版本，实际报告 app.version=0.2.0-alpha.89）。证据 next/verification/2026-11-07-alpha89。缩放轨、按键轨、3D 轨、样式轨、图片轨、文字轨、遮罩轨与音频轨原生交互在 alpha.89 实际包通过（创建／移动／两端裁剪／撤销／取消／保存重开／播放；文字遮罩起点裁剪受 1s 最小时长钳制，先拉长后可缩），证据 next/verification/2026-11-07-zoom-native、2026-11-07-keyboard-native、2026-11-07-3d-native、2026-11-07-style-image-native、2026-11-07-text-mask-native、2026-11-07-audio-native。U22c2b4a 已定位为左缘 1px 边界命中、非缺陷（text-start-handle-probe）。

2026-11-07 alpha.88 已安装，87 回滚。同步诊断权限预检实机通过：录屏权限 denied 时报告正常生成、记录安全失败原因，界面显示中文提示；数值同步仍因本应用未获屏幕录制权限而阻塞（未改系统隐私设置）。另发现诊断报告 app.version 仍是 0.6.0，列 U10b3d。证据 next/verification/2026-11-07-alpha88。冷启动／运行中携带 .jks 四条入口在 alpha.88 通过（含默认处理器与双文件），证据 next/verification/2026-11-07-cold-open。

2026-11-07 alpha.87 已安装，86 回滚。实际音频设备探测超时后新报告落盘，设备及路径脱敏通过。同步测试 inconclusive，偏移数值待验。证据 next/verification/2026-11-07-alpha87。

2026-11-07 alpha.87 冻结 e983c56，唯一 release 29139 运行。86 回滚已核对，真实报告验收准备。续 session-20261107-alpha87.md。

2026-11-07 U10b3b1 诊断音频设备探测 4 秒超时、单一后台线程与报告状态源码完成。模拟阻塞和 Mac 编译通过，仍安装 86。续新包实际报告，证据 next/verification/2026-11-07-diagnostic-audio-probe。

2026-11-06 alpha.86 已安装，85 回滚。空光标图集与合成字幕新增日志实测通过。本地诊断在 CoreAudio 枚举麦克风能力时未完成，续设备探测与报告。证据 next/verification/2026-11-06-alpha86。

2026-11-06 alpha.86 冻结 aad3bb6，唯一 release 40276 运行。光标与合成语音样本准备，85 回滚已核对。续 session-20261106-alpha86.md，整包验收待做。

2026-11-06 alpha.85 已安装，84 回滚。实测只读失败、MP4 重试、工程追加、保存重开及中断恢复通过。另发现空光标图集的样式面板错误，源码已修，续新包实测。证据 next/verification/2026-11-06-alpha85。

2026-11-06 U10b2 本地诊断用报告内设备编号、路径汇总和同步测量白名单。两项合成与桌面编译通过，现安装 84，85 候选待空闲验收。证据 next/verification/2026-11-06-diagnostic-privacy。

2026-11-06 U10b1 底层在线反馈入口与界面一致，历史文件不会被两命令收集，新增本地报告去掉服务器地址和实例标识。离线检查及桌面编译通过，现安装 84。证据 next/verification/2026-11-06-feedback-boundary。

2026-11-06 U10a 字幕应用日志正文、词元和路径已移除，跟踪入参保护、14 项前端及 macOS 编译通过。仍安装 84，85 候选待空闲续验；下续反馈和历史日志边界。证据 next/verification/2026-11-06-caption-log-privacy。

2026-11-06 U12c 核对窗口过滤、截图 OCR、字幕平台边界，修正首页和自动化能力显示。20 项前端、类型、格式与 Mac 桌面编译通过，仍安装 84，85 候选待空闲续验。证据 docs/跨平台能力与依赖矩阵.md。

2026-11-06 alpha.85 候选已严格验签、归档和暂存，CLI 中断工程保护通过。桌面有操作，仍安装 84。续现有安装 journal，待空闲实测，勿重复构建。证据 next/verification/2026-11-06-alpha85。

2026-11-06 alpha.85 冻结 0089815，唯一 release 66329 运行。当前 84，回滚包已核对，自有追加和中断夹具准备。续 session-20261106-alpha85.md，U09b2b 未关闭。

2026-11-06 U09b2a 追加导入双文件提交和恢复源码完成。只读时间线复现旧问题，178 项工程模型与桌面编译通过。现安装 84，续实际候选包，证据 next/verification/2026-11-06-append-publication。

2026-11-06 U09b1 追加导入的素材准备已隔离，失败清理测试与桌面编译通过。现安装仍 84。续 U09b2 两个工程文件的提交与重试。证据 next/verification/2026-11-06-append-import-assets。

2026-11-06 alpha.84 已验签安装，alpha.83 可回滚。坏配置提示及字节保留、同窗恢复、有效和缺失配置实测通过。U09a 完成，续 U09 追加导入中断与写入顺序审计。证据 next/verification/2026-11-06-alpha84。

2026-11-06 alpha.84 冻结 5e68d98，唯一 release 58542 运行。现安装 83 已核对归档回滚，三份自有工程和原生窗口验收已准备。续 session-20261106-alpha84.md，U09a2 未关闭。

2026-11-06 U09a1 工程读取保护源码完成。原生编辑器坏配置退出且字节一致，9 项元数据及 18 项前端检查通过。当前 alpha.83，下一打包并验证实际窗口与有效／缺失配置。证据 next/verification/2026-11-06-project-config-protection。

2026-11-06 alpha.83 叠加轨逐边补验。五类轨道十条边缘、Alt、Esc、一次撤销、保存重开已记录。首次直接拖图片偶发短行程保留。另确认坏配置可能被默认时间线覆盖，下一优先 U09a。证据 next/verification/2026-11-06-alpha83-snap-edges。

2026-11-06 alpha.83 已验签安装，alpha.82 可回滚。宽停靠、1275×800 浮动抽屉、预览与属性栏位置、片段选择及播放暂停实测通过。续 U29 其余时间线验收。证据 next/verification/2026-11-06-alpha83。

2026-11-06 alpha.83 冻结 b5b6926，唯一 release 17536 运行。alpha.82 在 1275×800 仍停靠素材，预览约 466 点，现已按可用预览空间决定抽屉。待验签安装及实际窗口，续 session-20261106-alpha83.md。

2026-11-06 alpha.82 已验签安装，alpha.81 可回滚。实际移动、取消、修剪、分割、撤销重做和重开通过，分割前后 189 帧一致。跨切点缩放验收完成，续 U29a2b 小屏布局。证据 next/verification/2026-11-06-alpha82。

2026-11-06 alpha.82 冻结 cfc45a4，唯一 release 58114 运行，仍 alpha.81。静态素材与实际手势验收已准备，待验签安装后执行。续 session-20261106-alpha82.md。

2026-11-06 自动缩放切片可在所属素材内单独移动，保留原相位、偏移状态、取消和单次撤销。115 项界面及原生验证、编译和类型通过，仍 alpha.81。下一 alpha.82 阶段包实测，续 session-20261106-zoom-slice-move.md。

2026-11-06 缩放切片可单独内收、外扩恢复和撤销，保留原源范围和相位。106 项界面及原生验证、编译和类型通过，仍 alpha.81。继续独立移动及整包实测，续 session-20261106-zoom-slice-trim.md。

2026-11-06 自动缩放切片可按真实输出位置分割，保留原相位、模糊和单次撤销。102 项界面与原生验证、编译及类型通过，仍 alpha.81。继续独立拖动／修剪及整包实测，续 session-20261106-zoom-slice-split.md。

2026-11-06 缩放轨源码接入渲染可见切片，显示真实位置和缺失／重叠，选中、右键定位不改原数据。105 项界面／原生检查及绑定、类型通过，仍 alpha.81。独立切片编辑和整包窗口待验，续 session-20261106-zoom-track-projection.md。

2026-11-06 alpha.81 已验签安装，alpha.80 可回滚。实际编辑器六处预览、保存重开、安装包导出的 201 帧对照通过。缩放轨仍显示原组时间，待接实际切片可视化。证据 next/verification/2026-11-06-alpha81。

2026-11-06 alpha.81 冻结 011d886，唯一 release 46534 正在运行，仍 alpha.80。侧车已完成自有素材逐帧与导出预览对照，待整包验签、实际窗口、重开和包内导出。续 session-20261106-alpha81.md。

2026-11-06 缩放重叠只遮挡实际冲突区间，未重叠区间保留原相位，转场各素材实例独立。36 项渲染测试及编辑器／导出检查通过，仍 alpha.80。下一阶段包与实际预览／成片，续 session-20261106-cross-cut-zoom-overlap.md。

2026-11-06 独立缩放切片在新输出位置读取局部裁切样式及覆盖优先级，保持原弹簧相位。34 项渲染测试及渲染／编辑器／导出检查通过，仍 alpha.80。续 session-20261106-cross-cut-zoom-crop.md。

2026-11-06 自动缩放删除后保留存续素材的原相位，不向同一录制的其他实例转移，部分剪除保留两侧来源。88 项原生与前端检查、生成类型和编译通过，仍 alpha.80。续 session-20261106-cross-cut-zoom-deletion.md。

2026-11-06 自动缩放接入原空隙、原有及新插入的全屏文字暂停，主轨分割保留冻结帧引用。239 项工程、渲染和前端测试及桌面编译／类型通过，仍 alpha.80。续 session-20261106-cross-cut-zoom-holds.md。

2026-11-06 转场出画、入画分别读取各自素材的原缩放相位，重复使用同一录制也能区分。29 项渲染测试及编辑器／导出编译检查通过，仍 alpha.80。续 session-20261106-cross-cut-zoom-transition.md。

2026-11-06 18:15:37（Asia/Shanghai）在周额度余 4% 时已按授权使用剩余一张免费重置券，本机及会话读数均确认已用归零、余 0 张。目标 active，续共用缩放渲染及实际预览／成片。

2026-11-06 共用渲染器接通可证实的独立线性缩放切片，移动、裁剪和变速后沿用原相位。28 项渲染测试及渲染／编辑器／导出检查通过，仍 alpha.80。复杂时钟、实际窗口与成片继续，续 session-20261106-cross-cut-zoom-phase-render.md。

2026-11-06 直接拖动、修剪或分割自动缩放后解除旧切片，取消及撤销恢复原切片。65 项验证、桌面类型通过，仍 alpha.80。下一共用渲染与成片，续 session-20261106-cross-cut-zoom-manual-edit.md。

2026-11-06 自动缩放切片随工程保存原始源终点，重复裁剪／变速可重新投影同一份相位，主轨分割同步更新端点。50 项前端及原生验证、生成绑定与桌面类型通过，仍 alpha.80。下一共用渲染与实际预览／成片，续 session-20261106-cross-cut-zoom-source-end.md。

2026-11-06 自动缩放可逐切片投影素材移动、修剪和变速后的输出区间与原相位，整组平移已复用。34 项模型与界面检查、桌面类型通过，仍 alpha.80。独立切片持久化投影与渲染待接，续 session-20261106-cross-cut-zoom-projection.md。

2026-11-06 主轨分割／合并会更新自动缩放的来源切片及原相位，动画组保持。33 项模型与界面检查、桌面类型通过，仍 alpha.80。周额度余 9%，官方免费券备用入口只读核对通过，余一张。续 session-20261106-cross-cut-zoom-rebind.md。

2026-11-06 跨切点自动缩放接入主轨共同平移。真实重排命令模型中素材一起移动时整组跟随，保留时长与内部相位。32 项模型与界面检查及桌面类型通过，仍 alpha.80。下一独立切片映射及共用渲染，续 session-20261106-cross-cut-zoom-translation.md。

2026-11-06 跨切点自动缩放已保存素材实例、源时间与相对动画相位。16 项原生验证、桌面类型生成与检查通过，含 .jks 保存重开。当前仍 alpha.80，下一将切片接入主轨编辑并对照预览／成片。续 session-20261106-cross-cut-zoom-slices.md。

2026-11-06 自动缩放生成可读取完整素材区间及真实空隙，转场和字幕暂停后的浮点切点按统一边界切换。跨来源动画仍以原组保存。当前仍 alpha.80，续 session-20261106-cross-cut-zoom-ranges.md。

2026-11-06 自动缩放的单一主轨来源改为验证完整输出区间，修复极短跨切点误绑定，转场／暂停窗／空隙边界纳入检查。当前仍 alpha.80，下一 U29a5d 拆分来源与保持动画相位。续 session-20261106-cross-cut-zoom-source.md。

2026-11-06 alpha.80 已验签安装，79 可回滚。实测空内联编辑退出后一次撤销移除文本、重做恢复。真实输入先撤销内容，再撤销创建，重做及保存重开通过。当前自有样本留开，下一跨切点自动缩放归属与相位。证据next/verification/2026-11-06-alpha80。

2026-11-06 alpha.80 冻结5d1a57b。已复现空内联编辑多一次撤销，临时显隐移出历史，测量不单独入历史。129项界面检查及类型通过。唯一release66668／/private/tmp/jianku-alpha80-20261106/release.log，当前79，待同一手势实机复验。续session-20261106-alpha80.md。

2026-11-06 alpha.79 已验签安装，78 可回滚。实测关联不跳动、拖动更新锚点、跟随移动、固定解除、来源缺失徽标、撤销、保存重开及新建无来源固定。成片9秒216帧，图片在7.503秒后出现。下一核对跨切点自动缩放的源归属与相位，并核对文本新增和内联编辑的撤销边界。证据next/verification/2026-11-06-alpha79。

2026-11-06 alpha.79 最终冻结fee1bd9。叠加关联菜单、状态、拖动重建锚点、新建固定默认与自动缩放来源已接。前端277项、原生20项及类型通过。旧55202已正常停下，唯一release99725／/private/tmp/jianku-alpha79-20261106/release.log运行，当前78，待安装实机与成片。续session-20261106-alpha79.md。

2026-11-06 叠加关联已接修剪、变速、分割、合并、删除、转场、收拢及转录剪除。分割按原实例来源重绑，同轨新增冲突保留位置并可识别偏移。145项模型、131项界面、类型及前端构建通过。当前仍78，下一关联菜单、默认新建关联与状态提示，再整包。续session-20261106-overlay-edit.md。

2026-11-06 叠加轨关联已接工程保存和主轨移动。八类叠加轨按片段实例保存源时间，固定时间项保持位置，全屏文字先更新暂停窗。170项工程、125项前端模型、七个生产crate、生成绑定、类型和前端构建通过。当前安装仍78，下一修剪／删除／变速与关联菜单。续session-20261106-overlay-attachment.md。

2026-11-06 alpha.78 已严格验签安装，77 保留回滚。自有工程实测磁吸重排、关闭后留隙删除／移动／两侧裁剪／追加、Escape、单次撤销重做、收拢与重开；吸附4.000秒，Alt 4.023秒。编辑与导出预览均显示空隙背景及叠加图片，成片216帧9秒，空隙裁切提示正常。主轨磁吸完成，下一独立叠加轨的来源关联与保存，完整汉化、审计及平台验收继续。证据next/verification/2026-11-06-alpha78。

2026-11-06 alpha.78 冻结021330c。主轨磁吸、自由移动／裁剪／删除／追加及位置约束已接入，36项模型、75项界面、桌面类型与Biome通过。唯一release87582／/private/tmp/jianku-alpha78-20261106/release.log运行，当前仍77。续session-20261106-alpha78.md，待窗口、保存重开与成片验收。

2026-11-06 桌面时间线已按原生空隙区间显示片段、时长、边缘、缩略图导航和可用转场，字幕、按键生成与书签定位读取同一布局。62项模型、78项界面、类型及前端构建通过。当前仍77，下一磁吸开关和保留位置的编辑，再统一打包。续session-20261106-main-track-gap-timeline.md。

2026-11-06 桌面导出两条预览入口均接通主轨空隙。原生命令实现使用自有工程验证两条入口 JPEG 一致、保留背景及叠加图，裁切在空隙拒绝而在有源帧返回 JPEG。17项导出测试及桌面检查通过。当前仍77，下一同步时间线位置、持续时长、转场与主轨磁吸编辑，之后统一整包。续session-20261106-main-track-gap-desktop.md。

2026-11-06 编辑器拖动预览和播放已接入主轨空隙。macOS原生编辑器合成样本五次定位、从帧0与25起播，分别完整输出50与25帧，空隙背景／图片及画面框、摄像头清除核对通过。准备态拒绝修改过的空隙布局并走普通加载。当前仍77，下一桌面导出对话框的两条独立预览入口及磁吸编辑。续session-20261106-main-track-gap-editor.md。

2026-11-06 主轨空隙已接入完整视频导出及导出单帧预览。自有合成工程实际 MP4／MOV 均90帧、3.75秒，首中尾42空隙帧、9帧叠加图片、无摄像头残留、MP4空隙静音。普通MOV使用实际帧号并恢复源画面，仅光标MOV仍保留透明。安装仍77，下一普通编辑器拖动预览和连续播放，再开放开关。续session-20261106-main-track-gap-render.md。

2026-11-06 主轨空隙已接入原生工程与音频。原生工程169项、七个生产crate检查、分段静音与原源位置、生成绑定和桌面类型检查通过。48046已退出0，当前仍77，无活动构建。接续空隙画面渲染后再开放磁吸开关。续session-20261106-main-track-gaps.md。

2026-11-06 alpha.77 冻结0fec5bd。音频淡化手柄限定顶侧命中，裁剪保留中央，63项相关检查和类型通过。唯一release58604／/private/tmp/jianku-alpha77-20261106/release.log运行，当前76，待短淡出、裁剪和书签实机。续session-20261106-alpha77.md。

2026-11-06 alpha.76 已签名安装。2倍速与暂停窗样本实测主轨左右边、Alt、Esc、一次撤销、相邻转场时长保持及保存重开。release14742/install89806均0，75回滚。主轨裁剪子项完成，下一短淡出控制区、书签/逐边验证、主轨磁吸及关联。证据next/verification/2026-11-06-alpha76。

2026-11-06 alpha.76 冻结1017498。主轨两边裁剪按输出／暂停窗／来源时间换算和合法边缘吸附，共用结束及历史。78项相关检查及类型通过。唯一release14742／/private/tmp/jianku-alpha76-20261106/release.log运行，当前75，待2倍速加暂停窗样本实测。续session-20261106-alpha76.md。

2026-11-06 alpha.75 已签名安装。音频右修剪及源偏移、音频／缩放／3D／场景移动、3D数据一致、场景Alt／Esc、撤销与保存重开实际通过。release8048/install71613均0，74可回滚。续U29a3b主轨裁剪和独立书签/逐边实测。音频短淡出命中重叠单列。证据next/verification/2026-11-06-alpha75。

2026-11-06 alpha.75 冻结aa427f6。音频／缩放／3D／场景移动修剪接共用吸附，保留原边界、音频源内偏移及3D数据。196项回归和类型通过。唯一release8048／/private/tmp/jianku-alpha75-20261106/release.log运行，当前74。待实机签名与四轨验证，续session-20261106-alpha75.md。

2026-11-06 alpha.74 已签名安装，实测文本移动／Alt、遮罩右修剪、按键与字幕移动、字幕一次撤销与Esc取消、保存重开。release59172/install26602均0，73可回滚。U29a3b第一组完成，续音频／缩放／3D／场景及主轨有效边缘，其他门槛保留。证据next/verification/2026-11-06-alpha74。

2026-11-06 alpha.74 冻结d1aa05b。文本、遮罩、按键、字幕移动修剪复用吸附，合法边界/Alt/参考线/取消接线，126项相关回归与类型通过。唯一release59172／/private/tmp/jianku-alpha74-20261106/release.log运行，当前73，待四轨实机。续session-20261106-alpha74.md。

2026-11-06 alpha.73 实测补验分割刀7.075→7.1秒、样式右修剪至7.5秒、图片移动至6.1–7.1秒。原自有工程已恢复并重开。续U29a3b其余轨道、主轨裁剪和书签等验证。

2026-11-06 用户手动消费一张免费重置券，周额度读数归零，余一张。官方 App Server 只读校验已确认同窗口和同券，文档更新备用入口。目标保持 active，续 U29a3b。

2026-11-06 alpha.73 已实装，N开关、样式移动吸到其他轨7.1秒及视频边界7.5秒、Alt绕过、撤销和保存重开通过。release16361/install13088退出0，72回滚。分割刀、图片与修剪已接源码，逐类原生验收待续。周99%、两券未用，当前环境无免费券入口，已请用户处理。接续U29a3b及原验收范围。证据next/verification/2026-11-06-alpha73。

2026-11-06 独立吸附首批源码3b7787b已提交，alpha.73冻结1a81b36。分割刀、样式／图片移动修剪、播放头／书签／视频与覆盖轨边界、N开关与Alt临时绕过已接，92项相关测试及类型通过。唯一release16361／/private/tmp/jianku-alpha73-20261106/release.log运行，当前72。周额度97%，两券未用，官方免费入口在当前环境不可操作，已请用户从官方界面处理。续session-20261106-alpha73.md，继续同一构建，实测后再记账。

2026-11-06 alpha.72 已实装／保存重开，工程名中文输入法回车提交保持焦点、二次回车保存、Esc 先取消组字再退出、原生文字撤销重做与时间线独立撤销均通过。alpha.70 对照确认原生撤销可用，最终仅保留输入法按键保护。冻结c353519，release13634及准备安装80982均0，71保留回滚。U29a2f完成，下一独立吸附、主轨磁吸与关联。证据next/verification/2026-11-06-alpha71和alpha72。


2026-11-06 工程名实际对照显示 alpha.70 已支持提交组字后的原生撤销重做，实际缺口为回车提交组字时退出名称编辑。alpha.71 对照验证保留焦点及撤销隔离，最终精简 c353519 保留原生栈与组字保护。唯一alpha.72 release13634／/private/tmp/jianku-alpha72-20261106/release.log运行，当前71，待最终签名安装与实机。续session-20261106-alpha71.md。

2026-11-06 alpha.71 源21a00de已冻结推送。工程名输入独立撤销重做、连续键入归组、选区与输入法隔离、标题保存／工程历史相关29项回归通过。唯一release55803／/private/tmp/jianku-alpha71-20261106/release.log在跑，当前70。待验证实际macOS按键及工程历史互不干扰，续session-20261106-alpha71.md。

2026-11-06 alpha.70 已装并保持自有示例打开。空边界分隔缝和裁剪手柄原失败位置实测修复，菜单添加、保存重开通过。结合69实际覆盖片段多选、轨道隔离、预览性能模式、转场编辑/类型切换/移除/撤销，完成U29a2e。冻结02a5a04，release31236及准备安装89105均0，69回滚保留。下一U29a2f工程名文字撤销，再独立吸附／磁吸／关联和U30。证据next/verification/2026-11-06-alpha69及alpha70。


2026-11-06 alpha.69 实装，多选覆盖片段、轨道隔离、预览性能菜单、键盘添加转场及已有转场改类型/移除/撤销已验。空转场边界鼠标命中被裁剪手柄覆盖，已修源码02a5a04并推。唯一alpha.70 release31236／/private/tmp/jianku-alpha70-20261106/release.log在跑，当前69，待新包鼠标命中与重开。续session-20261106-alpha69.md。

2026-11-06 alpha.69 冻结9c399f9并推送。转场边界、十类覆盖片段及预览右键接入同款菜单，缩放手势取消和菜单对象身份回归通过。唯一release56931／/private/tmp/jianku-alpha69-20261106/release.log在跑，当前68。待签名安装和自有多轨样本实测，续session-20261106-alpha69.md。

2026-11-06 alpha.68 已安装并保持自有示例打开。空白区右键实际保留播放头和选择，显式定位、加轨入口、轨头右键／Shift+F10、素材来源选中／追加、文本轨删轨／撤销重做及保存重开通过。原生工程名文字撤销仍失败，单列继续。冻结4852364，release69505及准备安装49882均0，67回滚保留。下一U29a2e转场和覆盖片段菜单；自动吸附／磁吸／关联及U30依序继续。证据next/verification/2026-11-06-alpha68/。


2026-11-06 alpha.68 源码4852364已冻结并推送。U29a2d 三类菜单、右键与左键时间线手势隔离、选中指定轨道、标题原生输入及快捷键控件已过类型与172项相关回归。唯一release69505／/private/tmp/jianku-alpha68-20261106/release.log在跑，当前67，待签名安装及真实菜单验收。续session-20261106-alpha68.md。

2026-11-06 alpha.67 已安装，快捷键首组原生操作通过：默认FCP／原有／自定义热更新、真实分割／历史／追加、右键提示和七段保存重开，当前自有示例保持打开。项目名输入没有误撤销工程，但原生文字撤销待查。冻结27f9c8d、release5379／prepare76657／install76674均0，66回滚保留。下一U29a2d素材／时间线空白／轨道头菜单、设置视觉和工具栏无障碍小修，之后独立吸附／磁吸／关联，U30仍后置。证据next/verification/2026-11-06-alpha67/。


2026-11-06 67快捷键源码冻结27f9c8d并推origin，唯一release5379／/private/tmp/jianku-alpha67-20261106/release.log运行。Final Cut Pro默认及原有键位、分预设改键、核心时间线共享动作、输入与全局冲突保护已过类型和90个相关检查。当前仍66，67实际编辑器／设置和打包待验。续session-20261106-alpha67.md，同一构建不重复。U29其余右键／吸附／磁吸／关联和U30依次推进。


2026-11-06 66已安装／素材属性通过：65来源1实例4／重复追加第5／共享属性和菜单／工具栏历史／保存重开已实测，66专用片段头部及返回原音频页实际通过，当前66示例打开。冻结b426ef7，release75701/prepare56083/install76259均0，保留65/64归档。窄抽屉实机单列，完整U29命令/右键/FCP/磁吸/关联及U30和原审计平台门槛继续。证据next/verification/2026-11-06-alpha66/。

2026-11-06 66构建检查点：仅修片段属性期间的全局页签视觉冲突，冻结b426ef7，唯一release75701运行，日志/private/tmp/jianku-alpha66-20261106/release.log。当前65候选主功能实测，66工具/自有五实例样本仅prepared；等同一构建，实际确认专用属性头部/返回全局后再验收素材属性子项，完整U29仍待。

2026-11-06 65候选安装实测：左素材/中央预览/右属性、来源1实例4、真实追加第5、共享属性/菜单、工具栏历史/重开通过；现场全局画面页签误亮，已修源码66，待实际验证。当前65，64回滚；窄幅抽屉实机未验。完整U29和所有原门槛不变。

2026-11-06 65构建检查点：冻结284afd1，唯一release77684／/private/tmp/jianku-alpha65-20261106/release.log在跑，续同句柄不改CAP输入。当前64；65工具/自有四实例一来源样本prepared，64回滚归档核验完成。待实际素材/属性/追加/历史/重开，不关闭完整U29和原门槛。

2026-11-06 U29a2第一项源码：左素材/预览/右属性，来源与实例计数、按真实来源追加新实例、共享属性与工具栏历史选择、对应本土化；类型/21相关既有检查通过，下一冻结65做真实UI/追加/保存。当前64，不外推完整工作流或关联/磁吸/FCP。续session-20261106-materials-inspector.md。

2026-11-06 64已安装／真实片段身份单元通过：重复素材按ID重排／设置保持、Undo与Redo后用实际删除证明选择仍是乙、Escape全配置不变、实际分割新右UUID及历史、正常重开再移动保留四ID均通过。499帧自有窗口采集／预览纹理稳定仅限此路径，不扩成全UI。release57249/prepare58054/install均0，无活动构建，源ca9f7e5；当前64自有四片段示例保持打开，63回滚保留。下一继续完整U29和源关联/磁吸/菜单/FCP/界面及中文审计平台；素材数徽标/Clip 1文案待改，其他门槛不变。证据next/verification/2026-11-06-alpha64/。

2026-11-06 64构建检查点：冻结ca9f7e5，唯一release57249／/private/tmp/jianku-alpha64-20261106/release.log在运行，先续不重复、不改CAP输入；Rust/绑定/CLI/31相关模型与组件/最终类型和前端均已记账，独立GPUI因本地依赖缺失未验不启用。当前63仍在用，64工具/manifest与重复素材自有demo只prepared，63回滚归档核验完成。先完成64实际重排/选择/Undo/保存重开后再下一，不把身份基础等于完整U29/U30。

2026-11-06 U29a1源码待冻结64：原生id/兼容、公共ID重排、取消与最终坐标、撤销后按ID恢复选择且批处理已完成；七生产crate/绑定/18模型/13历史与真实组件/最终类型和前端通过。额外GPUI构造已同步，但离线检查缺本地zed-cap依赖，不启用且未验。当前仍63，下一64完整包实际保存/Undo/拖动验收；不宣称完整关联跟随/磁吸/菜单/FCP。旧12616/14567等均终态0，不重跑绑定。

2026-11-06 U29片段身份／公共重排进行中：Rust id可选、旧数据确定身份／新片UUID，13文件调用点已补；六crate check82277与1原生往返69131正常0。绑定生成12616仍live（日志/private/tmp/jianku-clip-identity-20261106/bindings.log），模型99164待结果，不重复／不手改生成文件。TS重排改ID查目标与保留选择，素材拖动复用取消协议并拒绝列表外提交；这是身份和真实交互基础，**尚非完整关联跟随／磁吸／右键/FCP改造**。安装仍63，无新包／原生验证。续session-20261106-clip-identity.md，完整目标保留。

2026-11-06 U12a平台清单源码完成：check/build/release及无人值守基线共用平台配置，Mac移动helper/server/框架额外合并；实际config三平台输出、Mac对dbaf9eb全对象相等、3项配置检查、Mac原生release check正常0。当前仍63，未构建或运行Windows/Linux；下一继续U29完整工作流及目标平台编译/原生边界，U30仍后置。证据next/verification/2026-11-06-platform-config/，构建入口docs/跨平台构建入口.md。

2026-11-06 63已安装／真实窗口生命周期通过：62先普通1275×800，63冷启动文件打开和应用仍运行时重新新建均1680×954／非系统全屏；手动还原／最小化及已存在工程恢复保留用户普通尺寸。当前63自有示例保持打开，62/61回滚归档保留；源码eed7e9c、release13906/prepare62069/install都终态0，不重复构建。已清3份重复旧安装槽（58/59/60），未动工程/归档/构建缓存。下一U12a平台清单及U29工作流，U30仍后置；完整目标和既有门槛不关闭。证据next/verification/2026-11-06-alpha63/。

2026-11-06 63源码检查点：去掉Editor builder的提前maximized，fit后只maximize一次。vendored Tao 0.34.3会按调用时旧状态异步排入原生zoom切换，原双请求可回到普通尺寸；cap-desktop release check/fmt正常0，未做无关大测试。冻结eed7e9c，唯一release13906／/private/tmp/jianku-alpha63-20261106/release.log运行，先续不重复／不改CAP输入。当前62已在自有工程中还原1275×800，后续用此非最大化初态正常退出后验证63，62归档回滚验签已核实。

2026-11-06 62已实际安装／自有原生播放：平滑时长1.10→直接→平滑仍1.10，回默认0.75保存重开实际保留，16秒683帧仅自有窗口连续采集并看接缝取帧。首次文件打开仍1275×800，手动最大化后重开才1680×953，默认最大化父项不通过；下一先定位入口／恢复时序。62是当前试用候选、61回滚；U27整体舒适度继续，U29完整工作流／后置U30和原中文审计跨平台等门槛不变，无活动构建／导出。证据next/verification/2026-11-05-alpha62/。

2026-11-05 62构建检查点：冻结a704084已推origin，唯一release57642／/private/tmp/jianku-alpha62-20261105/release.log运行中，先续不重复、不改CAP冻结输入。当前61仍正常运行／61归档回滚验签已复核；62工具和源码manifest已准备，尚未归档安装。下一完成真实3D连续播放／衔接UI／保存重开，再U29完整工作流及后置U30。

2026-11-05 U27a源码／导出阶段：joinDuration缺省0.75/null直接切换，原生姿态/景深/曝光同路径连续衔接，UI参数与本土化已接。25相关原生/97前端模型、绑定生成/类型/前端/check通过；实际自有仪表板3份12秒共1080帧导出解码并看取帧，下一完整包真实使用，当前仍61未含修复。旧private staging过时不要覆盖；见session-20261105-three-d-source与three-d-flow证据。整体观感、U29完整编辑器/默认FCP、U30光标后置及原审计/平台门槛继续。

2026-11-05用户追加完整编辑器范围：U29不只面板，包含主轨磁吸、独立自动吸附、全部区域/对象右键菜单和默认FCP预设。U30独立光标轨道明确放在U29之后，含分割/拖动/分段显隐、明显偏移标志/右键自动对齐，以及形状/显隐/大小和任何参数的连续过渡。代码侧需求清单next/cap/product/requirements/editor-workflow.json和docs/编辑器功能分区改造.md已保存，清单不是功能已实现；上下文压缩后须重读，原目标不缩小。

2026-11-05夜61已实际安装：Editor普通窗口(0,25)/1680x954匹配可见工作区、fullscreen=false，主代理已看截图；首页388/294分栏偏好跨更新保留。构建/安装六hash和签名相同，软件保持打开，无诊断标记/活动构建。下一U27连续3D衔接，再拖动光标、U29分类/默认FCP与汉化审计跨平台；60失败记录和59完整阶段回滚保留，不称全目标完成。

2026-11-05夜61构建检查点：冻结44565c7已推，唯一release46856／/private/tmp/jianku-alpha61-20261105/release.log仍在运行；恢复先续，不重复、不改产品输入。60候选首页分栏可用但最大化失败，61补fit后显式maximize，Rust检查通过但实际待包。当前60/保留59完整阶段，61尚未归档安装。新账户无5h限制不暂停，后续产品细节打磨优先，原3D/光标/分类默认FCP/汉化审计跨平台不遗漏。

2026-11-05夜60候选实看：首页物理分栏两向可用、快速光标/画面页可切换，但Editor默认最大化实际失败（1275x800/工作区1680x954）。60只candidate，已单独记账，不据builder源码称完成。61补fit之后显式maximize，当前源码待原生check/冻结/打包；先完成这一交互细节再接续3D/光标/分类/FCP与原完整目标。

2026-11-05夜U25/U26源码已冻结5208174并推origin，60唯一release45953／/private/tmp/jianku-alpha60-20261105/release.log仍在运行；不重复、不改冻结产品。328界面／类型／原生检查／前端通过，尚未实际体验验收。当前59，60只prepared。新账户无5h暂停／已取消定时，不沿用旧额度；产品交互与审美优先，避免扩大防御性测试。U27/U28/分类与默认FCP、原汉化审计跨平台仍在后续。

2026-11-05最新授权／范围：用户换到无5小时限制账户，已取消旧单次automation；免费重置券仅剩余1%～4%触发，方法已存docs/无人值守额度与定时接续操作.md，不沿用95%暂停。新增优先任务：U25首页预览／控制／画面设置三个分栏可拖动并持久化；U26选项卡快速切换／画面页掉帧与入场节奏统一；U27相邻3D镜头衔接／速度与模糊统一；U28录制拖动时光标平滑行为对照。之后继续原汉化审计及Windows/Linux，旧严格门槛保留。允许重复测试优先Terra，主代理负责设计实现与验收。

2026-11-05最终额度收尾：最新主95%／周47%，按用户92%条件收尾后暂停，前一88%记录仅为较早读数。59完整阶段已备份／正常无标记运行，无活动构建或验证；本线程单次接续00:04:23（11月6日）已核对，唤醒后须实际恢复，不另建目标。

2026-11-05阶段交付收尾：59标签与8691fb8已备份，应用常规模式打开归档自制示例。账户主88%／周46%，goal仍active、不接大型新项，92%才按用户规则暂停；本线程单次接续已核对11月6日00:04:23（真实reset＋60秒）。下一优先其余轨道/滑块、逐键/字幕及原中文/审计/平台队列，勿重复59构建或已完成清理。

2026-11-05 59已安装并实际复验：同一16步拖动，58有16次全局加载／视频4段占位，59诊断380帧入口0／占位0，无标记379帧占位0、Undo配置保持；书签两处跳转／改名／保存重开、播放回零重播和960帧导出解码通过。flag已正常退出清理，无标记打开归档自制示例；约2.06GiB旧app／重复槽已清理。证据next/verification/2026-11-05-alpha59/；仅本触发链通过，其他U22／字幕／逐键／U23／U24及全部发布门槛继续。

2026-11-05 59构建检查点：08c5c3e修复源码已推，唯一release40209／/private/tmp/jianku-alpha59-20261105/release.log仍运行；不重复／不改冻结CAP输入。当前安装58、产品已关闭、58归属flag已清理；59尚未归档安装／原生通过。59工具与带书签自制副本只prepared，下一续构建并实际单窗口连续验证／入口对照，不能只凭323测试关闭闪屏。

2026-11-05根因已复现并修源码：58已安装，16步触发16次最外层route-suspense，视频4段加载占位。真实书签轨道回归确认整timeline签名／资源读取导致全局挂起，旧4红7绿，现11绿／323界面、类型／前端及既有11模型通过。修复尚未入包，当前58已正常退出且flag已清理；下一59完整包连续验证，不宣称不闪。见next/verification/2026-11-05-bookmark-fallback/。

2026-11-05恢复：用户已解锁，已通过本线程唯一恢复按钮并get_goal确认active；原单次任务已消费删除，不能当自动恢复成功。新局部基线、7项加载入口诊断／312界面／类型／前端通过；实际57窗口连续采集再次4段加载占位，仍未修。准备58默认关闭的本地加载入口诊断包，先取具体fallback／pending依赖再修根因，不重复构建57或改曲线。见session-20261105-1904及next/verification/2026-11-05-editor-flicker/。

2026-11-04晚额度收尾：主92%／周30%，按用户约定收尾后暂停。57-candidate与8dea7bc已远端备份，首要未解决问题为实际整窗加载骨架闪屏；单次automation已按最新reset+60秒核对为23:52:25 Asia/Shanghai，触发后须重新确认goal／额度并实际恢复，不另建目标。

2026-11-04晚57已安装：冻结32b5c47，严格签名／版本／源归档安装六hash一致。按键移动／两端／历史／失焦、3D移动／两端的数据／参数／Undo及四次保存重开、960帧导出解码、原生暂停回零再播放核对通过；本轮flag已正常退出后移除。**用户指出初期仍闪；510帧连续采集复现4段整窗EditorSkeleton，57只候选，全部拖动视觉验收未通过。下一优先追整窗加载骨架触发源并连续录像复验，不能继续把终态几何当无闪屏。**证据next/verification/2026-11-04-alpha57/。无活动构建／导出句柄，不重复构建57；回滚56与已验证54保留。

2026-11-04恢复实测：goal已active，用户已解锁；56完成正常替换安装（55归档/54已验证回滚保留）。raw/clean两种原生输入都在首步因比例不可用而invalid，其他身份/按键/时长/焦点正常。已做有限正比例保留源码，305界面/类型/前端通过，准备57合并字幕路径；当前56未含该修复。已原生Undo还原自制示例、正常退出56并清除本轮诊断标记。证据next/verification/2026-11-04-transient-scale/。

2026-11-04额度收尾：字幕源码a729dd5已推且166模型/最终两crate check通过，主94%/周15%，当前无活动验证进程，按92%约定收尾暂停。单次automation已核对ACTIVE/本线程/COUNT1，真实5h reset1793735088+60秒＝今天03:45:48 Asia/Shanghai；实际goal以工具状态为准，唤醒须重新核对额度/锁屏/恢复是否成功。

2026-11-04字幕路径源码：已确认并修复.jks/尾斜杠截断和本地字幕落在工程外的问题，新数据入工程，旧外置字幕兼容读取且保留。7新增／166工程全库、fmt、cap-project/cap-desktop release check通过，证据next/verification/2026-11-04-caption-path/。安装55和冻结56均不含新修复，后续原生保存重开/SRT/便携需验；锁屏原生拖动仍待，不能据此猜根因。

2026-11-04候选56离线完成：release51185／prepare95188／export61754均退出0，源/归档/暂存签名版本六hash一致；两份32秒960帧完整导出解码，3D单帧可见透视/阴影/模糊。56已归档但未安装，current55／回滚54，系统再锁屏且激活被拒，解锁问题待答。输入raw/clean与flag工具仅prepared，首步停止根因／原生全验仍未通过。见最新session和56 candidate-status，不重复release/prepare。

2026-11-03接续更新：单次22:00:40任务已消费并删除；收到恢复事件后get_goal确认active（未执行自动恢复点击），5h1%／周99%但ordinaryUsageAllowed true。旧56构建20216已无进程/完成标记，bundle仍55，保留中断日志后确认冻结源未变，再一次启动**新release51185／release-resumed.log**。当前55/回滚54；下一只续该新句柄，不重复构建。

2026-11-03 56构建检查点：7db00cd冻结已推，唯一release20216仍live，日志/private/tmp/jianku-alpha56-20261103/release.log；不得重复构建／修改产品输入。当前55／回滚54，56工具仅prepared。因周97%接近上限，已提前建立一次当前线程接续automation：真实5h reset1793714380＋60秒＝2026-11-03 22:00:40，已view／配置核对COUNT1；goal仍active，周未恢复时不保证继续，具体见56证据。

2026-11-03诊断源码：b9a本地结束原因／有效性快照完成，默认关闭且显式AppData开发标记才写，每窗口最多32条、无内容／路径／网络；14新增／296界面、类型／前端通过。准备56合入b7／b8及诊断，55仍安装／54回滚，真实停止原因和56原生验收均未完成。

2026-11-03后续：用户解锁后55已按既有不可变候选正常安装／指纹核对，54正常保存退出并保留回滚；完整原生拖动尚未验收通过。按键模拟输入只移动首步，正在区分原生输入工具与完整运行时因素，不能算55已完成交付或组件等于视频通过。独立b8样式／图片及历史源码40＋7新增／282界面、类型／前端、Chromium70×2＋两轨道鼠标／WK70通过；共用改变后3D38×2／WK38、Zoom44×2／WK44亦过。55不含Zoom75df90a和b8，后续须合包。

2026-11-03新增源码：U22c2b7真实ZoomTrack稳定对象／源索引与共享手势、实时新建／历史／最终坐标／边界及菜单排序删除修复；旧25项23失败2通过，现32新／235总界面、类型／前端、Chromium44×2＋真实鼠标及离屏WK44通过。证据next/verification/2026-11-03-zoom-drag/。仅源码，安装54／回滚53／冻结候选55不含本修复；优先解锁后55安装验收，随后其他轨道与下一阶段合包。

2026-11-03候选构建：55/2026.55.0已完整编译、签名/六hash核对和两份32秒960帧导出解码；但Mac仍锁屏且54在运行，未安全退出/安装，当前54/回滚53。证据next/verification/2026-11-03-alpha55/；55只候选，6bp仍未完成。用户解锁后优先6bp2完成GUI实际验收；等待期间可继续不改候选的独立源码/诊断，不重建重复候选。

2026-11-03最新源码：6b真实ThreeDTrack修复完成，稳定对象/源索引、共用有owner拖动、首移动/最终坐标、空撤销及相邻边界；关键帧fit/原曲线保留。旧组件24项23失败1通过，现31新/203总界面、97模型、类型/前端、Chromium38×2+鼠标、本机离屏WK38通过，证据next/verification/2026-11-03-three-d-drag/。安装仍54/回滚53，新按键和3D未入包；下一6bp合入55实际预览/保存/导出，其余U22/发布门槛不关闭。

2026-11-03新增接续规则：用户已恢复goal为active，当前5小时窗口已用1%，不沿用旧93%。后续进入85%收尾时读取实际主窗口resetsAt，创建/更新本对话的一次性恢复任务，触发时间=该重置时间+60秒；92%完成本单元/备份/核对任务后暂停。重置时间/时区/任务ID入日志，不按现在+5小时猜测，不误用周窗口，不新增替代goal或每日重复任务。上次23:43任务确已触发，但锁屏导致无法点击恢复，已删除；用户随后手动恢复。未来仍需核对实际goal状态，锁屏/无入口不能谎称已恢复。

2026-11-02晚暂停检查点：当前短周期已用93%/周60%，按用户92%收尾条件暂停无人值守。54交付标签、按键源码0898322及3D诊断a779dfe已备份；安装54/回滚53不变。恢复重读额度/Git后优先6b真实3D修复及其余轨道，按键仍待后续包，全部U22/U23/中文审计/色度/平台目标未完成。

2026-11-02晚后续诊断：U22c2b6a原ThreeDTrack监听块/更新函数在真实Chromium确认失焦和owner移除后仍更新、finish=0，以及首个400像素移动被当成0；仅提取片段/计数回调，未当完整3D组件或全部闪屏验收。证据next/verification/2026-11-02-three-d-diagnosis/，产品不变0898322/安装54，下一6b真实组件修复和其余拖动；已用86%后只做本小诊断，不开大型构建。

2026-11-02晚最新源码：U22c2b5按键轨道过滤源索引/拖动所有权修复，另修单移动事件丢位移及纯点击/边界空撤销；旧真实组件13项失败复现，19新+153原界面、类型/前端/格式通过。证据next/verification/2026-11-02-keyboard-drag/；安装仍54/回滚53，新源码未入包。下一Zoom/3D/Clip/Style/Image等同类问题及预览顺序，再完整阶段包实际验收，不关闭U22或其他门槛。

2026-11-02晚最新交付：alpha.54 / 2026.54.0已安装并打开归档重复片段示例，回滚53。实际五类生成/保存重开、四类Undo-Redo、五段49秒/1470帧导出解码及生成忙碌中背景编辑的旧结果丢弃通过。三处签名/版本/六程序指纹一致，旧52应用与重复53暂存已清理约0.59GiB。证据next/verification/2026-11-02-alpha54/；专门旧预览乱序交错U23b2q、其余拖动/真实单镜头/U24及发布门槛继续未完成，下一优先U22c2b4。

2026-11-02晚恢复：额度重读0%后20%，goal active。U23b2a源码修复完成：编辑片段点击映射及生成的保存/快照/revision所有权，最终入口读已flush的磁盘配置以避临时预览watch。9新增+11原原生、11新增/153界面、类型/前端/i18n/原生检查通过。证据next/verification/2026-11-02-autozoom-edited/；安装仍53/回滚52，下一U23b2p完整54包及五类实际验收，不据源码关闭U23或U22。

2026-11-02暂停检查点：账户短周期已用92%、周45%，按用户条件授权完成当前单元并暂停无人值守。alpha.53交付标签及U23b1诊断提交2e426a4均已备份，安装53/回滚52；恢复先重读额度和Git，再继续U22c2b4其余拖动及U23b2编辑事件映射。目标及完整中文/审计/平台/严格色度等门槛未完成，不标完成。

2026-11-02后续诊断：U23b1实际53编辑器确认修剪后重新生成仍使用原24秒时间轴，当前只4秒却写入1.7/9.7/17.7秒镜头；调用链未读取编辑片段。仅诊断未修复，证据next/verification/2026-11-02-autozoom-edit-diagnosis/。下一U23b2实现编辑事件映射及异步所有权，U22其他拖动仍优先待办；不能据此认定用户新录制只一镜头已找到全部原因。

2026-11-02最新交付：alpha.53 / 2026.53.0已安装，回滚52。文字移动、角点缩放、拖动中撤销/最小化失焦后恢复及保存重开通过；三take实际生成1.7/9.7/17.7秒三个镜头，保存重开及24秒720帧导出/解码通过。签名/六程序指纹一致，旧51应用和重复52安装暂存已清理，约释放0.59GiB。证据next/verification/2026-11-02-alpha53/；全部拖动/连续闪屏、编辑后自动镜头映射/U24和发布门槛继续未完成。

用户本次再次报告真实录制工程的多处拖动闪屏/偏移/无法拖动和自动缩放仅一段，按要求先收尾本轮53，再优先继续U22c2b4/U23b；不能用53两份合成工程的成功代替该真实场景验收。

2026-11-01最新源码：文字画布拖动所有权和空文字退出的误删防护完成；142项界面、类型/前端及Chromium47×2/本机WK47通过，安装仍52/回滚51。其他控件/U23继续，后续包实际复验，U22仍未关闭。

2026-11-01最新交付：alpha.52 / 2026.52.0已安装打开，51未测量初态的独立串行8项原生Undo/Redo/字体/重开及720帧导出/解码通过，回滚51。最初直接携工程冷启动未看到Editor列U24待证；其余拖动/U23和全部发布门槛未完成。

2026-11-01源码更新：U22c3b1已修自动文本贴合清空Redo；120项界面、类型/前端、Chromium14×2及本机WK14通过。安装仍51/回滚50，下一b2完整包按初始配置复验；不能把组件成功当51缺陷已在安装版消失。

2026-11-01最新交付：alpha.51 / 2026.51.0已完整编译、安装并打开，回滚50；实际首页滚动722→722、音频跨段不误写、画布终点保持、保存/重开、三轮重播与720帧导出/解码通过。首次文本几何校正后的重做失效被实际发现，U22c3b优先修复，不称本轮全绿。证据next/verification/2026-11-01-alpha51/；旧49与重复50已清理。

2026-11-01恢复推进：U22c2b1已修文字/遮罩/音频拖动监听所有权及排序后错写/节点重建，音频淡入淡出与选中索引保持同步；39新增+70原有界面、类型、Chromium39×2加真实鼠标、本机WK39通过。安装仍50/回滚49，下一优先打完整阶段包并实际验收合成编辑器，再继续其他拖动/自动缩放；U22父项及发布门槛不关闭。

2026-11-01最新：U22a移动旧布局回跳、U22b角点缩放与原生尺寸映射源码完成，含原生适配轴修正及跨片段尺寸选择回归；21局部+62界面、Chromium22、WK、原生/GPU/类型/前端通过。仍安装50/回滚49，完整包和实际编辑器验收保留。下一U22c其他控件拖动，随后U23自动镜头只一段；菜单改造排在功能缺陷之后。

2026-11-01恢复：U20b6b1实际功能状态检查完成（26观察），模式/来源/菜单取消与参数保持通过；移动页滚动保持实测失败（锚点y765→1009），新增U20b6b2优先修复，U20b6b及父项保持未完成。当前50/回滚49，本轮无产品改动；局部基线41项与原生/前端通过，证据next/verification/2026-11-01-home-mode/。

本文件是当前任务顺序唯一真源。每项以实现、验证、提交、日志为完成条件；恢复时先核对工作区，不能凭上一次口头说明判断。旧 Qt 队列存于 [历史归档](queue-20261004-qt-archive.md)。

## 目标与授权

推进 macOS 完整中文、本土化与内部发布审计，新增预览全屏及按实际分辨率选择预览清晰度，并推进 Windows、Linux 适配。保留全部视觉效果；不以关掉效果或降低导出质量换性能。跨平台是否可用以目标平台构建与运行证据分别判断。

继续已授权的 origin GitHub 普通推送与回滚标签；不改写历史、不公开发布、不触发额外收费资源。允许本地修改、构建、合成验证和已授权的可再生垃圾清理。实机验收延期，Android 网络程序与网络设置不动。进入无人值守时应用为 alpha.37（U03 后安装 alpha.38）；开始时存在本会话尚未验证/提交的计时与安全保存修改，先完成它们，不覆盖。

额度：已按用户更换后的账户重读，2026-10-29恢复后新账户短周期已用8%、周已用17%，旧账户92%不沿用；不能沿用此前账户100%的读数。阶段开始/结束及长构建间检查；已用 85% 起不接大型新项，92% 起收尾当前完整单元并暂停，保留验证结果、可回滚提交和待办。该读数不是逐请求实时计费保证。当前工具没有轮次数参数，不使用 DSH 专有接口；由本会话 goal 工具续轮。

## 队列

用户2026-10-31晚间已允许空闲时弹出测试。U21b2a已交付alpha.50并实测13项Main/三轮合成重播，49置顶无法全屏已修正；当前50/回滚49。下一U20b4b菜单取消协议；U21b2b录制浮窗、U20b6b实际模式/来源切换与观感、完整中文/审计/导出和Windows/Linux目标仍未完成。U20b6a此前45+11相关/完整类型与前端/基线41项源码通过已合入50，但不因入包关闭实际观感项。两项严格色度失败与硬件MP4运行间差异保留。

2026-10-30本轮收尾：b1ff6ad已远端备份，诊断菜单/库标签源码完成且尚未打包；当前48/回滚47。结束额度实读短周期92%/周45%已用，按既有条件授权收尾后请求暂停，不标完成。恢复后先核对日志与工作区，继续U20b4b取消协议/原生菜单、合并700cb38与b1ff6ad新包及实际验收；所有父目标保持。

- [x] U00 建立当前源码局部基线、检查独占与旧队列迁移。验收：`node scripts/jianku-unattended-check.mjs` 通过，保留既有严格原生检查的 15 通过/2 失败记录，不称全绿。结果：Rust 编译/格式、4 项保存故障、1 项计时、34 项前端与静态构建通过；证据 `next/verification/2026-10-27-unattended-baseline/`，检查点 `next-unattended-20261027-baseline`。
- [x] U01 完成播放分段计时和主线程消息循环诊断入口，修正旧 headless 验证的壁纸回退结论。验收：合成长工程回零重播追踪、原始报告和分段分析落盘，异常不靠放宽阈值消除。结果：34 操作窗口/25 重播/4007 阶段检查、23 项交接回归及入口保护通过；观察工具干扰记录与原始离群值保留，读回等待和 GUI 时序继续待办。证据 `next/verification/2026-10-27-playback-timing/`，检查点 `next-checkpoint-20261027-playback-timing`。
- [x] U02 完成配置原子保存、失败临时文件清理、可见的自动保存失败与重试。验收：故障注入/只读/非普通文件/重试检查通过，保存/关闭/导出链路回归。结果：工程 159 项/前端 39 项通过，6 项文件故障检查、类型/编译/Clippy 通过；源码与调用链完成，打包交互验收并入 U03。证据 `next/verification/2026-10-27-project-save/`，检查点 `next-checkpoint-20261027-safe-save`。
- [x] U03 为 U01/U02 交付完整 macOS 阶段包。验收：优化构建、签名/版本/安装路径确认，普通工程可打开，独立合成工程上的持续保存失败提示/恢复重试/退出实际验证，保留上一版、GitHub 提交和回滚标签。结果：alpha.38 已安装打开，五项打包保存交互通过；540 帧/PCM 与 alpha.37 一致，6 程序和签名核对通过，清理约 3.25 GiB 实测空间；证据 `next/verification/2026-10-27-alpha38-safe-save/`，标签 `next-v0.2.0-alpha.38`。
- [ ] U21 首页采用普通窗口，默认不置顶；用户可切换并持久保存置顶偏好，权限引导返回/重开/显示恢复不覆盖偏好；关闭、最小化和全屏实际验收，录制悬浮窗置顶保持。查明最小化/最大化被禁用、Main转NSPanel且FullScreenAuxiliary、权限返回硬编码true的路径。先源码/回归，再完整包和实际窗口验收；不扩改全部窗体层级。
- [x] U21a 首页普通窗口/原生三按钮与持久置顶偏好（默认false）、权限返回按最新选择与非Main浮窗原值还原、串行与保存失败回滚；43+26前端、12原生设置+1实际接口生成、Rust/类型/前端/格式通过。旧48实测AXDialog/层级5，源码完成，实际49另验；证据next/verification/2026-10-31-main-window/。
- [ ] U21b alpha.49完整构建、签名/指纹/安装，实际Main置顶开关与重启保持、关闭/重开/最小化/全屏往返及播放；保留48回滚，确认录制控制浮窗仍置顶，再关闭U21父项。合并700cb38/b1ff6ad前次未打包源码，其他UI继续。
- [ ] U18 3D 运镜舒适度专项：以用户已认可的现有缩放为基准，检查速度/加减速连续性、旋转与平移缩放的时间映射、按实际运动估计的动态模糊、预览与导出帧率一致性。验收：保留修改前后相同素材、相同画质的对照；逐帧/轨迹与渲染回归通过，不能直接把旋转角套用线性像素模糊，也不擅改已认可的普通缩放；最终观感仍需用户确认。
- [x] U18a 补齐 3D 透视运动动态模糊，与固定焦外分开；保持普通画面、静态 3D 和关闭模糊路径。验收：轨迹/切点/强度/极端值单测，原生 GPU 实际导出与原版逐帧对照，分辨率和音频保持。结果：336 项渲染库通过/6 忽略（含 17 项 3D），七组各 540 帧；四组 2160 帧完全保持，移动三组变化，全部 PCM 相同；证据 `next/verification/2026-10-27-3d-motion/`，检查点 `next-checkpoint-20261027-3d-motion`。应用仍 alpha.38，速度与整包待 U18b/c。
- [x] U18b 默认 3D 速度使用与普通缩放一致的弹簧依据，保留明确选择的线性/自定义曲线和关键帧意图。验收：前后端采样一致、端点与速度连续性、变速/重排/定位确定性及真实片段对照；需要绑定变化时实际生成，禁止手改生成文件。结果：341 原生/121 前端（2424 点）通过，实际生成绑定；24 次 GPU 导出，旧配置 3780 帧及清晰分割 540 帧保持、PCM 相同。证据 `next/verification/2026-10-28-3d-spring/`，检查点 `next-checkpoint-20261028-3d-spring`；整包/非整帧模糊接缝及观感继续 C，实验 GPUI 缺既有依赖未验。
- [x] U18c 集成 3D 改进，先检查带模糊的非整帧分割/120fps 曝光接缝和既有预设近景构图/缩略卡比例，再生成可试用阶段包并保留修改前后视频。验收：打包界面/导出、普通缩放回归、性能与签名/运行路径核对，最终观感待用户确认；完成后再关闭 U18 总项。 结果：alpha.39 已安装/打开，344 原生检查、7560 对组件帧及 1620 对打包帧/PCM 通过；实际切换/保存重开/回零重播/界面导出通过，六程序签名/指纹一致，整体观感仍待用户确认，父项 U18 保留。证据 `next/verification/2026-10-28-3d-integration/`。
- [x] U04 预览清晰度改为具体分辨率：144p、360p、480p、540p、720p、1080p、2K 等，并保留适合当前素材的原始清晰度。验收：选项对应实际渲染像素，比例正确，不把小素材上采样伪称更清晰，导出设置不受影响。 2026-10-28恢复后前台菜单验收通过，见 `next/verification/2026-10-28-preview-interaction/`；产品源码/安装包仍alpha.41。
- [x] U04a 原生实际像素 catalogue、旧设置迁移、普通播放中的尺寸更新与前端组件。验收：真实接口生成、类型/构建/严格检查、140 画布组合、28 播放/19 前端及 18 次 GPU 像素缓存/不中断时钟音频观察通过；仅组件，未安装新包。证据 `next/verification/2026-10-28-preview-resolution/`。
- [x] U04b 统一准备阶段、初始首帧和交接的来源感知清晰度；消除旧 1248×702 默认与硬编码测试误导。验收：早期/普通状态和不同源/比例的实际帧尺寸一致，迁移/播放/接管不重置时钟或丢效果。 结果：原生准备实际帧/暂停/并发定位/同一音频代次及预留接管、PCM接管、三种默认来源限制通过；28播放、104前端、3目录（140组合）、生成接口/类型/完整前端/严格核心Clippy/格式通过。证据 `next/verification/2026-10-28-preview-preparing/`；仍未安装新包，U04c待验。
- [x] U04c 交付完整预览分辨率阶段包。验收：实际菜单/清晰度切换/小源上限/播放/保存重开，预览设置不影响导出，签名/运行路径/回滚与源码备份确认；完成后才关闭 U04。 2026-10-28恢复后前台菜单验收通过，见 `next/verification/2026-10-28-preview-interaction/`；产品源码/安装包仍alpha.41。
- [x] U04c1 修正版 alpha.41 完整打包、安装/归档/六程序签名指纹、实际像素/小源偏好与界面导出验收。结果：alpha.40实测发现并修复回退覆盖偏好；alpha.41复验通过，两个导出对照1080对画面/PCM一致，当前41/稳定回滚39及独立示例保留，证据 `next/verification/2026-10-28-preview-package/`。
- [x] U04c2 前台可用后实测清晰度菜单逐项选择、禁用项和播放中直接切换，再关闭U04c/U04。当前系统前台为UserNotificationCenter，激活无效，未读取具体通知或代改权限；后台AX和存储重开检查不能代替此项。 2026-10-28恢复后前台菜单验收通过，见 `next/verification/2026-10-28-preview-interaction/`；产品源码/安装包仍alpha.41。
- [x] U05 增加预览全屏与退出操作。验收：同一预览渲染链路，播放/暂停/定位、Escape 返回、窗口尺寸与清晰度工作正常，保留效果与项目状态。 alpha.44补齐气泡消费Escape的处理，实际单次退出/菜单优先/原系统全屏保留通过，见 `next/verification/2026-10-28-fullscreen-escape/`。
- [x] U05a 同一画布全屏、播放/暂停/进度/质量菜单与阶段包。结果：43项前端、类型/原生release构建通过；实际播放304条元数据帧号0→318，暂停240帧定位、普通Escape/窗口恢复、质量切换、0帧载荷与配置不变；三处六程序签名/指纹核对，当前43/回滚41保留。证据 `next/verification/2026-10-28-preview-fullscreen/`。
- [x] U05b 核对并修复既有系统全屏下Escape与提示气泡冲突。结果：51项回归、类型/完整release、实际悬停单次退出并保留native=1、菜单仅关闭菜单、窗口恢复和暂停像素一致性通过；alpha.44已安装/打开，三处六程序签名/指纹相同。证据 `next/verification/2026-10-28-fullscreen-escape/`。
- [ ] U19 用户2026-10-28新增优先项：重绘轻薄现代浏览器外框，参考DogSC但保持产品差异；补齐3D运镜时的柔和阴影，核对圆角、内框/边距/背景等设置与正面一致。验收：固定素材/参数前后对照、正面与倾斜/运动/边界/关闭阴影、预览/导出/不同分辨率与默认配置核对，不退化现有普通缩放曲线与模糊效果；44全屏已独立交付，45浏览器/阴影整包待U19c。调查发现lib.rs主动用1-activity衰减阴影至零；DogSC在投影后alpha生成阴影，参考固定commit 567fd6ed3bf113227dcf3e815f87ce60f0b69497。
- [x] U19a 重绘Browser共用工具栏组件。结果：浅/深色、紧凑网址与窄画幅、中文resvg图已核对；四项Raster回归及最终release check/格式通过。组件证据 `next/verification/2026-10-28-frame-shadow/`，安装仍44，不称整包交付。
- [x] U19b 补齐屏幕透视投影后的柔和阴影，保留现有参数及进出连续性，核对原先仅虚化/摄像头/MacBook特例。结果：353项渲染库/严格Clippy/check通过，真实GPU验证不透明前景保持、投影阴影与预览/导出一致；六组540帧全片及两组旧参数兼容已核对，普通macOS/关闭阴影各540帧及全部PCM保持。仅虚化保留平面阴影，MacBook烘焙阴影保持；画中画自身阴影仍沿用旧衰减，未称已修复，记录后续专项。证据 `next/verification/2026-10-28-frame-shadow/`；45完整包待U19c。
- [ ] U19c 固定同素材前后完整导出、0阴影/普通2D/非Browser回归，交付完整包并打开正常/压力示例，签名/源码与回滚、用户观感留证。
- [x] U19c1 alpha.45优化整包安装/归档、三处六程序严格签名/指纹、三组随包导出1620帧/PCM一致、720p/4K成片、实际全屏3秒/180帧与倾斜阴影截图已核对；当前45/回滚44，清理4个旧应用副本约1.18GiB，所有工程/媒体保留。证据同U19目录，源码2cf083f。
- [ ] U19c2 继续45实际播放/暂停/回零、退出全屏及压力工程UI验收：已通过自有CG窗口命中读取404个编辑器AX节点；旧AXWindows标题/角色假设不适用，实际播放/暂停/回零和全屏退出仍待，不将只读定位成功当交互通过。
- [ ] U19d 摄像头浮窗独立投影阴影：当前屏幕修复不涵盖camera自身旧3D衰减；与屏幕分开保留各自参数、圆角/抠像和层级，验证CameraOnly/MacBook/关闭阴影不退化。
- [x] U19d1 独立摄像头阴影渲染组件：各caster参数/轮廓独立、共同前景恢复，不拆原曝光；354库/6忽略、严格Clippy/check、GPU前景/透明/转场12240→0与无留白边界通过。十组完整片已比较，四个应保持路径2160帧相同、全部PCM同；零阴影首次297帧差异仍保留父项，不能用重复成功冒充解决。证据 `next/verification/2026-10-29-camera-shadow/`，应用仍45。
- [ ] U19d2 归因零阴影MP4运行间差异：首次第243..539帧不同，同一新CLI重复及ProRes540帧又与旧全同；原始视频/哈希/严格失败保留，核对原始帧、零拷贝/编码及重复稳定性，未查明前不关闭成片门槛。
- [x] U19d2a 原始NV12交接与既有差异定位：6480帧交接无差异，旧45/新组件540帧原始流逐字节相同；未修改45也复现318帧异常。精确独立表面重放/复制诊断一致，单补BT709仍431帧异常，不能宣布根因或稳定性解决。探针已撤销并重建干净CLI，证据 `next/verification/2026-10-29-nv12-input/`；未改生成绑定/用户素材。
- [ ] U19d2b 继续核对真实GPU IOSurface写入完成、缓存、池复用与异步编码读取/释放；复制诊断不能作为产品性能方案，不能仅凭多次未复现关闭门槛。保持原失败与独立假设记录，必要时先推进不依赖此项的中文审计，46交付仍明确待验。
- [x] U19d2b1 释放边界及seed发布两个候选验证：6480个异步释放回调原始Y/UV前后未变，仍331帧异常；12960次seed更新未改像素，仍349帧异常。两条假设均未形成修复，产品代码/干净CLI不变，证据 `next/verification/2026-10-29-surface-lifetime/`；父项/成片门槛不关闭。下一可独立任务取U06a，U19d2b在U11继续。
- [ ] U19d3 组件验收完成后生成46完整包，核对安装/归档、签名/指纹、实际播放与退出全屏、摄像头/CameraOnly/MacBook交互，再清理旧中间应用。
- [ ] U06 逐页中文与本土化审计，输出静态扫描及实际页面台账。验收：首页、库、编辑器、设置、演示、截图、设备、权限、导出、错误/空态/菜单逐面记录，不把用户内容和技术格式名误改。
- [x] U06a 建立静态/人工源码台账：288份源文件、2331候选（1715机制已识别/614调用链待核/2品牌回退），词典占位符0不一致；17条人工复核、14区域台账及6处初始化翻译时机待验。3项i18n/Node语法/局部Biome、重复报告一致与拒绝覆盖通过；不是界面汉化完成，U06父项/实际验收保留。见 `docs/汉化与本土化审计.md` 和 `next/verification/2026-10-29-localization-audit/`。
- [ ] U07 修复 U06 发现的编辑器/时间线/导出遗漏。验收：中英切换、插值、单位和运行包页面核对，默认工程名使用本品牌，第三方许可保留。2026-11-07 源码批次（alpha.91 基线）：字幕生成失败提示两处改走 localize；编辑器关闭保存提示、快捷键标题/说明、item/items 等英中缺口已补词典；i18n 3 项、tsc、Biome、审计复跑通过（可执行候选 99→64、占位符不一致 0）。运行包中英切换核对待 alpha.92，父项不关闭。2026-11-08 第二批源码（alpha.99 基线）：设置通用通知/麦克风/增强声音三项描述、录制倒计时选项、反馈测试时长选项、Google Drive 状态按钮（Waiting/Opening/Connect/Active/Use/Testing/Test）、编辑器音频段标题与回退标签改走 localize；en 词典补译 3 条描述+4 条残留中文键（录制后自动运镜/工程静音/画面位置/窗口标题），zh 补 6 条。tsc/Biome/i18n 3 项通过；审计可执行候选 64→53、无占位符不一致、无“中文键未翻译”残留。运行包页面核对待 alpha.100。证据 next/verification/2026-11-07-localization-batch。alpha.92 实际包：快捷键页中英（编辑器快捷键/Editor shortcuts 及说明）、反馈页（支持/Supported）、首页（打开工程/Open project、系统声音/System audio、新捕获使用此设置/New captures use this setting）已核对；Pro 门控的集成状态、不支持分支、changelog 失败、item/items、权限引导未在界面出现，保留复核。证据 next/verification/2026-11-08-alpha92-localization。
- [x] U07a 源码修复L01-L04：六类多选完整句子与按当前语言格式化、裁剪吸附提示、3D按钮、图轨导入/空态；新增15中文键。6项格式+3项i18n、类型/完整前端构建/局部Biome和复扫通过。安装仍45，实际新版UI/中英切换待阶段包，不关闭U07父项；证据 `next/verification/2026-10-29-editor-localization/`。alpha.100 实际包验证设置/反馈本地化主项；alpha.101 验证三组下拉选项中英显示，设置页英文扫描无 UI 残留；Close window 语义修正待 alpha.102。
- [x] U07b 核对安装45只读控件树新发现的无障碍文案：ClipTrack添加转场的动态aria-label、Timeline删除全部3D镜头的deleteTitle，连同共享轨道标题的其他调用逐项修复；不执行删除动作验证，不把本轮未覆盖项当已完成。结果：添加转场使用完整插值、TrackRow统一翻译三种删除标题，未执行删除；实际包待U20a2。
- [ ] U08 修复 U06 发现的首页/设置/权限/库/设备/演示/截图遗漏。验收：同上，账户入口仅本地敬请期待，不跳上游服务器。2026-11-07 源码批次：Google Drive/S3 集成状态与按钮、集成总览 Managed/Configure、反馈 Supported/Not Supported、更新日志失败提示改为中英词典；捕获外观 5 条、首页系统声音/打开工程、权限引导、快捷键标题等中文硬编码改走 localize；词典 zh +14／en +12，i18n/tsc/Biome/审计通过。实际页面中英切换与权限页实测待 alpha.92，父项不关闭。第二批源码同 U07：设置通用/反馈时长选项、Google Drive 按钮状态、编辑器音频标题本地化；en 词典残留修正；审计候选 64→53。实际页面待 alpha.100。alpha.92 实际包已核对 Home/快捷键/反馈的中英文案（见 U07）；Google Drive/S3 状态与 Configure 等因 Pro 门控未显现，权限页/不支持分支等保留复核。证据同 U07(next/verification/2026-11-08-alpha92-localization)。
- [x] U07c/U08c 本地化后续验证：alpha.102 已验证 Close window（英）/关闭（中）；英文首页扫描发现模式标签「视频/截图」与捕获来源「窗口/区域」仍中文，已源码改 Mode.tsx label/description、new-main name 走 localize 并补 en 词典，待 alpha.103 复验。另批量把编辑器 12 个组件 95 处未本地化英文标签/描述（ConfigSidebar/KeyboardTab/CaptionsTab/text-segment/three-d/渐变/图片/颜色校正等）改走 localize（词典已有中文，zh UI 直接生效），tsc/Biome/i18n 通过。alpha.103 实包：英文首页 CJK 残留 0（Video/Screenshots/Window/Area/Camera Only）；中文编辑器 3D 面板显示 外观/景深模糊/时间与高级设置/焦点/视角，无英文遗留。余下编辑器其它面板与首页库/设备/演示/截图英文页面待逐面扫描，U07c/U08c 保持开放。证据 next/verification/2026-11-08-alpha103-editor-l10n。alpha.103 补充扫描：编辑器选中 5 类轨道片段、录制库、截图库、演示模式下英文界面仅用户内容中文，无 UI 残留；未覆盖深层折叠面板/导出/颜色校正/渐变、设备页、截图编辑器工具栏。证据 next/verification/2026-11-08-alpha103-l10n-scan。中文编辑器扫描发现片段标题模板仍英文（Caption 1/Keyboard/Mask/Zoom/Clip/Text/Editing style），已源码改走 localize + zh 词典（字幕/按键/遮罩/缩放/片段/文本/编辑样式），tsc 0/Biome 干净。alpha.104 实包：选中字幕→字幕 1、文字→文本 1+样式、遮罩→遮罩 1；按键/缩放/片段/编辑样式与英文回退未捕获，U07c 保持开放。证据 next/verification/2026-11-08-alpha104-titles。alpha.101 实包三组下拉中英显示通过（Open editor/Do nothing/关闭／打开编辑器／不执行操作），英文设置 11 页扫描除用户工程名外无中文 UI 残留；英文主窗口选项 “Off” 语义应改 Close window（源码已改，待 alpha.102）；剩余首页/库/设备/演示/截图与编辑器/时间线/导出逐面英文扫描未完成。证据 next/verification/2026-11-08-alpha101-localization。alpha.104 补扫：英文截图库仅用户截图名中文、截图编辑器仅图片内用户文字中文，均无 UI 残留；设置 11 页/首页/录制库/演示模式此前已扫。U07c/U08c 关闭；残余（深层折叠面板逐项、设备/区域选择对话框、全屏/演示输出浮层、截图编辑器工具菜单全展开、capture mode details 面板未打开）转父项 U07/U08 跟踪。证据 next/verification/2026-11-08-localization-sweep-en。
- [x] U08a 修复常用非编辑器显示调用L05-L09/L11：首页设备/目标空态、片段数/失败分支、隐藏录制快捷键提示、恢复数量与托盘最近项目；仅翻译默认文案和完整句子，不改设备/文件名和内部枚举。类型/词典/原生局部检查通过后合并阶段包；自动化/其他设置继续U08父项。结果：15新中文键、3项i18n、类型/release原生check/格式/占位符检查通过；仍45，运行待包，证据next/verification/2026-10-29-home-localization/。
- [ ] U20 用户新增：统一首页/编辑器/设置/截图/演示的控件、菜单、选项卡和文字过渡，以新版DogSC交互为参考，保留产品差异和直接响应的预览/时间线。逐项盘点实现/实测，不以只改全局CSS宣称全部完成。
- [ ] U20a 共用菜单、选择器、文字过渡与面板切换基础，修复快速反向/取消状态；首页与编辑器共用设置接入同一控件。验收：键盘/取消/滚动/禁用/连续切换、减少动态效果、实际包页面核对；设备与其他低频页面继续U20父项。
- [x] U20a1 共享控件/文字/菜单源码：19处原生select、共用菜单及23处裸弹层/折叠区、首页共享分组/控件、标签文字与切换中断修复；12项DOM交互/相关回归、类型/前端/44文件Biome通过。不是实际界面全绿，安装仍45，证据next/verification/2026-10-29-interface-unification/。
- [ ] U20a2 生成46整包，核对签名/运行指纹、实际首页和编辑器的菜单/文字/折叠/连续切换/滚动/禁用；保留上一版并打开试用。U19d3完整摄像头验收与已知导出门槛独立保留。
- [ ] U20b 依界面台账继续设备/自动化原生选择、库/权限/导出/弹窗与截图操作，补齐全部入口的交互与动效，不能用共享CSS命中当运行完成。
- [x] U20a2a alpha.46（2026.46.1）整包安装/归档/六程序签名指纹与独立示例打开；13控件/16回归/类型/前端/原生通过。实际首页菜单/连续切换/阴影折叠和配置保持、编辑器按键/字幕切换通过；正常重开恢复普通窗口。只完成本子项，父项不关闭。证据next/verification/2026-10-29-interface-unification/。
- [ ] U20a2b 续验字幕模型菜单/文字切换观感、全屏退出与回零重播（alpha.106 补：Ctrl+Cmd+F 进入 1680×1050 全屏、空格播放 0:02.28、暂停、退出恢复 1680×953；Home 键未重置、面板「回到开头」回零 0:00.00；跨 Space/菜单 Escape/减少动态效果等仍开放。证据 next/verification/2026-11-08-fullscreen-toggle）（2秒短观察仍0秒未判通过）、菜单Escape/减少动态效果/语言切换与剩余输入；新包全屏编辑器移至另一Space时当前可见窗口工具不可达，不能将投递动作当结果。正常退出重开已恢复，应用未强退。旧workspace/mobile-recovery smoke选择器还需适配共享控件。
- [x] U20a2b1 alpha.46自制工程实测：3次编译期间+3次基线结束后的暂停/回零重播均连续走时；全屏Space过渡后读取退出控件并退出，1275×800恢复。41项局部基线/格式/原生/前端构建通过；未据未复现宣布偶发卡死修复，首批画面准备等待继续跟踪。证据next/verification/2026-10-29-alpha46-replay/。
- [x] U20b1 自动化设置的旧原生选择菜单改为共享ChoiceSelect，补齐当前值/选项、无条件规则完整句子及规则摘要的本土化；保留规则/预设名称、命令模板与内部枚举。验收中英往返/未知值/禁用/选择；内部条件/动作模型保持不变，实际执行不在此项范围。结果：13调用/共享展开、61键、39检查/类型/前端/Biome/占位符通过；安装仍46，证据next/verification/2026-10-29-automation-ui/。
- [ ] U20b1p 生成下一完整包，核对签名/运行路径、自动化菜单/折叠与语言往返、模型选择/文字过渡；不执行用户规则或网络动作，保留当前回滚及其他页面待验。
- [x] U20b1p1 alpha.47/2026.47.0安装、归档、三处六程序签名指纹和重开；中文摘要/展开/自定义120值/菜单实际打开通过，临时停用规则/语言恢复，旧45及重复46应用清理。39源码检查保持；证据next/verification/2026-10-29-alpha47-interface/。不是全部运行验收通过。
- [ ] U20b1p2 修复实测30 FPS/60 FPS动态单位漏译，继续直接选择、收起完成、语言往返、Escape与文字/菜单观感；当前47，不因构建成功关闭U20b1p父项。接续其他低频页面与原目标。
- [x] U20b1p2a 帧率源码：六处常用译文与一个动态插值键修复，旧47仍未包含本批；词典插值/类型/相关回归通过，实际新包另验。
- [x] U20b1p2b1 实际47规则展开/收起：展开出现自定义120控件、收起800ms后控件移除。停用规则/原语言恢复；鼠标选择/Escape未改变状态，不能据事件投递或权限预检当通过，语言与观感保留。
- [x] U20b2 通用设置五个录制行为菜单接共用选择器，保留数字/枚举和0/未知值；17控件+23相关、类型/前端/5文件Biome/词典通过，恢复基线41项通过。仅源码，安装47；证据next/verification/2026-10-30-settings-choices/。
- [x] U20b3 首页摄像头/麦克风选择改共用菜单/文字过渡，保留权限申请/录制中禁用、设备名称、音量指示/预览操作；空态与断连/开合回归，实机仍延期，后续集中打包和实际验收。结果：两个浮层原生菜单、首页搜索/详情与目标导航共用动效，按钮并列/完整禁用；26控件+28相关、类型/前端/14文件Biome通过，旧4警告保留。安装仍47；证据next/verification/2026-10-30-device-controls/。
- [x] U20b3p 合并帧率/通用菜单与设备入口生成alpha.48/2026.48.0；三处六程序签名指纹、13项实际功能检查和重开通过，47回滚保留，约605MiB旧应用副本清理，数据恢复。模型/观感、物理及其他页面保留；证据next/verification/2026-10-30-alpha48-interface/。
- [x] U20b1p2c alpha.48实际帧率选择30→60→30、数字/其他规则字段保持、Esc取消、收起控件移除及中英实时往返通过；测试规则停用且原数据恢复。观感保留父项。
- [ ] U20b4 录制选择面板模式/倒计时/窗口过滤等选择统一到共用菜单/文字过渡，保留采集设置值、权限与默认行为；源码验证后实际包另验。随后库/导出/截图与原完整目标。
- [x] U20b4a 录制选择浮层主操作/模式/了解入口接共享文字过渡，完整句子本土化和已有账号提示调用翻译，显示器刷新率Hz；26控件+9相关、类型/格式/词典及完整前端验证，当前仍安装48、未打包。本轮未改原生菜单；全局Esc所有权风险已追踪，证据next/verification/2026-10-30-picker-text/。
- [ ] U20b4b 建立按当前picker会话/窗口的菜单取消所有权，保留热键锁异步派发与过期状态清理，再迁移模式/倒计时/过滤菜单；第一次Esc只取消菜单、下一次退出浮层，快速反向/切屏/关闭/采集开始和设备菜单/区域选择需回归。若改绑定按实际生成流程，不能只stopPropagation或前端注销快捷键。
- [x] U21b1 alpha.49完整包、三处六程序签名指纹与安装；默认普通窗口/层级0、Pin保存与重启保持、最小化/恢复实际通过，合入前次未打包源码。用户工作不允许前台遮挡后，恢复Pin关闭并正常退出，只清理旧应用副本，当前49/回滚48。
- [x] U21b2 窗口实际验收分项：U21b2a已完成Main及合成播放，录制浮窗实际置顶仍待；U21/U21b父项保持，证据next/verification/2026-10-31-main-fullscreen/。alpha.96 实际包：主窗口默认普通窗口 layer 0、置顶开 layer 5 且跨重启/关闭重开保持；最小化恢复 1120×800@(250,98)；全屏 1680×1050@(0,0) 进入退出尺寸位置恢复；红钮关闭不退出应用、open -a 可重开。录制浮窗置顶仍归 U21b2b，U21 父项保持。证据 next/verification/2026-11-08-main-window。
- [x] U21b2a alpha.50/2026.50.0完整优化编译、打包、临时签名与三处六程序指纹、归档/安装/打开；13项真实Main检查含普通/置顶/重启置顶全屏、原层级恢复、最小化、关闭重开通过。三轮自制工程回零重播/22采样持续走时；Pin/几何恢复，未据此关闭偶发播放项。首次证书签名失败及显式临时签名恢复分别保留。当前50/回滚49，旧48和重复49包清理。
- [ ] U21b2b 用本机可控合成窗口实际确认录制中控制浮窗仍置顶；未动其builder不等于实际运行通过，设备/会议实机继续延期。
- [ ] U20b6 首页模式与电脑/移动来源切换统一：两个模式目前独立MotionPresence，旧页退出与新页进入会重叠参与布局；电脑来源使用display直接切换，移动页另管visible。改成同一先退出后进入的时序，保留Presentation/MobileRecorder常驻及连接/查询状态；验证快速反向、焦点/禁用、减少动态效果和实际包，不通过卸载设备组件来获得动画。
- [x] U20b6a 后台切换源码及 DOM/异步回归完成：每层一个面板参与布局，保留节点/输入/滚动状态，菜单随隐藏取消且不写值；最新模式请求优先，晚返回/关闭失败/录制锁定不得覆盖新状态。模式请求返回是否接受，两处库入口拒绝过期续操作。恢复后最终45项共享控件/面板、11项异步请求、完整类型/前端及9文件Biome通过，基线41项通过；`next/verification/2026-10-31-workspace-motion/` 已更新最终证据哈希。本单元源码提交备份，实际安装仍49，不关闭父项及包/观感验收。
- [ ] U20b6b 已合入alpha.50，用户已允许空闲时弹出；待实际核对首页模式/来源切换、菜单/文字观感、移动连接保持与滚动，实机设备延期不标通过。 2026-10-31晚用户暂停续轮；单次录屏→演示→录屏AX状态及原Pin/几何/比例恢复已观察，未完成来源/菜单/快速反向验收，记录next/verification/2026-10-31-home-mode-observation/，恢复先续本项。
- [x] U20b6b1 alpha.50实际首页功能检查与问题定位：26项AX功能状态观察，含模式/来源往返、两类菜单随隐藏取消/Esc不写值、各三组连续反向最终状态及移动页可滚动。Pin/比例/几何及原录屏/电脑恢复，未启动采集或输出；发现真实滚动保持失败另列b2，未关闭U20b6b/父项。证据next/verification/2026-11-01-home-mode/。
- [x] U20b6b2 移动页滚动丢失修复及alpha.51实际复验完成：旧版765→1009，修复Suspense刷新拆节点后，组件Chromium/WK保持且51完整首页722→722、窗口/来源/模式保持；a/b证据见下。设备连接与完整动效观感仍按父项另验。
- [x] U20b6b2a 查明并修复刷新重新进入Suspense拆走滚动节点：MobileRecorder读取已完成查询latest，保持首次加载/后台刷新与新结果，设备刷新期间禁用采集并加入口检查。49项界面回归、完整类型/前端/作用域格式通过；真实Chromium普通/减少动态效果14项滚动保持，本机WebKit组件前300→0后300→300。源码完成，安装仍50/回滚49；证据next/verification/2026-11-01-mobile-scroll/，父项不关闭。
- [x] U20b6b2b alpha.51完整首页实测：切演示/回录屏后移动页锚点722→722、几何/来源/模式保持，5项状态及滚动检查通过，原来源已还原；未操作真实设备/刷新/录制，不据此关闭全部UI观感或实机项。证据next/verification/2026-11-01-alpha51/。
- [x] U20b5a/U08b1 诊断设置的流程/时长两处原生菜单接共用选择器/文字，修复结果标签及录制库模式/片段数漏译L12/L13；26控件+6相关、类型/格式/词典与完整前端验证，5中文键、未知值/作者名/内部结果保持。源码完成，安装仍48，本批未打包，未实际运行诊断；证据next/verification/2026-10-30-settings-localization/。
- [ ] U22 用户2026-11-01新报告：编辑器多处拖动频繁闪屏、偶发偏移和无法拖动。按用户要求当前U20b6b2收尾后优先，逐链路核对指针捕获/坐标变换、过渡动画和异步配置回写；用真实编辑器及独立合成工程复现，保证拖动期间连续响应且保存/导出一致，不牺牲视觉效果。alpha.89/91 已补缩放轨、按键轨、3D 轨、样式轨、图片轨、文字/遮罩轨、音频轨、字幕轨、场景轨、主轨与布局分隔条原生交互证据（next/verification/2026-11-07-zoom-native、keyboard-native、3d-native、style-image-native、text-mask-native、audio-native、captions-native、scene-native、main-track-native、splitters-native），连续画面闪屏与部分滑块仍未逐项完成。alpha.92 拖动场景连续取帧（3D 镜头移动，316 帧/8s，仅自有窗口）未检出整窗加载占位候选（基线 139 帧 luma 213.52–213.53、拖动后变化集中于预览区约 12.3%，最大相邻帧差 15.99 仅在拖动起点），历史 alpha58 的 4 段整窗占位未复现；不能据此关闭闪屏项或宣称已修，其他触发与短于取帧间隔的瞬态仍待。证据 next/verification/2026-11-08-drag-flicker-capture。alpha.99 快速反向拖动 3 轮（3D 段 +30px/轮、路径含 ±80px 反向，12s/490 帧）：整窗占位/亮度突变候选 0、取帧最大间隔 66.7ms、无 >100ms；整窗统计对局部微闪不敏感，仍不关闭闪屏项。区域聚焦补充：预览/检查器最大相邻帧差 0.10/0.07、亮度稳定；时间线最大 0.56 仅在片段移动时刻，无大面积闪变；降采样约 17px/块仍不足以证明亚块级微闪。证据 next/verification/2026-11-08-reverse-drag-flicker。
- [x] U22a 预览画面/摄像头移动松手后被旧布局拉回的组件复现与源码修正；等待最终位置、切换上下文取消拖动，修正超出边界画面缩放时中心夹取不一致。13布局+10画布+49原界面、类型/前端/格式、Chromium16项及本机WK组件通过，原生几何测试参数化/四组数据及release check通过；复杂尺寸校准候选被原生对照否定并撤下。源码完成，安装仍50/回滚49，证据next/verification/2026-11-01-canvas-drag/；不关闭U22或宣称视频闪屏全部解决。
- [x] U22b 原生缩放尺寸映射源码完成：共用截图布局、对齐输出取整/外框/内边距/样式固定画布，反求留白并等待最终缩放布局；修正原生适配轴误用完整画布比例及截图浏览器旧高度。756基础+756样式原生对照、42,006连续位置、21局部+62界面、Chromium22项、本机WK与9项原生/GPU、类型/前端/格式通过；证据next/verification/2026-11-01-display-resize/。安装仍50/回滚49，U22整体及完整包集成未关闭。
- [ ] U22c 时间线/其他控件分别复现：轨道拖动与时间线hover同时写previewTime、部分拖动缺少取消/指针所有权是待证线索，不能当根因结论；继续真实编辑器及独立合成工程核对滑块/缩放框/分隔条/轨道的闪屏、偏移及无法拖动，随后完整阶段包和实际安装验收。
- [x] U22c1 时间线拖动悬停竞争源码修正：原回调真实浏览器事件序列[6,4,null,4]，新共享回调在捕获按下或鼠标键保持时不改写／清空预览，修剪和播放头拥有预览；8新增+62原界面、类型/前端、Chromium两种动态设置及本机WK通过[4,4]→松手后[4,4,6]。证据next/verification/2026-11-01-timeline-hover/；模拟边缘时间，非完整轨道/视频闪屏验收，安装仍50/回滚49。
- [ ] U22c2 继续其余轨道真实移动/修剪与排序身份、取消/历史恢复、滑块/画布框/分隔条及混合样式；51已合入现有U20/U22修复并通过实际部分画布/音频/保存重开/导出，首次文本历史问题及用户完整场景仍待，不关闭U22。
- [x] U22c2a 文字轨道拖动终止诊断完成：提取原监听块、实际Solid/event-listener/Chromium下，blur或owner销毁后仍响应一次mousemove且finish为0，证据next/verification/2026-11-01-drag-cancellation/。仅诊断未修复；Audio/Mask相似结构及排序身份继续待证。
- [ ] U22c2b 下一优先修复拖动生命周期：鼠标松开/失焦/移除/上下文/删除/Esc清理旧事件并保证历史恢复一次；以真实组件验证排序索引与稳定身份，合入完整包验收。不能仅为关闭监听而在正常写入导致重建时中断拖动。
- [x] U22c2b1 文字/遮罩/音频真实轨道生命周期及排序身份修复：稳定片段对象、动态数组位置、原子更新及选择重映射，音频淡入淡出同接监听清理；39新增+70原界面、完整类型、Chromium39×2+真实鼠标和本机WK39通过，证据next/verification/2026-11-01-track-drag/。中断保留最后有效值，历史结束一次；未打包/未证明完整视频闪屏已修。
- [x] U22c2b4a alpha.89 重开工程后文字轨起点附近拖动被识别为新建文字段而非起点裁剪（文字段 1.473–2.473、x=371 起拖生成 1.473–2.473/2.473–3.473/3.473–4.473，两次撤销复原；同一窗口未重开时 x=326 扩左正常）。复现并核对起点手柄命中容器/悬浮状态、预览时间与车道新建手势竞争；未定位前不判缺陷，不关闭 U22。结果：定位为片段左缘 1px 边界行为——左缘像素（组左缘 x=399）归车道背景新建，x=400 起 1px 内侧即命中起点手柄（minDuration 1s 钳制时 no-op 且不增撤销）；先前记录含一次多余撤销导致基线错位，非产品缺陷。证据 next/verification/2026-11-07-text-start-handle-probe；如要优化边界命中区另立界面项。
- [x] U22c2b4b 撤销/重做快捷键焦点与初始历史：alpha.91 基线 undo enabled=1（无编辑）、一次空撤销步骤；点击时间线后 Cmd+Shift+Z 可恢复一次但紧接 Cmd+Z 不生效。复现并核对焦点元素/全局键盘监听/原生输入框消费与初始历史来源；未判定前不判缺陷。证据 next/verification/2026-11-07-history-redo。 alpha.92 复现：打开后第一次撤销只把 captionSegments 的 6 个 start/end 从整齐小数值改成 float32 精度值（配置哈希 a403b9a5→a0a2f0a0，主轨/字幕/缩放可见状态不变）；AX 焦点矩阵显示 Cmd+Z 在 AXWebArea 生效、在工程名称 AXTextField 被 editorShortcutBlocked 拦截（符合设计），滑块场景坐标未命中不做结论。根因候选：context.ts 字幕投影 effect 无条件写 timeline.captionSegments（含浮点抖动）被历史追踪。源码修复：投影前比较 derived 与当前 track（id/text/start/end/words 1e-6 容差），仅实际变化才写；tsc/Biome/21 单测通过。实际包验证待 alpha.93，见 U22c2b4b1；证据 next/verification/2026-11-08-undo-history。最终：第二版 053eec5 用 applyDerivedWrite 迟绑定把派生写入排除历史；alpha.94 实际包验证通过（打开 undo/redo 禁用、裁剪一次撤销一次即回退且无派生步骤、重做正常、字幕拖动一步撤销、输入框焦点按设计拦截、保存重开后编辑保留且历史为空）。证据 next/verification/2026-11-08-alpha94-undo。
- [x] U22c2b4b1 alpha.93 合包验证撤销历史修复：打开工程后 undo 初始应禁用；主轨裁剪一次撤销一次即回退且无空步骤；字幕拖动/裁剪撤销仍正常、重做可用；再核对输入框焦点下快捷键仍按设计被拦截。实际包实测，不以源码测试替代。alpha.93 实机（f0d4375）：打开后 undo/redo 均禁用 ✓；但裁剪后第一次 Cmd+Z 只回退 captionSegments 末段 end 被夹取的派生步骤（主轨仍 7.527），第二次才回退主轨——时间线变化引起的字幕投影夹取仍入历史。第二版修复 053eec5：applyDerivedWrite 迟绑定，投影写入统一走 projectHistory.applyDerived；tsc/Biome/21 单测通过。alpha.94（f8ab452）实际包复验：打开 undo/redo 禁用；裁剪一次撤销一次即回退且无派生步骤；重做正常；字幕拖动一次撤销；输入框焦点仍拦截；保存重开后编辑保留、历史为空。U22c2b4b/b4b1 关闭。证据 next/verification/2026-11-08-alpha94-undo。
- [ ] U22c3 当前54已交付/回滚53，部分画布/轨道/文字中断/保存重开/导出及首次文本Redo定向验收通过；连续画面闪屏及其余交互仍未逐项完成。Keyboard新源码b5尚未入包；Zoom/3D/Clip/Style/Image等拖动生命周期继续U22c2b，不因交付关闭U22。
- [x] U22c2b3 文字画布移动/缩放所有权源码修复：清旧rAF/节流、失焦/Esc/时间离开/替换/删除/尺寸与上下文/快捷键结束历史，纯点击不增Undo；旧空文字清理按身份不误删替换段。19新增文字+3共用控制器回归，合计142界面、类型/前端、Chromium47×2及真实鼠标、本机WK47通过。证据next/verification/2026-11-01-text-gesture/，安装仍52/回滚51，未当作全部拖动或连续视频闪屏完成。
- [ ] U22c2b4 继续Zoom/3D/Clip/Style/Image、滑块/分隔条及其他轨道/控件生命周期和真实视频闪屏；Keyboard源码b5已做但未入包/实际验收。alpha.104 补：窗口缩放与语言切换两个闪屏触发本轮未验证——resize-window 对编辑器窗口 AXSize/AXPosition 设置均失败（窗口未缩放，取帧恒定）；自定义 ChoiceSelect 键盘操作与点击 English 估计行均未切换语言（store 仍 zh-CN，取帧恒定；选项行未被 AX 暴露），均不能作为产品结论；需其它自动化或人工确认。证据 next/verification/2026-11-08-resize-lang-attempt。53合入b3并实际验文字移动/缩放/撤销/失焦中断/重开；替换段/空文字仍仅组件，不能据此关闭全部U22，用户新录制问题继续优先。alpha.89 原生实测文字轨与遮罩轨：移动（文字 1.237、遮罩 2.737）、右端裁剪、非时间字段保持、保存重开后再移动、播放标签保持通过；起点裁剪在段落 1.0 秒时被 minDuration=max(1s,80px) 钳制（源码常量核对），先拉长后缩起点与向左扩起点均正常，撤销复原。U22c2b4a 已定位为左缘 1px 边界命中行为、非缺陷（见 next/verification/2026-11-07-text-start-handle-probe）。alpha.91 原生实测主轨：右裁剪 end 8.0→7.264、左裁剪 start 0→0.499、Cmd+B 在播放头 2.483 分割为两段，点击时间线焦点后连续撤销可逐步复原到 0–8.0；保存重开后 0.499–7.264 保留；播放时间码推进。alpha.104 原生补：缩放轨移动 2.476–4.578→2.712–4.815、右裁剪→4.342、左裁剪→2.66，均撤销恢复，保存重开后 2.712–4.815 保留（手柄同步 +45px）；样式第 1 段 1.526–3.026→1.763–3.263、图片第 1 段 2.263–3.263→2.499–3.499，撤销恢复且非目标段不变。Clip 段/滑块分隔条/样式图片裁剪重开未覆盖。证据 next/verification/2026-11-08-zoom-style-image。alpha.108 补：编辑器两条分隔条（预览/编辑栏宽度 x1168→1233 再拖回 1163；时间线高度 y648→583→653，轨道头 1:1 同步）拖动生效、退出重开后位置保持（1163/654）；“分隔条”覆盖补齐。其它滑块（时间线缩放/参数滑块）、Clip 段、连续闪屏与混合负载、极端窗口/多显示器仍未覆盖。证据 next/verification/2026-11-08-splitters。alpha.104 续：样式第 1 段右裁剪 3.026→2.789、图片第 1 段右裁剪 3.263→3.026 均撤销恢复且非目标段不变；样式移动 1.763–3.263 退出重开后保留。Style/Image 覆盖补齐（移动/裁剪/撤销/重开）；剩余 Clip 段、滑块/分隔条专门回归、左端裁剪与连续闪屏。证据 next/verification/2026-11-08-style-image-trim。后续复核（next/verification/2026-11-07-history-redo）：头部撤销/重做按钮经 AXPress 均正常，前次「重做未恢复」是鼠标坐标未触发按钮而非历史故障；快捷键焦点仍不稳定，列 U22c2b4b。alpha.91 原生实测场景轨（需 hasCamera）：移动 1.0–2.5→1.237–2.737、右裁剪 2.642、左裁剪 1.142 且撤销复原，mode/transitions/splitLayout 保持，保存重开后 1.237–2.737 保留并可再移动，播放标签保持（证据 next/verification/2026-11-07-scene-native）。alpha.91 已修复字幕计时保存重开回退（U25b1，证据 next/verification/2026-11-07-alpha91-caption-persistence）。alpha.91 原生实测布局分隔条：时间线高度上移 60 px 后分隔条与轨道头 1:1 上移、再下移 100 px 一致；预览/编辑栏宽度右移 60 px 与复位一致；布局在关闭重开后保留（证据 next/verification/2026-11-07-splitters-native）。alpha.89 原生实测音频轨：移动 1.237–2.737、左右端裁剪 1.142／2.642、撤销复原、非时间字段保持、保存重开后 1.237–2.737 保留并可再移动、播放标签保持（证据 next/verification/2026-11-07-audio-native）。alpha.89 原生实测字幕轨：第 3 条移动 4.92–6.51→5.157–6.747、右裁剪 6.652、左裁剪 5.062 且撤销复原；第 2 条因与第 3 条邻接，右移/右裁剪被邻接边界钳制（合理）；但字幕计时编辑重开工程后回退，转 U25b／U25b1 修复（证据 next/verification/2026-11-07-captions-native）。证据 next/verification/2026-11-07-text-mask-native。
- [x] U22c2b5 按键轨道源索引与拖动源码修复：真实KeyboardTrack原13项全失败，过滤列表误写原数组、取消后仍写和历史暂停已复现；复用共享控制器/稳定对象及id、源索引用于拖动/选择/分割。新增单mousemove完整位移及纯点击/边界不新增空撤销，非位置字段不回写旧副本。19新增+153原界面、类型/前端/格式通过；证据next/verification/2026-11-02-keyboard-drag/，安装仍54，其他轨道/完整视频未关。
- [ ] U22c2b5p 后续阶段包合入按键修复，实际测普通移动/两端裁剪/过滤项与选择/分割、失焦/撤销及保存重开/预览；当前仅JS DOM真实组件，不能把共享控制器其他组件的浏览器证据算成本轨道已验。alpha.89 原生实测：真实鼠标移动 A 段 1.0→1.263、左右端裁剪 1.158/1.758、各自撤销恢复原值、保存重开后 1.263–1.863 保留并可再移动至 1.526–2.126（+0.263s），空格播放时间码 1.25→2.50→4.03 且 A/B/C 标签保持。夹具为注入 kb-edit-* 合成段（单键），过滤项/选择分割/失焦/真实逐键与成片预览导出未覆盖，证据 next/verification/2026-11-07-keyboard-native。alpha.97 补（真实逐键夹具已并入 U22c2b5t）：分割工具在播放头~1.997 处把 1.0–3.0「abcd」分为 1.000–1.997「ab」与 1.997–3.000「cd」（绝对时间与 displayText 正确分区）；失焦中断拖动配置不变；空格播放时间码推进到 0:03.06。选择/删除：单击选中后 ⌫ 删除被选段、Cmd+单击多选后 ⌫ 同时删除两段、一次撤销均恢复（菜单「选中此轨道全部片段」路径因焦点/菜单态首次未生效，改用直接选择验证）；过滤项与成片导出逐键仍未覆盖，项保持开放。alpha.106 补：成片导出逐键通过——键盘开/关导出差异仅落 1.40–2.90s 与 4.10–4.67s（两个按键段）；键盘专用峰值 1.83s≈a→b（预期 1.815）、2.53s≈b→c（2.515）、2.80–2.93s=段1 linger/fade、4.10/4.60=段2 起止；disabled 无对应峰值。关闭“成片导出逐键”未覆盖。仍剩真实录制生成期过滤（showModifiers=false 生成段落）、预览逐帧与人工字形/位置观感。alpha.108 预览逐键采样尝试：单窗口 159 帧/6s + 空格播放，帧差峰值 1.39/1.47 与 3.04–3.45，未能对齐期望 2.14/2.64/3.34 等（播放启动延迟/取帧帧率不均/视频内容变化），**不能判定预览逐键通过或失败**；需确定性 seek 基准时间逐点取帧 + 键盘关闭基线。证据 next/verification/2026-11-08-keyboard-preview-attempt。第二轮（精确 eventStartUnix 播放时间戳）：预览帧差峰值 3.01–3.06（diff 0.892）≈期望 b 3.03、3.62–3.73（0.663）≈期望 c 3.73 对齐；a/段起淡入、段1 末、段2 因提前暂停未检出；**预览逐键部分验证**，不宣称完整通过，键盘关闭基线与人工观感未覆盖。证据 next/verification/2026-11-08-keyboard-export-keys。证据 next/verification/2026-11-08-keyboard-split。alpha.104 补：按键「显示修饰键」UI 切换后配置 showModifiers 立即变更、退出重开保持 0、再切回正常；导出 4 变体（全开/关修饰键/关功能键）三帧平均差 0.0，键盘启用 vs 禁用差 0.426，源码确认过滤项仅用于 generate_keyboard_segments、渲染/导出不读取（导出不受已有按键段过滤项影响属设计行为）。真实录制生成期过滤与成片逐键观感仍未覆盖，U22c2b5p 保持开放。证据 next/verification/2026-11-08-keyboard-filter。
- [x] U22c2b5t 另核对按键片段内部timeOffset/显示文本的裁剪重基和源时序；本轮几何/生命周期用空keys，未覆盖真实逐键数据。复用现有keyboard-timing前先确认实际渲染语义，不先当作确定的新根因。2026-11-08 源码审计确认：左/右边缘裁剪只改 start/end，keys 的 timeOffset 不重基、displayText 不更新（绝对时间随段偏移；超出新 end 的 key 仍保留）。修复 9ccddfa：keyboard-timing 新增 rebaseKeyboardSegmentAfterTrim（按原起点计算绝对时间、裁掉越界 key、保留键重基、逐键字符对齐时更新 displayText），KeyboardTrack release/history 同步写入同一撤销事务；新增 4 项单测、17 项通过，tsc/Biome 通过。alpha.97（16510b7）实际包验证通过：左裁剪 1.0→1.384 后 keys b@116.3/c@816.3/d@1416.3（绝对时间保持）、a 裁掉、displayText bcd；一次撤销精确恢复；右裁剪 3.0→2.516 后 d 裁掉、displayText abc；整段移动偏移不变；保存重开后配置与界面一致；邻居段不受影响。U22c2b5t 关闭，过滤/选择/分割/失焦/导出逐键仍归 U22c2b5p。
- [x] U22c2b6a 3D拖动原监听/更新片段诊断：真实Solid/Event-listener/Chromium在blur及外层owner销毁后update各1、finish0；200→600首移动传入几何回调0位移。仅诊断，产品未改；证据next/verification/2026-11-02-three-d-diagnosis/。
- [x] U22c2b6b 真实ThreeDTrack源码修复：原组件23失败1通过，现31新/203总界面、97模型、类型/前端/格式、Chromium38×2+真实鼠标及离屏WK38通过；For对象身份/当前源索引、单控制器、九类中断/历史/完整位移/释放坐标/空撤销、相邻边界，原fit/运动/模糊不变。证据next/verification/2026-11-03-three-d-drag/；仍安装54，未把组件当原生视频。
- [ ] U22c2b6bp 合入按键0898322及3D修复生成55完整包，保留54回滚；在实际编辑器验证移动/两端裁剪/填充、排序/选择/姿态、失焦/历史中断、空白绘制/取消及保存重开/导出。再继续Zoom/Clip/Style/Image与滑块分隔条、预览队列，不据合包关闭全部U22。alpha.89 原生实测：注入两段 2 秒 3D 镜头，真实鼠标移动 1.0–3.0→1.263–3.263、左右端裁剪 1.158／3.158、均撤销复原、非时间字段（姿态／enabled／joinDuration／properties／blur／tracks）完全保持；保存重开后 1.263–3.263 保留并可再移动至 1.526–3.526；Esc 中断还原原位置且不新增撤销；空格播放时间码 2.18→3.43→4.55、标签保持。右缘仅 4px 命中区（2px 内侧会当整段移动）作为观察记录。未覆盖排序/选择/空白绘制/失焦/成片导出，证据 next/verification/2026-11-07-3d-native。
- [x] U22c2b6bp1 55候选完整构建/离线核验：cbe4385冻结，源/归档/暂存严格签名/版本/六hash一致，54回滚核对；两份16秒/480帧候选包导出及完整解码通过，3D自制帧抽查。仅候选，锁屏+54运行而未安装；证据next/verification/2026-11-03-alpha55/，空keys不算按键内容渲染通过。
- [ ] U22c2b6bp2 已解锁，54自制工程正常保存退出，按既有候选/journal安装55并验签/六hash，54回滚保留。完整按键/3D交互/重开/预览/导出未通过；按键连续模拟拖动只首步，优先b9诊断，不据安装或部分Undo交付。55不含后续b7/b8，不重建覆盖旧归档。
- [x] U22c2b7 ZoomTrack源码拖动修复：真实组件旧23失败2通过，现32新／235总界面、类型／前端、Chromium44×2＋鼠标及离屏WK44通过；For对象／动态源索引、单手势／取消／历史／完整位移／最终主键坐标、原子起止排序与选择保持、相邻边界、实时创建可回缩／整次撤销、末尾默认范围及菜单排序删除；缩放参数／曲线／生成算法不变，证据next/verification/2026-11-03-zoom-drag/。
- [ ] U22c2b7p 后续合包验收Zoom普通移动／边缘／填充、实时创建／取消、历史、排序菜单及完整视频／保存重开／导出；安装54和冻结候选55均不含本源码，不据组件关闭U22。alpha.89 原生实测：真实鼠标创建（1.424–3.527）、撤销／重做、移动（+0.526s/100px）、右边缘裁剪（+0.273s）、撤销裁剪、关闭重开后片段保留并可再移动（2.476–4.578）、Esc 在已创建后保留最后有效范围且整次创建一条撤销、片段右键菜单 7 项可见。未覆盖未创建时取消不插入、纯点击无空撤销、相邻边界填充、排序菜单、完整视频预览／导出，子项与 U22 父项保持开放。证据 next/verification/2026-11-07-zoom-native。
- [x] U22c2b8 StyleTrack／ImageTrack源码修复：按原对象过滤／For节点与当前源下标、单控制器与范围／lane／邻居／比例／时长保护、主键最终值／完整位移、原Esc／blur取消还原；视觉与editOverlayInterval不变。共享结束原因区分取消和历史，历史外层事务回原不增空Undo／不丢Redo，嵌套／重复resume有保护。40新增轨道＋7历史／282全界面、类型／前端、Chromium70×2＋两轨道鼠标／离屏WK70、3D38与Zoom44两种设置及WK回归通过。证据next/verification/2026-11-03-overlay-drag/。
- [ ] U22c2b8p 后续合包验Style／Image完整预览、连续拖动／裁剪／分割／多选、Esc／历史／重开／导出。当前安装55不含b7／b8；原生55模拟按键只首步待诊断，不据源码关闭全部U22。alpha.89 原生实测：注入样式两段与图片两段，真实鼠标移动（样式 1.0–2.5→1.263–2.763、图片 2.0–3.0→2.263–3.263）、左右端裁剪（样式 1.158／2.658、图片 2.158／3.158）各自撤销复原、非时间字段（overrides/name/track/enabled、path/center/size/opacity/rotation/flip/lockAspect）完全保持；保存重开后保留并可再移动（1.526–3.026）；空格播放时间码 1.31→2.54→4.08，四标签在轨。未覆盖分割/多选/排序/Esc失焦/成片导出，证据 next/verification/2026-11-07-style-image-native。
- [ ] U22c2b9 55完整编辑器首步后结束的运行时诊断：combined源16步系统按键始终true、坐标正确；0.9秒、2.4秒加0.8持有都仅增首步0.06166秒。独立显示WK异步输入全部buttons=1并完整4..8通过，只算输入链路/组件差分，完整app的取消原因仍待证。三部分编辑已原生Undo还原并保存；接续检查owner/DOM/视口/异常，不先猜根因或关闭U22。证据next/verification/2026-11-03-alpha55/native-checkpoint.json。
- [x] U22c2b9a 默认关闭的本地诊断源码：共享控制器区分九类结束入口、按键有效性数值／对象／可见性／焦点快照；显式AppData标记／固定每窗口文件／32条上限／异步串行／写入失败不影响交互。5文件＋9控制器新项／296界面、类型／前端／格式通过。证据next/verification/2026-11-03-gesture-diagnostics/；未改动画／有效性策略，不能当真实根因修复。
- [ ] U22c2b9b 56诊断候选合入b7／b8／b9a，编译／签名／六hash／可回滚安装，显式本地标记捕获完整原生拖动结束原因；确认后修根因并按原范围验键盘／3D、重开／预览／导出，完成后移除本轮标记。
- [x] U22c2b9b1 56候选构建/离线验证：冻结7db00cd，release/prepare退出0，源/归档/暂存严格签名/版本/六hash及55回滚一致；两份16秒720p30最高质量导出/完整解码共960帧，通过3D单帧内容核对。仅候选，未安装，空keys不算按键内容通过。
- [ ] U22c2b9b2 解锁后确认当前55自有示例并正常退出，现有56 journal安装；本轮归属flag启用/关闭/清缓存，raw/clean同基线实测和真实停止原因，再根因修复和原完整交互/重开/预览导出。不得把锁屏AX/空白帧算新缺陷或工具编译算UI通过。
- [x] U22c2b9b3 原生56捕获首步停止的直接条件：raw／clean均invalid，比例非有限，身份／按钮／时长／焦点正常；源码缓存最近正有限比例并保留真实比例变化保护，9新增／305界面、类型／前端通过。已合入57，原生16步不再因该比例中断；不代表最初隐藏布局的上游触发已修。
- [ ] U22c2b9b4 57阶段完整视觉验收：安装／指纹、按键和3D部分范围／Undo／历史、保存重开／导出数据已核对；用户实看初期闪屏，连续510帧确认4段整窗EditorSkeleton。先定位异步／ready切换触发并修复，再连续采样检查初期／稳定期；其余原完整交互范围继续保留。证据next/verification/2026-11-04-alpha57/flicker/，不得以只看终态关闭。alpha.94 冷启动实测（窗口首次出现即单窗口取帧）：0–0.60s 整窗纯白（whiteFrac≈0.996、luma≈252.9），~0.62s 首帧 UI 出现，≥1.0s 稳定；同期 fallback 诊断在窗口出现约 +0.45s 记录 route-suspense connected、editor/meta pending、store/presets fetching。未复现 alpha58 的整窗 EditorSkeleton 多段占位，但初期白屏约 0.6s 与用户初期闪屏相符；CG 窗口取帧对未提交内容的窗口可能返回白帧，屏幕可见性仍需交叉确认。证据 next/verification/2026-11-08-cold-open-flicker。修复跟进：alpha.95 仅对齐原生背板色无效（首帧仍 253,253,253）；alpha.96（5aef9b2）改为前端骨架绘制后 reveal（Rust 1200ms 兜底），实包冷启动首帧 (249,250,243)/luma 246 非纯白、约 0.5s 绘制完成、热打开正常；白屏消除（b9b4d 关闭），但窗口仍会在约 0.5s 内从均匀背景过渡到内容，U22c2b9b4 父项继续跟踪。证据 next/verification/2026-11-08-editor-reveal。
- [x] U22c2b9b4d 冷启动初期白屏修复：编辑器窗口首次显示前约 0.6s 纯白（alpha.94 实测），与用户初期闪屏相符。方案评估：窗口先隐藏、首帧/关键资源就绪后再 show（带超时兜底），或首帧前绘制稳定背景/骨架，避免纯白；需评估焦点、首次交互与崩溃兜底。在实际包回归冷/热打开与连续取帧，未修复前不关闭 U22c2b9b4。结果：alpha.95 仅对齐原生背板色无效（首帧仍 253,253,253 白）；alpha.96（5aef9b2）改为 Rust 不立即 show、前端骨架绘制后 reveal + Rust 1200ms 兜底，实测冷启动首帧为 app 背景 (249,250,243)/luma 246 非纯白、约 0.5s 内完成绘制、热打开两窗口正常。白屏消除；空白→骨架阶段留给 U22c2b9b4 父项。编号更正：本项为 U22c2b9b4d（U22c2b9b4a 已用于更早的诊断源码项）。证据 next/verification/2026-11-08-editor-reveal。
- [x] U22c2b9b4a 默认关闭的加载入口取证源码：四类fallback标签、DOM连接与资源／白名单查询状态，AppData固定每窗口64条、串行／退出清理、不含内容路径参数凭据，不联网。7新／312界面、类型／前端通过，db7dec8已推；57再次指定窗口333帧复现4段加载占位，工具SCK拒绝未改权限。诊断不算根因修复，证据next/verification/2026-11-05-editor-flicker/。
- [x] U22c2b9b4p 58诊断包已完成签名／安装／16步入口与连续录像取证，5982b53及58-candidate已备份；正常退出清flag完成。只诊断，不把58当修复版。
- [x] U22c2b9b4b 真实BookmarkTrack与书签会话＋Solid Suspense复现根因：旧4红7绿，当前11绿／323界面、11既有模型／i18n、类型与前端通过。书签只依赖原生映射所需片段／速度／转场／暂停窗，完整快照不丢，最近数据不挂起整窗、错误局部／旧映射禁止跳转；画面曲线／质量不改。源码修复，实际待59，证据next/verification/2026-11-05-bookmark-fallback/。
- [x] U22c2b9b4c 59完整包08c5c3e已安装，签名／六hash一致；16步诊断入口0／380帧占位0，清标记后379帧占位0，范围／Undo、播放回零重播、书签跳转／改名／重开及960帧导出解码通过。普通模式已打开归档自制示例，58立即回滚、54旧基线保留，清旧app约2.06GiB。证据next/verification/2026-11-05-alpha59/；全部拖动／更短瞬态与原发布门槛未关闭。
- [x] U22c3c alpha.53完整包交付：5a44e8e冻结，实际文字移动/角点缩放、两类拖动中撤销、最小化失焦恢复后旧手势不再写入、保存重开通过；三take镜头生成/重开及24秒720帧导出/解码通过。源/归档/安装严格签名、版本及六hash一致，回滚52。证据next/verification/2026-11-02-alpha53/；全部拖动、连续视频闪屏及U23/U24未关闭。
- [x] U22c3a alpha.51完整包交付：11949bd冻结，三处签名/版本/六hash一致，实际音频跨段A10.85/B10、画布移动终点稳定、角点修改保存与重开、三轮重播、24秒720帧导出与解码通过；当前51/回滚50，首页已打开。首次重做失败单独记录，父项c3及全部U22不关闭。
- [x] U22c3b 文字几何校正/Redo定向修复及52原生复验完成：51原失败保留，b1真实历史/字体回归及b2未测量初态串行8项通过；测量继续更新和保存，正常编辑/分组保留。全部拖动/连续闪屏未关闭。
- [x] U22c3b1 首次文字几何/Redo源码修复：真实TextOverlay与旧历史3项失败复现，applyDerived只排除自动测量、保留正常编辑/拖动分组及守卫前结算同批用户更新；11新增+109原界面、完整类型/前端、Chromium14×2及本机WK14通过。证据next/verification/2026-11-01-text-history/，安装仍51/回滚50，未据组件检查关闭b父项。
- [x] U22c3b2 alpha.52已交付：按51未测量字框初态另建独立副本，串行8项首次拖动/Undo/Redo、字体更改/Undo/Redo、保存重开通过；24秒720帧导出/实际解码通过，回滚51。证据next/verification/2026-11-01-alpha52/。初始冷启动交接另U24待证，不以运行中成功替代。
- [ ] U23 用户2026-11-01新报告：新录制自动缩放只生成一段，其他操作未生成。当前轮后优先对照Cap源码的事件采集/分段/去重/时间映射与镜头生成流程；先确认原始点击/移动与生成结果，不误把原本一段连续操作强行拆成多段；保留本项目已有平滑/缩放曲线，合成事件与独立录制回归。
- [x] U23a 分段录制自动镜头时间基准源码修复：局部捕获epoch减预览媒体起点并加累计take时长，空cursor段不丢偏移、过滤段外事件，兼容旧共享epoch。原入口合成回归1对3/1对2失败已复现，5新+6原规则11通过；Cap固定点击区间函数保持逐字相同。证据next/verification/2026-11-01-autozoom-timebase/，安装52未更新，不关闭U23。
- [ ] U23b 检查编辑器重新生成对修剪/变速/重排/重复片段/停顿的映射；53已实际验三take的镜头位置/保存重开/导出，仍未代替真实采集与编辑后映射。继续对照Cap事件采集和生成链路，区分连续点击按Cap合为一个镜头的正常结果，不能仅按镜头数断故障或强行拆镜头。
- [x] U23b1 编辑后重生成缺陷原生诊断：独立三take夹具只保留第0段4..8秒，实际Generate仍写入原24秒的三个镜头、全部越过4秒结尾；前后端入口未读取当前编辑片段的调用链已核实。仅诊断，产品未改/未打包；证据next/verification/2026-11-02-autozoom-edit-diagnosis/。
- [x] U23b2c timescale≠1 时效果轨时间线位置与成片偏移（**已撤回，非缺陷**，alpha.104）：缩放配置 2.4757–4.5782 在时间线显示为 ×1.5（手柄 x840/1427 ≈3.745/6.86s），视频/字幕按源时间；导出 5.333s 中缩放过渡出现在输出 2.50–4.7s（=配置值），即时间线位置与成片系统性偏移；3D 拖 +45px 写回 +0.1575s（÷1.5）。需源码定位时间线/效果轨映射使用 timescale 的位置并修复，回归 timescale>1/<1、转场、样式/图片轨。证据 next/verification/2026-11-08-timescale-effect-offset。更正：上一版把时间线 pps 误作 188.5；该夹具实际 pps≈282.75（视频输出 5.333s 跨 1508px）。按 282.75 复核，缩放配置 2.4757/4.5782→预期 834/1428、实测 840/1427；字幕投影 0/1.193/1.393/3.28→预期 134/471/528/1061、实测 134/461/531/1057；3D 拖 +45px 写回 +0.1575s（pps≈285.7）；导出缩放过渡 2.5–4.7s=配置。→ 时间线/配置/导出彼此一致，**未发现偏移缺陷，U23b2c 撤回**。
- [ ] U23b2 按当前保留片段映射点击/移动后生成镜头，覆盖修剪/变速/重排/重复/停顿及空片段、异步工程变更/撤销历史；保持原始未编辑结果和现有曲线。先用b1实际失败作回归，再完整包实际复验，不能仅裁掉越界镜头。
- [x] U23b2a 编辑镜头映射与异步生成源码修复：原project包装对照8项1过7失败，现9新增映射/错误处理+5原分段及6原规则通过；11新所有权/真实历史、153界面、类型/前端/i18n及原生check/格式通过。生成前flush，丢弃编辑/Undo-Redo/移除后的旧结果；最终入口读保存文件以避预览watch，原Cap区间函数逐字不变。安装仍53，证据next/verification/2026-11-02-autozoom-edited/，命令运行时及完整包未验。
- [x] U23b2p alpha.54完整包已交付/回滚53：五类实际生成/重开、四类Undo-Redo、五份49秒1470帧完整导出解码通过；实际读回生成忙碌后改背景，旧结果提示失效、新背景保存/无旧镜头写回。旧数值索引与CGFloat/Double两类工具拒绝保留并说明，未算产品失败。证据next/verification/2026-11-02-alpha54/，prepared文件不再当运行结果，具体旧预览乱序未构造另q，U23不关闭。
- [ ] U23b2q 结合U22核对多个预览/裁剪/保存队列对内存watch的写入顺序与实际旧预览交错；当前生成入口已只读flush后的磁盘配置，源码边界与实际忙碌中颜色编辑通过，但未区分保存/原生计算阶段或单独强制旧watch覆盖。将可能链路先复现，不当成剩余闪屏/仅一镜头的确定根因；同时检查其他编辑组合、原始采集事件和真实用户场景。
- [ ] U24 核实冷启动直接携jks的文件事件交接（63自有工程冷启动／热新建的系统file打开已实际观察成功，见alpha63证据；其余入口／参数覆盖仍保留）：52最初open -a app project后无Editor观察，等待首页再打开/运行中打开成功；早期尝试有标题加载与重叠重试干扰。用安静串行副本追踪冷启动/参数/系统文件事件，不先判定原因或当启动已通过。alpha.88 实测四条入口通过：冷启动 open -a 单文件 1.54s、冷启动默认处理器（Finder 双击等价）1.55s、冷启动双文件各开窗口 1.80/2.02s、运行中打开 0.92s；均以 pretty_name 命中＋日志解码路径交叉核对（编辑器标题来自 recording-meta.pretty_name，非文件夹名，避免误判）。未覆盖「打开方式」菜单／Dock 拖放／--args／同一文件重复／旧 .cap／失败路径，证据 next/verification/2026-11-07-cold-open。alpha.92 补测旧 .cap：冷启动 open -a 显式打开成功（工程名「旧cap验收」）；运行中重复 open 同一文件仍单窗口且打开阶段未改配置；但默认处理器 open 旧.cap 未启动本应用（.cap 未注册默认打开方式，仅 .jks 有内容类型处理器）。正常退出时应用只做两处序列化归一化（background.insetStyle=null、timeline.segments[0].id 移除），内容无丢失。未覆盖 Dock 拖放/--args/失败路径/应用内打开工程选择器；证据 next/verification/2026-11-08-cap-open。alpha.99 补：--args 有效工程可启动并直接打开（上次 red→--args gray 打开 gray）；--args 不存在路径→仅首页无崩溃；open -a 不存在路径 LaunchServices 直接拒绝、应用不启动；损坏 project-config→错误页（无法打开录制文件/无法读取工程设置，原文件已保留）+错误详情+可打开录制文件夹，原文件 SHA-256 不变，关闭后打开有效工程正常；缺少 project-config→静默重建默认配置并打开（媒体保留、编辑丢失）建议提示。未覆盖 Dock 拖放、应用内选择器 .cap、自动恢复策略、权限/磁盘错误。证据 next/verification/2026-11-08-project-open-failures。alpha.104 补：Dock 拖放尝试 3 次（Finder 列表视图→运行中应用 Dock 图标）均未打开工程。**alpha.108 成功**：Finder 图标视图 + 1200ms hover，从 转场验收.jks 图标拖到运行中应用 Dock 图标（中心 1476,1013），编辑器打开工程名「转场验收」与文件一致——**运行中应用 Dock 拖放通过**；列表视图仍失败，冷启动（需固定 Dock 图标，未改用户 Dock）未覆盖。证据 next/verification/2026-11-08-dock-drop-success。alpha.99 补：应用内「打开工程」原生 NSOpenPanel（无扩展名过滤、提示可开历史 .cap）经前往文件夹选择 点cap选择器验收.cap 成功打开（工程名命中、313 AX 节点）；源码 pick_local_project 与行为一致。剩余 Dock 拖放、Finder「打开方式」菜单、自动恢复/权限磁盘错误。证据 next/verification/2026-11-08-inapp-picker-cap。
- [ ] U09 完成文件、路径、外部进程与任务取消内部审计。验收：范围、发现、严重性、修复证据及未覆盖项单独记录，高严重性缺陷不留到候选版。2026-11-08 源码审计（证据 docs/审计-U09-文件路径外部进程与任务取消.md）：F1 中（隐私）便携副本会把配置引用的任意可读外部文件复制进副本、无清单/确认（portable.rs:222-269；实测外置 PNG 已进入副本 assets/portable/<uuid>/）；F2 低（resolve_project_asset_path 仅 join，不拒绝 ..）；F3/F4 信息（外部进程固定二进制+参数数组无 shell；MuxerSubprocess Drop/finish 会 kill+wait，无僵尸）；F5 低（复制前后大小/mtime 校验但存在 TOCTOU）。未覆盖 Windows/Linux 路径、符号链接利用、其它阻塞线程退出时延、依赖/许可（U10）。F1/F2 需在候选版前处理（确认清单或仅复制工程内素材），新开 U09b3；处理前 U09 不关闭。
- [ ] U09b3 便携副本外置素材隐私确认：F1/F2 修复——保存可携带副本前扫描配置中的外部素材路径并列清单确认（或提供仅复制工程内素材选项），长期要求外部素材来自文件选择器并记录来源根；补单测与实际包验证（含恶意/异常路径、符号链接、Windows/Linux 语义保留待验），完成前不宣布 U09 关闭。进展（alpha.105 源码）：新增 project-copy-assets.ts 扫描 background/image/audio/style overrides 外部路径（绝对/盘符/..），便携副本保存前用 ask 列出前 6 个外部文件并确认；3 项单测通过、tsc/Biome 通过；alpha.105（54ebb59）实包验证：外置素材夹具警告列出 external-asset.png，按 No 无副本生成；Yes 后保存「警告确认副本.jks」含 assets/portable/<uuid>/external-asset.png（相对路径、资产存在）；内建素材夹具无警告直接保存面板。三条路径通过。残余：警告对话框按钮英文 No/Yes，已源码传 okLabel/cancelLabel（继续保存/取消）+词典。alpha.106 实包复验：中文按钮 取消/继续保存（取消后无副本生成）、英文 Cancel/Continue 通过；残余英文 “1 files” 单复数、Windows/Linux 路径与符号链接攻击面、recording-meta segments/cursors 外部路径入口，U09 不关闭。证据 next/verification/2026-11-08-alpha105-portable-privacy。
- [x] U09a 已有工程配置不可读时保护原文件。alpha.83 自有夹具实际复现解析失败后编辑器用默认时间线打开，手动保存覆盖原配置。区分缺失与读取失败，修复常规打开及核查导入、导出等共享入口。实际用户工程未接触。
- [x] U09a1 共享缺失配置与读取错误的区分，接编辑器、导入、导出等入口与双语提示。原生编辑器拒绝坏配置且原字节一致，模型、前端与编译检查通过。
- [x] U09a2 alpha.84 签名包验三份自有工程，坏配置字节不变、恢复后可同窗重载、缺失可初始化。

- [ ] U09b 追加导入失败及中断时保持素材、录制元数据和时间线一致。
- [x] U09b1 MP4 与工程复制使用独立素材暂存目录。两项清理、隔离及目录链接检查和桌面编译通过，整包验收待后续。
- [ ] U09b2 工程文件提交、失败重试及同工程并发保护，随后做实际签名包追加验收。alpha.99 失败路径补测：损坏 project-config 时编辑器错误页提示“原设置文件已保留”且文件哈希未变，可恢复打开有效工程；缺少 project-config 会静默重建默认配置（媒体保留、编辑丢失，建议提示）。Dock 拖放/权限/磁盘错误未覆盖。
- [x] U09b2a 两份文件暂存、可恢复发布、同进程保存保护及旧快照拒绝，工程模型与桌面检查通过。
- [x] U09b2b alpha.85 实际 Mac 追加、只读失败重试、保存重开和中断恢复通过。
- [ ] U09b2c 外部进程及旧版同时写入、Windows/Linux 与实际断电继续按发布审计记录。

- [x] U10 完成权限、网络、日志、隐私和依赖/许可内部审计。验收：实际打包内容与请求核对，敏感信息不写入证据，保留必要来源归属，不宣称第三方认证。2026-11-08 源码+安装包审计完成（docs/审计-U10-权限网络日志隐私与依赖许可.md）：F1 网络收敛（VITE_SERVER_URL=127.0.0.1:9、删除 OpenPanel/Sentry env、updater inactive/空 endpoints、二进制无 sentry.io、账号入口敬请期待）；F2 诊断报告本机文件不上传、UI 提示可先查看；F3 TCC 权限无静默修改；F4 依赖固定 rev 运行时无下载；F5 许可（Cap AGPLv3、cap-camera*/scap-* MIT、第三方 NOTICE 与 Resources/licenses、Spacedrive 内 50 个许可含 FFmpeg GPL/LGPL）；F6 发布合规待办（用户可见许可清单/源码获取入口缺失、GPL+AGPL 组合需法律复核）。内部技术审计，不构成法律意见或第三方认证。未覆盖：运行时抓包、日志逐项脱敏、Win/Linux 许可、FFmpeg flags 法律级核对。alpha.107 补（用户可见许可入口）：设置-许可 新增「开源许可」区块+「查看随包许可文件」按钮（实包可见）；但发现品牌替换污染归属文案（中文把 “Cap” 全局替换为“简库镜传 Next”，显示“本项目基于 简库镜传 Next 0.6.0 修改”）。已源码新增 tUnbranded（跳过品牌替换）并用于许可标题/描述+英文翻译。alpha.108 实包复验通过：许可页显示「Cap / AGPLv3」「本项目基于 Cap 0.6.0 修改…」，按钮 AXPress 后 Finder 展开随包 licenses；品牌替换策略其它含 Cap 文案影响面仍需设计复核。证据 next/verification/2026-11-08-alpha108-license-fix。
- [x] U10a 转写应用日志移除正文、词元、路径和命令入参，保留诊断计数。静态审计、类型和 macOS 编译通过，整包用合成语音复验。
- [ ] U10b 诊断导出和反馈上传的日志边界，覆盖旧版本文件与引擎输出。不读取用户真实录制，不以实际上传为验证。
- [x] U10b1 Tauri 两个在线反馈命令在文件读取前返回敬请期待，移除旧出站路径，本地报告不含服务器地址和实例标识。源码及离线验证通过。
- [x] U10b2 本地报告按设备编号、路径汇总和同步测试结构化测量生成，原始子进程错误和 stderr 不进入应用报告。合成测试与编译通过。
- [ ] U10b3 在包含 U10a/U10b 的实际包使用合成语音和同步测试核对日志、报告和窗口；历史文件不读取、不上传。
- [x] U10b3a alpha.86 合成语音 4 段，新增 42 条字幕日志无短句或源路径。
- [x] U10b3b 本地报告设备探测卡住。alpha.86 实际同步诊断进入系统信息收集后无报告，采样阻在 CPAL/CoreAudio 麦克风能力；隔离或限制探测后重验。alpha.99 实包：设置→反馈→开始诊断→确认；约 5 秒生成报告（4263B），audioDeviceProbe=timed_out（隔离线程+4s 超时生效，报告不再阻塞），permissions screenRecording=denied，syncTestError 指明需屏幕权限，同步测试安全跳过；microphones/audioOutputs 空、cameras 1；UI 无卡死。显示文件 AXPress 成功但 Finder 定位未截屏核验。关闭 U10b3b；同步数值仍归 U10b3b3（TCC 无条目）。证据 next/verification/2026-11-08-local-diagnostic。
- [x] U10b3b1 Tauri 音频设备探测限时与防积累，报告继续并标状态。合成阻塞、恢复与编译通过。
- [x] U10b3b2 alpha.87 实际音频探测超时，报告继续生成并标明状态，设备与路径字段脱敏通过。
- [ ] U10b3b3 alpha.87 同步两类录制均 inconclusive，无偏移数值。区分失败阶段并在可用捕获环境重验数值，同时保留隐私保护。alpha.88 实测：权限不足路径通过（报告生成、同步被安全跳过、中文提示），但 TCC 无本应用 ScreenCapture 条目，数值未取得；需用户授予屏幕录制权限后（ad-hoc 重打包可能需重新授权）再验，未改系统权限。alpha.89 复测仍 denied；本轮 audioDeviceProbe 为 timed_out（88 曾 complete），探测状态有运行间差异。
- [x] U10b3b3a 包内辅助程序复现 collecting 权限失败。源码添加安全阶段和固定权限类别，原始错误不进入报告；数值仍待验。
- [x] U10b3b3b alpha.87 实际桌面报告录屏权限 denied，新增 macOS 测试权限预检及中文提示；待合包和已授权环境实测。结果：alpha.88（4a697bc）合包安装并三处验签/六 hash 一致，实际窗口诊断报告生成、syncTestError 记录、界面中文提示通过；授权环境数值另归 U10b3b3，证据 next/verification/2026-11-07-alpha88。
- [x] U10b4 alpha.86 空光标图集实际打开光标样式、显示内置样式并保存通过。
- [x] U10b3d 诊断报告使用安装包版本而非 CARGO_PKG_VERSION（当前报告 app.version 为 0.6.0，无法区分简库构建）；改为实际 packaging 版本并加回归，下一次完整包实测。结果：28254a9 改用 app.package_info().version，窄检查通过；alpha.89（fe73a74）三处验签/六 hash 与回滚 88 核对后安装，实际诊断报告 app.version=0.2.0-alpha.89，隐私字段与中文权限提示复验通过。证据 next/verification/2026-11-07-alpha89。
- [ ] U11 修复审计发现并做对应回归。验收：每个发现都有结论与复测；已知解码严格色度差异及播放时序缺陷单独跟踪，不能静默豁免。
- [x] U11a 核对并统一实际预览/导出色彩契约：GPU rgba_to_nv12.wgsl 数值系数与硬件编码上下文标签疑似不一致，用标准色块实测RGBA、GPU/CPU NV12与最终视频后决定修复，不把它与U19d2运行间差异混为一谈。alpha.97 端到端实测：纯色 red 252,0,0→225,0,0；gray ~127→113,116,113；blue 0,0,251→1,0,237，导出码流标签 bt709/tv；源码中 rgba_to_nv12/nv12_to_rgba 均为 BT.601 limited 系数，而 enc-ffmpeg h264/hevc 显式 BT709 limited/primaries/trc，源视频通常也标 BT709 却被 601 解码——确认契约不一致；灰阶整体变暗提示还可能有 gamma/格式/范围问题。修复与逐通道单元回归见 U11a2，U11a 不关闭。证据 next/verification/2026-11-08-color-contract。aac8fff 已把 rgba/nv12 着色器与 cpu_yuv 解码统一为 BT.709 limited 并加单测：软件/CPU 导出（--optimize-filesize）复测与源一致（red 252/gray 124,126,126/blue 251，≤2）；默认硬件零拷贝导出仍 red 225/gray 113/blue 239 未变，说明硬件路径另做 BGCT→NV12 转换需单独修（U11a2b）。
- [x] U11a2 修复并统一预览/导出色彩契约：为 RgbaToNv12Converter/NV12ToRGBA 增加已知 RGBA（黑/白/红/绿/蓝/灰）→YUV 断言确认当前矩阵；统一到与编码器标签一致的 BT.709 limited（输入解码按流标签或统一 709），处理可能的 gamma/纹理格式/范围问题；用纯色夹具回归导出 RGB 目标与源误差 ≤2/255、预览与导出一致、CPU/GPU 路径一致；实际包与 CLI 双验证。未修复前 U11a 不关闭。aac8fff 已统一 rgba_to_nv12/nv12_to_rgba/cpu_yuv 为 BT.709 limited 并加 CPU 主色单测（nv12 相关 8 项通过）；软件/CPU 导出现在与源一致（red 252、gray 124,126,126、blue 251，≤2）。默认硬件零拷贝导出仍为 red 225/gray 113/blue 239，需 U11a2b。
- [x] U11a2b 修复硬件零拷贝导出色彩：默认 hardware 导出（wrap_videotoolbox_pixel_buffer/AVFoundation 输入端）在 BGRA→NV12 转换中未按 BT.709 处理，导致 red 252→225、gray 127→113、blue 251→239，与软件路径和预览不一致。核对编码器输入像素缓冲的 color attachments（YCbCrMatrix/primaries/transfer）或改为复用已修复的 NV12 着色器输出；用纯色夹具验证硬件导出与源 ≤2/255、与软件导出一致，再整包 alpha 安装验证。证据 next/verification/2026-11-08-color-contract。6505d2d 后定位：GPU surface 转换单测通过（red YUV 62/103/239），而硬件导出 YUV 为 42/115/237、软件导出 62/102/239——偏色在“正确 NV12 surface → 硬件编码码流”之间（VT 硬件输入 wrap 的色彩附件/范围解释、surface ring 复用或 plane/stride 绑定）。下一步在 wrap_videotoolbox_pixel_buffer 前后锁平面采样对比，按结果修色彩附件或 ring/format。dfa9496 已采样：进入编码器的 NV12 surface 中心 YUV 每帧均为 [62,102,239]（正确），码流解码为 [42,115,237] → 偏色确定在 VideoToolbox 硬件编码输入/编码阶段（CVPixelBuffer 无 color attachments/range 默认处理或 ffmpeg hw 输入转换）；修复候选为 wrap 前设置 kCVImageBufferYCbCrMatrixKey/ColorPrimaries/TransferFunction 与 420v，或 VT 会话/AVFrame matrix/range，临时可回退软件帧。证据 hardware-encoder-locus.json、red-instr.log。4ccdc4a 已实现：Nv12SurfaceRing 获取 CVPixelBuffer 后设置 ITU_R_709_2 的 YCbCrMatrix/ColorPrimaries/TransferFunction 附件（ShouldPropagate）；CLI 复测硬件导出 red 252→251、blue 251→251、gray 125,127,127→124,126,123（蓝通道残余 -4、其余 ≤1），此前偏色消除；软件路径与 GPU 单测通过。实际安装包 GUI 导出/预览一致性待 alpha.98（构建中）验证。alpha.98/99 已安装验证：安装包内 cap-cli 硬件导出 red 251/gray 124,126,123/blue 251（偏色消除，U11a2b 关闭）。预览在 alpha.99（含 8eccfbb yuv420p→709）仍为 232，二进制确认两份新系数已编入 → 预览未走这两个 shader（候选 decoder FrameConverter sws 601/平台解码）；新增 U11a2c 定位并修复，U11a2/U11a 保持开放。
- [x] U11a2c 修复预览解码色彩：alpha.99 预览仍 232（601），而安装包导出 251；yuv420p/nv12 着色器已 709 且编入但预览未使用。定位预览解码→RGBA 实际路径（decoder/frame_converter sws 默认矩阵、平台硬件解码 BGRA、或其余 CPU yuv 路径），统一 BT.709 limited 后验证预览≈252、与导出 251/软件导出 252 一致；再关闭 U11a2/U11a。证据 next/verification/2026-11-08-color-contract。结论更正（2026-11-08）：此前自建 CGWindowListCreateImage 测得预览红 232 是 **Display P3 色值未转换**的测量错误，不是产品缺陷；改用 screencapture -l + sips --matchTo sRGB 复测：red709 源预览 sRGB (253,2,0) ≈ 源 252,0,0 ≈ 安装包导出 251,0,0，预览/导出一致；601 标记内容按固定 709 解码（非 709 导入限制）。U11a2b/U11a2c 关闭，残余与边界见 U11a3。
- [ ] U11a3 色彩残余与边界：gray 导出 B 通道约 -4/255（色度舍入）；非 709（601/2020 标记）导入内容当前按固定 709 解码，与外部播放器/原始观感存在差异；10bit/HDR/透明窗/广色域显示器与不同编码器/quality 未验证。逐项实测并记录已知限制或修复，不把本轮 709 标准内容通过当成全部色彩场景完成。附件变体实测：仅 YCbCrMatrix 709（去掉 primaries/transfer）时 red 252/blue 249 正确但 gray 明显变暗 112,115,112；完整三附件最优（gray 124,126,123，仅 B -4）。已回退仅矩阵实验，保留完整附件；gray B -4、非 709 导入、10bit/HDR/透明窗仍待。证据 next/verification/2026-11-08-color-contract/attachment-variant-summary.json。
- [x] U12 跨平台能力/依赖/打包差距审计。验收：逐项列出 Mac 专属、新增功能、Cap 已有 Windows/Linux 路径、条件编译缺口和目标环境要求，形成实施矩阵。2026-11-08 源码审计完成（docs/审计-U12-跨平台实现矩阵.md）：macOS 184/Windows 90/Linux 73 个含 target_os 的 Rust 文件；屏幕捕获/摄像头/音频/编码/渲染/窗口浮层/权限/壁纸/诊断/打包逐项列出三平台实现与缺口；新增功能（置顶/浮窗/NSPanel 门控、延迟显示、透明 HUD、权限、本地化、诊断、导出色彩）标出 mac 优先与未验证项；给出目标环境依赖与 Windows/Linux 构建优先建议。仅源码审计，不代表非 mac 已构建/运行；U13-U16 需目标环境实机。
- [ ] U13 抽离新增功能的平台边界并修复 Windows 编译路径。验收：平台无关逻辑回归，目标环境可用时实际构建；没有目标平台时明确待验证，不伪称支持。
- [ ] U14 完善 Windows 录制/渲染/演示/快捷键/资源与分发适配。验收：Windows 本机或授权环境构建/运行记录；不可用时保存具体阻塞和可运行步骤，继续其他独立任务。
- [ ] U15 完善 Linux X11/Wayland 录制、光标、权限、渲染与演示适配。验收：分别定义能力及限制，目标系统构建/运行，不能拿宏条件数量当验收。
- [ ] U16 完善三平台构建入口、资源、路径、安装与回滚文档。验收：仅声明实际验证的平台，提供源码、许可和已知限制，不擅自创建发布资源或公开发布。
- [x] U17 汇总中文与审计候选版本，完成 macOS 可试用阶段包和 GitHub 备份，清理自己的旧中间产物。验收：可回滚完整版本、审计报告和未完成项，不能以字号/版本号宣称正式版已经可发布。2026-11-08 汇总完成（docs/U17-可试用候选状态-2026-11-08.md）：alpha.108 已安装（bundle 2026.108.0、源码冻结 c505d99、标签 next-v0.2.0-alpha.108-candidate 已推送、alpha.107 回滚在 update108 previous.app、Builds 归档存在）；alpha.100–108 标签已推送；审计 U09/U10/U12 文档在 docs/；汇总已列明未完成/阻塞项（TCC 同步数值、真实录制生成期/自动缩放、Win/Linux U13–U16、U22 闪屏触发与 Clip、U24 Dock、U18/U19/U20/U21 主观/实机、U25b 剩余、U29/U30、发布许可法律复核、60fps/压力）。明确声明：仅本机 macOS 试用候选，不满足正式公开发布条件。旧 staging 已清理仅保留 update108；/private/tmp 测试中间目录为临时证据不进仓库。

每项可按实际差距拆分，仍须保留原验收要求。当前待验证台账见 `docs/待验证项目交接.md`；正式发布门槛见 `docs/首个正式版发布计划.md`。用户没有授权降低视觉效果、跳过未知风险或将未测平台写成稳定支持。

- [x] U25a 字幕工程路径源码：共享后缀处理本平台尾分隔符；本地.jks/.cap标准字幕入工程，旧去后缀/点/部分后缀路径只读兼容，普通ID缓存保持；save/load/SRT同路由。7新/166模型、fmt、两相关crate release check通过，不改Tauri绑定签名。
- [ ] U25b 后续合包验实际字幕保存重开、旧外置字幕兼容、SRT和项目便携复制；冻结56不含U25a，模型文件路由不等于字幕GUI/时间轴/导出内容全部通过。alpha.89 实际包发现：字幕轨计时拖动／裁剪在会话内生效、保存后文件也保留，但工程重开即回退——captionSegments 是 captions.segments 源时间母版的派生投影（synchronize_captions／deriveCaptionTrackSegments），拖动只写 timeline.captionSegments 未回写母版；alpha.91 已修复并通过实际包重开验收（U25b1）。alpha.91 实际包 SRT 导出一致性通过：字幕面板「SRT」→原生保存面板保存两份，基线 4 条 cue 的时间/文本正确；真实拖动第 3 条字幕到 5.157–6.747 后再导出，SRT 第 3 条同步为 00:00:05,157 --> 00:00:06,747（使用编辑后计时），证据 next/verification/2026-11-07-srt-export。剩余：含外置素材的便携副本路径重写及真实工程转场/变速/空隙组合。alpha.104 补：注入 timescale=1.5 后时间线 captionSegments 为母版按 timescale 派生投影（(0,1.193),(1.393,3.28),(3.28,4.34),(4.913,5.176)，空隙/邻接保持）；本轮字幕拖动自动化不稳定（多数未生效；同轮一次视频右缘裁剪 8.0→7.7635 证明工具可用），未验证变速下字幕回写与重开持久化，U25b 保持开放。证据 next/verification/2026-11-08-caption-timescale。alpha.104 补：变速工程 SRT/VTT 导出使用编辑后输出时间基（与时间线投影一致，4 条 cue 0–1.193/1.393–3.280/3.280–4.340/4.913–5.176；VTT 有点号毫秒与 WEBVTT 头）；关闭“SRT/VTT 变速投影时间”未覆盖。剩含外置素材便携副本路径重写、真实转场/变速/空隙组合、外部 SRT 导入往返。证据 next/verification/2026-11-08-caption-srt-timescale。alpha.104 补：含外置素材便携副本通过——副本将外部 PNG 复制到 assets/portable/<uuid>/（SHA-256 源=副本）、配置路径重写为相对路径、无绝对路径残留、媒体哈希一致、副本可在应用内打开且源工程配置未变；关闭“外置素材便携副本路径重写”未覆盖。剩外部 SRT 导入往返、真实转场/变速/空隙其它组合。证据 next/verification/2026-11-08-portable-external-asset。alpha.91 旧外置字幕兼容通过：无 captions 键的旧工程在「工程名去扩展名+点」同级旧目录中找到 captions.json，日志读取 2 条，迁移为 captions.segments 与 timeline.captionSegments（0.5–1.5 旧外置字幕一／3.0–4.0 legacy two），时间线字幕轨与 AX 标签可见，旧文件未修改；已存在空 captions 对象的工程不迁移（条件行为，不判缺陷）。证据 next/verification/2026-11-07-legacy-captions。alpha.91 实际包 VTT 导出一致性通过：WEBVTT 头、点号毫秒、4 条 cue 与编辑后第 3 条 5.157–6.747 正确（证据 next/verification/2026-11-07-vtt-export）；无字幕工程头部无「字幕」入口，导出按钮禁用提示路径未触发（观察）。alpha.91 实际包便携副本通过：Cmd+Shift+S→保存面板改名保存，副本自包含 content/assets/screenshots、无绝对路径、时间线与字幕（含编辑后 5.157–6.747）一致、两份媒体 SHA-256 相同、源工程配置未变，副本可在应用中打开（便携副本验收窗口），证据 next/verification/2026-11-07-portable-copy。alpha.108 补：主轨 A(0–4)/B(4–8) 同源 cross-fade 0.5s——导出 225 帧/7.5s（关闭 240 帧/8.0s，时长按重叠缩短），UI 加载 338 节点、A/B 两段与 transitions 打开后保留；同源素材边界帧差仅 0.008–0.009 无法验证视觉交叉，不同源画面、转场+字幕/变速/空隙叠加、UI 增删转场、其它转场类型仍未覆盖。证据 next/verification/2026-11-08-transition。
- [x] U25b1 字幕轨计时编辑持久化：拖动／两端裁剪后用现有映射把输出时间反算回源时间并写回 captions.segments（含 words 起点重基），或提供明确「脱离源计时」动作后置 sourceTimed=false；覆盖转场／变速／空隙／全屏文字暂停窗，回归移动与裁剪保存重开后保持且不破坏文本、words、override。修复后需完整包复验，不能只靠组件测试。结果：34e62e5 新增 applyEditedCaptionTimingToMaster（mapEditedTimeToSource 反算、移动平移 words、裁剪夹取、hold 窗处理，无法映射返回 null），CaptionsTrack 在 release/history 内回写母版；183d3c5 补齐词边界一致（外扩时同步首末词，裁剪后无词时补覆盖词）。captions.ts 18 项单测、tsc、Biome 通过。alpha.91（d0a628c）三处验签/六 hash 并安装：移动 4.92–6.51→5.157–6.747、末尾裁剪 6.888、起点裁剪 5.298，轨道与母版始终一致，关闭重开后全部保留、文本与其他字幕不变。未覆盖：真实工程转场/变速/空隙/暂停窗与拆分子幕的原生组合，SRT/便携/旧外置字幕仍属 U25b。证据 next/verification/2026-11-07-alpha91-caption-persistence。

- [x] U22c2b9c 56原生停止条件取证：raw/clean两次buttons1且对象/模式/时长/焦点正常，首move后比例非有限触发invalid；已保存数字证据、还原示例、退出并清除本轮标记。
- [x] U22c2b9d 无效比例隔离源码：主时间线/两Context保留最近有效正比例，真实比例变化仍按原逻辑结束，9新/305界面、类型/前端通过；原曲线/渲染不变，仅源码。
- [ ] U22c2b9e 57合入无效比例修复和字幕路径，完成编译/核对/可回滚安装，原生raw/clean完整移动/两端/历史/失焦/重开/3D/预览导出。未完成前不关闭原生拖动父项。

- [ ] U25 首页三分栏可调：左右与上下拖动、最小尺寸／窄屏退化／键盘调整／重置／保存，原录制演示状态不被重建或误改；整包实际操作。alpha.92 原生实测（默认 1120×800 窗口）：左右 x951→1031、上下 y573→513 与下拖均 1:1；左区最小宽 450（x719 钳制）、右区最小宽约 311（x1047 钳制）、预览最小高 y377；900×700 窄窗自适应无溢出；重启后布局保留（1047/377）；切「演示」后拖分隔条状态保持。复核更正：键盘调整/Home/双击复位能力已存在并在实际包验证（证据 next/verification/2026-11-08-home-splitter-keyboard）；真实缺口仅为无按钮式重置与尺寸可发现性，U25c 关闭。下侧最大高度与极端尺寸未枚举。证据 next/verification/2026-11-08-home-splitter。
- [x] U25c 首页布局重置与键盘调整：目前只有拖动、无重置入口与键盘调整（AXSplitter 无键入口，源码无 resetLayout/重置布局）。补统一重置命令（含默认比例/最小尺寸）与可发现的键盘调整或等价入口，验证快速连续反向、窄窗、重启与演示/录制状态不重建；修复后整包实测。证据同上。 结果：复核更正——WorkspaceLayout.tsx 已有方向键 ±10、Home 复位、双击复位与 makePersisted 持久化；alpha.92 实际包 AX 聚焦+真实按键验证（←×2 388→408、Home 328、双击 328、↑×2 +20、Home 254、重启保持），布局已恢复原值 388/294。真实缺口为无按钮式重置与尺寸可发现性（AX 未稳定暴露 aria-valuenow），记录不改产品。证据 next/verification/2026-11-08-home-splitter-keyboard。
- [ ] U26 选项卡切换：优先画面页反复重建／同步布局与动画主线程卡顿，保留所有效果；快速切换只显示最后选择，画面／其他页同一入场节奏，测试与原生连续画面分别留证。alpha.92 原生取帧：字幕↔返回编辑器 8 次＋素材与片段 8 次快速切换（17 次点击，507 帧/12s，取帧最大间隔 76.7ms、无 >100ms、writer 丢帧 0），最终停在字幕面板且与最后选择一致、无中间页残留；luma 212.9–218.2、浅灰最高 0.166（基线 0.159），未检出整窗占位/骨架。局限：下采样阈值使静止帧检测不可用于主线程卡顿、未测点击到更新延迟、其他页面与完整动画节奏未覆盖。证据 next/verification/2026-11-08-tab-switch-flicker。alpha.99 首帧延迟采样（真实鼠标事件时间戳+单窗口取帧）：打开字幕面板 4.1ms、返回编辑器 13.5ms、分割工具强调色 136.3ms、暂停 35.7ms；交互窗口取帧最大间隔 83ms、无 >100ms（未观察到主线程卡顿）。单次采样/阈值检测、素材首击与关闭分割工具未检出，不能据此关闭性能项。alpha.108 补移动画面播放平滑：替换 display.mp4 为 8s testsrc2 30fps，单窗口取帧 6s/162 帧、播放 4.09s；预览更新 72/80 采集帧（≈17.6 次/s，受采集 ~27fps 上限），更新最大间隔 82ms（=采集最大间隔 81.7ms），无 >100ms 停顿；**采集精度内未发现播放卡顿**，60fps 实际刷新/掉帧计数、长时/多轨/导出并行与真实工程仍待。证据 next/verification/2026-11-08-playback-smoothness。证据 next/verification/2026-11-08-interaction-latency。
- [ ] U27 3D镜头衔接：连续位置／速度、相邻与间隔／显式切镜语义、运动模糊历史统一，保持现有舒适缩放基线，合成逐帧＋原生／导出核对。2026-11-08 alpha.108 部分验证（导出逐帧）：相邻 3D 段 join 2.8–3.2s 帧差最大 16.29/均值 12.23（约 0.2s 混合过渡），间隔段起止边界帧差约 80 突跳，240 帧无黑帧/丢帧；位置/速度曲线逐帧定量、运动模糊历史、显式切镜与真实素材舒适度仍待。证据 next/verification/2026-11-08-3d-join。
- [ ] U28 光标拖动平滑：核对按下／保持／释放的未来事件预测与渲染轨迹，与已有目标证据比较；不以普通移动测试代替拖动实测，不改变系统指针。

- [ ] U29 编辑器按本产品定位拆分素材区／中央预览／上下文属性，参考剪映功能／分类／布局／快捷键预设（默认 Final Cut Pro），复用本产品控件和动效。已核对本机剪映面板与随附时间线资料，产品的完整流程仍待逐项验收。设计与范围见 docs/编辑器功能分区改造.md。

- [ ] U30 在U29完整工作流改造之后实现独立光标轨道，完整要求见product/requirements/editor-workflow.json：来源实例映射、分割裁剪拖动/复制删除、分段显隐/参数、偏移徽标与右键自动对齐、所有可见差异过渡、热点锚定/确定性/预览导出/Undo/保存。先设计真实操作习惯，不以无效占位轨道冒充。

- [x] U27a 连续邻接采样／参数源码、必要模型/check与实际CLI三份成片比较完成，证据next/verification/2026-11-05-three-d-flow/；当前安装61未含新代码，不把子项当U27全体验完成。
- [ ] U27b 完整包接入并在真实编辑器体验平滑/直接切换、自定义时长/回切记忆、保存重开／播放，观察完整速度／模糊和默认观感；不凭边界数学或单帧定稿。

- [x] U29a0 补齐首次工程文件打开的默认普通最大化：62首次实测1275×800，手动放大重开才接近可见区，定位创建／恢复时序后用原先非最大化初态复验；保留还原与最小化，不把重开状态当所有入口通过。

- [x] U12a 拆分简库共用／macOS打包覆盖配置，jianku.mjs按平台统一check/build/release实际清单；解决非Mac不生成却被无条件要求的移动helper和scrcpy资源。保留Mac全部包内容，目标平台编译运行仍需分别验收，不能把清单拆分当功能支持。现状research/2026-11-06-Windows-Linux构建入口盘点.md。

- [x] U12b 基于docs/跨平台能力与依赖矩阵.md的源码初版，补齐音频/摄像头细分、非Mac静态壁纸后端和具体条件编译缺口；已有Mac/Win/Linux主要12项入口与stub盘点，不当目标平台通过。
- [x] U29a1 完成持久片段身份／公共重排与ID选择、素材拖动取消／最终坐标，在真实新版验证Undo/保存重开；关联轨道移动另行完整实现，不以此代替磁吸/吸附/右键/FCP及U29父项。

- [x] U12c 窗口过滤、截图 OCR 与本地字幕平台能力源码审计。修正首页、截图预览、自动化能力，核对 Mac 归档 ONNX Runtime。Windows/Linux 构建及运行仍待验。

- [ ] U29a2 继续素材／实例和上下文属性分工：片段列表徽标应计编辑实例或明确来源数，统一Clip 1等来源说明；再接统一命令到时间线与右键/默认FCP，关联移动/磁吸需要真实模型，不能伪开关。

- [x] U29a2g 按剪映功能分工整理素材分类、上下文属性与时间线工具栏。alpha.117 实际验证素材转场、右侧属性与合成工程工作流。窄窗和动效覆盖组件回归，实际暗色与窗口手感纳入完整审计。

- [ ] U29a2h 继续核对片段吸附、跨轨联动及不同轨道的修剪路径，覆盖声音、文字、转场及撤销／重开。

- [x] U29a2a 宽窗口左素材/中央预览/右属性、来源与实例计数和真实重复追加、共享属性与历史、专用头部及返回原全局页，alpha.65/66自有工程实测。
- [x] U29a2b alpha.83 在实际 1275×800 及宽窗验收素材抽屉和预览／属性布局，保留选区和属性宽度；更小物理显示器仍待相应平台实测。

- [x] U29a2c 默认Final Cut Pro与原有键位、分别自定义、共享时间线动作及菜单提示。alpha.67真实操作和保存重开已验，标题原生文字撤销单列。

- [x] U29a2d 素材、时间线空白和轨道头按对象接入右键命令。alpha.68 原生验收通过，快捷键控件精简，工具栏无障碍名称已核对。工程名原生文字撤销拆到下项。
- [x] U29a2e 转场和覆盖片段右键菜单。alpha.69/70 实机覆盖文本多选、轨道隔离、缩放菜单、预览性能设置、转场两种入口与保存重开。其他覆盖种类复用共用入口，逐种独立实机验收保留到完整审计。
- [x] U29a2f 工程名原生文字撤销及组字保护。对照确认组字提交后可原生撤销，alpha.72 实测回车与 Esc、保存重开及时间线历史独立。Windows/Linux 实机保留。

- [x] U29a3a 独立吸附开关与首批接线。alpha.73 真机验证样式移动与绕过，分割刀、图片与修剪逐项实测并入下项。
- [ ] U29a3b 把同一吸附规则接入其他轨道移动、修剪和主轨有效边缘，逐类检查边界、绕过、取消及一次撤销。alpha.94 补文本轨：时间线吸附复选框 AX 可切（1→0→1）；开启时拖起点边缘到 0 点附近（6px，半径 7px）start 精确为 0.0，关闭时同一路径为 0.032842；目标距 0 约 21px（超半径）时开关均不吸附（解释前次无差异）。其他 overlay 轨道逐类、片段边界/书签吸附、辅助线与 Esc 取消未覆盖，父项保持开放。证据 next/verification/2026-11-08-snapping-text。

- [x] U29a3b1 文本、遮罩、按键、字幕共用移动和修剪吸附计算。alpha.74 macOS 验收与其余逐边范围见阶段证据。

- [x] U29a3b2 音频、缩放、3D、场景共用吸附，alpha.75 macOS 实际验证的动作见阶段证据。
- [x] U29a3b3 主轨裁剪按输出时间换算；alpha.76 实测两倍速与暂停窗下左右边、邻接转场、Alt、取消、撤销与保存重开。
- [x] U29a3b4 音频淡化顶侧命中与中部裁剪分离，alpha.77 实测两边裁剪、短淡出及书签吸附。
- [x] U29a3b5 alpha.83 实际验证已选中的图片、文字、遮罩、按键、字幕左右裁剪，代表性绕过、取消、一次撤销及保存重开。首次直接拖图片的短行程另保留在证据中。

- [x] U29a4 主轨磁吸。默认保持连续排布，关闭后可以保留片段间隙；与 N 吸附独立。关联轨道跟随／分离仍单列。
- [x] U29a4a 原生空隙区间、音频静音与绑定验证。
- [x] U29a4b 画面渲染、拖动预览、播放和导出走过空隙，保留背景和独立覆盖层。原生验证通过，随磁吸编辑整包验收。
- [x] U29a4b1 空隙共用画面渲染、CLI 导出预览与完整成片。macOS 自有合成工程验证 RGBA MOV、NV12 MP4、单帧 JPEG 和仅光标 MOV。
- [x] U29a4b2 编辑器拖动预览和连续播放，包括从首段空隙启动、拖入空隙、中途跨越及尾部收尾。macOS 原生引擎验证，准备态保留原录制直入条件。
- [x] U29a4b3 桌面导出对话框的快速与独立预览入口接通空隙，裁切在空隙提示定位视频片段。macOS 原生命令实现通过，整包验收与磁吸编辑一并做。
- [x] U29a4c 开关、主轨移动与修剪、磁吸重排、右键命令与历史。alpha.78 实际编辑、保存重开和成片通过。
- [x] U29a4c1 已有空隙工程的桌面位置、时长、预览来源、转场、字幕、书签和吸附边缘对齐原生布局。
- [x] U29a4c2 接主轨磁吸开关与真实编辑。关闭后移动、裁剪和删除保留未编辑片段的位置和无源时段，开启后沿用连续时间线，原 N 吸附与 Alt 绕过独立。共用菜单、键盘、拖动与历史入口，实际窗口与成片通过。

- [x] U29a4d 终点忽略旧片尾空隙字段，保留中段留白与独立尾部内容。alpha.117 核对分割删除、撤销／重做、重开、最后一帧和 MP4 成片。
- [ ] U29a5 独立叠加轨的来源关联、固定时间与解除关联。按时间线关联交互约定先接工程模型和真实剪辑命令，再做界面和迁移。光标独立轨 U30 仍在 U29 完整工作流之后。
- [x] U29a5a 八类叠加轨保存关联及固定时间，旧数据兼容。磁吸重排和自由移动接入关联，先安排全屏文字暂停窗。
- [x] U29a5b 接入修剪、变速、分割、合并、删除、转场与收拢的关联映射。保持关键帧相位及固定内容，保留丢失来源状态，模型及界面组件验证同轨重叠与撤销，整包验收保留在 U29a5c。
- [x] U29a5c 关联入口、来源状态、保持位置、按片段变速和解除关联。新建根据当前所选片段关联，旧工程不猜测来源，原始字幕／按键及单一来源的自动缩放按可证实源数据处理。alpha.79 整包实测记录已归档。
- [x] U29a5d 跨切点自动缩放按已知来源拆分关联，保留原始曲线相位。alpha.81／82 已验收实际预览、切片编辑、重开与导出。
- [x] U29a5d1 以主轨输出映射判定整段同源，排除切点、无源区间及越界的误绑定。已接自动缩放生成入口，待与 U29a5d 整包验收。
- [x] U29a5d2 生成器读取可拆分的实际素材区间、起点源时间和明确的空隙，修复转场及字幕暂停后的浮点切点。跨来源分段保存、相位和实际预览／成片仍归 U29a5d。
- [x] U29a5d3 新录制和编辑器重新生成保存切片的来源与原始相位。工程重开通过，旧工程兼容；切片随素材编辑及成片仍归 U29a5d。
- [x] U29a5d4 所有来源保持相邻并等距移动时，主轨编辑移动整组缩放，保留原相位。独立移动、裁剪、变速与实际预览／成片仍归 U29a5d。
- [x] U29a5d5 主轨分割及合并后重绑保留的连续来源，拆分切片元数据时保留原相位。缺失区间与独立投影、渲染归 U29a5d。
- [x] U29a5d6 编辑器可计算单切片移动、修剪及变速后的输出与原相位，整组平移复用；独立结果持久化及共用渲染归 U29a5d。
- [x] U29a5d7 持久化线性切片原始源终点，重开与重复编辑都能按原相位重新计算；共用渲染、非线性暂停窗与实际预览／成片归 U29a5d。
- [x] U29a5d8 手动修改缩放范围及分割解除旧切片，取消和撤销恢复来源；共用渲染和成片归 U29a5d。
- [x] U29a5d9 共用渲染器为可证实的独立线性切片按原相位取样；复杂时钟、实际预览与成片归 U29a5d。
- [x] U29a5d10 转场双画面按片段实例采样各自的原相位；原生对照通过，窗口与成片归 U29a5d。
- [x] U29a5d11 全屏文字暂停与无源区间的保存、重绑和共用渲染取样；未覆盖的边界、窗口及成片归 U29a5d。
- [x] U29a5d12 部分剪除与删除素材后保留已知录制来源及存续切片相位，已删除实例无投影；样式、冲突及实际预览／成片归 U29a5d。
- [x] U29a5d13 独立切片按新输出时间应用局部裁切及轨道覆盖，渲染对照通过；重叠、实际预览／成片归 U29a5d。
- [x] U29a5d14 独立切片只在真实重叠区间让出，保持其余原相位及转场两侧，实际预览／成片归 U29a5d。
- [x] U29a5d15 alpha.81 本地安装，实际预览、保存重开与包内成片验收通过，证据已归档。
- [x] U29a5d16 缩放轨显示实际生效的来源切片，操作命中对应切片并保留撤销语义。原组、缺失、冲突和固定状态有对应显示，alpha.82 窗口与成片通过。
- [x] U29a5d16a 共用渲染区间接通缩放轨绘制、状态、选择和真实位置定位；源码组件及原生对照通过。
- [x] U29a5d16b 切片级移动、修剪和分割及单次撤销，alpha.82 已验收轨道命中、预览、重开与成片。
- [x] U29a5d16b1 独立切片按真实输出时刻分割，原相位和模糊连续，界面与原生验证通过。
- [x] U29a5d16b2 单切片手柄可恢复修剪，按保留相位取样，取消和单次撤销通过源码验证。
- [x] U29a5d16b3 命中切片可在所属素材内独立滑动，偏移随源速度换算，取消和单次撤销通过源码验证；整包归 U29a5d16b。
- [x] U29a5e 新增文本与内联编辑的撤销边界。alpha.80 macOS 实测空编辑一次撤销，输入与创建分别撤销，重做及保存重开通过。

## 无人值守阶段阻塞总览（2026-11-08，不改变各条目状态，仅说明无法本轮推进的原因）

1. 用户离开无法授予屏幕录制 TCC：U10b3b3 同步数值、U21b2b 录制浮窗置顶、真实录制触发的 U23/U23b/U23b2/U23b2q 自动缩放、U22c2b5p 生成期过滤无法实测。
2. 无 Windows/Linux 环境：U13–U16、U09b2c 平台语义仅能源码审计。
3. 需用户视觉/舒适度确认：U18、U19（含 U19c/U19d/U19d2/U19d3）、U20 系列动画/菜单观感、U29/U30 改造。
4. 自动化限制：U24 Dock 拖放（3 次尝试未打开工程）、U22 窗口缩放/语言切换触发（resize AX 失败、ChoiceSelect 选项不可达）。
5. 真实素材/会议/副屏/真机验收按用户要求延期。

其余可独立验证项已逐步完成并记录在 next/verification 与各轮 session 日志；本阶段候选状态见 docs/U17-可试用候选状态-2026-11-08.md。

2026-11-08 最终状态：在 alpha.108 源码执行 node scripts/jianku-unattended-check.mjs 通过（EXIT 0，前端构建/服务端函数/预渲染完成，输出“无人值守局部基线检查通过；不代表完整发布审计或实机验收通过”）。证据 next/verification/2026-11-08-unattended-check。
