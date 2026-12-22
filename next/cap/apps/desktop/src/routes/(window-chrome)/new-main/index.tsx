import { Button } from "@cap/ui-solid";
import {
	createMutation,
	queryOptions,
	useQuery,
	useQueryClient,
} from "@tanstack/solid-query";
import { Channel } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { getAllWebviewWindows } from "@tauri-apps/api/webviewWindow";
import {
	currentMonitor,
	getCurrentWindow,
	LogicalSize,
	PhysicalPosition,
} from "@tauri-apps/api/window";
import * as dialog from "@tauri-apps/plugin-dialog";
import { type as ostype } from "@tauri-apps/plugin-os";
import * as shell from "@tauri-apps/plugin-shell";
import { cx } from "cva";
import {
	type Accessor,
	createEffect,
	createMemo,
	createSignal,
	For,
	on,
	onCleanup,
	onMount,
	Show,
	Suspense,
} from "solid-js";
import { createStore, produce, reconcile } from "solid-js/store";
import toast from "solid-toast";
import CaptureAppearance from "~/components/CaptureAppearance";
import CaptureStage from "~/components/CaptureStage";
import {
	MotionGroup,
	MotionPanel,
	MotionPresence,
	MotionSwitch,
} from "~/components/InterfaceMotion";
import { LeicaSeedDots, LeicaThemeToggle } from "~/components/LeicaSeedDots";
import { MainWindowPinButton } from "~/components/MainWindowPinButton";
import MobileRecorder from "~/components/MobileRecorder";
import Mode from "~/components/Mode";
import { MotionText } from "~/components/MotionText";
import { RecoveryToast } from "~/components/RecoveryToast";
import WindowCaptureOptions from "~/components/WindowCaptureOptions";
import WorkspaceLayout from "~/components/WorkspaceLayout";
import { EditorButton, Input } from "~/routes/editor/ui";
import Presentation from "~/routes/presentation";
import { generalSettingsStore, recordingSettingsStore } from "~/store";
import { createSignInMutation } from "~/utils/auth";
import { createTauriEventListener } from "~/utils/createEventListener";
import {
	type CameraWithDetails,
	createStableDevicesQuery,
	type MicrophoneWithDetails,
} from "~/utils/devices";
import { hideCurrentWindow } from "~/utils/hide-window";
import { t as localize } from "~/utils/i18n";
import {
	importImageFromPicker,
	importVideoFromPicker,
	showImportError,
} from "~/utils/importMedia";
import {
	createCameraMutation,
	createCleanCaptureQuery,
	createCurrentRecordingQuery,
	createMicrophoneMutation,
	getEditorRecordingTarget,
	getPermissions,
	listDisplaysWithThumbnails,
	listRecordings,
	listScreens,
	listWindows,
	listWindowsWithThumbnails,
	revealRecordingWindow,
} from "~/utils/queries";
import {
	displayRecordingName,
	isRecordingStartCancelled,
	recordingMetaNeedsRecovery,
	recordingOpenErrorMessage,
	runRecordingStopRequest,
} from "~/utils/recording";
import type { CaptureStyle } from "~/utils/tauri";
import {
	type CaptureDisplay,
	type CaptureDisplayWithThumbnail,
	type CaptureWindow,
	type CaptureWindowWithThumbnail,
	commands,
	type DeviceOrModelID,
	events,
	type OSPermissionsCheck,
	type PresentationStatus,
	type RecordingTargetMode,
	type ScreenCaptureTarget,
	type UploadProgress,
} from "~/utils/tauri";
import { openTeleprompter } from "~/utils/teleprompter";
import IconLucideAppWindowMac from "~icons/lucide/app-window-mac";
import IconLucideArrowLeft from "~icons/lucide/arrow-left";
import IconLucideChevronDown from "~icons/lucide/chevron-down";
import IconLucideFolderOpen from "~icons/lucide/folder-open";
import IconLucideImage from "~icons/lucide/image";
import IconLucideImport from "~icons/lucide/import";
import IconLucidePresentation from "~icons/lucide/presentation";
import IconLucideScanText from "~icons/lucide/scan-text";
import IconLucideSearch from "~icons/lucide/search";
import IconLucideSettings from "~icons/lucide/settings";
import IconLucideSquarePlay from "~icons/lucide/square-play";
import IconLucideVideo from "~icons/lucide/video";
import IconMaterialSymbolsScreenshotFrame2Rounded from "~icons/material-symbols/screenshot-frame-2-rounded";
import IconMdiMonitor from "~icons/mdi/monitor";
import { WindowChromeHeader } from "../Context";
import {
	RecordingOptionsProvider,
	useRecordingOptions,
} from "../OptionsContext";
import CameraSelect from "./CameraSelect";
import MicrophoneSelect from "./MicrophoneSelect";
import ModeInfoPanel from "./ModeInfoPanel";
import SystemAudio from "./SystemAudio";
import type { RecordingWithPath, ScreenshotWithPath } from "./TargetCard";
import TargetDropdownButton from "./TargetDropdownButton";
import TargetMenuGrid from "./TargetMenuGrid";
import TargetTypeButton from "./TargetTypeButton";
import useRequestPermission from "./useRequestPermission";
import { getPostResizeWindowPosition } from "./window-geometry";
import {
	createWorkspaceModeChange,
	type WorkspaceMode,
} from "./workspace-mode";
import { runWorkspaceSmoke } from "./workspace-smoke";

const MAIN_WINDOW_SIZE = { width: 860, height: 740 } as const;
const MAIN_WINDOW_SCREEN_PADDING = 12;
const CAPTURE_LIST_STALE_TIME = 5_000;
const CAPTURE_LIST_GC_TIME = 60_000;
const CAPTURE_THUMBNAIL_STALE_TIME = 10_000;
const CAPTURE_THUMBNAIL_GC_TIME = 60_000;

async function restoreCameraWhenPermitted(
	check: () => Promise<OSPermissionsCheck>,
	isCurrent: () => boolean,
	restore: () => Promise<unknown>,
) {
	const { camera } = await check();
	if (isCurrent() && (camera === "granted" || camera === "notNeeded")) {
		await restore();
	}
}

const findCamera = (cameras: CameraWithDetails[], id: DeviceOrModelID) => {
	return cameras.find((c) => {
		if (!id) return false;
		return "DeviceID" in id
			? id.DeviceID === c.device_id
			: id.ModelID === c.model_id;
	});
};

const findMicrophone = (microphones: MicrophoneWithDetails[], name: string) =>
	microphones.find((microphone) => microphone.name === name);

type WindowListItem = Pick<
	CaptureWindow,
	"id" | "owner_name" | "name" | "bounds" | "refresh_rate"
>;

type CameraDeviceSettings = {
	width?: number;
	height?: number;
	frameRate?: number;
};

type MicrophoneDeviceSettings = {
	sampleRate?: number;
	channels?: number;
};

type RecordingDeviceSettingsStore = {
	cameraDeviceSettings?: Record<string, CameraDeviceSettings>;
	microphoneDeviceSettings?: Record<string, MicrophoneDeviceSettings>;
};

const listScreenshotsQuery = queryOptions<ScreenshotWithPath[]>({
	queryKey: ["screenshots"],
	queryFn: async () => {
		const result = await commands.listScreenshots().catch(() => [] as const);

		return result.map(
			([path, meta]) => ({ ...meta, path }) as ScreenshotWithPath,
		);
	},
	staleTime: 5_000,
	reconcile: (old, next) => reconcile(next)(old),
	initialData: [],
	initialDataUpdatedAt: 0,
});

async function resizeMainWindow() {
	const currentWindow = getCurrentWindow();
	const [physicalSize, outerSize, scaleFactor, physicalPosition, monitor] =
		await Promise.all([
			currentWindow.innerSize(),
			currentWindow.outerSize(),
			currentWindow.scaleFactor(),
			currentWindow.outerPosition().catch(() => null),
			currentMonitor().catch(() => null),
		]);
	const frameWidth = Math.max(
		0,
		(outerSize.width - physicalSize.width) / scaleFactor,
	);
	const frameHeight = Math.max(
		0,
		(outerSize.height - physicalSize.height) / scaleFactor,
	);
	const { width: targetWidth, height: targetHeight } = MAIN_WINDOW_SIZE;
	const startWidth = physicalSize.width / scaleFactor;
	const startHeight = physicalSize.height / scaleFactor;
	const widthDelta = targetWidth - startWidth;
	const heightDelta = targetHeight - startHeight;

	if (Math.abs(widthDelta) > 0.5 || Math.abs(heightDelta) > 0.5) {
		await currentWindow.setSize(new LogicalSize(targetWidth, targetHeight));
	}

	if (monitor && physicalPosition) {
		// AppKit keeps the bottom edge fixed while growing an NSWindow, so restore
		// the intended top-left position only after the resize finishes.
		const positionAfterResize = await currentWindow
			.outerPosition()
			.catch(() => null);
		if (!positionAfterResize) return;

		const targetPosition = getPostResizeWindowPosition(
			physicalPosition,
			positionAfterResize,
			{
				width: (targetWidth + frameWidth) * scaleFactor,
				height: (targetHeight + frameHeight) * scaleFactor,
			},
			monitor.workArea,
			MAIN_WINDOW_SCREEN_PADDING * scaleFactor,
		);
		if (!targetPosition) return;

		await currentWindow
			.setPosition(
				new PhysicalPosition(
					Math.round(targetPosition.x),
					Math.round(targetPosition.y),
				),
			)
			.catch(() => undefined);
	}
}

const recordingDeviceSettingsStore = recordingSettingsStore as unknown as {
	get: () => Promise<RecordingDeviceSettingsStore | undefined>;
	set: (value?: Partial<RecordingDeviceSettingsStore>) => Promise<void>;
	createQuery: () => ReturnType<typeof recordingSettingsStore.createQuery>;
};

const cameraSettingsKeys = (camera: CameraWithDetails) => [
	`device:${camera.device_id}`,
	...(camera.model_id ? [`model:${camera.model_id}`] : []),
];

const formatCameraSetting = (format: CameraDeviceSettings) => {
	const size =
		format.width && format.height ? `${format.width}×${format.height}` : "Auto";
	const rate = format.frameRate ? `${Math.round(format.frameRate)}fps` : "Auto";
	return `${size} @ ${rate}`;
};

const formatMicrophoneSetting = (setting: MicrophoneDeviceSettings) => {
	const rate = setting.sampleRate ? `${setting.sampleRate / 1000}kHz` : "Auto";
	const channels =
		setting.channels === 1
			? "Mono"
			: setting.channels === 2
				? "Stereo"
				: setting.channels
					? `${setting.channels}ch`
					: "Auto";
	return `${rate} ${channels}`;
};

const isHighCameraSetting = (setting: CameraDeviceSettings) =>
	(setting.width ?? 0) >= 3840 ||
	(setting.height ?? 0) >= 2160 ||
	(setting.frameRate ?? 0) > 30;

const isHighMicrophoneSetting = (setting: MicrophoneDeviceSettings) =>
	(setting.sampleRate ?? 0) > 48_000 || (setting.channels ?? 0) > 2;

const createWindowSignature = (
	list?: readonly WindowListItem[],
): string | undefined => {
	if (!list) return undefined;

	return list
		.map((item) => {
			const { position, size } = item.bounds;
			return [
				item.id,
				item.owner_name,
				item.name,
				position.x,
				position.y,
				size.width,
				size.height,
				item.refresh_rate,
			].join(":");
		})
		.join("|");
};

type DisplayListItem = Pick<CaptureDisplay, "id" | "name" | "refresh_rate">;

const createDisplaySignature = (
	list?: readonly DisplayListItem[],
): string | undefined => {
	if (!list) return undefined;

	return list
		.map((item) => [item.id, item.name, item.refresh_rate].join(":"))
		.join("|");
};

type IdleWindow = typeof window & {
	requestIdleCallback?: (
		callback: IdleRequestCallback,
		options?: IdleRequestOptions,
	) => number;
	cancelIdleCallback?: (handle: number) => void;
};

type TargetMenuPanelProps =
	| {
			variant: "display";
			targets?: CaptureDisplayWithThumbnail[];
			onSelect: (target: CaptureDisplayWithThumbnail) => void;
	  }
	| {
			variant: "window";
			targets?: CaptureWindowWithThumbnail[];
			onSelect: (target: CaptureWindowWithThumbnail) => void;
	  }
	| {
			variant: "recording";
			targets?: RecordingWithPath[];
			onSelect: (target: RecordingWithPath) => void;
			onViewAll: () => void;
			uploadProgress?: Record<string, number>;
			reuploadingPaths?: Set<string>;
			onReupload?: (path: string) => void;
			onRefetch?: () => void;
	  }
	| {
			variant: "screenshot";
			targets?: ScreenshotWithPath[];
			onSelect: (target: ScreenshotWithPath) => void;
			onViewAll: () => void;
	  }
	| {
			variant: "camera";
			targets?: CameraWithDetails[];
			selectedTarget: CameraWithDetails | null;
			onSelect: (target: CameraWithDetails | null) => void;
			permissions?: OSPermissionsCheck;
			deviceSettings?: RecordingDeviceSettingsStore;
			onCameraSettingsChange: (
				camera: CameraWithDetails,
				settings: CameraDeviceSettings,
			) => void;
			compatibilityStudioMode: boolean;
			initialSettingsTarget?: CameraWithDetails | null;
	  }
	| {
			variant: "microphone";
			targets?: MicrophoneWithDetails[];
			selectedTarget: MicrophoneWithDetails | null;
			onSelect: (target: MicrophoneWithDetails | null) => void;
			permissions?: OSPermissionsCheck;
			deviceSettings?: RecordingDeviceSettingsStore;
			onMicrophoneSettingsChange: (
				key: string,
				settings: MicrophoneDeviceSettings,
			) => void;
			compatibilityStudioMode: boolean;
			initialSettingsTarget?: MicrophoneWithDetails | null;
	  };

type SharedTargetMenuProps = {
	isLoading: boolean;
	errorMessage?: string;
	disabled: boolean;
	onBack: () => void;
};

