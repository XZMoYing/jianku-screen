import { Button } from "@cap/ui-solid";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { LogicalPosition, LogicalSize } from "@tauri-apps/api/dpi";
import { listen } from "@tauri-apps/api/event";
import { resolveResource } from "@tauri-apps/api/path";
import { currentMonitor, getCurrentWindow } from "@tauri-apps/api/window";
import { type as ostype } from "@tauri-apps/plugin-os";
import {
	createMemo,
	createResource,
	createSignal,
	For,
	onCleanup,
	onMount,
	Show,
} from "solid-js";
import toast from "solid-toast";
import brandLogo from "~/assets/branding/logo.png";
import ColorSchemeOptions from "~/components/ColorSchemeSettings";
import CaptionControlsMacOS from "~/components/titlebar/controls/CaptionControlsMacOS";
import CaptionControlsWindows11 from "~/components/titlebar/controls/CaptionControlsWindows11";
import { generalSettingsStore } from "~/store";
import {
	type InterfaceLanguage,
	interfaceLanguage,
	t as localize,
	setInterfaceLanguage,
} from "~/utils/i18n";
import {
	isPermissionGranted,
	requestAndVerifyPermission,
} from "~/utils/os-permissions";
import {
	type AppTheme,
	commands,
	type OSPermission,
	type OSPermissionsCheck,
} from "~/utils/tauri";
import {
	computeOnboardingCardBounds,
	createWelcomeSync,
	crossfadeGains,
	markWelcomeFilmSeen,
	type OnboardingCardBounds,
	prefersReducedMotion,
	shouldPlayWelcomeFilm,
	WELCOME_AUDIO_RESOURCE,
	WELCOME_CROSSFADE_MS,
	WELCOME_HANDOFF_SEC,
	WELCOME_OUTRO_START_SEC,
	WELCOME_REPLAY_EVENT,
	WELCOME_VIDEO_RESOURCE,
} from "~/utils/welcome-film";
import IconAlertTriangle from "~icons/lucide/alert-triangle";
import IconArrowLeft from "~icons/lucide/arrow-left";
import IconArrowRight from "~icons/lucide/arrow-right";
import IconCheck from "~icons/lucide/check";
import IconGlobe from "~icons/lucide/globe";
import IconMousePointer2 from "~icons/lucide/mouse-pointer-2";
import IconPalette from "~icons/lucide/palette";
import IconPlay from "~icons/lucide/play";
import IconRefreshCw from "~icons/lucide/refresh-cw";
import IconShield from "~icons/lucide/shield-check";
import IconSparkles from "~icons/lucide/sparkles";
import IconTerminal from "~icons/lucide/terminal";
import IconVolume2 from "~icons/lucide/volume-2";
import IconVolumeX from "~icons/lucide/volume-x";
import { HotkeySettings } from "./settings/hotkeys";

type StagePhase = "film" | "handoff" | "card";
type WizardStepId =
	| "language"
	| "appearance"
	| "permissions"
	| "cursor"
	| "shortcuts"
	| "cli"
	| "agents"
	| "done";

type CliInstallStatus = {
	installDir: string;
	shimPath: string;
	targetPath: string;
	installed: boolean;
	onPath: boolean;
	conflict: string | null;
	pathEntry: string;
	shellCommand: string;
	pathConfigured: boolean;
	legacyShimPath: string | null;
	profilePath: string | null;
};

const WIZARD_STEPS: ReadonlyArray<{ id: WizardStepId; label: string }> = [
	{ id: "language", label: "语言" },
	{ id: "appearance", label: "外观" },
	{ id: "permissions", label: "权限" },
	{ id: "cursor", label: "光标" },
	{ id: "shortcuts", label: "快捷键" },
	{ id: "cli", label: "命令行" },
	{ id: "agents", label: "AI Agent" },
	{ id: "done", label: "完成" },
];

const permissions: ReadonlyArray<{
	key: OSPermission;
	name: string;
	detail: string;
	optional?: boolean;
}> = [
	{
		key: "screenRecording",
		name: "屏幕录制",
		detail: "用于录屏、截图和实时演示。授权后按系统提示重新启动应用。",
	},
	{
		key: "accessibility",
		name: "辅助功能",
		detail: "记录光标位置与点击，用于平滑光标、自动缩放和点击回弹。",
	},
	{
		key: "microphone",
		name: "麦克风",
		detail: "录制旁白时使用，稍后也可以开启。",
		optional: true,
	},
	{
		key: "camera",
		name: "摄像头",
		detail: "需要叠加摄像画面时使用，稍后也可以开启。",
		optional: true,
	},
];

const CURSOR_PRESETS: ReadonlyArray<{
	id: string;
	name: string;
	detail: string;
	trail: string;
	bounce: boolean;
	variant: "auto" | "shouzhuo" | "comet" | "osu" | "fluid";
}> = [
	{
		id: "auto",
		name: "录制原生",
		detail: "保留原有光标外观与默认平滑曲线",
		trail: "none",
		bounce: false,
		variant: "auto",
	},
	{
		id: "shouzhuo",
		name: "守拙灵动",
		detail: "经典微弧指向与按压回弹",
		trail: "none",
		bounce: true,
		variant: "shouzhuo",
	},
	{
		id: "fluidSkydive",
		name: "流体彗星",
		detail: "圆角箭头高速融合成彗星流光",
		trail: "comet",
		bounce: true,
		variant: "comet",
	},
	{
		id: "fluidOsu",
		name: "圆环光点",
		detail: "精准准星与发光粒子尾迹",
		trail: "beads",
		bounce: true,
		variant: "osu",
	},
	{
		id: "fluidSkydive-vortex",
		name: "流体涡流",
		detail: "虹彩丝带随速度起伏融合",
		trail: "fluid",
		bounce: true,
		variant: "fluid",
	},
];

const THEME_OPTIONS: ReadonlyArray<{ id: AppTheme; label: string }> = [
	{ id: "light", label: "浅色" },
	{ id: "dark", label: "深色" },
	{ id: "system", label: "跟随系统" },
];

const LANGUAGE_OPTIONS: ReadonlyArray<{
	id: InterfaceLanguage;
	label: string;
	sub: string;
}> = [
	{ id: "zh-CN", label: "简体中文", sub: "默认中文工作台与引导" },
	{ id: "en", label: "English", sub: "English interface and CLI tips" },
	{ id: "system", label: "跟随系统", sub: "Automatically match OS language" },
];

