import { Button } from "@cap/ui-solid";
import { invoke } from "@tauri-apps/api/core";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { createResource, createSignal, For, Show } from "solid-js";
import toast from "solid-toast";
import { t as localize } from "~/utils/i18n";
import { commands } from "~/utils/tauri";
import IconAlertTriangle from "~icons/lucide/alert-triangle";
import IconCheck from "~icons/lucide/check";
import IconCopy from "~icons/lucide/copy";
import IconRefreshCw from "~icons/lucide/refresh-cw";
import IconTerminal from "~icons/lucide/terminal";
import { Section, SectionCard, SettingsPageContent } from "./Setting";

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

const getCliInstallStatus = () =>
	invoke<CliInstallStatus>("get_cli_install_status");
const installCliShim = () => invoke<CliInstallStatus>("install_cli_shim");
const addCliToPath = () => invoke<CliInstallStatus>("add_cli_to_path");
const removeCliFromPath = () =>
	invoke<CliInstallStatus>("remove_cli_from_path");
const migrateLegacyCli = () => invoke<CliInstallStatus>("migrate_legacy_cli");
const uninstallCli = () => invoke<CliInstallStatus>("uninstall_cli");

function errorMessage(error: unknown, fallback: string) {
	if (error instanceof Error) return error.message;
	if (typeof error === "string") return error;
	return fallback;
}

