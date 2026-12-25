import { Popover } from "@kobalte/core/popover";
import { convertFileSrc } from "@tauri-apps/api/core";
import { createResource, Show } from "solid-js";
import { CursorSettings } from "~/components/CursorSettings";
import { t as localize } from "~/utils/i18n";
import { isProjectPath } from "~/utils/project-files";
import IconPointer from "~icons/lucide/mouse-pointer-click";
import { useScreenshotEditorContext } from "../context";
import { EditorButton } from "../ui";

export function CursorPopover() {
	const {
		project,
		setProject,
		projectHistory,
		activePopover,
		setActivePopover,
		editorInstance,
	} = useScreenshotEditorContext();
	const [pointerImage] = createResource(
		() => editorInstance()?.path,
		async (path) => {
			const dir = isProjectPath(path)
				? path
				: path.replace(/[\\/][^\\/]+$/, "");
			if (!isProjectPath(dir)) return;
			const image = new Image();
			image.src = convertFileSrc(`${dir}/content/screenshot-cursor.png`);
			try {
				await image.decode();
				return image.src;
			} catch {
				return undefined;
			}
		},
	);
	return (
		<Popover
			placement="bottom"
			open={activePopover() === "cursor"}
			onOpenChange={(open) => {
				if (!open && activePopover() === "cursor") setActivePopover(null);
			}}
		>
			<Popover.Anchor
				as={EditorButton}
				onClick={() =>
					setActivePopover(activePopover() === "cursor" ? null : "cursor")
				}
				leftIcon={<IconPointer class="size-4" />}
				aria-label={localize("光标")}
				tooltipText={localize("光标")}
			/>
			<Popover.Portal>
				<Popover.Content class="jk-menu-surface z-50 w-[340px] max-h-[75vh] overflow-y-auto rounded-xl border border-gray-3 bg-gray-1 shadow-xl p-4 text-xs">
					<Show
						when={pointerImage()}
						fallback={<span>{localize("这张截图没有记录光标")}</span>}
					>
						<CursorSettings
							still
							cursor={project.cursor}
							recordedImage={pointerImage()}
							onChange={(patch) => {
								projectHistory.push();
								setProject("cursor", patch);
							}}
						/>
					</Show>
				</Popover.Content>
			</Popover.Portal>
		</Popover>
	);
}
