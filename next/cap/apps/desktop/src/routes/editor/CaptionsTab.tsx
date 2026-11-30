import { Button } from "@cap/ui-solid";
import { Select as KSelect } from "@kobalte/core/select";
import { appLocalDataDir, join } from "@tauri-apps/api/path";
import { exists } from "@tauri-apps/plugin-fs";
import { cx } from "cva";
import {
	createEffect,
	createMemo,
	createSignal,
	For,
	on,
	onCleanup,
	onMount,
	Show,
} from "solid-js";
import { produce } from "solid-js/store";
import toast from "solid-toast";
import { MotionGroup, MotionSwitch } from "~/components/InterfaceMotion";
import { MotionText } from "~/components/MotionText";
import { Toggle } from "~/components/Toggle";
import Tooltip from "~/components/Tooltip";
import { generalSettingsStore } from "~/store";
import {
	CAPTION_STYLE_PRESETS,
	type CaptionAnimation,
	type CaptionHighlightStyle,
	type CaptionStylePreset,
	defaultCaptionSettings,
	type EditorCaptionSettings,
} from "~/store/captions";
import { t as localize } from "~/utils/i18n";
import type { OrganizationBrandColorSwatch } from "~/utils/organization-branding";
import {
	type CloudAsrProvider,
	type CloudAsrSettings,
	commands,
	events,
} from "~/utils/tauri";
import IconCapChevronDown from "~icons/cap/chevron-down";
import IconCapCircleCheck from "~icons/cap/circle-check";
import IconLucideCloud from "~icons/lucide/cloud";
import IconLucideCpu from "~icons/lucide/cpu";
import IconLucideDownload from "~icons/lucide/download";
import IconLucideEye from "~icons/lucide/eye";
import IconLucideEyeOff from "~icons/lucide/eye-off";
import IconLucideInfo from "~icons/lucide/info";
import IconLucideTrash2 from "~icons/lucide/trash-2";
import {
	applyCaptionResultToProject,
	CAPTION_MODEL_FOLDER,
	DEFAULT_CAPTION_MODEL,
	DEFAULT_WHISPER_CAPTION_MODEL,
	getCaptionGenerationErrorMessage,
	getModelPath,
	mapEditedTimeToSource,
	PARAKEET_DIR_MODELS,
	resolveCaptionModel,
	sourceCaptionId,
	supportsParakeetTranscription,
	syncCaptionWordsWithText,
	transcribeEditorCaptions,
} from "./captions";
import { useEditorContext } from "./context";
import {
	CAPTION_ANIMATION_OPTIONS,
	CAPTION_HIGHLIGHT_STYLE_OPTIONS,
	CAPTION_POSITION_OPTIONS,
	FONT_OPTIONS,
	getTextWeightLabel,
	HexColorInput,
	TEXT_WEIGHT_OPTIONS,
} from "./text-style";
import {
	EditorButton,
	Field,
	Input,
	MenuItem,
	MenuItemList,
	PopperContent,
	Section,
	SectionLabel,
	Slider,
	Subfield,
	topLeftAnimateClasses,
	topSlideAnimateClasses,
} from "./ui";

const selectTriggerClass =
	"flex flex-row gap-1.5 items-center px-2 h-7 max-w-full rounded-[7px] text-[13px] transition-colors outline-hidden bg-ed-ctl text-ed-text-1 hover:bg-ed-ctl-hover focus-visible:ring-1 focus-visible:ring-ed-accent disabled:text-ed-text-3";

type ResolvedCloudAsrSettings = {
	mode: string;
	provider: CloudAsrProvider;
	doubaoEndpoint: string;
	doubaoAppId: string;
	doubaoAccessToken: string;
	doubaoResourceId: string;
	qwenEndpoint: string;
	qwenApiKey: string;
	qwenModel: string;
	openaiEndpoint: string;
	openaiApiKey: string;
	openaiModel: string;
};

const DEFAULT_CLOUD_ASR: ResolvedCloudAsrSettings = {
	mode: "local",
	provider: "doubao",
	doubaoEndpoint:
		"https://openspeech.bytedance.com/api/v3/auc/bigmodel/recognize/flash",
	doubaoAppId: "",
	doubaoAccessToken: "",
	doubaoResourceId: "volc.bigasr.auc_turbo",
	qwenEndpoint:
		"https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions",
	qwenApiKey: "",
	qwenModel: "qwen3-asr-flash",
	openaiEndpoint: "https://api.openai.com/v1/audio/transcriptions",
	openaiApiKey: "",
	openaiModel: "whisper-1",
};

const CLOUD_ASR_PROVIDERS: ReadonlyArray<{
	id: CloudAsrProvider;
	label: string;
	hint: string;
}> = [
	{
		id: "doubao",
		label: "豆包大模型",
		hint: "火山引擎录音文件极速版（Flash），支持精准词级时间戳",
	},
	{
		id: "qwen",
		label: "通义千问",
		hint: "阿里云百炼 qwen3-asr-flash，自动语音分句并对齐时间轴",
	},
	{
		id: "openAiCompatible",
		label: "OpenAI 兼容",
		hint: "支持 OpenAI Whisper、Groq、硅基流动 SenseVoice 及自建网关",
	},
];

const OPENAI_COMPAT_PRESETS: ReadonlyArray<{
	label: string;
	endpoint: string;
	model: string;
}> = [
	{
		label: "OpenAI",
		endpoint: "https://api.openai.com/v1/audio/transcriptions",
		model: "whisper-1",
	},
	{
		label: "Groq Turbo",
		endpoint: "https://api.groq.com/openai/v1/audio/transcriptions",
		model: "whisper-large-v3-turbo",
	},
	{
		label: "硅基流动",
		endpoint: "https://api.siliconflow.cn/v1/audio/transcriptions",
		model: "FunAudioLLM/SenseVoiceSmall",
	},
];

interface ModelOption {
	name: string;
	label: string;
	modelName: string;
	size: string;
	description: string;
}

interface LanguageOption {
	code: string;
	label: string;
}

const MODEL_DOWNLOAD_STATUS_POLL_MS = 1000;

const MODEL_OPTIONS: ModelOption[] = [
	{
		name: "best",
		label: "Recommended",
		modelName: "parakeet-tdt-0.6b-v3 int8",
		size: "~640MB",
		description: "Best balance for most recordings",
	},
	{
		name: "best-max",
		label: "High Accuracy",
		modelName: "parakeet-tdt-0.6b-v3",
		size: "~2.4GB",
		description: "Larger download, higher accuracy",
	},
	{
		name: "small",
		modelName: "whisper.cpp small",
		label: "Small",
		size: "466MB",
		description: "Smallest download",
	},
	{
		name: "medium",
		modelName: "whisper.cpp medium",
		label: "Medium",
		size: "1.5GB",
		description: "Slower, more accurate",
	},
];

const LANGUAGE_OPTIONS: LanguageOption[] = [
	{ code: "auto", label: "Auto Detect" },
	{ code: "en", label: "English" },
	{ code: "es", label: "Spanish" },
	{ code: "fr", label: "French" },
	{ code: "de", label: "German" },
	{ code: "it", label: "Italian" },
	{ code: "pt", label: "Portuguese" },
	{ code: "nl", label: "Dutch" },
	{ code: "pl", label: "Polish" },
	{ code: "ru", label: "Russian" },
	{ code: "sk", label: "Slovak" },
	{ code: "tr", label: "Turkish" },
	{ code: "ja", label: "Japanese" },
	{ code: "ko", label: "Korean" },
	{ code: "zh", label: "Chinese" },
	{ code: "ar", label: "Arabic" },
	{ code: "hi", label: "Hindi" },
	{ code: "bn", label: "Bengali" },
	{ code: "ta", label: "Tamil" },
	{ code: "te", label: "Telugu" },
	{ code: "mr", label: "Marathi" },
	{ code: "gu", label: "Gujarati" },
	{ code: "pa", label: "Punjabi" },
	{ code: "ur", label: "Urdu" },
	{ code: "fa", label: "Persian" },
	{ code: "he", label: "Hebrew" },
];

