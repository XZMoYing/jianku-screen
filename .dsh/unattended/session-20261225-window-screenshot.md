# 2026-12-25 桌面窗口与截图

本轮按用户当日要求处理，起点为 main 的 aa6dbf63。未替换已安装应用，未使用用户真实录制或截图工程。

## 窗口

- 主窗口和设置窗口使用系统标题栏，主窗口原操作区保留主题、置顶和设置按钮。默认不置顶，沿用手动置顶偏好。移除了主窗口鼠标进入时的恢复、取消最小化和聚焦路径。
- 复查了录制编辑器、截图编辑器、摄像头、录制控制、目标选择、遮挡、提词器和演示窗口。移除了遮挡层主动聚焦摄像头和录制控制的行为。截图编辑器由原生端显示一次，选区交给编辑器后主窗口不再自行抢回焦点。保留录制浮层的专门层级。
- 实机待验时先关闭手动置顶。Windows 让另一个应用挡住部分主窗口，往返移过未遮挡部分，前台应保持不变。macOS 将设置叠在主窗口上，快速移过两个窗口的边界，设置应保持前置。两端再试拖动标题栏、最小化、缩放和关闭以及选区取消。

## 激活向导和截图

- 光标步骤后进入快捷键。新配置使用 Final Cut Pro，原有键位及分预设的自定义设置保留。全局截屏和录制快捷键沿用设置页的冲突检测。
- 新截图保留 original.png，另存 screenshot-cursor.json 和 content/screenshot-cursor.png。按显示器、窗口或区域换算热点，范围外或无可用光标时不添加。单段工程格式保留，渲染前在内存中适配录制编辑器的光标资源。旧截图没有指针数据时无法还原。
- 静态画面复用背景、布局、内边距、圆角、阴影、边框、刘海、色彩校正及光标样式等控件。动态轨道、音频、点击和移动动画不用于静态图片。保留原有自动化跳过编辑器的规则。
- 用遮挡工具框选后选择马赛克或模糊并调强度。马赛克用随机选区标识生成稳定的块宽、高和亮度扰动，模糊分三轮横纵滑动平均。裁剪通过原图坐标重映射，不删除暂时处于裁剪区外的遮挡。编辑器、历史列表和浮层的图像复制对工程使用合成结果。
- 编辑是非破坏性的，工程、原图、原图缩略图和截取时已经触发的原图自动化仍可能含敏感信息。马赛克与模糊不能保证不可推断。外发前核对导出的 PNG，不要分发原工程。

## 验证

- 在 next/cap 运行 node scripts/jianku-unattended-check.mjs，窄范围 Biome、cargo fmt --all，桌面端 bun run tsc --noEmit。界面测试使用 bun run vitest run --config vitest.interface.config.ts，23 个文件 365 项通过。另跑截图几何、遮挡算法、录制光标样式、播放头及本地化，5 个文件 18 项通过。
- node --test scripts/jianku-screenshot-canvas.test.mjs 使用 PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH 指向本机已有 Chromium Headless Shell 1255。24 帧合成画面逐帧核对遮挡预览、编码后再解码的 PNG 及选区外像素。另用模拟 Tauri 和帧数据的构建前端打开光标、布局和框选遮挡面板。此项不覆盖原生窗口层级和系统权限。
- node --test scripts/jianku-window-hover.test.mjs 使用相同的 Chromium，运行构建后的前端并模拟 Tauri 系统接口。Windows 和 macOS 各派发 100 轮鼠标进出，启动阶段能观察到窗口恢复，随后鼠标进出触发的显示、聚焦和取消最小化请求均为零。
- cargo test --locked --release -p cap-desktop --lib desktop_window_ -- --test-threads=1 两项通过。桌面测试二进制再按 screenshot、hotkeys::tests、windows::content_window_tests 和 target_select_overlay::tests 筛选，合计 29 项通过，包含前两项。合成工程实走本机 GPU 导出路径，确认中心红色光标、隐藏光标、改为圆形和留白扩大输出。未覆盖真实指针采集与真实窗口切换。
- 提交包括 4cc3be29 窗口、576ad643 向导、8f6ce90f 悬停回归、b8b8bcb5 截图。Git 自动维护提示存在较多不可达松散对象，未清理共享元数据。
- 最终基线退出码 0。前端构建保留 Vinxi 的 entry-client 默认导出提示和 Browserslist 数据时效提示。最终构建上复跑两端悬停与连续 24 帧 PNG 检查均通过。未发布、未安装，未进行 Windows 编译或两端系统桌面实测。