type DeviceListPanelProps =
	| {
			variant: "camera";
			targets: CameraWithDetails[];
			selectedTarget: CameraWithDetails | null;
			onSelect: (target: CameraWithDetails | null) => void;
			onSettingsRequested: (target: CameraWithDetails) => void;
			isLoading?: boolean;
			errorMessage?: string;
			disabled?: boolean;
			emptyMessage?: string;
			permissions?: OSPermissionsCheck;
			deviceSettings?: RecordingDeviceSettingsStore;
	  }
	| {
			variant: "microphone";
			targets: MicrophoneWithDetails[];
			selectedTarget: MicrophoneWithDetails | null;
			onSelect: (target: MicrophoneWithDetails | null) => void;
			onSettingsRequested: (target: MicrophoneWithDetails) => void;
			isLoading?: boolean;
			errorMessage?: string;
			disabled?: boolean;
			emptyMessage?: string;
			permissions?: OSPermissionsCheck;
			deviceSettings?: RecordingDeviceSettingsStore;
	  };

function CameraListItem(props: {
	camera: CameraWithDetails;
	isSelected: boolean;
	isFocused: boolean;
	disabled?: boolean;
	onSelect: () => void;
	onSettings: () => void;
	ref?: (el: HTMLButtonElement) => void;
	settingsLabel?: string;
}) {
	const formatDetails = () => {
		if (props.settingsLabel) return props.settingsLabel;
		if (!props.camera.bestFormat) return null;
		const { width, height, frameRate } = props.camera.bestFormat;
		return `${width}×${height} @ ${Math.round(frameRate)}fps`;
	};

	return (
		<div
			class={cx(
				"group flex items-stretch rounded-lg text-sm outline-hidden overflow-hidden transition-colors",
				props.isSelected
					? "bg-[var(--jk-graphite)] text-[var(--jk-on-graphite)]"
					: props.isFocused
						? "bg-gray-5 text-gray-12"
						: "hover:bg-gray-4 text-gray-12",
				props.disabled && "opacity-50 cursor-not-allowed",
			)}
		>
			<button
				ref={props.ref}
				type="button"
				disabled={props.disabled}
				onClick={props.onSelect}
				class="flex flex-col gap-0.5 px-3 py-2.5 min-w-0 flex-1 text-left outline-none"
			>
				<div class="flex items-center gap-3 w-full">
					<IconCapCamera class="size-4 shrink-0" />
					<span class="truncate flex-1">{props.camera.display_name}</span>
					<Show when={props.isSelected}>
						<IconLucideCheck class="size-4 shrink-0" />
					</Show>
				</div>
				<Show when={formatDetails()}>
					{(details) => (
						<span
							class={cx(
								"text-[11px] pl-7 truncate max-w-full",
								props.isSelected ? "text-white/70" : "text-gray-10",
							)}
						>
							{details()}
						</span>
					)}
				</Show>
			</button>
			<button
				type="button"
				disabled={props.disabled}
				title={localize("Device settings")}
				aria-label={localize("Device settings")}
				onPointerDown={(event) => event.stopPropagation()}
				onClick={(event) => {
					event.preventDefault();
					event.stopPropagation();
					props.onSettings();
				}}
				class={cx(
					"relative w-10 shrink-0 flex items-center justify-center outline-none transition-colors before:absolute before:inset-y-1.5 before:left-0 before:w-px",
					props.isSelected
						? "text-white/80 hover:text-white hover:bg-white/10 before:bg-white/20"
						: "text-gray-10 hover:text-gray-12 hover:bg-gray-5 before:bg-gray-6",
				)}
			>
				<IconLucideSettings class="size-4" />
			</button>
		</div>
	);
}

function MicrophoneListItem(props: {
	mic: MicrophoneWithDetails;
	isSelected: boolean;
	isFocused: boolean;
	disabled?: boolean;
	onSelect: () => void;
	onSettings: () => void;
	ref?: (el: HTMLButtonElement) => void;
	audioLevel?: number;
	settingsLabel?: string;
}) {
	const formatDetails = () => {
		if (props.settingsLabel) return props.settingsLabel;
		if (!props.mic.sampleRate) return null;
		const channels =
			props.mic.channels === 1
				? "Mono"
				: props.mic.channels === 2
					? "Stereo"
					: `${props.mic.channels}ch`;
		return `${props.mic.sampleRate / 1000}kHz ${channels}`;
	};

	return (
		<div
			class={cx(
				"relative overflow-hidden flex items-stretch rounded-lg text-sm outline-hidden",
				props.isSelected
					? "bg-[var(--jk-graphite)] text-[var(--jk-on-graphite)]"
					: props.isFocused
						? "bg-gray-5 text-gray-12"
						: "hover:bg-gray-4 text-gray-12",
				props.disabled && "opacity-50 cursor-not-allowed",
			)}
		>
			<Show when={props.isSelected && props.audioLevel !== undefined}>
				<div
					class="absolute inset-y-0 left-0 transition-[right] duration-100 rounded-lg"
					style={{
						right: `${(props.audioLevel ?? 1) * 100}%`,
						"background-color": "rgba(255, 255, 255, 0.25)",
					}}
				/>
			</Show>
			<button
				ref={props.ref}
				type="button"
				disabled={props.disabled}
				onClick={props.onSelect}
				class="relative flex flex-col gap-0.5 px-3 py-2.5 min-w-0 flex-1 text-left outline-none"
			>
				<div class="relative flex items-center gap-3 w-full">
					<IconCapMicrophone class="size-4 shrink-0" />
					<span class="truncate flex-1">{props.mic.name}</span>
					<Show when={props.isSelected}>
						<IconLucideCheck class="size-4 shrink-0" />
					</Show>
				</div>
				<Show when={formatDetails()}>
					{(details) => (
						<span
							class={cx(
								"relative text-[11px] pl-7 truncate max-w-full",
								props.isSelected ? "text-white/70" : "text-gray-10",
							)}
						>
							{details()}
						</span>
					)}
				</Show>
			</button>
			<button
				type="button"
				disabled={props.disabled}
				title={localize("Device settings")}
				aria-label={localize("Device settings")}
				onPointerDown={(event) => event.stopPropagation()}
				onClick={(event) => {
					event.preventDefault();
					event.stopPropagation();
					props.onSettings();
				}}
				class={cx(
					"relative w-10 shrink-0 flex items-center justify-center outline-none transition-colors before:absolute before:inset-y-1.5 before:left-0 before:w-px",
					props.isSelected
						? "text-white/80 hover:text-white hover:bg-white/10 before:bg-white/20"
						: "text-gray-10 hover:text-gray-12 hover:bg-gray-5 before:bg-gray-6",
				)}
			>
				<IconLucideSettings class="size-4" />
			</button>
		</div>
	);
}

function CameraSettingsPanel(props: {
	camera: CameraWithDetails;
	value?: CameraDeviceSettings;
	onChange: (settings: CameraDeviceSettings) => void;
	compatibilityStudioMode: boolean;
}) {
	const formats = createMemo(() => {
		const formats = props.camera.formats ?? [];
		const seen = new Set<string>();
		return formats
			.filter((format) => {
				const key = `${format.width}:${format.height}:${Math.round(format.frameRate)}`;
				if (seen.has(key)) return false;
				seen.add(key);
				return true;
			})
			.sort(
				(a, b) =>
					b.width * b.height - a.width * a.height || b.frameRate - a.frameRate,
			);
	});

	const defaultSetting = createMemo<CameraDeviceSettings | undefined>(() => {
		if (props.camera.bestFormat) {
			const { width, height, frameRate } = props.camera.bestFormat;
			return { width, height, frameRate };
		}
		const first = formats()[0];
		if (!first) return undefined;
		return {
			width: first.width,
			height: first.height,
			frameRate: first.frameRate,
		};
	});

	const isDefaultSelected = () => {
		const value = props.value;
		return (
			!value ||
			(value.width === undefined &&
				value.height === undefined &&
				value.frameRate === undefined)
		);
	};

	const isSelected = (format: CameraDeviceSettings) =>
		props.value?.width === format.width &&
		props.value?.height === format.height &&
		Math.round(props.value?.frameRate ?? 0) ===
			Math.round(format.frameRate ?? 0);

	return (
		<div class="flex flex-col gap-1">
			<button
				type="button"
				onClick={() => props.onChange({})}
				class={cx(
					"flex items-center gap-3 px-3 py-2.5 rounded-lg text-left text-sm outline-none transition-colors",
					isDefaultSelected()
						? "bg-[var(--jk-graphite)] text-[var(--jk-on-graphite)]"
						: "text-gray-12 hover:bg-gray-4",
				)}
			>
				<div class="flex-1 min-w-0">
					<div class="truncate">{localize("Default")}</div>
					<Show when={defaultSetting()}>
						{(setting) => (
							<div
								class={cx(
									"text-[11px] truncate",
									isDefaultSelected() ? "text-white/70" : "text-gray-10",
								)}
							>
								{formatCameraSetting(setting())}
							</div>
						)}
					</Show>
				</div>
				<Show when={isDefaultSelected()}>
					<IconLucideCheck class="size-4 shrink-0" />
				</Show>
			</button>
			<Show when={formats().length > 0}>
				<For each={formats()}>
					{(format) => {
						const setting = () => ({
							width: format.width,
							height: format.height,
							frameRate: format.frameRate,
						});
						const high = () => isHighCameraSetting(setting());
						return (
							<button
								type="button"
								onClick={() => props.onChange(setting())}
								class={cx(
									"flex items-center gap-3 px-3 py-2.5 rounded-lg text-left text-sm outline-none transition-colors",
									isSelected(setting())
										? "bg-[var(--jk-graphite)] text-[var(--jk-on-graphite)]"
										: "text-gray-12 hover:bg-gray-4",
								)}
							>
								<div class="flex-1 min-w-0">
									<div class="truncate">{formatCameraSetting(setting())}</div>
									<Show when={props.compatibilityStudioMode && high()}>
										<div
											class={cx(
												"text-[11px]",
												isSelected(setting())
													? "text-white/70"
													: "text-amber-11",
											)}
										>
											{localize("Compatibility mode may reduce this setting.")}
										</div>
									</Show>
								</div>
								<Show when={isSelected(setting())}>
									<IconLucideCheck class="size-4 shrink-0" />
								</Show>
							</button>
						);
					}}
				</For>
			</Show>
		</div>
	);
}

function MicrophoneSettingsPanel(props: {
	mic: MicrophoneWithDetails;
	value?: MicrophoneDeviceSettings;
	onChange: (settings: MicrophoneDeviceSettings) => void;
	compatibilityStudioMode: boolean;
}) {
	const formats = createMemo(() => {
		const formats =
			props.mic.formats && props.mic.formats.length > 0
				? props.mic.formats
				: props.mic.sampleRate && props.mic.channels
					? [{ sampleRate: props.mic.sampleRate, channels: props.mic.channels }]
					: [];
		const seen = new Set<string>();
		return formats
			.filter((format) => {
				const key = `${format.sampleRate}:${format.channels}`;
				if (seen.has(key)) return false;
				seen.add(key);
				return true;
			})
			.sort((a, b) => b.sampleRate - a.sampleRate || b.channels - a.channels);
	});

	const defaultSetting = createMemo<MicrophoneDeviceSettings | undefined>(
		() => {
			if (props.mic.sampleRate && props.mic.channels) {
				return {
					sampleRate: props.mic.sampleRate,
					channels: props.mic.channels,
				};
			}
			const first = formats()[0];
			if (!first) return undefined;
			return { sampleRate: first.sampleRate, channels: first.channels };
		},
	);

	const isDefaultSelected = () => {
		const value = props.value;
		return (
			!value || (value.sampleRate === undefined && value.channels === undefined)
		);
	};

	const isSelected = (format: MicrophoneDeviceSettings) =>
		props.value?.sampleRate === format.sampleRate &&
		props.value?.channels === format.channels;

	return (
		<div class="flex flex-col gap-1">
			<button
				type="button"
				onClick={() => props.onChange({})}
				class={cx(
					"flex items-center gap-3 px-3 py-2.5 rounded-lg text-left text-sm outline-none transition-colors",
					isDefaultSelected()
						? "bg-[var(--jk-graphite)] text-[var(--jk-on-graphite)]"
						: "text-gray-12 hover:bg-gray-4",
				)}
			>
				<div class="flex-1 min-w-0">
					<div class="truncate">{localize("Default")}</div>
					<Show when={defaultSetting()}>
						{(setting) => (
							<div
								class={cx(
									"text-[11px] truncate",
									isDefaultSelected() ? "text-white/70" : "text-gray-10",
								)}
							>
								{formatMicrophoneSetting(setting())}
							</div>
						)}
					</Show>
				</div>
				<Show when={isDefaultSelected()}>
					<IconLucideCheck class="size-4 shrink-0" />
				</Show>
			</button>
			<Show when={formats().length > 0}>
				<For each={formats()}>
					{(format) => {
						const setting = () => ({
							sampleRate: format.sampleRate,
							channels: format.channels,
						});
						const high = () => isHighMicrophoneSetting(setting());
						return (
							<button
								type="button"
								onClick={() => props.onChange(setting())}
								class={cx(
									"flex items-center gap-3 px-3 py-2.5 rounded-lg text-left text-sm outline-none transition-colors",
									isSelected(setting())
										? "bg-[var(--jk-graphite)] text-[var(--jk-on-graphite)]"
										: "text-gray-12 hover:bg-gray-4",
								)}
							>
								<div class="flex-1 min-w-0">
									<div class="truncate">
										{formatMicrophoneSetting(setting())}
									</div>
									<Show when={props.compatibilityStudioMode && high()}>
										<div
											class={cx(
												"text-[11px]",
												isSelected(setting())
													? "text-white/70"
													: "text-amber-11",
											)}
										>
											{localize("Compatibility mode may reduce this setting.")}
										</div>
									</Show>
								</div>
								<Show when={isSelected(setting())}>
									<IconLucideCheck class="size-4 shrink-0" />
								</Show>
							</button>
						);
					}}
				</For>
			</Show>
		</div>
	);
}

