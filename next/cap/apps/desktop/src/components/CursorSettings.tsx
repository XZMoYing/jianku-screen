import { Collapsible as KCollapsible } from "@kobalte/core/collapsible";
import { For, Show } from "solid-js";
import { ChoiceSelect } from "~/components/ChoiceSelect";
import {
	type CursorFamily,
	CursorRippleControls,
	CursorStyleOptions,
} from "~/routes/editor/CursorStylePicker";
import { Field, Input, Slider } from "~/routes/editor/ui";
import { t as localize } from "~/utils/i18n";
import type {
	CursorAnimationStyle,
	CursorConfiguration,
	CursorFollowTagConfig,
	CursorTrailConfig,
	CursorTrailStyle,
	ShouzhuoCursorTheme,
} from "~/utils/tauri";
import { Toggle } from "./Toggle";

const presets = [
	{ id: "slow", name: "舒缓", tension: 200, mass: 2.25, friction: 40 },
	{ id: "smooth", name: "平滑", tension: 80, mass: 2.5, friction: 28 },
	{ id: "mellow", name: "自然", tension: 470, mass: 3, friction: 70 },
	{ id: "fast", name: "灵敏", tension: 380, mass: 1, friction: 30 },
] as const;

const SHOUZHUO_THEMES: ReadonlyArray<{
	id: ShouzhuoCursorTheme;
	label: string;
	hex: string;
}> = [
	{ id: "shouzhuo", label: "守拙蓝", hex: "#2f81f7" },
	{ id: "claude", label: "暖陶橙", hex: "#d97757" },
	{ id: "deepseek", label: "靛青蓝", hex: "#4d6bfe" },
	{ id: "vermilion", label: "莱卡红", hex: "#d03b2f" },
	{ id: "github", label: "极简蓝", hex: "#2f81f7" },
];

const TRAIL_STYLES: ReadonlyArray<{ id: CursorTrailStyle; label: string }> = [
	{ id: "comet", label: "彗星流光" },
	{ id: "neon", label: "霓虹丝带" },
	{ id: "beads", label: "光点尾迹" },
	{ id: "minimal", label: "极细丝线" },
	{ id: "fluid", label: "流体涡流" },
];

const TRAIL_PRESETS: ReadonlyArray<{ id: string; label: string }> = [
	{ id: "mist", label: "极简雾白" },
	{ id: "skydive", label: "冰蓝清透" },
	{ id: "obsidian", label: "墨曜暗灰" },
	{ id: "pure", label: "纯白高光" },
	{ id: "custom", label: "自定义" },
];

const DEFAULT_TRAIL: CursorTrailConfig = {
	enabled: false,
	style: "comet",
	preset: "mist",
	width: 10.5,
	durationMs: 175,
	opacity: 0.48,
	glowStrength: 0.22,
	morphStartSpeed: 240,
	morphFullSpeed: 1050,
	physicsMotionBlur: false,
	directionalRecovery: true,
	maxNodes: 64,
	customColor: "#DCE4F0",
	customAccent: "#7EC8FF",
	customTrailColor: "",
};

const DEFAULT_FOLLOW_TAG: CursorFollowTagConfig = {
	enabled: false,
	label: "Cursor",
	theme: "shouzhuo",
	customColor: null,
	stiffness: 280,
	damping: 26,
};

