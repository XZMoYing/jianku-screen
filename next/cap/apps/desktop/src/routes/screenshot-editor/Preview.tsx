import { createElementBounds } from "@solid-primitives/bounds";
import {
	createEffect,
	createMemo,
	createSignal,
	on,
	onCleanup,
	Show,
} from "solid-js";
import { t as localize } from "~/utils/i18n";
import { supportsScreenshotOcr } from "~/utils/platform-capabilities";
import IconCapZoomIn from "~icons/cap/zoom-in";
import IconCapZoomOut from "~icons/cap/zoom-out";
import { EditorButton, Slider } from "../editor/ui";
import { AnnotationLayer } from "./AnnotationLayer";
import { useScreenshotEditorContext } from "./context";
import { getImageRect } from "./layout";
import { applyMaskAnnotations } from "./masks";
import { OcrSelectionOverlay } from "./OcrSelectionOverlay";

type WebKitGestureEvent = Event & {
	scale?: number;
	clientX?: number;
	clientY?: number;
};

// CSS for checkerboard grid
const gridStyle = {
	"background-color": "white",
	"background-image":
		"linear-gradient(45deg, #f0f0f0 25%, transparent 25%), linear-gradient(-45deg, #f0f0f0 25%, transparent 25%), linear-gradient(45deg, transparent 75%, #f0f0f0 75%), linear-gradient(-45deg, transparent 75%, #f0f0f0 75%)",
	"background-size": "20px 20px",
	"background-position": "0 0, 0 10px, 10px -10px, -10px 0px",
};

