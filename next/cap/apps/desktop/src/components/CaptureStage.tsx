import { createEffect, createSignal, onCleanup, onMount, Show } from "solid-js";
import { ASPECT_RATIOS } from "~/routes/editor/projectConfig";
import FrameWorker from "~/utils/frame-worker?worker";
import { t as localize } from "~/utils/i18n";
import { type CaptureStyle, commands } from "~/utils/tauri";
import IconLucideSparkles from "~icons/lucide/sparkles";
import { MotionText } from "./MotionText";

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
	let worker: Worker | undefined;
	let pending: ArrayBuffer | undefined;
	let available = false;
	const config = () => {
		if (!props.style) return;
		const value = structuredClone(props.style.config);
		value.camera.hide = !props.cameraEnabled || value.camera.hide;
		return value;
	};
	const send = () => {
		if (!available || !pending || !worker || disposed) return;
		const buffer = pending;
		pending = undefined;
		available = false;
		worker.postMessage({ type: "frame", buffer }, [buffer]);
	};
	const requestRepaint = () => {
		if (disposed || !ready() || playing()) return;
		worker?.postMessage({ type: "repaint" });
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
				socket = new WebSocket(`ws://127.0.0.1:${port}/?paced=true`);
				socket.binaryType = "arraybuffer";
				socket.onmessage = (event: MessageEvent<ArrayBuffer>) => {
					pending = event.data;
					send();
				};
				socket.onopen = () => {
					setConnected(true);
					setError("");
				};
				socket.onerror = () => setError(localize("画面连接失败，请重试"));
				socket.onclose = () => {
					if (!disposed) {
						setConnected(false);
						setError(localize("画面连接已断开，点击重试"));
					}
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
		worker = new FrameWorker();
		worker.onmessage = (
			event: MessageEvent<{
				type: string;
				message?: string;
				width?: number;
				height?: number;
			}>,
		) => {
			const data = event.data;
			if (data.type === "frame-rendered") {
				if (socket?.readyState === WebSocket.OPEN) socket.send("presented");
				if (data.width && data.height)
					canvas.style.setProperty(
						"--jk-preview-ratio",
						String(data.width / data.height),
					);
				const wasReady = ready();
				setReady(true);
				setError("");
				if (!wasReady) {
					requestAnimationFrame(() => {
						if (!disposed) worker?.postMessage({ type: "repaint" });
					});
				}
				canvas.dispatchEvent(
					new CustomEvent("preview-presented", {
						detail: { time: performance.now(), ...data },
					}),
				);
			}
			if (["ready", "frame-rendered", "request-frame"].includes(data.type)) {
				available = true;
				send();
			} else if (data.type === "error")
				setError(data.message ?? localize("输出画面暂时不可用"));
		};
		const offscreen = canvas.transferControlToOffscreen();
		worker.postMessage(
			{
				type: "init-canvas",
				canvas: offscreen,
				preserveAlpha: true,
				renderOnArrival: true,
			},
			[offscreen],
		);
		void schedule();
		const visibility = () => {
			const isVisible = document.visibilityState === "visible";
			setVisible(isVisible);
			if (isVisible) {
				requestAnimationFrame(() => requestRepaint());
			}
		};
		const onWindowReveal = () => {
			requestAnimationFrame(() => requestRepaint());
		};
		document.addEventListener("visibilitychange", visibility);
		window.addEventListener("focus", onWindowReveal);
		window.addEventListener("pageshow", onWindowReveal);
		let repaintTimer: ReturnType<typeof setTimeout> | undefined;
		let settleTimer: ReturnType<typeof setTimeout> | undefined;
		const scheduleLayoutRepaint = () => {
			if (!ready() || playing() || disposed) return;
			requestAnimationFrame(() => requestRepaint());
			if (repaintTimer) clearTimeout(repaintTimer);
			if (settleTimer) clearTimeout(settleTimer);
			repaintTimer = setTimeout(() => {
				repaintTimer = undefined;
				requestRepaint();
			}, 120);
			settleTimer = setTimeout(() => {
				settleTimer = undefined;
				requestRepaint();
			}, 420);
		};
		const resizeObserver = new ResizeObserver(scheduleLayoutRepaint);
		if (stageRef) {
			resizeObserver.observe(stageRef);
			stageRef.addEventListener("transitionend", scheduleLayoutRepaint);
		}
		const keepAliveTimer = setInterval(() => {
			if (visible() && ready() && !playing() && !disposed) {
				worker?.postMessage({ type: "repaint" });
			}
		}, 1500);
		onCleanup(() => {
			if (repaintTimer) clearTimeout(repaintTimer);
			if (settleTimer) clearTimeout(settleTimer);
			clearInterval(keepAliveTimer);
			resizeObserver.disconnect();
			stageRef?.removeEventListener("transitionend", scheduleLayoutRepaint);
			document.removeEventListener("visibilitychange", visibility);
			window.removeEventListener("focus", onWindowReveal);
			window.removeEventListener("pageshow", onWindowReveal);
		});
	});
	createEffect(() => {
		if (props.style && worker && !connected() && !error()) void schedule();
	});
	onCleanup(() => {
		disposed = true;
		socket?.close();
		worker?.postMessage({ type: "cleanup" });
		worker?.terminate();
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