export function CursorSettings(props: {
	cursor: CursorConfiguration;
	recorded?: CursorFamily;
	still?: boolean;
	recordedImage?: string;
	onChange: (patch: Partial<CursorConfiguration>) => void;
}) {
	const trail = (): CursorTrailConfig => props.cursor.trail ?? DEFAULT_TRAIL;
	const followTag = (): CursorFollowTagConfig =>
		props.cursor.followTag ?? DEFAULT_FOLLOW_TAG;

	const updateTrail = (patch: Partial<CursorTrailConfig>) => {
		props.onChange({ trail: { ...trail(), ...patch } });
	};

	const updateFollowTag = (patch: Partial<CursorFollowTagConfig>) => {
		props.onChange({ followTag: { ...followTag(), ...patch } });
	};

	const number = (
		name: string,
		key:
			| "size"
			| "rotationAmount"
			| "motionBlur"
			| "hideWhenIdleDelay"
			| "tension"
			| "friction"
			| "mass",
		min: number,
		max: number,
		step = 1,
		factor = 1,
		unit = "",
	) => (
		<Field
			inline
			name={name}
			value={`${Number(((props.cursor[key] ?? 0) * factor).toFixed(2))}${unit}`}
		>
			<Slider
				value={[(props.cursor[key] ?? 0) * factor]}
				minValue={min}
				maxValue={max}
				step={step}
				onChange={([value]) => {
					const patch = { [key]: value / factor };
					if (key === "tension" || key === "mass" || key === "friction") {
						const next = { ...props.cursor, ...patch };
						const preset = presets.find(
							(p) =>
								Math.abs(p.tension - next.tension) <= 1 &&
								Math.abs(p.mass - next.mass) <= 0.05 &&
								Math.abs(p.friction - next.friction) <= 0.2,
						);
						props.onChange({
							...patch,
							animationStyle: preset?.id ?? "custom",
						});
					} else props.onChange(patch);
				}}
			/>
		</Field>
	);

	return (
		<div class="jk-cursor-settings">
			<Field inline name={localize("显示光标")}>
				<Toggle
					checked={!props.cursor.hide}
					onChange={(value) => props.onChange({ hide: !value })}
				/>
			</Field>
			<Show when={!props.cursor.hide}>
				<CursorStyleOptions
					value={props.cursor.type}
					recorded={props.recorded}
					recordedImage={props.recordedImage}
					onChange={(type) => props.onChange({ type })}
				/>

				<Show when={props.cursor.type === "shouzhuo"}>
					<div class="flex flex-col gap-1.5 py-1">
						<span class="text-[11px] text-ed-text-2">
							{localize("守拙配色")}
						</span>
						<div class="flex gap-1.5">
							<For each={SHOUZHUO_THEMES}>
								{(item) => (
									<button
										type="button"
										aria-pressed={
											(props.cursor.shouzhuoTheme ?? "shouzhuo") === item.id
										}
										class="jk-ed-tile flex-1 h-7 text-[10.5px] gap-1"
										onClick={() => props.onChange({ shouzhuoTheme: item.id })}
									>
										<span
											class="size-2.5 rounded-full shrink-0"
											style={{ background: item.hex }}
										/>
									</button>
								)}
							</For>
						</div>
					</div>
				</Show>

				{number("光标大小", "size", 20, 300, 1, 1, "%")}
				<Show when={!props.still}>
					{number("移动倾斜", "rotationAmount", 0, 100, 1, 100, "%")}

					<label class="jk-control-row">
						<span>{localize("动态倾角档位")}</span>
						<ChoiceSelect
							aria-label={localize("动态倾角档位")}
							value={props.cursor.adaptiveTiltTier ?? "default"}
							onChange={(v) => props.onChange({ adaptiveTiltTier: v })}
							options={[
								{ value: "default", label: localize("默认") },
								{ value: "subtle", label: localize("微移 22°") },
								{ value: "approach", label: localize("入画 28°") },
								{ value: "strike", label: localize("指向 48°") },
								{ value: "exit", label: localize("离场 52°") },
							]}
						/>
					</label>

					<Field inline name={localize("点击回弹（守拙）")}>
						<Toggle
							checked={Boolean(props.cursor.clickBounce)}
							onChange={(clickBounce) => props.onChange({ clickBounce })}
						/>
					</Field>

					<CursorRippleControls
						value={props.cursor.ripple}
						onChange={(ripple) => props.onChange({ ripple })}
					/>

					<KCollapsible open={trail().enabled}>
						<Field inline name={localize("流体拖尾")}>
							<Toggle
								checked={trail().enabled}
								onChange={(enabled) =>
									updateTrail({
										enabled,
										style:
											enabled && trail().style === "none"
												? "comet"
												: trail().style,
									})
								}
							/>
						</Field>
						<KCollapsible.Content class="jk-disclosure-content overflow-hidden opacity-0 transition-opacity animate-collapsible-up data-expanded:animate-collapsible-down data-expanded:opacity-100">
							<div class="flex flex-col gap-2 pt-1 pb-3 border-b border-ed-line">
								<div class="flex flex-wrap gap-1">
									<For each={TRAIL_STYLES}>
										{(item) => (
											<button
												type="button"
												aria-pressed={trail().style === item.id}
												class="jk-ed-tile h-6 px-2 text-[10.5px]"
												onClick={() => updateTrail({ style: item.id })}
											>
												{localize(item.label)}
											</button>
										)}
									</For>
								</div>
								<label class="jk-control-row">
									<span>{localize("拖尾配色")}</span>
									<ChoiceSelect
										aria-label={localize("拖尾配色")}
										value={trail().preset}
										onChange={(preset) => updateTrail({ preset })}
										options={TRAIL_PRESETS.map((p) => ({
											value: p.id,
											label: localize(p.label),
										}))}
									/>
								</label>
								<Show when={trail().preset === "custom"}>
									<div class="grid grid-cols-2 gap-1.5">
										<Field name={localize("主体色")}>
											<Input
												value={trail().customColor}
												onInput={(e) =>
													updateTrail({ customColor: e.currentTarget.value })
												}
											/>
										</Field>
										<Field name={localize("强调色")}>
											<Input
												value={trail().customAccent}
												onInput={(e) =>
													updateTrail({ customAccent: e.currentTarget.value })
												}
											/>
										</Field>
									</div>
								</Show>
								<Field
									inline
									name={localize("拖尾时长")}
									value={`${Math.round(trail().durationMs)}ms`}
								>
									<Slider
										value={[trail().durationMs]}
										minValue={60}
										maxValue={600}
										step={5}
										onChange={([durationMs]) => updateTrail({ durationMs })}
									/>
								</Field>
								<Field
									inline
									name={localize("拖尾宽度")}
									value={`${trail().width.toFixed(1)}px`}
								>
									<Slider
										value={[trail().width]}
										minValue={3}
										maxValue={28}
										step={0.5}
										onChange={([width]) => updateTrail({ width })}
									/>
								</Field>
								<Field
									inline
									name={localize("拖尾透明度")}
									value={`${Math.round(trail().opacity * 100)}%`}
								>
									<Slider
										value={[trail().opacity * 100]}
										minValue={5}
										maxValue={100}
										step={1}
										onChange={([v]) => updateTrail({ opacity: v / 100 })}
									/>
								</Field>
								<Field
									inline
									name={localize("柔光强度")}
									value={`${Math.round(trail().glowStrength * 100)}%`}
								>
									<Slider
										value={[trail().glowStrength * 100]}
										minValue={0}
										maxValue={100}
										step={1}
										onChange={([v]) => updateTrail({ glowStrength: v / 100 })}
									/>
								</Field>
								<Field inline name={localize("物理运动模糊拖尾")}>
									<Toggle
										checked={trail().physicsMotionBlur}
										onChange={(physicsMotionBlur) =>
											updateTrail({ physicsMotionBlur })
										}
									/>
								</Field>
							</div>
						</KCollapsible.Content>
					</KCollapsible>
				</Show>
				<KCollapsible open={followTag().enabled}>
					<Field inline name={localize("跟随名牌")}>
						<Toggle
							checked={followTag().enabled}
							onChange={(enabled) => updateFollowTag({ enabled })}
						/>
					</Field>
					<KCollapsible.Content class="jk-disclosure-content overflow-hidden opacity-0 transition-opacity animate-collapsible-up data-expanded:animate-collapsible-down data-expanded:opacity-100">
						<div class="flex flex-col gap-2 pt-1 pb-3 border-b border-ed-line">
							<Field name={localize("名牌文字")}>
								<Input
									value={followTag().label}
									placeholder="Cursor"
									onInput={(e) =>
										updateFollowTag({ label: e.currentTarget.value })
									}
								/>
							</Field>
							<div class="flex gap-1.5">
								<For each={SHOUZHUO_THEMES}>
									{(item) => (
										<button
											type="button"
											aria-pressed={followTag().theme === item.id}
											class="jk-ed-tile flex-1 h-7"
											onClick={() => updateFollowTag({ theme: item.id })}
										>
											<span
												class="size-2.5 rounded-full"
												style={{ background: item.hex }}
											/>
										</button>
									)}
								</For>
							</div>
						</div>
					</KCollapsible.Content>
				</KCollapsible>

				<Show when={!props.still}>
					<Field inline name={localize("静止时隐藏")}>
						<Toggle
							checked={props.cursor.hideWhenIdle}
							onChange={(hideWhenIdle) => props.onChange({ hideWhenIdle })}
						/>
					</Field>
					<Show when={props.cursor.hideWhenIdle}>
						{number("隐藏等待", "hideWhenIdleDelay", 0.5, 5, 0.1, 1, "s")}
					</Show>
					<label class="jk-control-row">
						<span>{localize("移动风格")}</span>
						<ChoiceSelect
							aria-label={localize("光标移动风格")}
							value={props.cursor.animationStyle}
							onChange={(choiceValue) => {
								const preset = presets.find((p) => p.id === choiceValue);
								props.onChange(
									preset
										? {
												animationStyle: preset.id,
												tension: preset.tension,
												mass: preset.mass,
												friction: preset.friction,
											}
										: { animationStyle: "custom" as CursorAnimationStyle },
								);
							}}
							options={[
								...(presets ?? []).map((p) => ({
									value: p.id,
									label: localize(p.name),
								})),
								{ value: "custom", label: localize("自定义") },
							]}
						/>
					</label>
					<Field inline name={localize("平滑移动")}>
						<Toggle
							checked={!props.cursor.raw}
							onChange={(value) => props.onChange({ raw: !value })}
						/>
					</Field>
					<Show
						when={!props.cursor.raw && props.cursor.animationStyle === "custom"}
					>
						{number("张力", "tension", 1, 600)}
						{number("阻尼", "friction", 0, 200, 0.1)}
						{number("质量", "mass", 0.1, 15, 0.01)}
					</Show>
					{number("动态模糊", "motionBlur", 0, 100, 1, 100, "%")}
				</Show>
				<Field inline name={localize("高质量矢量光标")}>
					<Toggle
						checked={props.cursor.useSvg ?? false}
						onChange={(useSvg) => props.onChange({ useSvg })}
					/>
				</Field>
			</Show>
		</div>
	);
}
