import { Route, Router, useCurrentMatches } from "@solidjs/router";
import {
	focusManager,
	QueryClient,
	QueryClientProvider,
} from "@tanstack/solid-query";
import {
	getCurrentWebviewWindow,
	type WebviewWindow,
} from "@tauri-apps/api/webviewWindow";
import { message } from "@tauri-apps/plugin-dialog";
import {
	createEffect,
	createSignal,
	lazy,
	onCleanup,
	onMount,
	Suspense,
} from "solid-js";
import { Toaster } from "solid-toast";
import { installLanguage } from "~/utils/i18n";

import "@cap/ui-solid/main.css";
import "unfonts.css";
import "./styles/theme.css";
import "./styles/expressive.css";
import "./styles/workspace.css";

import { CapErrorBoundary } from "./components/CapErrorBoundary";
import WindowChromeLayout from "./routes/(window-chrome)";
import SettingsLayout from "./routes/(window-chrome)/settings";
import { authStore, generalSettingsStore } from "./store";
import { identifyUser, initAnonymousUser } from "./utils/analytics";
import { installDynamicTheme } from "./utils/dynamic-theme";
import { installExpressiveMotion } from "./utils/expressive-motion";
import { type AppTheme, commands } from "./utils/tauri";
import titlebar from "./utils/titlebar-state";

const NewMainPage = lazy(() => import("./routes/(window-chrome)/new-main"));
const SettingsGeneralPage = lazy(
	() => import("./routes/(window-chrome)/settings/general"),
);
const SettingsQualityPage = lazy(
	() => import("./routes/(window-chrome)/settings/quality"),
);
const SettingsRecordingsPage = lazy(
	() => import("./routes/(window-chrome)/settings/recordings"),
);
const SettingsTranscriptionPage = lazy(
	() => import("./routes/(window-chrome)/settings/transcription"),
);
const SettingsScreenshotsPage = lazy(
	() => import("./routes/(window-chrome)/settings/screenshots"),
);
const SettingsAutomationsPage = lazy(
	() => import("./routes/(window-chrome)/settings/automations"),
);
const SettingsHotkeysPage = lazy(
	() => import("./routes/(window-chrome)/settings/hotkeys"),
);
const SettingsCliPage = lazy(
	() => import("./routes/(window-chrome)/settings/cli"),
);
const SettingsChangelogPage = lazy(
	() => import("./routes/(window-chrome)/settings/changelog"),
);
const SettingsFeedbackPage = lazy(
	() => import("./routes/(window-chrome)/settings/feedback"),
);
const SettingsExperimentalPage = lazy(
	() => import("./routes/(window-chrome)/settings/experimental"),
);
const SettingsLicensePage = lazy(
	() => import("./routes/(window-chrome)/settings/license"),
);
const SettingsIntegrationsPage = lazy(
	() => import("./routes/(window-chrome)/settings/integrations"),
);
const SettingsS3ConfigPage = lazy(
	() => import("./routes/(window-chrome)/settings/integrations/s3-config"),
);
const SettingsGoogleDriveConfigPage = lazy(
	() =>
		import(
			"./routes/(window-chrome)/settings/integrations/google-drive-config"
		),
);
const OnboardingPage = lazy(
	() => import("./routes/(window-chrome)/onboarding"),
);
const UpgradePage = lazy(() => import("./routes/(window-chrome)/upgrade"));
const UpdatePage = lazy(() => import("./routes/(window-chrome)/update"));
const CameraPage = lazy(() => import("./routes/camera"));
const CaptureAreaPage = lazy(() => import("./routes/capture-area"));
const DebugPage = lazy(() => import("./routes/debug"));
const EditorPage = lazy(() => import("./routes/editor"));
const PresentationOutputPage = lazy(
	() => import("./routes/presentation-output"),
);
const InProgressRecordingPage = lazy(
	() => import("./routes/in-progress-recording"),
);
const ModeSelectPage = lazy(() => import("./routes/mode-select"));
const NotificationsPage = lazy(() => import("./routes/notifications"));
const RecordingsOverlayPage = lazy(() => import("./routes/recordings-overlay"));
const ScreenshotEditorPage = lazy(() => import("./routes/screenshot-editor"));
const TargetSelectOverlayPage = lazy(
	() => import("./routes/target-select-overlay"),
);
const WindowCaptureOccluderPage = lazy(
	() => import("./routes/window-capture-occluder"),
);
const TeleprompterPage = lazy(() => import("./routes/teleprompter"));

const queryClient = new QueryClient({
	defaultOptions: {
		queries: {
			refetchOnWindowFocus: false,
			refetchOnReconnect: false,
		},
		mutations: {
			onError: (e) => {
				message(`Error\n${e}`);
			},
		},
	},
});

