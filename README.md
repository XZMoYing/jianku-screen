<p align="center">
  <img src="assets/branding/jianku-next-icon.png" width="108" alt="简库镜传 Next 图标" />
</p>

<h1 align="center">简库镜传 Next（Jianku Screen Next）</h1>

<p align="center">
  集<strong>本地录屏、非线性剪辑、AI 协作剪辑、实时演示与离线导出</strong>于一体的桌面视频创作工具。
</p>

<p align="center">
  <a href="#下载与试用">下载试用</a> ·
  <a href="#核心能力">核心能力</a> ·
  <a href="#命令行与-ai-agentjiankuscreen">CLI &amp; Agent</a> ·
  <a href="#从源码构建">从源码构建</a> ·
  <a href="#当前状态与已知边界">当前状态</a> ·
  <a href="#开源致谢与许可">许可与致谢</a>
</p>

---

## 这是什么？

**简库镜传 Next** 是一款以本地工作流为核心的录屏与演示工具：

- **录制**：将屏幕画面、光标轨迹、按键事件、摄像头、麦克风与系统声音分轨保存为 `.jks` 工程（兼容读取旧 `.cap` 工程）。
- **剪辑**：录制结束后直接进入内置非线性编辑器，提供多轨时间线、自动/手动焦点缩放、13 套可视化动画曲线、3D 运镜、转场、标注、字幕、书签、音效库、AI 剪辑与音频增强。
- **实时演示**：无需先录制再导出，直接把同一套 GPU 合成画面（背景、圆角、阴影、动态聚焦、平滑光标与摄像头叠加）实时输出到副屏或会议软件可共享的独立窗口，主屏保持原样。
- **Agent 与自动化**：内置 `jiankuscreen` 命令行工具，既支持人类使用的交互式 **TUI 控制台**，也支持 AI Agent 通过 `--headless` / `--json` / `--stdio` / MCP 无头调用。

> **工程分支说明**：当前默认主分支为 `main`（Tauri v2 + Rust / wgpu + SolidJS）。早期 C++20 / Qt 6 主分支已完整归档保留在 `legacy/qt-main` 与 `backup/qt-0.1.6-2026-10-11`；`rewrite/cap-foundation` 暂保留为过渡分支别名。

---

## 核心能力

### 1. 录屏与实时演示
- **分轨无损采集**：屏幕、摄像头、麦克风、系统声音、光标形状/热点与按键事件独立保存。
- **双模式主工作台**：同一套画面外观预设（壁纸、渐变、留白、圆角、内嵌框、阴影、摄像头与光标风格）无缝同步到「录制」与「实时演示」。
- **实时演示摄像头叠加**：演示时按录制同样的设置叠加摄像头画面（零拷贝 NV12 / 自动回退转换），并支持自动聚焦、手动快捷键聚焦与一键遮盖画面。
- **移动端捕获（macOS）**：支持通过 AVFoundation/CoreMediaIO 采集 iOS/iPadOS，以及通过捆绑的 `scrcpy` 采集 Android 设备画面。

### 2. 多风格光标与程序化音效
- **保留原生 + 扩展风格自由切换**：保留原有录制光标、macOS / Tahoe / Windows / 圆形光标，同时新增：
  - **守拙灵动（Shouzhuo）**：圆润蓝色箭头与抓手切换、点击按压回弹、动态倾角档位与二阶弹簧跟随名牌。
  - **流体 SDF 光标（FluidCursor）**：`圆角流体`、`经典流体`、`圆环准星`、`悬浮光点` 四种矢量几何与五种流光拖尾（`彗星流光` / `霓虹丝带` / `光点尾迹` / `极细丝线` / `流体涡流`）。
- **内置 17 条 48 kHz 立体声交互音效 + 纯 Rust 合成引擎**：支持点击、打字、选择、转场等事件自动对齐与预设混音（`narration` / `demo` / `minimal`）。

### 3. 编辑器与 AI 剪辑
- **时间线与包装**：剪映式元素/属性复制粘贴、主视频轨画面缩略图 + 音频波形、空白区框选多段、12 种 GPU 转场、6 种图形与步骤序号标注、13 套缩放/3D 运镜曲线。
- **双通道 AI 剪辑**：既可在软件内配置 API，也可自动检测并调用本机已安装的外部 Agent CLI（Codex、Claude Code、OpenCode、Antigravity、Gemini CLI、Cursor CLI 等）执行增量剪辑动作。
- **音频与导出**：ITU-R BS.1770-4 自动响度平衡、4 段人声均衡器（Voice EQ）、文字稿语气词/长停顿清理、硬件编码失败自动回退 `libx264`、多块并行 MP4 极速导出以及 GIF / MP3 / WAV 导出。

