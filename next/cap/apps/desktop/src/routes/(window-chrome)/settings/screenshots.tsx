import { Button } from "@cap/ui-solid";
import {
	createQuery,
	queryOptions,
	useQueryClient,
} from "@tanstack/solid-query";
import { convertFileSrc } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { remove } from "@tauri-apps/plugin-fs";
import { createEffect, createMemo, createSignal, For, Show } from "solid-js";
import toast from "solid-toast";
import { TooltipIconButton } from "~/components/TooltipIconButton";
import { Input } from "~/routes/editor/ui";
import { copyScreenshot } from "~/routes/screenshot-editor/copyScreenshot";
import { trackEvent } from "~/utils/analytics";
import { createTauriEventListener } from "~/utils/createEventListener";
import { t as localize } from "~/utils/i18n";
import { importImageFromPicker, showImportError } from "~/utils/importMedia";
import { commands, events, type RecordingMeta } from "~/utils/tauri";

import IconCapTrash from "~icons/cap/trash";
import IconLucideCopy from "~icons/lucide/copy";
import IconLucideEdit from "~icons/lucide/edit";
import IconLucideFolder from "~icons/lucide/folder";
import IconLucideImport from "~icons/lucide/import";
import IconLucideLink from "~icons/lucide/link";
import IconLucideSearch from "~icons/lucide/search";
import { Section, SettingsPageContent } from "./Setting";

type Screenshot = RecordingMeta & {
	path: string;
};

const PAGE_SIZE = 20;

const screenshotsQuery = queryOptions<Screenshot[]>({
	queryKey: ["screenshots"],
	queryFn: async () => {
		const result = await commands.listScreenshots().catch(() => [] as const);
		return result.map(([path, meta]) => ({ ...meta, path }));
	},
	reconcile: "path",
});

export default function Screenshots() {
	const [search, setSearch] = createSignal("");
	const trimmedSearch = createMemo(() => search().trim());
	const normalizedSearch = createMemo(() => trimmedSearch().toLowerCase());
	const [visibleCount, setVisibleCount] = createSignal(PAGE_SIZE);

	const screenshots = createQuery(() => screenshotsQuery);

	createTauriEventListener(events.newScreenshotAdded, () =>
		screenshots.refetch(),
	);

	createEffect(() => {
		trimmedSearch();
		setVisibleCount(PAGE_SIZE);
	});

	const filteredScreenshots = createMemo(() => {
		const data = screenshots.data ?? [];
		const query = normalizedSearch();
		if (!query) return data;
		return data.filter((screenshot) =>
			screenshot.pretty_name.toLowerCase().includes(query),
		);
	});

	const visibleScreenshots = createMemo(() => {
		const items = filteredScreenshots();
		if (normalizedSearch()) return items;
		return items.slice(0, visibleCount());
	});

	const hasMoreScreenshots = createMemo(
		() => !normalizedSearch() && filteredScreenshots().length > visibleCount(),
	);

	const emptyMessage = createMemo(() => {
		const prefix = trimmedSearch() ? "No matching" : "No";
		return `${prefix} screenshots`;
	});

	const handleScreenshotClick = (screenshot: Screenshot) => {
		trackEvent("screenshot_view_clicked");
		// events.newScreenshotAdded.emit({ path: screenshot.path });
		commands.showWindow({
			ScreenshotEditor: {
				path: screenshot.path,
			},
		});
	};

	const handleOpenEditor = (path: string) => {
		trackEvent("screenshot_editor_clicked");
		commands.showWindow({
			ScreenshotEditor: {
				path,
			},
		});
	};

	const handleOpenFolder = (path: string) => {
		trackEvent("screenshot_folder_clicked");
		commands.openFilePath(path);
	};

	const handleCopyImageToClipboard = (path: string) => {
		trackEvent("screenshot_copy_clicked");
		void copyScreenshot(path)
			.then(() => toast.success(localize("Screenshot copied to clipboard")))
			.catch(() => toast.error(localize("Failed to copy screenshot")));
	};

	const handleCreateShareableLink = () => {
		trackEvent("screenshot_share_clicked");
		toast(localize("在线分享功能敬请期待"));
	};

	const handleImportImage = async () => {
		try {
			await importImageFromPicker();
		} catch (e) {
			console.error("Failed to import image:", e);
			await showImportError("image", e);
		}
	};

	return (
		<div class="cap-settings-page flex relative flex-col w-full h-full custom-scroll">
			<SettingsPageContent class="max-w-none space-y-4">
				<Section
					title={localize("Screenshots")}
					description={localize("Manage your screenshots and perform actions.")}
					right={
						<Button
							variant="gray"
							size="sm"
							class="h-[36px] px-3 shrink-0 flex items-center gap-1.5"
							onClick={handleImportImage}
						>
							<IconLucideImport class="size-3.5" />
							<span>{localize("Import image")}</span>
						</Button>
					}
				>
					<Show
						when={screenshots.data && screenshots.data.length > 0}
						fallback={
							<div class="flex flex-1 items-center justify-center">
								<p class="text-center text-(--text-tertiary)">
									{localize("No screenshots found")}
								</p>
							</div>
						}
					>
						<div class="flex flex-col gap-3 pb-4 w-full border-b border-gray-2">
							<div class="relative w-full max-w-[260px] h-[36px] flex items-center">
								<IconLucideSearch class="absolute left-2 top-1/2 -translate-y-1/2 pointer-events-none size-3 text-gray-10" />
								<Input
									type="search"
									class="py-2 pl-6 h-full w-full"
									value={search()}
									onInput={(event) => setSearch(event.currentTarget.value)}
									onKeyDown={(event) => {
										if (event.key === "Escape" && search()) {
											event.preventDefault();
											setSearch("");
										}
									}}
									placeholder={localize("Search")}
									autoCapitalize="off"
									autocorrect="off"
									autocomplete="off"
									spellcheck={false}
									aria-label={localize("Search screenshots")}
								/>
							</div>
						</div>

						<div class="flex relative flex-col flex-1 mt-4 rounded-xl border custom-scroll bg-gray-2 border-gray-3">
							<Show when={filteredScreenshots().length === 0}>
								<p class="text-center text-(--text-tertiary) absolute flex items-center justify-center w-full h-full">
									{emptyMessage()}
								</p>
							</Show>
							<ul class="flex flex-col w-full text-(--text-primary)">
								<For each={visibleScreenshots()}>
									{(screenshot) => (
										<ScreenshotItem
											screenshot={screenshot}
											onClick={() => handleScreenshotClick(screenshot)}
											onOpenEditor={() => handleOpenEditor(screenshot.path)}
											onOpenFolder={() => handleOpenFolder(screenshot.path)}
											onCopyImageToClipboard={() =>
												handleCopyImageToClipboard(screenshot.path)
											}
											onCreateShareableLink={handleCreateShareableLink}
											isSharing={false}
											shareTooltipText={localize("在线分享功能敬请期待")}
										/>
									)}
								</For>
							</ul>
							<Show when={hasMoreScreenshots()}>
								<div class="flex justify-center p-3 border-t border-gray-3">
									<Button
										variant="gray"
										size="sm"
										onClick={() =>
											setVisibleCount((count) =>
												Math.min(
													count + PAGE_SIZE,
													filteredScreenshots().length,
												),
											)
										}
									>
										{localize("Load more")}
									</Button>
								</div>
							</Show>
						</div>
					</Show>
				</Section>
			</SettingsPageContent>
		</div>
	);
}

