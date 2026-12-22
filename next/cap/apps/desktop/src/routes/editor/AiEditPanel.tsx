import { Button } from "@cap/ui-solid";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { type as ostype } from "@tauri-apps/plugin-os";
import { cx } from "cva";
import {
	batch,
	createEffect,
	createMemo,
	createResource,
	createSignal,
	For,
	Show,
} from "solid-js";
import { reconcile } from "solid-js/store";
import toast from "solid-toast";
import { MotionGroup, MotionSwitch } from "~/components/InterfaceMotion";
import { generalSettingsStore } from "~/store";
import { t as localize } from "~/utils/i18n";
import {
	type AiEditBookmarkHint,
	type AiEditSettings,
	commands,
	type DetectedAgentCli,
	type ProjectConfiguration,
} from "~/utils/tauri";
import IconCheck from "~icons/lucide/check";
import IconChevronDown from "~icons/lucide/chevron-down";
import IconCopy from "~icons/lucide/copy";
import IconEye from "~icons/lucide/eye";
import IconEyeOff from "~icons/lucide/eye-off";
import IconRefreshCw from "~icons/lucide/refresh-cw";
import IconSend from "~icons/lucide/send";
import IconSettings2 from "~icons/lucide/settings-2";
import IconSparkles from "~icons/lucide/sparkles";
import IconSquare from "~icons/lucide/square";
import IconTerminal from "~icons/lucide/terminal";
import IconUndo2 from "~icons/lucide/undo-2";
import { normalizeProject, useEditorContext } from "./context";
import { EditorButton, Field, Input } from "./ui";

type AiEditMode = "api" | "cli";

type ResolvedAiEditSettings = {
	mode: AiEditMode;
	apiEndpoint: string;
	apiKey: string;
	apiModel: string;
	cliAgent: string;
	customCliPath: string;
	customCliArgs: string;
};

type AiEditLogEntry = {
	id: number;
	timestamp: string;
	sourceLabel: string;
	instruction: string;
	summary: string;
	actions: string[];
	changed: boolean;
};

const DEFAULT_AI_EDIT: ResolvedAiEditSettings = {
	mode: "api",
	apiEndpoint: "https://api.deepseek.com/v1/chat/completions",
	apiKey: "",
	apiModel: "deepseek-chat",
	cliAgent: "codex",
	customCliPath: "",
	customCliArgs: "-p {prompt}",
};

const API_PRESETS: ReadonlyArray<{
	label: string;
	endpoint: string;
	model: string;
}> = [
	{
		label: "DeepSeek",
		endpoint: "https://api.deepseek.com/v1/chat/completions",
		model: "deepseek-chat",
	},
	{
		label: "通义千问",
		endpoint:
			"https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions",
		model: "qwen-plus",
	},
	{
		label: "豆包 Ark",
		endpoint: "https://ark.cn-beijing.volces.com/api/v3/chat/completions",
		model: "doubao-1-5-pro-32k-250115",
	},
	{
		label: "OpenAI",
		endpoint: "https://api.openai.com/v1/chat/completions",
		model: "gpt-4o-mini",
	},
	{
		label: "Ollama 本地",
		endpoint: "http://127.0.0.1:11434/v1/chat/completions",
		model: "qwen2.5:14b",
	},
];

const QUICK_PROMPTS: ReadonlyArray<{ label: string; prompt: string }> = [
	{
		label: "聚焦书签运镜",
		prompt: "在所有录制书签处添加 1.85 倍平滑自动缩放，聚焦讲解重点。",
	},
	{
		label: "精简静默停顿",
		prompt: "依据现有字幕，自动裁掉超过 1.2 秒的长停顿，保留自然气口。",
	},
	{
		label: "流体彗星光标",
		prompt: "将光标切换为流体圆角箭头并开启彗星流光拖尾与点击回弹。",
	},
	{
		label: "柔雾液态键帽",
		prompt: "开启键盘操作显示，使用柔雾液态玻璃预设与 Q弹果冻曲线。",
	},
	{
		label: "1.25x 轻快节奏",
		prompt: "将全部片段调速为 1.25x，并开启人声增强和自动响度平衡。",
	},
	{
		label: "片段交叉淡化",
		prompt: "为全部片段衔接处添加 0.4 秒的交叉淡化转场。",
	},
	{
		label: "暗房电影构图",
		prompt:
			"将背景改为深石墨渐变（#16181D 到 #262B35），设置留白 12、圆角 16、阴影 55。",
	},
];

