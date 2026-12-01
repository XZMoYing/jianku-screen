import { Button } from "@cap/ui-solid";
import { Select as KSelect } from "@kobalte/core/select";
import { cx } from "cva";
import { batch, createMemo, createSignal, For, Show } from "solid-js";
import toast from "solid-toast";
import { MotionGroup } from "~/components/InterfaceMotion";
import { Toggle } from "~/components/Toggle";
import {
	defaultKeyboardSettings,
	type KeyboardSettings,
	type KeycapPresetId,
	type KeycapSpringCurve,
} from "~/store/keyboard";
import { t as localize } from "~/utils/i18n";
import type { OrganizationBrandColorSwatch } from "~/utils/organization-branding";
import { commands } from "~/utils/tauri";
import IconCapChevronDown from "~icons/cap/chevron-down";
import IconCapCircleCheck from "~icons/cap/circle-check";
import { useEditorContext } from "./context";
import {
	applyLingerDurationToKeyboardSegments,
	generateForStableKeyboardTimeline,
	keyboardTimelineSignature,
} from "./keyboard-timing";
import {
	FONT_OPTIONS,
	getTextWeightLabel,
	KEYBOARD_POSITION_OPTIONS,
	TEXT_WEIGHT_OPTIONS,
} from "./text-style";
import {
	Field,
	Input,
	MenuItem,
	MenuItemList,
	PopperContent,
	Section,
	SectionLabel,
	Slider,
	Subfield,
	topSlideAnimateClasses,
} from "./ui";

const selectTriggerClass =
	"flex flex-row gap-1.5 items-center px-2 h-7 max-w-full rounded-[7px] text-[13px] transition-colors outline-hidden bg-ed-ctl text-ed-text-1 hover:bg-ed-ctl-hover focus-visible:ring-1 focus-visible:ring-ed-accent";

const KEYCAP_PRESETS: ReadonlyArray<{ id: KeycapPresetId; label: string }> = [
	{ id: "sapphire-glass", label: "柔雾液态玻璃" },
	{ id: "pbt-mech", label: "PBT 客制化机械" },
	{ id: "mac-scissor", label: "Mac 剪刀脚薄膜" },
	{ id: "leica-alu", label: "莱卡阳极石墨铝" },
	{ id: "cream-sa", label: "温润奶白 SA 球帽" },
	{ id: "smoked-rgb", label: "黑透烟熏透光轴" },
];

const SPRING_CURVE_OPTIONS: ReadonlyArray<{
	id: KeycapSpringCurve;
	label: string;
}> = [
	{ id: "crisp", label: "干脆利落" },
	{ id: "balanced", label: "自然回弹" },
	{ id: "bouncy", label: "Q弹果冻" },
];

