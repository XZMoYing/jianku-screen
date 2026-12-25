import { isProjectPath } from "~/utils/project-files";
import { commands } from "~/utils/tauri";
import { getBaseSize, SCREEN_MAX_PADDING } from "./layout";
import { canvasToBlob, renderScreenshotExportCanvas } from "./screenshotExport";

export async function copyScreenshot(path: string) {
	const parent = path.replace(/[\\/][^\\/]+$/, "");
	if (!isProjectPath(parent) && !isProjectPath(path))
		return commands.copyScreenshotToClipboard(path);
	const { config, imageBytes, imageWidth, imageHeight } =
		await commands.renderScreenshotProjectForExport(path);
	const { crop, padding } = config.background;
	const base = getBaseSize(
		crop?.size.x ?? imageWidth,
		crop?.size.y ?? imageHeight,
		(padding / 100) * SCREEN_MAX_PADDING,
		config.aspectRatio,
	);
	const bitmap = await createImageBitmap(
		new Blob([new Uint8Array(imageBytes)], { type: "image/png" }),
	);
	try {
		const result = renderScreenshotExportCanvas({
			renderedBitmap: bitmap,
			imageSize: { width: imageWidth, height: imageHeight },
			project: config,
			annotations: config.annotations ?? [],
			frame: { width: (base.width + 3) & ~3, height: base.height },
		});
		const blob = await canvasToBlob(result, "image/png");
		await commands.copyImageToClipboard(
			Array.from(new Uint8Array(await blob.arrayBuffer())),
		);
	} finally {
		bitmap.close();
	}
}