export default function OnboardingPage() {
	const initialFilm = shouldPlayWelcomeFilm();
	const [phase, setPhase] = createSignal<StagePhase>(
		initialFilm.play ? "film" : "card",
	);
	const [replayOnly, setReplayOnly] = createSignal(initialFilm.isReplay);
	const [videoSrc, setVideoSrc] = createSignal("");
	const [audioSrc, setAudioSrc] = createSignal("");
	const [escVisible, setEscVisible] = createSignal(false);
	const [cursorHidden, setCursorHidden] = createSignal(initialFilm.play);
	const [cardBounds, setCardBounds] = createSignal<OnboardingCardBounds>({
		width: 960,
		height: 692,
		x: 200,
		y: 120,
	});
	const [check, setCheck] = createSignal<OSPermissionsCheck>();
	const [busy, setBusy] = createSignal(false);
	const [error, setError] = createSignal("");

	const [stepIndex, setStepIndex] = createSignal(0);
	const [flipDir, setFlipDir] = createSignal<"next" | "prev">("next");
	const [flipTick, setFlipTick] = createSignal(0);
	const [selectedTheme, setSelectedTheme] = createSignal<AppTheme>("light");
	const [selectedCursorPreset, setSelectedCursorPreset] = createSignal("auto");
	const [cliChoice, setCliChoice] = createSignal<"unset" | "added" | "skipped">(
		"unset",
	);
	const [cliBusy, setCliBusy] = createSignal(false);
	const [audioActive, setAudioActive] = createSignal(false);
	const [audioMuted, setAudioMuted] = createSignal(false);

	const [cliStatus, { refetch: refetchCli, mutate: mutateCli }] =
		createResource(() => invoke<CliInstallStatus>("get_cli_install_status"));
	const [agentEnv, { refetch: refetchAgents }] = createResource(() =>
		commands.getAiEditEnvironment(),
	);

	let videoRef: HTMLVideoElement | undefined;
	// Persistent off-DOM audio elements prevent SolidJS <Suspense>/<Show>/<For> transitions from detaching playback.
	let mainAudio: HTMLAudioElement | undefined;
	let outroAudio: HTMLAudioElement | undefined;
	let activeAudio: HTMLAudioElement | undefined;
	let alive = true;
	let refreshing = false;
	let syncTimer: ReturnType<typeof setTimeout> | undefined;
	let fadeRaf = 0;
	let handoffTimer: ReturnType<typeof setTimeout> | undefined;
	let escHideTimer: ReturnType<typeof setTimeout> | undefined;
	let cursorIdleTimer: ReturnType<typeof setTimeout> | undefined;
	let filmFallbackTimer: ReturnType<typeof setTimeout> | undefined;
	let playbackStarted = false;
	let handoffTriggered = false;

	const isWindows = ostype() === "windows";
	const isMacOS = ostype() === "macos";

	const currentStep = createMemo(() => WIZARD_STEPS[stepIndex()]);
	const latestCliStatus = createMemo(() => cliStatus.latest);
	const detectedInstalledAgents = createMemo(() =>
		(agentEnv.latest?.detectedAgents ?? []).filter((a) => a.installed),
	);

	const clearTimers = () => {
		if (syncTimer !== undefined) {
			clearTimeout(syncTimer);
			syncTimer = undefined;
		}
		if (fadeRaf) {
			cancelAnimationFrame(fadeRaf);
			fadeRaf = 0;
		}
		if (handoffTimer) {
			clearTimeout(handoffTimer);
			handoffTimer = undefined;
		}
		if (escHideTimer) {
			clearTimeout(escHideTimer);
			escHideTimer = undefined;
		}
		if (cursorIdleTimer) {
			clearTimeout(cursorIdleTimer);
			cursorIdleTimer = undefined;
		}
		if (filmFallbackTimer) {
			clearTimeout(filmFallbackTimer);
			filmFallbackTimer = undefined;
		}
	};

	const stopAllAudio = () => {
		if (fadeRaf) {
			cancelAnimationFrame(fadeRaf);
			fadeRaf = 0;
		}
		if (mainAudio) {
			mainAudio.pause();
			mainAudio.volume = 1;
		}
		if (outroAudio) {
			outroAudio.pause();
			outroAudio.volume = 1;
		}
		activeAudio = undefined;
		setAudioActive(false);
	};

	const ensureAudioElements = (src: string) => {
		if (!mainAudio) {
			mainAudio = new Audio();
			mainAudio.preload = "auto";
			mainAudio.onended = () => {
				if (activeAudio === mainAudio) {
					setAudioActive(false);
					setAudioMuted(false);
					activeAudio = undefined;
				}
				if (alive && phase() === "film") triggerHandoff(false);
			};
		}
		if (!outroAudio) {
			outroAudio = new Audio();
			outroAudio.preload = "metadata";
			outroAudio.onended = () => {
				if (activeAudio === outroAudio) {
					setAudioActive(false);
					setAudioMuted(false);
					activeAudio = undefined;
				}
			};
		}
		if (mainAudio.src !== src) mainAudio.src = src;
		if (outroAudio.src !== src) outroAudio.src = src;
	};

	const fadeOutAudio = (durationMs: number): Promise<void> =>
		new Promise((resolve) => {
			const targets = [mainAudio, outroAudio].filter(
				(el): el is HTMLAudioElement => Boolean(el && !el.paused),
			);
			if (targets.length === 0) {
				setAudioActive(false);
				resolve();
				return;
			}
			if (fadeRaf) cancelAnimationFrame(fadeRaf);
			const startVols = targets.map((el) => el.volume);
			const startAt = performance.now();
			const step = (now: number) => {
				const p = Math.min(1, (now - startAt) / Math.max(16, durationMs));
				const eased = 1 - (1 - p) * (1 - p);
				for (let i = 0; i < targets.length; i += 1) {
					targets[i].volume = Math.max(0, startVols[i] * (1 - eased));
				}
				if (p < 1 && alive) {
					fadeRaf = requestAnimationFrame(step);
				} else {
					fadeRaf = 0;
					for (const el of targets) {
						el.pause();
						el.volume = 1;
					}
					setAudioActive(false);
					resolve();
				}
			};
			fadeRaf = requestAnimationFrame(step);
		});

	const crossfadeToOutro = (durationMs: number) => {
		const from = mainAudio;
		const to = outroAudio;
		if (!from || !to) return;
		if (from.paused && from.currentTime === 0) {
			try {
				to.currentTime = WELCOME_OUTRO_START_SEC;
			} catch {}
			to.volume = 1;
			activeAudio = to;
			setAudioMuted(false);
			setAudioActive(true);
			void to.play().catch(() => setAudioActive(false));
			return;
		}
		if (from.currentTime >= WELCOME_OUTRO_START_SEC - 0.1) {
			from.volume = 1;
			activeAudio = from;
			setAudioMuted(false);
			setAudioActive(!from.paused);
			if (from.paused) void from.play().catch(() => undefined);
			return;
		}
		if (fadeRaf) cancelAnimationFrame(fadeRaf);
		const seekAndPlay = () => {
			try {
				to.currentTime = WELCOME_OUTRO_START_SEC;
			} catch {}
			to.volume = 0;
			activeAudio = to;
			setAudioMuted(false);
			setAudioActive(true);
			void to.play().catch(() => {
				to.volume = 1;
			});
			const startFromVol = Math.max(0.05, from.volume);
			const startAt = performance.now();
			const step = (now: number) => {
				if (!alive) {
					fadeRaf = 0;
					return;
				}
				const p = Math.min(1, (now - startAt) / Math.max(120, durationMs));
				const gains = crossfadeGains(p);
				from.volume = Math.max(0, startFromVol * gains.from);
				to.volume = Math.min(1, gains.to);
				if (p < 1) {
					fadeRaf = requestAnimationFrame(step);
				} else {
					fadeRaf = 0;
					from.pause();
					from.volume = 1;
					to.volume = 1;
				}
			};
			fadeRaf = requestAnimationFrame(step);
		};
		if (to.readyState >= 1) {
			seekAndPlay();
		} else {
			to.addEventListener("loadedmetadata", seekAndPlay, { once: true });
			to.load();
		}
	};

	const toggleWizardAudio = () => {
		const el = activeAudio ?? outroAudio ?? mainAudio;
		if (!el || el.ended) return;
		if (audioMuted() || el.paused) {
			setAudioMuted(false);
			setAudioActive(true);
			el.volume = 1;
			void el.play().catch(() => setAudioActive(false));
		} else {
			setAudioMuted(true);
			if (fadeRaf) cancelAnimationFrame(fadeRaf);
			const startVol = el.volume;
			const startAt = performance.now();
			const step = (now: number) => {
				const p = Math.min(1, (now - startAt) / 260);
				el.volume = Math.max(0, startVol * (1 - p));
				if (p < 1 && alive) {
					fadeRaf = requestAnimationFrame(step);
				} else {
					fadeRaf = 0;
					el.pause();
					el.volume = 1;
				}
			};
			fadeRaf = requestAnimationFrame(step);
		}
	};

	const resolveMonitorGeometry = async () => {
		const mon = await currentMonitor().catch(() => null);
		if (!mon) {
			return {
				monW: 1440,
				monH: 900,
				monX: 0,
				monY: 0,
				card: cardBounds(),
			};
		}
		const scale = mon.scaleFactor > 0 ? mon.scaleFactor : 1;
		const card = computeOnboardingCardBounds(
			mon.size.width,
			mon.size.height,
			scale,
			mon.position.x,
			mon.position.y,
		);
		setCardBounds(card);
		return {
			monW: Math.round(mon.size.width / scale),
			monH: Math.round(mon.size.height / scale),
			monX: Math.round(mon.position.x / scale),
			monY: Math.round(mon.position.y / scale),
			card,
		};
	};

	const restoreCardWindow = async () => {
		const win = getCurrentWindow();
		const { card } = await resolveMonitorGeometry();
		await win.setAlwaysOnTop(false).catch(() => undefined);
		await win.setSize(new LogicalSize(card.width, card.height)).catch(() => {});
		await win.setPosition(new LogicalPosition(card.x, card.y)).catch(() => {});
	};

	const triggerHandoff = (skippedByUser: boolean) => {
		if (handoffTriggered || !alive) return;
		handoffTriggered = true;
		markWelcomeFilmSeen();
		if (syncTimer !== undefined) {
			clearTimeout(syncTimer);
			syncTimer = undefined;
		}
		if (filmFallbackTimer) {
			clearTimeout(filmFallbackTimer);
			filmFallbackTimer = undefined;
		}
		if (escHideTimer) {
			clearTimeout(escHideTimer);
			escHideTimer = undefined;
		}
		if (cursorIdleTimer) {
			clearTimeout(cursorIdleTimer);
			cursorIdleTimer = undefined;
		}
		setEscVisible(false);
		setCursorHidden(false);
		videoRef?.pause();

		if (skippedByUser) {
			crossfadeToOutro(WELCOME_CROSSFADE_MS);
		}

		setPhase("handoff");
		handoffTimer = setTimeout(
			() => {
				if (!alive) return;
				void restoreCardWindow().finally(() => {
					if (alive) setPhase("card");
				});
			},
			replayOnly() && skippedByUser ? 260 : skippedByUser ? 320 : 660,
		);
	};

	const scheduleClockSync = () => {
		const sync = createWelcomeSync();
		const tick = () => {
			if (!alive || phase() !== "film" || handoffTriggered) return;
			const video = videoRef;
			const audio = mainAudio;
			const clock =
				audio && !audio.paused && audio.currentTime > 0
					? audio.currentTime
					: (video?.currentTime ?? 0);
			const remaining = WELCOME_HANDOFF_SEC - clock;
			if (remaining <= 0.008) {
				triggerHandoff(false);
				return;
			}
			if (video) sync(video, audio, performance.now());
			syncTimer = setTimeout(
				tick,
				Math.min(200, Math.max(16, remaining * 1000)),
			);
		};
		tick();
	};

	const beginMediaPlayback = async () => {
		if (playbackStarted || !alive || phase() !== "film") return;
		playbackStarted = true;
		if (filmFallbackTimer) {
			clearTimeout(filmFallbackTimer);
			filmFallbackTimer = undefined;
		}
		const win = getCurrentWindow();
		await win.show().catch(() => undefined);
		await win.setFocus().catch(() => undefined);

		if (!alive || handoffTriggered || phase() !== "film") return;
		const src = audioSrc();
		if (src) {
			ensureAudioElements(src);
		}
		if (videoRef) {
			if (videoRef.currentTime > 0) videoRef.currentTime = 0;
			videoRef.playbackRate = 1;
			videoRef.muted = true;
		}
		if (outroAudio) {
			outroAudio.pause();
			outroAudio.volume = 1;
		}
		if (mainAudio) {
			try {
				mainAudio.currentTime = 0;
			} catch {}
			mainAudio.volume = 1;
			activeAudio = mainAudio;
			setAudioMuted(false);
			setAudioActive(true);
		}

		try {
			await Promise.all([
				videoRef?.play(),
				mainAudio?.play().catch(() => {
					setAudioActive(false);
				}),
			]);
		} catch {
			triggerHandoff(true);
			return;
		}

		if (!alive || handoffTriggered || phase() !== "film") return;
		escHideTimer = setTimeout(() => {
			if (alive && phase() === "film") {
				setEscVisible(true);
				escHideTimer = setTimeout(() => {
					if (alive && phase() === "film") setEscVisible(false);
				}, 4800);
			}
		}, 700);
		scheduleClockSync();
	};

	const startWelcomeCinema = async (isReplay: boolean) => {
		clearTimers();
		stopAllAudio();
		playbackStarted = false;
		handoffTriggered = false;
		setReplayOnly(isReplay);
		setPhase("film");
		setEscVisible(false);
		setCursorHidden(true);

		const win = getCurrentWindow();
		const geom = await resolveMonitorGeometry();
		await win
			.setPosition(new LogicalPosition(geom.monX, geom.monY))
			.catch(() => {});
		await win.setSize(new LogicalSize(geom.monW, geom.monH)).catch(() => {});
		await win.setAlwaysOnTop(true).catch(() => {});

		try {
			const [vidPath, audPath] = await Promise.all([
				resolveResource(WELCOME_VIDEO_RESOURCE),
				resolveResource(WELCOME_AUDIO_RESOURCE),
			]);
			if (!alive) return;
			const resolvedAudio = convertFileSrc(audPath);
			ensureAudioElements(resolvedAudio);
			setVideoSrc(convertFileSrc(vidPath));
			setAudioSrc(resolvedAudio);
		} catch {
			await restoreCardWindow();
			await win.show().catch(() => undefined);
			await win.setFocus().catch(() => undefined);
			if (alive) setPhase("card");
			return;
		}

		filmFallbackTimer = setTimeout(() => {
			if (!playbackStarted && alive && phase() === "film") {
				void beginMediaPlayback();
			}
		}, 900);
	};

	const showCardImmediately = async () => {
		const win = getCurrentWindow();
		await restoreCardWindow();
		await win.show().catch(() => undefined);
		await win.setFocus().catch(() => undefined);
	};

	const handlePointerMove = () => {
		if (phase() !== "film") return;
		setCursorHidden(false);
		setEscVisible(true);
		if (escHideTimer) clearTimeout(escHideTimer);
		if (cursorIdleTimer) clearTimeout(cursorIdleTimer);
		cursorIdleTimer = setTimeout(() => {
			if (alive && phase() === "film") {
				setCursorHidden(true);
				setEscVisible(false);
			}
		}, 2200);
	};

	const refresh = async () => {
		if (refreshing) return;
		refreshing = true;
		try {
			const result = await commands.doPermissionsCheck(false);
			if (alive) {
				setCheck(result);
				setError("");
			}
		} catch (e) {
			if (alive) setError(String(e));
		} finally {
			refreshing = false;
		}
	};

	const permitted = (key: OSPermission) => {
		const status = check()?.[key];
		return status ? isPermissionGranted(status) : false;
	};
	const permissionsReady = () =>
		permitted("screenRecording") && permitted("accessibility");

	const request = async (permission: OSPermission) => {
		setBusy(true);
		try {
			await requestAndVerifyPermission(
				commands,
				permission,
				check()?.[permission],
			);
			await refresh();
		} catch (e) {
			setError(String(e));
		} finally {
			if (alive) setBusy(false);
		}
	};

	const goToStep = (index: number) => {
		const clamped = Math.max(0, Math.min(WIZARD_STEPS.length - 1, index));
		if (clamped === stepIndex()) return;
		setFlipDir(clamped > stepIndex() ? "next" : "prev");
		setStepIndex(clamped);
		setFlipTick((n) => n + 1);
		if (WIZARD_STEPS[clamped].id === "cli") void refetchCli();
		if (WIZARD_STEPS[clamped].id === "agents") void refetchAgents();
	};

	const handleSelectLanguage = async (lang: InterfaceLanguage) => {
		await setInterfaceLanguage(lang).catch(() => undefined);
		if (alive && phase() !== "film") {
			void getCurrentWindow()
				.setFocus()
				.catch(() => undefined);
		}
	};

	const handleSelectTheme = async (theme: AppTheme) => {
		setSelectedTheme(theme);
		await generalSettingsStore.set({ theme }).catch(() => undefined);
	};

	const handleSelectCursorPreset = async (presetId: string) => {
		const preset = CURSOR_PRESETS.find((p) => p.id === presetId);
		if (!preset) return;
		setSelectedCursorPreset(presetId);
		const rawStyle =
			preset.id === "fluidSkydive-vortex" ? "fluidSkydive" : preset.id;
		await generalSettingsStore
			.set({
				defaultCursorStyle: rawStyle,
				defaultCursorTrailStyle: preset.trail,
				defaultCursorClickBounce: preset.bounce,
			})
			.catch(() => undefined);
	};

	const handleAddCliToPath = async () => {
		if (cliBusy()) return;
		setCliBusy(true);
		try {
			const next = await invoke<CliInstallStatus>("add_cli_to_path");
			mutateCli(next);
			setCliChoice("added");
			await generalSettingsStore
				.set({ cliPathDeclined: false })
				.catch(() => undefined);
			toast.success(
				localize("已将 jiankuscreen 添加到系统环境变量，重启终端生效"),
			);
		} catch (e) {
			toast.error(String(e));
		} finally {
			setCliBusy(false);
		}
	};

	const handleSkipCliPath = async () => {
		setCliChoice("skipped");
		await generalSettingsStore
			.set({ cliPathDeclined: true })
			.catch(() => undefined);
	};

	const handleMigrateLegacy = async () => {
		if (cliBusy()) return;
		setCliBusy(true);
		try {
			const next = await invoke<CliInstallStatus>("migrate_legacy_cli");
			mutateCli(next);
			toast.success(localize("已移除旧版 jianku 软链并安装 jiankuscreen"));
		} catch (e) {
			toast.error(String(e));
		} finally {
			setCliBusy(false);
		}
	};

	const finish = async () => {
		if (busy()) return;
		setBusy(true);
		try {
			await fadeOutAudio(380);
			await generalSettingsStore.set({
				hasCompletedStartup: true,
				hasCompletedOnboarding: true,
			});
			await commands.showWindow({ Main: { init_target_mode: null } });
			await getCurrentWindow().close();
		} catch (e) {
			setError(String(e));
			setBusy(false);
		}
	};

	onMount(() => {
		void refresh();
		void generalSettingsStore
			.get()
			.then((stored) => {
				if (!alive || !stored) return;
				setSelectedTheme(stored.theme ?? "light");
				if (stored.defaultCursorStyle) {
					if (
						stored.defaultCursorStyle === "fluidSkydive" &&
						stored.defaultCursorTrailStyle === "fluid"
					) {
						setSelectedCursorPreset("fluidSkydive-vortex");
					} else {
						setSelectedCursorPreset(stored.defaultCursorStyle);
					}
				}
				if (stored.cliPathDeclined) setCliChoice("skipped");
			})
			.catch(() => undefined);

		if (initialFilm.play) {
			void startWelcomeCinema(initialFilm.isReplay);
		} else {
			void showCardImmediately();
		}

		const onKeyDown = (e: KeyboardEvent) => {
			if (phase() === "film") {
				if (e.key === "Escape") {
					e.preventDefault();
					triggerHandoff(true);
				}
				return;
			}
			const tag = (e.target as HTMLElement | null)?.tagName;
			if (
				e.defaultPrevented ||
				currentStep().id === "shortcuts" ||
				tag === "INPUT" ||
				tag === "TEXTAREA"
			)
				return;
			if (e.key === "ArrowRight") {
				e.preventDefault();
				goToStep(stepIndex() + 1);
			} else if (e.key === "ArrowLeft") {
				e.preventDefault();
				goToStep(stepIndex() - 1);
			}
		};
		window.addEventListener("keydown", onKeyDown);

		let unlistenReplay: (() => void) | undefined;
		void listen(WELCOME_REPLAY_EVENT, () => {
			if (alive && phase() !== "film") {
				void startWelcomeCinema(true);
			}
		}).then((fn) => {
			unlistenReplay = fn;
		});

		const timer = setInterval(() => {
			if (document.visibilityState === "visible" && phase() !== "film") {
				void refresh();
			}
		}, 1500);

		onCleanup(() => {
			window.removeEventListener("keydown", onKeyDown);
			unlistenReplay?.();
			clearInterval(timer);
		});
	});

	onCleanup(() => {
		alive = false;
		clearTimers();
		stopAllAudio();
		videoRef?.pause();
	});

	const cardShellStyle = () => {
		if (phase() === "handoff") {
			const b = cardBounds();
			return { width: `${b.width}px`, height: `${b.height}px` };
		}
		return undefined;
	};

	const activeCursorMeta = createMemo(
		() =>
			CURSOR_PRESETS.find((p) => p.id === selectedCursorPreset()) ??
			CURSOR_PRESETS[0],
	);

	return (
		<div
			class="jk-welcome-root"
			classList={{
				"jk-welcome-cursor-hidden": phase() === "film" && cursorHidden(),
			}}
			onMouseMove={handlePointerMove}
		>
			<Show when={phase() !== "film"}>
				<div
					class="jk-welcome-card-stage"
					classList={{
						"jk-welcome-card-stage-handoff": phase() === "handoff",
					}}
				>
					<div
						class="jk-onboarding-card-shell"
						classList={{
							"jk-onboarding-card-shell-mac": isMacOS,
							"jk-onboarding-card-shell-handoff": phase() === "handoff",
						}}
						style={cardShellStyle()}
					>
						<header
							class="cap-window-header jk-window-titlebar jk-onboarding-titlebar"
							classList={{
								"flex-row": isWindows,
								"flex-row-reverse": !isWindows,
							}}
							data-tauri-drag-region
						>
							<span class="jk-guide-window-name" data-tauri-drag-region>
								{localize("简库镜传 Next")}
							</span>
							{isWindows ? (
								<CaptionControlsWindows11 class="ml-auto!" />
							) : (
								<CaptionControlsMacOS class="mr-auto! ml-3" />
							)}
						</header>

						<div class="jk-wizard-shell">
							<div class="jk-wizard-progress" role="tablist">
								<div class="jk-wizard-brand">
									<img src={brandLogo} alt={localize("简库镜传 Next")} />
									<span>{localize("初始化向导")}</span>
								</div>
								<div class="jk-wizard-dots">
									<For each={WIZARD_STEPS}>
										{(step, i) => (
											<button
												type="button"
												role="tab"
												aria-selected={stepIndex() === i()}
												aria-label={localize(step.label)}
												class="jk-wizard-dot"
												classList={{
													"is-active": stepIndex() === i(),
													"is-done": stepIndex() > i(),
												}}
												onClick={() => goToStep(i())}
											>
												<span class="jk-wizard-dot-pill" />
											</button>
										)}
									</For>
								</div>
								<span class="jk-wizard-step-count">
									{stepIndex() + 1} / {WIZARD_STEPS.length}
								</span>
							</div>

							<div class="jk-wizard-stage">
								<For each={[flipTick()]}>
									{() => (
										<div
											class="jk-wizard-card"
											classList={{
												"is-flip-next": flipDir() === "next",
												"is-flip-prev": flipDir() === "prev",
											}}
										>
											<div class="jk-wizard-hero">
												<WizardIllustration
													step={currentStep().id}
													cursorVariant={activeCursorMeta().variant}
													permissionsReady={permissionsReady()}
													cliReady={
														Boolean(latestCliStatus()?.onPath) ||
														Boolean(latestCliStatus()?.pathConfigured) ||
														cliChoice() === "added"
													}
													cliSkipped={cliChoice() === "skipped"}
													agentCount={detectedInstalledAgents().length}
													theme={selectedTheme()}
												/>
											</div>

											<div class="jk-wizard-content">
												<Show when={currentStep().id === "language"}>
													<div class="jk-wizard-head">
														<IconGlobe class="size-4 text-[var(--jk-primary)]" />
														<h2>{localize("选择界面语言")}</h2>
														<Show when={audioActive()}>
															<button
																type="button"
																class="jk-wizard-audio-btn ml-auto"
																aria-pressed={audioMuted()}
																aria-label={
																	audioMuted()
																		? localize("开启声音")
																		: localize("关闭声音")
																}
																title={
																	audioMuted()
																		? localize("开启声音")
																		: localize("关闭声音")
																}
																onClick={toggleWizardAudio}
															>
																<Show
																	when={audioMuted()}
																	fallback={<IconVolume2 class="size-3.5" />}
																>
																	<IconVolumeX class="size-3.5" />
																</Show>
																<span>
																	{audioMuted()
																		? localize("已静音")
																		: localize("关闭声音")}
																</span>
															</button>
														</Show>
													</div>
													<p class="jk-wizard-desc">
														{localize(
															"选择最顺手的界面语言，后续随时可在「设置 → 通用」切换。",
														)}
													</p>
													<div class="jk-wizard-option-grid">
														<For each={LANGUAGE_OPTIONS}>
															{(opt) => (
																<button
																	type="button"
																	class="jk-wizard-choice"
																	classList={{
																		"is-selected":
																			interfaceLanguage() === opt.id,
																	}}
																	onClick={() =>
																		void handleSelectLanguage(opt.id)
																	}
																>
																	<div class="flex items-center justify-between w-full">
																		<strong>{opt.label}</strong>
																		<Show when={interfaceLanguage() === opt.id}>
																			<IconCheck class="size-4 text-[var(--jk-primary)]" />
																		</Show>
																	</div>
																	<small>{opt.sub}</small>
																</button>
															)}
														</For>
													</div>
												</Show>

												<Show when={currentStep().id === "appearance"}>
													<div class="jk-wizard-head">
														<IconPalette class="size-4 text-[var(--jk-primary)]" />
														<h2>{localize("外观与配色")}</h2>
													</div>
													<p class="jk-wizard-desc">
														{localize(
															"挑一个舒适的明暗模式与主题强调色，实时应用于整个工作台。",
														)}
													</p>
													<div class="jk-wizard-theme-row">
														<For each={THEME_OPTIONS}>
															{(opt) => (
																<button
																	type="button"
																	class="jk-wizard-theme-card"
																	classList={{
																		"is-selected": selectedTheme() === opt.id,
																	}}
																	onClick={() => void handleSelectTheme(opt.id)}
																>
																	<div
																		class="jk-theme-mini"
																		data-theme={opt.id}
																	>
																		<i />
																		<span>
																			<b />
																			<b />
																			<b />
																		</span>
																	</div>
																	<span>{localize(opt.label)}</span>
																</button>
															)}
														</For>
													</div>
													<div class="mt-3">
														<ColorSchemeOptions />
													</div>
												</Show>

												<Show when={currentStep().id === "permissions"}>
													<div class="jk-wizard-head">
														<IconShield class="size-4 text-[var(--jk-primary)]" />
														<h2>{localize("系统权限")}</h2>
													</div>
													<p class="jk-wizard-desc">
														{localize(
															"开启屏幕录制与辅助功能即可完整录屏并记录平滑光标；麦克风和摄像头按需开启。",
														)}
													</p>
													<div class="jk-guide-permissions">
														<For each={permissions}>
															{(permission) => (
																<div class="jk-guide-permission jk-wizard-perm-row">
																	<div>
																		<span class="jk-guide-label">
																			{localize(permission.name)}
																			<Show when={permission.optional}>
																				<small>{localize("可选")}</small>
																			</Show>
																		</span>
																		<p>{localize(permission.detail)}</p>
																	</div>
																	<Button
																		variant={
																			permitted(permission.key)
																				? "gray"
																				: "primary"
																		}
																		disabled={
																			busy() || permitted(permission.key)
																		}
																		onClick={() => void request(permission.key)}
																	>
																		<Show when={permitted(permission.key)}>
																			<IconCheck class="size-4" />
																		</Show>
																		{permitted(permission.key)
																			? localize("已开启")
																			: localize("开启")}
																	</Button>
																</div>
															)}
														</For>
													</div>
													<div class="flex items-center gap-2 mt-2">
														<button
															type="button"
															class="jk-tonal-button text-xs"
															onClick={() => void refresh()}
															disabled={busy()}
														>
															{localize("重新检测")}
														</button>
														<button
															type="button"
															class="jk-tonal-button text-xs"
															disabled={busy()}
															onClick={() =>
																void commands
																	.restartApp()
																	.catch((e: unknown) => setError(String(e)))
															}
														>
															{localize("重新启动")}
														</button>
													</div>
												</Show>

												<Show when={currentStep().id === "cursor"}>
													<div class="jk-wizard-head">
														<IconMousePointer2 class="size-4 text-[var(--jk-primary)]" />
														<h2>{localize("默认光标风格")}</h2>
													</div>
													<p class="jk-wizard-desc">
														{localize(
															"既保留原有录制光标，也可切换到守拙灵动或流体 SDF 光标与拖尾；编辑时随时可改。",
														)}
													</p>
													<div class="jk-wizard-option-grid is-compact">
														<For each={CURSOR_PRESETS}>
															{(preset) => (
																<button
																	type="button"
																	class="jk-wizard-choice"
																	classList={{
																		"is-selected":
																			selectedCursorPreset() === preset.id,
																	}}
																	onClick={() =>
																		void handleSelectCursorPreset(preset.id)
																	}
																>
																	<div class="flex items-center justify-between w-full">
																		<strong>{localize(preset.name)}</strong>
																		<Show
																			when={
																				selectedCursorPreset() === preset.id
																			}
																		>
																			<IconCheck class="size-3.5 text-[var(--jk-primary)]" />
																		</Show>
																	</div>
																	<small>{localize(preset.detail)}</small>
																</button>
															)}
														</For>
													</div>
												</Show>

												<Show when={currentStep().id === "shortcuts"}>
													<div class="jk-wizard-head">
														<h2>{localize("快捷键")}</h2>
													</div>
													<div class="min-h-0 flex-1 overflow-y-auto">
														<HotkeySettings wizard />
													</div>
												</Show>
												<Show when={currentStep().id === "cli"}>
													<div class="jk-wizard-head">
														<IconTerminal class="size-4 text-[var(--jk-primary)]" />
														<h2>{localize("添加 jiankuscreen 命令行工具")}</h2>
													</div>
													<p class="jk-wizard-desc">
														{localize(
															"是否将 jiankuscreen 添加到系统环境变量（PATH），以便在终端和外部 AI Agent 中直接调用？",
														)}
													</p>

													<Show when={latestCliStatus()?.legacyShimPath}>
														{(legacyPath) => (
															<div class="jk-wizard-notice is-warn">
																<IconAlertTriangle class="size-4 shrink-0" />
																<div class="flex-1 min-w-0">
																	<strong>
																		{localize("检测到旧版 jianku 软链")}
																	</strong>
																	<p class="truncate">{legacyPath()}</p>
																</div>
																<Button
																	size="sm"
																	variant="gray"
																	disabled={cliBusy()}
																	onClick={() => void handleMigrateLegacy()}
																>
																	{localize("迁移")}
																</Button>
															</div>
														)}
													</Show>

													<div class="jk-wizard-cli-actions">
														<Button
															variant={
																cliChoice() === "added" ||
																latestCliStatus()?.pathConfigured
																	? "gray"
																	: "primary"
															}
															disabled={cliBusy()}
															onClick={() => void handleAddCliToPath()}
														>
															<Show
																when={
																	cliChoice() === "added" ||
																	latestCliStatus()?.pathConfigured
																}
															>
																<IconCheck class="size-4" />
															</Show>
															{cliBusy()
																? localize("正在添加…")
																: cliChoice() === "added" ||
																		latestCliStatus()?.pathConfigured
																	? localize("已添加到系统环境变量")
																	: localize("添加到系统环境变量")}
														</Button>
														<button
															type="button"
															class="jk-tonal-button"
															disabled={cliBusy()}
															onClick={() => void handleSkipCliPath()}
														>
															{localize("暂不添加")}
														</button>
													</div>

													<Show
														when={
															cliChoice() === "added" ||
															latestCliStatus()?.pathConfigured
														}
													>
														<div class="jk-wizard-notice is-ok">
															<IconCheck class="size-4 shrink-0" />
															<span>
																{localize(
																	"已配置完成。新开终端输入 jiankuscreen 即可启用（配置文件：{profile}）。",
																	{
																		profile:
																			latestCliStatus()?.profilePath ??
																			"shell PATH",
																	},
																)}
															</span>
														</div>
													</Show>

													<Show
														when={
															cliChoice() === "skipped" &&
															!latestCliStatus()?.pathConfigured
														}
													>
														<div class="jk-wizard-notice">
															<span>
																{localize(
																	"已跳过添加。之后随时可在「设置 → 命令行工具」中一键将 jiankuscreen 添加到系统环境变量。",
																)}
															</span>
														</div>
													</Show>
												</Show>

												<Show when={currentStep().id === "agents"}>
													<div class="jk-wizard-head">
														<IconSparkles class="size-4 text-[var(--jk-primary)]" />
														<h2>{localize("AI 剪辑与本机 Agent")}</h2>
													</div>
													<p class="jk-wizard-desc">
														{localize(
															"编辑器的 AI 剪辑既支持填入大模型 API，也可直调本机已安装的 Agent CLI。",
														)}
													</p>
													<div class="flex items-center justify-between gap-2 mb-2">
														<span class="text-xs font-medium text-[var(--jk-ink)]">
															{detectedInstalledAgents().length > 0
																? localize(
																		"已检测到 {count} 款可用 Agent CLI",
																		{
																			count: detectedInstalledAgents().length,
																		},
																	)
																: localize("暂未检测到本机 Agent CLI")}
														</span>
														<button
															type="button"
															class="jk-tonal-button text-xs inline-flex items-center gap-1"
															onClick={() => void refetchAgents()}
														>
															<IconRefreshCw class="size-3" />
															{localize("重新检测")}
														</button>
													</div>
													<div class="jk-wizard-agent-list">
														<Show
															when={detectedInstalledAgents().length > 0}
															fallback={
																<p class="text-xs text-[var(--jk-muted)]">
																	{localize(
																		"支持 OpenCode、Claude Code、Codex、Antigravity、Gemini CLI、Cursor CLI 等 19+ 款工具，也可自定义命令模板。",
																	)}
																</p>
															}
														>
															<For each={detectedInstalledAgents()}>
																{(agent) => (
																	<div class="jk-wizard-agent-chip">
																		<IconCheck class="size-3.5 text-emerald-500" />
																		<span>{agent.name}</span>
																	</div>
																)}
															</For>
														</Show>
													</div>
												</Show>

												<Show when={currentStep().id === "done"}>
													<div class="jk-wizard-head">
														<IconCheck class="size-4 text-[var(--jk-primary)]" />
														<h2>{localize("一切就绪")}</h2>
													</div>
													<p class="jk-wizard-desc">
														{localize(
															"已完成基础偏好设置，点击下方按钮立即进入工作台开始录制与剪辑。",
														)}
													</p>
													<div class="jk-wizard-summary">
														<div>
															<span>{localize("界面语言")}</span>
															<strong>{interfaceLanguage()}</strong>
														</div>
														<div>
															<span>{localize("外观模式")}</span>
															<strong>{selectedTheme()}</strong>
														</div>
														<div>
															<span>{localize("必要权限")}</span>
															<strong>
																{permissionsReady()
																	? localize("已就绪")
																	: localize("稍后补开")}
															</strong>
														</div>
														<div>
															<span>{localize("默认光标")}</span>
															<strong>
																{localize(activeCursorMeta().name)}
															</strong>
														</div>
														<div>
															<span>jiankuscreen CLI</span>
															<strong>
																{latestCliStatus()?.onPath ||
																latestCliStatus()?.pathConfigured ||
																cliChoice() === "added"
																	? localize("已加入 PATH")
																	: localize("可在设置添加")}
															</strong>
														</div>
														<div>
															<span>{localize("本机 Agent")}</span>
															<strong>
																{detectedInstalledAgents().length}{" "}
																{localize("款")}
															</strong>
														</div>
													</div>
												</Show>

												<Show when={error()}>
													<p role="alert" class="jk-guide-error">
														{error()}
													</p>
												</Show>
											</div>
										</div>
									)}
								</For>
							</div>

							<footer class="jk-guide-footer jk-wizard-footer">
								<button
									type="button"
									class="jk-tonal-button jk-guide-replay-btn"
									disabled={busy()}
									onClick={() => void startWelcomeCinema(true)}
								>
									<IconPlay class="size-3.5" />
									{localize("重播欢迎片")}
								</button>

								<Show when={stepIndex() > 0}>
									<button
										type="button"
										class="jk-tonal-button inline-flex items-center gap-1"
										disabled={busy()}
										onClick={() => goToStep(stepIndex() - 1)}
									>
										<IconArrowLeft class="size-3.5" />
										{localize("上一步")}
									</button>
								</Show>

								<button
									type="button"
									class="jk-tonal-button ml-auto"
									disabled={busy()}
									onClick={() => void finish()}
								>
									{localize("跳过并进入")}
								</button>

								<Show
									when={stepIndex() < WIZARD_STEPS.length - 1}
									fallback={
										<Button disabled={busy()} onClick={() => void finish()}>
											{localize("进入工作台")}
										</Button>
									}
								>
									<Button
										disabled={busy()}
										onClick={() => goToStep(stepIndex() + 1)}
									>
										{localize("下一步")}
										<IconArrowRight class="size-3.5 ml-1" />
									</Button>
								</Show>
							</footer>
						</div>
					</div>
				</div>
			</Show>

			<Show when={phase() === "film"}>
				<div class="jk-welcome-stage">
					<Show when={videoSrc()}>
						<video
							ref={videoRef}
							class="jk-welcome-video"
							src={videoSrc()}
							muted
							playsinline
							preload="auto"
							onLoadedData={() => void beginMediaPlayback()}
							onEnded={() => triggerHandoff(false)}
							onError={() => triggerHandoff(true)}
						/>
					</Show>
					<button
						type="button"
						class="jk-welcome-esc"
						classList={{ "jk-welcome-esc-visible": escVisible() }}
						onClick={() => triggerHandoff(true)}
					>
						<span class="jk-welcome-esc-key">ESC</span>
						<span>{localize("按 ESC 键退出")}</span>
					</button>
				</div>
			</Show>
		</div>
	);
}

