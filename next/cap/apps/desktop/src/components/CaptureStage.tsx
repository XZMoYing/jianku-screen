import { getCurrentWindow } from "@tauri-apps/api/window";
import { createEffect, createSignal, onCleanup, onMount, Show } from "solid-js";
import { ASPECT_RATIOS } from "~/routes/editor/projectConfig";
import { t as localize } from "~/utils/i18n";
import { type CaptureStyle, commands } from "~/utils/tauri";
import IconLucideSparkles from "~icons/lucide/sparkles";
import { MotionText } from "./MotionText";

interface ParsedRgbaFrame {
	width: number;
	height: number;
	strideBytes: number;
	frameNumber: number;
	targetTimeNs: bigint;
}

function parsePackedRgbaFrame(buffer: ArrayBuffer): ParsedRgbaFrame | null {
	if (buffer.byteLength < 24) return null;
	const meta = new DataView(buffer, buffer.byteLength - 24, 24);
	const strideBytes = meta.getUint32(0, true);
	const height = meta.getUint32(4, true);
	const width = meta.getUint32(8, true);
	const frameNumber = meta.getUint32(12, true);
	const targetTimeNs = meta.getBigUint64(16, true);
	const expectedRowBytes = width * 4;
	const availableLength = strideBytes * height;
	if (
		!width ||
		!height ||
		strideBytes < expectedRowBytes ||
		buffer.byteLength - 24 < availableLength
	) {
		return null;
	}
	return { width, height, strideBytes, frameNumber, targetTimeNs };
}

