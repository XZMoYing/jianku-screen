#[cfg(unix)]
use std::io::Read;
use std::{
    io::{BufRead, IsTerminal, Write, stdin, stdout},
    path::PathBuf,
};

use clap::{Args, CommandFactory};
use serde::Serialize;
use serde_json::json;

use crate::{
    OutputFormat, doctor, finish_json, recordings, resolve_format, session, targets, write_json,
};

const ANSI_RESET: &str = "\x1b[0m";
const ANSI_BOLD: &str = "\x1b[1m";
const ANSI_DIM: &str = "\x1b[2m";
const ANSI_ACCENT: &str = "\x1b[38;2;208;59;47m";
const ANSI_GRAPHITE: &str = "\x1b[38;2;118;124;134m";
const ANSI_WHITE: &str = "\x1b[38;2;242;241;236m";
const ANSI_MUTED: &str = "\x1b[38;2;130;134;142m";
const ANSI_OK: &str = "\x1b[38;2;64;168;112m";
const ANSI_WARN: &str = "\x1b[38;2;217;155;54m";
const ANSI_SEL_BG: &str = "\x1b[48;2;46;48;54m";

const TAB_TITLES: [&str; 6] = ["概览", "目标与会话", "录制库", "音效", "Agent", "命令"];

const SFX_PRESETS: [(&str, &str); 3] = [
    ("narration", "旁白讲解 · 柔和点击与轻微转场"),
    ("demo", "产品演示 · 清晰点击/打字/聚焦提示"),
    ("minimal", "极简克制 · 仅保留关键点击音"),
];

