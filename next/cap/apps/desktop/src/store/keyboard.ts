export type KeycapPresetId =
	| "sapphire-glass"
	| "pbt-mech"
	| "mac-scissor"
	| "leica-alu"
	| "cream-sa"
	| "smoked-rgb";

export type KeycapSpringCurve = "crisp" | "balanced" | "bouncy";

export type KeyboardSettings = {
	enabled: boolean;
	font: string;
	size: number;
	color: string;
	backgroundColor: string;
	backgroundOpacity: number;
	position: string;
	fontWeight: number;
	fadeDuration: number;
	lingerDuration: number;
	groupingThresholdMs: number;
	showModifiers: boolean;
	showSpecialKeys: boolean;
	uppercase: boolean;
	preset: KeycapPresetId;
	springCurve: KeycapSpringCurve;
	maxWidth: number;
};

export const defaultKeyboardSettings: KeyboardSettings = {
	enabled: false,
	font: "System Sans-Serif",
	size: 45,
	color: "#14171F",
	backgroundColor: "#000000",
	backgroundOpacity: 95,
	position: "bottom-center",
	fontWeight: 600,
	fadeDuration: 0.15,
	lingerDuration: 3.0,
	groupingThresholdMs: 500,
	showModifiers: true,
	showSpecialKeys: true,
	uppercase: true,
	preset: "sapphire-glass",
	springCurve: "bouncy",
	maxWidth: 600,
};
