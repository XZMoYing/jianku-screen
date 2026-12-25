import { Popover } from "@kobalte/core/popover";
import { batch } from "solid-js";
import { LayoutSettings } from "~/components/LayoutSettings";
import { NotchSettings } from "~/components/NotchSettings";
import { ColorCorrectionControls } from "~/routes/editor/ColorCorrectionSection";
import { normalizeColorCorrection } from "~/routes/editor/colorCorrection";
import { t as localize } from "~/utils/i18n";
import type { BackgroundConfiguration } from "~/utils/tauri";
import IconCapPadding from "~icons/cap/padding";
import { hasNoVisibleBackground, useScreenshotEditorContext } from "../context";
import { EditorButton } from "../ui";

export function PaddingPopover() {
	const {
		project,
		setProject,
		activePopover,
		setActivePopover,
		projectHistory,
	} = useScreenshotEditorContext();

	const handleLayoutChange = (patch: Partial<BackgroundConfiguration>) => {
		const value = patch.padding ?? 0;
		projectHistory.push();
		batch(() => {
			if (
				value > 0 &&
				hasNoVisibleBackground(
					project.background.source as {
						type: string;
						path?: string | null;
						alpha?: number;
					},
				)
			) {
				setProject("background", "source", {
					type: "color",
					value: [255, 255, 255],
					alpha: 255,
				});
			}
			setProject("background", patch);
		});
	};

	return (
		<Popover
			placement="bottom-start"
			open={activePopover() === "padding"}
			onOpenChange={(open) => {
				if (!open && activePopover() === "padding") setActivePopover(null);
			}}
		>
			<Popover.Anchor
				as={EditorButton}
				onClick={() =>
					setActivePopover(activePopover() === "padding" ? null : "padding")
				}
				leftIcon={<IconCapPadding class="size-4" />}
				aria-label={localize("Layout")}
				tooltipText={localize("Layout")}
				kbd={["P"]}
			/>
			<Popover.Portal>
				<Popover.Content class="jk-menu-surface z-50 w-[360px] max-h-[75vh] overflow-y-auto rounded-xl border border-gray-3 bg-gray-1 shadow-xl p-4">
					<div class="flex flex-col gap-2">
						<span class="text-xs font-medium text-gray-11">
							{localize("Layout")}
						</span>
						<LayoutSettings
							still
							background={project.background}
							aspectRatio={project.aspectRatio}
							onAspectRatio={(ratio) => {
								projectHistory.push();
								setProject("aspectRatio", ratio);
							}}
							onChange={handleLayoutChange}
							motionBlur={0}
							onMotionBlur={() => {}}
						/>
						<NotchSettings
							notch={project.background.notch}
							base={{
								x: 0.4384920634920635,
								width: 0.12235449735449735,
								height: 0.032586558044806514,
							}}
							onChange={(notch) => handleLayoutChange({ notch })}
						/>
						<ColorCorrectionControls
							target="screen"
							value={normalizeColorCorrection(project.colorCorrection)}
							onChange={(value) => {
								projectHistory.push();
								setProject("colorCorrection", value);
							}}
						/>
					</div>
				</Popover.Content>
			</Popover.Portal>
		</Popover>
	);
}
