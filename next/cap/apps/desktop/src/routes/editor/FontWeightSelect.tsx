import { Select as KSelect } from "@kobalte/core/select";
import { cx } from "cva";
import { t as localize } from "~/utils/i18n";
import IconCapChevronDown from "~icons/cap/chevron-down";
import IconCapCircleCheck from "~icons/cap/circle-check";
import { getTextWeightLabel, TEXT_WEIGHT_OPTIONS } from "./text-style";
import {
	Field,
	MenuItem,
	MenuItemList,
	PopperContent,
	topSlideAnimateClasses,
} from "./ui";

export function FontWeightSelect(props: {
	value: number;
	disabled?: boolean;
	triggerClass: string;
	onChange: (value: number) => void;
}) {
	return (
		<Field name={localize("Font Weight")} inline>
			<KSelect
				options={TEXT_WEIGHT_OPTIONS}
				optionValue="value"
				optionTextValue="label"
				value={{
					label: "Custom",
					value: props.value,
				}}
				onChange={(value) => {
					if (!value) return;
					props.onChange(value.value);
				}}
				disabled={props.disabled}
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
				<KSelect.Trigger class={props.triggerClass}>
					<KSelect.Value<{
						label: string;
						value: number;
					}> class="truncate">
						{(state) =>
							localize(
								state.selectedOption()?.label ??
									getTextWeightLabel(props.value),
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
	);
}