export default function CaptureStage(props: {
	style: CaptureStyle | undefined;
	cameraEnabled: boolean;
}) {
	let canvas!: HTMLCanvasElement;
	let stageRef!: HTMLDivElement;
	const [playing, setPlaying] = createSignal(false);
	const [error, setError] = createSignal("");
	const [ready, setReady] = createSignal(false);
	const [connected, setConnected] = createSignal(false);
	const [visible, setVisible] = createSignal(
		document.visibilityState === "visible",
	);
	const ratio = () => props.style?.config.aspectRatio;
	let disposed = false;
	let starting = false;
	let rescheduleNeeded = false;
	let socket: WebSocket | undefined;
	let ctx: CanvasRenderingContext2D | null = null;
	let cachedImageData: ImageData | null = null;
	let pendingBuffer: ArrayBuffer | undefined;
	let drawRaf = 0;
	let repaintRaf = 0;
	let autoReconnectAttempted = false;

	const config = () => {
		if (!props.style) return;
		const value = structuredClone(props.style.config);
		value.camera.hide = !props.cameraEnabled || value.camera.hide;
		return value;
	};

	const blitCachedFrame = () => {
		if (disposed || !ctx || !cachedImageData) return;
		if (
			canvas.width !== cachedImageData.width ||
			canvas.height !== cachedImageData.height
		) {
			canvas.width = cachedImageData.width;
			canvas.height = cachedImageData.height;
		}
		ctx.putImageData(cachedImageData, 0, 0);
	};

	const requestRepaint = () => {
		if (disposed || !cachedImageData || !ctx) return;
		if (repaintRaf) return;
		repaintRaf = requestAnimationFrame(() => {
			repaintRaf = 0;
			blitCachedFrame();
		});
	};

	const drawPendingFrame = () => {
		drawRaf = 0;
		const buffer = pendingBuffer;
		pendingBuffer = undefined;
		if (!buffer || disposed || !ctx) return;

		const meta = parsePackedRgbaFrame(buffer);
		if (!meta) return;

		const { width, height, strideBytes, frameNumber, targetTimeNs } = meta;
		if (
			!cachedImageData ||
			cachedImageData.width !== width ||
			cachedImageData.height !== height
		) {
			cachedImageData = new ImageData(width, height);
		}

		const expectedRowBytes = width * 4;
		const src = new Uint8ClampedArray(buffer, 0, strideBytes * height);
		if (strideBytes === expectedRowBytes) {
			cachedImageData.data.set(src);
		} else {
			for (let row = 0; row < height; row += 1) {
				const srcOffset = row * strideBytes;
				cachedImageData.data.set(
					src.subarray(srcOffset, srcOffset + expectedRowBytes),
					row * expectedRowBytes,
				);
			}
		}

		blitCachedFrame();
		canvas.style.setProperty("--jk-preview-ratio", String(width / height));
		setReady(true);
		setError("");
		autoReconnectAttempted = false;
		if (socket?.readyState === WebSocket.OPEN) {
			socket.send("presented");
		}
		canvas.dispatchEvent(
			new CustomEvent("preview-presented", {
				detail: {
					time: performance.now(),
					width,
					height,
					frameNumber,
					targetTimeNs,
				},
			}),
		);
	};

	const schedule = async () => {
		const value = config();
		if (!value || disposed) return;
		if (starting) {
			rescheduleNeeded = true;
			return;
		}
		try {
			if (connected()) {
				await commands.updateCapturePreview(value, playing() && visible());
			} else {
				starting = true;
				const port = await commands.startCapturePreview(
					value,
					playing() && visible(),
				);
				if (disposed) {
					await commands.stopCapturePreview();
					return;
				}
				socket?.close();
				const ws = new WebSocket(`ws://127.0.0.1:${port}/?paced=true`);
				socket = ws;
				ws.binaryType = "arraybuffer";
				ws.onmessage = (event: MessageEvent<ArrayBuffer>) => {
					if (disposed || socket !== ws) return;
					pendingBuffer = event.data;
					if (!drawRaf) {
						drawRaf = requestAnimationFrame(drawPendingFrame);
					}
				};
				ws.onopen = () => {
					if (disposed || socket !== ws) return;
					setConnected(true);
					setError("");
				};
				ws.onerror = () => {
					if (disposed || socket !== ws) return;
					if (visible()) {
						setError(localize("画面连接失败，请重试"));
					}
				};
				ws.onclose = () => {
					if (disposed || socket !== ws) return;
					setConnected(false);
					if (!visible()) return;
					if (!autoReconnectAttempted) {
						autoReconnectAttempted = true;
						setTimeout(() => {
							if (!disposed && !connected() && visible()) {
								void schedule();
							}
						}, 350);
						return;
					}
					setError(localize("画面连接已断开，点击重试"));
				};
			}
		} catch (e) {
			if (!disposed) setError(String(e));
		} finally {
			starting = false;
			if (rescheduleNeeded && !disposed) {
				rescheduleNeeded = false;
				void schedule();
			}
		}
	};

	createEffect(() => {
		props.style;
		props.cameraEnabled;
		playing();
		visible();
		if (connected()) void schedule();
	});

	onMount(() => {
		// Use a main-thread 2D canvas instead of a WebGPU OffscreenCanvas worker:
		// preview frames are already GPU-rendered by Rust at <= 960px RGBA, and a
		// standard 2D canvas retains its backing bitmap across macOS WKWebView
		// window focus switches, occlusion, and container shrink transitions.
		ctx = canvas.getContext("2d", { alpha: true });
		if (!ctx) {
			setError(localize("输出画面暂时不可用"));
			return;
		}
		void schedule();

		let repaintTimer: ReturnType<typeof setTimeout> | undefined;
		let settleTimer: ReturnType<typeof setTimeout> | undefined;
		const scheduleLayoutRepaint = () => {
			if (disposed) return;
			requestRepaint();
			if (repaintTimer) clearTimeout(repaintTimer);
			if (settleTimer) clearTimeout(settleTimer);
			repaintTimer = setTimeout(() => {
				repaintTimer = undefined;
				requestRepaint();
			}, 120);
			settleTimer = setTimeout(() => {
				settleTimer = undefined;
				requestRepaint();
			}, 400);
		};

		const handleWindowReveal = () => {
			if (disposed) return;
			scheduleLayoutRepaint();
			if (!connected() && !starting && config()) {
				autoReconnectAttempted = false;
				setError("");
				void schedule();
			}
		};

		const visibility = () => {
			const isVisible = document.visibilityState === "visible";
			setVisible(isVisible);
			if (isVisible) {
				handleWindowReveal();
			}
		};

		document.addEventListener("visibilitychange", visibility);
		window.addEventListener("focus", handleWindowReveal);
		window.addEventListener("pageshow", handleWindowReveal);

		let unlistenFocus: (() => void) | undefined;
		void Promise.resolve()
			.then(() =>
				getCurrentWindow().onFocusChanged(({ payload: focused }) => {
					if (focused) handleWindowReveal();
				}),
			)
			.then((unlisten) => {
				if (disposed) unlisten();
				else unlistenFocus = unlisten;
			})
			.catch(() => undefined);

		const resizeObserver = new ResizeObserver(scheduleLayoutRepaint);
		if (stageRef) {
			resizeObserver.observe(stageRef);
			stageRef.addEventListener("transitionend", scheduleLayoutRepaint);
		}

		onCleanup(() => {
			if (repaintTimer) clearTimeout(repaintTimer);
			if (settleTimer) clearTimeout(settleTimer);
			unlistenFocus?.();
			resizeObserver.disconnect();
			stageRef?.removeEventListener("transitionend", scheduleLayoutRepaint);
			document.removeEventListener("visibilitychange", visibility);
			window.removeEventListener("focus", handleWindowReveal);
			window.removeEventListener("pageshow", handleWindowReveal);
		});
	});

	createEffect(() => {
		if (props.style && ctx && !connected() && !error()) void schedule();
	});

	onCleanup(() => {
		disposed = true;
		if (drawRaf) cancelAnimationFrame(drawRaf);
		if (repaintRaf) cancelAnimationFrame(repaintRaf);
		socket?.close();
		void commands.stopCapturePreview();
	});

	return (
		<section class="jk-capture-stage" aria-label={localize("捕获画面布局示意")}>
			<div ref={stageRef} class="jk-stage-canvas jk-stage-rendered">
				<canvas
					ref={canvas}
					class="jk-stage-gpu"
					aria-label={localize("使用编辑器渲染器的画面示意")}
				/>
				<Show when={error()}>
					<button type="button" class="jk-preview-error" onClick={schedule}>
						{localize("预览暂不可用，点击重试")}
					</button>
				</Show>
				<Show when={!ready() && !error()}>
					<span class="jk-preview-loading">{localize("正在准备画面…")}</span>
				</Show>
			</div>
			<footer class="jk-stage-footer">
				<span>
					<i />
					{localize("画面示意")}
				</span>
				<button
					type="button"
					class="jk-motion-btn"
					aria-pressed={playing()}
					onClick={() => {
						setPlaying(!playing());
					}}
				>
					<IconLucideSparkles class="size-3.5 shrink-0" />
					<MotionText
						text={playing() ? localize("暂停动效") : localize("播放动效")}
					/>
				</button>
				<span>
					{ratio()
						? ASPECT_RATIOS[ratio() ?? "wideScreen"].ratio.join(":")
						: localize("适合屏幕")}
				</span>
			</footer>
		</section>
	);
}