#[derive(Args)]
pub struct TuiArgs {
    /// Run in non-interactive headless mode (no alternate screen or raw TTY)
    #[arg(long)]
    pub headless: bool,
    /// In headless mode, read newline-delimited ops/JSON commands from stdin and emit NDJSON responses
    #[arg(long)]
    pub stdio: bool,
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    pub format: OutputFormat,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionSummary {
    id: String,
    pid: u32,
    alive: bool,
    project_path: PathBuf,
    status: session::SessionStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HeadlessSnapshot {
    mode: &'static str,
    version: doctor::VersionInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    cli_install: Option<cap_cli_install::CliInstallStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cli_install_error: Option<String>,
    targets: targets::AllTargets,
    recordings: Vec<recordings::RecordingRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recordings_error: Option<String>,
    sessions: Vec<SessionSummary>,
    agents: Vec<cap_cli_install::agent_cli::DetectedAgentCli>,
    installed_agent_count: usize,
    available_commands: Vec<&'static str>,
}

fn collect_sessions() -> Vec<SessionSummary> {
    session::list_sessions()
        .unwrap_or_default()
        .into_iter()
        .map(|s| SessionSummary {
            alive: session::process_alive(s.pid),
            id: s.recording_id,
            pid: s.pid,
            project_path: s.path,
            status: s.status,
        })
        .collect()
}

fn collect_snapshot() -> HeadlessSnapshot {
    let (cli_install, cli_install_error) = match cap_cli_install::status() {
        Ok(status) => (Some(status), None),
        Err(err) => (None, Some(err)),
    };
    let (recording_rows, recordings_error) = match recordings::collect_rows_default() {
        Ok(rows) => (rows, None),
        Err(err) => (Vec::new(), Some(err)),
    };
    let agents = cap_cli_install::agent_cli::detect_all_agents();
    let installed_agent_count = agents.iter().filter(|a| a.installed).count();
    HeadlessSnapshot {
        mode: "headless",
        version: doctor::VersionInfo::collect(),
        cli_install,
        cli_install_error,
        targets: targets::all(),
        recordings: recording_rows,
        recordings_error,
        sessions: collect_sessions(),
        agents,
        installed_agent_count,
        available_commands: vec![
            "tui",
            "record",
            "targets",
            "recordings",
            "project",
            "edit",
            "sfx",
            "export",
            "agents",
            "doctor",
            "guide",
            "desktop",
            "mcp",
            "version",
        ],
    }
}

pub fn run(args: TuiArgs, global_json: bool, global_headless: bool) -> Result<(), String> {
    let format = resolve_format(global_json, args.format);
    let headless = global_headless || args.headless || env_headless();
    if headless {
        if args.stdio {
            return run_headless_stdio(&mut stdin().lock(), &mut stdout().lock());
        }
        return finish_json(format, emit_headless_snapshot(format));
    }
    if format == OutputFormat::Json {
        return finish_json(format, emit_headless_snapshot(OutputFormat::Json));
    }
    if !stdin().is_terminal() || !stdout().is_terminal() {
        return emit_headless_snapshot(OutputFormat::Text);
    }
    run_interactive()
}

pub fn env_headless() -> bool {
    std::env::var("JIANKU_HEADLESS").is_ok_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

pub fn emit_headless_snapshot(format: OutputFormat) -> Result<(), String> {
    let snapshot = collect_snapshot();
    match format {
        OutputFormat::Json => write_json(&snapshot),
        OutputFormat::Text => {
            println!("jiankuscreen {} (headless)", snapshot.version.version);
            if let Some(status) = &snapshot.cli_install {
                println!(
                    "cli shim: {} (installed: {}, on PATH: {})",
                    status.shim_path, status.installed, status.on_path
                );
                if let Some(legacy) = &status.legacy_shim_path {
                    println!("legacy jianku shim detected: {legacy}");
                }
            }
            println!(
                "targets: {} screens, {} windows, {} cameras, {} mics",
                snapshot.targets.screens.len(),
                snapshot.targets.windows.len(),
                snapshot.targets.cameras.len(),
                snapshot.targets.mics.len()
            );
            let alive_sessions = snapshot.sessions.iter().filter(|s| s.alive).count();
            println!(
                "sessions: {} total ({} active)",
                snapshot.sessions.len(),
                alive_sessions
            );
            println!("recordings: {}", snapshot.recordings.len());
            println!(
                "agents: {}/{} installed",
                snapshot.installed_agent_count,
                snapshot.agents.len()
            );
            println!("commands: {}", snapshot.available_commands.join(" "));
            println!(
                "tip: pass --json for structured output, or `jiankuscreen tui --headless --stdio` for interactive agent IPC."
            );
            Ok(())
        }
    }
}

fn handle_stdio_line(line: &str) -> (serde_json::Value, bool) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return (json!({ "ok": true, "op": "noop" }), false);
    }
    let (op, id) = if trimmed.starts_with('{') {
        match serde_json::from_str::<serde_json::Value>(trimmed) {
            Ok(val) => (
                val.get("op")
                    .or_else(|| val.get("command"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                val.get("id").and_then(|v| v.as_str()).map(str::to_owned),
            ),
            Err(err) => {
                return (
                    json!({ "ok": false, "error": format!("Invalid JSON command: {err}") }),
                    false,
                );
            }
        }
    } else {
        let mut parts = trimmed.split_whitespace();
        let op = parts.next().unwrap_or("").to_string();
        let id = parts.next().map(str::to_owned);
        (op, id)
    };

    match op.as_str() {
        "ping" => (
            json!({ "ok": true, "op": "ping", "mode": "headless" }),
            false,
        ),
        "status" | "snapshot" => (
            json!({ "ok": true, "op": "status", "data": collect_snapshot() }),
            false,
        ),
        "targets" => (
            json!({ "ok": true, "op": "targets", "data": targets::all() }),
            false,
        ),
        "recordings" => match recordings::collect_rows_default() {
            Ok(rows) => (
                json!({ "ok": true, "op": "recordings", "data": rows }),
                false,
            ),
            Err(err) => (
                json!({ "ok": false, "op": "recordings", "error": err }),
                false,
            ),
        },
        "agents" => {
            let list = cap_cli_install::agent_cli::detect_all_agents();
            (json!({ "ok": true, "op": "agents", "data": list }), false)
        }
        "sessions" => (
            json!({ "ok": true, "op": "sessions", "data": collect_sessions() }),
            false,
        ),
        "stop_session" => match id {
            Some(session_id) => match session::request_stop(&session_id) {
                Ok(()) => (
                    json!({ "ok": true, "op": "stop_session", "id": session_id }),
                    false,
                ),
                Err(err) => (
                    json!({ "ok": false, "op": "stop_session", "error": err }),
                    false,
                ),
            },
            None => (
                json!({ "ok": false, "op": "stop_session", "error": "Missing session id" }),
                false,
            ),
        },
        "commands" => {
            let cmd = crate::Cli::command();
            let names: Vec<String> = cmd
                .get_subcommands()
                .map(|s| s.get_name().to_string())
                .collect();
            (
                json!({ "ok": true, "op": "commands", "data": names }),
                false,
            )
        }
        "quit" | "exit" => (json!({ "ok": true, "op": "quit" }), true),
        other => (
            json!({
                "ok": false,
                "error": format!("Unknown op '{other}'. Supported: ping, status, targets, recordings, agents, sessions, stop_session, commands, quit")
            }),
            false,
        ),
    }
}

fn run_headless_stdio(reader: &mut dyn BufRead, writer: &mut dyn Write) -> Result<(), String> {
    let ready = json!({
        "ok": true,
        "event": "ready",
        "mode": "headless-stdio",
        "ops": ["ping", "status", "targets", "recordings", "agents", "sessions", "stop_session", "commands", "quit"],
    });
    writeln!(
        writer,
        "{}",
        serde_json::to_string(&ready).map_err(|e| e.to_string())?
    )
    .map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.to_string())?;

    let mut line = String::new();
    loop {
        line.clear();
        let read = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        let (response, should_quit) = handle_stdio_line(&line);
        writeln!(
            writer,
            "{}",
            serde_json::to_string(&response).map_err(|e| e.to_string())?
        )
        .map_err(|e| e.to_string())?;
        writer.flush().map_err(|e| e.to_string())?;
        if should_quit {
            break;
        }
    }
    Ok(())
}

struct TuiState {
    tab: usize,
    selected: usize,
    snapshot: HeadlessSnapshot,
    status_message: String,
}

impl TuiState {
    fn new(snapshot: HeadlessSnapshot) -> Self {
        Self {
            tab: 0,
            selected: 0,
            snapshot,
            status_message: "方向键 / Tab / 1-6 切换 · r 刷新 · Enter 执行 · q 退出".into(),
        }
    }

    fn item_count(&self) -> usize {
        match self.tab {
            0 => 3,
            1 => self.snapshot.targets.screens.len() + self.snapshot.sessions.len(),
            2 => self.snapshot.recordings.len(),
            3 => SFX_PRESETS.len(),
            4 => self.snapshot.agents.len(),
            5 => 5,
            _ => 0,
        }
    }

    fn clamp_selected(&mut self) {
        let count = self.item_count();
        if count == 0 {
            self.selected = 0;
        } else if self.selected >= count {
            self.selected = count - 1;
        }
    }

    fn switch_tab(&mut self, next: usize) {
        self.tab = next % TAB_TITLES.len();
        self.selected = 0;
    }

    fn move_selection(&mut self, delta: isize) {
        let count = self.item_count();
        if count == 0 {
            self.selected = 0;
            return;
        }
        let next = self.selected as isize + delta;
        self.selected = next.clamp(0, count as isize - 1) as usize;
    }

    fn perform_action(&mut self) {
        match self.tab {
            0 => {
                if self.selected == 0 {
                    match cap_cli_install::install() {
                        Ok(status) => {
                            self.snapshot.cli_install = Some(status);
                            self.status_message = "已安装 jiankuscreen 命令到 PATH".into();
                        }
                        Err(err) => {
                            self.status_message = format!("安装 CLI 失败：{err}");
                        }
                    }
                } else if self.selected == 1 {
                    self.snapshot = collect_snapshot();
                    self.clamp_selected();
                    self.status_message = "已刷新本机状态".into();
                } else {
                    self.tab = 5;
                    self.selected = 0;
                }
            }
            1 => {
                let screens = self.snapshot.targets.screens.len();
                if self.selected >= screens {
                    let s_idx = self.selected - screens;
                    if let Some(sess) = self.snapshot.sessions.get(s_idx) {
                        if sess.alive {
                            match session::request_stop(&sess.id) {
                                Ok(()) => {
                                    self.status_message = format!("已发送停止信号：{}", sess.id);
                                }
                                Err(err) => {
                                    self.status_message = format!("停止失败：{err}");
                                }
                            }
                        } else {
                            self.status_message = format!("会话 {} 已结束", sess.id);
                        }
                    }
                } else if let Some(screen) = self.snapshot.targets.screens.get(self.selected) {
                    self.status_message = format!(
                        "录制命令：jiankuscreen record start --screen {} --detach --json",
                        screen.id
                    );
                }
            }
            2 => {
                if let Some(row) = self.snapshot.recordings.get(self.selected) {
                    let report = cap_project::RecordingMeta::load_for_project(&row.path)
                        .map_err(|e| e.to_string())
                        .and_then(|meta| {
                            meta.project_config().map_err(|e| e.to_string()).map(|_| ())
                        });
                    self.status_message = match report {
                        Ok(()) => format!("工程校验通过：{}", row.name),
                        Err(err) => format!("工程校验未通过：{err}"),
                    };
                }
            }
            3 => {
                if let Some((preset, _)) = SFX_PRESETS.get(self.selected) {
                    self.status_message = format!(
                        "生成命令：jiankuscreen sfx generate <project.jks> --preset {preset} --json"
                    );
                }
            }
            4 => {
                if let Some(agent) = self.snapshot.agents.get(self.selected) {
                    self.status_message = if agent.installed {
                        format!(
                            "{} 已就绪：{}",
                            agent.name,
                            agent.path.as_deref().unwrap_or("")
                        )
                    } else {
                        format!("{} 未安装 · {}", agent.name, agent.install_hint)
                    };
                }
            }
            _ => {
                self.status_message = "可在任意终端使用 --headless 或 --json 进行无头调用".into();
            }
        }
    }
}

fn render_frame(state: &TuiState, width: usize, height: usize, ansi: bool) -> String {
    let w = width.max(60).min(120);
    let inner = w.saturating_sub(2);
    let mut out = String::new();
    let paint = |out: &mut String, code: &str, text: &str| {
        if ansi {
            out.push_str(code);
            out.push_str(text);
            out.push_str(ANSI_RESET);
        } else {
            out.push_str(text);
        }
    };

    if ansi {
        out.push_str("\x1b[H\x1b[2J");
    }

    let bar = "─".repeat(inner);
    paint(&mut out, ANSI_GRAPHITE, &format!("┌{bar}┐\r\n"));
    paint(&mut out, ANSI_GRAPHITE, "│ ");
    paint(&mut out, ANSI_ACCENT, "●");
    paint(
        &mut out,
        ANSI_BOLD,
        &format!(
            " 简库镜传 Next CLI · TUI  v{}",
            state.snapshot.version.version
        ),
    );
    paint(&mut out, ANSI_MUTED, "   [交互控制台]\r\n");
    paint(&mut out, ANSI_GRAPHITE, &format!("├{bar}┤\r\n│ "));

    for (idx, title) in TAB_TITLES.iter().enumerate() {
        let label = format!(" {} {title} ", idx + 1);
        if idx == state.tab {
            paint(
                &mut out,
                &format!("{ANSI_ACCENT}{ANSI_BOLD}"),
                &format!("[{label}]"),
            );
        } else {
            paint(&mut out, ANSI_MUTED, &format!(" {label} "));
        }
        out.push(' ');
    }
    out.push_str("\r\n");
    paint(&mut out, ANSI_GRAPHITE, &format!("├{bar}┤\r\n"));

    let mut lines: Vec<(String, String, bool)> = Vec::new();
    match state.tab {
        0 => {
            let cli_line = match &state.snapshot.cli_install {
                Some(s) if s.installed && s.on_path => {
                    ("已安装且已加入 PATH".to_string(), ANSI_OK.to_string())
                }
                Some(s) if s.installed => (
                    format!("已安装但未加入 PATH ({})", s.shim_path),
                    ANSI_WARN.to_string(),
                ),
                Some(_) => (
                    "未安装 jiankuscreen 软链".to_string(),
                    ANSI_WARN.to_string(),
                ),
                None => (
                    state
                        .snapshot
                        .cli_install_error
                        .clone()
                        .unwrap_or_else(|| "无法读取 CLI 状态".into()),
                    ANSI_WARN.to_string(),
                ),
            };
            let active_sessions = state.snapshot.sessions.iter().filter(|s| s.alive).count();
            lines.push((
                format!("CLI 入口：{}", cli_line.0),
                cli_line.1,
                state.selected == 0,
            ));
            lines.push((
                format!(
                    "设备概况：{} 屏幕 · {} 窗口 · {} 摄像头 · {} 麦克风 · {} 活跃会话",
                    state.snapshot.targets.screens.len(),
                    state.snapshot.targets.windows.len(),
                    state.snapshot.targets.cameras.len(),
                    state.snapshot.targets.mics.len(),
                    active_sessions,
                ),
                ANSI_WHITE.to_string(),
                state.selected == 1,
            ));
            lines.push((
                format!(
                    "工程与 Agent：{} 个录制工程 · {}/{} 个本地 Agent CLI 已安装",
                    state.snapshot.recordings.len(),
                    state.snapshot.installed_agent_count,
                    state.snapshot.agents.len(),
                ),
                ANSI_WHITE.to_string(),
                state.selected == 2,
            ));
            if let Some(legacy) = state
                .snapshot
                .cli_install
                .as_ref()
                .and_then(|s| s.legacy_shim_path.as_deref())
            {
                lines.push((
                    format!("检测到旧 jianku 软链：{legacy}（运行 desktop migrate-legacy 迁移）"),
                    ANSI_WARN.to_string(),
                    false,
                ));
            }
            lines.push((String::new(), ANSI_MUTED.to_string(), false));
            lines.push((
                "Enter：第 1 项安装/修复 CLI · 第 2 项刷新 · 第 3 项查看无头命令".to_string(),
                ANSI_MUTED.to_string(),
                false,
            ));
        }
        1 => {
            if state.snapshot.targets.screens.is_empty() {
                lines.push(("未检测到可用屏幕".into(), ANSI_MUTED.into(), false));
            }
            for (idx, screen) in state.snapshot.targets.screens.iter().enumerate() {
                let primary = if screen.primary { "主屏" } else { "副屏" };
                lines.push((
                    format!(
                        "[屏幕] {} ({primary}, id={}, {}Hz)",
                        screen.name, screen.id, screen.fps
                    ),
                    ANSI_WHITE.into(),
                    idx == state.selected,
                ));
            }
            let base = state.snapshot.targets.screens.len();
            for (idx, sess) in state.snapshot.sessions.iter().enumerate() {
                let tag = if sess.alive { "录制中" } else { "已结束" };
                let color = if sess.alive { ANSI_ACCENT } else { ANSI_MUTED };
                lines.push((
                    format!("[会话 · {tag}] {} (pid={})", sess.id, sess.pid),
                    color.into(),
                    base + idx == state.selected,
                ));
            }
        }
        2 => {
            if state.snapshot.recordings.is_empty() {
                let msg = state
                    .snapshot
                    .recordings_error
                    .as_deref()
                    .unwrap_or("未发现录制工程（可在终端传入 --dir 指定目录）");
                lines.push((msg.into(), ANSI_MUTED.into(), false));
            } else {
                for (idx, row) in state.snapshot.recordings.iter().enumerate() {
                    lines.push((
                        format!(
                            "[{}] {} — {}",
                            row.recording_type,
                            row.name,
                            row.path.display()
                        ),
                        ANSI_WHITE.into(),
                        idx == state.selected,
                    ));
                }
            }
        }
        3 => {
            for (idx, (name, desc)) in SFX_PRESETS.iter().enumerate() {
                lines.push((
                    format!("{name:<12} {desc}"),
                    ANSI_WHITE.into(),
                    idx == state.selected,
                ));
            }
            lines.push((String::new(), ANSI_MUTED.into(), false));
            lines.push((
                "示例：jiankuscreen sfx generate <project.jks> --preset demo --json".into(),
                ANSI_MUTED.into(),
                false,
            ));
        }
        4 => {
            for (idx, agent) in state.snapshot.agents.iter().enumerate() {
                let (mark, color) = if agent.installed {
                    ("OK", ANSI_OK)
                } else {
                    ("--", ANSI_MUTED)
                };
                let detail = agent.path.as_deref().unwrap_or(&agent.install_hint);
                lines.push((
                    format!("[{mark}] {:<16} {detail}", agent.name),
                    color.into(),
                    idx == state.selected,
                ));
            }
        }
        _ => {
            let cheats = [
                "jiankuscreen --headless --json                      # 单次无头状态快照",
                "jiankuscreen tui --headless --stdio                 # Agent 交互式 NDJSON 通道",
                "jiankuscreen record start --screen <id> --detach    # 后台无头录屏",
                "jiankuscreen edit apply <path.jks> --actions-json   # 增量 AI 剪辑动作",
                "jiankuscreen guide --json                           # 完整机器可读能力清单",
            ];
            for (idx, line) in cheats.iter().enumerate() {
                lines.push(((*line).into(), ANSI_WHITE.into(), idx == state.selected));
            }
        }
    }

    let body_budget = height.saturating_sub(8).max(8);
    let scroll_start = if state.selected >= body_budget {
        state.selected + 1 - body_budget
    } else {
        0
    };
    let visible = lines.iter().skip(scroll_start).take(body_budget);
    let mut rendered = 0usize;
    for (text, color, is_selected) in visible {
        paint(&mut out, ANSI_GRAPHITE, "│ ");
        let prefix = if *is_selected { "▸ " } else { "  " };
        if *is_selected {
            paint(
                &mut out,
                &format!("{ANSI_SEL_BG}{ANSI_ACCENT}{ANSI_BOLD}"),
                prefix,
            );
            paint(&mut out, &format!("{ANSI_SEL_BG}{color}{ANSI_BOLD}"), text);
        } else {
            out.push_str(prefix);
            paint(&mut out, color, text);
        }
        out.push_str("\r\n");
        rendered += 1;
    }
    while rendered < body_budget {
        paint(&mut out, ANSI_GRAPHITE, "│\r\n");
        rendered += 1;
    }

    paint(&mut out, ANSI_GRAPHITE, &format!("├{bar}┤\r\n│ "));
    paint(&mut out, ANSI_DIM, &state.status_message);
    out.push_str("\r\n");
    paint(&mut out, ANSI_GRAPHITE, &format!("└{bar}┘\r\n"));
    out
}

#[cfg(unix)]
struct RawModeGuard {
    fd: i32,
    original: libc::termios,
}

#[cfg(unix)]
impl RawModeGuard {
    fn enter() -> Result<Self, String> {
        let fd = libc::STDIN_FILENO;
        let mut original = std::mem::MaybeUninit::<libc::termios>::uninit();
        if unsafe { libc::tcgetattr(fd, original.as_mut_ptr()) } != 0 {
            return Err("无法读取终端属性，请使用 --headless".into());
        }
        let original = unsafe { original.assume_init() };
        let mut raw = original;
        raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
        raw.c_iflag &= !(libc::IXON | libc::ICRNL);
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        if unsafe { libc::tcsetattr(fd, libc::TCSAFLUSH, &raw) } != 0 {
            return Err("无法切换终端为交互模式，请使用 --headless".into());
        }
        let mut out = stdout();
        let _ = write!(out, "\x1b[?1049h\x1b[?25l");
        let _ = out.flush();
        Ok(Self { fd, original })
    }
}

#[cfg(unix)]
impl Drop for RawModeGuard {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(self.fd, libc::TCSAFLUSH, &self.original);
        }
        let mut out = stdout();
        let _ = write!(out, "\x1b[?25h\x1b[?1049l");
        let _ = out.flush();
    }
}