function DeviceListPanel(props: DeviceListPanelProps) {
	const DB_SCALE = 40;
	const requestPermission = useRequestPermission();
	const [focusedIndex, setFocusedIndex] = createSignal(-1);
	const [dbs, setDbs] = createSignal<number | undefined>();
	const itemRefs: HTMLButtonElement[] = [];
	let containerRef: HTMLDivElement | undefined;

	createTauriEventListener(events.audioInputLevelChange, (d) => {
		if (props.variant !== "microphone" || props.selectedTarget === null) {
			setDbs();
		} else {
			setDbs(d);
		}
	});

	const audioLevel = () => {
		const d = dbs();
		if (d === undefined) return undefined;
		return (1 - Math.max(d + DB_SCALE, 0) / DB_SCALE) ** 0.5;
	};

	const totalItems = () => props.targets.length + 1;

	const getInitialFocusIndex = () => {
		if (props.selectedTarget === null) return 0;
		if (props.variant === "camera") {
			const target = props.selectedTarget as CameraWithDetails;
			const idx = (props.targets as CameraWithDetails[]).findIndex(
				(c) => c.device_id === target.device_id,
			);
			return idx >= 0 ? idx + 1 : 0;
		}
		const target = props.selectedTarget as MicrophoneWithDetails;
		const idx = (props.targets as MicrophoneWithDetails[]).findIndex(
			(m) => m.name === target.name,
		);
		return idx >= 0 ? idx + 1 : 0;
	};

	onMount(() => {
		setFocusedIndex(getInitialFocusIndex());
		setTimeout(() => containerRef?.focus(), 50);
	});

	createEffect(() => {
		const idx = focusedIndex();
		if (idx >= 0 && itemRefs[idx]) {
			itemRefs[idx].scrollIntoView({ block: "nearest" });
		}
	});

	const permissionGranted = () => {
		if (props.permissions === undefined) return true;
		if (props.variant === "camera") {
			return (
				props.permissions?.camera === "granted" ||
				props.permissions?.camera === "notNeeded"
			);
		}
		return (
			props.permissions?.microphone === "granted" ||
			props.permissions?.microphone === "notNeeded"
		);
	};

	const handleSelect = (
		item: CameraWithDetails | MicrophoneWithDetails | null,
	) => {
		if (!permissionGranted()) {
			if (props.variant === "camera") {
				requestPermission("camera", props.permissions?.camera);
			} else {
				requestPermission("microphone", props.permissions?.microphone);
			}
			return;
		}
		if (props.variant === "camera") {
			(props.onSelect as (target: CameraWithDetails | null) => void)(
				item as CameraWithDetails | null,
			);
		} else {
			(props.onSelect as (target: MicrophoneWithDetails | null) => void)(
				item as MicrophoneWithDetails | null,
			);
		}
	};

	const handleKeyDown = (e: KeyboardEvent) => {
		const total = totalItems();
		if (total === 0) return;

		switch (e.key) {
			case "ArrowDown": {
				e.preventDefault();
				setFocusedIndex((prev) => (prev + 1) % total);
				break;
			}
			case "ArrowUp": {
				e.preventDefault();
				setFocusedIndex((prev) => (prev - 1 + total) % total);
				break;
			}
			case "Enter": {
				e.preventDefault();
				const idx = focusedIndex();
				if (idx === 0) {
					handleSelect(null);
				} else if (idx > 0 && idx <= props.targets.length) {
					handleSelect(props.targets[idx - 1]);
				}
				break;
			}
			case "Home": {
				e.preventDefault();
				setFocusedIndex(0);
				break;
			}
			case "End": {
				e.preventDefault();
				setFocusedIndex(total - 1);
				break;
			}
		}
	};

	const isNoneSelected = () => props.selectedTarget === null;

	const isCameraSelected = (camera: CameraWithDetails) => {
		if (props.variant !== "camera") return false;
		const target = props.selectedTarget as CameraWithDetails | null;
		return target !== null && camera.device_id === target.device_id;
	};

	const isMicSelected = (mic: MicrophoneWithDetails) => {
		if (props.variant !== "microphone") return false;
		const target = props.selectedTarget as MicrophoneWithDetails | null;
		return target !== null && mic.name === target.name;
	};

	const cameraSettingFor = (camera: CameraWithDetails) => {
		if (props.variant !== "camera") return undefined;
		const settings = props.deviceSettings?.cameraDeviceSettings;
		return cameraSettingsKeys(camera)
			.map((key) => settings?.[key])
			.find((setting) => setting);
	};

	const microphoneSettingFor = (mic: MicrophoneWithDetails) => {
		if (props.variant !== "microphone") return undefined;
		return props.deviceSettings?.microphoneDeviceSettings?.[mic.name];
	};

	return (
		<div
			ref={containerRef}
			class="flex flex-col gap-1 outline-hidden"
			tabIndex={0}
			onKeyDown={handleKeyDown}
		>
			<Show when={props.errorMessage}>
				<div class="py-6 text-sm text-center text-gray-11">
					{props.errorMessage}
				</div>
			</Show>
			<Show when={props.isLoading}>
				<div class="py-6 text-sm text-center text-gray-11">
					{localize("Loading...")}
				</div>
			</Show>
			<Show when={!props.isLoading && !props.errorMessage}>
				<button
					ref={(el) => {
						itemRefs[0] = el;
					}}
					type="button"
					disabled={props.disabled}
					onClick={() => handleSelect(null)}
					class={cx(
						"flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm text-left outline-hidden transition-colors",
						isNoneSelected()
							? "bg-[var(--jk-graphite)] text-[var(--jk-on-graphite)]"
							: focusedIndex() === 0
								? "bg-gray-5 text-gray-12"
								: "hover:bg-gray-4 text-gray-12",
						props.disabled && "opacity-50 cursor-not-allowed",
					)}
				>
					<IconLucideCircleOff class="size-4 shrink-0" />
					<span class="truncate flex-1">
						{props.variant === "camera"
							? localize("No Camera")
							: localize("No Microphone")}
					</span>
					<Show when={isNoneSelected()}>
						<IconLucideCheck class="size-4 shrink-0" />
					</Show>
				</button>

				<Show when={props.targets.length === 0}>
					<div class="py-4 text-sm text-center text-gray-11">
						{props.emptyMessage}
					</div>
				</Show>

				<Show when={props.variant === "camera"}>
					<For each={props.targets as CameraWithDetails[]}>
						{(camera, index) => (
							<CameraListItem
								ref={(el) => {
									itemRefs[index() + 1] = el;
								}}
								camera={camera}
								isSelected={isCameraSelected(camera)}
								isFocused={focusedIndex() === index() + 1}
								disabled={props.disabled}
								onSelect={() => handleSelect(camera)}
								onSettings={() => {
									if (props.variant !== "camera") return;
									props.onSettingsRequested(camera);
								}}
								settingsLabel={
									cameraSettingFor(camera)
										? formatCameraSetting(cameraSettingFor(camera) ?? {})
										: undefined
								}
							/>
						)}
					</For>
				</Show>

				<Show when={props.variant === "microphone"}>
					<For each={props.targets as MicrophoneWithDetails[]}>
						{(mic, index) => (
							<MicrophoneListItem
								ref={(el) => {
									itemRefs[index() + 1] = el;
								}}
								mic={mic}
								isSelected={isMicSelected(mic)}
								isFocused={focusedIndex() === index() + 1}
								disabled={props.disabled}
								onSelect={() => handleSelect(mic)}
								onSettings={() => {
									if (props.variant !== "microphone") return;
									props.onSettingsRequested(mic);
								}}
								audioLevel={isMicSelected(mic) ? audioLevel() : undefined}
								settingsLabel={
									microphoneSettingFor(mic)
										? formatMicrophoneSetting(microphoneSettingFor(mic) ?? {})
										: undefined
								}
							/>
						)}
					</For>
				</Show>
			</Show>
		</div>
	);
}

