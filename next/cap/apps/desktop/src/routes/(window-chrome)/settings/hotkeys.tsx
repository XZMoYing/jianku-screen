import { createEventListener } from "@solid-primitives/event-listener";
import { type as ostype } from "@tauri-apps/plugin-os";
import {
	batch,
	createResource,
	createSignal,
	For,
	Index,
	Match,
	Show,
	Switch,
} from "solid-js";
import { createStore } from "solid-js/store";
import toast from "solid-toast";
import { editorKeymapStore, hotkeysStore } from "~/store";
import {
	editorBindingOwner,
	editorCommandLabels,
	editorKeymapDefaults,
	sameStroke,
} from "~/utils/editor-keymap";
import { t as localize } from "~/utils/i18n";

import {
	commands,
	type Hotkey,
	type HotkeyAction,
	type HotkeysStore,
} from "~/utils/tauri";
import { EditorShortcutSettings } from "./EditorShortcutSettings";
import { Section, SectionCard, SettingsPageContent } from "./Setting";

const ACTION_TEXT = {
	startStudioRecording: "开始录制",
	restartRecording: "Restart recording",
	stopRecording: "Stop recording",
	togglePauseRecording: "Pause/resume recording",
	addRecordingBookmark: "添加录制书签",
	togglePresentationCurtain: "遮盖/恢复演示画面",
	openRecordingPicker: "Open recording picker",
	openRecordingPickerDisplay: "Record display",
	openRecordingPickerWindow: "Record window",
	openRecordingPickerArea: "Record area",
	screenshotDisplay: "Screenshot current display",
	screenshotWindow: "Screenshot current window",
	screenshotArea: "Screenshot area picker",
} satisfies { [K in HotkeyAction]?: string };

export default function HotkeyPage() {
	return <HotkeySettings />;
}

export function HotkeySettings(props: { wizard?: boolean }) {
	const [store] = createResource(() => hotkeysStore.get());

	return (
		<Show when={store.state === "ready" && ([store()] as const)}>
			{(store) => (
				<Inner wizard={props.wizard} initialStore={store()[0] ?? null} />
			)}
		</Show>
	);
}

