import type { Cursors, CursorType } from "~/utils/tauri";

export type CursorFamily = "macos" | "tahoe" | "windows";
export type CursorStyle =
	| CursorFamily
	| "auto"
	| "circle"
	| "shouzhuo"
	| "fluidSkydive"
	| "fluidClassic"
	| "fluidOsu"
	| "fluidDot";

export function selectedCursorStyle(type: CursorType): CursorStyle {
	return type === "pointer" ? "auto" : type;
}

export function cursorStyleOrder(platform: string): CursorStyle[] {
	return platform === "windows"
		? ["auto", "windows", "macos", "tahoe", "circle"]
		: ["auto", "macos", "tahoe", "windows", "circle"];
}

export const EXTRA_CURSOR_STYLES: ReadonlyArray<CursorStyle> = [
	"shouzhuo",
	"fluidSkydive",
	"fluidClassic",
	"fluidOsu",
	"fluidDot",
];

export function cursorStyleDescription(style: CursorStyle): string {
	switch (style) {
		case "auto":
			return "保留录制时的原始光标形态与外观。";
		case "macos":
			return "经典 macOS 光标外观，自定义光标保留录制形态。";
		case "tahoe":
			return "macOS Tahoe 光标外观，自定义光标保留录制形态。";
		case "windows":
			return "Windows 光标外观，自定义光标保留录制形态。";
		case "circle":
			return "将所有光标形态替换为简洁圆形。";
		case "shouzhuo":
			return "守拙灵动箭头与抓手，拖拽时自动切换手掌并支持主题色。";
		case "fluidSkydive":
			return "流体圆角箭头，高速移动时平滑融进拖尾，支持 11 种形态过渡。";
		case "fluidClassic":
			return "流体经典带柄箭头，保留锐利指向与液态形变。";
		case "fluidOsu":
			return "osu! 风格圆环准星与中心光点。";
		case "fluidDot":
			return "极简悬浮光点指针，适合演示与轻量化画面。";
	}
}

function cursorFamilyFromShape(
	shape: string | null | undefined,
): CursorFamily | undefined {
	if (!shape) return undefined;
	const [namespace, name] = shape.split("|");
	if (namespace === "Windows") return "windows";
	if (namespace === "MacOS")
		return name?.startsWith("Tahoe") ? "tahoe" : "macos";
	return undefined;
}

export function recordedCursorFamily(
	meta: { type: "single" } | { type: "multiple"; cursors?: Cursors | null },
): CursorFamily | undefined {
	if (meta.type !== "multiple") return undefined;
	for (const cursor of Object.values(meta.cursors ?? {})) {
		if (typeof cursor === "string") continue;
		const family = cursorFamilyFromShape(cursor.shape);
		if (family) return family;
	}
	return undefined;
}