function TargetMenuPanel(props: TargetMenuPanelProps & SharedTargetMenuProps) {
	const [search, setSearch] = createSignal("");
	const trimmedSearch = createMemo(() => search().trim());
	const normalizedQuery = createMemo(() => trimmedSearch().toLowerCase());
	const [settingsTarget, setSettingsTarget] = createSignal<
		CameraWithDetails | MicrophoneWithDetails | null
	>(null);
	const [direction, setDirection] = createSignal<"forward" | "backward">(
		"forward",
	);
	let scrollContainerRef: HTMLDivElement | undefined;

	const isDeviceVariant = () =>
		props.variant === "camera" || props.variant === "microphone";
	const inSettingsMode = () => isDeviceVariant() && settingsTarget() !== null;

	const currentInitialSettingsTarget = ():
		| CameraWithDetails
		| MicrophoneWithDetails
		| null
		| undefined => {
		if (props.variant === "camera") return props.initialSettingsTarget;
		if (props.variant === "microphone") return props.initialSettingsTarget;
		return undefined;
	};

	onMount(() => {
		const initial = currentInitialSettingsTarget();
		if (initial) setSettingsTarget(initial);
	});

	createEffect(
		on(
			currentInitialSettingsTarget,
			(target) => {
				if (target) {
					setDirection("forward");
					setSettingsTarget(target);
				}
			},
			{ defer: true },
		),
	);

	const handleSettingsTargetChange = (
		target: CameraWithDetails | MicrophoneWithDetails | null,
	) => {
		setDirection(target === null ? "backward" : "forward");
		setSettingsTarget(target);
	};

	const handleHeaderBack = () => {
		if (inSettingsMode()) {
			handleSettingsTargetChange(null);
		} else {
			props.onBack();
		}
	};

	const cameraSettingFor = (camera: CameraWithDetails) => {
		if (props.variant !== "camera") return undefined;
		const settings = props.deviceSettings?.cameraDeviceSettings;
		return cameraSettingsKeys(camera)
			.map((key) => settings?.[key])
			.find((setting) => setting);
	};

	const microphoneSettingFor = (mic: MicrophoneWithDetails) => {
		if (props.variant !== "microphone") return undefined;
		return props.deviceSettings?.microphoneDeviceSettings?.[mic.name];
	};

	const settingsSubtitle = () =>
		localize(
			props.variant === "camera" ? "Camera settings" : "Microphone settings",
		);

	const settingsTitle = (
		target: CameraWithDetails | MicrophoneWithDetails | null,
	) => {
		if (!target) return "";
		return "device_id" in target ? target.display_name : target.name;
	};
	const placeholder =
		props.variant === "display"
			? "Search displays"
			: props.variant === "window"
				? "Search windows"
				: props.variant === "recording"
					? "Search recordings"
					: props.variant === "screenshot"
						? "Search screenshots"
						: props.variant === "camera"
							? "Search cameras"
							: "Search microphones";
	const noResultsMessage =
		props.variant === "display"
			? "No matching displays"
			: props.variant === "window"
				? "No matching windows"
				: props.variant === "recording"
					? "No matching recordings"
					: props.variant === "screenshot"
						? "No matching screenshots"
						: props.variant === "camera"
							? "No matching cameras"
							: "No matching microphones";

	const handleVideoImport = async () => {
		try {
			await importVideoFromPicker({ hideCurrentWindow: true });
		} catch (e) {
			console.error("Failed to import video:", e);
			await showImportError("video", e);
		}
	};

	const handleImageImport = async () => {
		try {
			await importImageFromPicker({ hideCurrentWindow: true });
		} catch (e) {
			console.error("Failed to import image:", e);
			await showImportError("image", e);
		}
	};

	const filteredDisplayTargets = createMemo<CaptureDisplayWithThumbnail[]>(
		() => {
			if (props.variant !== "display") return [];
			const query = normalizedQuery();
			const targets = props.targets ?? [];
			if (!query) return targets;

			const matchesQuery = (value?: string | null) =>
				!!value && value.toLowerCase().includes(query);

			return targets.filter(
				(target) => matchesQuery(target.name) || matchesQuery(target.id),
			);
		},
	);

	const filteredWindowTargets = createMemo<CaptureWindowWithThumbnail[]>(() => {
		if (props.variant !== "window") return [];
		const query = normalizedQuery();
		const targets = props.targets ?? [];
		if (!query) return targets;

		const matchesQuery = (value?: string | null) =>
			!!value && value.toLowerCase().includes(query);

		return targets.filter(
			(target) =>
				matchesQuery(target.name) ||
				matchesQuery(target.owner_name) ||
				matchesQuery(target.id),
		);
	});

	const filteredRecordingTargets = createMemo<RecordingWithPath[]>(() => {
		if (props.variant !== "recording") return [];
		const query = normalizedQuery();
		const targets = props.targets ?? [];
		if (!query) return targets;

		const matchesQuery = (value?: string | null) =>
			!!value && value.toLowerCase().includes(query);

		return targets.filter((target) =>
			matchesQuery(displayRecordingName(target.pretty_name)),
		);
	});

	const filteredScreenshotTargets = createMemo<ScreenshotWithPath[]>(() => {
		if (props.variant !== "screenshot") return [];
		const query = normalizedQuery();
		const targets = props.targets ?? [];
		if (!query) return targets;

		const matchesQuery = (value?: string | null) =>
			!!value && value.toLowerCase().includes(query);

		return targets.filter((target) => matchesQuery(target.pretty_name));
	});

	const filteredCameraTargets = createMemo<CameraWithDetails[]>((prev) => {
		if (props.variant !== "camera") return [];
		const query = normalizedQuery();
		const targets = (props.targets ?? []) as CameraWithDetails[];
		if (!query) {
			if (
				prev &&
				prev.length === targets.length &&
				prev.every((p, i) => p.device_id === targets[i]?.device_id)
			) {
				return prev;
			}
			return [...targets];
		}

		const matchesQuery = (value?: string | null) =>
			!!value && value.toLowerCase().includes(query);

		return targets.filter((target) => matchesQuery(target.display_name));
	}, []);

	const filteredMicrophoneTargets = createMemo<MicrophoneWithDetails[]>(
		(prev) => {
			if (props.variant !== "microphone") return [];
			const query = normalizedQuery();
			const targets = (props.targets ?? []) as MicrophoneWithDetails[];
			if (!query) {
				if (
					prev &&
					prev.length === targets.length &&
					prev.every((p, i) => p.name === targets[i]?.name)
				) {
					return prev;
				}
				return [...targets];
			}

			return targets.filter((mic) => mic.name.toLowerCase().includes(query));
		},
		[],
	);

	let savedScrollTop = 0;
	let restoringScroll = false;

	createEffect(() => {
		search();
		savedScrollTop = 0;
	});

	const preservesScroll =
		props.variant === "recording" || props.variant === "screenshot";

	onMount(() => {
		if (!preservesScroll) return;

		const container = scrollContainerRef;
		if (!container) return;

		const onScroll = () => {
			if (!restoringScroll) {
				savedScrollTop = container.scrollTop;
			}
		};
		container.addEventListener("scroll", onScroll, { passive: true });

		const observer = new MutationObserver(() => {
			if (
				savedScrollTop > 0 &&
				Math.abs(container.scrollTop - savedScrollTop) > 1
			) {
				restoringScroll = true;
				container.scrollTop = savedScrollTop;
				requestAnimationFrame(() => {
					restoringScroll = false;
				});
			}
		});
		observer.observe(container, { childList: true, subtree: true });

		onCleanup(() => {
			container.removeEventListener("scroll", onScroll);
			observer.disconnect();
		});
	});

	const renderCameraBody = (
		displayed: Accessor<CameraWithDetails | MicrophoneWithDetails | null>,
	) => {
		if (props.variant !== "camera") return null;
		const cameraProps = props;
		return (
			<Show
				when={displayed() !== null}
				fallback={
					<DeviceListPanel
						variant="camera"
						targets={filteredCameraTargets()}
						selectedTarget={cameraProps.selectedTarget}
						isLoading={cameraProps.isLoading}
						errorMessage={cameraProps.errorMessage}
						onSelect={cameraProps.onSelect}
						onSettingsRequested={(camera) => handleSettingsTargetChange(camera)}
						disabled={cameraProps.disabled}
						emptyMessage={
							trimmedSearch()
								? localize(noResultsMessage)
								: localize("No cameras found")
						}
						permissions={cameraProps.permissions}
						deviceSettings={cameraProps.deviceSettings}
					/>
				}
			>
				<Show when={displayed() as CameraWithDetails | null} keyed>
					{(target) => (
						<CameraSettingsPanel
							camera={target}
							value={cameraSettingFor(target)}
							onChange={(settings) =>
								cameraProps.onCameraSettingsChange(target, settings)
							}
							compatibilityStudioMode={cameraProps.compatibilityStudioMode}
						/>
					)}
				</Show>
			</Show>
		);
	};

	const renderMicrophoneBody = (
		displayed: Accessor<CameraWithDetails | MicrophoneWithDetails | null>,
	) => {
		if (props.variant !== "microphone") return null;
		const micProps = props;
		return (
			<Show
				when={displayed() !== null}
				fallback={
					<DeviceListPanel
						variant="microphone"
						targets={filteredMicrophoneTargets()}
						selectedTarget={micProps.selectedTarget}
						isLoading={micProps.isLoading}
						errorMessage={micProps.errorMessage}
						onSelect={micProps.onSelect}
						onSettingsRequested={(mic) => handleSettingsTargetChange(mic)}
						disabled={micProps.disabled}
						emptyMessage={
							trimmedSearch()
								? localize(noResultsMessage)
								: localize("No microphones found")
						}
						permissions={micProps.permissions}
						deviceSettings={micProps.deviceSettings}
					/>
				}
			>
				<Show when={displayed() as MicrophoneWithDetails | null} keyed>
					{(target) => (
						<MicrophoneSettingsPanel
							mic={target}
							value={microphoneSettingFor(target)}
							onChange={(settings) =>
								micProps.onMicrophoneSettingsChange(target.name, settings)
							}
							compatibilityStudioMode={micProps.compatibilityStudioMode}
						/>
					)}
				</Show>
			</Show>
		);
	};

	return (
		<MotionSwitch
			value={settingsTarget()}
			kind="subpage"
			direction={direction() === "forward" ? 1 : -1}
			class="flex flex-col w-full h-full min-h-0"
		>
			{(displayed) => (
				<>
					<div class="flex gap-3 items-center mt-3 min-h-[36px]">
						<button
							type="button"
							onClick={handleHeaderBack}
							class="flex h-[36px] gap-1 items-center shrink-0 rounded-md px-2 text-xs
					text-gray-11 transition-colors hover:text-gray-12 hover:bg-gray-4
					focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-blue-9 focus-visible:ring-offset-2 focus-visible:ring-offset-gray-1"
							aria-label={localize(
								displayed() !== null ? "Back to list" : "Back",
							)}
						>
							<IconLucideArrowLeft class="size-3 text-gray-11" />
							<span class="font-medium text-gray-12">{localize("Back")}</span>
						</button>
						<Show
							when={displayed() !== null}
							fallback={
								<div class="flex gap-2 flex-1 min-w-0">
									<div class="relative flex-1 min-w-0 h-[36px] flex items-center">
										<IconLucideSearch class="absolute left-2 top-[48%] -translate-y-1/2 pointer-events-none size-3 text-gray-10" />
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
											placeholder={localize(placeholder)}
											autoCapitalize="off"
											autocorrect="off"
											autocomplete="off"
											spellcheck={false}
											aria-label={localize(placeholder)}
										/>
									</div>
									<Show
										when={
											props.variant === "recording" ||
											props.variant === "screenshot"
										}
									>
										<Button
											variant="gray"
											size="sm"
											class="h-[36px] px-3 shrink-0 flex items-center gap-1.5"
											onClick={
												props.variant === "screenshot"
													? handleImageImport
													: handleVideoImport
											}
										>
											<IconLucideImport class="size-3.5" />
											<span>
												{props.variant === "screenshot"
													? localize("Import image")
													: localize("Import")}
											</span>
										</Button>
									</Show>
								</div>
							}
						>
							<div class="flex flex-1 items-center gap-2 min-w-0 pl-1">
								<Show
									when={props.variant === "camera"}
									fallback={
										<IconCapMicrophone class="size-4 shrink-0 text-gray-11" />
									}
								>
									<IconCapCamera class="size-4 shrink-0 text-gray-11" />
								</Show>
								<div class="min-w-0 flex-1 leading-tight">
									<div class="text-sm font-medium text-gray-12 truncate">
										<MotionText text={settingsTitle(displayed())} />
									</div>
									<div class="text-[11px] text-gray-10 truncate">
										<MotionText text={settingsSubtitle()} />
									</div>
								</div>
							</div>
						</Show>
					</div>
					<div class="flex flex-col flex-1 min-h-0 pt-4">
						<div
							ref={scrollContainerRef}
							class="px-2 custom-scroll flex-1 overflow-y-auto"
							style={{ "overflow-anchor": "none" }}
						>
							{props.variant === "display" ? (
								<TargetMenuGrid
									variant="display"
									targets={filteredDisplayTargets()}
									isLoading={props.isLoading}
									errorMessage={props.errorMessage}
									onSelect={props.onSelect}
									disabled={props.disabled}
									highlightQuery={trimmedSearch()}
									emptyMessage={
										trimmedSearch() ? localize(noResultsMessage) : undefined
									}
								/>
							) : props.variant === "window" ? (
								<TargetMenuGrid
									variant="window"
									targets={filteredWindowTargets()}
									isLoading={props.isLoading}
									errorMessage={props.errorMessage}
									onSelect={props.onSelect}
									disabled={props.disabled}
									highlightQuery={trimmedSearch()}
									emptyMessage={
										trimmedSearch() ? localize(noResultsMessage) : undefined
									}
								/>
							) : props.variant === "recording" ? (
								<TargetMenuGrid
									variant="recording"
									targets={filteredRecordingTargets()}
									isLoading={props.isLoading}
									errorMessage={props.errorMessage}
									onSelect={props.onSelect}
									disabled={props.disabled}
									highlightQuery={trimmedSearch()}
									emptyMessage={
										trimmedSearch() ? localize(noResultsMessage) : undefined
									}
									uploadProgress={props.uploadProgress}
									reuploadingPaths={props.reuploadingPaths}
									onReupload={props.onReupload}
									onRefetch={props.onRefetch}
									onViewAll={props.onViewAll}
								/>
							) : props.variant === "camera" ? (
								renderCameraBody(displayed)
							) : props.variant === "microphone" ? (
								renderMicrophoneBody(displayed)
							) : (
								<TargetMenuGrid
									variant="screenshot"
									targets={filteredScreenshotTargets()}
									isLoading={props.isLoading}
									errorMessage={props.errorMessage}
									onSelect={props.onSelect}
									disabled={props.disabled}
									highlightQuery={trimmedSearch()}
									emptyMessage={
										trimmedSearch() ? localize(noResultsMessage) : undefined
									}
									onViewAll={props.onViewAll}
								/>
							)}
						</div>
					</div>
				</>
			)}
		</MotionSwitch>
	);
}

export default function () {
	return (
		<RecordingOptionsProvider>
			<Page />
		</RecordingOptionsProvider>
	);
}