export default function CliSettings() {
	const [status, { refetch, mutate }] = createResource(getCliInstallStatus);
	const [env, { refetch: refetchEnv }] = createResource(() =>
		commands.getAiEditEnvironment(),
	);
	const [busyAction, setBusyAction] = createSignal<string | null>(null);

	const runAction = async (
		actionKey: string,
		fn: () => Promise<CliInstallStatus>,
		successMessage: string,
		fallbackError: string,
	) => {
		if (busyAction()) return;
		setBusyAction(actionKey);
		try {
			mutate(await fn());
			toast.success(successMessage);
			await refetchEnv();
		} catch (error) {
			toast.error(errorMessage(error, fallbackError));
			await refetch();
		} finally {
			setBusyAction(null);
		}
	};

	const copyPathCommand = async (command: string) => {
		await writeText(command);
		toast.success(localize("已复制到剪贴板"));
	};

	const detectedAgents = () => {
		return (env()?.detectedAgents ?? []).filter((a) => a.installed);
	};

	return (
		<div class="cap-settings-page flex flex-col h-full custom-scroll">
			<SettingsPageContent>
				<Section
					title={localize("命令行工具")}
					description={localize(
						"在终端或外部 AI Agent 中通过 jiankuscreen 调用录制、剪辑、音效合成与导出能力。",
					)}
				>
					<SectionCard padded>
						<Show
							when={!status.error && status()}
							fallback={
								<Show
									when={status.error}
									fallback={
										<div class="h-24 rounded-lg bg-gray-3 animate-pulse" />
									}
								>
									<div class="flex flex-col gap-2">
										<p class="text-xs leading-relaxed text-red-11">
											{localize("无法读取命令行工具状态：")}{" "}
											{errorMessage(status.error, localize("未知错误"))}
										</p>
										<Button
											size="sm"
											variant="gray"
											class="self-start"
											onClick={() => refetch()}
										>
											{localize("重试")}
										</Button>
									</div>
								</Show>
							}
						>
							{(currentStatus) => (
								<div class="flex flex-col gap-4">
									<Show when={currentStatus().legacyShimPath}>
										{(legacyPath) => (
											<div class="flex flex-col gap-2.5 rounded-lg border border-amber-500/35 bg-amber-500/10 px-3.5 py-3">
												<div class="flex items-start gap-2.5">
													<IconAlertTriangle class="size-4 shrink-0 text-amber-500 mt-0.5" />
													<div class="min-w-0 flex-1">
														<p class="text-xs font-medium text-gray-12">
															{localize("检测到旧版 jianku 软链")}
														</p>
														<p class="mt-0.5 text-[11px] leading-relaxed text-gray-11">
															{localize(
																"已全面切换为 jiankuscreen，不再保留 jianku 别名。点击迁移将移除旧软链并建立 jiankuscreen 链接：",
															)}{" "}
															<code class="font-mono break-all text-gray-12">
																{legacyPath()}
															</code>
														</p>
													</div>
													<Button
														size="sm"
														variant="primary"
														disabled={busyAction() !== null}
														onClick={() =>
															void runAction(
																"migrate",
																migrateLegacyCli,
																localize(
																	"已迁移至 jiankuscreen 并移除旧版 jianku 软链",
																),
																localize("迁移旧版 CLI 失败"),
															)
														}
													>
														{busyAction() === "migrate"
															? localize("迁移中…")
															: localize("立即迁移")}
													</Button>
												</div>
											</div>
										)}
									</Show>

									<div class="flex items-start justify-between gap-4">
										<div class="flex flex-col gap-1 min-w-0">
											<div class="flex items-center gap-2">
												<IconTerminal class="size-4 text-gray-11" />
												<p class="text-[13px] font-medium text-gray-12">
													{currentStatus().installed
														? localize("jiankuscreen 已安装")
														: localize("jiankuscreen 未安装")}
												</p>
											</div>
											<p class="text-xs leading-snug text-gray-10">
												{localize(
													"在本地创建 jiankuscreen 命令链接，指向当前应用内置的 CLI 工具。",
												)}
											</p>
										</div>
										<div class="flex shrink-0 gap-2">
											<Show when={currentStatus().installed}>
												<Button
													size="sm"
													variant="gray"
													disabled={busyAction() !== null}
													onClick={() =>
														void runAction(
															"uninstall",
															uninstallCli,
															localize("jiankuscreen 命令行工具已移除"),
															localize("移除命令行工具失败"),
														)
													}
												>
													{busyAction() === "uninstall"
														? localize("移除中…")
														: localize("移除")}
												</Button>
											</Show>
											<Button
												size="sm"
												variant="dark"
												disabled={busyAction() !== null}
												onClick={() =>
													void runAction(
														"install",
														installCliShim,
														localize("jiankuscreen 命令行工具已安装"),
														localize("安装命令行工具失败"),
													)
												}
											>
												{busyAction() === "install"
													? currentStatus().installed
														? localize("修复中…")
														: localize("安装中…")
													: currentStatus().installed
														? localize("修复链接")
														: localize("安装 CLI")}
											</Button>
										</div>
									</div>

									<div class="grid gap-2 text-xs">
										<PathRow
											label={localize("命令路径")}
											value={currentStatus().shimPath}
										/>
									</div>

									<Show when={currentStatus().conflict}>
										{(conflict) => (
											<p class="rounded-lg border border-red-300/40 bg-red-500/10 px-3 py-2 text-xs leading-relaxed text-red-11">
												{conflict()}
											</p>
										)}
									</Show>

									<div class="flex flex-col gap-3 rounded-lg border border-gray-4 bg-gray-3 px-3.5 py-3">
										<div class="flex items-start justify-between gap-4">
											<div class="flex flex-col gap-1 min-w-0">
												<div class="flex items-center gap-2">
													<span class="text-xs font-medium text-gray-12">
														{localize("系统环境变量（PATH）")}
													</span>
													<span class="inline-flex items-center gap-1 rounded-full bg-gray-1 px-2 py-0.5 text-[10.5px] text-gray-11">
														<Show
															when={
																currentStatus().onPath ||
																currentStatus().pathConfigured
															}
														>
															<IconCheck class="size-3 text-emerald-500" />
														</Show>
														{currentStatus().onPath
															? localize("已在 PATH 中")
															: currentStatus().pathConfigured
																? localize("已写入配置")
																: localize("未添加到 PATH")}
													</span>
												</div>
												<p class="text-[11px] leading-relaxed text-gray-10">
													{currentStatus().onPath
														? localize(
																"已可直接在终端和外部 Agent 中输入 jiankuscreen 启用。",
															)
														: currentStatus().pathConfigured
															? localize(
																	"已写入系统环境变量配置；重启终端后即可直接输入 jiankuscreen，或立即执行下方命令。",
																)
															: localize(
																	"未添加到系统环境变量。添加后可在任意终端或外部 Agent 中直接输入 jiankuscreen 调用。",
																)}
												</p>
												<Show when={currentStatus().profilePath}>
													{(profile) => (
														<p class="text-[10.5px] text-gray-9 font-mono truncate">
															{localize("配置文件：")} {profile()}
														</p>
													)}
												</Show>
											</div>
											<div class="flex shrink-0 gap-2">
												<Show
													when={currentStatus().pathConfigured}
													fallback={
														<Button
															size="sm"
															variant="primary"
															disabled={busyAction() !== null}
															onClick={() =>
																void runAction(
																	"add-path",
																	addCliToPath,
																	localize(
																		"已将 jiankuscreen 添加到系统环境变量，重启终端生效",
																	),
																	localize("添加到环境变量失败"),
																)
															}
														>
															{busyAction() === "add-path"
																? localize("添加中…")
																: localize("添加到环境变量")}
														</Button>
													}
												>
													<Button
														size="sm"
														variant="gray"
														disabled={busyAction() !== null}
														onClick={() =>
															void runAction(
																"remove-path",
																removeCliFromPath,
																localize(
																	"已从系统环境变量配置移除 jiankuscreen",
																),
																localize("从环境变量移除失败"),
															)
														}
													>
														{busyAction() === "remove-path"
															? localize("移除中…")
															: localize("从环境变量移除")}
													</Button>
												</Show>
											</div>
										</div>

										<div class="flex items-center gap-2">
											<code class="flex-1 min-w-0 truncate rounded-md bg-gray-1 px-2.5 py-1.5 font-mono text-[11px] text-gray-12">
												{currentStatus().shellCommand}
											</code>
											<Button
												size="sm"
												variant="gray"
												onClick={() =>
													void copyPathCommand(currentStatus().shellCommand)
												}
											>
												<IconCopy class="size-3.5" />
												{localize("复制")}
											</Button>
										</div>
									</div>
								</div>
							)}
						</Show>
					</SectionCard>
				</Section>

				<Section
					title={localize("外部 AI Agent 联动")}
					description={localize(
						"自动检测本机已安装的 Agent CLI，可在编辑器「AI 剪辑」中直接调用。",
					)}
				>
					<SectionCard padded>
						<div class="flex items-center justify-between gap-3 mb-3">
							<p class="text-xs text-gray-11">
								{detectedAgents().length > 0
									? localize("已检测到 {count} 个可用 Agent CLI", {
											count: detectedAgents().length,
										})
									: localize("暂未检测到常见 Agent CLI，仍可使用 API 模式")}
							</p>
							<Button
								size="sm"
								variant="gray"
								onClick={() => void refetchEnv()}
							>
								<IconRefreshCw class="size-3.5" />
								{localize("重新检测")}
							</Button>
						</div>
						<Show when={detectedAgents().length > 0}>
							<div class="grid gap-1.5">
								<For each={detectedAgents()}>
									{(agent) => (
										<div class="flex items-center justify-between gap-3 rounded-md bg-gray-3 px-2.5 py-1.5 text-xs">
											<span class="font-medium text-gray-12 shrink-0">
												{agent.name}
											</span>
											<code class="font-mono text-[11px] text-gray-10 truncate">
												{agent.path}
											</code>
										</div>
									)}
								</For>
							</div>
						</Show>
					</SectionCard>
				</Section>
			</SettingsPageContent>
		</div>
	);
}

function PathRow(props: { label: string; value: string }) {
	return (
		<div class="flex items-center gap-3 min-w-0">
			<span class="w-16 shrink-0 text-gray-10">{props.label}</span>
			<code class="min-w-0 truncate rounded-md bg-gray-3 px-2 py-1 font-mono text-[11px] text-gray-12">
				{props.value}
			</code>
		</div>
	);
}
