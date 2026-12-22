use cap_cli_install::agent_cli::{
    self, DetectedAgentCli, build_custom_args, build_extended_path, build_spec_args,
    detect_all_agents, find_executable_with_extras, find_spec,
};
use cap_project::ProjectConfiguration;
use cap_project::ai_actions::{
    AI_EDIT_SYSTEM_PROMPT, AiEditBookmarkHint, AiEditPlan, apply_ai_actions,
    build_project_context_json, extract_json_object,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::oneshot;

pub const DEFAULT_AI_EDIT_ENDPOINT: &str = "https://api.deepseek.com/v1/chat/completions";
pub const DEFAULT_AI_EDIT_MODEL: &str = "deepseek-chat";
pub const DEFAULT_CUSTOM_CLI_ARGS: &str = "-p {prompt}";

static ACTIVE_CANCEL_TX: LazyLock<Mutex<Option<oneshot::Sender<()>>>> =
    LazyLock::new(|| Mutex::new(None));

#[derive(Debug, Serialize, Deserialize, Type, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AiEditSettings {
    #[serde(default = "default_ai_edit_mode")]
    pub mode: String,
    #[serde(default = "default_ai_edit_endpoint")]
    pub api_endpoint: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_ai_edit_model")]
    pub api_model: String,
    #[serde(default = "default_cli_agent")]
    pub cli_agent: String,
    #[serde(default)]
    pub custom_cli_path: String,
    #[serde(default = "default_custom_cli_args")]
    pub custom_cli_args: String,
}

fn default_ai_edit_mode() -> String {
    "api".to_string()
}

fn default_ai_edit_endpoint() -> String {
    DEFAULT_AI_EDIT_ENDPOINT.to_string()
}

fn default_ai_edit_model() -> String {
    DEFAULT_AI_EDIT_MODEL.to_string()
}

fn default_cli_agent() -> String {
    "codex".to_string()
}

fn default_custom_cli_args() -> String {
    DEFAULT_CUSTOM_CLI_ARGS.to_string()
}