export function KeyboardTab(_props: {
	brandColorSwatches: OrganizationBrandColorSwatch[];
}) {
	const {
		project,
		setProject,
		editorState,
		setEditorState,
		flushProjectConfig,
		totalDuration,
	} = useEditorContext();

	const getSetting = <K extends keyof KeyboardSettings>(
		key: K,
	): NonNullable<KeyboardSettings[K]> => {
		const settings = project?.keyboard?.settings;
		if (settings && key in settings) {
			const val = (settings as Record<string, unknown>)[key as string];
			if (val !== undefined && val !== null) {
				return val as NonNullable<KeyboardSettings[K]>;
			}
		}
		return defaultKeyboardSettings[key] as NonNullable<KeyboardSettings[K]>;
	};

	const updateSetting = <K extends keyof KeyboardSettings>(
		key: K,
		value: KeyboardSettings[K],
	) => {
		if (!project?.keyboard) {
			setProject("keyboard", {
				settings: { ...defaultKeyboardSettings, [key]: value },
			});
			return;
		}
		setProject("keyboard", "settings", key, value);
	};

	const hasKeyboardSegments = createMemo(
		() => (project.timeline?.keyboardSegments?.length ?? 0) > 0,
	);

	const [isGenerating, setIsGenerating] = createSignal(false);

	const ensureKeyboardSettings = (enabled: boolean) => {
		if (!project?.keyboard) {
			setProject("keyboard", {
				settings: { ...defaultKeyboardSettings, enabled },
			});
			return;
		}
		setProject("keyboard", "settings", "enabled", enabled);
	};

	const setKeyboardVisible = (enabled: boolean) => {
		batch(() => {
			ensureKeyboardSettings(enabled);
			setEditorState("timeline", "tracks", "keyboard", enabled);
			if (!enabled && editorState.timeline.selection?.type === "keyboard") {
				setEditorState("timeline", "selection", null);
			}
		});
	};

	const generateSegments = async () => {
		if (!project.timeline || isGenerating()) return;
		setIsGenerating(true);
		try {
			const segments = await generateForStableKeyboardTimeline(
				() => {
					const timeline = keyboardTimelineSignature(project.timeline);
					if (timeline === null) return null;
					return [
						timeline,
						getSetting("groupingThresholdMs"),
						getSetting("lingerDuration"),
						getSetting("showModifiers"),
						getSetting("showSpecialKeys"),
					].join("@@");
				},
				async () => {
					await flushProjectConfig();
					return commands.generateKeyboardSegments(
						getSetting("groupingThresholdMs"),
						getSetting("lingerDuration") * 1000,
						getSetting("showModifiers"),
						getSetting("showSpecialKeys"),
					);
				},
			);

			if (!segments) {
				toast.error(localize("生成按键事件时，时间线发生了变化，请重试。"));
				return;
			}
			batch(() => {
				setProject("timeline", "keyboardSegments", segments);
				if (segments.length > 0) {
					ensureKeyboardSettings(true);
					setEditorState("timeline", "tracks", "keyboard", true);
				} else if (editorState.timeline.selection?.type === "keyboard") {
					setEditorState("timeline", "selection", null);
				}
			});
		} catch (e) {
			console.error("Failed to generate keyboard segments:", e);
			toast.error(localize("Unable to generate keyboard events"));
		} finally {
			setIsGenerating(false);
		}
	};

	const selectedSegment = () => {
		const selection = editorState.timeline.selection;
		if (selection?.type !== "keyboard" || selection.indices.length !== 1)
			return null;
		return project.timeline?.keyboardSegments?.[selection.indices[0]] ?? null;
	};

	const selectedIndex = () => {
		const selection = editorState.timeline.selection;
		if (selection?.type !== "keyboard" || selection.indices.length !== 1)
			return -1;
		return selection.indices[0];
	};

	return (
		<div class="flex flex-col gap-3.5">
			<div class="jk-ed-card flex flex-row gap-2 items-center px-3.5 py-2.5">
				<SectionLabel name={localize("Show keyboard")} />
				<span class="px-1.5 py-0.5 text-[10px] font-medium rounded-full bg-ed-ctl text-ed-text-2">
					{localize("Beta")}
				</span>
				<div class="ml-auto">
					<Toggle
						checked={getSetting("enabled")}
						onChange={setKeyboardVisible}
					/>
				</div>
			</div>

			<div
				class={cx(
					"flex flex-col gap-3.5",
					!getSetting("enabled") && "opacity-50 pointer-events-none",
				)}
			>
				<Section name={localize("按键质感预设")}>
					<div class="jk-ed-card grid grid-cols-2 gap-2 p-3">
						<For each={KEYCAP_PRESETS}>
							{(preset) => (
								<button
									type="button"
									aria-pressed={getSetting("preset") === preset.id}
									class="jk-kbd-preset-card outline-hidden"
									onClick={() => updateSetting("preset", preset.id)}
								>
									<div class="jk-kbd-sample-row" aria-hidden="true">
										<span
											class="jk-mini-cap"
											data-preset={preset.id}
											data-accent="true"
										>
											<span>⌘</span>
										</span>
										<span class="jk-mini-cap" data-preset={preset.id}>
											<span>K</span>
										</span>
									</div>
									<span class="text-[11.5px] font-medium leading-tight truncate max-w-full">
										{localize(preset.label)}
									</span>
								</button>
							)}
						</For>
					</div>
				</Section>

				<Section name={localize("动效与尺寸")}>
					<div class="jk-ed-card flex flex-col gap-2.5 p-3.5">
						<div class="flex flex-col gap-1.5">
							<span class="text-xs text-ed-text-2">
								{localize("弹出非线性曲线")}
							</span>
							<MotionGroup
								class="jk-ed-seg w-full"
								label={localize("弹出非线性曲线")}
							>
								<For each={SPRING_CURVE_OPTIONS}>
									{(opt) => (
										<button
											type="button"
											aria-pressed={getSetting("springCurve") === opt.id}
											class="jk-ed-seg-item flex-1 outline-hidden"
											onClick={() => updateSetting("springCurve", opt.id)}
										>
											{localize(opt.label)}
										</button>
									)}
								</For>
							</MotionGroup>
						</div>

						<Field
							name={localize("按键大小")}
							inline
							value={`${getSetting("size")} px`}
						>
							<Slider
								value={[getSetting("size")]}
								onChange={(v) => updateSetting("size", v[0])}
								minValue={32}
								maxValue={84}
								step={1}
								formatTooltip=" px"
							/>
						</Field>

						<Field
							name={localize("显示区最大宽度")}
							inline
							value={`${getSetting("maxWidth")} px`}
						>
							<Slider
								value={[getSetting("maxWidth")]}
								onChange={(v) => updateSetting("maxWidth", v[0])}
								minValue={280}
								maxValue={900}
								step={10}
								formatTooltip=" px"
							/>
						</Field>

						<Field
							name={localize("Linger Duration")}
							inline
							value={`${getSetting("lingerDuration").toFixed(1)} s`}
						>
							<Slider
								value={[Math.round(getSetting("lingerDuration") * 10)]}
								onChange={(v) => {
									const nextLinger = v[0] / 10;
									batch(() => {
										updateSetting("lingerDuration", nextLinger);
										const segments = project.timeline?.keyboardSegments;
										if (segments && segments.length > 0) {
											const updated = structuredClone(segments);
											applyLingerDurationToKeyboardSegments(
												updated,
												nextLinger,
												totalDuration(),
											);
											setProject("timeline", "keyboardSegments", updated);
										}
									});
								}}
								minValue={5}
								maxValue={60}
								step={1}
								formatTooltip={(v) => `${(v / 10).toFixed(1)} s`}
							/>
						</Field>

						<Field name={localize("Position")} inline>
							<KSelect<string>
								options={KEYBOARD_POSITION_OPTIONS.map((p) => p.value)}
								value={getSetting("position")}
								onChange={(value) => {
									if (value === null) return;
									updateSetting("position", value);
								}}
								itemComponent={(props) => (
									<MenuItem<typeof KSelect.Item>
										as={KSelect.Item}
										item={props.item}
									>
										<KSelect.ItemLabel class="flex-1">
											{localize(
												KEYBOARD_POSITION_OPTIONS.find(
													(p) => p.value === props.item.rawValue,
												)?.label ?? "",
											)}
										</KSelect.ItemLabel>
									</MenuItem>
								)}
							>
								<KSelect.Trigger class={selectTriggerClass}>
									<KSelect.Value<string> class="truncate">
										{(state) => (
											<span>
												{localize(
													KEYBOARD_POSITION_OPTIONS.find(
														(p) => p.value === state.selectedOption(),
													)?.label ?? "",
												)}
											</span>
										)}
									</KSelect.Value>
									<KSelect.Icon>
										<IconCapChevronDown class="shrink-0 size-3.5 text-ed-text-3" />
									</KSelect.Icon>
								</KSelect.Trigger>
								<KSelect.Portal>
									<PopperContent<typeof KSelect.Content>
										as={KSelect.Content}
										class={topSlideAnimateClasses}
									>
										<MenuItemList<typeof KSelect.Listbox>
											as={KSelect.Listbox}
										/>
									</PopperContent>
								</KSelect.Portal>
							</KSelect>
						</Field>
					</div>
				</Section>

				<Section name={localize("字体与行为")}>
					<div class="jk-ed-card flex flex-col gap-1.5 p-3.5">
						<Field name={localize("Font Family")} inline>
							<KSelect<string>
								options={FONT_OPTIONS.map((f) => f.value)}
								value={getSetting("font")}
								onChange={(value) => {
									if (value === null) return;
									updateSetting("font", value);
								}}
								itemComponent={(props) => (
									<MenuItem<typeof KSelect.Item>
										as={KSelect.Item}
										item={props.item}
									>
										<KSelect.ItemLabel class="flex-1">
											{localize(
												FONT_OPTIONS.find(
													(f) => f.value === props.item.rawValue,
												)?.label ?? "",
											)}
										</KSelect.ItemLabel>
									</MenuItem>
								)}
							>
								<KSelect.Trigger class={selectTriggerClass}>
									<KSelect.Value<string> class="truncate">
										{(state) =>
											localize(
												FONT_OPTIONS.find(
													(f) => f.value === state.selectedOption(),
												)?.label ?? "",
											)
										}
									</KSelect.Value>
									<KSelect.Icon>
										<IconCapChevronDown class="shrink-0 size-3.5 text-ed-text-3" />
									</KSelect.Icon>
								</KSelect.Trigger>
								<KSelect.Portal>
									<PopperContent<typeof KSelect.Content>
										as={KSelect.Content}
										class={topSlideAnimateClasses}
									>
										<MenuItemList<typeof KSelect.Listbox>
											class="overflow-y-auto max-h-48"
											as={KSelect.Listbox}
										/>
									</PopperContent>
								</KSelect.Portal>
							</KSelect>
						</Field>

						<Field name={localize("Font Weight")} inline>
							<KSelect
								options={TEXT_WEIGHT_OPTIONS}
								optionValue="value"
								optionTextValue="label"
								value={{
									label: "Custom",
									value: getSetting("fontWeight"),
								}}
								onChange={(value) => {
									if (!value) return;
									updateSetting("fontWeight", value.value);
								}}
								itemComponent={(selectItemProps) => (
									<MenuItem<typeof KSelect.Item>
										as={KSelect.Item}
										item={selectItemProps.item}
									>
										<KSelect.ItemLabel class="flex-1">
											{localize(selectItemProps.item.rawValue.label)}
										</KSelect.ItemLabel>
										<KSelect.ItemIndicator class="ml-auto text-ed-accent">
											<IconCapCircleCheck />
										</KSelect.ItemIndicator>
									</MenuItem>
								)}
							>
								<KSelect.Trigger class={selectTriggerClass}>
									<KSelect.Value<{
										label: string;
										value: number;
									}> class="truncate">
										{(state) =>
											localize(
												state.selectedOption()?.label ??
													getTextWeightLabel(getSetting("fontWeight")),
											)
										}
									</KSelect.Value>
									<KSelect.Icon>
										<IconCapChevronDown class="shrink-0 size-3.5 transition-transform transform text-ed-text-3 data-expanded:rotate-180" />
									</KSelect.Icon>
								</KSelect.Trigger>
								<KSelect.Portal>
									<PopperContent<typeof KSelect.Content>
										as={KSelect.Content}
										class={cx(topSlideAnimateClasses, "z-50")}
									>
										<MenuItemList<typeof KSelect.Listbox>
											class="overflow-y-auto max-h-40"
											as={KSelect.Listbox}
										/>
									</PopperContent>
								</KSelect.Portal>
							</KSelect>
						</Field>

						<Field
							name={localize("Fade Duration")}
							inline
							value={`${(getSetting("fadeDuration") * 1000).toFixed(0)}ms`}
						>
							<Slider
								value={[getSetting("fadeDuration") * 100]}
								onChange={(v) => updateSetting("fadeDuration", v[0] / 100)}
								minValue={5}
								maxValue={50}
								step={1}
							/>
						</Field>

						<Field
							name={localize("Grouping Threshold")}
							inline
							value={`${getSetting("groupingThresholdMs").toFixed(0)}ms`}
						>
							<Slider
								value={[getSetting("groupingThresholdMs")]}
								onChange={(v) => updateSetting("groupingThresholdMs", v[0])}
								minValue={50}
								maxValue={1000}
								step={10}
							/>
						</Field>

						<Field name={localize("Show Modifier Keys")} inline>
							<Toggle
								size="sm"
								checked={getSetting("showModifiers")}
								onChange={(checked) => updateSetting("showModifiers", checked)}
							/>
						</Field>

						<Field name={localize("Show Special Keys")} inline>
							<Toggle
								size="sm"
								checked={getSetting("showSpecialKeys")}
								onChange={(checked) =>
									updateSetting("showSpecialKeys", checked)
								}
							/>
						</Field>

						<Field name={localize("Uppercase")} inline>
							<Toggle
								size="sm"
								checked={getSetting("uppercase")}
								onChange={(checked) => updateSetting("uppercase", checked)}
							/>
						</Field>
					</div>
				</Section>

				<Button
					onClick={generateSegments}
					disabled={isGenerating()}
					class="w-full"
				>
					{isGenerating()
						? localize("Generating...")
						: hasKeyboardSegments()
							? localize("重新生成按键片段")
							: localize("生成按键片段")}
				</Button>

				<Show when={selectedSegment()}>
					{(seg) => (
						<Section name={localize("Selected segment override")}>
							<div class="jk-ed-card flex flex-col gap-1.5 p-3.5">
								<Subfield name={localize("Start Time")}>
									<Input
										type="number"
										class="w-24"
										value={seg().start.toFixed(2)}
										step="0.1"
										min={0}
										max={Math.max(0, seg().end - 0.1)}
										onChange={(e) => {
											const parsed = Number.parseFloat(e.target.value);
											if (!Number.isFinite(parsed)) return;
											const current = seg();
											const clamped = Math.max(
												0,
												Math.min(parsed, Math.max(0, current.end - 0.1)),
											);
											setProject(
												"timeline",
												"keyboardSegments",
												selectedIndex(),
												"start",
												Math.round(clamped * 1000) / 1000,
											);
										}}
									/>
								</Subfield>
								<Subfield name={localize("End Time")}>
									<Input
										type="number"
										class="w-24"
										value={seg().end.toFixed(2)}
										step="0.1"
										min={seg().start + 0.1}
										max={totalDuration()}
										onChange={(e) => {
											const parsed = Number.parseFloat(e.target.value);
											if (!Number.isFinite(parsed)) return;
											const current = seg();
											const maxEnd = Math.max(
												current.start + 0.1,
												totalDuration(),
											);
											const clamped = Math.max(
												current.start + 0.1,
												Math.min(parsed, maxEnd),
											);
											setProject(
												"timeline",
												"keyboardSegments",
												selectedIndex(),
												"end",
												Math.round(clamped * 1000) / 1000,
											);
										}}
									/>
								</Subfield>
								<Subfield name={localize("Display Text")}>
									<Input
										type="text"
										class="w-32"
										value={seg().displayText}
										onChange={(e) =>
											setProject(
												"timeline",
												"keyboardSegments",
												selectedIndex(),
												"displayText",
												e.target.value,
											)
										}
									/>
								</Subfield>
								<Field
									name={localize("Fade Duration Override")}
									inline
									value={`${((seg().fadeDurationOverride ?? getSetting("fadeDuration")) * 1000).toFixed(0)}ms`}
								>
									<Slider
										value={[
											(seg().fadeDurationOverride ??
												getSetting("fadeDuration")) * 100,
										]}
										onChange={(v) =>
											setProject(
												"timeline",
												"keyboardSegments",
												selectedIndex(),
												"fadeDurationOverride",
												v[0] / 100,
											)
										}
										minValue={5}
										maxValue={50}
										step={1}
									/>
								</Field>
								<Subfield name={localize("Uppercase")}>
									<Toggle
										size="sm"
										checked={seg().uppercaseOverride ?? getSetting("uppercase")}
										onChange={(checked) =>
											setProject(
												"timeline",
												"keyboardSegments",
												selectedIndex(),
												"uppercaseOverride",
												checked,
											)
										}
									/>
								</Subfield>
							</div>
						</Section>
					)}
				</Show>

				<Show when={!hasKeyboardSegments()}>
					<div class="jk-ed-card p-3.5 text-center text-ed-text-2">
						<p class="text-xs font-medium">
							{localize("No keyboard segments yet.")}
						</p>
						<p class="mt-1 text-[11px] text-ed-text-3">
							{localize(
								'Click "Generate Keyboard Segments" to create segments from recorded keyboard presses.',
							)}
						</p>
					</div>
				</Show>
			</div>
		</div>
	);
}