### 4. 首次启动向导
- 翻页式动画卡片引导：先选界面语言与深浅主题，再配置默认光标风格、系统权限与是否将 `jiankuscreen` 添加到系统 `PATH`（跳过后随时可在「设置 → CLI」里开启）。
- 欢迎影片与尾奏音乐通过持久化音频管线平滑衔接，支持随时按 `ESC` 交叉淡入淡出跳过并在第一页静音。

---

## 下载与试用

当前版本：**`0.2.0-alpha.127`（Pre-release 试用版）**

在仓库的 **GitHub Releases** 页面获取四端安装包（由 GitHub Actions 通过 [release-4-targets.yml](.github/workflows/release-4-targets.yml) 自动构建并附带 `SHA256SUMS.txt`）：

| 平台 | 架构 | 安装包 | 签名状态 |
| --- | --- | --- | --- |
| Windows | x86_64 | `Jianku-Screen-Next-0.2.0-alpha.127-windows-x64-setup.exe` | 未签名试用版 |
| Windows | ARM64 | `Jianku-Screen-Next-0.2.0-alpha.127-windows-arm64-setup.exe` | 未签名试用版 |
| macOS | Apple Silicon (ARM64) | `Jianku-Screen-Next-0.2.0-alpha.127-macos-arm64.dmg` | ad-hoc 临时签名（未公证） |
| macOS | Intel (x86_64) | `Jianku-Screen-Next-0.2.0-alpha.127-macos-x64.dmg` | ad-hoc 临时签名（未公证） |

> **首次打开提示**：
> - **macOS**：因未经过 Apple 公证，如提示“无法验证开发者”，请到「系统设置 → 隐私与安全性」点击「仍要打开」，或在终端执行 `xattr -cr "/Applications/Jianku Screen Next.app"`。排查录屏权限时请务必从**访达或 Dock**启动应用，否则系统会把 TCC 权限记在终端名下。
> - **Windows**：因试用版未做代码签名，若 SmartScreen 弹窗提醒，点击「更多信息 → 仍要运行」即可。

---

## 命令行与 AI Agent（`jiankuscreen`）

在桌面端初始化向导或「设置 → CLI」中安装 `jiankuscreen` 到系统 `PATH` 后，即可在终端直接使用：

```sh
# 交互式 TUI 控制台（方向键 / Tab / 1-6 切换，r 刷新，Enter 执行，q 退出）
jiankuscreen
jiankuscreen tui

# AI Agent 无头模式（绝不打开交互界面，直接输出结构化 JSON 快照）
jiankuscreen --headless --json
jiankuscreen tui --headless --stdio   # 持续收发 NDJSON 指令（ping/status/targets/recordings/agents/sessions/stop_session/commands/quit）

# 常用工作流命令
jiankuscreen guide --json                                    # 获取完整机器可读能力清单
jiankuscreen doctor --json                                   # 检查权限与环境就绪状态
jiankuscreen targets --json                                  # 枚举屏幕、窗口、摄像头与麦克风
jiankuscreen agents detect --json                            # 检测本机已安装的 AI Agent CLI
jiankuscreen record start --screen <id> --detach --json      # 后台无头录屏
jiankuscreen record stop --id <recordingId> --json           # 停止后台录屏
jiankuscreen edit apply <path.jks> --actions-json '[...]'    # 执行增量 AI 剪辑动作
jiankuscreen sfx generate <path.jks> --preset demo --json    # 生成同步音效轨
jiankuscreen export <path.jks> --output out.mp4 --json       # 离线导出视频
```

> 若早期曾安装过旧的 `jianku` 软链，可运行 `jiankuscreen desktop migrate-legacy` 一键迁移。

---

## 目录结构

```text
next/cap/                 当前产品源码（Tauri v2 + SolidJS + Rust / wgpu）
  apps/desktop/           桌面端界面（SolidJS）与原生壳层（src-tauri）
  apps/cli/               jiankuscreen CLI（含 TUI、--headless、MCP、Agent 集成）
  crates/                 recording / project / rendering / export / audio / cli-install 等核心 crate
  scripts/                简库构建、图标生成、安装、本地化审计与卫生守卫脚本
  licenses/               第三方开源组件完整许可文本
  JIANKU-NOTICE.md        上游来源、修改记录与归属声明
.github/workflows/        四端 Release 构建工作流（release-4-targets.yml）
assets/branding/          品牌图标源稿与生成说明
docs/                     开发交接、架构/矩阵文档与历史审计记录
next/verification/        各阶段实测证据目录
src/ ui/ tests/           早期 Qt 6 / C++20 历史代码（已停用，保留追溯）
```

