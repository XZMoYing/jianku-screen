import { Select as KSelect } from "@kobalte/core/select";
import { createSignal, Show } from "solid-js";
import { MotionText } from "~/components/MotionText";
import Tooltip from "~/components/Tooltip";
import { t as localize } from "~/utils/i18n";
import type { AspectRatio } from "~/utils/tauri";
import { useEditorContext } from "./context";
import { ASPECT_RATIO_OPTIONS, ASPECT_RATIOS } from "./projectConfig";
import {
	EditorButton,
	MenuItem,
	MenuItemList,
	PopperContent,
	topLeftAnimateClasses,
} from "./ui";

function AspectRatioSelect() {
	const { project, setProject } = useEditorContext();
	const [open, setOpen] = createSignal(false);
	let triggerSelect: HTMLDivElement | undefined;

	return (
		<Tooltip content={localize("画面比例")}>
			<KSelect<AspectRatio | "auto">
				open={open()}
				onOpenChange={setOpen}
				ref={triggerSelect}
				value={project.aspectRatio ?? "auto"}
				onChange={(v) => {
					if (v === null) return;
					setProject("aspectRatio", v === "auto" ? null : v);
				}}
				defaultValue="auto"
				options={ASPECT_RATIO_OPTIONS}
				multiple={false}
				itemComponent={(props) => {
					const item = () =>
						props.item.rawValue === "auto"
							? null
							: ASPECT_RATIOS[props.item.rawValue];

					return (
						<MenuItem<typeof KSelect.Item> as={KSelect.Item} item={props.item}>
							<KSelect.ItemLabel class="flex-1">
								{props.item.rawValue === "auto"
									? localize("适合屏幕")
									: localize(ASPECT_RATIOS[props.item.rawValue].name)}
								<Show when={item()}>
									{(item) => (
										<span class="text-ed-text-3">
											{"⋅"}
											{item().ratio[0]}:{item().ratio[1]}
										</span>
									)}
								</Show>
							</KSelect.ItemLabel>
							<KSelect.ItemIndicator class="ml-auto">
								<IconCapCircleCheck />
							</KSelect.ItemIndicator>
						</MenuItem>
					);
				}}
				sameWidth={false}
				placement="bottom-start"
				gutter={6}
			>
				<EditorButton<typeof KSelect.Trigger>
					as={KSelect.Trigger}
					variant="text"
					leftIcon={<IconCapLayout />}
					rightIcon={
						<KSelect.Icon>
							<IconCapChevronDown />
						</KSelect.Icon>
					}
				>
					<KSelect.Value<AspectRatio | "auto">>
						{(state) => {
							const text = () => {
								const option = state.selectedOption();
								return option === "auto"
									? localize("适合屏幕")
									: localize(ASPECT_RATIOS[option].name);
							};
							return (
								<span class="max-[1200px]:hidden">
									<MotionText text={text()} />
								</span>
							);
						}}
					</KSelect.Value>
				</EditorButton>
				<KSelect.Portal>
					<PopperContent<typeof KSelect.Content>
						as={KSelect.Content}
						class={topLeftAnimateClasses}
					>
						<MenuItemList<typeof KSelect.Listbox>
							as={KSelect.Listbox}
							class="w-60 max-h-80 overflow-y-auto"
						/>
					</PopperContent>
				</KSelect.Portal>
			</KSelect>
		</Tooltip>
	);
}

export default AspectRatioSelect;