const MODIFIER_KEYS = new Set(["Meta", "Shift", "Control", "Alt"]);
function Inner(props: { initialStore: HotkeysStore | null; wizard?: boolean }) {
	const [hotkeys, setHotkeys] = createStore<{
		[K in HotkeyAction]?: Hotkey;
	}>(props.initialStore?.hotkeys ?? {});

	const [listening, setListening] = createSignal<{
		action: HotkeyAction;
		prev?: Hotkey;
	}>();

	const [saving, setSaving] = createSignal(false);
	const mac = ostype() === "macos";
	const commitBinding = async (
		action: HotkeyAction,
		binding: Hotkey | null,
	) => {
		if (saving()) return;
		const previous = listening()?.prev;
		setSaving(true);
		try {
			if (binding && (!previous || !sameStroke(binding, previous))) {
				const settings =
					(await editorKeymapStore.get()) ?? editorKeymapDefaults;
				const owner = editorBindingOwner(settings, mac, binding);
				if (owner) {
					setHotkeys(action, previous);
					toast.error(
						localize("已用于编辑器的「{command}」", {
							command: localize(editorCommandLabels[owner]),
						}),
					);
					return;
				}
			}
			await commands.setHotkey(action, binding);
			setHotkeys(action, binding ?? undefined);
		} catch (error) {
			setHotkeys(action, previous);
			toast.error(localize(String(error)));
		} finally {
			setListening();
			setSaving(false);
		}
	};

	createEventListener(window, "keydown", (e) => {
		if (MODIFIER_KEYS.has(e.key) || saving()) return;

		const data = {
			code: e.code,
			ctrl: e.ctrlKey,
			shift: e.shiftKey,
			alt: e.altKey,
			meta: e.metaKey,
		};

		const l = listening();
		if (l) {
			e.preventDefault();

			setHotkeys(l.action, data);
		}
	});

	const committedBindings = () => {
		const values = { ...hotkeys };
		const pending = listening();
		if (pending) values[pending.action] = pending.prev;
		return Object.values(values).filter((key): key is Hotkey => !!key);
	};
	const actions = () =>
		[
			"screenshotDisplay",
			"screenshotWindow",
			"screenshotArea",
			"openRecordingPicker",
			"stopRecording",
			"restartRecording",
			"togglePauseRecording",
			"addRecordingBookmark",
			"togglePresentationCurtain",
			"openRecordingPickerDisplay",
			"openRecordingPickerWindow",
			"openRecordingPickerArea",
		] satisfies Array<keyof typeof ACTION_TEXT>;

	return (
		<div class="cap-settings-page flex flex-col h-full custom-scroll">
			<SettingsPageContent
				class={props.wizard ? "!px-0 !py-2 !space-y-3" : undefined}
			>
				<EditorShortcutSettings
					compact={props.wizard}
					globalBindings={committedBindings()}
				/>
				<Section
					title={localize("Shortcuts")}
					description={localize(
						"Configure system-wide keyboard shortcuts to control the app.",
					)}
				>
					<SectionCard class="flex flex-col gap-3 p-4">
						<Index each={actions()}>
							{(item, idx) => {
								createEventListener(window, "click", () => {
									if (listening()?.action !== item() || saving()) return;

									batch(() => {
										setHotkeys(item(), listening()?.prev);
										setListening();
									});
								});

								return (
									<>
										<div class="flex flex-row justify-between items-center w-full h-8">
											<p class="text-[13px] text-gray-12">
												{localize(ACTION_TEXT[item()])}
											</p>
											<Switch>
												<Match when={listening()?.action === item()}>
													<div class="flex flex-row-reverse gap-2 justify-between items-center h-full text-sm rounded-lg w-fit">
														<Show
															when={hotkeys[item()]}
															fallback={
																<p class="text-[13px] text-gray-11">
																	{localize("Set hotkeys...")}
																</p>
															}
														>
															{(binding) => <HotkeyText binding={binding()} />}
														</Show>
														<div class="flex flex-row items-center gap-0.5">
															<Show when={hotkeys[item()]}>
																<button
																	class="w-fit"
																	type="button"
																	onBlur={(e) => console.log(e)}
																	onClick={(e) => {
																		e.stopPropagation();

																		void commitBinding(
																			item(),
																			hotkeys[item()] ?? null,
																		);
																	}}
																>
																	<IconCapCircleCheck class="transition-colors text-gray-12 hover:text-gray-10 size-5" />
																</button>
															</Show>
															<button
																type="button"
																onClick={(e) => {
																	e.stopPropagation();
																	void commitBinding(item(), null);
																}}
															>
																<IconCapCircleX class="text-red-500 transition-colors hover:text-red-700 size-5" />
															</button>
														</div>
													</div>
												</Match>
												<Match when={listening()?.action !== item()}>
													<button
														type="button"
														class="text-sm bg-transparent rounded-lg"
														onClick={() => {
															// ensures that previously selected hotkey is cleared by letting the event propagate before listening to the new hotkey
															setTimeout(() => {
																setListening({
																	action: item(),
																	prev: hotkeys[item()],
																});
															}, 1);
														}}
													>
														<Show
															when={hotkeys[item()]}
															fallback={
																<p
																	class="flex items-center text-[11px] uppercase transition-colors hover:bg-gray-6 hover:border-gray-7
                        py-3 px-2.5 h-5 bg-gray-4 border border-gray-5 rounded-lg text-gray-11 hover:text-gray-12"
																>
																	{localize("None")}
																</p>
															}
														>
															{(binding) => <HotkeyText binding={binding()} />}
														</Show>
													</button>
												</Match>
											</Switch>
										</div>
										{idx !== actions().length - 1 && (
											<div class="w-full h-px bg-gray-3" />
										)}
									</>
								);
							}}
						</Index>
					</SectionCard>
				</Section>
			</SettingsPageContent>
		</div>
	);
}

function HotkeyText(props: { binding: Hotkey }) {
	const os = ostype();
	const keys: string[] = [];

	if (os === "macos") {
		if (props.binding.meta) keys.push("⌘");
		if (props.binding.ctrl) keys.push("⌃");
		if (props.binding.alt) keys.push("⌥");
		if (props.binding.shift) keys.push("⇧");
	} else {
		if (props.binding.meta) keys.push("Win");
		if (props.binding.ctrl) keys.push("Ctrl");
		if (props.binding.alt) keys.push("Alt");
		if (props.binding.shift) keys.push("Shift");
	}

	const mainKey = props.binding.code.startsWith("Key")
		? props.binding.code[3]
		: props.binding.code;
	keys.push(mainKey);

	return (
		<div class="flex gap-1 items-center w-fit group">
			<For each={keys}>
				{(key) => (
					<kbd class="inline-flex justify-center w-fit text-xs items-center p-2 text-[13px] font-medium rounded-sm border size-6 text-gray-11 bg-gray-5 border-gray-6 group-hover:border-gray-8 transition-colors duration-200 group-hover:bg-gray-7">
						{key}
					</kbd>
				)}
			</For>
		</div>
	);
}
