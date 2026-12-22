import { For } from "solid-js";
import { t as localize } from "~/utils/i18n";

import type { MotionCurveOption } from "./motion-curves";

export type { MotionCurveOption } from "./motion-curves";
export { ZOOM_EASING_OPTIONS } from "./motion-curves";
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
