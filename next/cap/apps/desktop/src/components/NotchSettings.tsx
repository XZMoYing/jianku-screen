import { Collapsible as KCollapsible } from "@kobalte/core/collapsible";
import { For } from "solid-js";
import { Field, Slider } from "~/routes/editor/ui";
import { t as localize } from "~/utils/i18n";
import type { DisplayNotch, NotchConfiguration } from "~/utils/tauri";
import { Toggle } from "./Toggle";

// Null placement means "use the recording's own measurements", so untouched
// sliders must stay null rather than being written out at their displayed value.
const UNPLACED_NOTCH = {
	enabled: false,
	x: null,
	width: null,
	height: null,
} satisfies NotchConfiguration;

export function NotchSettings(props: {
	notch?: NotchConfiguration | null;
	base: DisplayNotch;
	onChange: (next: NotchConfiguration) => void;
}) {
	const notchXMax = () => {
		const width = props.notch?.width ?? props.base.width;
		return 1 - Math.min(Math.max(width, 0), 1);
	};

	return (
		<>
			<Field inline name={localize("MacBook notch")}>
				<Toggle
					checked={props.notch?.enabled ?? false}
					onChange={(enabled) =>
						props.onChange({
							...(props.notch ?? UNPLACED_NOTCH),
							enabled,
						})
					}
				/>
			</Field>
			<KCollapsible open={props.notch?.enabled ?? false}>
				<KCollapsible.Content class="jk-disclosure-content overflow-hidden opacity-0 transition-opacity animate-collapsible-up data-expanded:animate-collapsible-down data-expanded:opacity-100">
					<div class="flex flex-col gap-2 pb-4">
						<p class="text-[11px] text-ed-text-3">
							{localize(
								"Draws a MacBook notch over the recording. Recordings made on a Mac with a notch use their own measurements; otherwise start from the size below and adjust to match.",
							)}
						</p>
						<For
							each={
								[
									{ key: "width", name: "Notch Width", max: 0.4 },
									{ key: "height", name: "Notch Height", max: 0.15 },
									{ key: "x", name: "Notch Position", max: 1 },
								] as const
							}
						>
							{(field) => {
								const notchValue = () =>
									field.key === "x"
										? Math.min(props.notch?.x ?? props.base.x, notchXMax())
										: (props.notch?.[field.key] ?? props.base[field.key]);

								return (
									<Field
										inline
										name={field.name}
										value={`${(notchValue() * 100).toFixed(1)}%`}
									>
										<Slider
											value={[notchValue()]}
											onChange={(v) => {
												const base = props.base;
												const prev = props.notch ?? UNPLACED_NOTCH;
												const next: NotchConfiguration = {
													...prev,
													enabled: true,
												};
												if (field.key === "x") {
													next.x = Math.min(v[0], notchXMax());
												} else {
													next[field.key] = v[0];
												}

												if (field.key === "width") {
													// Resize about the centre rather than dragging the
													// left edge along with the width.
													const centre =
														(prev.x ?? base.x) + (prev.width ?? base.width) / 2;
													next.x = Math.min(
														Math.max(centre - v[0] / 2, 0),
														1 - v[0],
													);
												}

												props.onChange(next);
											}}
											minValue={0}
											maxValue={field.key === "x" ? notchXMax() : field.max}
											step={0.001}
											formatTooltip={(value) => `${(value * 100).toFixed(1)}%`}
										/>
									</Field>
								);
							}}
						</For>
					</div>
				</KCollapsible.Content>
			</KCollapsible>
		</>
	);
}