const STYLE_PRESET_KEYS = new Set<keyof EditorCaptionSettings>([
	"font",
	"fontWeight",
	"size",
	"color",
	"backgroundColor",
	"backgroundOpacity",
	"outline",
	"outlineColor",
	"highlightColor",
	"activeWordHighlight",
	"highlightStyle",
	"animation",
	"uppercase",
	"fadeDuration",
]);

function hexToRgba(hex: string, opacityPercent: number) {
	const value = hex.replace("#", "");
	const alpha = Math.min(Math.max(opacityPercent / 100, 0), 1);
	if (value.length !== 6) return `rgba(0, 0, 0, ${alpha})`;
	const r = Number.parseInt(value.slice(0, 2), 16);
	const g = Number.parseInt(value.slice(2, 4), 16);
	const b = Number.parseInt(value.slice(4, 6), 16);
	return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function clampDownloadProgress(progress: number) {
	return Math.min(Math.max(progress, 0), 100);
}

function CaptionPresetPreview(props: { preset: CaptionStylePreset }) {
	const style = () => props.preset.style;
	const words = () => localize("让 字幕 出彩").split(" ");
	const emphasizeIndex = 2;

	const textShadow = () => {
		const outlineColor = style().outlineColor;
		return style().outline
			? `-1px -1px 0 ${outlineColor}, 1px -1px 0 ${outlineColor}, -1px 1px 0 ${outlineColor}, 1px 1px 0 ${outlineColor}`
			: "0 1px 2px rgba(0, 0, 0, 0.55)";
	};

	return (
		<div
			class="flex h-12 items-center justify-center overflow-hidden rounded-md"
			style={{ background: "linear-gradient(135deg, #4b4f57, #232427)" }}
		>
			<div
				class="flex items-center gap-1 rounded px-2 py-1"
				style={{
					background:
						style().backgroundOpacity > 0
							? hexToRgba(style().backgroundColor, style().backgroundOpacity)
							: "transparent",
				}}
			>
				<For each={words()}>
					{(word, index) => {
						const isEmphasized = () =>
							style().activeWordHighlight && index() === emphasizeIndex;
						const usePill = () =>
							isEmphasized() && style().highlightStyle === "pill";
						const useColor = () =>
							isEmphasized() && style().highlightStyle === "color";
						return (
							<span
								style={{
									"font-weight": `${style().fontWeight}`,
									"font-size": "11px",
									"line-height": "1.4",
									"text-transform": style().uppercase ? "uppercase" : "none",
									color: useColor() ? style().highlightColor : style().color,
									"text-shadow": textShadow(),
									background: usePill()
										? style().highlightColor
										: "transparent",
									"border-radius": usePill() ? "4px" : undefined,
									padding: usePill() ? "0 4px" : undefined,
								}}
							>
								{word}
							</span>
						);
					}}
				</For>
			</div>
		</div>
	);
}

export function CaptionsTab(props: {
	brandColorSwatches: OrganizationBrandColorSwatch[];
}) {
	const { project, setProject, editorInstance, editorState, setEditorState } =
		useEditorContext();

	const selectedCaptionIndex = () =>
		editorState.timeline.selection?.type === "caption" &&
		editorState.timeline.selection.indices.length === 1
			? editorState.timeline.selection.indices[0]
			: -1;

	const selectedCaptionSegment = () =>
		project.timeline?.captionSegments?.[selectedCaptionIndex()];

	const updateSelectedCaption = (
		update: (
			segment: NonNullable<ReturnType<typeof selectedCaptionSegment>>,
		) => void,
	) => {
		const index = selectedCaptionIndex();
		if (index < 0) return;

		setProject(
			produce((currentProject: typeof project) => {
				const timeline = currentProject.timeline;
				const timelineSegment = timeline?.captionSegments?.[index];
				if (!timeline || !timelineSegment) return;

				// Apply the edit to the rendered (output-time) segment so style
				// overrides take effect immediately and survive re-derivation.
				update(timelineSegment);

				// Route content/timing onto the source-time caption master so the
				// edit persists across future clip changes. Style overrides stay on
				// the track and are carried across by source id when re-derived.
				const sourceId = sourceCaptionId(timelineSegment.id);
				const source = currentProject.captions?.segments?.find(
					(segment) => segment.id === sourceId,
				);
				if (!source) return;

				const recordingSegments = editorInstance.recordings.segments;
				const sourceRange = { start: source.start, end: source.end };
				const start = mapEditedTimeToSource(
					timelineSegment.start,
					timeline.segments,
					recordingSegments,
					timeline.transitions ?? [],
					sourceRange,
					"outgoing",
					timeline.textSegments,
					timeline.mainTrackGaps,
				);
				const end = mapEditedTimeToSource(
					timelineSegment.end,
					timeline.segments,
					recordingSegments,
					timeline.transitions ?? [],
					sourceRange,
					"outgoing",
					timeline.textSegments,
					timeline.mainTrackGaps,
				);
				if (start !== null) source.start = start;
				if (end !== null) source.end = end;
				source.text = timelineSegment.text;
				source.words = syncCaptionWordsWithText(
					source.text,
					source.words,
					source.start,
					source.end,
				);
			}),
		);
	};

	const getSetting = <K extends keyof EditorCaptionSettings>(
		key: K,
	): NonNullable<EditorCaptionSettings[K]> =>
		(project?.captions?.settings?.[key] ??
			defaultCaptionSettings[key]) as NonNullable<EditorCaptionSettings[K]>;

	const updateCaptionSetting = <K extends keyof EditorCaptionSettings>(
		key: K,
		value: EditorCaptionSettings[K],
	) => {
		if (!project?.captions) return;

		setProject(
			"captions",
			"settings",
			produce((settings) => {
				settings[key] = value;
				if (STYLE_PRESET_KEYS.has(key)) {
					settings.preset = "custom";
				}
			}),
		);
	};

	const selectedPresetId = () => getSetting("preset");

	const applyCaptionPreset = (preset: CaptionStylePreset) => {
		if (!project?.captions) return;

		setProject(
			"captions",
			"settings",
			produce((settings) => {
				Object.assign(settings, preset.style);
				settings.preset = preset.id;
			}),
		);
	};

	const captionPositionCenter = (position: string) => {
		switch (position) {
			case "top-left":
				return { x: 0.05, y: 0.08 };
			case "top-center":
			case "top":
				return { x: 0.5, y: 0.08 };
			case "top-right":
				return { x: 0.95, y: 0.08 };
			case "bottom-left":
				return { x: 0.05, y: 0.85 };
			case "bottom-right":
				return { x: 0.95, y: 0.85 };
			default:
				return { x: 0.5, y: 0.85 };
		}
	};

	const updateCaptionPosition = (position: string) => {
		if (!project?.captions) return;

		const previousPosition = getSetting("position");
		setProject(
			"captions",
			"settings",
			produce((settings) => {
				settings.position = position;
				if (position === "manual" && !settings.manualPosition) {
					settings.manualPosition = captionPositionCenter(previousPosition);
				}
			}),
		);
	};

	const [selectedModel, setSelectedModel] = createSignal(
		resolveCaptionModel(DEFAULT_CAPTION_MODEL),
	);
	const [selectedLanguage, setSelectedLanguage] = createSignal("auto");
	const [downloadedModels, setDownloadedModels] = createSignal<string[]>([]);
	const [deletingModel, setDeletingModel] = createSignal<string | null>(null);
	const [downloadMessage, setDownloadMessage] = createSignal("");
	let downloadStatusPoll: ReturnType<typeof setInterval> | undefined;
	let unlistenDownloadProgress: (() => void) | undefined;

	const isDownloading = () => editorState.captions.isDownloading;
	const setIsDownloading = (value: boolean) =>
		setEditorState("captions", "isDownloading", value);
	const downloadProgress = () => editorState.captions.downloadProgress;
	const setDownloadProgress = (value: number) =>
		setEditorState("captions", "downloadProgress", value);
	const downloadPercent = createMemo(() =>
		Math.round(clampDownloadProgress(downloadProgress())),
	);
	const downloadingModel = () => editorState.captions.downloadingModel;
	const setDownloadingModel = (value: string | null) =>
		setEditorState("captions", "downloadingModel", value);
	const isGenerating = () => editorState.captions.isGenerating;
	const setIsGenerating = (value: boolean) =>
		setEditorState("captions", "isGenerating", value);
	const [hasAudio, setHasAudio] = createSignal(false);
	const availableModelOptions = createMemo(() =>
		supportsParakeetTranscription()
			? MODEL_OPTIONS
			: MODEL_OPTIONS.filter((model) => !PARAKEET_DIR_MODELS.has(model.name)),
	);
	const selectedModelOption = createMemo(
		() =>
			availableModelOptions().find((model) => model.name === selectedModel()) ??
			null,
	);
	const downloadingModelOption = createMemo(
		() =>
			availableModelOptions().find(
				(model) => model.name === downloadingModel(),
			) ?? selectedModelOption(),
	);

	createEffect(
		on(
			() => project && editorInstance && !project.captions,
			(shouldInit) => {
				if (shouldInit) {
					setProject("captions", {
						segments: [],
						settings: { ...defaultCaptionSettings },
						sourceTimed: true,
					});
				}
			},
		),
	);

	const getModelDownloadTargetPath = async (modelName: string) => {
		if (PARAKEET_DIR_MODELS.has(modelName))
			return await getModelPath(modelName);

		const appDataDirPath = await appLocalDataDir();
		const modelsPath = await join(appDataDirPath, CAPTION_MODEL_FOLDER);
		return await join(modelsPath, `${modelName}.bin`);
	};

	const checkModelExists = async (modelName: string) => {
		if (PARAKEET_DIR_MODELS.has(modelName)) {
			const modelPath = await getModelDownloadTargetPath(modelName);
			return await commands.checkParakeetModelExists(modelPath);
		}
		const modelPath = await getModelDownloadTargetPath(modelName);
		return await commands.checkModelExists(modelPath);
	};

	const getModelDownloadStatus = async (modelName: string) => {
		const targetPath = await getModelDownloadTargetPath(modelName);
		return await commands.getModelDownloadStatus(targetPath);
	};

	const addDownloadedModel = (modelName: string) => {
		setDownloadedModels((prev) =>
			prev.includes(modelName) ? prev : [...prev, modelName],
		);
	};

	const removeDownloadedModel = (modelName: string) => {
		setDownloadedModels((prev) => prev.filter((name) => name !== modelName));
	};

	const refreshDownloadedModels = async () => {
		const models = await Promise.all(
			availableModelOptions().map(async (model) => {
				const downloaded = await checkModelExists(model.name);
				return { name: model.name, downloaded };
			}),
		);

		setDownloadedModels(
			models.filter((model) => model.downloaded).map((model) => model.name),
		);
	};

	const stopDownloadStatusPolling = () => {
		if (!downloadStatusPoll) return;
		clearInterval(downloadStatusPoll);
		downloadStatusPoll = undefined;
	};

	const syncModelDownloadStatus = async (modelName: string) => {
		const status = await getModelDownloadStatus(modelName);
		if (!status) return false;

		const progress = clampDownloadProgress(status.progress);
		setDownloadMessage(status.message);

		if (status.state === "downloading") {
			setDownloadingModel(modelName);
			setDownloadProgress(progress);
			setIsDownloading(true);
			return true;
		}

		if (status.state === "completed") {
			addDownloadedModel(modelName);
			setDownloadProgress(100);
			setIsDownloading(false);
			setDownloadingModel(null);
			setDownloadMessage("");
			return false;
		}

		setDownloadProgress(0);
		setIsDownloading(false);
		setDownloadingModel(null);
		return false;
	};

	const syncAnyActiveDownloadStatus = async () => {
		for (const model of availableModelOptions()) {
			const active = await syncModelDownloadStatus(model.name);
			if (active) return true;
		}

		return false;
	};

	const pollDownloadStatus = async () => {
		const model = downloadingModel();
		const active = model
			? await syncModelDownloadStatus(model)
			: await syncAnyActiveDownloadStatus();

		if (!active) {
			stopDownloadStatusPolling();
			await refreshDownloadedModels();
		}
	};

	const startDownloadStatusPolling = () => {
		if (downloadStatusPoll) return;
		downloadStatusPoll = setInterval(() => {
			void pollDownloadStatus();
		}, MODEL_DOWNLOAD_STATUS_POLL_MS);
	};

	onMount(async () => {
		try {
			unlistenDownloadProgress = await events.downloadProgress.listen(
				(event) => {
					if (!downloadingModel()) return;
					setDownloadProgress(clampDownloadProgress(event.payload.progress));
					setDownloadMessage(event.payload.message);
				},
			);

			const appDataDirPath = await appLocalDataDir();
			const modelsPath = await join(appDataDirPath, CAPTION_MODEL_FOLDER);

			if (!(await exists(modelsPath))) {
				await commands.createDir(modelsPath, true);
			}

			await refreshDownloadedModels();

			const savedModel = resolveCaptionModel(
				localStorage.getItem("selectedTranscriptionModel"),
			);
			if (
				savedModel &&
				availableModelOptions().some((model) => model.name === savedModel)
			) {
				setSelectedModel(savedModel);
			} else {
				setSelectedModel(
					availableModelOptions()[0]?.name ?? DEFAULT_WHISPER_CAPTION_MODEL,
				);
			}

			const savedLanguage = localStorage.getItem(
				"selectedTranscriptionLanguage",
			);
			if (
				savedLanguage &&
				LANGUAGE_OPTIONS.some((l) => l.code === savedLanguage)
			) {
				setSelectedLanguage(savedLanguage);
			}

			if (editorInstance?.recordings) {
				const hasAudioTrack = editorInstance.recordings.segments.some(
					(segment) => segment.mic !== null || segment.system_audio !== null,
				);
				setHasAudio(hasAudioTrack);
			}

			localStorage.removeItem("modelDownloadState");

			if (await syncAnyActiveDownloadStatus()) {
				startDownloadStatusPolling();
			}
		} catch (error) {
			console.error("Error checking models:", error);
		}
	});

	onCleanup(() => {
		if (unlistenDownloadProgress) unlistenDownloadProgress();
		stopDownloadStatusPolling();
	});

	createEffect(
		on(
			selectedModel,
			(model) => {
				if (model) localStorage.setItem("selectedTranscriptionModel", model);
			},
			{ defer: true },
		),
	);

	createEffect(
		on(
			selectedLanguage,
			(language) => {
				if (language)
					localStorage.setItem("selectedTranscriptionLanguage", language);
			},
			{ defer: true },
		),
	);

	const downloadModel = async () => {
		const modelToDownload = selectedModel();
		try {
			setIsDownloading(true);
			setDownloadProgress(0);
			setDownloadingModel(modelToDownload);
			setDownloadMessage("Preparing model download");
			startDownloadStatusPolling();

			if (PARAKEET_DIR_MODELS.has(modelToDownload)) {
				const modelDir = await getModelDownloadTargetPath(modelToDownload);
				try {
					await commands.createDir(modelDir, true);
				} catch (err) {
					console.error("Error creating directory:", err);
				}
				await commands.downloadParakeetModel(modelDir);
			} else {
				const appDataDirPath = await appLocalDataDir();
				const modelsPath = await join(appDataDirPath, CAPTION_MODEL_FOLDER);
				const modelPath = await getModelDownloadTargetPath(modelToDownload);

				try {
					await commands.createDir(modelsPath, true);
				} catch (err) {
					console.error("Error creating directory:", err);
				}
				await commands.downloadWhisperModel(modelToDownload, modelPath);
			}

			await syncModelDownloadStatus(modelToDownload);
			addDownloadedModel(modelToDownload);
			toast.success(localize("Caption model downloaded"));
		} catch (error) {
			console.error("Error downloading model:", error);
			const active = await syncModelDownloadStatus(modelToDownload).catch(
				() => false,
			);
			if (!active) {
				toast.error(localize("Failed to download caption model"));
				setDownloadProgress(0);
				setIsDownloading(false);
				setDownloadingModel(null);
			}
		} finally {
			void pollDownloadStatus();
		}
	};

	const deleteModel = async () => {
		const modelToDelete = selectedModel();
		setDeletingModel(modelToDelete);

		try {
			const modelPath = await getModelDownloadTargetPath(modelToDelete);
			if (PARAKEET_DIR_MODELS.has(modelToDelete)) {
				await commands.deleteParakeetModel(modelPath);
			} else {
				await commands.deleteWhisperModel(modelPath);
			}

			removeDownloadedModel(modelToDelete);
			toast.success(localize("Caption model deleted"));
		} catch (error) {
			console.error("Error deleting model:", error);
			toast.error(localize("Failed to delete caption model"));
			await refreshDownloadedModels();
		} finally {
			setDeletingModel(null);
		}
	};

	const generalSettings = generalSettingsStore.createQuery();
	const [cloudAsrDraft, setCloudAsrDraft] =
		createSignal<ResolvedCloudAsrSettings>(DEFAULT_CLOUD_ASR);
	const [cloudHydrated, setCloudHydrated] = createSignal(false);
	const [showApiSecret, setShowApiSecret] = createSignal(false);

	createEffect(() => {
		const saved = generalSettings.data?.cloudAsr;
		if (saved && !cloudHydrated()) {
			setCloudAsrDraft({
				mode: saved.mode ?? DEFAULT_CLOUD_ASR.mode,
				provider: saved.provider ?? DEFAULT_CLOUD_ASR.provider,
				doubaoEndpoint:
					saved.doubaoEndpoint ?? DEFAULT_CLOUD_ASR.doubaoEndpoint,
				doubaoAppId: saved.doubaoAppId ?? DEFAULT_CLOUD_ASR.doubaoAppId,
				doubaoAccessToken:
					saved.doubaoAccessToken ?? DEFAULT_CLOUD_ASR.doubaoAccessToken,
				doubaoResourceId:
					saved.doubaoResourceId ?? DEFAULT_CLOUD_ASR.doubaoResourceId,
				qwenEndpoint: saved.qwenEndpoint ?? DEFAULT_CLOUD_ASR.qwenEndpoint,
				qwenApiKey: saved.qwenApiKey ?? DEFAULT_CLOUD_ASR.qwenApiKey,
				qwenModel: saved.qwenModel ?? DEFAULT_CLOUD_ASR.qwenModel,
				openaiEndpoint:
					saved.openaiEndpoint ?? DEFAULT_CLOUD_ASR.openaiEndpoint,
				openaiApiKey: saved.openaiApiKey ?? DEFAULT_CLOUD_ASR.openaiApiKey,
				openaiModel: saved.openaiModel ?? DEFAULT_CLOUD_ASR.openaiModel,
			});
			setCloudHydrated(true);
		}
	});

	const updateCloudAsr = (patch: Partial<ResolvedCloudAsrSettings>) => {
		const next: ResolvedCloudAsrSettings = { ...cloudAsrDraft(), ...patch };
		setCloudAsrDraft(next);
		void generalSettingsStore
			.set({ cloudAsr: next as CloudAsrSettings })
			.catch(console.error);
	};

	const transcriptionMode = () =>
		cloudAsrDraft().mode === "cloud" ? ("cloud" as const) : ("local" as const);

	const generateCaptions = async () => {
		if (!editorInstance) {
			toast.error(localize("Editor instance not found"));
			return;
		}

		setIsGenerating(true);

		try {
			const result =
				transcriptionMode() === "cloud"
					? await (async () => {
							const cfg = cloudAsrDraft();
							const provider = cfg.provider;
							const request =
								provider === "doubao"
									? {
											provider,
											endpoint: cfg.doubaoEndpoint,
											apiKey: cfg.doubaoAccessToken,
											appId: cfg.doubaoAppId,
											resourceId: cfg.doubaoResourceId,
											model: null,
											language: selectedLanguage(),
										}
									: provider === "qwen"
										? {
												provider,
												endpoint: cfg.qwenEndpoint,
												apiKey: cfg.qwenApiKey,
												appId: null,
												resourceId: null,
												model: cfg.qwenModel,
												language: selectedLanguage(),
											}
										: {
												provider,
												endpoint: cfg.openaiEndpoint,
												apiKey: cfg.openaiApiKey,
												appId: null,
												resourceId: null,
												model: cfg.openaiModel,
												language: selectedLanguage(),
											};
							return await commands.transcribeAudioCloud(
								editorInstance.path,
								request,
							);
						})()
					: await transcribeEditorCaptions(
							editorInstance.path,
							selectedModel(),
							selectedLanguage(),
						);

			if (result && result.segments.length > 0) {
				setProject(
					produce((p) => {
						applyCaptionResultToProject(
							p,
							result.segments,
							editorInstance.recordings.segments,
							editorInstance.recordingDuration,
						);
					}),
				);
				setEditorState("timeline", "tracks", "caption", true);
				setEditorState("captions", "isStale", false);

				toast.success(localize("Captions generated successfully!"));
			} else {
				toast.error(
					localize(
						"No captions were generated. The audio might be too quiet or unclear.",
					),
				);
			}
		} catch (error) {
			const errorMessage = getCaptionGenerationErrorMessage(error);
			toast.error(
				localize("字幕生成失败：{error}", { error: localize(errorMessage) }),
			);
		} finally {
			setIsGenerating(false);
		}
	};

	const hasCaptions = createMemo(
		() =>
			(project.timeline?.captionSegments?.length ?? 0) > 0 ||
			(project.captions?.segments?.length ?? 0) > 0,
	);

	const activeCloudProviderMeta = createMemo(
		() =>
			CLOUD_ASR_PROVIDERS.find((p) => p.id === cloudAsrDraft().provider) ??
			CLOUD_ASR_PROVIDERS[0],
	);

	const cloudReady = () => {
		const cfg = cloudAsrDraft();
		if (cfg.provider === "doubao") {
			return (
				cfg.doubaoAppId.trim().length > 0 &&
				cfg.doubaoAccessToken.trim().length > 0
			);
		}
		if (cfg.provider === "qwen") {
			return cfg.qwenApiKey.trim().length > 0;
		}
		return cfg.openaiApiKey.trim().length > 0;
	};

	return (
		<div class="flex flex-col gap-3.5">
			<div class="flex flex-row gap-2 items-center min-h-[22px]">
				<SectionLabel name={localize("语音转写引擎")} />
				<span class="px-1.5 py-0.5 text-[10px] font-medium rounded-full bg-ed-ctl text-ed-text-2">
					{localize("Beta")}
				</span>
			</div>

			<MotionGroup class="jk-ed-seg w-full" label={localize("字幕模型来源")}>
				<button
					type="button"
					aria-pressed={transcriptionMode() === "local"}
					class="jk-ed-seg-item flex-1 gap-1.5 outline-hidden"
					onClick={() => updateCloudAsr({ mode: "local" })}
				>
					<IconLucideCpu class="size-3.5 shrink-0" />
					<span>{localize("本地模型")}</span>
				</button>
				<button
					type="button"
					aria-pressed={transcriptionMode() === "cloud"}
					class="jk-ed-seg-item flex-1 gap-1.5 outline-hidden"
					onClick={() => updateCloudAsr({ mode: "cloud" })}
				>
					<IconLucideCloud class="size-3.5 shrink-0" />
					<span>{localize("云端 API")}</span>
				</button>
			</MotionGroup>

			<div class="jk-ed-card flex flex-col gap-2.5 p-3.5 overflow-hidden">
				<MotionSwitch
					value={transcriptionMode()}
					kind="subpage"
					order={["local", "cloud"] as const}
				>
					{(activeMode) => (
						<Show
							when={activeMode() === "cloud"}
							fallback={
								<div class="flex flex-col gap-2.5">
									<Field name={localize("Model")}>
										<KSelect<string>
											options={availableModelOptions().map(
												(model) => model.name,
											)}
											value={selectedModel()}
											onChange={(value: string | null) => {
												if (value) setSelectedModel(value);
											}}
											itemComponent={(props) => {
												const model = availableModelOptions().find(
													(option) => option.name === props.item.rawValue,
												);

												return (
													<MenuItem<typeof KSelect.Item>
														as={KSelect.Item}
														item={props.item}
													>
														<div class="flex gap-3 items-center w-full">
															<div class="flex-1 min-w-0">
																<div class="flex gap-1.5 items-center text-ed-text-1">
																	<KSelect.ItemLabel class="font-medium truncate">
																		{localize(
																			model?.label ?? props.item.rawValue,
																		)}
																	</KSelect.ItemLabel>
																	<Show when={model}>
																		<Tooltip
																			openDelay={0}
																			content={model?.modelName}
																		>
																			<button
																				type="button"
																				class="flex shrink-0 transition-colors text-ed-text-3 hover:text-ed-text-1"
																				onPointerDown={(event) =>
																					event.stopPropagation()
																				}
																				onClick={(event) =>
																					event.stopPropagation()
																				}
																			>
																				<IconLucideInfo class="size-3.5" />
																			</button>
																		</Tooltip>
																	</Show>
																</div>
																<Show when={model}>
																	<div class="text-[11px] truncate text-ed-text-2">
																		{localize(model?.description ?? "")}
																	</div>
																</Show>
															</div>
															<Show when={model}>
																<span class="shrink-0 text-[10px] text-ed-text-3">
																	{model?.size}
																</span>
															</Show>
														</div>
													</MenuItem>
												);
											}}
										>
											<KSelect.Trigger class="flex flex-row gap-2 items-center px-2.5 py-1.5 w-full min-w-0 rounded-lg transition-colors outline-hidden bg-ed-ctl text-ed-text-1 hover:bg-ed-ctl-hover focus-visible:ring-1 focus-visible:ring-ed-accent">
												<div class="flex-1 min-w-0 text-left">
													<div class="flex gap-1.5 items-center">
														<span class="text-[13px] font-medium truncate">
															<MotionText
																text={localize(
																	selectedModelOption()?.label || "选择模型",
																)}
															/>
														</span>
														<Show when={selectedModelOption()}>
															<Tooltip
																openDelay={0}
																content={selectedModelOption()?.modelName}
															>
																<button
																	type="button"
																	class="flex shrink-0 transition-colors text-ed-text-3 hover:text-ed-text-1"
																	onPointerDown={(event) =>
																		event.stopPropagation()
																	}
																	onClick={(event) => event.stopPropagation()}
																>
																	<IconLucideInfo class="size-3.5" />
																</button>
															</Tooltip>
														</Show>
													</div>
													<Show when={selectedModelOption()}>
														<div class="text-[11px] truncate text-ed-text-2">
															{localize(
																selectedModelOption()?.description ?? "",
															)}
														</div>
													</Show>
												</div>
												<Show when={selectedModelOption()}>
													<span class="shrink-0 text-[10px] text-ed-text-3">
														{selectedModelOption()?.size}
													</span>
												</Show>
												<KSelect.Icon>
													<IconCapChevronDown class="shrink-0 size-3.5 transition-transform transform text-ed-text-3 data-expanded:rotate-180" />
												</KSelect.Icon>
											</KSelect.Trigger>
											<KSelect.Portal>
												<PopperContent<typeof KSelect.Content>
													as={KSelect.Content}
													class={topLeftAnimateClasses}
												>
													<MenuItemList<typeof KSelect.Listbox>
														as={KSelect.Listbox}
													/>
												</PopperContent>
											</KSelect.Portal>
										</KSelect>
									</Field>

									<Show when={!supportsParakeetTranscription()}>
										<p class="text-[11px] leading-relaxed text-ed-text-3">
											{localize(
												"Parakeet caption models are unavailable on Intel Macs. Whisper models remain available.",
											)}
										</p>
									</Show>

									<p class="text-[11px] leading-relaxed text-ed-text-3">
										{localize(
											"One time download to your system. All captions are stored locally.",
										)}
									</p>
								</div>
							}
						>
							<div class="flex flex-col gap-2.5">
								<MotionGroup
									class="jk-ed-seg w-full"
									label={localize("云端服务商")}
								>
									<For each={CLOUD_ASR_PROVIDERS}>
										{(item) => (
											<button
												type="button"
												aria-pressed={cloudAsrDraft().provider === item.id}
												class="jk-ed-seg-item flex-1 px-1 text-[11px] outline-hidden"
												onClick={() => updateCloudAsr({ provider: item.id })}
											>
												{localize(item.label)}
											</button>
										)}
									</For>
								</MotionGroup>

								<p class="text-[11px] leading-relaxed text-ed-text-2">
									<MotionText text={localize(activeCloudProviderMeta().hint)} />
								</p>

								<MotionSwitch
									value={cloudAsrDraft().provider}
									kind="subpage"
									order={["doubao", "qwen", "openAiCompatible"] as const}
								>
									{(activeProvider) => (
										<div class="flex flex-col gap-2.5">
											<Show when={activeProvider() === "doubao"}>
												<Field name={localize("App ID（X-Api-App-Key）")}>
													<Input
														type="text"
														value={cloudAsrDraft().doubaoAppId}
														placeholder={localize("火山引擎应用 App ID")}
														onInput={(e) =>
															updateCloudAsr({
																doubaoAppId: e.currentTarget.value,
															})
														}
													/>
												</Field>
												<Field
													name={localize("Access Token（X-Api-Access-Key）")}
												>
													<div class="flex items-center gap-1.5">
														<Input
															type={showApiSecret() ? "text" : "password"}
															value={cloudAsrDraft().doubaoAccessToken}
															placeholder={localize(
																"火山引擎语音 Access Token",
															)}
															onInput={(e) =>
																updateCloudAsr({
																	doubaoAccessToken: e.currentTarget.value,
																})
															}
														/>
														<EditorButton
															size="md"
															tooltipText={
																showApiSecret()
																	? localize("隐藏密钥")
																	: localize("显示密钥")
															}
															leftIcon={
																showApiSecret() ? (
																	<IconLucideEyeOff />
																) : (
																	<IconLucideEye />
																)
															}
															onClick={() => setShowApiSecret((v) => !v)}
														/>
													</div>
												</Field>
												<Field name={localize("Resource ID")}>
													<Input
														type="text"
														value={cloudAsrDraft().doubaoResourceId}
														placeholder="volc.bigasr.auc_turbo"
														onInput={(e) =>
															updateCloudAsr({
																doubaoResourceId: e.currentTarget.value,
															})
														}
													/>
												</Field>
												<Field name={localize("接口地址")}>
													<Input
														type="text"
														value={cloudAsrDraft().doubaoEndpoint}
														placeholder={DEFAULT_CLOUD_ASR.doubaoEndpoint}
														onInput={(e) =>
															updateCloudAsr({
																doubaoEndpoint: e.currentTarget.value,
															})
														}
													/>
												</Field>
											</Show>

											<Show when={activeProvider() === "qwen"}>
												<Field name={localize("百炼 API Key")}>
													<div class="flex items-center gap-1.5">
														<Input
															type={showApiSecret() ? "text" : "password"}
															value={cloudAsrDraft().qwenApiKey}
															placeholder="sk-..."
															onInput={(e) =>
																updateCloudAsr({
																	qwenApiKey: e.currentTarget.value,
																})
															}
														/>
														<EditorButton
															size="md"
															tooltipText={
																showApiSecret()
																	? localize("隐藏密钥")
																	: localize("显示密钥")
															}
															leftIcon={
																showApiSecret() ? (
																	<IconLucideEyeOff />
																) : (
																	<IconLucideEye />
																)
															}
															onClick={() => setShowApiSecret((v) => !v)}
														/>
													</div>
												</Field>
												<Field name={localize("模型名称")}>
													<Input
														type="text"
														value={cloudAsrDraft().qwenModel}
														placeholder="qwen3-asr-flash"
														onInput={(e) =>
															updateCloudAsr({
																qwenModel: e.currentTarget.value,
															})
														}
													/>
												</Field>
												<Field name={localize("接口地址")}>
													<Input
														type="text"
														value={cloudAsrDraft().qwenEndpoint}
														placeholder={DEFAULT_CLOUD_ASR.qwenEndpoint}
														onInput={(e) =>
															updateCloudAsr({
																qwenEndpoint: e.currentTarget.value,
															})
														}
													/>
												</Field>
											</Show>

											<Show when={activeProvider() === "openAiCompatible"}>
												<div class="flex flex-wrap gap-1.5">
													<For each={OPENAI_COMPAT_PRESETS}>
														{(preset) => (
															<button
																type="button"
																aria-pressed={
																	cloudAsrDraft().openaiEndpoint ===
																		preset.endpoint &&
																	cloudAsrDraft().openaiModel === preset.model
																}
																class="jk-ed-tile h-6 px-2 text-[11px]"
																onClick={() =>
																	updateCloudAsr({
																		openaiEndpoint: preset.endpoint,
																		openaiModel: preset.model,
																	})
																}
															>
																{localize(preset.label)}
															</button>
														)}
													</For>
												</div>
												<Field name={localize("API Key")}>
													<div class="flex items-center gap-1.5">
														<Input
															type={showApiSecret() ? "text" : "password"}
															value={cloudAsrDraft().openaiApiKey}
															placeholder="sk-..."
															onInput={(e) =>
																updateCloudAsr({
																	openaiApiKey: e.currentTarget.value,
																})
															}
														/>
														<EditorButton
															size="md"
															tooltipText={
																showApiSecret()
																	? localize("隐藏密钥")
																	: localize("显示密钥")
															}
															leftIcon={
																showApiSecret() ? (
																	<IconLucideEyeOff />
																) : (
																	<IconLucideEye />
																)
															}
															onClick={() => setShowApiSecret((v) => !v)}
														/>
													</div>
												</Field>
												<Field name={localize("模型名称")}>
													<Input
														type="text"
														value={cloudAsrDraft().openaiModel}
														placeholder="whisper-1"
														onInput={(e) =>
															updateCloudAsr({
																openaiModel: e.currentTarget.value,
															})
														}
													/>
												</Field>
												<Field name={localize("接口地址")}>
													<Input
														type="text"
														value={cloudAsrDraft().openaiEndpoint}
														placeholder={DEFAULT_CLOUD_ASR.openaiEndpoint}
														onInput={(e) =>
															updateCloudAsr({
																openaiEndpoint: e.currentTarget.value,
															})
														}
													/>
												</Field>
											</Show>
										</div>
									)}
								</MotionSwitch>

								<p class="text-[11px] leading-relaxed text-ed-text-3">
									{localize(
										"密钥仅保存在本机配置中；生成时音频片段将直接发送至你配置的云端服务商接口。",
									)}
								</p>
							</div>
						</Show>
					)}
				</MotionSwitch>

				<Field name={localize("识别语言")} inline>
					<KSelect<string>
						options={LANGUAGE_OPTIONS.map((l) => l.code)}
						value={selectedLanguage()}
						onChange={(value: string | null) => {
							if (value) setSelectedLanguage(value);
						}}
						itemComponent={(props) => (
							<MenuItem<typeof KSelect.Item>
								as={KSelect.Item}
								item={props.item}
							>
								<KSelect.ItemLabel class="flex-1">
									{localize(
										LANGUAGE_OPTIONS.find((l) => l.code === props.item.rawValue)
											?.label ?? "",
									)}
								</KSelect.ItemLabel>
							</MenuItem>
						)}
					>
						<KSelect.Trigger class={selectTriggerClass}>
							<KSelect.Value<string> class="truncate">
								{(state) => {
									const language = LANGUAGE_OPTIONS.find(
										(l) => l.code === state.selectedOption(),
									);
									return <span>{localize(language?.label || "选择语言")}</span>;
								}}
							</KSelect.Value>
							<KSelect.Icon>
								<IconCapChevronDown class="shrink-0 size-3.5 transition-transform transform text-ed-text-3 data-expanded:rotate-180" />
							</KSelect.Icon>
						</KSelect.Trigger>
						<KSelect.Portal>
							<PopperContent<typeof KSelect.Content>
								as={KSelect.Content}
								class={topLeftAnimateClasses}
							>
								<MenuItemList<typeof KSelect.Listbox>
									class="overflow-y-auto max-h-48"
									as={KSelect.Listbox}
								/>
							</PopperContent>
						</KSelect.Portal>
					</KSelect>
				</Field>

				<MotionSwitch
					value={transcriptionMode()}
					kind="subpage"
					order={["local", "cloud"] as const}
				>
					{(activeMode) => (
						<Show
							when={activeMode() === "cloud"}
							fallback={
								<Show
									when={downloadedModels().includes(selectedModel())}
									fallback={
										<div class="flex flex-col gap-2">
											<Button
												class="flex gap-2 justify-center items-center w-full"
												onClick={downloadModel}
												disabled={isDownloading()}
											>
												<Show
													when={isDownloading()}
													fallback={
														<>
															<IconLucideDownload class="size-4" />
															{localize("下载{model}模型", {
																model: localize(
																	selectedModelOption()?.label ?? "字幕",
																),
															})}
														</>
													}
												>
													{localize("正在下载{model}模型… {progress}%", {
														model: localize(
															downloadingModelOption()?.label ?? "字幕",
														),
														progress: downloadPercent(),
													})}
												</Show>
											</Button>
											<Show when={isDownloading()}>
												<div class="flex flex-col gap-1.5">
													<div
														class="overflow-hidden w-full h-1.5 rounded-full bg-ed-ctl"
														role="progressbar"
														aria-valuemin="0"
														aria-valuemax="100"
														aria-valuenow={downloadPercent()}
													>
														<div
															class="h-1.5 rounded-full transition-all duration-300 bg-ed-accent"
															style={{
																width: `${clampDownloadProgress(downloadProgress())}%`,
															}}
														/>
													</div>
													<p class="text-[11px] leading-relaxed text-ed-text-3">
														{downloadMessage() === "Preparing model download"
															? localize("正在准备模型下载…")
															: localize(
																	"下载模型期间请保持应用开启。编辑器重新加载后会自动连接。",
																)}
													</p>
												</div>
											</Show>
										</div>
									}
								>
									<div class="flex flex-col gap-2">
										<Show when={hasAudio()}>
											<Button
												onClick={generateCaptions}
												disabled={isGenerating() || deletingModel() !== null}
												class="w-full"
											>
												{isGenerating()
													? localize("Generating...")
													: hasCaptions()
														? localize("重新生成字幕")
														: localize("生成字幕")}
											</Button>
										</Show>
										<div class="flex gap-2 justify-between items-center text-[11px] text-ed-text-3">
											<span class="flex gap-1.5 items-center min-w-0">
												<IconCapCircleCheck class="shrink-0 size-3.5 text-ed-text-3" />
												<span class="truncate">
													{localize(selectedModelOption()?.label ?? "字幕")}{" "}
													{localize("model downloaded")}
												</span>
											</span>
											<EditorButton
												size="sm"
												leftIcon={<IconLucideTrash2 />}
												onClick={deleteModel}
												disabled={
													isGenerating() ||
													isDownloading() ||
													deletingModel() === selectedModel()
												}
											>
												{deletingModel() === selectedModel()
													? localize("正在删除…")
													: localize("Delete")}
											</EditorButton>
										</div>
									</div>
								</Show>
							}
						>
							<Show when={hasAudio()}>
								<Button
									onClick={generateCaptions}
									disabled={isGenerating() || !cloudReady()}
									class="w-full"
								>
									{isGenerating()
										? localize("正在调用云端模型识别…")
										: hasCaptions()
											? localize("重新使用云端 API 生成字幕")
											: localize("使用云端 API 生成字幕")}
								</Button>
							</Show>
						</Show>
					)}
				</MotionSwitch>
			</div>

			<div class="w-full border-t border-ed-line" />

			<div
				class={cx(
					"flex flex-col gap-3.5",
					!hasCaptions() && "opacity-50 pointer-events-none",
				)}
			>
				<Section name={localize("Style")}>
					<div class="grid grid-cols-2 gap-2">
						<For each={CAPTION_STYLE_PRESETS}>
							{(preset) => (
								<button
									type="button"
									title={localize(preset.description)}
									onClick={() => applyCaptionPreset(preset)}
									disabled={!hasCaptions()}
									class={cx(
										"flex flex-col gap-1.5 p-1.5 text-left rounded-lg transition-shadow",
										selectedPresetId() === preset.id
											? "ring-2 ring-ed-accent ring-offset-2 ring-offset-ed-card"
											: "ring-1 ring-ed-line hover:ring-ed-line-strong",
									)}
								>
									<CaptionPresetPreview preset={preset} />
									<span class="px-0.5 text-[11px] font-medium text-ed-text-1">
										{localize(preset.label)}
									</span>
								</button>
							)}
						</For>
						<Show when={selectedPresetId() === "custom"}>
							<div class="flex flex-col gap-1.5 p-1.5 text-left rounded-lg ring-2 ring-ed-accent ring-offset-2 ring-offset-ed-card">
								<div class="flex justify-center items-center h-12 text-[11px] rounded-md bg-ed-card-2 text-ed-text-3">
									{localize("Custom")}
								</div>
								<span class="px-0.5 text-[11px] font-medium text-ed-text-1">
									{localize("Custom")}
								</span>
							</div>
						</Show>
					</div>
				</Section>

				<div class="w-full border-t border-ed-line" />

				<Section name={localize("Font settings")}>
					<div class="flex flex-col gap-2">
						<Field name={localize("Font Family")} inline>
							<KSelect<string>
								options={FONT_OPTIONS.map((f) => f.value)}
								value={getSetting("font")}
								onChange={(value) => {
									if (value === null) return;
									updateCaptionSetting("font", value);
								}}
								disabled={!hasCaptions()}
								itemComponent={(props) => (
									<MenuItem<typeof KSelect.Item>
										as={KSelect.Item}
										item={props.item}
									>
										<KSelect.ItemLabel class="flex-1">
											{localize(
												localize(
													FONT_OPTIONS.find(
														(f) => f.value === props.item.rawValue,
													)?.label ?? "",
												) ?? "",
											)}
										</KSelect.ItemLabel>
									</MenuItem>
								)}
							>
								<KSelect.Trigger class={selectTriggerClass}>
									<KSelect.Value<string> class="truncate">
										{(state) =>
											localize(
												localize(
													FONT_OPTIONS.find(
														(f) => f.value === state.selectedOption(),
													)?.label ?? "",
												) ?? "",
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
										class={topLeftAnimateClasses}
									>
										<MenuItemList<typeof KSelect.Listbox>
											class="overflow-y-auto max-h-48"
											as={KSelect.Listbox}
										/>
									</PopperContent>
								</KSelect.Portal>
							</KSelect>
						</Field>

						<Field name={localize("Size")} inline>
							<Slider
								value={[getSetting("size")]}
								onChange={(v) => updateCaptionSetting("size", v[0])}
								minValue={12}
								maxValue={100}
								step={1}
								disabled={!hasCaptions()}
							/>
						</Field>

						<Field name={localize("Uppercase")} inline>
							<Toggle
								checked={getSetting("uppercase")}
								onChange={(checked) =>
									updateCaptionSetting("uppercase", checked)
								}
								disabled={!hasCaptions()}
							/>
						</Field>

						<Field name={localize("Active Word Highlight")} inline>
							<Toggle
								checked={getSetting("activeWordHighlight")}
								onChange={(checked) =>
									updateCaptionSetting("activeWordHighlight", checked)
								}
								disabled={!hasCaptions()}
							/>
						</Field>
						<p class="text-[11px] leading-relaxed text-ed-text-3">
							{localize(
								"Word highlighting may be inaccurate in some situations. We are working to improve it.",
							)}
						</p>

						<Show when={getSetting("activeWordHighlight")}>
							<Field name={localize("Highlight Style")} inline>
								<KSelect<string>
									options={CAPTION_HIGHLIGHT_STYLE_OPTIONS.map((o) => o.value)}
									value={getSetting("highlightStyle")}
									onChange={(value) => {
										if (value === null) return;
										updateCaptionSetting(
											"highlightStyle",
											value as CaptionHighlightStyle,
										);
									}}
									disabled={!hasCaptions()}
									itemComponent={(itemProps) => (
										<MenuItem<typeof KSelect.Item>
											as={KSelect.Item}
											item={itemProps.item}
										>
											<KSelect.ItemLabel class="flex-1">
												{localize(
													localize(
														CAPTION_HIGHLIGHT_STYLE_OPTIONS.find(
															(o) => o.value === itemProps.item.rawValue,
														)?.label ?? "",
													) ?? "",
												)}
											</KSelect.ItemLabel>
										</MenuItem>
									)}
								>
									<KSelect.Trigger class={selectTriggerClass}>
										<KSelect.Value<string> class="truncate">
											{(state) =>
												localize(
													localize(
														CAPTION_HIGHLIGHT_STYLE_OPTIONS.find(
															(o) => o.value === state.selectedOption(),
														)?.label ?? "",
													) ?? "",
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
											class={topLeftAnimateClasses}
										>
											<MenuItemList<typeof KSelect.Listbox>
												as={KSelect.Listbox}
											/>
										</PopperContent>
									</KSelect.Portal>
								</KSelect>
							</Field>
						</Show>

						<Field name={localize("Text Color")}>
							<HexColorInput
								value={getSetting("color")}
								brandColorSwatches={props.brandColorSwatches}
								onChange={(value) => updateCaptionSetting("color", value)}
							/>
						</Field>
					</div>
				</Section>

				<div class="w-full border-t border-ed-line" />

				<Section name={localize("Background settings")}>
					<div class="flex flex-col gap-2">
						<Field name={localize("Background Color")}>
							<HexColorInput
								value={getSetting("backgroundColor")}
								brandColorSwatches={props.brandColorSwatches}
								onChange={(value) =>
									updateCaptionSetting("backgroundColor", value)
								}
							/>
						</Field>

						<Field name={localize("Background Opacity")} inline>
							<Slider
								value={[getSetting("backgroundOpacity")]}
								onChange={(v) =>
									updateCaptionSetting("backgroundOpacity", v[0])
								}
								minValue={0}
								maxValue={100}
								step={1}
								disabled={!hasCaptions()}
							/>
						</Field>
					</div>
				</Section>

				<div class="w-full border-t border-ed-line" />

				<div class="flex flex-col gap-2">
					<Field name={localize("Position")} inline>
						<KSelect<string>
							options={CAPTION_POSITION_OPTIONS.map((p) => p.value)}
							value={getSetting("position")}
							onChange={(value) => {
								if (value === null) return;
								updateCaptionPosition(value);
							}}
							disabled={!hasCaptions()}
							itemComponent={(props) => (
								<MenuItem<typeof KSelect.Item>
									as={KSelect.Item}
									item={props.item}
								>
									<KSelect.ItemLabel class="flex-1">
										{localize(
											localize(
												CAPTION_POSITION_OPTIONS.find(
													(p) => p.value === props.item.rawValue,
												)?.label ?? "",
											) ?? "",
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
												localize(
													CAPTION_POSITION_OPTIONS.find(
														(p) => p.value === state.selectedOption(),
													)?.label ?? "",
												) ?? "",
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
									class={topLeftAnimateClasses}
								>
									<MenuItemList<typeof KSelect.Listbox> as={KSelect.Listbox} />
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
								updateCaptionSetting("fontWeight", value.value);
							}}
							disabled={!hasCaptions()}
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
				</div>

				<div class="w-full border-t border-ed-line" />

				<Section name={localize("Animation")}>
					<div class="flex flex-col gap-2">
						<Field name={localize("Animation Style")} inline>
							<KSelect<string>
								options={CAPTION_ANIMATION_OPTIONS.map((o) => o.value)}
								value={getSetting("animation")}
								onChange={(value) => {
									if (value === null) return;
									updateCaptionSetting("animation", value as CaptionAnimation);
								}}
								disabled={!hasCaptions()}
								itemComponent={(itemProps) => (
									<MenuItem<typeof KSelect.Item>
										as={KSelect.Item}
										item={itemProps.item}
									>
										<KSelect.ItemLabel class="flex-1">
											{localize(
												CAPTION_ANIMATION_OPTIONS.find(
													(o) => o.value === itemProps.item.rawValue,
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
												CAPTION_ANIMATION_OPTIONS.find(
													(o) => o.value === state.selectedOption(),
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
										class={topLeftAnimateClasses}
									>
										<MenuItemList<typeof KSelect.Listbox>
											as={KSelect.Listbox}
										/>
									</PopperContent>
								</KSelect.Portal>
							</KSelect>
						</Field>

						<Field name={localize("Highlight Color")}>
							<HexColorInput
								value={getSetting("highlightColor")}
								brandColorSwatches={props.brandColorSwatches}
								onChange={(value) =>
									updateCaptionSetting("highlightColor", value)
								}
							/>
						</Field>

						<Field
							name={localize("Fade Duration")}
							inline
							value={`${(getSetting("fadeDuration") * 1000).toFixed(0)}ms`}
						>
							<Slider
								value={[getSetting("fadeDuration") * 100]}
								onChange={(v) =>
									updateCaptionSetting("fadeDuration", v[0] / 100)
								}
								minValue={0}
								maxValue={50}
								step={1}
								disabled={!hasCaptions()}
							/>
						</Field>
					</div>
				</Section>

				<div class="w-full border-t border-ed-line" />

				<Section name={localize("Export options")}>
					<Field name={localize("Export with Subtitles")} inline>
						<Toggle
							checked={getSetting("exportWithSubtitles")}
							onChange={(checked) =>
								updateCaptionSetting("exportWithSubtitles", checked)
							}
							disabled={!hasCaptions()}
						/>
					</Field>
				</Section>
			</div>

			<Show
				when={
					editorState.timeline.selection?.type === "caption" &&
					editorState.timeline.selection.indices.length === 1
				}
			>
				<div class="w-full border-t border-ed-line" />
				<Section name={localize("Selected caption override")}>
					<Show when={selectedCaptionSegment()}>
						{(seg) => (
							<div class="flex flex-col gap-1">
								<Subfield name={localize("Start Time")}>
									<Input
										type="number"
										value={seg().start.toFixed(2)}
										step="0.1"
										min={0}
										onChange={(e) =>
											updateSelectedCaption((segment) => {
												segment.start = Number.parseFloat(e.target.value);
											})
										}
									/>
								</Subfield>
								<Subfield name={localize("End Time")}>
									<Input
										type="number"
										value={seg().end.toFixed(2)}
										step="0.1"
										min={seg().start}
										onChange={(e) =>
											updateSelectedCaption((segment) => {
												segment.end = Number.parseFloat(e.target.value);
											})
										}
									/>
								</Subfield>
								<Subfield name={localize("Caption Text")}>
									<Input
										type="text"
										value={seg().text}
										onChange={(e) =>
											updateSelectedCaption((segment) => {
												segment.text = e.target.value;
												segment.words = syncCaptionWordsWithText(
													e.target.value,
													segment.words,
													segment.start,
													segment.end,
												);
											})
										}
									/>
								</Subfield>
								<Subfield name={localize("Fade Duration Override")}>
									<Slider
										class="flex-1"
										value={[
											(seg().fadeDurationOverride ??
												getSetting("fadeDuration")) * 100,
										]}
										onChange={(v) =>
											updateSelectedCaption((segment) => {
												segment.fadeDurationOverride = v[0] / 100;
											})
										}
										minValue={0}
										maxValue={50}
										step={1}
									/>
								</Subfield>
							</div>
						)}
					</Show>
				</Section>
			</Show>
		</div>
	);
}
