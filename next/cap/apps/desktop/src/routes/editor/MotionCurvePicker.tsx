import { For } from "solid-js";
import { t as localize } from "~/utils/i18n";

export type MotionCurveOption<T extends string = string> = {
	id: T;
	label: string;
	/** SVG path inside a 48x34 plot area (x: 6..42, y: 28..6). */
	svgPath: string;
	isNone?: boolean;
};

export const ZOOM_EASING_OPTIONS: ReadonlyArray<
	MotionCurveOption<
		| "default"
		| "none"
		| "easeIn"
		| "quadIn"
		| "cubicIn"
		| "easeOut"
		| "quadOut"
		| "cubicOut"
		| "easeInOut"
		| "quadInOut"
		| "cubicInOut"
		| "backOut"
		| "linear"
	>
> = [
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

export function MotionCurvePicker<T extends string>(props: {
	value: T | null;
	options: ReadonlyArray<MotionCurveOption<T>>;
	disabled?: boolean;
	onChange: (value: T) => void;
}) {
	return (
		<div
			class="jk-curve-grid"
			role="radiogroup"
			aria-label={localize("动画曲线")}
		>
			<For each={props.options}>
				{(opt) => {
					const selected = () => props.value === opt.id;
					return (
						<button
							type="button"
							role="radio"
							aria-checked={selected()}
							disabled={props.disabled}
							class="jk-curve-card outline-hidden"
							onClick={() => props.onChange(opt.id)}
						>
							<span class="jk-curve-preview" aria-hidden="true">
								<svg viewBox="0 0 48 34" class="w-full h-full">
									<line x1="4" y1="11" x2="44" y2="11" class="jk-curve-guide" />
									<line x1="4" y1="17" x2="44" y2="17" class="jk-curve-guide" />
									<line x1="4" y1="23" x2="44" y2="23" class="jk-curve-guide" />
									{opt.isNone ? (
										<g class="jk-curve-stroke">
											<circle cx="24" cy="17" r="7.5" fill="none" />
											<line x1="18.8" y1="11.8" x2="29.2" y2="22.2" />
										</g>
									) : (
										<path
											d={opt.svgPath}
											fill="none"
											class="jk-curve-stroke"
											stroke-linecap="round"
											stroke-linejoin="round"
										/>
									)}
								</svg>
							</span>
							<span class="jk-curve-label">{localize(opt.label)}</span>
						</button>
					);
				}}
			</For>
		</div>
	);
}