#[cfg(unix)]
fn terminal_size() -> (usize, usize) {
    let mut ws = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let ok = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) } == 0;
    if ok && ws.ws_col > 0 && ws.ws_row > 0 {
        (ws.ws_col as usize, ws.ws_row as usize)
    } else {
        (96, 28)
    }
}

#[cfg(unix)]
enum Key {
    Char(char),
    Up,
    Down,
    Left,
    Right,
    Tab,
    BackTab,
    Enter,
    Esc,
    CtrlC,
    None,
}

#[cfg(unix)]
fn read_key(stdin: &mut dyn Read) -> Key {
    let mut buf = [0u8; 1];
    if stdin.read(&mut buf).ok().unwrap_or(0) == 0 {
        return Key::Esc;
    }
    match buf[0] {
        3 => Key::CtrlC,
        b'\r' | b'\n' => Key::Enter,
        b'\t' => Key::Tab,
        0x1b => {
            let mut seq = [0u8; 2];
            if stdin.read(&mut seq[0..1]).ok().unwrap_or(0) == 0 {
                return Key::Esc;
            }
            if seq[0] != b'[' {
                return Key::Esc;
            }
            if stdin.read(&mut seq[1..2]).ok().unwrap_or(0) == 0 {
                return Key::Esc;
            }
            match seq[1] {
                b'A' => Key::Up,
                b'B' => Key::Down,
                b'C' => Key::Right,
                b'D' => Key::Left,
                b'Z' => Key::BackTab,
                _ => Key::None,
            }
        }
        b => Key::Char(b as char),
    }
}

