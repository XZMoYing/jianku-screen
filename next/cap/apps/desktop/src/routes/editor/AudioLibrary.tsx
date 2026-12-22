import { open } from "@tauri-apps/plugin-dialog";
import { cx } from "cva";
import {
	createEffect,
	createMemo,
	createResource,
	createRoot,
	createSignal,
	For,
	on,
	onCleanup,
	Show,
} from "solid-js";
import toast from "solid-toast";
import { t as localize } from "~/utils/i18n";

import { commands, type ImportedAudioTrack } from "~/utils/tauri";
import { AUDIO_IMPORT_EXTENSIONS } from "./audio";
import { type AudioPickerMode, createAudioImportGuard } from "./audio-import";
import { useEditorContext } from "./context";
import { EditorButton } from "./ui";

const musicPreviewUrls = import.meta.glob<string>("../../assets/music/*.mp3", {
	eager: true,
	query: "?url",
	import: "default",
});

const sfxPreviewUrls = import.meta.glob<string>("../../assets/sfx/*.wav", {
	eager: true,
	query: "?url",
	import: "default",
});

const previewUrlById = new Map<string, string>([
	...Object.entries(musicPreviewUrls).map(([path, url]): [string, string] => {
		const file = path.split("/").pop() ?? "";
		return [file.replace(/\.mp3$/, ""), url];
	}),
	...Object.entries(sfxPreviewUrls).map(([path, url]): [string, string] => {
		const file = path.split("/").pop() ?? "";
		return [file.replace(/\.wav$/, ""), url];
	}),
]);

const makeLibraryResource = () =>
	createResource(() => commands.listAudioLibrary());

// Cached once for the app lifetime so reopening the picker (e.g. switching into
// "change track" mode) doesn't refetch and flash the loading skeleton.
let sharedLibrary: ReturnType<typeof makeLibraryResource> | undefined;

const useAudioLibrary = () => {
	if (!sharedLibrary)
		createRoot(() => {
			sharedLibrary = makeLibraryResource();
		});
	return sharedLibrary as ReturnType<typeof makeLibraryResource>;
};

const EQ_BARS = [
	{ delay: 0, duration: 0.9 },
	{ delay: 0.2, duration: 1.1 },
	{ delay: 0.35, duration: 0.8 },
	{ delay: 0.12, duration: 1.05 },
];

function EqualizerBars() {
	return (
		<div class="flex gap-[2px] items-end h-2.5">
			<For each={EQ_BARS}>
				{(bar) => (
					<span
						class="w-[2px] h-full rounded-full bg-ed-accent"
						style={{
							"transform-origin": "bottom",
							animation: `cap-audio-eq ${bar.duration}s ease-in-out ${bar.delay}s infinite`,
						}}
					/>
				)}
			</For>
		</div>
	);
}

