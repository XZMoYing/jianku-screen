import { Collapsible as KCollapsible } from "@kobalte/core/collapsible";
import { RadioGroup as KRadioGroup } from "@kobalte/core/radio-group";
import { type as ostype } from "@tauri-apps/plugin-os";
import { For, Show } from "solid-js";
import { Toggle } from "~/components/Toggle";
import Tooltip from "~/components/Tooltip";
import { t as localize } from "~/utils/i18n";
import type { CursorRippleConfig, CursorType } from "~/utils/tauri";
import macArrow from "../../../../../crates/cursor-info/assets/mac/arrow.svg?raw";
import tahoeArrow from "../../../../../crates/cursor-info/assets/mac/tahoe/default.svg?raw";
import shouzhuoArrow from "../../../../../crates/cursor-info/assets/shouzhuo/cursor-arrow-shouzhuo-blue.svg?raw";
import windowsArrow from "../../../../../crates/cursor-info/assets/windows/arrow.svg?raw";
import { RgbInput } from "./color-utils";
import {
	type CursorFamily,
	type CursorStyle,
	cursorStyleDescription,
	cursorStyleOrder,
	EXTRA_CURSOR_STYLES,
	selectedCursorStyle,
} from "./cursor-style";
import { Field, Section, Slider } from "./ui";

export type { CursorFamily } from "./cursor-style";

const CURSOR_FAMILIES = {
	macos: { label: "macOS", arrow: macArrow },
	tahoe: { label: "macOS Tahoe", arrow: tahoeArrow },
	windows: { label: "Windows", arrow: windowsArrow },
} satisfies Record<CursorFamily, { label: string; arrow: string }>;

const EXTRA_LABELS: Record<string, string> = {
	shouzhuo: "守拙",
	fluidSkydive: "圆角流体",
	fluidClassic: "经典流体",
	fluidOsu: "圆环准星",
	fluidDot: "悬浮光点",
};

export const DEFAULT_CURSOR_RIPPLE: CursorRippleConfig = {
	enabled: false,
	color: [71, 133, 255],
	strength: 0.7,
	size: 1,
	duration: 0.6,
};

export function isExplicitCursorFamily(type: CursorType): type is CursorFamily {
	return type === "macos" || type === "tahoe" || type === "windows";
}

function hostCursorFamily(): CursorFamily {
	return ostype() === "windows" ? "windows" : "macos";
}

function CursorArrow(props: { svg: string }) {
	return (
		<div class="h-[34px] [&>svg]:h-full [&>svg]:w-auto" innerHTML={props.svg} />
	);
}

function CircleCursor() {
	return (
		<div class="size-7 rounded-full bg-white/15 shadow-[0_0_0_1px_rgba(0,0,0,0.38),inset_0_0_0_1px_rgba(255,255,255,0.42),0_0_5px_rgba(0,0,0,0.16)]" />
	);
}

function ExtraCursorGlyph(props: { style: CursorStyle }) {
	if (props.style === "shouzhuo") {
		return <CursorArrow svg={shouzhuoArrow} />;
	}
	if (props.style === "fluidSkydive") {
		return (
			<svg viewBox="0 0 36 36" class="size-7">
				<path
					d="M8 6 L28 19 L18 22 L13 30 Z"
					fill="currentColor"
					class="text-ed-text-1"
					stroke="currentColor"
					stroke-width="2"
					stroke-linejoin="round"
				/>
			</svg>
		);
	}
	if (props.style === "fluidClassic") {
		return (
			<svg viewBox="0 0 36 36" class="size-7">
				<path
					d="M9 5 L27 20 L18 21 L22 30 L17 32 L13 23 L9 27 Z"
					fill="currentColor"
					class="text-ed-text-1"
				/>
			</svg>
		);
	}
	if (props.style === "fluidOsu") {
		return (
			<div class="flex items-center justify-center rounded-full size-7 border-2 border-ed-accent">
				<span class="rounded-full size-2 bg-ed-accent" />
			</div>
		);
	}
	return <span class="rounded-full size-4 bg-ed-accent shadow-sm" />;
}

