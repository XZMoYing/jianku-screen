import { expect, it } from "vitest";
import { readNv12Metadata, writeNv12Rgba } from "./nv12";

it.each([true, false])(
	"reads offset views and skips row padding, full range %s",
	(full) => {
		const bytes = new Uint8Array(52).subarray(3, 43);
		bytes.set([
			full ? 0 : 16,
			full ? 255 : 235,
			0,
			0,
			full ? 255 : 235,
			full ? 0 : 16,
			0,
			0,
			128,
			128,
			0,
			0,
		]);
		const view = new DataView(bytes.buffer, bytes.byteOffset + 12);
		for (const [index, value] of [
			4,
			2,
			2,
			9,
			42,
			0,
			full ? 0x4e563146 : 0x4e563132,
		].entries())
			view.setUint32(index * 4, value, true);
		expect(readNv12Metadata(bytes.buffer, 3, 40)).toMatchObject({
			width: 2,
			yStride: 4,
			height: 2,
			totalSize: 12,
			fullRange: full,
			frameNumber: 9,
			targetTimeNs: 42n,
		});
		expect(readNv12Metadata(bytes.buffer, 4, 39)).toBeNull();
		const rgba = writeNv12Rgba(
			new Uint8ClampedArray(32),
			new Uint8ClampedArray(bytes.buffer, 3, 12),
			2,
			2,
			4,
			full,
		);
		expect([...rgba]).toEqual([
			0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 255,
		]);
	},
);
it("leaves unrelated frame formats to the RGBA reader", () => {
	expect(readNv12Metadata(new ArrayBuffer(40))).toBeUndefined();
});