export function AudioLibraryPanel(props: {
	mode: AudioPickerMode;
	onClose: () => void;
}) {
	const { project, projectActions } = useEditorContext();
	const [library] = useAudioLibrary();
	const [busyId, setBusyId] = createSignal<string | null>(null);
	const [uploading, setUploading] = createSignal(false);
	const [previewId, setPreviewId] = createSignal<string | null>(null);
	const [selectedCategory, setSelectedCategory] = createSignal<string | null>(
		null,
	);
	const [sfxPreset, setSfxPreset] = createSignal<
		"narration" | "demo" | "minimal"
	>("narration");
	const [generatingSfx, setGeneratingSfx] = createSignal(false);

	const isReplace = () => props.mode.type === "replace";
	const imports = createAudioImportGuard(
		() => props.mode,
		(index) => project.timeline?.audioSegments?.[index],
	);
	const pickerModeKey = createMemo(() =>
		props.mode.type === "replace"
			? `replace:${props.mode.index}`
			: `add:${props.mode.lane}`,
	);
	createEffect(
		on(
			pickerModeKey,
			() => {
				imports.invalidate();
				setBusyId(null);
				setUploading(false);
			},
			{ defer: true },
		),
	);

	type LibraryTrack = NonNullable<ReturnType<typeof library>>[number];

	const categories = createMemo(() => {
		const grouped = new Map<string, LibraryTrack[]>();
		for (const track of library.latest ?? []) {
			const list = grouped.get(track.category) ?? [];
			list.push(track);
			grouped.set(track.category, list);
		}
		return [...grouped.entries()];
	});

	createEffect(() => {
		if (selectedCategory() === null && categories().length > 0)
			setSelectedCategory(categories()[0][0]);
	});

	const activeTracks = createMemo(() => {
		const cat = selectedCategory();
		const list = categories();
		return (list.find(([c]) => c === cat) ?? list[0])?.[1] ?? [];
	});

	let previewAudio: HTMLAudioElement | null = null;

	const stopPreview = () => {
		if (previewAudio) {
			previewAudio.pause();
			previewAudio = null;
		}
		setPreviewId(null);
	};

	const togglePreview = (id: string) => {
		if (previewId() === id) {
			stopPreview();
			return;
		}
		stopPreview();
		const url = previewUrlById.get(id);
		if (!url) return;
		const audio = new Audio(url);
		audio.volume = 0.7;
		audio.addEventListener("ended", () => {
			if (previewId() === id) stopPreview();
		});
		audio.play().catch(() => {});
		previewAudio = audio;
		setPreviewId(id);
	};

	onCleanup(() => {
		imports.close();
		stopPreview();
	});

	const close = () => {
		imports.close();
		stopPreview();
		props.onClose();
	};
	const beginImport = () => {
		if (busyId() !== null || uploading()) return;
		const request = imports.begin();
		if (!request) close();
		return request;
	};
	const acceptsImport = (
		request: NonNullable<ReturnType<typeof imports.begin>>,
	) => {
		if (imports.canCommit(request)) return true;
		if (imports.isPending(request)) close();
		return false;
	};

	const commit = (
		request: NonNullable<ReturnType<typeof imports.begin>>,
		imported: ImportedAudioTrack,
	) => {
		if (!acceptsImport(request)) return;
		stopPreview();
		if (request.mode.type === "replace")
			projectActions.replaceAudioSegment(request.mode.index, imported);
		else projectActions.addAudioSegment(request.mode.lane, imported);
		close();
	};

	const addLibraryTrack = async (id: string) => {
		const request = beginImport();
		if (!request) return;
		setBusyId(id);
		try {
			commit(request, await commands.addAudioLibraryTrack(id));
		} catch (error) {
			if (!acceptsImport(request)) return;
			console.error("Failed to add audio track", error);
			toast.error(localize("Failed to add audio track"));
		} finally {
			if (imports.finish(request)) setBusyId(null);
		}
	};

	const generateAutoSfx = async () => {
		if (generatingSfx() || busyId() !== null || uploading()) return;
		const request = beginImport();
		if (!request) return;
		setGeneratingSfx(true);
		try {
			const result = await commands.generateProjectSfx(sfxPreset());
			if (!acceptsImport(request)) return;
			commit(request, result.track);
			toast.success(
				localize("已生成 {count} 条同步音效并加入时间线", {
					count: result.cueCount,
				}),
			);
			if (result.warnings.length > 0) {
				toast(result.warnings[0]);
			}
		} catch (error) {
			if (!acceptsImport(request)) return;
			toast.error(error instanceof Error ? error.message : String(error));
		} finally {
			if (imports.finish(request)) setGeneratingSfx(false);
		}
	};

	const uploadTrack = async () => {
		const request = beginImport();
		if (!request) return;
		setUploading(true);
		try {
			const selected = await open({
				multiple: false,
				filters: [{ name: "Audio", extensions: [...AUDIO_IMPORT_EXTENSIONS] }],
			});
			if (typeof selected !== "string" || !acceptsImport(request)) return;
			commit(request, await commands.importAudioTrackFile(selected));
		} catch (error) {
			if (!acceptsImport(request)) return;
			console.error("Failed to import audio file", error);
			toast.error(localize("Failed to import audio file"));
		} finally {
			if (imports.finish(request)) setUploading(false);
		}
	};

	return (
		<div class="flex flex-col gap-3.5">
			<div class="flex flex-row gap-2 items-center">
				<EditorButton onClick={close} leftIcon={<IconLucideCheck />}>
					{localize("Done")}
				</EditorButton>
				<span class="text-[13px] font-medium text-ed-text-1">
					{isReplace() ? localize("更换音频") : localize("添加音频")}
				</span>
			</div>

			<p class="text-xs leading-4 text-ed-text-3">
				{isReplace()
					? localize("为此片段更换音轨")
					: localize("为视频添加音乐、动效单音或一键生成同步音效轨")}
			</p>

			<Show when={!isReplace()}>
				<div class="jk-ed-card flex flex-col gap-2 p-2.5">
					<div class="flex items-center justify-between gap-2">
						<span class="text-xs font-medium text-ed-text-1">
							{localize("智能同步音效")}
						</span>
						<span class="text-[10px] text-ed-text-3">
							{localize("Click / Type / Select / Whoosh")}
						</span>
					</div>
					<div class="flex gap-1">
						{(
							[
								{ id: "narration", label: "人声讲解" },
								{ id: "demo", label: "纯演示" },
								{ id: "minimal", label: "极简" },
							] as const
						).map((preset) => (
							<button
								type="button"
								aria-pressed={sfxPreset() === preset.id}
								onClick={() => setSfxPreset(preset.id)}
								class="jk-ed-tile flex-1 h-6 text-[11px]"
							>
								{localize(preset.label)}
							</button>
						))}
					</div>
					<EditorButton
						disabled={generatingSfx() || busyId() !== null || uploading()}
						onClick={() => void generateAutoSfx()}
					>
						{generatingSfx()
							? localize("正在合成音效轨…")
							: localize("根据操作一键生成音效轨")}
					</EditorButton>
				</div>
			</Show>

			<Show when={categories().length > 0}>
				<div class="flex flex-wrap gap-1.5 items-center">
					<For each={categories()}>
						{([category]) => (
							<button
								type="button"
								aria-pressed={selectedCategory() === category}
								onClick={() => setSelectedCategory(category)}
								class="jk-ed-tile h-7 px-2.5 text-xs"
							>
								{localize(category)}
							</button>
						)}
					</For>
				</div>
			</Show>

			<div class="w-full border-t border-ed-line" />

			<Show
				when={!library.loading}
				fallback={
					<div class="grid grid-cols-3 gap-2">
						<For each={Array.from({ length: 6 })}>
							{() => (
								<div class="flex flex-col gap-1.5">
									<div class="rounded-lg aspect-square bg-ed-ctl animate-pulse" />
									<div class="w-2/3 h-2 rounded bg-ed-ctl animate-pulse" />
								</div>
							)}
						</For>
					</div>
				}
			>
				<div class="grid grid-cols-3 gap-2">
					<For each={activeTracks()}>
						{(track) => {
							const isBusy = () => busyId() === track.id;
							const isPreviewing = () => previewId() === track.id;
							return (
								<div class="flex flex-col gap-1 min-w-0">
									<div
										class={cx(
											"group/tile jk-ed-card overflow-hidden relative rounded-lg aspect-square transition-all duration-200",
											isPreviewing()
												? "border-ed-accent ring-1 ring-ed-accent"
												: "hover:border-ed-line-strong",
											isBusy() && "opacity-70",
										)}
									>
										<button
											type="button"
											class="absolute inset-0 w-full h-full"
											aria-label={
												isPreviewing()
													? localize("暂停试听")
													: localize("播放试听")
											}
											onClick={() => togglePreview(track.id)}
										>
											<Show when={!isPreviewing()}>
												<div class="flex absolute inset-0 justify-center items-center opacity-55 transition-opacity group-hover/tile:opacity-0">
													<IconLucideMusic2 class="size-4 text-ed-text-2" />
												</div>
											</Show>
											<div
												class={cx(
													"flex absolute inset-0 justify-center items-center transition-opacity",
													isPreviewing()
														? "opacity-100"
														: "opacity-0 group-hover/tile:opacity-100",
												)}
											>
												<span class="flex justify-center items-center rounded-full border shadow-sm backdrop-blur-sm transition-all duration-200 size-7 bg-black/55 border-white/20 text-white">
													<Show
														when={isPreviewing()}
														fallback={
															<IconLucidePlay class="translate-x-px size-3" />
														}
													>
														<IconLucidePause class="size-3" />
													</Show>
												</span>
											</div>
										</button>

										<Show when={isPreviewing()}>
											<div class="absolute top-1.5 left-1.5 pointer-events-none">
												<EqualizerBars />
											</div>
										</Show>

										<button
											type="button"
											aria-label={
												isReplace()
													? localize("使用此音轨")
													: localize("添加到时间线")
											}
											class={cx(
												"flex absolute top-1 right-1 justify-center items-center rounded-full border backdrop-blur-sm transition-all size-5",
												"opacity-0 group-hover/tile:opacity-100",
												isPreviewing() && "opacity-100",
												isBusy()
													? "bg-ed-accent border-ed-accent text-white"
													: "bg-black/50 border-white/20 text-white hover:bg-ed-accent hover:border-ed-accent",
											)}
											disabled={busyId() !== null || uploading()}
											onClick={(e) => {
												e.stopPropagation();
												addLibraryTrack(track.id);
											}}
										>
											<Show
												when={!isBusy()}
												fallback={
													<div class="rounded-full border-2 animate-spin size-2.5 border-white/40 border-t-white" />
												}
											>
												<Show
													when={isReplace()}
													fallback={<IconLucidePlus class="size-2.5" />}
												>
													<IconLucideRefreshCw class="size-2.5" />
												</Show>
											</Show>
										</button>
									</div>
									<span class="px-0.5 text-[10.5px] truncate text-ed-text-2">
										{track.name}
									</span>
								</div>
							);
						}}
					</For>
				</div>
			</Show>

			<button
				type="button"
				disabled={uploading() || busyId() !== null}
				onClick={uploadTrack}
				class="jk-ed-card flex flex-col gap-1.5 justify-center items-center p-4 w-full text-center border-dashed transition-colors hover:border-ed-line-strong disabled:opacity-60"
			>
				<span class="jk-ed-icon-tile mb-0.5 rounded-full size-9">
					<Show
						when={!uploading()}
						fallback={
							<div class="rounded-full border-2 animate-spin size-4 border-ed-line-strong border-t-ed-text-1" />
						}
					>
						<IconLucideUpload class="size-4" />
					</Show>
				</span>
				<span class="text-[13px] font-medium text-ed-text-1">
					{uploading() ? localize("正在导入…") : localize("导入本地音频")}
				</span>
				<span class="font-mono text-[10.5px] text-ed-text-3">
					MP3, WAV, M4A, OGG, FLAC, AAC
				</span>
			</button>
		</div>
	);
}
