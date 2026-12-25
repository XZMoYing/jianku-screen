import type { Annotation } from "~/utils/tauri";

type Rect = { x: number; y: number; width: number; height: number };

export function maskBounds(
	mask: Rect,
	image: Rect,
	width: number,
	height: number,
) {
	const x = Math.max(
		0,
		Math.floor(Math.max(image.x, Math.min(mask.x, mask.x + mask.width))),
	);
	const y = Math.max(
		0,
		Math.floor(Math.max(image.y, Math.min(mask.y, mask.y + mask.height))),
	);
	const right = Math.min(
		width,
		Math.ceil(
			Math.min(image.x + image.width, Math.max(mask.x, mask.x + mask.width)),
		),
	);
	const bottom = Math.min(
		height,
		Math.ceil(
			Math.min(image.y + image.height, Math.max(mask.y, mask.y + mask.height)),
		),
	);
	if (!(right > x && bottom > y) || !mask.width || !mask.height) return null;
	return { x, y, width: right - x, height: bottom - y };
}

export function mosaic(
	data: Uint8ClampedArray,
	width: number,
	height: number,
	size: number,
	id: string,
) {
	let state = 2166136261;
	for (const char of id)
		state = Math.imul(state ^ char.charCodeAt(0), 16777619);
	const random = () => {
		state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
		return state / 4294967296;
	};
	const edge = (start: number, limit: number) => {
		const next =
			start + Math.max(3, Math.round(size * (0.75 + random() * 0.5)));
		return limit - next < size / 2 ? limit : next;
	};
	for (let y = 0; y < height; ) {
		const bottom = edge(y, height);
		for (let x = 0; x < width; ) {
			const right = edge(x, width);
			let r = 0,
				g = 0,
				b = 0;
			for (let row = y; row < bottom; row++) {
				for (
					let i = (row * width + x) * 4;
					i < (row * width + right) * 4;
					i += 4
				) {
					r += data[i];
					g += data[i + 1];
					b += data[i + 2];
				}
			}
			const count = (bottom - y) * (right - x);
			const noise = (random() - 0.5) * 12;
			r = r / count + noise;
			g = g / count + noise;
			b = b / count + noise;
			for (let row = y; row < bottom; row++) {
				for (
					let i = (row * width + x) * 4;
					i < (row * width + right) * 4;
					i += 4
				) {
					data[i] = r;
					data[i + 1] = g;
					data[i + 2] = b;
					data[i + 3] = 255;
				}
			}
			x = right;
		}
		y = bottom;
	}
}

export function smoothBlur(
	data: Uint8ClampedArray,
	width: number,
	height: number,
	radius: number,
) {
	const temp = new Uint8ClampedArray(data.length);
	const pass = (
		src: Uint8ClampedArray,
		dst: Uint8ClampedArray,
		lines: number,
		length: number,
		stride: number,
		step: number,
	) => {
		for (let line = 0; line < lines; line++) {
			const start = line * stride;
			let r = 0,
				g = 0,
				b = 0;
			for (let i = -radius; i < length; i++) {
				if (i + radius < length) {
					const p = start + (i + radius) * step;
					r += src[p];
					g += src[p + 1];
					b += src[p + 2];
				}
				if (i < 0) continue;
				if (i > radius) {
					const p = start + (i - radius - 1) * step;
					r -= src[p];
					g -= src[p + 1];
					b -= src[p + 2];
				}
				const count =
					Math.min(length - 1, i + radius) - Math.max(0, i - radius) + 1;
				const p = start + i * step;
				dst[p] = r / count;
				dst[p + 1] = g / count;
				dst[p + 2] = b / count;
				dst[p + 3] = 255;
			}
		}
	};
	for (let i = 0; i < 3; i++) {
		pass(data, temp, height, width, width * 4, 4);
		pass(temp, data, width, height, 4, width * 4);
	}
}

export function applyMaskAnnotations(
	ctx: CanvasRenderingContext2D,
	annotations: Annotation[],
	image: Rect,
) {
	const source = ctx.canvas;
	for (const mask of annotations) {
		if (mask.type !== "mask") continue;
		const bounds = maskBounds(mask, image, source.width, source.height);
		if (!bounds) continue;
		const { x, y, width, height } = bounds;
		const pixels = ctx.getImageData(x, y, width, height);
		const size = Math.max(4, Math.min(256, Math.round(mask.maskLevel || 16)));
		if (mask.maskType === "pixelate")
			mosaic(pixels.data, width, height, size, mask.id);
		else smoothBlur(pixels.data, width, height, Math.ceil(size * 0.65));
		ctx.putImageData(pixels, x, y);
	}
}
