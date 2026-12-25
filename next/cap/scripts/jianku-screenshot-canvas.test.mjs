import assert from "node:assert/strict";
import { test } from "node:test";
import { build } from "esbuild";
import { chromium } from "playwright";

test("screenshot masks match flattened PNG exports on consecutive frames", async () => {
	const bundle = await build({
		stdin: {
			contents: 'export * from "./masks";export * from "./screenshotExport";',
			resolveDir: `${process.cwd()}/apps/desktop/src/routes/screenshot-editor`,
		},
		bundle: true,
		globalName: "screenshot",
		format: "iife",
		write: false,
		alias: { "~": `${process.cwd()}/apps/desktop/src` },
	});
	const browser = await chromium.launch({
		headless: true,
		executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH,
	});
	try {
		const page = await browser.newPage();
		await page.addScriptTag({ content: bundle.outputFiles[0].text });
		const count = await page.evaluate(async () => {
			const canvas = document.createElement("canvas");
			canvas.width = 480;
			canvas.height = 240;
			const ctx = canvas.getContext("2d");
			const project = {
				background: {
					source: { type: "color", alpha: 255 },
					padding: 0,
					crop: null,
					inset: 0,
				},
				aspectRatio: null,
			};
			const size = { width: 480, height: 240 };
			for (let frame = 0; frame < 24; frame++) {
				ctx.fillStyle = "white";
				ctx.fillRect(0, 0, 480, 240);
				ctx.fillStyle = "black";
				ctx.font = "32px monospace";
				ctx.fillText("12345678  ABCDEFGH", 40 + frame, 118);
				const source = ctx.getImageData(0, 0, 480, 240).data;
				const bitmap = await createImageBitmap(canvas);
				const annotations = [
					{
						id: "a",
						type: "mask",
						maskType: "pixelate",
						maskLevel: 18,
						x: 25 + frame,
						y: 70,
						width: 180,
						height: 70,
					},
					{
						id: "b",
						type: "mask",
						maskType: "blur",
						maskLevel: 14,
						x: 430 + frame,
						y: 140,
						width: -230,
						height: -70,
					},
				];
				window.screenshot.applyMaskAnnotations(ctx, annotations, {
					x: 0,
					y: 0,
					...size,
				});
				const expected = ctx.getImageData(0, 0, 480, 240).data;
				const exported = window.screenshot.renderScreenshotExportCanvas({
					renderedBitmap: bitmap,
					project,
					annotations,
					frame: size,
					imageSize: size,
				});
				const png = await window.screenshot.canvasToBlob(exported, "image/png");
				const decoded = await createImageBitmap(png);
				ctx.drawImage(decoded, 0, 0);
				const actual = ctx.getImageData(0, 0, 480, 240).data;
				const changed = [0, 0];
				for (let i = 0; i < actual.length; i += 4) {
					if (actual[i] !== expected[i])
						throw new Error(`Preview mismatch at frame ${frame}`);
					if (actual[i] === source[i]) continue;
					const x = ((i / 4) % 480) - frame,
						y = Math.floor(i / 1920);
					if (y < 70 || y >= 140 || x < 25 || x >= 430)
						throw new Error("Changed a pixel outside mask");
					changed[Number(x >= 205)]++;
				}
				if (changed.some((n) => n < 500)) throw new Error("Missing redaction");
				bitmap.close();
				decoded.close();
			}
			return 24;
		});
		assert.equal(count, 24);
	} finally {
		await browser.close();
	}
});