#[cfg(unix)]
fn run_interactive() -> Result<(), String> {
    let _guard = RawModeGuard::enter()?;
    let mut state = TuiState::new(collect_snapshot());
    let mut input = stdin().lock();
    let mut output = stdout();
    loop {
        let (w, h) = terminal_size();
        let frame = render_frame(&state, w, h, std::env::var_os("NO_COLOR").is_none());
        output
            .write_all(frame.as_bytes())
            .map_err(|e| e.to_string())?;
        output.flush().map_err(|e| e.to_string())?;
        match read_key(&mut input) {
            Key::CtrlC | Key::Esc | Key::Char('q') | Key::Char('Q') => break,
            Key::Tab | Key::Right | Key::Char('l') => state.switch_tab(state.tab + 1),
            Key::BackTab | Key::Left | Key::Char('h') => {
                state.switch_tab((state.tab + TAB_TITLES.len() - 1) % TAB_TITLES.len())
            }
            Key::Up | Key::Char('k') => state.move_selection(-1),
            Key::Down | Key::Char('j') => state.move_selection(1),
            Key::Char(c @ '1'..='6') => state.switch_tab((c as u8 - b'1') as usize),
            Key::Char('r') | Key::Char('R') => {
                state.snapshot = collect_snapshot();
                state.clamp_selected();
                state.status_message = "已刷新本机状态".into();
            }
            Key::Enter | Key::Char('s') => state.perform_action(),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn run_interactive() -> Result<(), String> {
    let mut state = TuiState::new(collect_snapshot());
    let mut line = String::new();
    let mut input = stdin().lock();
    let mut output = stdout();
    loop {
        let frame = render_frame(&state, 96, 28, false);
        output
            .write_all(frame.as_bytes())
            .map_err(|e| e.to_string())?;
        output
            .write_all(b"cmd [1-6/j/k/r/e/q]: ")
            .map_err(|e| e.to_string())?;
        output.flush().map_err(|e| e.to_string())?;
        line.clear();
        if input.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
            break;
        }
        match line.trim() {
            "q" | "Q" | "quit" | "exit" => break,
            "r" | "R" => {
                state.snapshot = collect_snapshot();
                state.clamp_selected();
                state.status_message = "已刷新本机状态".into();
            }
            "j" => state.move_selection(1),
            "k" => state.move_selection(-1),
            "e" | "enter" => state.perform_action(),
            s if s.len() == 1 && ('1'..='6').contains(&s.chars().next().unwrap()) => {
                state.switch_tab((s.as_bytes()[0] - b'1') as usize);
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn headless_stdio_handles_ops_and_quit() {
        let input = b"ping\n{\"op\":\"commands\"}\nunknown\nquit\n";
        let mut reader = Cursor::new(&input[..]);
        let mut output = Vec::new();
        run_headless_stdio(&mut reader, &mut output).expect("stdio should succeed");
        let text = String::from_utf8(output).expect("utf8");
        let lines: Vec<serde_json::Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).expect("valid json line"))
            .collect();
        assert_eq!(lines[0]["event"], "ready");
        assert_eq!(lines[1]["op"], "ping");
        assert_eq!(lines[1]["ok"], true);
        assert_eq!(lines[2]["op"], "commands");
        assert_eq!(lines[2]["ok"], true);
        assert_eq!(lines[3]["ok"], false);
        assert_eq!(lines[4]["op"], "quit");
    }

    #[test]
    fn render_frame_contains_tabs_and_hints() {
        let snapshot = HeadlessSnapshot {
            mode: "headless",
            version: doctor::VersionInfo::collect(),
            cli_install: None,
            cli_install_error: None,
            targets: targets::AllTargets {
                screens: Vec::new(),
                windows: Vec::new(),
                cameras: Vec::new(),
                mics: Vec::new(),
            },
            recordings: Vec::new(),
            recordings_error: None,
            sessions: Vec::new(),
            agents: Vec::new(),
            installed_agent_count: 0,
            available_commands: vec!["tui", "record"],
        };
        let state = TuiState::new(snapshot);
        let frame = render_frame(&state, 80, 24, false);
        for title in TAB_TITLES {
            assert!(frame.contains(title), "missing tab {title}");
        }
        assert!(frame.contains("简库镜传 Next CLI"));
    }
}