export function Preview(props: { zoom: number; setZoom: (z: number) => void }) {
	const {
		latestFrame,
		annotations,
		focusAnnotationId,
		setFocusAnnotationId,
		activePopover,
		setActivePopover,
		project,
		originalImageSize,
	} = useScreenshotEditorContext();
	const [canvasRef, setCanvasRef] = createSignal<HTMLCanvasElement>();
	let viewportRef: HTMLDivElement | undefined;

	const [canvasContainerRef, setCanvasContainerRef] =
		createSignal<HTMLDivElement>();
	const containerBounds = createElementBounds(canvasContainerRef);
	const padding = 20;

	const frame = () => {
		const f = latestFrame();
		if (!f) {
			return {
				width: 0,
				height: 0,
				bitmap: null,
			};
		}
		return f;
	};

	const frameWidth = () => frame().width;
	const frameHeight = () => frame().height;

	const imageRect = createMemo(() => {
		return getImageRect(
			{ width: frameWidth(), height: frameHeight() },
			originalImageSize(),
			project.background.padding,
			project.background.crop,
			project.aspectRatio,
			project.background,
		);
	});

	const bounds = createMemo(() => {
		return {
			x: 0,
			y: 0,
			width: frameWidth(),
			height: frameHeight(),
		};
	});

	const availableWidth = () =>
		Math.max((containerBounds.width ?? 0) - padding * 2, 0);
	const availableHeight = () =>
		Math.max((containerBounds.height ?? 0) - padding * 2, 0);

	const containerAspect = () => {
		const width = availableWidth();
		const height = availableHeight();
		if (width === 0 || height === 0) return 1;
		return width / height;
	};

	const contentAspect = () => {
		const width = bounds().width;
		const height = bounds().height;
		if (width === 0 || height === 0) return containerAspect();
		return width / height;
	};

	const size = () => {
		let width: number;
		let height: number;
		if (contentAspect() < containerAspect()) {
			height = availableHeight();
			width = height * contentAspect();
		} else {
			width = availableWidth();
			height = width / contentAspect();
		}

		return {
			width: Math.min(width, bounds().width),
			height: Math.min(height, bounds().height),
		};
	};

	const fitScale = () => {
		if (bounds().width === 0) return 1;
		return size().width / bounds().width;
	};

	const cssScale = () => fitScale() * props.zoom;
	const scaledWidth = () => frameWidth() * cssScale();
	const scaledHeight = () => frameHeight() * cssScale();
	const imageShadow = () =>
		props.zoom > 1
			? "none"
			: "0 4px 20px rgba(0, 0, 0, 0.15), 0 2px 8px rgba(0, 0, 0, 0.1)";
	const contentLeft = () =>
		(size().width - scaledWidth()) / 2 - bounds().x * cssScale() + pan().x;
	const contentTop = () =>
		(size().height - scaledHeight()) / 2 - bounds().y * cssScale() + pan().y;

	const [pan, setPan] = createSignal({ x: 0, y: 0 });
	const [isDragging, setIsDragging] = createSignal(false);
	const [dragStart, setDragStart] = createSignal({
		x: 0,
		y: 0,
		panX: 0,
		panY: 0,
	});

	const [previousBitmap, setPreviousBitmap] = createSignal<ImageBitmap | null>(
		null,
	);

	// Tracks whether the preview canvas has painted its first frame. The image
	// wrapper has rounded corners + a drop shadow; rendering it before the canvas
	// is painted briefly exposes the empty (transparent) canvas/shadow, which on a
	// window screenshot reads as a "transparent border" flash around the corners.
	// Gate the wrapper's visibility on the first paint to remove the transient.
	const [canvasHasContent, setCanvasHasContent] = createSignal(false);

	createEffect(() => {
		const frame = latestFrame();
		const currentBitmap = frame?.bitmap ?? null;
		const prevBitmap = previousBitmap();

		if (prevBitmap && prevBitmap !== currentBitmap) {
			prevBitmap.close();
		}

		setPreviousBitmap(currentBitmap);
	});

	onCleanup(() => {
		const bitmap = previousBitmap();
		if (bitmap) {
			bitmap.close();
			setPreviousBitmap(null);
		}
	});

	const zoomIn = () => {
		props.setZoom(Math.min(3, props.zoom + 0.1));
		setPan({ x: 0, y: 0 });
	};

	const zoomOut = () => {
		props.setZoom(Math.max(0.1, props.zoom - 0.1));
		setPan({ x: 0, y: 0 });
	};

	const clampZoom = (zoom: number) => Math.max(0.1, Math.min(3, zoom));

	createEffect(() => {
		const handleKeyDown = (e: KeyboardEvent) => {
			const target = e.target as HTMLElement;
			if (
				target.tagName === "INPUT" ||
				target.tagName === "TEXTAREA" ||
				target.isContentEditable
			) {
				return;
			}

			if (!e.metaKey && !e.ctrlKey) return;

			if (e.key === "-") {
				e.preventDefault();
				zoomOut();
			} else if (e.key === "=" || e.key === "+") {
				e.preventDefault();
				zoomIn();
			}
		};

		window.addEventListener("keydown", handleKeyDown);
		onCleanup(() => window.removeEventListener("keydown", handleKeyDown));
	});

	const zoomAtPoint = (clientX: number, clientY: number, newZoom: number) => {
		const rect = viewportRef?.getBoundingClientRect();
		const currentScale = fitScale() * props.zoom;
		const nextScale = fitScale() * newZoom;
		const sizeData = size();
		const boundsData = bounds();

		if (
			rect &&
			currentScale > 0 &&
			nextScale > 0 &&
			sizeData.width > 0 &&
			sizeData.height > 0
		) {
			const pointerX = clientX - rect.left;
			const pointerY = clientY - rect.top;
			const currentPan = pan();
			const contentX =
				boundsData.x +
				(pointerX -
					(sizeData.width - sizeData.width * props.zoom) / 2 -
					currentPan.x) /
					currentScale;
			const contentY =
				boundsData.y +
				(pointerY -
					(sizeData.height - sizeData.height * props.zoom) / 2 -
					currentPan.y) /
					currentScale;

			setPan({
				x:
					pointerX -
					(sizeData.width - sizeData.width * newZoom) / 2 -
					(contentX - boundsData.x) * nextScale,
				y:
					pointerY -
					(sizeData.height - sizeData.height * newZoom) / 2 -
					(contentY - boundsData.y) * nextScale,
			});
		}

		props.setZoom(newZoom);
	};

	// Coalesce rapid zoom input (trackpad pinch fires 60-120x/sec) into one
	// update per animation frame. Without this, every wheel/gesture tick triggers
	// a full reactive + layout pass on the scaled canvas, which is the source of
	// the zoom lag. Coordinate semantics are unchanged — we just apply at most
	// once per frame.
	let zoomRaf: number | null = null;
	let pendingZoom: { x: number; y: number; zoom: number } | null = null;
	const flushZoom = () => {
		zoomRaf = null;
		const p = pendingZoom;
		pendingZoom = null;
		if (p) zoomAtPoint(p.x, p.y, p.zoom);
	};
	const scheduleZoomAtPoint = (
		clientX: number,
		clientY: number,
		newZoom: number,
	) => {
		pendingZoom = { x: clientX, y: clientY, zoom: newZoom };
		if (zoomRaf == null) zoomRaf = requestAnimationFrame(flushZoom);
	};
	onCleanup(() => {
		if (zoomRaf != null) cancelAnimationFrame(zoomRaf);
	});

	const normalizeWheelDeltaY = (e: WheelEvent) => {
		if (e.deltaMode === 1) return e.deltaY * 16;
		if (e.deltaMode === 2) return e.deltaY * window.innerHeight;
		return e.deltaY;
	};

	let lastGestureScale = 1;
	let pinchZoom = 1;

	const handleWheel = (e: WheelEvent) => {
		e.preventDefault();
		if (e.ctrlKey) {
			const normalizedDelta = normalizeWheelDeltaY(e);
			if (normalizedDelta === 0) return;
			const delta =
				-Math.sign(normalizedDelta) * Math.max(Math.abs(normalizedDelta), 8);
			const zoomStep = 0.005;
			// Accumulate against any zoom already queued this frame so coalesced
			// ticks compose instead of overwriting each other.
			const base = pendingZoom ? pendingZoom.zoom : props.zoom;
			scheduleZoomAtPoint(
				e.clientX,
				e.clientY,
				clampZoom(base + delta * zoomStep),
			);
		} else {
			setPan((p) => ({
				x: p.x - e.deltaX,
				y: p.y - e.deltaY,
			}));
		}
	};

	const getGesturePoint = (e: WebKitGestureEvent) => {
		const rect = viewportRef?.getBoundingClientRect();
		return {
			clientX: e.clientX ?? (rect ? rect.left + rect.width / 2 : 0),
			clientY: e.clientY ?? (rect ? rect.top + rect.height / 2 : 0),
		};
	};

	const handleGestureStart = (event: Event) => {
		const e = event as WebKitGestureEvent;
		e.preventDefault();
		lastGestureScale = e.scale ?? 1;
		// Seed the running pinch target from the currently-applied zoom so the
		// rAF-coalesced deltas compose correctly across skipped frames.
		pinchZoom = props.zoom;
	};

	const handleGestureChange = (event: Event) => {
		const e = event as WebKitGestureEvent;
		e.preventDefault();
		const scale = e.scale ?? 1;
		const scaleDelta = scale / Math.max(lastGestureScale, 0.001);
		lastGestureScale = scale;
		pinchZoom = clampZoom(pinchZoom * scaleDelta);
		const point = getGesturePoint(e);
		scheduleZoomAtPoint(point.clientX, point.clientY, pinchZoom);
	};

	const handleGestureEnd = (event: Event) => {
		event.preventDefault();
		lastGestureScale = 1;
		// Apply any zoom queued by the final gesturechange immediately so the last
		// pinch frame isn't dropped when the gesture ends mid-frame.
		if (zoomRaf != null) {
			cancelAnimationFrame(zoomRaf);
			flushZoom();
		}
	};

	createEffect(() => {
		const element = canvasContainerRef();
		if (!element) return;
		const listenerOptions = { capture: true, passive: false };
		const cleanupOptions = { capture: true };

		element.addEventListener("wheel", handleWheel, listenerOptions);
		element.addEventListener(
			"gesturestart",
			handleGestureStart,
			listenerOptions,
		);
		element.addEventListener(
			"gesturechange",
			handleGestureChange,
			listenerOptions,
		);
		element.addEventListener("gestureend", handleGestureEnd, listenerOptions);

		onCleanup(() => {
			element.removeEventListener("wheel", handleWheel, cleanupOptions);
			element.removeEventListener(
				"gesturestart",
				handleGestureStart,
				cleanupOptions,
			);
			element.removeEventListener(
				"gesturechange",
				handleGestureChange,
				cleanupOptions,
			);
			element.removeEventListener(
				"gestureend",
				handleGestureEnd,
				cleanupOptions,
			);
		});
	});

	const startPanDrag = (clientX: number, clientY: number) => {
		setIsDragging(true);
		setDragStart({
			x: clientX,
			y: clientY,
			panX: pan().x,
			panY: pan().y,
		});
	};

	const handleMouseDown = (e: MouseEvent) => {
		if (e.button !== 0) return;
		e.preventDefault();
		startPanDrag(e.clientX, e.clientY);
	};

	const handleMiddleMouseDown = (e: MouseEvent) => {
		if (e.button !== 1) return;
		e.preventDefault();
		startPanDrag(e.clientX, e.clientY);
	};

	const dismissActivePopover = () => {
		if (activePopover()) {
			setActivePopover(null);
		}
	};

	const handleMouseMove = (e: MouseEvent) => {
		if (!isDragging()) return;
		const dx = e.clientX - dragStart().x;
		const dy = e.clientY - dragStart().y;
		setPan({
			x: dragStart().panX + dx,
			y: dragStart().panY + dy,
		});
	};

	const handleMouseUp = () => {
		setIsDragging(false);
	};

	createEffect(() => {
		if (isDragging()) {
			window.addEventListener("mousemove", handleMouseMove);
			window.addEventListener("mouseup", handleMouseUp);
		}
		onCleanup(() => {
			window.removeEventListener("mousemove", handleMouseMove);
			window.removeEventListener("mouseup", handleMouseUp);
		});
	});

	createEffect(() => {
		const frame = latestFrame();
		const canvas = canvasRef();
		if (!frame?.bitmap || !canvas) return;
		const ctx = canvas.getContext("2d");
		if (!ctx) return;
		if (canvas.width !== frame.width) canvas.width = frame.width;
		if (canvas.height !== frame.height) canvas.height = frame.height;
		ctx.clearRect(0, 0, canvas.width, canvas.height);
		try {
			ctx.drawImage(frame.bitmap, 0, 0);
			applyMaskAnnotations(ctx, annotations, imageRect());
			setCanvasHasContent(true);
		} catch (error) {
			ctx.clearRect(0, 0, canvas.width, canvas.height);
			setCanvasHasContent(false);
			console.error("Failed to draw screenshot", error);
		}
	});

	return (
		<div class="flex flex-col flex-1 overflow-hidden bg-gray-1 dark:bg-gray-2">
			{/* Preview Area */}
			<div
				ref={setCanvasContainerRef}
				class="flex-1 relative flex items-center justify-center overflow-hidden outline-hidden"
				style={gridStyle}
				onMouseDown={handleMiddleMouseDown}
			>
				<div class="absolute left-4 bottom-4 z-10 flex items-center gap-2 bg-gray-1 dark:bg-gray-3 rounded-lg shadow-xs p-1 border border-gray-4">
					<EditorButton
						tooltipText={localize("Zoom Out")}
						kbd={["meta", "-"]}
						onClick={zoomOut}
					>
						<IconCapZoomOut class="size-4" />
					</EditorButton>
					<Slider
						class="w-20"
						minValue={0.1}
						maxValue={3}
						step={0.1}
						value={[props.zoom]}
						onChange={([v]) => props.setZoom(v)}
						formatTooltip={(v) => `${Math.round(v * 100)}%`}
					/>
					<EditorButton
						tooltipText={localize("Zoom In")}
						kbd={["meta", "+"]}
						onClick={zoomIn}
					>
						<IconCapZoomIn class="size-4" />
					</EditorButton>
				</div>
				<Show
					when={!!latestFrame()}
					fallback={
						<div class="text-gray-11">{localize("Loading preview...")}</div>
					}
				>
					{(_) => {
						createEffect(
							on(focusAnnotationId, (annId) => {
								if (!annId) return;

								const ann = annotations.find((a) => a.id === annId);
								if (!ann) {
									setFocusAnnotationId(null);
									return;
								}

								const annCenterX = ann.x + ann.width / 2;
								const annCenterY = ann.y + ann.height / 2;

								const boundsData = bounds();
								const sizeData = size();
								const scale = fitScale() * props.zoom;

								const annScreenX =
									(annCenterX - boundsData.x) * scale -
									(sizeData.width * props.zoom) / 2;
								const annScreenY =
									(annCenterY - boundsData.y) * scale -
									(sizeData.height * props.zoom) / 2;

								setPan({ x: -annScreenX, y: -annScreenY });
								setFocusAnnotationId(null);
							}),
						);

						return (
							<div class="flex overflow-hidden absolute inset-0 justify-center items-center h-full">
								<div
									class="absolute inset-0 z-0"
									style={{
										cursor: isDragging() ? "grabbing" : "grab",
									}}
									onMouseDown={handleMouseDown}
								/>
								<div
									ref={viewportRef}
									style={{
										width: `${size().width}px`,
										height: `${size().height}px`,
										position: "relative",
										"z-index": 1,
										cursor: "default",
										overflow: "visible",
									}}
									class="block"
									onMouseDown={dismissActivePopover}
								>
									<div
										style={{
											position: "absolute",
											left: `${contentLeft()}px`,
											top: `${contentTop()}px`,
											width: `${scaledWidth()}px`,
											height: `${scaledHeight()}px`,
											"will-change": "transform",
											overflow: "hidden",
											"border-radius": "4px",
											"box-shadow": imageShadow(),
											visibility: canvasHasContent() ? "visible" : "hidden",
										}}
									>
										<canvas
											ref={setCanvasRef}
											style={{
												position: "absolute",
												left: "0px",
												top: "0px",
												width: `${scaledWidth()}px`,
												height: `${scaledHeight()}px`,
											}}
										/>
										<div
											style={{
												position: "absolute",
												left: "0px",
												top: "0px",
												width: `${scaledWidth()}px`,
												height: `${scaledHeight()}px`,
												"z-index": 12,
												cursor: isDragging() ? "grabbing" : "grab",
											}}
											onMouseDown={handleMouseDown}
										/>
										<Show when={supportsScreenshotOcr()}>
											<OcrSelectionOverlay
												bounds={bounds()}
												cssWidth={scaledWidth()}
												cssHeight={scaledHeight()}
												imageRect={imageRect()}
												originalImageSize={originalImageSize()}
												crop={project.background.crop}
											/>
										</Show>
										<AnnotationLayer
											bounds={bounds()}
											cssWidth={scaledWidth()}
											cssHeight={scaledHeight()}
											imageRect={imageRect()}
											isPanning={isDragging()}
											onBackgroundMouseDown={handleMouseDown}
										/>
									</div>
								</div>
							</div>
						);
					}}
				</Show>
			</div>
		</div>
	);
}
