# 2026-12-26 系统音频和开场片

## 系统音频 · 61a1141e

用户截图显示 system audio pipeline setup → setup_audio_sources → BuildStream。代码中 CPAL 的 WASAPI 路径会将系统给出的混音描述重新构造，丢掉扬声器掩码和有效位数。在驱动报告兼容但非精确匹配时，旧代码会返回该错误。截图无法确定具体声卡、驱动版本或格式。

保留原先 CapSoftware/cpal 6013cb5f8bd3 的代码与许可，放在 next/cap/vendor/cpal，改动记录见 CAP-CHANGES.md。Windows 共享输入和输出在采样类型、采样率、声道数及帧字节数吻合时沿用原生混音描述。枚举保留已验证的原生格式，不盲目接受另一种采样规格。回环使用系统缓冲周期，静音保活、采集和重采样绑定同一设备配置。补足 I64 转换、U8 静音中点、异常缓冲区范围处理和失败诊断。转换失败会明确报错，不静默去掉音轨。

录制和快速录制都经过系统音频源。Windows 麦克风与输出保活共用 WASAPI。macOS 系统音频走 ScreenCaptureKit，Linux 使用输出监听源，未发现同一描述重建路径。设备切换、蓝牙和 HDMI 实机待验。

- 本机 macOS 通过 cargo fmt --all、scap-cpal 测试 1 项、cap-recording 麦克风测试 36 项，以及 cap-recording、scap-cpal、scap-ffmpeg 的 release 检查。
- Windows 交叉编译使用 stable 和 x86_64-pc-windows-gnu。CPAL 通过，scap-cpal 的工作区检查在 ring 缺少 x86_64-w64-mingw32-gcc 处受阻。用临时清单直接引用同一份 scap-cpal 库代码和依赖，去掉无关 workspace-hack 后，Windows 库与测试代码通过 cargo check --tests。未编译完整 Windows 桌面端。未接入用户声卡。
- 在 Windows 有音频输出设备的测试机上，建议设置 CAP_REQUIRE_AUDIO_ENDPOINT=1 后运行 cargo test -p scap-cpal --lib 和 cargo test -p cap-recording --test windows_loopback。再测两种录制模式下系统音频单独录制、叠加麦克风和录制中切换设备，检查声道及同步。

## 开场片 · 2f9e961c

保留 H.264 1920×1080、60 fps 片源及现有音频。小偏差仅微调视频速率，持续大于 450 毫秒至少 600 毫秒才跳转，跳转间隔至少 4 秒，缓冲或跳转中不追帧。保留 60.02 秒交接与 Esc 跳过。没有把动效提案接入软件。

本机 Chromium Headless Shell 1255 播放原始视频，使用模拟音频时钟。正常 10 秒报告 1 帧丢失、0 次跳转。每秒前 140 毫秒注入 95 毫秒时钟偏差，旧算法按约 16 毫秒轮询，10 秒 55 次跳转、340 次视频帧回调。新算法按 200 毫秒检查，0 次跳转、595 次帧回调。这是受控压力对比，不能推算真实低配 Windows 机器的帧率。

桌面 tsc、Biome、6 项开场片测试和 node scripts/jianku-unattended-check.mjs 通过。首次链接读到不兼容的 Command Line Tools SDK，使用本次进程的 Xcode SDKROOT 后通过，未改全局配置。基线通过后仅补充了 Windows 原生格式枚举修正及 Windows 专用测试，已重新交叉检查音频模块。

## 导出建议，未改代码

标准 MP4 已有 NV12 渲染、硬件编码和失败回退。渲染交接和编码交接分别有 8、4 帧的有界队列。极速模式按核心数与片长分段，使用多套解码器和软件编码，低内存机可能增加换页压力。文件大小优化可能触发第二次编码。

建议先采集解码等待、GPU 耗时、编码等待和峰值内存。仅在可用内存不足时对比原队列和较小队列，评估复用 NV12 缓冲、导出时暂停非必要预览。保持分辨率、帧率、编码器、码率、色彩、特效与音频参数不变。对比导出总耗时、峰值内存、交互延迟、完整解码帧数、时间戳和音画同步。没有收益或影响成片则保留原路径。切换编码器、改变压缩或分段策略需要用户另行选择。