function WizardIllustration(props: {
	step: WizardStepId;
	cursorVariant: "auto" | "shouzhuo" | "comet" | "osu" | "fluid";
	permissionsReady: boolean;
	cliReady: boolean;
	cliSkipped: boolean;
	agentCount: number;
	theme: AppTheme;
}) {
	return (
		<div class="jk-wizard-diagram" data-step={props.step}>
			<Show when={props.step === "language"}>
				<div class="jk-diag-lang">
					<span class="jk-diag-glyph is-a">中</span>
					<span class="jk-diag-glyph is-b">Aa</span>
					<span class="jk-diag-ring" />
					<div class="jk-diag-badge">zh · en · OS</div>
				</div>
			</Show>

			<Show when={props.step === "appearance"}>
				<div class="jk-diag-aperture" data-theme={props.theme}>
					<div class="jk-diag-frame is-back" />
					<div class="jk-diag-frame is-front">
						<span class="jk-diag-rec-dot" />
						<span class="jk-diag-bar" />
						<span class="jk-diag-bar is-short" />
					</div>
				</div>
			</Show>

			<Show when={props.step === "permissions"}>
				<div
					class="jk-diag-shield"
					classList={{ "is-ready": props.permissionsReady }}
				>
					<div class="jk-diag-pulse" />
					<div class="jk-diag-shield-core">
						<Show when={props.permissionsReady} fallback={<IconShield />}>
							<IconCheck />
						</Show>
					</div>
				</div>
			</Show>

			<Show when={props.step === "cursor"}>
				<div class="jk-diag-cursor-stage" data-variant={props.cursorVariant}>
					<CursorPreviewCanvas variant={props.cursorVariant} />
					<span class="jk-diag-caption">
						{props.cursorVariant === "comet"
							? "SDF Comet"
							: props.cursorVariant === "fluid"
								? "Fluid Vortex"
								: props.cursorVariant === "osu"
									? "Precision Ring"
									: props.cursorVariant === "shouzhuo"
										? "Arc + Bounce"
										: "Recorded"}
					</span>
				</div>
			</Show>

			<Show when={props.step === "shortcuts"}>
				<div class="flex items-center gap-2 text-2xl font-semibold">
					<For each={["J", "K", "L"]}>
						{(key) => (
							<kbd class="grid size-12 place-items-center rounded-xl border border-[var(--jk-line)] bg-[var(--jk-paper)] text-[var(--jk-ink)] shadow-sm">
								{key}
							</kbd>
						)}
					</For>
				</div>
			</Show>
			<Show when={props.step === "cli"}>
				<div
					class="jk-diag-terminal"
					classList={{
						"is-ready": props.cliReady,
						"is-skipped": props.cliSkipped && !props.cliReady,
					}}
				>
					<div class="jk-diag-term-dots">
						<i />
						<i />
						<i />
					</div>
					<code>
						<span class="jk-diag-prompt">$</span> jiankuscreen{" "}
						<span class="jk-diag-blink">_</span>
					</code>
					<div class="jk-diag-term-out">
						{props.cliReady
							? "PATH OK · ready for agents"
							: props.cliSkipped
								? "skipped · enable in Settings"
								: '{"ok": true, "cli": "v0.2"}'}
					</div>
				</div>
			</Show>

			<Show when={props.step === "agents"}>
				<div class="jk-diag-radar">
					<span class="jk-diag-radar-sweep" />
					<span class="jk-diag-radar-ring" />
					<span class="jk-diag-node is-1" />
					<span class="jk-diag-node is-2" />
					<span class="jk-diag-node is-3" />
					<div class="jk-diag-radar-count">{props.agentCount}</div>
				</div>
			</Show>

			<Show when={props.step === "done"}>
				<div class="jk-diag-done">
					<span class="jk-diag-done-ring" />
					<IconCheck class="size-10" />
				</div>
			</Show>
		</div>
	);
}

