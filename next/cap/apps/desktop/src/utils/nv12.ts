import { readFrameIdentity } from "./frame-identity";

const NV12_VIDEO_MAGIC = 0x4e563132;
const NV12_FULL_MAGIC = 0x4e563146;
const NV12_METADATA_SIZE = 28;

export function readNv12Metadata(
	buffer: ArrayBufferLike,
	offset = 0,
	length = buffer.byteLength - offset,
) {
	if (length < NV12_METADATA_SIZE) return undefined;
	const meta = new DataView(
		buffer,
		offset + length - NV12_METADATA_SIZE,
		NV12_METADATA_SIZE,
	);
	const magic = meta.getUint32(24, true);
	if (magic !== NV12_VIDEO_MAGIC && magic !== NV12_FULL_MAGIC) return undefined;
	const yStride = meta.getUint32(0, true);
	const height = meta.getUint32(4, true);
	const width = meta.getUint32(8, true);

	const ySize = yStride * height;
	const uvSize = yStride * Math.floor(height / 2);
	const totalSize = ySize + uvSize;
	if (
		yStride === 0 ||
		height === 0 ||
		width === 0 ||
		length - NV12_METADATA_SIZE < totalSize
	) {
		return null;
	}

	return {
		format: "nv12" as const,
		ySize,
		uvSize,
		totalSize,
		yStride,
		height,
		width,
		fullRange: magic === NV12_FULL_MAGIC,
		...readFrameIdentity(meta),
	};
}

export function writeNv12Rgba(
	rgba: Uint8ClampedArray,
	nv12Data: Uint8ClampedArray,
	width: number,
	height: number,
	yStride: number,
	fullRange: boolean,
) {
	const rgbaSize = width * height * 4;
	const ySize = yStride * height;
	const yPlane = nv12Data;
	const uvPlane = nv12Data.subarray(ySize);
	const uvStride = yStride;

	for (let row = 0; row < height; row++) {
		const yRowOffset = row * yStride;
		const uvRowOffset = (row >> 1) * uvStride;
		const rgbaRowOffset = row * width * 4;

		for (let col = 0; col < width; col += 2) {
			const uvCol = (col >> 1) * 2;
			const u = uvPlane[uvRowOffset + uvCol] - 128;
			const v = uvPlane[uvRowOffset + uvCol + 1] - 128;
			const d = u;
			const e = v;

			const y0 = yPlane[yRowOffset + col];
			let r: number;
			let g: number;
			let b: number;
			if (fullRange) {
				r = y0 + ((359 * e + 128) >> 8);
				g = y0 - ((88 * d + 183 * e + 128) >> 8);
				b = y0 + ((454 * d + 128) >> 8);
			} else {
				const c0 = 298 * (y0 - 16);
				r = (c0 + 409 * e + 128) >> 8;
				g = (c0 - 100 * d - 208 * e + 128) >> 8;
				b = (c0 + 516 * d + 128) >> 8;
			}

			r = r < 0 ? 0 : r > 255 ? 255 : r;
			g = g < 0 ? 0 : g > 255 ? 255 : g;
			b = b < 0 ? 0 : b > 255 ? 255 : b;

			const rgbaOffset = rgbaRowOffset + col * 4;
			rgba[rgbaOffset] = r;
			rgba[rgbaOffset + 1] = g;
			rgba[rgbaOffset + 2] = b;
			rgba[rgbaOffset + 3] = 255;

			const nextCol = col + 1;
			if (nextCol < width) {
				const y1 = yPlane[yRowOffset + nextCol];
				let nextR: number;
				let nextG: number;
				let nextB: number;
				if (fullRange) {
					nextR = y1 + ((359 * e + 128) >> 8);
					nextG = y1 - ((88 * d + 183 * e + 128) >> 8);
					nextB = y1 + ((454 * d + 128) >> 8);
				} else {
					const c1 = 298 * (y1 - 16);
					nextR = (c1 + 409 * e + 128) >> 8;
					nextG = (c1 - 100 * d - 208 * e + 128) >> 8;
					nextB = (c1 + 516 * d + 128) >> 8;
				}

				nextR = nextR < 0 ? 0 : nextR > 255 ? 255 : nextR;
				nextG = nextG < 0 ? 0 : nextG > 255 ? 255 : nextG;
				nextB = nextB < 0 ? 0 : nextB > 255 ? 255 : nextB;

				const nextRgbaOffset = rgbaOffset + 4;
				rgba[nextRgbaOffset] = nextR;
				rgba[nextRgbaOffset + 1] = nextG;
				rgba[nextRgbaOffset + 2] = nextB;
				rgba[nextRgbaOffset + 3] = 255;
			}
		}
	}

	return rgba.subarray(0, rgbaSize);
}