---

## 从源码构建

### 环境要求
- **通用**：Rust `1.88.0`、Bun `1.4.0`、Node `20+`
- **macOS**：完整 Xcode（以及用于构建 Android 捕获组件的 `meson`、`ninja`、`pkg-config`、`sdl3`）
- **Windows**：Visual Studio Build Tools（对应 x64 / ARM64 C++ 工具集）、CMake、LLVM `libclang.dll`

### 常用命令（在 `next/cap/` 目录下执行）

```sh
node scripts/jianku.mjs setup               # 安装 JS 依赖并下载原生媒体依赖（FFmpeg / ONNX Runtime / DXC）
node scripts/jianku.mjs config [platform]   # 查看 darwin / win32 / linux 合并后的 Tauri 配置
node scripts/jianku.mjs check               # cargo fmt --check + cargo check --locked -p cap-desktop
node scripts/jianku.mjs release             # 构建本机发布版（macOS 自动签名）
node scripts/jianku.mjs dmg release         # macOS 生成品牌化 .dmg 安装包
node scripts/jianku-unattended-check.mjs    # 局部基线校验（配置、卫生守卫、构建与测试）
```

更多交接细节与已知坑见 [`docs/开发交接.md`](docs/开发交接.md) 与 [`docs/跨平台构建入口.md`](docs/跨平台构建入口.md)。

---

## 当前状态与已知边界

本着诚实透明的原则，以下能力尚未全部完成实机人工验收：

- **Windows（x64 / ARM64）与 macOS Intel**：已补齐打包配置、托盘图标、NSIS/WiX 品牌图与 GitHub Actions 构建管线，但**仍需在对应真机上做安装、录屏、权限与渲染验收**。
- **macOS 主干**：本机合成测试、单元测试与 `0.2.0-alpha.127` 打包签名已通过；副屏、会议共享、移动设备与多场景主观动效对照仍需用户实机确认。
- **已知技术债**：部分核心文件较大、旧 Qt 文件仍留在仓库根目录、CLI 默认录制目录标识待与 `com.jianku.screen.next` 对齐（详见后续治理计划）。

---

## 开源致谢与许可

- **`Cap`（上游 `6cfdd172…`）**：`next/cap/` 基于 [CapSoftware/Cap](https://github.com/CapSoftware/Cap) 0.6.0 开发，遵循原始 **AGPLv3 及例外授权**；详情见 [`next/cap/LICENSE`](next/cap/LICENSE) 与 [`next/cap/JIANKU-NOTICE.md`](next/cap/JIANKU-NOTICE.md)。
- **`Shouzhuo-Cursor-Skill`（MIT）**：[Shouzhuo03/Shouzhuo-Cursor-Skill](https://github.com/Shouzhuo03/Shouzhuo-Cursor-Skill) — 光标 SVG 资产与动态回弹/倾角/跟随名牌思路（[`shouzhuo-cursor-LICENSE.txt`](next/cap/licenses/shouzhuo-cursor-LICENSE.txt)）。
- **`Shouzhuo-SFX-skill`（MIT）**：[Shouzhuo03/Shouzhuo-SFX-skill](https://github.com/Shouzhuo03/Shouzhuo-SFX-skill) — 17 条 48 kHz 音效素材与合成思路（[`shouzhuo-sfx-LICENSE.txt`](next/cap/licenses/shouzhuo-sfx-LICENSE.txt)）。
- **`FluidCursor`（MIT）**：[lyfiiu/FluidCursor](https://github.com/lyfiiu/FluidCursor) — 2D SDF 光标几何、速度融合与流光拖尾 WGSL 移植（[`fluid-cursor-LICENSE.txt`](next/cap/licenses/fluid-cursor-LICENSE.txt)）。
- **`dogsc`（MIT）**：[laogou717/dogsc](https://github.com/laogou717/dogsc) — 动态壁纸扫描与渲染、界面切换动效参数、网格背景图案，以及自动响度平衡、摄像头美颜与时间线框选多段等设计参考（[`dogsc-LICENSE.txt`](next/cap/licenses/dogsc-LICENSE.txt)）。
- **其他依赖**：`material-color-utilities`（Apache-2.0）、`scrcpy`（Apache-2.0）、`SDL`（zlib），完整许可均位于 [`next/cap/licenses/`](next/cap/licenses/)。
- 本项目为独立衍生产品，不代表 Cap Software，也不连接其官方更新或账号服务。