function ScreenshotItem(props: {
	screenshot: Screenshot;
	onClick: () => void;
	onOpenEditor: () => void;
	onOpenFolder: () => void;
	onCopyImageToClipboard: () => void;
	onCreateShareableLink: () => void;
	isSharing: boolean;
	shareTooltipText: string;
}) {
	const [imageExists, setImageExists] = createSignal(true);
	const queryClient = useQueryClient();

	return (
		<li
			onClick={props.onClick}
			class="flex flex-row justify-between p-3 not-last:border-b not-last:border-gray-3 items-center w-full hover:bg-gray-3 transition-colors duration-200"
		>
			<div class="flex gap-5 items-center">
				<Show
					when={imageExists()}
					fallback={<div class="mr-4 rounded-sm bg-gray-10 size-11" />}
				>
					<img
						class="object-cover rounded-sm size-12"
						alt={localize("Screenshot thumbnail")}
						src={convertFileSrc(props.screenshot.path)}
						onError={() => setImageExists(false)}
					/>
				</Show>
				<div class="flex flex-col gap-2">
					<span>{props.screenshot.pretty_name}</span>
				</div>
			</div>
			<div class="flex gap-2 items-center">
				<TooltipIconButton
					tooltipText={localize("Open folder")}
					onClick={props.onOpenFolder}
				>
					<IconLucideFolder class="size-4" />
				</TooltipIconButton>

				<TooltipIconButton
					tooltipText={localize("Open in editor")}
					onClick={props.onOpenEditor}
				>
					<IconLucideEdit class="size-4" />
				</TooltipIconButton>

				<TooltipIconButton
					tooltipText={localize("Copy image")}
					onClick={props.onCopyImageToClipboard}
				>
					<IconLucideCopy class="size-4" />
				</TooltipIconButton>

				<TooltipIconButton
					tooltipText={props.shareTooltipText}
					onClick={props.onCreateShareableLink}
					disabled={props.isSharing}
				>
					<IconLucideLink class="size-4" />
				</TooltipIconButton>

				<TooltipIconButton
					tooltipText={localize("Delete")}
					onClick={async () => {
						if (!(await ask(localize("确定要删除这张截图吗？")))) return;
						const parent = props.screenshot.path.replace(/[/\\][^/\\]+$/, "");
						await remove(parent, { recursive: true });

						queryClient.invalidateQueries({ queryKey: ["screenshots"] });
					}}
				>
					<IconCapTrash class="size-4" />
				</TooltipIconButton>
			</div>
		</li>
	);
}
