import { describe, expect, it } from "vitest";
import { maskBounds, mosaic, smoothBlur } from "./masks";

function pattern(width: number, height: number) {
	const data = new Uint8ClampedArray(width * height * 4);
	for (let i = 0; i < data.length; i += 4) {
		const v = (i / 4) % width;
		data.set([v * 4, v * 2, 255 - v * 4, 120], i);
	}
	return data;
}

describe("screenshot privacy regions", () => {
	it("rounds fractional reverse drags outward and clips to the card and bitmap", () => {
		const card = { x: 2, y: 4, width: 50, height: 30 };
		expect(
			maskBounds({ x: 26.1, y: 39, width: -30, height: -22.7 }, card, 22, 40),
		).toEqual({ x: 2, y: 16, width: 20, height: 18 });
		expect(
			maskBounds({ x: 56, y: 1, width: 6, height: 10 }, card, 80, 80),
		).toBeNull();
	});
	it("uses the saved region ID to reproduce the same irregular opaque blocks", () => {
		const render = (id: string) => {
			const pixels = pattern(64, 32);
			mosaic(pixels, 64, 32, 12, id);
			return pixels;
		};
		const result = render("one");
		expect(result).toEqual(render("one"));
		expect(result).not.toEqual(render("two"));
		expect(result[0]).toBe(result[4]);
		expect(result[0]).toBeGreaterThan(4);
		expect(result.every((a, i) => i % 4 !== 3 || a === 255)).toBe(true);
	});
	it("blurs along both axes without leaving hard tile edges", () => {
		const pixels = new Uint8ClampedArray(21 * 21 * 4);
		for (let i = 0; i < 21 * 21; i++)
			pixels[i * 4] = i % 21 < 10 && i < 210 ? 255 : 0;
		smoothBlur(pixels, 21, 21, 3);
		const v = (x: number, y: number) => pixels[(y * 21 + x) * 4];
		expect(v(9, 9)).toBeGreaterThan(v(10, 9));
		expect(v(10, 9)).toEqual(v(9, 10));
		expect(v(9, 10)).toBeGreaterThan(v(9, 11));
		expect(pixels[3]).toBe(255);
	});
	it("handles narrow selections even at maximum intensity", () => {
		const pixels = pattern(1, 3);
		smoothBlur(pixels, 1, 3, 50);
		expect([...pixels]).toEqual([
			0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255,
		]);
	});
});