function nowClock() {
	const d = new Date();
	return `${d.getHours().toString().padStart(2, "0")}:${d.getMinutes().toString().padStart(2, "0")}`;
}

export function AiEditPanel() {
	const {
		editorInstance,
		setProject,
		setEditorState,
		flushProjectConfig,
		projectHistory,
		recordingBookmarks,
	} = useEditorContext();

	const generalSettings = generalSettingsStore.createQuery();
	const [draft, setDraft] = createSignal<ResolvedAiEditSettings>({
		...DEFAULT_AI_EDIT,
	});
	const [hydrated, setHydrated] = createSignal(false);
	const [showApiConfig, setShowApiConfig] = createSignal(false);
	const [showAllAgents, setShowAllAgents] = createSignal(false);
	const [showKey, setShowKey] = createSignal(false);
	const [instruction, setInstruction] = createSignal("");
	const [running, setRunning] = createSignal(false);
	const [installingCli, setInstallingCli] = createSignal(false);
	const [reloadingDisk, setReloadingDisk] = createSignal(false);
	const [history, setHistory] = createSignal<AiEditLogEntry[]>([]);

	const [env, { refetch: refetchEnv }] = createResource(() =>
		commands.getAiEditEnvironment(),
	);

	createEffect(() => {
		const stored = generalSettings.data?.aiEdit;
		if (!stored || hydrated()) return;
		const merged: ResolvedAiEditSettings = {
			mode: stored.mode === "cli" ? "cli" : "api",
			apiEndpoint: stored.apiEndpoint || DEFAULT_AI_EDIT.apiEndpoint,
			apiKey: stored.apiKey ?? "",
			apiModel: stored.apiModel || DEFAULT_AI_EDIT.apiModel,
			cliAgent: stored.cliAgent || "codex",
			customCliPath: stored.customCliPath ?? "",
			customCliArgs: stored.customCliArgs || DEFAULT_AI_EDIT.customCliArgs,
		};
		setDraft(merged);
		setShowApiConfig(
			merged.mode === "api" &&
				!merged.apiKey.trim() &&
				!merged.apiEndpoint.includes("127.0.0.1") &&
				!merged.apiEndpoint.includes("localhost"),
		);
		setHydrated(true);
	});

	createEffect(() => {
		const agents = env()?.detectedAgents;
		if (!agents || draft().cliAgent === "custom") return;
		const current = agents.find((a) => a.id === draft().cliAgent);
		if (!current?.installed) {
			const firstInstalled = agents.find((a) => a.installed);
			if (firstInstalled && !running()) {
				updateSettings({ cliAgent: firstInstalled.id });
			}
		}
	});

	const updateSettings = (patch: Partial<ResolvedAiEditSettings>) => {
		const next: ResolvedAiEditSettings = { ...draft(), ...patch };
		setDraft(next);
		const payload: AiEditSettings = next;
		void generalSettingsStore.set({ aiEdit: payload }).catch((error) => {
			console.error("Failed to save AI edit settings:", error);
		});
	};

	const mode = createMemo<AiEditMode>(() =>
		draft().mode === "cli" ? "cli" : "api",
	);

	const installedAgents = createMemo<DetectedAgentCli[]>(() =>
		(env()?.detectedAgents ?? []).filter((a) => a.installed),
	);

	const missingAgents = createMemo<DetectedAgentCli[]>(() =>
		(env()?.detectedAgents ?? []).filter((a) => !a.installed),
	);

	const selectedAgentMeta = createMemo<DetectedAgentCli | undefined>(() =>
		(env()?.detectedAgents ?? []).find((a) => a.id === draft().cliAgent),
	);

	const applyUpdatedConfig = (next: ProjectConfiguration) => {
		const normalized = normalizeProject(next);
		batch(() => {
			setProject(reconcile(normalized));
			if (normalized.keyboard?.settings?.enabled) {
				setEditorState("timeline", "tracks", "keyboard", true);
			}
			if (normalized.captions?.settings?.enabled) {
				setEditorState("timeline", "tracks", "caption", true);
			}
			if ((normalized.timeline?.camera3dSegments?.length ?? 0) > 0) {
				setEditorState("timeline", "tracks", "3d", true);
			}
			if ((normalized.timeline?.textSegments?.length ?? 0) > 0) {
				setEditorState("timeline", "tracks", "text", (n) => Math.max(n, 1));
			}
		});
	};

	const collectBookmarks = (): AiEditBookmarkHint[] => {
		const items = recordingBookmarks?.items() ?? [];
		const hints: AiEditBookmarkHint[] = [];
		for (const item of items) {
			const firstPos = item.positions[0];
			if (typeof firstPos === "number" && Number.isFinite(firstPos)) {
				hints.push({
					label: item.bookmark.label || localize("重点标记"),
					time: firstPos,
				});
			}
		}
		return hints;
	};

	const isLocalOllama = () =>
		draft().apiEndpoint.includes("127.0.0.1") ||
		draft().apiEndpoint.includes("localhost");

	const canRunApi = () =>
		draft().apiEndpoint.trim().length > 0 &&
		draft().apiModel.trim().length > 0 &&
		(draft().apiKey.trim().length > 0 || isLocalOllama());

	const activeCliAgentAvailable = () => {
		if (draft().cliAgent === "custom") {
			return draft().customCliPath.trim().length > 0;
		}
		return Boolean(selectedAgentMeta()?.installed);
	};

	const activeAgentLabel = () => {
		if (draft().cliAgent === "custom") return localize("自定义 CLI");
		return selectedAgentMeta()?.name ?? draft().cliAgent;
	};

	const runInstruction = async (overrideText?: string) => {
		const text = (overrideText ?? instruction()).trim();
		if (!text) {
			toast.error(localize("请先输入剪辑指令"));
			return;
		}
		if (running()) return;

		if (mode() === "api" && !canRunApi()) {
			setShowApiConfig(true);
			toast.error(localize("请先填写大模型 API Key 或切换本地 Ollama"));
			return;
		}
		if (mode() === "cli" && !activeCliAgentAvailable()) {
			toast.error(
				localize(
					"未检测到本地 {agent} 命令，可切换其他 Agent 或改用 API 模式",
					{
						agent: activeAgentLabel(),
					},
				),
			);
			return;
		}

		setRunning(true);
		try {
			await flushProjectConfig();
			const result =
				mode() === "api"
					? await commands.runAiEditWithApi(editorInstance.path, text, {
							endpoint: draft().apiEndpoint.trim(),
							apiKey: draft().apiKey.trim(),
							model: draft().apiModel.trim(),
							bookmarks: collectBookmarks(),
						})
					: await commands.runAiEditWithCliAgent(editorInstance.path, text, {
							agent: draft().cliAgent,
							customCliPath:
								draft().cliAgent === "custom"
									? draft().customCliPath.trim()
									: null,
							customCliArgs:
								draft().cliAgent === "custom"
									? draft().customCliArgs.trim()
									: null,
						});

			if (result.changed) {
				applyUpdatedConfig(result.updatedConfig);
				toast.success(result.summary);
			} else {
				toast(result.summary);
			}

			setHistory((prev) => [
				{
					id: Date.now(),
					timestamp: nowClock(),
					sourceLabel:
						mode() === "api" ? draft().apiModel : `${activeAgentLabel()} CLI`,
					instruction: text,
					summary: result.summary,
					actions: result.appliedActions,
					changed: result.changed,
				},
				...prev.slice(0, 7),
			]);
			if (!overrideText) setInstruction("");
		} catch (error) {
			const msg = error instanceof Error ? error.message : String(error);
			toast.error(msg);
		} finally {
			setRunning(false);
		}
	};

	const handleCancelRun = async () => {
		await commands.cancelAiEdit().catch(() => false);
	};

	const handleInstallCli = async () => {
		if (installingCli()) return;
		setInstallingCli(true);
		try {
			await commands.installCliShim();
			await refetchEnv();
			toast.success(localize("jiankuscreen CLI 命令已安装"));
		} catch (error) {
			const msg = error instanceof Error ? error.message : String(error);
			toast.error(msg);
		} finally {
			setInstallingCli(false);
		}
	};

	const copyCliAgentPrompt = async () => {
		await flushProjectConfig();
		const e = env();
		const cliCmd = e?.cliInstalled
			? "jiankuscreen"
			: e?.cliTargetPath
				? `"${e.cliTargetPath}"`
				: "jiankuscreen";
		const projectPath = editorInstance.path;
		const userGoal =
			instruction().trim() ||
			localize("请帮我优化这个录屏工程的节奏、缩放运镜与画面质感。");
		const prompt = [
			`请协助我编辑简库镜传 Next 工程：${projectPath}`,
			`1. 查看工程：${cliCmd} project inspect "${projectPath}" --json`,
			`2. 查看可用动作：${cliCmd} edit schema --json`,
			`3. 增量修改：${cliCmd} edit apply "${projectPath}" --actions-json '{"summary":"...","actions":[...]}' --json`,
			`4. 自动音效（可选）：${cliCmd} sfx generate "${projectPath}" --preset narration --json`,
			`5. 校验工程：${cliCmd} project validate "${projectPath}" --json`,
			`剪辑目标：${userGoal}`,
		].join("\n");
		await writeText(prompt);
		toast.success(localize("已复制 Agent 协作指令，粘贴到终端即可联动剪辑"));
	};

	const reloadFromDisk = async () => {
		if (reloadingDisk()) return;
		setReloadingDisk(true);
		try {
			const diskConfig = await commands.loadProjectConfigFromDisk(
				editorInstance.path,
			);
			applyUpdatedConfig(diskConfig);
			setHistory((prev) => [
				{
					id: Date.now(),
					timestamp: nowClock(),
					sourceLabel: "CLI 热加载",
					instruction: localize("同步外部 CLI 写入的工程配置"),
					summary: localize(
						"已从磁盘加载最新工程配置（支持 {shortcut} 撤销）",
						{
							shortcut: ostype() === "macos" ? "⌘Z" : "Ctrl+Z",
						},
					),
					actions: [localize("同步 project-config.json 到实时预览")],
					changed: true,
				},
				...prev.slice(0, 7),
			]);
			toast.success(
				localize("已加载外部 CLI 修改，支持 {shortcut} 一步撤销", {
					shortcut: ostype() === "macos" ? "⌘Z" : "Ctrl+Z",
				}),
			);
		} catch (error) {
			const msg = error instanceof Error ? error.message : String(error);
			toast.error(msg);
		} finally {
			setReloadingDisk(false);
		}
	};

	const handleUndoLast = () => {
		if (!projectHistory?.canUndo()) {
			toast(localize("当前没有可撤销的步骤"));
			return;
		}
		projectHistory.undo();
		toast.success(localize("已撤销上一步修改"));
	};

	return (
		<div
			class="flex flex-col gap-3"
			onKeyDown={(event) => {
				if (event.key !== "Escape") event.stopPropagation();
			}}
		>
			<MotionGroup class="jk-ed-seg w-full" label={localize("AI 剪辑引擎")}>
				<button
					type="button"
					aria-pressed={mode() === "api"}
					class="jk-ed-seg-item flex-1 gap-1.5 outline-hidden"
					onClick={() => updateSettings({ mode: "api" })}
				>
					<IconSparkles class="size-3.5 shrink-0" />
					<span>{localize("大模型 API")}</span>
				</button>
				<button
					type="button"
					aria-pressed={mode() === "cli"}
					class="jk-ed-seg-item flex-1 gap-1.5 outline-hidden"
					onClick={() => updateSettings({ mode: "cli" })}
				>
					<IconTerminal class="size-3.5 shrink-0" />
					<span>{localize("Agent CLI")}</span>
				</button>
			</MotionGroup>

			<MotionSwitch
				value={mode()}
				kind="subpage"
				order={["api", "cli"] as const}
			>
				{(activeMode) => (
					<Show
						when={activeMode() === "cli"}
						fallback={
							<div class="jk-ed-card flex flex-col gap-2.5 p-3">
								<div class="flex items-center justify-between gap-2">
									<div class="min-w-0">
										<div class="truncate text-xs font-medium text-ed-text-1">
											{draft().apiModel || localize("未配置模型")}
										</div>
										<div class="truncate text-[11px] text-ed-text-3">
											{canRunApi()
												? localize("已就绪 · 每次修改均支持一步撤销")
												: localize("填入 API Key 或切换 Ollama 即可启用")}
										</div>
									</div>
									<EditorButton
										size="sm"
										leftIcon={<IconSettings2 />}
										onClick={() => setShowApiConfig((v) => !v)}
									>
										{showApiConfig() ? localize("收起") : localize("配置")}
									</EditorButton>
								</div>

								<Show when={showApiConfig()}>
									<div class="flex flex-col gap-2.5 border-t border-ed-line pt-2.5">
										<div class="flex flex-wrap gap-1.5">
											<For each={API_PRESETS}>
												{(preset) => (
													<button
														type="button"
														aria-pressed={
															draft().apiEndpoint === preset.endpoint &&
															draft().apiModel === preset.model
														}
														class="jk-ed-tile h-6 px-2 text-[11px]"
														onClick={() =>
															updateSettings({
																apiEndpoint: preset.endpoint,
																apiModel: preset.model,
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
													type={showKey() ? "text" : "password"}
													value={draft().apiKey}
													placeholder={
														isLocalOllama()
															? localize("本地 Ollama 可留空")
															: "sk-..."
													}
													onInput={(e) =>
														updateSettings({ apiKey: e.currentTarget.value })
													}
												/>
												<EditorButton
													size="md"
													tooltipText={
														showKey()
															? localize("隐藏密钥")
															: localize("显示密钥")
													}
													leftIcon={showKey() ? <IconEyeOff /> : <IconEye />}
													onClick={() => setShowKey((v) => !v)}
												/>
											</div>
										</Field>

										<Field name={localize("模型名称")}>
											<Input
												type="text"
												value={draft().apiModel}
												placeholder="deepseek-chat"
												onInput={(e) =>
													updateSettings({ apiModel: e.currentTarget.value })
												}
											/>
										</Field>

										<Field name={localize("接口地址")}>
											<Input
												type="text"
												value={draft().apiEndpoint}
												placeholder={DEFAULT_AI_EDIT.apiEndpoint}
												onInput={(e) =>
													updateSettings({
														apiEndpoint: e.currentTarget.value,
													})
												}
											/>
										</Field>
									</div>
								</Show>
							</div>
						}
					>
						<div class="jk-ed-card flex flex-col gap-2.5 p-3">
							<div class="flex items-center justify-between gap-2">
								<div class="min-w-0">
									<div class="flex items-center gap-1.5 text-xs font-medium text-ed-text-1">
										<span>jiankuscreen CLI</span>
										<span
											class={cx(
												"rounded-full px-1.5 py-0.5 text-[10px]",
												env()?.cliInstalled
													? "bg-ed-accent/15 text-ed-accent"
													: "bg-ed-ctl text-ed-text-3",
											)}
										>
											{env()?.cliInstalled
												? localize("已安装")
												: localize("内置可用")}
										</span>
									</div>
									<p class="mt-0.5 text-[11px] leading-snug text-ed-text-3">
										{localize("已自动检测 {count} 个本机 Agent CLI", {
											count: installedAgents().length,
										})}
									</p>
								</div>
								<div class="flex items-center gap-1">
									<EditorButton
										size="sm"
										tooltipText={localize("重新检测本机 Agent")}
										leftIcon={<IconRefreshCw />}
										onClick={() => void refetchEnv()}
									/>
									<Show when={!env()?.cliInstalled}>
										<EditorButton
											size="sm"
											disabled={installingCli()}
											onClick={() => void handleInstallCli()}
										>
											{installingCli()
												? localize("安装中…")
												: localize("安装 CLI")}
										</EditorButton>
									</Show>
								</div>
							</div>

							<div class="flex flex-col gap-1.5">
								<div class="flex flex-wrap gap-1.5">
									<For each={installedAgents()}>
										{(agent) => (
											<button
												type="button"
												aria-pressed={draft().cliAgent === agent.id}
												class="jk-ed-tile flex items-center gap-1 h-7 px-2 text-[11px]"
												onClick={() => updateSettings({ cliAgent: agent.id })}
											>
												<IconCheck class="size-3 text-emerald-500 shrink-0" />
												<span>{agent.name}</span>
											</button>
										)}
									</For>
									<button
										type="button"
										aria-pressed={draft().cliAgent === "custom"}
										class="jk-ed-tile flex items-center gap-1 h-7 px-2 text-[11px]"
										onClick={() => updateSettings({ cliAgent: "custom" })}
									>
										<IconTerminal class="size-3 shrink-0" />
										<span>{localize("自定义 CLI")}</span>
									</button>
								</div>

								<Show when={draft().cliAgent === "custom"}>
									<div class="flex flex-col gap-2 rounded-lg border border-ed-line bg-ed-card-2 p-2.5">
										<Field name={localize("可执行文件 / 命令名")}>
											<Input
												type="text"
												value={draft().customCliPath}
												placeholder="my-agent"
												onInput={(e) =>
													updateSettings({
														customCliPath: e.currentTarget.value,
													})
												}
											/>
										</Field>
										<Field name={localize("参数模板（含 {prompt}）")}>
											<Input
												type="text"
												value={draft().customCliArgs}
												placeholder="-p {prompt}"
												onInput={(e) =>
													updateSettings({
														customCliArgs: e.currentTarget.value,
													})
												}
											/>
										</Field>
									</div>
								</Show>

								<Show when={missingAgents().length > 0}>
									<button
										type="button"
										class="flex items-center justify-between text-[10.5px] text-ed-text-3 hover:text-ed-text-1 transition-colors py-0.5"
										onClick={() => setShowAllAgents((v) => !v)}
									>
										<span>
											{localize("查看全部支持列表（{count} 款未安装）", {
												count: missingAgents().length,
											})}
										</span>
										<IconChevronDown
											class={cx(
												"size-3 transition-transform",
												showAllAgents() && "rotate-180",
											)}
										/>
									</button>
									<Show when={showAllAgents()}>
										<div class="grid gap-1 max-h-36 overflow-y-auto custom-scroll pr-0.5">
											<For each={missingAgents()}>
												{(agent) => (
													<div class="flex items-center justify-between gap-2 rounded-md bg-ed-ctl/60 px-2 py-1 text-[10.5px]">
														<span class="text-ed-text-2 truncate">
															{agent.name}
														</span>
														<code class="font-mono text-[10px] text-ed-text-3 truncate max-w-[140px]">
															{agent.binary}
														</code>
													</div>
												)}
											</For>
										</div>
									</Show>
								</Show>
							</div>

							<div class="grid grid-cols-2 gap-1.5 border-t border-ed-line pt-2.5">
								<button
									type="button"
									class="jk-ed-tile flex items-center justify-center gap-1.5 px-2 py-1.5 text-[11px]"
									onClick={() => void copyCliAgentPrompt()}
								>
									<IconCopy class="size-3 shrink-0" />
									<span class="truncate">{localize("复制协作指令")}</span>
								</button>
								<button
									type="button"
									disabled={reloadingDisk()}
									class="jk-ed-tile flex items-center justify-center gap-1.5 px-2 py-1.5 text-[11px]"
									onClick={() => void reloadFromDisk()}
								>
									<IconRefreshCw
										class={cx(
											"size-3 shrink-0",
											reloadingDisk() && "animate-spin",
										)}
									/>
									<span class="truncate">{localize("加载磁盘修改")}</span>
								</button>
							</div>
						</div>
					</Show>
				)}
			</MotionSwitch>

			<div class="jk-ed-card flex flex-col gap-2.5 p-3">
				<div class="flex flex-wrap gap-1.5">
					<For each={QUICK_PROMPTS}>
						{(item) => (
							<button
								type="button"
								disabled={running()}
								class="jk-ed-tile h-6 px-2 text-[11px]"
								onClick={() => setInstruction(localize(item.prompt))}
							>
								{localize(item.label)}
							</button>
						)}
					</For>
				</div>

				<textarea
					rows={3}
					value={instruction()}
					disabled={running()}
					placeholder={localize(
						"输入自然语言剪辑需求，例如：裁掉前 3 秒、在第 8 秒加 2x 缩放、切到流体彗星光标…（{shortcut} 执行）",
						{
							shortcut: ostype() === "macos" ? "⌘ + Enter" : "Ctrl + Enter",
						},
					)}
					class="w-full resize-none rounded-lg border border-ed-line bg-ed-ctl px-2.5 py-2 text-xs leading-relaxed text-ed-text-1 placeholder:text-ed-text-3 outline-hidden transition-colors focus:border-ed-accent"
					onInput={(e) => setInstruction(e.currentTarget.value)}
					onKeyDown={(e) => {
						if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
							e.preventDefault();
							void runInstruction();
						}
					}}
				/>

				<div class="flex items-center gap-2">
					<Button
						class="flex flex-1 items-center justify-center gap-1.5 h-8 text-xs"
						disabled={running() || !instruction().trim()}
						onClick={() => void runInstruction()}
					>
						<IconSend class="size-3.5" />
						<span>
							{running()
								? localize("AI 正在剪辑…")
								: mode() === "cli"
									? localize("通过 {agent} 执行", {
											agent: activeAgentLabel(),
										})
									: localize("应用 AI 剪辑")}
						</span>
					</Button>
					<Show when={running() && mode() === "cli"}>
						<EditorButton
							size="md"
							tooltipText={localize("中止执行")}
							leftIcon={<IconSquare />}
							onClick={() => void handleCancelRun()}
						/>
					</Show>
					<Show when={!running() && projectHistory?.canUndo()}>
						<EditorButton
							size="md"
							tooltipText={localize("撤销上一步修改 ({shortcut})", {
								shortcut: ostype() === "macos" ? "⌘Z" : "Ctrl+Z",
							})}
							leftIcon={<IconUndo2 />}
							onClick={handleUndoLast}
						/>
					</Show>
				</div>
			</div>

			<Show when={history().length > 0}>
				<div class="flex flex-col gap-2">
					<div class="flex items-center justify-between px-0.5">
						<span class="text-[11px] font-medium text-ed-text-2">
							{localize("本次 AI 剪辑记录")}
						</span>
						<Show when={projectHistory?.canUndo()}>
							<button
								type="button"
								class="flex items-center gap-1 text-[11px] text-ed-accent hover:underline"
								onClick={handleUndoLast}
							>
								<IconUndo2 class="size-3" />
								<span>{localize("一步撤销")}</span>
							</button>
						</Show>
					</div>
					<For each={history()}>
						{(entry) => (
							<div class="jk-ed-card flex flex-col gap-1.5 p-2.5">
								<div class="flex items-center justify-between gap-2 text-[10.5px] text-ed-text-3">
									<span class="rounded bg-ed-ctl px-1.5 py-0.5 font-medium text-ed-text-2">
										{entry.sourceLabel}
									</span>
									<span class="font-mono tabular-nums">{entry.timestamp}</span>
								</div>
								<p class="text-[11px] text-ed-text-2 line-clamp-2">
									{entry.instruction}
								</p>
								<p class="text-xs font-medium text-ed-text-1">
									{entry.summary}
								</p>
								<Show when={entry.actions.length > 0}>
									<ul class="flex flex-col gap-0.5 pl-3 text-[11px] text-ed-text-2 list-disc">
										<For each={entry.actions}>{(act) => <li>{act}</li>}</For>
									</ul>
								</Show>
							</div>
						)}
					</For>
				</div>
			</Show>
		</div>
	);
}