export default function App() {
	return (
		<QueryClientProvider client={queryClient}>
			<Suspense>
				<Inner />
			</Suspense>
		</QueryClientProvider>
	);
}

function Inner() {
	const currentWindow = getCurrentWebviewWindow();
	createThemeListener(currentWindow);
	createHiddenWindowQueryPause(currentWindow);

	onMount(() => {
		initAnonymousUser();
		// OpenPanel keeps profileId in memory only (PostHog persisted it), so
		// sign-in-time identify alone loses attribution after an app restart.
		void authStore.get().then((auth) => {
			if (auth?.user_id) identifyUser(auth.user_id);
		});
		prewarmFontCaches();
	});

	return (
		<>
			<Toaster
				position="bottom-right"
				containerStyle={{
					"margin-top": titlebar.height,
				}}
				toastOptions={{
					duration: 3500,
					style: {
						padding: "8px 16px",
						"border-radius": "15px",
						"border-color": "var(--gray-200)",
						"border-width": "1px",
						"font-size": "1rem",
						"background-color": "var(--gray-50)",
						color: "var(--text-secondary)",
					},
				}}
			/>
			<CapErrorBoundary>
				<Router
					root={(props) => {
						const matches = useCurrentMatches();
						createEffect(() => {
							const path = matches().at(-1)?.path ?? "/";
							document.documentElement.dataset.jkRoute =
								path.split("/")[1] || "home";
						});

						onMount(() => {
							let autoShow = true;
							for (const match of matches()) {
								if (match.route.info?.AUTO_SHOW_WINDOW === false)
									autoShow = false;
							}

							if (
								location.pathname === "/" ||
								location.pathname === "/camera" ||
								location.pathname === "/screenshot-editor" ||
								location.pathname === "/target-select-overlay" ||
								location.pathname === "/window-capture-occluder" ||
								location.pathname.startsWith("/settings")
							) {
								return;
							}

							if (autoShow) {
								void currentWindow.show();
								void currentWindow.setFocus();
							} else {
								// The route reveals itself after its first themed paint to
								// avoid a load flash. Safety net so the window is never left
								// hidden if that self-reveal never runs (e.g. chunk load error).
								setTimeout(() => void currentWindow.show(), 2000);
							}
						});

						return <Suspense fallback={null}>{props.children}</Suspense>;
					}}
				>
					<Route path="/" component={WindowChromeLayout}>
						<Route path="/" component={NewMainPage} />
						<Route path="/settings" component={SettingsLayout}>
							<Route path="/" component={SettingsGeneralPage} />
							<Route path="/general" component={SettingsGeneralPage} />
							<Route path="/quality" component={SettingsQualityPage} />
							<Route path="/recordings" component={SettingsRecordingsPage} />
							<Route
								path="/transcription"
								component={SettingsTranscriptionPage}
							/>
							<Route path="/screenshots" component={SettingsScreenshotsPage} />
							<Route path="/automations" component={SettingsAutomationsPage} />
							<Route path="/hotkeys" component={SettingsHotkeysPage} />
							<Route path="/cli" component={SettingsCliPage} />
							<Route path="/changelog" component={SettingsChangelogPage} />
							<Route path="/feedback" component={SettingsFeedbackPage} />
							<Route
								path="/experimental"
								component={SettingsExperimentalPage}
							/>
							<Route path="/license" component={SettingsLicensePage} />
							<Route
								path="/integrations"
								component={SettingsIntegrationsPage}
							/>
							<Route
								path="/integrations/s3-config"
								component={SettingsS3ConfigPage}
							/>
							<Route
								path="/integrations/google-drive-config"
								component={SettingsGoogleDriveConfigPage}
							/>
						</Route>
						<Route path="/onboarding" component={OnboardingPage} />
						<Route path="/upgrade" component={UpgradePage} />
						<Route path="/update" component={UpdatePage} />
					</Route>
					<Route
						path="/presentation-output"
						component={PresentationOutputPage}
						info={{ AUTO_SHOW_WINDOW: false }}
					/>
					<Route path="/camera" component={CameraPage} />
					<Route path="/capture-area" component={CaptureAreaPage} />
					<Route path="/debug" component={DebugPage} />
					<Route
						path="/editor"
						info={{ AUTO_SHOW_WINDOW: false }}
						component={EditorPage}
					/>
					<Route
						path="/in-progress-recording"
						component={InProgressRecordingPage}
					/>
					<Route path="/mode-select" component={ModeSelectPage} />
					<Route path="/notifications" component={NotificationsPage} />
					<Route path="/recordings-overlay" component={RecordingsOverlayPage} />
					<Route
						path="/screenshot-editor"
						info={{ AUTO_SHOW_WINDOW: false }}
						component={ScreenshotEditorPage}
					/>
					<Route
						path="/target-select-overlay"
						component={TargetSelectOverlayPage}
					/>
					<Route
						path="/window-capture-occluder"
						component={WindowCaptureOccluderPage}
					/>
					<Route
						path="/teleprompter"
						info={{ AUTO_SHOW_WINDOW: false }}
						component={TeleprompterPage}
					/>
				</Router>
			</CapErrorBoundary>
		</>
	);
}