function Page() {
	const [recordSource, setRecordSource] = createSignal<"desktop" | "mobile">(
		"desktop",
	);
	const [mobileActive, setMobileActive] = createSignal(false);
	const [workspaceMode, setWorkspaceMode] = createSignal<WorkspaceMode>(
		localStorage.getItem("jianku.main.mode") === "presentation"
			? "presentation"
			: "recording",
	);
	const workspaceModeButtons: Partial<
		Record<WorkspaceMode, HTMLButtonElement>
	> = {};
	const recordSourceButtons: Partial<
		Record<"desktop" | "mobile", HTMLButtonElement>
	> = {};
	const [presentationStatus, setPresentationStatus] =
		createSignal<PresentationStatus>();
	const [presentationBusy, setPresentationBusy] = createSignal(false);
	const [captureStyle, setCaptureStyle] = createSignal<CaptureStyle>();
	const [styleBusy, setStyleBusy] = createSignal(true);

	const queryClient = useQueryClient();
	const { rawOptions, setOptions, getCameraRevision } = useRecordingOptions();
	const currentRecording = createCurrentRecordingQuery();
	const cleanCapture = createCleanCaptureQuery();
	const editorRecordingTarget = useQuery(() => getEditorRecordingTarget);
	createTauriEventListener(events.editorRecordingFlowChanged, (payload) => {
		queryClient.setQueryData(getEditorRecordingTarget.queryKey, payload.target);
	});
	const editorRecordingFlow = () => editorRecordingTarget.data ?? null;
	const cancelEditorRecordingFlow = async () => {
		try {
			await commands.cancelEditorRecordingFlow();
		} catch (error) {
			toast.error(
				typeof error === "string" ? error : "Could not go back to the editor",
			);
		}
	};
	const [stopRequested, setStopRequested] = createSignal(false);
	const [stopError, setStopError] = createSignal<string | null>(null);
	const recordingErrors = createMemo(() => {
		const errors: string[] = [];
		const nativeError = cleanCapture.data?.error;
		if (nativeError) errors.push(nativeError);
		const localError = stopError();
		if (localError) errors.push(localError);
		return [...new Set(errors)];
	});
	let stopRequest: { cleanCaptureGeneration: number | undefined } | undefined;
	let stopErrorRequest: typeof stopRequest;
	const resetStopRequest = () => {
		stopRequest = undefined;
		setStopRequested(false);
	};
	const resetStopNotice = () => {
		resetStopRequest();
		stopErrorRequest = undefined;
		setStopError(null);
	};
	onCleanup(() => {
		stopRequest = undefined;
		stopErrorRequest = undefined;
	});
	createEffect(() => {
		const snapshot = cleanCapture.data;
		const status = currentRecording.data?.status;
		if (!snapshot) return;
		for (const request of [stopRequest, stopErrorRequest]) {
			if (!request) continue;
			if (
				((snapshot.phase === "awaitingShortcut" && status === "pending") ||
					((snapshot.phase === "recording" || snapshot.phase === "paused") &&
						status === "recording")) &&
				request.cleanCaptureGeneration !== undefined &&
				snapshot.generation > request.cleanCaptureGeneration
			) {
				if (stopRequest === request) {
					stopRequest = undefined;
					setStopRequested(false);
				}
				if (stopErrorRequest === request) {
					stopErrorRequest = undefined;
					setStopError(null);
				}
			} else if (request.cleanCaptureGeneration === undefined) {
				request.cleanCaptureGeneration = snapshot.generation;
			}
		}
	});
	const isRecording = () => !!currentRecording.data;
	const isActivelyRecording = () =>
		currentRecording.data?.status === "recording";
	const recordingSettingsQuery = recordingDeviceSettingsStore.createQuery();
	const generalSettings = generalSettingsStore.createQuery();
	const deviceSettings = createMemo(
		() => recordingSettingsQuery.data as RecordingDeviceSettingsStore | null,
	);
	const compatibilityStudioMode = () =>
		rawOptions.mode === "studio" &&
		generalSettings.data?.studioRecordingQuality === "compatibility";

	let cancelScheduledTargetListPrewarm: (() => void) | undefined;
	onCleanup(() => cancelScheduledTargetListPrewarm?.());

	const scheduleTargetListPrewarm = () => {
		if (isRecording()) return;

		cancelScheduledTargetListPrewarm?.();

		let cancelled = false;
		let timeoutId: number | undefined;
		let idleId: number | undefined;
		const idleWindow = window as IdleWindow;

		const prewarm = async () => {
			await Promise.all([
				queryClient.prefetchQuery({
					...listScreens,
					staleTime: CAPTURE_LIST_STALE_TIME,
					gcTime: CAPTURE_LIST_GC_TIME,
				}),
				queryClient.prefetchQuery({
					...listWindows,
					staleTime: CAPTURE_LIST_STALE_TIME,
					gcTime: CAPTURE_LIST_GC_TIME,
				}),
			]).catch((error) => {
				console.error("Failed to prewarm capture lists:", error);
			});

			if (cancelled) return;

			await queryClient
				.prefetchQuery({
					...listDisplaysWithThumbnails,
					staleTime: CAPTURE_THUMBNAIL_STALE_TIME,
					gcTime: CAPTURE_THUMBNAIL_GC_TIME,
				})
				.catch((error) => {
					console.error("Failed to prewarm display thumbnails:", error);
				});

			if (cancelled) return;

			await queryClient
				.prefetchQuery({
					...listWindowsWithThumbnails,
					staleTime: CAPTURE_THUMBNAIL_STALE_TIME,
					gcTime: CAPTURE_THUMBNAIL_GC_TIME,
				})
				.catch((error) => {
					console.error("Failed to prewarm window thumbnails:", error);
				});
		};

		const run = () => {
			timeoutId = undefined;
			idleId = undefined;
			cancelScheduledTargetListPrewarm = undefined;
			if (cancelled) return;
			void prewarm();
		};

		if (idleWindow.requestIdleCallback) {
			idleId = idleWindow.requestIdleCallback(run, { timeout: 1_500 });
		} else {
			timeoutId = window.setTimeout(run, 250);
		}

		cancelScheduledTargetListPrewarm = () => {
			cancelled = true;
			if (timeoutId !== undefined) window.clearTimeout(timeoutId);
			if (idleId !== undefined) idleWindow.cancelIdleCallback?.(idleId);
		};
	};

	const setCameraDeviceSettings = async (
		camera: CameraWithDetails,
		settings: CameraDeviceSettings,
	) => {
		const current = (await recordingDeviceSettingsStore.get()) ?? {};
		const next = { ...(current.cameraDeviceSettings ?? {}) };
		for (const key of cameraSettingsKeys(camera)) {
			next[key] = settings;
		}
		await recordingDeviceSettingsStore.set({
			cameraDeviceSettings: next,
		});

		const selectedCameraId = rawOptions.cameraID;
		if (!selectedCameraId || !findCamera([camera], selectedCameraId)) return;

		const cameraWindowOpen = await commands
			.isCameraWindowOpen()
			.catch(() => false);
		if (!cameraWindowOpen) return;

		await commands.setCameraInput(selectedCameraId, true).catch((error) => {
			console.error("Failed to refresh selected camera settings:", error);
		});
	};

	const setMicrophoneDeviceSettings = async (
		key: string,
		settings: MicrophoneDeviceSettings,
	) => {
		const current = (await recordingDeviceSettingsStore.get()) ?? {};
		await recordingDeviceSettingsStore.set({
			microphoneDeviceSettings: {
				...(current.microphoneDeviceSettings ?? {}),
				[key]: settings,
			},
		});
	};

	const [hasHiddenMainWindowForPicker, setHasHiddenMainWindowForPicker] =
		createSignal(false);
	const [canRevealMainWindow, setCanRevealMainWindow] = createSignal(false);

	createEffect(() => {
		const pickerActive = rawOptions.targetMode != null;
		const hasHidden = hasHiddenMainWindowForPicker();
		const recording = isRecording();

		if (pickerActive && !hasHidden && !recording) {
			setHasHiddenMainWindowForPicker(true);
			void hideCurrentWindow();
		} else if (recording) {
			// A recording is active. The backend owns main-window visibility for the
			// recording lifecycle: it hides the main window on start, and after a
			// studio recording it opens the editor in its place. Revealing the main
			// window here is exactly what left it sitting over the editor, so don't.
		} else if (!pickerActive && hasHidden && canRevealMainWindow()) {
			setHasHiddenMainWindowForPicker(false);
			// Whether the main window may come back is decided by WHY the picker
			// was dismissed, which travels with the dismissal itself
			// (targetModeDismissal is written in the same setOptions call that
			// nulls targetMode). Reconstructing the outcome here from query state
			// or effect ordering is unsound: this webview is hidden and may have
			// been suspended, so those signals can be stale by a whole recording.
			// A studio recording hands the foreground to the editor and this
			// window is always-on-top — revealing it then covers the editor.
			const dismissal = rawOptions.targetModeDismissal ?? "cancelled";
			const dismissalReveals =
				dismissal === "cancelled" ||
				dismissal === "screenshot" ||
				dismissal === "recordingInstant";
			if (dismissalReveals) {
				void revealRecordingWindow();
			}
		}
	});
	onCleanup(() => {
		if (!hasHiddenMainWindowForPicker()) return;
		setHasHiddenMainWindowForPicker(false);
		// Restore on dispose only when the picker is still open with no recording
		// in flight (e.g. dev HMR mid-picker). Disposal after a recording started
		// must not resurface the main window over the recording UI or the editor.
		if (rawOptions.targetMode != null && !currentRecording.data)
			void revealRecordingWindow();
	});

	const handleMouseEnter = () => {
		void revealRecordingWindow();
	};

	const [displayMenuOpen, setDisplayMenuOpen] = createSignal(false);
	const [windowMenuOpen, setWindowMenuOpen] = createSignal(false);
	const [recordingsMenuOpen, setRecordingsMenuOpen] = createSignal(false);
	const [screenshotsMenuOpen, setScreenshotsMenuOpen] = createSignal(false);
	const [modeInfoMenuOpen, setModeInfoMenuOpen] = createSignal(false);
	const [cameraMenuOpen, setCameraMenuOpen] = createSignal(false);
	const [microphoneMenuOpen, setMicrophoneMenuOpen] = createSignal(false);
	const [cameraInitialSettings, setCameraInitialSettings] =
		createSignal<CameraWithDetails | null>(null);
	const [microphoneInitialSettings, setMicrophoneInitialSettings] =
		createSignal<MicrophoneWithDetails | null>(null);
	const [openCameraSettingsWhenReady, setOpenCameraSettingsWhenReady] =
		createSignal(false);
	const [openMicrophoneSettingsWhenReady, setOpenMicrophoneSettingsWhenReady] =
		createSignal(false);
	const activeMenu = createMemo<
		| "display"
		| "window"
		| "recording"
		| "screenshot"
		| "modeInfo"
		| "camera"
		| "microphone"
		| null
	>(() => {
		if (displayMenuOpen()) return "display";
		if (windowMenuOpen()) return "window";
		if (recordingsMenuOpen()) return "recording";
		if (screenshotsMenuOpen()) return "screenshot";
		if (modeInfoMenuOpen()) return "modeInfo";
		if (cameraMenuOpen()) return "camera";
		if (microphoneMenuOpen()) return "microphone";
		return null;
	});
	const [enableDeviceQueries, setEnableDeviceQueries] = createSignal(false);
	const enableCaptureLists = () => displayMenuOpen() || windowMenuOpen();

	createEffect(() => {
		if (rawOptions.cameraID || rawOptions.micName) {
			setEnableDeviceQueries(true);
		}
	});

	createEffect(() => {
		if (cameraMenuOpen() || microphoneMenuOpen()) {
			setEnableDeviceQueries(true);
		}
	});

	let displayTriggerRef: HTMLButtonElement | undefined;
	let windowTriggerRef: HTMLButtonElement | undefined;

	const displayTargets = useQuery(() => ({
		...listDisplaysWithThumbnails,
		refetchInterval: false,
		staleTime: CAPTURE_THUMBNAIL_STALE_TIME,
		gcTime: CAPTURE_THUMBNAIL_GC_TIME,
		enabled: displayMenuOpen(),
	}));

	const windowTargets = useQuery(() => ({
		...listWindowsWithThumbnails,
		refetchInterval: false,
		staleTime: CAPTURE_THUMBNAIL_STALE_TIME,
		gcTime: CAPTURE_THUMBNAIL_GC_TIME,
		enabled: windowMenuOpen(),
	}));

	const recordings = useQuery(() => ({
		...listRecordings,
		enabled: recordingsMenuOpen(),
	}));

	const [uploadProgress, setUploadProgress] = createStore<
		Record<string, number>
	>({});
	const [reuploadingPaths, setReuploadingPaths] = createSignal<Set<string>>(
		new Set(),
	);

	createTauriEventListener(events.uploadProgressEvent, (e) => {
		if (e.uploaded === "0" && e.total === "0") {
			setUploadProgress(
				produce((s) => {
					delete s[e.video_id];
				}),
			);
		} else {
			const total = Number(e.total);
			const progress = total > 0 ? (Number(e.uploaded) / total) * 100 : 0;
			setUploadProgress(e.video_id, progress);
		}
	});

	// Start failures happen before the in-progress window exists, and the picker
	// overlay that invoked start_recording may already be dismissed — this window
	// is the only reliable surface for telling the user why nothing started. The
	// picker flow also hides this window, so reveal it first or the toast lands
	// in a hidden webview and the failure is invisible again.
	createTauriEventListener(events.recordingEvent, (payload) => {
		if (payload.variant === "Started" || payload.variant === "Countdown")
			resetStopNotice();
		if (payload.variant === "StartFailed") {
			void revealRecordingWindow();
			if (!isRecordingStartCancelled(payload.error)) toast.error(payload.error);
		}
	});

	const handleReupload = async (path: string) => {
		setReuploadingPaths((prev) => new Set([...prev, path]));
		try {
			await commands.uploadExportedVideo(
				path,
				"Reupload",
				new Channel<UploadProgress>(() => {}),
				null,
			);
		} finally {
			setReuploadingPaths((prev) => {
				const next = new Set(prev);
				next.delete(path);
				return next;
			});
			refreshRecordings();
		}
	};

	const screenshots = useQuery(() => ({
		...listScreenshotsQuery,
		enabled: screenshotsMenuOpen(),
		refetchInterval: screenshotsMenuOpen() ? 10_000 : false,
	}));

	const invalidateRecordings = () => {
		void queryClient.invalidateQueries({
			queryKey: listRecordings.queryKey,
			refetchType: "none",
		});
	};

	const refreshRecordings = () => {
		invalidateRecordings();
		if (recordingsMenuOpen()) void recordings.refetch();
	};

	const refreshScreenshots = () => {
		void queryClient.invalidateQueries({
			queryKey: listScreenshotsQuery.queryKey,
			refetchType: "none",
		});
		if (screenshotsMenuOpen()) void screenshots.refetch();
	};

	const refreshRecordingsUnlessEditorRecording = () => {
		if (!editorRecordingFlow()) refreshRecordings();
	};
	const invalidateRecordingsUnlessEditorRecording = () => {
		if (!editorRecordingFlow()) {
			invalidateRecordings();
		}
	};

	createTauriEventListener(events.recordingDeleted, refreshRecordings);
	createTauriEventListener(events.recordingsMigrationProgress, (payload) => {
		if (payload.done === payload.total) refreshRecordings();
	});
	createTauriEventListener(
		events.recordingStarted,
		invalidateRecordingsUnlessEditorRecording,
	);
	createTauriEventListener(
		events.recordingStopped,
		refreshRecordingsUnlessEditorRecording,
	);
	createTauriEventListener(events.newScreenshotAdded, refreshScreenshots);

	const screens = useQuery(() => ({
		...listScreens,
		enabled: enableCaptureLists(),
		refetchInterval: enableCaptureLists() ? listScreens.refetchInterval : false,
		staleTime: CAPTURE_LIST_STALE_TIME,
		gcTime: CAPTURE_LIST_GC_TIME,
	}));
	const windows = useQuery(() => ({
		...listWindows,
		enabled: enableCaptureLists(),
		staleTime: CAPTURE_LIST_STALE_TIME,
		gcTime: CAPTURE_LIST_GC_TIME,
	}));

	const hasDisplayTargetsData = () => displayTargets.status === "success";
	const hasWindowTargetsData = () => windowTargets.status === "success";

	const existingDisplayIds = createMemo(() => {
		const currentScreens = screens.data;
		if (!currentScreens) return undefined;
		return new Set(currentScreens.map((screen) => screen.id));
	});

	const displayTargetsData = createMemo(() => {
		if (!hasDisplayTargetsData()) return undefined;
		const ids = existingDisplayIds();
		if (!ids) return displayTargets.data;
		return displayTargets.data?.filter((target) => ids.has(target.id));
	});

	const existingWindowIds = createMemo(() => {
		const currentWindows = windows.data;
		if (!currentWindows) return undefined;
		return new Set(currentWindows.map((win) => win.id));
	});

	const windowTargetsData = createMemo(() => {
		if (!hasWindowTargetsData()) return undefined;
		const ids = existingWindowIds();
		if (!ids) return windowTargets.data;
		return windowTargets.data?.filter((target) => ids.has(target.id));
	});

	const [recordingsStore, setRecordingsStore] = createStore<
		RecordingWithPath[]
	>([]);
	createEffect(() => {
		const data = recordings.data;
		if (!data) {
			setRecordingsStore(reconcile([], { key: "path" }));
			return;
		}
		const mapped = data
			.slice(0, 20)
			.map(([path, meta]) => ({ ...meta, path }) as RecordingWithPath);
		setRecordingsStore(reconcile(mapped, { key: "path" }));
	});
	const recordingsData = () => recordingsStore;

	const [screenshotsStore, setScreenshotsStore] = createStore<
		ScreenshotWithPath[]
	>([]);
	createEffect(() => {
		const data = screenshots.data;
		if (!data) {
			setScreenshotsStore(reconcile([], { key: "path" }));
			return;
		}
		setScreenshotsStore(reconcile(data.slice(0, 20), { key: "path" }));
	});
	const screenshotsData = () => screenshotsStore;

	const displayMenuLoading = () =>
		!hasDisplayTargetsData() &&
		(displayTargets.status === "pending" ||
			displayTargets.fetchStatus === "fetching");
	const windowMenuLoading = () =>
		!hasWindowTargetsData() &&
		(windowTargets.status === "pending" ||
			windowTargets.fetchStatus === "fetching");

	const displayErrorMessage = () => {
		if (!displayTargets.error) return undefined;
		return "Unable to load displays. Try using the Display button.";
	};

	const windowErrorMessage = () => {
		if (!windowTargets.error) return undefined;
		return "Unable to load windows. Try using the Window button.";
	};

	const selectDisplayTarget = async (target: CaptureDisplayWithThumbnail) => {
		setPreferredSourceKind("display");
		setOptions(
			"captureTarget",
			reconcile({ variant: "display", id: target.id }),
		);
		setDisplayMenuOpen(false);
		displayTriggerRef?.focus();
		await commands.openTargetSelectOverlays(
			{ variant: "display", id: target.id },
			null,
			"display",
		);
		setOptions({ targetMode: "display", targetModeSource: "main" });
	};

	const selectWindowTarget = async (target: CaptureWindowWithThumbnail) => {
		setPreferredSourceKind("window");
		setOptions(
			"captureTarget",
			reconcile({ variant: "window", id: target.id }),
		);
		setWindowMenuOpen(false);
		windowTriggerRef?.focus();
		await commands.openTargetSelectOverlays(
			{ variant: "window", id: target.id },
			null,
			"window",
		);
		setOptions({ targetMode: "window", targetModeSource: "main" });

		try {
			await commands.focusWindow(target.id);
		} catch (error) {
			console.error("Failed to focus window:", error);
		}
	};

	const closeAllMenuPanels = () => {
		setDisplayMenuOpen(false);
		setWindowMenuOpen(false);
		setRecordingsMenuOpen(false);
		setScreenshotsMenuOpen(false);
		setModeInfoMenuOpen(false);
		setCameraMenuOpen(false);
		setMicrophoneMenuOpen(false);
		setCameraInitialSettings(null);
		setMicrophoneInitialSettings(null);
		setOpenCameraSettingsWhenReady(false);
		setOpenMicrophoneSettingsWhenReady(false);
	};

	createEffect(() => {
		if (!isRecording()) return;
		closeAllMenuPanels();
	});

	const workspaceModeChange = createWorkspaceModeChange({
		current: workspaceMode,
		locked: () =>
			isRecording() ||
			mobileActive() ||
			!!editorRecordingFlow() ||
			presentationBusy(),
		presentationActive: () => !!presentationStatus()?.active,
		onPresentationActive: () => {
			toast("请先停止演示，再切换到录屏。");
		},
		beforeChange: async () => {
			closeAllMenuPanels();
			setOptions({
				targetMode: null,
				targetModeSource: null,
				targetModeDismissal: "cancelled",
			});
			await commands.closeTargetSelectOverlays();
		},
		commit: (mode) => {
			setWorkspaceMode(mode);
			localStorage.setItem("jianku.main.mode", mode);
		},
	});
	onCleanup(workspaceModeChange.dispose);
	const changeWorkspaceMode = workspaceModeChange.change;
	const onModeRequested = () => {
		const mode =
			localStorage.getItem("jianku.main.mode") === "presentation"
				? "presentation"
				: "recording";
		void changeWorkspaceMode(mode).catch((error) => toast.error(String(error)));
	};
	window.addEventListener("jianku-main-mode", onModeRequested);
	onCleanup(() =>
		window.removeEventListener("jianku-main-mode", onModeRequested),
	);
	createEffect(() => {
		if (
			(isRecording() || editorRecordingFlow()) &&
			workspaceMode() !== "recording"
		) {
			setWorkspaceMode("recording");
		}
	});

	const setMicInput = createMicrophoneMutation();
	const setCamera = createCameraMutation();
	let cameraRestoreDisposed = false;
	onCleanup(() => {
		cameraRestoreDisposed = true;
	});

	onMount(async () => {
		if (document.activeElement instanceof HTMLElement) {
			document.activeElement.blur();
		}

		const { __CAP__ } = window as typeof window & {
			__CAP__?: { initialTargetMode?: RecordingTargetMode | null };
		};
		const targetMode = __CAP__?.initialTargetMode ?? null;
		const currentWindow = getCurrentWindow();
		await commands.restoreMainWindowGeometry().catch(async (error) => {
			console.error("Failed to restore main window geometry:", error);
			await resizeMainWindow().catch((error) => {
				console.error("Failed to restore main window size:", error);
			});
		});

		if (targetMode) {
			await commands.openTargetSelectOverlays(null, null, targetMode);
			setOptions({ targetMode, targetModeSource: "main" });
		} else {
			setOptions({
				targetMode,
				targetModeSource: null,
				targetModeDismissal: "cancelled",
			});
			await revealRecordingWindow();
			void commands.closeTargetSelectOverlays().catch((error) => {
				console.error("Failed to close target select overlays:", error);
			});
		}

		setCanRevealMainWindow(true);
		void emit("main-window-ready");
		void runWorkspaceSmoke();
		if (!targetMode) scheduleTargetListPrewarm();

		if (rawOptions.micName) {
			commands
				.setMicInput(rawOptions.micName)
				.catch((error) => console.error("Failed to set mic input:", error));
		}

		if (rawOptions.cameraID) {
			const model = rawOptions.cameraID;
			const cameraKey = JSON.stringify(model);
			const restoreRevision = getCameraRevision();
			void restoreCameraWhenPermitted(
				() => commands.doPermissionsCheck(false),
				() =>
					!cameraRestoreDisposed &&
					getCameraRevision() === restoreRevision &&
					JSON.stringify(rawOptions.cameraID) === cameraKey,
				() => setCamera.rawMutate(model),
			).catch((error) =>
				console.error("Failed to restore camera input:", error),
			);
		}

		const unlistenFocus = currentWindow.onFocusChanged(
			({ payload: focused }) => {
				if (focused) {
					scheduleTargetListPrewarm();
				}
			},
		);

		const unlistenSetTargetMode = events.requestSetTargetMode.listen(
			async (event) => {
				const newTargetMode = event.payload.target_mode;
				const displayId = event.payload.display_id;
				if (newTargetMode) {
					await commands.openTargetSelectOverlays(
						null,
						displayId,
						newTargetMode,
					);
					setOptions({
						targetMode: newTargetMode,
						targetModeSource: "main",
					});
				} else {
					// Rust clears the target mode when it shows the main window
					// itself (e.g. tray "Open Main Window"), so this dismissal may
					// reveal — matching the window Rust just made visible anyway.
					// Closing the window only hides it, so panel state from the
					// previous session survives — reset to the main screen.
					closeAllMenuPanels();
					setOptions({
						targetMode: newTargetMode,
						targetModeDismissal: "cancelled",
					});
					await commands.closeTargetSelectOverlays();
				}
			},
		);

		commands.updateAuthPlan();

		onCleanup(async () => {
			(await unlistenFocus)?.();
			(await unlistenSetTargetMode)?.();
		});
	});

	const devices = createStableDevicesQuery(enableDeviceQueries);
	const permissions = useQuery(() => getPermissions);
	const currentPermissions = createMemo(
		() => devices.permissions ?? permissions.data,
	);

	const windowListSignature = createMemo(() =>
		createWindowSignature(windows.data),
	);
	const displayListSignature = createMemo(() =>
		createDisplaySignature(screens.data),
	);
	const [windowThumbnailsSignature, setWindowThumbnailsSignature] =
		createSignal<string | undefined>();
	const [displayThumbnailsSignature, setDisplayThumbnailsSignature] =
		createSignal<string | undefined>();

	createEffect(() => {
		if (windowTargets.status !== "success") return;
		const signature = createWindowSignature(windowTargets.data);
		if (signature !== undefined) setWindowThumbnailsSignature(signature);
	});

	createEffect(() => {
		if (displayTargets.status !== "success") return;
		const signature = createDisplaySignature(displayTargets.data);
		if (signature !== undefined) setDisplayThumbnailsSignature(signature);
	});

	createEffect(() => {
		if (!windowMenuOpen()) return;
		const signature = windowListSignature();
		if (signature === undefined) return;
		if (windowTargets.fetchStatus !== "idle") return;
		if (windowThumbnailsSignature() === signature) return;
		void windowTargets.refetch();
	});

	createEffect(() => {
		if (!displayMenuOpen()) return;
		const signature = displayListSignature();
		if (signature === undefined) return;
		if (displayTargets.fetchStatus !== "idle") return;
		if (displayThumbnailsSignature() === signature) return;
		void displayTargets.refetch();
	});

	createEffect(() => {
		const cameraList = devices.cameras;
		if (!rawOptions.cameraID) {
			if (rawOptions.cameraLabel !== null) {
				setOptions("cameraLabel", null);
			}
			return;
		}
		const camera = findCamera(cameraList, rawOptions.cameraID);
		if (camera && rawOptions.cameraLabel !== camera.display_name) {
			setOptions("cameraLabel", camera.display_name);
		}
	});

	createEffect(() => {
		if (!cameraMenuOpen() || !openCameraSettingsWhenReady()) return;
		const camera = rawOptions.cameraID
			? findCamera(devices.cameras, rawOptions.cameraID)
			: undefined;
		if (!camera) return;
		setCameraInitialSettings(camera);
		setOpenCameraSettingsWhenReady(false);
	});

	createEffect(() => {
		if (!microphoneMenuOpen() || !openMicrophoneSettingsWhenReady()) return;
		const mic = rawOptions.micName
			? findMicrophone(devices.microphones, rawOptions.micName)
			: undefined;
		if (!mic) return;
		setMicrophoneInitialSettings(mic);
		setOpenMicrophoneSettingsWhenReady(false);
	});

	const options = {
		screen: () => {
			let screen: CaptureDisplay | undefined;

			if (rawOptions.captureTarget.variant === "display") {
				const screenId = rawOptions.captureTarget.id;
				screen =
					screens.data?.find((s) => s.id === screenId) ?? screens.data?.[0];
			} else if (rawOptions.captureTarget.variant === "area") {
				const screenId = rawOptions.captureTarget.screen;
				screen =
					screens.data?.find((s) => s.id === screenId) ?? screens.data?.[0];
			}

			return screen;
		},
		window: () => {
			let win: CaptureWindow | undefined;

			if (rawOptions.captureTarget.variant === "window") {
				const windowId = rawOptions.captureTarget.id;
				win = windows.data?.find((s) => s.id === windowId) ?? windows.data?.[0];
			}

			return win;
		},
		camera: () => {
			if (!rawOptions.cameraID) return undefined;
			return findCamera(devices.cameras, rawOptions.cameraID);
		},
		micName: () =>
			rawOptions.micName != null
				? findMicrophone(devices.microphones, rawOptions.micName)
				: undefined,
		// Selected-but-unplugged devices (e.g. undocked laptop): the selection is
		// remembered, the row shows "Not connected", and the effects below
		// re-apply the device when it reappears.
		cameraDisconnected: () =>
			rawOptions.cameraID != null &&
			!devices.isPending &&
			!findCamera(devices.cameras, rawOptions.cameraID),
		micDisconnected: () =>
			rawOptions.micName != null &&
			!devices.isPending &&
			!findMicrophone(devices.microphones, rawOptions.micName),
		target: (): ScreenCaptureTarget | undefined => {
			switch (rawOptions.captureTarget.variant) {
				case "display": {
					const screen = options.screen();
					if (!screen) return;
					return { variant: "display", id: screen.id };
				}
				case "window": {
					const window = options.window();
					if (!window) return;
					return { variant: "window", id: window.id };
				}
				case "area": {
					const screen = options.screen();
					if (!screen) return;
					return {
						variant: "area",
						bounds: rawOptions.captureTarget.bounds,
						screen: screen.id,
					};
				}
				case "cameraOnly":
					return rawOptions.captureTarget as ScreenCaptureTarget;
			}
		},
	};

	// Re-apply a remembered device when it reappears (e.g. plugging back into a
	// dock). The mount-time restore quick-fails while the device is away, so
	// without this the row would claim a device the backend isn't using.
	let micPresence: { name: string; present: boolean } | undefined;
	createEffect(() => {
		const name = rawOptions.micName;
		if (name == null || devices.isPending) {
			micPresence = undefined;
			return;
		}
		const matched = findMicrophone(devices.microphones, name);
		// Mid-recording device changes are the backend watcher's job; keep the
		// last idle observation so the reclaim runs once the recording ends.
		if (isRecording()) return;
		const previous = micPresence;
		micPresence = { name, present: !!matched };
		const reappeared = previous?.present === false && previous.name === name;
		if (matched && reappeared) {
			commands
				.setMicInput(name)
				.catch((error) =>
					console.error("Failed to restore reconnected microphone:", error),
				);
		}
	});

	let cameraPresence: { key: string; present: boolean } | undefined;
	createEffect(() => {
		const id = rawOptions.cameraID;
		if (id == null || devices.isPending) {
			cameraPresence = undefined;
			return;
		}
		const key = JSON.stringify(id);
		const present = !!findCamera(devices.cameras, id);
		if (isRecording()) return;
		const previous = cameraPresence;
		cameraPresence = { key, present };
		if (present && previous?.present === false && previous.key === key) {
			commands
				.setCameraInput(id, false)
				.catch((error) =>
					console.error("Failed to restore reconnected camera:", error),
				);
		}
	});

	const initialSourceKind = (): "display" | "window" | "area" | "camera" => {
		const variant = rawOptions.captureTarget.variant;
		if (variant === "display" || variant === "window" || variant === "area") {
			return variant;
		}
		if (variant === "cameraOnly") return "camera";
		return "display";
	};
	const [preferredSourceKind, setPreferredSourceKind] = createSignal<
		"display" | "window" | "area" | "camera"
	>(initialSourceKind());
	createEffect(() => {
		const mode = rawOptions.targetMode;
		if (mode) setPreferredSourceKind(mode);
	});

	const toggleTargetMode = async (
		mode: "display" | "window" | "area" | "camera",
	) => {
		if (isRecording()) return;
		setPreferredSourceKind(mode);
		const nextMode = rawOptions.targetMode === mode ? null : mode;
		if (nextMode) {
			if (nextMode === "camera") {
				setOptions(
					"captureTarget",
					reconcile({ variant: "cameraOnly" } as ScreenCaptureTarget),
				);
				setOptions("captureSystemAudio", false);
			}
			await commands.openTargetSelectOverlays(
				null,
				null,
				nextMode as RecordingTargetMode,
			);
			setOptions({ targetMode: nextMode, targetModeSource: "main" });
		} else {
			// Toggling the active mode off is a user cancel of the picker.
			setOptions({ targetMode: nextMode, targetModeDismissal: "cancelled" });
			await commands.closeTargetSelectOverlays();
		}
	};

	createEffect(() => {
		const target = options.target();
		if (!target) return;
		const screen = options.screen();
		if (!screen) return;

		if (target.variant === "window" && windows.data?.length === 0) {
			setOptions(
				"captureTarget",
				reconcile({ variant: "display", id: screen.id }),
			);
		}
	});

	const signIn = createSignInMutation();
	const stopRecording = createMutation(() => ({
		mutationFn: async () => {
			if (stopRequested()) return;
			const request = {
				cleanCaptureGeneration: cleanCapture.data?.generation,
			};
			stopRequest = request;
			setStopRequested(true);
			await runRecordingStopRequest({
				stop: () => commands.stopRecording(),
				isCurrent: () => stopRequest === request,
				onError: (error) => {
					stopErrorRequest = request;
					setStopError(error instanceof Error ? error.message : String(error));
				},
				onSettled: () => {
					stopRequest = undefined;
					setStopRequested(false);
				},
			});
		},
	}));

	const openCameraMenu = (
		initialSettings: CameraWithDetails | null,
		openSettingsWhenReady = false,
	) => {
		setEnableDeviceQueries(true);
		setCameraInitialSettings(initialSettings);
		setOpenCameraSettingsWhenReady(
			openSettingsWhenReady && initialSettings === null,
		);
		setCameraMenuOpen(true);
		setDisplayMenuOpen(false);
		setWindowMenuOpen(false);
		setRecordingsMenuOpen(false);
		setScreenshotsMenuOpen(false);
		setModeInfoMenuOpen(false);
		setMicrophoneMenuOpen(false);
	};

	const openMicrophoneMenu = (
		initialSettings: MicrophoneWithDetails | null,
		openSettingsWhenReady = false,
	) => {
		setEnableDeviceQueries(true);
		setMicrophoneInitialSettings(initialSettings);
		setOpenMicrophoneSettingsWhenReady(
			openSettingsWhenReady && initialSettings === null,
		);
		setMicrophoneMenuOpen(true);
		setDisplayMenuOpen(false);
		setWindowMenuOpen(false);
		setRecordingsMenuOpen(false);
		setScreenshotsMenuOpen(false);
		setModeInfoMenuOpen(false);
		setCameraMenuOpen(false);
	};

	const [openingProject, setOpeningProject] = createSignal(false);
	const openProjectPicker = async () => {
		if (isRecording() || openingProject() || editorRecordingFlow()) return;
		setOpeningProject(true);
		try {
			const path = await commands.pickLocalProject();
			if (!path) return;
			await commands.openLocalProject(path);
			await hideCurrentWindow();
		} catch (error) {
			toast.error(
				`无法打开工程：${error instanceof Error ? error.message : String(error)}`,
			);
		} finally {
			setOpeningProject(false);
		}
	};

	const openRecording = async (recording: RecordingWithPath) => {
		if (recording.mode === "studio") {
			let projectPath = recording.path;
			try {
				const meta = await commands.getRecordingMetaByPath(projectPath);
				if (recordingMetaNeedsRecovery(meta)) {
					projectPath = await commands.recoverRecording(projectPath);
				}
			} catch (error) {
				console.error("Failed to recover recording:", error);
				await dialog
					.message(recordingOpenErrorMessage(error, projectPath), {
						title: "Recover Recording",
						kind: "error",
					})
					.catch((dialogError: unknown) => {
						console.error(
							"Failed to show recording recovery error",
							dialogError,
						);
					});
				return;
			}

			await commands.showWindow({
				Editor: { project_path: projectPath },
			});
		} else {
			const link = recording.sharing?.link;
			if (!link) {
				toast.error(localize("This recording isn't ready to open yet."));
				return;
			}
			await shell.open(link);
		}

		await hideCurrentWindow();
	};

	const openScreenshot = async (screenshot: ScreenshotWithPath) => {
		await commands.showWindow({
			ScreenshotEditor: { path: screenshot.path },
		});
	};

	const BaseControls = () => (
		<div class="jk-device-controls space-y-2">
			<div>
				<CameraSelect
					disabled={enableDeviceQueries() && devices.isPending}
					options={devices.cameras}
					value={options.camera() ?? null}
					selectedLabel={rawOptions.cameraLabel}
					isSelected={rawOptions.cameraID != null}
					disconnected={options.cameraDisconnected()}
					onChange={(c) => {
						if (!c) {
							setOptions("cameraLabel", null);
							setCamera.mutate({ model: null });
						} else if (c.model_id) {
							setOptions("cameraLabel", c.display_name);
							setCamera.mutate({ model: { ModelID: c.model_id } });
						} else {
							setOptions("cameraLabel", c.display_name);
							setCamera.mutate({ model: { DeviceID: c.device_id } });
						}
					}}
					permissions={currentPermissions()}
					onOpen={() => openCameraMenu(null)}
					onOpenSettings={() =>
						openCameraMenu(
							options.camera() ?? null,
							rawOptions.cameraID != null,
						)
					}
				/>
			</div>
			<div>
				<MicrophoneSelect
					disabled={enableDeviceQueries() && devices.isPending}
					options={devices.microphones.map((m) => m.name)}
					value={rawOptions.micName ?? null}
					disconnected={options.micDisconnected()}
					onChange={(v) => setMicInput.mutate(v)}
					permissions={currentPermissions()}
					onOpen={() => openMicrophoneMenu(null)}
					onOpenSettings={
						rawOptions.micName
							? () =>
									openMicrophoneMenu(
										options.micName() ?? null,
										rawOptions.micName != null,
									)
							: undefined
					}
				/>
			</div>
			<div>
				<SystemAudio />
			</div>
		</div>
	);

	const activeSourceKind = () => rawOptions.targetMode ?? preferredSourceKind();

	const TargetSelectionHome = () => (
		<div class="workspace-recording-home flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto pb-1 w-full">
			<section>
				<h3>{localize("捕获来源")}</h3>
				<div class="jk-capture-targets flex flex-col gap-2 w-full text-xs text-gray-11">
					<div class="flex flex-row gap-2 items-stretch w-full">
						<div
							class="jk-source-split flex flex-1 items-stretch overflow-hidden"
							data-active={
								activeSourceKind() === "display" || displayMenuOpen()
									? "true"
									: undefined
							}
						>
							<TargetTypeButton
								selected={activeSourceKind() === "display"}
								Component={IconMdiMonitor}
								disabled={isRecording() || styleBusy()}
								onClick={() => {
									toggleTargetMode("display");
								}}
								name={localize("屏幕")}
								class="flex-1 rounded-none border-0 shadow-none focus-visible:ring-0 focus-visible:ring-offset-0 pl-4"
							/>
							<TargetDropdownButton
								class="jk-source-chev rounded-none focus-visible:ring-0 focus-visible:ring-offset-0"
								ref={displayTriggerRef}
								disabled={isRecording() || styleBusy()}
								expanded={displayMenuOpen()}
								onClick={() => {
									setPreferredSourceKind("display");
									setDisplayMenuOpen((prev) => {
										const next = !prev;
										if (next) {
											setWindowMenuOpen(false);
										}
										return next;
									});
								}}
								aria-haspopup="menu"
								aria-label={localize("Choose display")}
							/>
						</div>
						<div
							class="jk-source-split flex flex-1 items-stretch overflow-hidden"
							data-active={
								activeSourceKind() === "window" || windowMenuOpen()
									? "true"
									: undefined
							}
						>
							<TargetTypeButton
								selected={activeSourceKind() === "window"}
								Component={IconLucideAppWindowMac}
								disabled={isRecording() || styleBusy()}
								onClick={() => {
									toggleTargetMode("window");
								}}
								name={localize("窗口")}
								class="flex-1 rounded-none border-0 shadow-none focus-visible:ring-0 focus-visible:ring-offset-0 pl-4"
							/>
							<TargetDropdownButton
								class="jk-source-chev rounded-none focus-visible:ring-0 focus-visible:ring-offset-0"
								ref={windowTriggerRef}
								disabled={isRecording() || styleBusy()}
								expanded={windowMenuOpen()}
								onClick={() => {
									setPreferredSourceKind("window");
									setWindowMenuOpen((prev) => {
										const next = !prev;
										if (next) {
											setDisplayMenuOpen(false);
										}
										return next;
									});
								}}
								aria-haspopup="menu"
								aria-label={localize("Choose window")}
							/>
						</div>
					</div>
					<div class="flex flex-row gap-2 items-stretch w-full">
						<TargetTypeButton
							selected={activeSourceKind() === "area"}
							Component={IconMaterialSymbolsScreenshotFrame2Rounded}
							disabled={isRecording() || styleBusy()}
							onClick={() => {
								toggleTargetMode("area");
							}}
							name={localize("区域")}
							class="flex-1"
						/>
						<TargetTypeButton
							selected={activeSourceKind() === "camera"}
							Component={IconLucideVideo}
							disabled={isRecording() || styleBusy()}
							onClick={() => {
								toggleTargetMode("camera");
							}}
							name={localize("仅摄像头")}
							class="flex-1"
						/>
					</div>
				</div>
			</section>
			<section>
				<h3>{localize("设备与声音")}</h3>
				<BaseControls />
			</section>
		</div>
	);

	const startSignInCleanup = listen("start-sign-in", async () => {
		const revealGeneration = (await commands.getCleanCaptureState()).generation;
		const abort = new AbortController();
		for (const win of await getAllWebviewWindows()) {
			if (win.label.startsWith("target-select-overlay")) {
				await win.setIgnoreCursorEvents(true);
				await win.hide();
			}
		}

		await signIn.mutateAsync(abort).catch(() => {});

		for (const win of await getAllWebviewWindows()) {
			if (win.label.startsWith("target-select-overlay")) {
				await win.setIgnoreCursorEvents(false);
				await commands.revealCaptureWindow(revealGeneration, win.label);
			}
		}
	});
	onCleanup(() => startSignInCleanup.then((cb) => cb()));

	return (
		<div onMouseEnter={handleMouseEnter} class="jianku-workspace relative">
			<Show when={cleanCapture.data?.phase === "awaitingShortcut"}>
				<div
					class="absolute inset-0 z-50 flex flex-col justify-center gap-4 p-5 bg-gray-2"
					role="dialog"
					aria-label={
						cleanCapture.data?.mode === "instant"
							? localize("Clean Instant recording")
							: localize("Clean Studio recording")
					}
				>
					<strong>{localize("录制时隐藏应用预览和控制条")}</strong>
					<p class="text-sm">
						{cleanCapture.data?.mode === "instant"
							? localize(
									"The selected camera will appear in the recording as shown in its preview. The app preview and controls will be hidden.",
								)
							: localize(
									"The selected camera will remain on a separate editable track. The app preview and controls will be hidden.",
								)}
					</p>
					<p class="text-sm">
						{localize("Press")} <strong>{cleanCapture.data?.shortcut}</strong>{" "}
						{localize("to start, then use it to stop.")}{" "}
						{cleanCapture.data?.mode === "instant"
							? localize("Open the app to stop and show controls.")
							: localize("Open the app to pause and show controls.")}
					</p>
					<button
						type="button"
						class="rounded-lg border border-gray-5 px-4 py-2"
						disabled={stopRequested()}
						onClick={() => stopRecording.mutate()}
					>
						{localize("Cancel")}
					</button>
				</div>
			</Show>
			<WindowChromeHeader>
				<div
					class={cx(
						"flex flex-1 items-center gap-2 pr-3.5 text-xs text-[var(--jk-muted)]",
						ostype() === "macos" ? "pl-[78px]" : "pl-4",
					)}
					data-tauri-drag-region
				>
					<div
						class="flex items-center gap-2 text-[13px] font-semibold text-[var(--jk-ink)]"
						data-tauri-drag-region
					>
						<span class="jk-brand-glyph flex size-5 items-center justify-center text-[var(--jk-needle)]">
							<svg
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="1.85"
								stroke-linecap="round"
								stroke-linejoin="round"
								class="size-4.5"
								aria-hidden="true"
							>
								<g transform="translate(12 12) scale(1.22) translate(-12 -12)">
									<path d="M10.1 14.8H6.6c-1.2 0-1.8-.8-1.8-2V8.3c0-1.4 1-2 2.4-1.8l6.3.8c1.1.2 1.6 1 1.6 2.1 0 .9-.6 1.4-1.6 1.6-1.4.3-2.3.8-2.4 2.1" />
									<path d="M11.1 12.6v2.8c0 1.1.8 1.8 1.9 1.9l4.6.4c1 .1 1.7-.6 1.7-1.7v-3.3c0-1.1-.8-1.6-1.9-1.4l-4.5.9" />
								</g>
							</svg>
						</span>
						<span data-tauri-drag-region>{localize("简库镜传 Next")}</span>
					</div>
					<span class="flex-1" data-tauri-drag-region />
					<LeicaSeedDots />
					<LeicaThemeToggle />
					<MainWindowPinButton />
					<EditorButton
						type="button"
						aria-label={localize("应用设置")}
						title={localize("应用设置")}
						onClick={() =>
							void commands.showWindow({ Settings: { page: "general" } })
						}
						leftIcon={<IconLucideSettings />}
					/>
				</div>
			</WindowChromeHeader>
			<header class="workspace-top">
				<MotionGroup class="workspace-modes" label={localize("工作模式")}>
					<button
						type="button"
						aria-pressed={workspaceMode() === "recording"}
						ref={(element) => {
							workspaceModeButtons.recording = element;
						}}
						class={workspaceMode() === "recording" ? "is-selected" : ""}
						disabled={presentationStatus()?.active || presentationBusy()}
						title={presentationStatus()?.active ? "停止演示后切换" : "录屏模式"}
						onClick={() =>
							void changeWorkspaceMode("recording").catch((error) =>
								toast.error(String(error)),
							)
						}
					>
						<IconLucideVideo />
						{localize("录屏")}
					</button>
					<button
						type="button"
						aria-pressed={workspaceMode() === "presentation"}
						ref={(element) => {
							workspaceModeButtons.presentation = element;
						}}
						class={workspaceMode() === "presentation" ? "is-selected" : ""}
						disabled={
							isRecording() ||
							mobileActive() ||
							!!editorRecordingFlow() ||
							presentationBusy()
						}
						onClick={() =>
							void changeWorkspaceMode("presentation").catch((error) =>
								toast.error(String(error)),
							)
						}
					>
						<IconLucidePresentation />
						{localize("演示")}
					</button>
				</MotionGroup>
				<nav class="workspace-toolbar" aria-label={localize("工程与工具")}>
					<button
						type="button"
						disabled={
							isRecording() ||
							mobileActive() ||
							openingProject() ||
							!!editorRecordingFlow() ||
							presentationStatus()?.active
						}
						onClick={() => void openProjectPicker()}
					>
						<IconLucideFolderOpen />
						{openingProject() ? localize("正在打开…") : localize("打开工程")}
					</button>
					<button
						type="button"
						disabled={
							isRecording() || mobileActive() || presentationStatus()?.active
						}
						onClick={async () => {
							if (!(await changeWorkspaceMode("recording"))) return;
							closeAllMenuPanels();
							setRecordingsMenuOpen(true);
						}}
					>
						<IconLucideSquarePlay />
						{localize("录制库")}
					</button>
					<button
						type="button"
						disabled={
							isRecording() || mobileActive() || presentationStatus()?.active
						}
						onClick={async () => {
							if (!(await changeWorkspaceMode("recording"))) return;
							closeAllMenuPanels();
							setScreenshotsMenuOpen(true);
						}}
					>
						<IconLucideImage />
						{localize("截图库")}
					</button>
					<details class="workspace-tools">
						<summary>
							{localize("更多工具")}
							<IconLucideChevronDown />
						</summary>
						<div class="workspace-tools-menu">
							<button
								type="button"
								onClick={(event) => {
									event.currentTarget
										.closest("details")
										?.removeAttribute("open");
									void openTeleprompter();
								}}
							>
								<IconLucideScanText />
								{localize("提词器")}
							</button>
							<button
								type="button"
								onClick={(event) => {
									event.currentTarget
										.closest("details")
										?.removeAttribute("open");
									void commands.showWindow({ Settings: { page: "quality" } });
								}}
							>
								<IconLucideSettings />
								{localize("录制设置")}
							</button>
							<button
								type="button"
								onClick={(event) => {
									event.currentTarget
										.closest("details")
										?.removeAttribute("open");
									void commands.showWindow({ Settings: { page: "hotkeys" } });
								}}
							>
								<IconLucideSettings />
								{localize("快捷键设置")}
							</button>
						</div>
					</details>
				</nav>
			</header>
			<WorkspaceLayout
				mode={workspaceMode()}
				source={recordSource()}
				menuOpen={!!activeMenu()}
				preview={
					<CaptureStage
						style={captureStyle()}
						cameraEnabled={
							!!rawOptions.cameraID &&
							(recordSource() === "desktop" ||
								workspaceMode() === "presentation")
						}
					/>
				}
				inspector={
					<CaptureAppearance
						blocked={isRecording() || mobileActive() || presentationBusy()}
						onStyle={setCaptureStyle}
						onBusy={setStyleBusy}
					/>
				}
			>
				<MotionSwitch
					value={workspaceMode()}
					kind="subpage"
					order={["recording", "presentation"]}
					class="jk-workspace-switch"
					focusFallback={() => workspaceModeButtons[workspaceMode()]}
				>
					{(displayedMode) => (
						<>
							<MotionPanel visible={displayedMode() === "presentation"}>
								<Presentation
									blocked={
										isRecording() ||
										mobileActive() ||
										!!editorRecordingFlow() ||
										styleBusy()
									}
									captureStyle={captureStyle()}
									cameraEnabled={!!rawOptions.cameraID}
									onStatus={setPresentationStatus}
									onBusy={setPresentationBusy}
								/>
							</MotionPanel>
							<MotionPanel
								class="workspace-recording"
								testId="recording-panel"
								visible={displayedMode() === "recording"}
							>
								<MotionGroup
									class="workspace-sources"
									label={localize("录制来源")}
								>
									<button
										type="button"
										class={recordSource() === "desktop" ? "is-selected" : ""}
										aria-pressed={recordSource() === "desktop"}
										ref={(element) => {
											recordSourceButtons.desktop = element;
										}}
										disabled={mobileActive()}
										onClick={() => setRecordSource("desktop")}
									>
										{localize("电脑屏幕")}
									</button>
									<button
										type="button"
										class={recordSource() === "mobile" ? "is-selected" : ""}
										aria-pressed={recordSource() === "mobile"}
										ref={(element) => {
											recordSourceButtons.mobile = element;
										}}
										disabled={isRecording() || !!editorRecordingFlow()}
										onClick={() => {
											closeAllMenuPanels();
											setRecordSource("mobile");
										}}
									>
										{localize("手机与平板")}
									</button>
								</MotionGroup>
								<MotionPresence
									class="workspace-recording-heading"
									visible={recordSource() === "desktop" && !activeMenu()}
								>
									<Mode
										locked={isRecording() || !!editorRecordingFlow()}
										onInfoClick={() => {
											closeAllMenuPanels();
											setModeInfoMenuOpen(true);
										}}
									/>
									<Show when={editorRecordingFlow()}>
										<button
											type="button"
											class="studio-secondary"
											onClick={() => void cancelEditorRecordingFlow()}
										>
											{localize("返回编辑器")}
										</button>
									</Show>
								</MotionPresence>
								<MotionSwitch
									value={recordSource()}
									kind="subpage"
									order={["desktop", "mobile"]}
									class="jk-source-switch"
									focusFallback={() => recordSourceButtons[recordSource()]}
								>
									{(displayedSource) => (
										<>
											<MotionPanel
												class="flex flex-1 min-h-0 flex-col"
												visible={displayedSource() === "desktop"}
												testId="desktop-recorder"
											>
												<Show
													when={
														!isActivelyRecording() &&
														recordingErrors().length > 0
													}
												>
													<div
														role="alert"
														tabIndex={0}
														class="max-h-20 shrink-0 space-y-1 overflow-auto whitespace-pre-wrap break-words rounded-lg bg-red-3 p-2 text-sm text-red-11"
													>
														<For each={recordingErrors()}>
															{(error) => <p>{error}</p>}
														</For>
													</div>
												</Show>
												<div class="workspace-recording-body">
													<Show when={signIn.isPending}>
														<div class="flex absolute inset-0 justify-center items-center bg-gray-1 animate-in fade-in">
															<div class="flex flex-col gap-4 justify-center items-center">
																<span>{localize("Signing In...")}</span>

																<Button
																	onClick={() => {
																		signIn.variables?.abort();
																		signIn.reset();
																	}}
																	variant="gray"
																	class="w-full"
																>
																	{localize("Cancel Sign In")}
																</Button>
															</div>
														</div>
													</Show>
													<Show when={!signIn.isPending}>
														<MotionSwitch
															value={activeMenu()}
															kind="subpage"
															order={[
																null,
																"display",
																"window",
																"recording",
																"screenshot",
																"modeInfo",
																"camera",
																"microphone",
															]}
															class="flex flex-col flex-1 min-h-0"
														>
															{(menu) => (
																<>
																	<MotionPanel
																		class="flex flex-1 min-h-0 flex-col"
																		visible={!menu()}
																	>
																		<div
																			class="jk-disclosure-collapse"
																			data-open={
																				ostype() === "macos" &&
																				rawOptions.mode !== "screenshot" &&
																				rawOptions.captureTarget.variant ===
																					"window"
																					? "true"
																					: "false"
																			}
																		>
																			<div class="jk-disclosure-collapse-inner">
																				<WindowCaptureOptions
																					disabled={
																						isRecording() || styleBusy()
																					}
																				/>
																			</div>
																		</div>
																		<TargetSelectionHome />
																		<p class="workspace-recording-note">
																			{localize(
																				"屏幕与窗口支持独立选择；录制结束后可在编辑器调整画面、镜头与光标。",
																			)}
																		</p>
																	</MotionPanel>
																	<Show when={menu()} keyed>
																		{(variant) =>
																			variant === "display" ? (
																				<TargetMenuPanel
																					variant="display"
																					targets={displayTargetsData()}
																					isLoading={displayMenuLoading()}
																					errorMessage={displayErrorMessage()}
																					onSelect={selectDisplayTarget}
																					disabled={
																						isRecording() || styleBusy()
																					}
																					onBack={() => {
																						setDisplayMenuOpen(false);
																						displayTriggerRef?.focus();
																					}}
																				/>
																			) : variant === "window" ? (
																				<div class="flex flex-col flex-1 min-h-0 gap-2">
																					<Show
																						when={
																							ostype() === "macos" &&
																							rawOptions.mode !== "screenshot"
																						}
																					>
																						<WindowCaptureOptions
																							disabled={
																								isRecording() || styleBusy()
																							}
																						/>
																					</Show>
																					<TargetMenuPanel
																						variant="window"
																						targets={windowTargetsData()}
																						isLoading={windowMenuLoading()}
																						errorMessage={windowErrorMessage()}
																						onSelect={selectWindowTarget}
																						disabled={
																							isRecording() || styleBusy()
																						}
																						onBack={() => {
																							setWindowMenuOpen(false);
																							windowTriggerRef?.focus();
																						}}
																					/>
																				</div>
																			) : variant === "recording" ? (
																				<TargetMenuPanel
																					variant="recording"
																					targets={recordingsData()}
																					isLoading={recordings.isPending}
																					errorMessage={
																						recordings.error
																							? "Failed to load recordings"
																							: undefined
																					}
																					onSelect={openRecording}
																					disabled={
																						isRecording() || styleBusy()
																					}
																					onBack={() => {
																						setRecordingsMenuOpen(false);
																					}}
																					onViewAll={async () => {
																						await commands.showWindow({
																							Settings: {
																								page: "recordings",
																							},
																						});
																					}}
																					uploadProgress={uploadProgress}
																					reuploadingPaths={reuploadingPaths()}
																					onReupload={handleReupload}
																					onRefetch={refreshRecordings}
																				/>
																			) : variant === "screenshot" ? (
																				<TargetMenuPanel
																					variant="screenshot"
																					targets={screenshotsData()}
																					isLoading={screenshots.isPending}
																					errorMessage={
																						screenshots.error
																							? "Failed to load screenshots"
																							: undefined
																					}
																					onSelect={openScreenshot}
																					disabled={
																						isRecording() || styleBusy()
																					}
																					onBack={() => {
																						setScreenshotsMenuOpen(false);
																					}}
																					onViewAll={async () => {
																						await commands.showWindow({
																							Settings: {
																								page: "screenshots",
																							},
																						});
																					}}
																				/>
																			) : variant === "camera" ? (
																				<TargetMenuPanel
																					variant="camera"
																					targets={devices.cameras}
																					selectedTarget={
																						options.camera() ?? null
																					}
																					isLoading={devices.isPending}
																					onSelect={(c) => {
																						if (!c) {
																							setOptions("cameraLabel", null);
																							setCamera.mutate({
																								model: null,
																							});
																						} else if (c.model_id) {
																							setOptions(
																								"cameraLabel",
																								c.display_name,
																							);
																							setCamera.mutate({
																								model: {
																									ModelID: c.model_id,
																								},
																							});
																						} else {
																							setOptions(
																								"cameraLabel",
																								c.display_name,
																							);
																							setCamera.mutate({
																								model: {
																									DeviceID: c.device_id,
																								},
																							});
																						}
																						setCameraMenuOpen(false);
																						setCameraInitialSettings(null);
																					}}
																					disabled={
																						isRecording() || styleBusy()
																					}
																					onBack={() => {
																						setCameraMenuOpen(false);
																						setCameraInitialSettings(null);
																					}}
																					permissions={currentPermissions()}
																					deviceSettings={
																						deviceSettings() ?? undefined
																					}
																					onCameraSettingsChange={(
																						camera,
																						settings,
																					) => {
																						void setCameraDeviceSettings(
																							camera,
																							settings,
																						);
																					}}
																					compatibilityStudioMode={compatibilityStudioMode()}
																					initialSettingsTarget={cameraInitialSettings()}
																				/>
																			) : variant === "microphone" ? (
																				<TargetMenuPanel
																					variant="microphone"
																					targets={devices.microphones}
																					selectedTarget={
																						options.micName() ?? null
																					}
																					isLoading={devices.isPending}
																					onSelect={(v) => {
																						setMicInput.mutate(v?.name ?? null);
																						setMicrophoneMenuOpen(false);
																						setMicrophoneInitialSettings(null);
																					}}
																					disabled={
																						isRecording() || styleBusy()
																					}
																					onBack={() => {
																						setMicrophoneMenuOpen(false);
																						setMicrophoneInitialSettings(null);
																					}}
																					permissions={currentPermissions()}
																					deviceSettings={
																						deviceSettings() ?? undefined
																					}
																					onMicrophoneSettingsChange={(
																						key,
																						settings,
																					) => {
																						void setMicrophoneDeviceSettings(
																							key,
																							settings,
																						);
																					}}
																					compatibilityStudioMode={compatibilityStudioMode()}
																					initialSettingsTarget={microphoneInitialSettings()}
																				/>
																			) : (
																				<ModeInfoPanel
																					onBack={() => {
																						setModeInfoMenuOpen(false);
																					}}
																				/>
																			)
																		}
																	</Show>
																</>
															)}
														</MotionSwitch>
													</Show>
												</div>
											</MotionPanel>
											<MotionPanel visible={displayedSource() === "mobile"}>
												<Suspense
													fallback={
														<Show
															when={
																displayedMode() === "recording" &&
																displayedSource() === "mobile"
															}
														>
															<div class="studio-empty" role="status">
																{localize("正在查找移动设备…")}
															</div>
														</Show>
													}
												>
													<MobileRecorder
														visible={
															displayedMode() === "recording" &&
															displayedSource() === "mobile"
														}
														blocked={
															isRecording() ||
															styleBusy() ||
															!!editorRecordingFlow() ||
															!!presentationStatus()?.active
														}
														onActive={(active) => {
															setMobileActive(active);
															if (active) {
																setRecordSource("mobile");
																setWorkspaceMode("recording");
															}
														}}
													/>
												</Suspense>
											</MotionPanel>
										</>
									)}
								</MotionSwitch>
							</MotionPanel>
						</>
					)}
				</MotionSwitch>
			</WorkspaceLayout>
			<Show when={isActivelyRecording()}>
				<div class="absolute inset-0 z-10 flex flex-col justify-end bg-gray-1/80 px-6 pb-8 backdrop-blur-xs">
					<div class="pointer-events-auto">
						<Show when={recordingErrors().length > 0}>
							<div
								role="alert"
								tabIndex={0}
								class="mb-3 max-h-20 space-y-1 overflow-auto whitespace-pre-wrap break-words rounded-lg bg-red-3 p-2 text-sm text-red-11"
							>
								<For each={recordingErrors()}>{(error) => <p>{error}</p>}</For>
							</div>
						</Show>
						<Show when={cleanCapture.data?.phase === "paused"}>
							<div class="mb-3 flex items-center justify-between gap-2 rounded-lg bg-gray-3 p-2 text-sm">
								<div class="min-w-0">
									<span>
										{localize(
											"Recording is paused. The app will hide before resuming.",
										)}
									</span>
								</div>
								<button
									type="button"
									class="rounded-md border border-gray-5 px-3 py-1"
									onClick={() =>
										void commands
											.resumeRecording()
											.catch((error: unknown) => toast.error(String(error)))
									}
								>
									{localize("Resume")}
								</button>
							</div>
						</Show>
						<button
							type="button"
							disabled={stopRequested()}
							onClick={() => stopRecording.mutate()}
							class="flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-red-9 px-4 text-sm font-medium text-white transition hover:bg-red-10 disabled:cursor-not-allowed disabled:opacity-60"
						>
							<Show
								when={!stopRequested()}
								fallback={<IconLucideLoader2 class="size-4 animate-spin" />}
							>
								<IconCapStopCircle class="size-4" />
							</Show>
							<span>{localize("Stop Recording")}</span>
						</button>
					</div>
				</div>
			</Show>
			<RecoveryToast />
		</div>
	);
}
