import type { ZoomEasing } from "~/utils/tauri";
export type MotionCurveOption<T extends string = string> = {
	id: T;
	label: string;
	/** SVG path inside a 48x34 plot area (x: 6..42, y: 28..6). */
	svgPath: string;
	isNone?: boolean;
};

export const ZOOM_EASING_OPTIONS: ReadonlyArray<MotionCurveOption<ZoomEasing>> =
	[
		{
			id: "default",
			label: "默认弹簧",
			svgPath: "M 6 28 C 14 28, 18 5, 29 5 C 34 5, 37 7, 42 6",
		},
		{
			id: "none",
			label: "无",
			svgPath: "",
			isNone: true,
		},
		{
			id: "easeIn",
			label: "缓入",
			svgPath: "M 6 28 C 16 28, 28 20, 42 6",
		},
		{
			id: "quadIn",
			label: "二次方缓入",
			svgPath: "M 6 28 C 20 28, 30 22, 42 6",
		},
		{
			id: "cubicIn",
			label: "三次方缓入",
			svgPath: "M 6 28 C 26 28, 34 26, 42 6",
		},
		{
			id: "easeOut",
			label: "缓出",
			svgPath: "M 6 28 C 18 14, 30 6, 42 6",
		},
		{
			id: "quadOut",
			label: "二次方缓出",
			svgPath: "M 6 28 C 16 12, 28 6, 42 6",
		},
		{
			id: "cubicOut",
			label: "三次方缓出",
			svgPath: "M 6 28 C 12 8, 22 6, 42 6",
		},
		{
			id: "easeInOut",
			label: "缓动",
			svgPath: "M 6 28 C 18 28, 28 6, 42 6",
		},
		{
			id: "quadInOut",
			label: "二次方缓动",
			svgPath: "M 6 28 C 22 28, 26 6, 42 6",
		},
		{
			id: "cubicInOut",
			label: "三次方缓动",
			svgPath: "M 6 28 C 27 28, 21 6, 42 6",
		},
		{
			id: "backOut",
			label: "回弹离开",
			svgPath: "M 6 28 C 11 4, 24 2, 42 6",
		},
		{
			id: "linear",
			label: "线性",
			svgPath: "M 6 28 L 42 6",
		},
	];

export function cameraCurveOption(id: string): MotionCurveOption {
	const key =
		id === "natural" ? "default" : id === "smooth" ? "cubicInOut" : id;
	const option = ZOOM_EASING_OPTIONS.find((item) => item.id === key);
	if (!option) throw new Error(`Missing curve preview for ${id}`);
	return { ...option, id };
}