// WebKit resolves the emoji fallback chain lazily on first glyph paint, which
// can jank the first list/text render containing emoji (e.g. recording
// titles). Drawing once to an offscreen canvas at idle warms the per-process
// font caches instead.
function prewarmFontCaches() {
	const warm = () => {
		try {
			const canvas = document.createElement("canvas");
			canvas.width = 32;
			canvas.height = 32;
			const ctx = canvas.getContext("2d");
			if (!ctx) return;
			ctx.font = "16px 'Geist Sans'";
			ctx.fillText("Ag", 0, 24);
			ctx.font = "16px system-ui";
			ctx.fillText("😀", 0, 24);
		} catch {}
	};

	if ("requestIdleCallback" in window) requestIdleCallback(warm);
	else setTimeout(warm, 250);
}

function createHiddenWindowQueryPause(currentWindow: WebviewWindow) {
	if (currentWindow.label !== "main") return;

	let focusGeneration = 0;

	const unlisteners = [
		currentWindow.listen("main-window-hidden", () => {
			focusManager.setFocused(false);
		}),
		currentWindow.onFocusChanged((event) => {
			focusGeneration += 1;
			if (event.payload) {
				focusManager.setFocused(undefined);
				return;
			}

			const generation = focusGeneration;
			void currentWindow.isVisible().then((visible) => {
				if (visible || generation !== focusGeneration) return;
				focusManager.setFocused(false);
			});
		}),
	];

	onCleanup(() => {
		for (const unlisten of unlisteners) void unlisten.then((fn) => fn());
	});
}

function createThemeListener(currentWindow: WebviewWindow) {
	onMount(() => {
		const dispose = installExpressiveMotion();
		const disposeLanguage = installLanguage();
		onCleanup(disposeLanguage);
		const disposeTheme = installDynamicTheme(currentWindow);
		onCleanup(dispose);
		onCleanup(disposeTheme);
	});
	const [appTheme, setAppTheme] = createSignal<AppTheme | null | undefined>();
	let disposed = false;
	let stopSettingsListening: (() => void) | undefined;
	let stopThemeListening: (() => void) | undefined;
	let themeRevision = 0;
	let themeQueue = Promise.resolve();

	createEffect(() => {
		update(appTheme());
	});

	onMount(() => {
		void generalSettingsStore
			.get()
			.then((settings) => {
				if (!disposed) setAppTheme(settings?.theme ?? "light");
			})
			.catch((error) =>
				console.error("Failed to load general settings:", error),
			);

		void generalSettingsStore
			.listen((settings) => {
				setAppTheme(settings?.theme ?? "light");
			})
			.then((unlisten) => {
				if (disposed) {
					unlisten();
					return;
				}
				stopSettingsListening = unlisten;
			})
			.catch((error) =>
				console.error("Failed to listen to general settings:", error),
			);

		void currentWindow
			.onThemeChanged(() => {
				if (appTheme() === "system") void refreshSystemTheme(themeRevision);
			})
			.then((unlisten) => {
				if (disposed) {
					unlisten();
					return;
				}
				stopThemeListening = unlisten;
			})
			.catch((error) =>
				console.error("Failed to listen to window theme changes:", error),
			);
	});

	onCleanup(() => {
		disposed = true;
		stopSettingsListening?.();
		stopThemeListening?.();
	});

	async function refreshSystemTheme(revision: number) {
		const theme = await currentWindow.theme();
		if (!disposed && revision === themeRevision && appTheme() === "system") {
			document.documentElement.classList.toggle("dark", theme === "dark");
		}
	}

	function update(theme: AppTheme | null | undefined) {
		if (location.pathname === "/camera" || theme == null) return;
		const revision = ++themeRevision;
		try {
			localStorage.setItem("cap-theme", theme);
		} catch {}
		themeQueue = themeQueue
			.then(async () => {
				if (disposed || revision !== themeRevision) return;
				await commands.setTheme(theme);
				if (disposed || revision !== themeRevision) return;
				if (theme === "system") await refreshSystemTheme(revision);
				else
					document.documentElement.classList.toggle("dark", theme === "dark");
			})
			.catch((error) => console.error("Failed to apply theme:", error));
	}
}
