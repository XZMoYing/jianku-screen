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
	let liveCanvas!: HTMLCanvasElement;
	const [playing, setPlaying] = createSignal(false);
	const [error, setError] = createSignal("");
	const [ready, setReady] = createSignal(false);
	const [connected, setConnected] = createSignal(false);
	const [posterUrl, setPosterUrl] = createSignal<string | null>(null);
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
	let posterRevision = 0;
	let currentBlobUrl: string | null = null;
	let autoReconnectAttempted = false;

	const config = () => {
		if (!props.style) return;
		const value = structuredClone(props.style.config);
		value.camera.hide = !props.cameraEnabled || value.camera.hide;
		return value;
	};

	const setBlobPoster = (url: string | null) => {
		if (currentBlobUrl && currentBlobUrl !== url) {
			URL.revokeObjectURL(currentBlobUrl);
		}
		currentBlobUrl = url;
		setPosterUrl(url);
	};

	const capturePosterSnapshot = () => {
		if (
			disposed ||
			!liveCanvas ||
			liveCanvas.width <= 0 ||
			liveCanvas.height <= 0
		) {
			return;
		}
		const rev = ++posterRevision;
		if (typeof liveCanvas.toBlob === "function") {
			liveCanvas.toBlob((blob) => {
				if (disposed || rev !== posterRevision || !blob) return;
				setBlobPoster(URL.createObjectURL(blob));
			}, "image/png");
		} else {
			try {
				setBlobPoster(liveCanvas.toDataURL("image/png"));
			} catch {
				// Ignore in non-canvas environments
			}
		}
	};

	const blitCachedFrame = () => {
		if (disposed || !ctx || !cachedImageData) return;
		if (
			liveCanvas.width !== cachedImageData.width ||
			liveCanvas.height !== cachedImageData.height
		) {
			liveCanvas.width = cachedImageData.width;
			liveCanvas.height = cachedImageData.height;
		}
		ctx.putImageData(cachedImageData, 0, 0);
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
		if (!playing()) {
			capturePosterSnapshot();
		}
		setReady(true);
		setError("");
		autoReconnectAttempted = false;
		if (socket?.readyState === WebSocket.OPEN) {
			socket.send("presented");
		}
		liveCanvas.dispatchEvent(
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
		const isPlaying = playing();
		visible();
		if (!isPlaying && cachedImageData) {
			blitCachedFrame();
			capturePosterSnapshot();
		}
		if (connected()) void schedule();
	});

	onMount(() => {
		ctx = liveCanvas.getContext("2d", { alpha: true });
		if (!ctx) {
			setError(localize("输出画面暂时不可用"));
			return;
		}
		void schedule();

		const handleWindowReveal = () => {
			if (disposed) return;
			if (cachedImageData) {
				blitCachedFrame();
				if (!playing() && !posterUrl()) {
					capturePosterSnapshot();
				}
			}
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

		onCleanup(() => {
			unlistenFocus?.();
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
		posterRevision++;
		if (drawRaf) cancelAnimationFrame(drawRaf);
		socket?.close();
		if (currentBlobUrl) {
			URL.revokeObjectURL(currentBlobUrl);
			currentBlobUrl = null;
		}
		void commands.stopCapturePreview();
	});

	const showPoster = () => !playing() && !!posterUrl();

	return (
		<section class="jk-capture-stage" aria-label={localize("捕获画面布局示意")}>
			<div class="jk-stage-canvas jk-stage-rendered">
				<Show when={showPoster()}>
					<img
						src={posterUrl() ?? ""}
						class="jk-stage-poster"
						alt={localize("使用编辑器渲染器的画面示意")}
						draggable={false}
					/>
				</Show>
				<canvas
					ref={liveCanvas}
					class="jk-stage-gpu"
					data-hidden={showPoster() ? "true" : undefined}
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