impl Default for AiEditSettings {
    fn default() -> Self {
        Self {
            mode: default_ai_edit_mode(),
            api_endpoint: default_ai_edit_endpoint(),
            api_key: String::new(),
            api_model: default_ai_edit_model(),
            cli_agent: default_cli_agent(),
            custom_cli_path: String::new(),
            custom_cli_args: default_custom_cli_args(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Type, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiEditEnvironment {
    pub cli_installed: bool,
    pub cli_on_path: bool,
    pub cli_shim_path: String,
    pub cli_target_path: String,
    pub legacy_jianku_shim_path: Option<String>,
    pub detected_agents: Vec<DetectedAgentCli>,
    pub codex_path: Option<String>,
    pub claude_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Type, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiEditApiRequest {
    pub endpoint: String,
    pub api_key: String,
    pub model: String,
    #[serde(default)]
    pub bookmarks: Vec<AiEditBookmarkHint>,
}

#[derive(Debug, Serialize, Deserialize, Type, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiEditCliRequest {
    pub agent: String,
    #[serde(default)]
    pub custom_cli_path: Option<String>,
    #[serde(default)]
    pub custom_cli_args: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Type, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiEditExecutionResult {
    pub summary: String,
    pub applied_actions: Vec<String>,
    pub updated_config: ProjectConfiguration,
    pub changed: bool,
}

#[tauri::command]
#[specta::specta]
pub fn get_ai_edit_environment() -> AiEditEnvironment {
    let status = cap_cli_install::status().ok();
    let detected_agents = detect_all_agents();
    let codex_path = detected_agents
        .iter()
        .find(|a| a.id == "codex")
        .and_then(|a| a.path.clone());
    let claude_path = detected_agents
        .iter()
        .find(|a| a.id == "claude")
        .and_then(|a| a.path.clone());

    AiEditEnvironment {
        cli_installed: status.as_ref().is_some_and(|s| s.installed),
        cli_on_path: status.as_ref().is_some_and(|s| s.on_path),
        cli_shim_path: status
            .as_ref()
            .map(|s| s.shim_path.clone())
            .unwrap_or_default(),
        cli_target_path: status
            .as_ref()
            .map(|s| s.target_path.clone())
            .unwrap_or_default(),
        legacy_jianku_shim_path: status.and_then(|s| s.legacy_shim_path),
        detected_agents,
        codex_path,
        claude_path,
    }
}

#[tauri::command]
#[specta::specta]
pub fn cancel_ai_edit() -> bool {
    if let Ok(mut guard) = ACTIVE_CANCEL_TX.lock()
        && let Some(tx) = guard.take()
    {
        return tx.send(()).is_ok();
    }
    false
}

#[tauri::command]
#[specta::specta]
pub fn load_project_config_from_disk(project_path: String) -> Result<ProjectConfiguration, String> {
    let path = PathBuf::from(&project_path);
    ProjectConfiguration::load(&path)
        .map_err(|e| format!("无法读取磁盘上的工程配置（project-config.json）：{e}"))
}

#[tauri::command]
#[specta::specta]
pub async fn run_ai_edit_with_api(
    project_path: String,
    instruction: String,
    request: AiEditApiRequest,
) -> Result<AiEditExecutionResult, String> {
    let instruction = instruction.trim();
    if instruction.is_empty() {
        return Err("请输入剪辑指令。".to_string());
    }
    let endpoint = request.endpoint.trim();
    if endpoint.is_empty() {
        return Err("请先配置大模型接口地址。".to_string());
    }
    let model = request.model.trim();
    if model.is_empty() {
        return Err("请先填写模型名称。".to_string());
    }

    let path = PathBuf::from(&project_path);
    let mut config =
        ProjectConfiguration::load(&path).map_err(|e| format!("无法读取当前工程配置：{e}"))?;
    let before_json =
        serde_json::to_string(&config).map_err(|e| format!("工程配置序列化失败：{e}"))?;

    let context = build_project_context_json(&config, &request.bookmarks);
    let user_prompt = format!(
        "当前工程上下文：\n{}\n\n用户剪辑需求：\n{}",
        serde_json::to_string_pretty(&context).unwrap_or_default(),
        instruction
    );

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| format!("初始化网络客户端失败：{e}"))?;

    let payload = serde_json::json!({
        "model": model,
        "temperature": 0.2,
        "messages": [
            { "role": "system", "content": AI_EDIT_SYSTEM_PROMPT },
            { "role": "user", "content": user_prompt }
        ]
    });

    let mut req = client
        .post(endpoint)
        .header("Content-Type", "application/json");
    if !request.api_key.trim().is_empty() {
        req = req.bearer_auth(request.api_key.trim());
    }

    let resp = req
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("调用大模型接口失败：{e}"))?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("读取大模型响应失败：{e}"))?;

    if !status.is_success() {
        let preview: String = body.chars().take(240).collect();
        return Err(format!(
            "大模型接口返回错误（HTTP {}）：{}",
            status.as_u16(),
            preview
        ));
    }

    let parsed: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("解析大模型返回 JSON 失败：{e}"))?;
    let content = parsed["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| "大模型返回中缺少 choices[0].message.content 字段。".to_string())?;

    let json_text = extract_json_object(content)?;
    let plan: AiEditPlan =
        serde_json::from_str(&json_text).map_err(|e| format!("解析 AI 剪辑动作计划失败：{e}"))?;

    let applied_actions = apply_ai_actions(&mut config, plan.actions, &request.bookmarks);
    let after_json =
        serde_json::to_string(&config).map_err(|e| format!("工程配置序列化失败：{e}"))?;
    let changed = before_json != after_json;

    let summary = if !plan.summary.trim().is_empty() {
        plan.summary.trim().to_string()
    } else if !applied_actions.is_empty() {
        format!("已应用 {} 项 AI 剪辑修改", applied_actions.len())
    } else {
        "未产生需要修改的工程项。".to_string()
    };

    Ok(AiEditExecutionResult {
        summary,
        applied_actions,
        updated_config: config,
        changed,
    })
}

fn resolve_cli_binary() -> Result<String, String> {
    let status = cap_cli_install::status().map_err(|e| format!("无法定位内置命令行工具：{e}"))?;
    if status.installed && Path::new(&status.shim_path).exists() {
        return Ok(status.shim_path);
    }
    if Path::new(&status.target_path).exists() {
        return Ok(status.target_path);
    }
    Err("未找到内置的 jiankuscreen / cap-cli 命令行工具。".to_string())
}

fn resolve_agent_invocation(
    request: &AiEditCliRequest,
    prompt: &str,
) -> Result<(String, String, Vec<String>), String> {
    let agent_id = request.agent.trim().to_ascii_lowercase();
    if agent_id == "custom" {
        let raw_bin = request.custom_cli_path.as_deref().unwrap_or("").trim();
        if raw_bin.is_empty() {
            return Err("请先填写自定义 Agent CLI 可执行文件路径或命令名。".to_string());
        }
        let resolved = if Path::new(raw_bin).is_file() {
            raw_bin.to_string()
        } else {
            agent_cli::find_executable(raw_bin)
                .ok_or_else(|| format!("未找到自定义 Agent 命令：{raw_bin}"))?
        };
        let template = request
            .custom_cli_args
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(DEFAULT_CUSTOM_CLI_ARGS);
        return Ok((
            "自定义 CLI".to_string(),
            resolved,
            build_custom_args(template, prompt),
        ));
    }

    let spec =
        find_spec(&agent_id).ok_or_else(|| format!("不支持的 Agent CLI 标识：{agent_id}"))?;
    let mut found = None;
    for bin in spec.binaries {
        if let Some(p) = find_executable_with_extras(bin, spec.extra_dirs) {
            found = Some(p);
            break;
        }
    }
    let bin_path = found.ok_or_else(|| {
        format!(
            "未检测到本地 {} 命令，请先安装或切换其他 Agent / API 模式。",
            spec.name
        )
    })?;
    Ok((
        spec.name.to_string(),
        bin_path,
        build_spec_args(spec, prompt),
    ))
}

#[tauri::command]
#[specta::specta]
pub async fn run_ai_edit_with_cli_agent(
    project_path: String,
    instruction: String,
    request: AiEditCliRequest,
) -> Result<AiEditExecutionResult, String> {
    let instruction = instruction.trim();
    if instruction.is_empty() {
        return Err("请输入剪辑指令。".to_string());
    }

    let cli_bin = resolve_cli_binary()?;
    let proj_dir = PathBuf::from(&project_path);
    let config_file = proj_dir.join("project-config.json");
    let backup_bytes = std::fs::read(&config_file).ok();
    let before_config =
        ProjectConfiguration::load(&proj_dir).map_err(|e| format!("无法读取当前工程配置：{e}"))?;
    let before_json =
        serde_json::to_string(&before_config).map_err(|e| format!("配置序列化失败：{e}"))?;

    let prompt = format!(
        "你是简库镜传 Next 的本地 CLI 剪辑助手。只能操作这一个工程目录：{project_path}\n\
请优先使用增量剪辑命令 \"{cli_bin}\"：\n\
1. 先运行 `\"{cli_bin}\" project inspect \"{project_path}\" --json` 查看时间线与配置。\n\
2. 优先运行 `\"{cli_bin}\" edit apply \"{project_path}\" --actions-json '{{\"summary\":\"...\",\"actions\":[...]}}' --json`（可执行 `\"{cli_bin}\" edit schema --json` 查看支持的动作）。\n\
3. 如需自动配音音效，可运行 `\"{cli_bin}\" sfx generate \"{project_path}\" --preset narration --json`。\n\
4. 运行 `\"{cli_bin}\" project validate \"{project_path}\" --json` 确认工程完整有效。\n\
5. 不要修改工程目录外的任何文件，最后用简洁中文汇报你改了哪些项。\n\n\
用户需求：{instruction}"
    );

    let (agent_name, agent_bin, args) = resolve_agent_invocation(&request, &prompt)?;

    let mut cmd = build_agent_command(&agent_bin, &args);
    cmd.env("PATH", build_extended_path());
    cmd.current_dir(&proj_dir);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let child = cmd
        .spawn()
        .map_err(|e| format!("启动 {agent_name} CLI 失败：{e}"))?;

    let (cancel_tx, cancel_rx) = oneshot::channel();
    if let Ok(mut guard) = ACTIVE_CANCEL_TX.lock() {
        if let Some(prev) = guard.take() {
            let _ = prev.send(());
        }
        *guard = Some(cancel_tx);
    }

    let child_id = child.id();
    let wait_outcome = tokio::select! {
        res = tokio::time::timeout(Duration::from_secs(180), child.wait_with_output()) => {
            match res {
                Ok(inner) => inner.map_err(|e| format!("等待 {agent_name} CLI 结束失败：{e}")),
                Err(_) => {
                    terminate_pid(child_id);
                    Err(format!("{agent_name} CLI 执行超时（超过 180 秒），已中止。"))
                }
            }
        }
        _ = cancel_rx => {
            terminate_pid(child_id);
            Err(format!("已取消 {agent_name} CLI 执行。"))
        }
    };

    if let Ok(mut guard) = ACTIVE_CANCEL_TX.lock() {
        guard.take();
    }

    let output = match wait_outcome {
        Ok(out) => out,
        Err(err) => {
            if let Some(bytes) = &backup_bytes {
                let _ = std::fs::write(&config_file, bytes);
            }
            return Err(err);
        }
    };

    let stdout_text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr_text = String::from_utf8_lossy(&output.stderr).trim().to_string();

    if !output.status.success() {
        if let Some(bytes) = &backup_bytes {
            let _ = std::fs::write(&config_file, bytes);
        }
        let detail = if !stderr_text.is_empty() {
            stderr_text
        } else {
            stdout_text
        };
        let snippet: String = detail.chars().take(280).collect();
        return Err(format!("{agent_name} 执行失败：{snippet}"));
    }

    let updated_config = match ProjectConfiguration::load(&proj_dir) {
        Ok(cfg) => cfg,
        Err(err) => {
            if let Some(bytes) = &backup_bytes {
                let _ = std::fs::write(&config_file, bytes);
            }
            return Err(format!(
                "{agent_name} 写入的工程配置校验失败，已自动回滚原配置：{err}"
            ));
        }
    };

    let after_json =
        serde_json::to_string(&updated_config).map_err(|e| format!("配置序列化失败：{e}"))?;
    let changed = before_json != after_json;

    let summary = if !stdout_text.is_empty() {
        stdout_text
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("CLI Agent 已完成处理")
            .chars()
            .take(180)
            .collect()
    } else if changed {
        format!("{agent_name} 已通过 jiankuscreen CLI 更新当前工程配置")
    } else {
        format!("{agent_name} 执行完成，未改动工程配置")
    };

    let applied_actions = if changed {
        vec![format!(
            "已通过 {agent_name} + jiankuscreen CLI 写入工程配置并校验通过"
        )]
    } else {
        Vec::new()
    };

    Ok(AiEditExecutionResult {
        summary,
        applied_actions,
        updated_config,
        changed,
    })
}

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn build_agent_command(agent_bin: &str, args: &[String]) -> Command {
    #[cfg(windows)]
    {
        if let Some((node_bin, script_path)) = resolve_windows_npm_cmd_shim(Path::new(agent_bin)) {
            let mut cmd = Command::new(node_bin);
            cmd.arg(script_path);
            cmd.args(args);
            cmd.creation_flags(CREATE_NO_WINDOW);
            return cmd;
        }
        let mut cmd = Command::new(agent_bin);
        cmd.args(args);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    }
    #[cfg(not(windows))]
    {
        let mut cmd = Command::new(agent_bin);
        cmd.args(args);
        cmd
    }
}

#[cfg(any(windows, test))]
fn parse_windows_npm_cmd_script(cmd_dir: &Path, contents: &str) -> Option<String> {
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if !line.ends_with("%*") {
            continue;
        }
        let mut quoted = line.split('"').skip(1).step_by(2);
        let mut found = None;
        for token in &mut quoted {
            let lower = token.to_ascii_lowercase();
            if lower.ends_with(".js") || lower.ends_with(".mjs") || lower.ends_with(".cjs") {
                found = Some(token);
                break;
            }
        }
        let Some(token) = found else {
            continue;
        };
        let resolved = token
            .strip_prefix("%dp0%\\")
            .or_else(|| token.strip_prefix("%~dp0\\"))
            .or_else(|| token.strip_prefix("%~dp0"))
            .or_else(|| token.strip_prefix("%dp0%"))
            .map(|rel| {
                let rel_normalized = rel.replace('\\', std::path::MAIN_SEPARATOR_STR);
                cmd_dir.join(rel_normalized).to_string_lossy().into_owned()
            })
            .unwrap_or_else(|| token.to_string());
        return Some(resolved);
    }
    None
}

#[cfg(windows)]
fn resolve_windows_npm_cmd_shim(cmd_path: &Path) -> Option<(String, String)> {
    let ext = cmd_path.extension()?.to_str()?;
    if !ext.eq_ignore_ascii_case("cmd") && !ext.eq_ignore_ascii_case("bat") {
        return None;
    }
    let contents = std::fs::read_to_string(cmd_path).ok()?;
    let cmd_dir = cmd_path.parent()?;
    let script_path = parse_windows_npm_cmd_script(cmd_dir, &contents)?;
    if !Path::new(&script_path).is_file() {
        return None;
    }
    let bundled_node = cmd_dir.join("node.exe");
    let node_bin = if bundled_node.is_file() {
        bundled_node.to_string_lossy().into_owned()
    } else {
        agent_cli::find_executable("node")?
    };
    Some((node_bin, script_path))
}

fn terminate_pid(pid: Option<u32>) {
    let Some(pid) = pid else { return };
    #[cfg(unix)]
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_npm_cmd_shim_to_avoid_cmd_exe_on_multiline_prompts() {
        let shim = "@ECHO off\r\nGOTO start\r\n:start\r\nSET dp0=%~dp0\r\n\"%_prog%\"  \"%dp0%\\node_modules\\@openai\\codex\\bin\\codex.js\" %*\r\n";
        let resolved =
            parse_windows_npm_cmd_script(Path::new("npm_bin"), shim).expect("script path");
        assert!(resolved.ends_with("codex.js"));
        assert!(resolved.starts_with("npm_bin"));
    }

    #[test]
    fn ignores_non_node_cmd_shims() {
        let shim = "@echo off\r\n\"%dp0%\\tool.exe\" %*\r\n";
        assert!(parse_windows_npm_cmd_script(Path::new("npm_bin"), shim).is_none());
    }
}