function CursorStyleCard(props: {
	style: CursorStyle;
	recorded: CursorFamily | undefined;
	recordedImage?: string;
}) {
	const label = () => {
		if (props.style === "auto") return "Default";
		if (props.style === "circle") return "Circle";
		if (props.style in EXTRA_LABELS) return EXTRA_LABELS[props.style];
		return CURSOR_FAMILIES[props.style as CursorFamily].label;
	};

	const isSystemFamily = (s: CursorStyle): s is CursorFamily =>
		s === "macos" || s === "tahoe" || s === "windows";

	const tile = () => (
		<div
			classList={{ "gap-3": props.style === "auto" }}
			class="flex justify-center items-center w-full h-[54px] rounded-[10px] transition-shadow bg-ed-card-2 ring-1 ring-ed-line group-hover:ring-ed-line-strong group-data-checked:ring-2 group-data-checked:ring-ed-accent group-data-checked:ring-offset-2 group-data-checked:ring-offset-ed-card group-has-[input:focus-visible]:ring-2 group-has-[input:focus-visible]:ring-ed-accent"
		>
			<Show
				when={props.style === "auto" || isSystemFamily(props.style)}
				fallback={
					<Show
						when={props.style === "circle"}
						fallback={<ExtraCursorGlyph style={props.style} />}
					>
						<CircleCursor />
					</Show>
				}
			>
				<Show
					when={props.style === "auto" && props.recordedImage}
					fallback={
						<CursorArrow
							svg={
								CURSOR_FAMILIES[
									props.style === "auto"
										? (props.recorded ?? hostCursorFamily())
										: (props.style as CursorFamily)
								].arrow
							}
						/>
					}
				>
					{(src) => <img alt="" src={src()} class="size-9 object-contain" />}
				</Show>
			</Show>
			<Show when={props.style === "auto"}>
				<span class="text-xs font-medium text-ed-text-1">
					{localize("Default")}
				</span>
				<span class="text-[11px] text-ed-text-2">
					{localize(props.recordedImage ? "截图时的光标" : "Recorded cursors")}
				</span>
			</Show>
		</div>
	);

	return (
		<KRadioGroup.Item
			value={props.style}
			class="group min-w-0"
			classList={{ "col-span-4": props.style === "auto" }}
		>
			<KRadioGroup.ItemInput class="sr-only" />
			<KRadioGroup.ItemLabel class="flex cursor-pointer flex-col items-center gap-1.5">
				<Tooltip
					content={localize(
						props.recordedImage && props.style === "auto"
							? "截图时的光标"
							: cursorStyleDescription(props.style),
					)}
					childClass="w-full"
				>
					{tile()}
				</Tooltip>
				<span
					classList={{ hidden: props.style === "auto" }}
					class="max-w-full text-[10.5px] font-medium leading-none truncate transition-colors text-ed-text-2 group-hover:text-ed-text-1 group-data-checked:text-ed-text-1"
				>
					{localize(label())}
				</span>
			</KRadioGroup.ItemLabel>
		</KRadioGroup.Item>
	);
}

export function CursorStyleOptions(props: {
	value: CursorType;
	onChange: (value: CursorType) => void;
	recorded?: CursorFamily;
	recordedImage?: string;
}) {
	return (
		<Section name={localize("Cursor style")}>
			<KRadioGroup
				class="flex flex-col gap-2.5"
				value={selectedCursorStyle(props.value)}
				onChange={(value) => props.onChange(value as CursorType)}
			>
				<div class="grid grid-cols-4 gap-2">
					<For each={cursorStyleOrder(ostype())}>
						{(style) => (
							<CursorStyleCard
								style={style}
								recorded={props.recorded}
								recordedImage={props.recordedImage}
							/>
						)}
					</For>
				</div>
				<div class="flex flex-col gap-1.5 pt-1 border-t border-ed-line">
					<span class="text-[10.5px] text-ed-text-3">
						{localize("守拙与流体 SDF 光标")}
					</span>
					<div class="grid grid-cols-5 gap-1.5">
						<For each={EXTRA_CURSOR_STYLES}>
							{(style) => (
								<CursorStyleCard
									style={style}
									recorded={props.recorded}
									recordedImage={props.recordedImage}
								/>
							)}
						</For>
					</div>
				</div>
			</KRadioGroup>
			<p class="text-[11px] leading-relaxed text-ed-text-2">
				{localize(
					props.recordedImage && selectedCursorStyle(props.value) === "auto"
						? "保留截图时的光标形态与外观。"
						: cursorStyleDescription(selectedCursorStyle(props.value)),
				)}
			</p>
		</Section>
	);
}

export function CursorRippleControls(props: {
	value: CursorRippleConfig | null | undefined;
	onChange: (value: CursorRippleConfig) => void;
}) {
	const ripple = () => props.value ?? DEFAULT_CURSOR_RIPPLE;
	const updateRipple = (patch: Partial<CursorRippleConfig>) =>
		props.onChange({ ...ripple(), ...patch });

	return (
		<KCollapsible open={ripple().enabled}>
			<Field name={localize("Click Ripple")} inline>
				<Toggle
					checked={ripple().enabled}
					onChange={(value) => updateRipple({ enabled: value })}
				/>
			</Field>
			<KCollapsible.Content class="jk-disclosure-content overflow-hidden opacity-0 transition-opacity animate-collapsible-up data-expanded:animate-collapsible-down data-expanded:opacity-100">
				<div class="flex flex-col gap-2 pt-1 pb-3.5">
					<Field name={localize("Color")}>
						<RgbInput
							value={ripple().color}
							onChange={(color) => updateRipple({ color })}
						/>
					</Field>
					<Field
						name={localize("Strength")}
						inline
						value={`${Math.round(ripple().strength * 100)}%`}
					>
						<Slider
							value={[Math.round(ripple().strength * 100)]}
							onChange={(v) => updateRipple({ strength: v[0] / 100 })}
							minValue={0}
							maxValue={100}
							step={1}
							formatTooltip={(v) => `${Math.round(v)}%`}
						/>
					</Field>
					<Field
						name={localize("Size")}
						inline
						value={`${Math.round(ripple().size * 100)}%`}
					>
						<Slider
							value={[Math.round(ripple().size * 100)]}
							onChange={(v) => updateRipple({ size: v[0] / 100 })}
							minValue={25}
							maxValue={300}
							step={1}
							formatTooltip={(v) => `${Math.round(v)}%`}
						/>
					</Field>
					<Field
						name={localize("Duration")}
						inline
						value={`${ripple().duration.toFixed(2)}s`}
					>
						<Slider
							value={[ripple().duration]}
							onChange={(v) => updateRipple({ duration: v[0] })}
							minValue={0.2}
							maxValue={1.5}
							step={0.05}
							formatTooltip={(v) => `${v.toFixed(2)}s`}
						/>
					</Field>
				</div>
				<div class="w-full border-t border-ed-line" />
			</KCollapsible.Content>
		</KCollapsible>
	);
}
