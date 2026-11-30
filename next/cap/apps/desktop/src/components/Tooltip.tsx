import { Tooltip as KTooltip } from "@kobalte/core/tooltip";
import { type as ostype } from "@tauri-apps/plugin-os";
import { cx } from "cva";
import type { ComponentProps, JSX } from "solid-js";
import { markTooltipEscape } from "~/utils/tooltip-escape";

interface Props extends ComponentProps<typeof KTooltip> {
	content?: JSX.Element;
	childClass?: string;
	kbd?: string[];
}

type Os = "android" | "ios" | "linux" | "macos" | "windows";

const kbdSymbolModifier = (key: string, os: Os) => {
	if (os === "macos") {
		const symbols: Record<string, string> = {
			meta: "⌘",
			ctrl: "⌃",
			shift: "⇧",
			alt: "⌥",
		};
		return symbols[key] || key;
	}
	const labels: Record<string, string> = {
		meta: "Ctrl",
		ctrl: "Ctrl",
		shift: "Shift",
		alt: "Alt",
	};
	return labels[key] || key;
};

export default function Tooltip(props: Props) {
	const os = ostype();
	return (
		<KTooltip {...props} openDelay={props.openDelay ?? 200}>
			<KTooltip.Trigger class={cx(props.childClass)} as="div">
				{props.children}
			</KTooltip.Trigger>
			<KTooltip.Portal>
				<KTooltip.Content
					onEscapeKeyDown={markTooltipEscape}
					class="jk-menu-surface z-50 px-2.5 flex items-center py-1.5 text-xs font-medium text-ed-text-1 rounded-lg min-w-6 gap-1.5 text-center"
				>
					<span>{props.content}</span>
					{props.kbd && props.kbd.length > 0 && (
						<div class="flex items-center gap-1">
							{props.kbd?.map((kbd) => (
								<kbd class="py-0.5 px-[5px] font-mono text-[10px] font-semibold rounded-[5px] border border-ed-line bg-ed-ctl text-ed-text-1">
									{kbdSymbolModifier(kbd, os)}
								</kbd>
							))}
						</div>
					)}
					<KTooltip.Arrow size={14} />
				</KTooltip.Content>
			</KTooltip.Portal>
		</KTooltip>
	);
}
