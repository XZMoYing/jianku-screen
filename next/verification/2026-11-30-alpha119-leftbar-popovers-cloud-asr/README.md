# 2026-11-30 `0.2.0-alpha.119` 常驻可拖左栏、弹窗与提示可见度修复及云端字幕 API 验证报告

- **版本**：`0.2.0-alpha.119` / `2026.119.0`
- **冻结提交**：`403e68a`（标签 `next-v0.2.0-alpha.119-candidate`）
- **安装路径**：`/Applications/Jianku Screen Next.app`
- **回滚版本**：`0.2.0-alpha.118`（`/Applications/.jianku-next-update-LeLszM/previous.app`）
- **签名证书**：`JiankuLocalSign`（`ABA7E0BD3DCC33AAC18042D416FBE9D78E588D93`）

## 1. 改造内容

1. **常驻可拖拽左侧栏与素材/书签切换（`Editor.tsx`、`ClipsSidebar.tsx`、`Header.tsx`、`editor-layout.ts`、`expressive.css`）**
   - 左侧素材栏改为常驻展示（移除顶部冗余的「素材」「书签」按钮及「← 收起素材区」），在左栏与中央预览之间新增与右栏一致的可拖拽分隔条（`.jk-inspector-divider`，支持双击恢复默认宽度 `280px`、键盘左右微调及本地持久化 `editor-materials-width`）。
   - 左栏顶部新增「素材 / 书签」`.jk-ed-seg` 切换器，书签列表直接内嵌在左栏（支持重命名、跳转时间戳、删除与撤销删除）。
   - 素材 6 分类选项卡（视频 / 音频 / 文字 / 标注 / 运镜 / 转场）改为与右栏完全一致的折叠胶囊滑轨（`.jk-inspector-tab-motion` + `.jk-tab-label`）以及 `<MotionText>` 标题副标题滚字切换。
2. **弹窗与画布提示细节修复（`expressive.css`、`ui.tsx`、`Tooltip.tsx`、`Player.tsx`、`CanvasElementsOverlay.tsx`、`TranscriptPage.tsx`、`ConfigSidebar.tsx`）**
   - 修复全局 Tooltip 浅底白字可见度低问题：为 `:root [role="tooltip"]` 补齐 `color: var(--jk-ink)` 与清晰边框，并同步修正 `Tooltip.tsx`、`ComingSoonTooltip`（`ui.tsx`）与 `TranscriptPage.tsx` 时间气泡的文字与快捷键 `<kbd>` 对比度。
   - 修复下拉/弹出菜单动效抖动：移除 `topLeftAnimateClasses` / `topCenterAnimateClasses` / `topRightAnimateClasses` / `topSlideAnimateClasses` 中与 `.jk-menu-surface` 冲突的 Tailwind `animate-in`/`animate-out` 规则，并将 `.jk-menu-surface` 调优为干脆、无过冲的 `220ms cubic-bezier(0.22, 1, 0.36, 1)`。
   - 修复预览清晰度下拉框底部裁切 `原始清晰度` 的问题（`Player.tsx` 调整为 `max-h-[min(420px,calc(100vh-140px))] space-y-0.5`）。
   - 为预览画布上的元素标签（如 `屏幕 🔒`）及「缩放片段生效时，屏幕画面不可移动」横幅增加平滑的出现/消失 `opacity + transform` 过渡动画。
   - 将右栏 `快捷键显示` 译名修正为 `键盘操作显示`（同步更新 `en.json`）。
3. **云端语音大模型字幕 API（`src-tauri/src/cloud_asr.rs`、`captions.rs`、`general_settings.rs`、`CaptionsTab.tsx`）**
   - 字幕面板顶部新增「本地模型 / 云端 API」切换，保留离线 Whisper / Parakeet 下载能力。
   - 后端新增 `transcribe_audio_cloud` 命令与本地持久化 `CloudAsrSettings`，支持：
     - **豆包大模型语音识别（火山引擎 Flash 极速版）**：支持 `App ID` / `Access Token` / `Resource ID` / 自定义端点、Base64 WAV 分段上传与词级时间戳解析；
     - **通义千问语音模型（阿里云百炼 `qwen3-asr-flash`）**：支持基于能量 VAD 的自然语段切分与时间轴对齐；
     - **OpenAI 兼容语音转写 API**：支持 OpenAI Whisper、Groq Turbo、硅基流动 SenseVoice 及自定义网关，支持 `verbose_json` 词级/句级时间戳。
4. **仿真键盘按键交互设计稿（未合入软件，位于未跟踪目录 `ui-drafts-2026-11/keycap-presets-lab.html`）**
   - 提供实时实体键盘监听、6 套仿真键帽材质（PBT 客制化机械灰红、Mac 剪刀脚薄膜、莱卡阳极石墨铝、温润奶白 SA 球帽、黑透烟熏透光轴、柔雾液态玻璃）、独立非中断弹簧弹出物理引擎、满宽自动整体左移柔雾挤出，以及多组演示按钮供用户浏览器试玩确认。

## 2. 验证结果

- Biome（全部修改文件）：0 错误
- `node --test scripts/jianku-hygiene.test.mjs`：4/4 通过
- `node scripts/jianku-localization-audit.mjs`：`placeholderMismatches: 0`
- `bunx tsc --noEmit`：0 错误
- `vitest run src/routes/editor/editor-layout.test.ts`：7/7 通过
- `vitest run --config vitest.interface.config.ts`：21/21 文件，357/357 用例通过
- Rust 单测：`cloud_asr::tests` 4/4 通过、`general_settings::tests` 12/12 通过、`export_typescript_bindings` 1/1 通过
- 打包安装：`JiankuLocalSign` 签名、`codesign --verify --deep --strict` 通过、6 个二进制 SHA-256 一致、后台启动成功（PID `40636`）。

## 3. 验收边界

- 云端 API 的真实在线调用依赖用户填入有效的火山引擎 / 百炼 / OpenAI 兼容密钥，本轮通过离线单测验证了 JSON/WAV 编解码、VAD 切分与时间轴对齐逻辑，在线联调待用户填密钥实测。
- 仿真键盘按键目前仅交付独立 HTML 设计稿，待用户确认材质与动效手感后再正式合入软件渲染层。