function CursorPreviewCanvas(props: {
	variant: "auto" | "shouzhuo" | "comet" | "osu" | "fluid";
}) {
	let canvasRef: HTMLCanvasElement | undefined;

	onMount(() => {
		const canvas = canvasRef;
		if (!canvas) return;
		const ctx = canvas.getContext("2d");
		if (!ctx) return;
		const reduced = prefersReducedMotion();
		let raf = 0;

		const samplePoint = (tSec: number, w: number, h: number) => {
			const cx = w * 0.5;
			const cy = h * 0.48;
			const rx = Math.max(46, w * 0.34);
			const ry = Math.max(64, h * 0.25);
			const phase = tSec * 1.45;
			return {
				x: cx + Math.sin(phase) * rx,
				y: cy + Math.sin(phase * 2) * ry * 0.65 - Math.cos(phase) * ry * 0.28,
			};
		};

		const drawArrow = (
			x: number,
			y: number,
			angle: number,
			scale: number,
			fill: string,
			stroke: string,
		) => {
			ctx.save();
			ctx.translate(x, y);
			ctx.rotate(angle);
			ctx.scale(scale, scale);
			ctx.beginPath();
			ctx.moveTo(0, 0);
			ctx.lineTo(0, 17);
			ctx.lineTo(4.6, 13.4);
			ctx.lineTo(8.2, 20.4);
			ctx.lineTo(10.8, 19.1);
			ctx.lineTo(7.1, 12.1);
			ctx.lineTo(12.2, 11.4);
			ctx.closePath();
			ctx.shadowColor = "rgba(0,0,0,0.22)";
			ctx.shadowBlur = 8;
			ctx.shadowOffsetY = 2;
			ctx.fillStyle = fill;
			ctx.fill();
			ctx.shadowColor = "transparent";
			ctx.lineWidth = 1.6;
			ctx.lineJoin = "round";
			ctx.strokeStyle = stroke;
			ctx.stroke();
			ctx.restore();
		};

		const render = (nowMs: number) => {
			const rect = canvas.getBoundingClientRect();
			const w = Math.max(120, rect.width || 220);
			const h = Math.max(160, rect.height || 300);
			const dpr = Math.min(2.5, window.devicePixelRatio || 1);
			const bw = Math.round(w * dpr);
			const bh = Math.round(h * dpr);
			if (canvas.width !== bw || canvas.height !== bh) {
				canvas.width = bw;
				canvas.height = bh;
			}
			ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
			ctx.clearRect(0, 0, w, h);

			const isDark = document.documentElement.classList.contains("dark");
			const styles = getComputedStyle(document.documentElement);
			const primary =
				styles.getPropertyValue("--jk-primary").trim() || "#d13212";
			const ink = styles.getPropertyValue("--jk-ink").trim() || "#191a1c";
			const tSec = reduced ? 1.15 : nowMs / 1000;
			const variant = props.variant;

			// Subtle drafting grid gives the preview depth without clutter.
			ctx.strokeStyle = isDark
				? "rgba(255,255,255,0.05)"
				: "rgba(24,25,28,0.055)";
			ctx.lineWidth = 1;
			const step = 28;
			ctx.beginPath();
			for (let gx = step; gx < w; gx += step) {
				ctx.moveTo(gx, 0);
				ctx.lineTo(gx, h);
			}
			for (let gy = step; gy < h; gy += step) {
				ctx.moveTo(0, gy);
				ctx.lineTo(w, gy);
			}
			ctx.stroke();

			const nodes = 56;
			const spanSec =
				variant === "fluid" ? 1.15 : variant === "comet" ? 0.62 : 0.72;
			const pts: Array<{ x: number; y: number; frac: number }> = [];
			for (let i = 0; i < nodes; i += 1) {
				const frac = i / (nodes - 1);
				const p = samplePoint(tSec - frac * spanSec, w, h);
				pts.push({ ...p, frac });
			}
			const head = pts[0];
			const prev = pts[2] ?? pts[1];
			const vx = head.x - prev.x;
			const vy = head.y - prev.y;
			const moveAngle = Math.atan2(vy, vx);

			const clickCycle = reduced ? 0.9 : (tSec * 0.55) % 1;
			const clickPulse = clickCycle < 0.22 ? clickCycle / 0.22 : -1;
			const bounceScale =
				variant === "auto" || clickPulse < 0
					? 1
					: 1 - 0.18 * Math.sin(Math.PI * clickPulse ** 0.75);

			if (variant === "fluid") {
				// Continuous tapered ribbon with cosine iridescent palette matching fluid_cursor.wgsl.
				for (let i = pts.length - 2; i >= 0; i -= 1) {
					const a = pts[i];
					const b = pts[i + 1];
					const wave = Math.sin(a.frac * 15 - tSec * 7.2);
					const radius =
						(11.5 * (1 - a.frac) ** 0.85 + 1.1) *
						(1 + 0.22 * wave * (1 - a.frac * 0.3));
					const phase = a.frac * 5.2 - tSec * 2.8 + wave * 0.65;
					const r = Math.round((0.56 + 0.44 * Math.cos(phase)) * 255);
					const g = Math.round((0.56 + 0.44 * Math.cos(phase + 2.094)) * 255);
					const bl = Math.round((0.56 + 0.44 * Math.cos(phase + 4.188)) * 255);
					const alpha = (1 - a.frac) ** 0.7 * 0.88;
					ctx.strokeStyle = `rgba(${r},${g},${bl},${alpha.toFixed(3)})`;
					ctx.lineWidth = radius * 2.15;
					ctx.lineCap = "round";
					ctx.beginPath();
					ctx.moveTo(b.x, b.y);
					ctx.lineTo(a.x, a.y);
					ctx.stroke();

					ctx.strokeStyle = `rgba(${Math.min(255, r + 40)},${Math.min(255, g + 40)},${Math.min(255, bl + 40)},${(alpha * 0.3).toFixed(3)})`;
					ctx.lineWidth = radius * 3.4;
					ctx.beginPath();
					ctx.moveTo(b.x, b.y);
					ctx.lineTo(a.x, a.y);
					ctx.stroke();
				}
			} else if (variant === "comet") {
				for (let i = pts.length - 2; i >= 0; i -= 1) {
					const a = pts[i];
					const b = pts[i + 1];
					const alpha = (1 - a.frac) ** 1.35 * 0.85;
					const lw = 11.5 * (1 - a.frac) ** 1.15 + 0.8;
					ctx.strokeStyle = `rgba(76, 166, 255, ${(alpha * 0.35).toFixed(3)})`;
					ctx.lineWidth = lw * 2.0;
					ctx.lineCap = "round";
					ctx.beginPath();
					ctx.moveTo(b.x, b.y);
					ctx.lineTo(a.x, a.y);
					ctx.stroke();

					ctx.strokeStyle = `rgba(235, 246, 255, ${alpha.toFixed(3)})`;
					ctx.lineWidth = lw;
					ctx.beginPath();
					ctx.moveTo(b.x, b.y);
					ctx.lineTo(a.x, a.y);
					ctx.stroke();
				}
			} else if (variant === "osu") {
				for (let i = pts.length - 1; i >= 0; i -= 3) {
					const p = pts[i];
					const alpha = (1 - p.frac) ** 1.15 * 0.78;
					const r = 6.2 * (1 - p.frac * 0.65);
					ctx.fillStyle = primary;
					ctx.globalAlpha = alpha * 0.35;
					ctx.beginPath();
					ctx.arc(p.x, p.y, r * 1.9, 0, Math.PI * 2);
					ctx.fill();
					ctx.globalAlpha = alpha;
					ctx.beginPath();
					ctx.arc(p.x, p.y, r, 0, Math.PI * 2);
					ctx.fill();
				}
				ctx.globalAlpha = 1;
			} else if (variant === "auto") {
				ctx.strokeStyle = isDark
					? "rgba(255,255,255,0.16)"
					: "rgba(24,25,28,0.14)";
				ctx.lineWidth = 1.5;
				ctx.setLineDash([4, 5]);
				ctx.beginPath();
				for (let i = 0; i < pts.length; i += 1) {
					if (i === 0) ctx.moveTo(pts[i].x, pts[i].y);
					else ctx.lineTo(pts[i].x, pts[i].y);
				}
				ctx.stroke();
				ctx.setLineDash([]);
			}

			if (clickPulse >= 0) {
				const ringR = 8 + clickPulse * 24;
				ctx.strokeStyle = primary;
				ctx.globalAlpha = (1 - clickPulse) * 0.65;
				ctx.lineWidth = 2;
				ctx.beginPath();
				ctx.arc(head.x, head.y, ringR, 0, Math.PI * 2);
				ctx.stroke();
				ctx.globalAlpha = 1;
			}

			if (variant === "fluid") {
				ctx.save();
				ctx.translate(head.x, head.y);
				ctx.rotate(moveAngle);
				ctx.scale(bounceScale, bounceScale);
				ctx.beginPath();
				ctx.moveTo(13, 0);
				ctx.quadraticCurveTo(-2, -9, -12, -5.5);
				ctx.quadraticCurveTo(-7, 0, -12, 5.5);
				ctx.quadraticCurveTo(-2, 9, 13, 0);
				ctx.closePath();
				ctx.shadowColor = "rgba(0,0,0,0.22)";
				ctx.shadowBlur = 10;
				ctx.fillStyle = isDark ? "#f4f3ef" : "#ffffff";
				ctx.fill();
				ctx.shadowColor = "transparent";
				ctx.lineWidth = 1.4;
				ctx.strokeStyle = isDark
					? "rgba(255,255,255,0.85)"
					: "rgba(24,25,28,0.25)";
				ctx.stroke();
				ctx.restore();
			} else if (variant === "comet") {
				ctx.save();
				ctx.translate(head.x, head.y);
				ctx.rotate(moveAngle);
				ctx.scale(bounceScale, bounceScale);
				ctx.beginPath();
				ctx.moveTo(12, 0);
				ctx.lineTo(-9, -7);
				ctx.lineTo(-4.5, 0);
				ctx.lineTo(-9, 7);
				ctx.closePath();
				ctx.shadowColor = "rgba(76, 166, 255, 0.55)";
				ctx.shadowBlur = 12;
				ctx.fillStyle = "#f2f8ff";
				ctx.fill();
				ctx.shadowColor = "transparent";
				ctx.lineWidth = 1.3;
				ctx.strokeStyle = "#4ca6ff";
				ctx.stroke();
				ctx.restore();
			} else if (variant === "osu") {
				ctx.save();
				ctx.translate(head.x, head.y);
				ctx.scale(bounceScale, bounceScale);
				ctx.beginPath();
				ctx.arc(0, 0, 10, 0, Math.PI * 2);
				ctx.fillStyle = isDark ? "rgba(24,25,28,0.85)" : "#ffffff";
				ctx.fill();
				ctx.lineWidth = 3;
				ctx.strokeStyle = primary;
				ctx.stroke();
				ctx.beginPath();
				ctx.arc(0, 0, 2.5, 0, Math.PI * 2);
				ctx.fillStyle = primary;
				ctx.fill();
				ctx.restore();
			} else if (variant === "shouzhuo") {
				const tilt = Math.max(-0.42, Math.min(0.42, vx * 0.055));
				drawArrow(head.x, head.y, tilt, bounceScale * 1.15, primary, "#ffffff");
			} else {
				drawArrow(head.x, head.y, 0, 1.05, ink, "#ffffff");
			}

			if (!reduced) {
				raf = requestAnimationFrame(render);
			}
		};

		raf = requestAnimationFrame(render);
		onCleanup(() => {
			if (raf) cancelAnimationFrame(raf);
		});
	});

	return <canvas ref={canvasRef} class="jk-diag-cursor-canvas" />;
}
