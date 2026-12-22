use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DetectedAgentCli {
    pub id: String,
    pub name: String,
    pub binary: String,
    pub category: String,
    pub path: Option<String>,
    pub installed: bool,
    pub supports_skill: bool,
    pub supports_mcp: bool,
    pub args_template: String,
    pub install_hint: String,
}

#[derive(Debug, Clone, Copy)]
pub struct AgentCliSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub binaries: &'static [&'static str],
    pub category: &'static str,
    pub supports_skill: bool,
    pub supports_mcp: bool,
    pub args_template: &'static [&'static str],
    pub extra_dirs: &'static [&'static str],
    pub install_hint: &'static str,
}

pub const AGENT_CLI_SPECS: &[AgentCliSpec] = &[
    AgentCliSpec {
        id: "codex",
        name: "Codex",
        binaries: &["codex"],
        category: "flagship",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["exec", "--skip-git-repo-check", "--full-auto", "{prompt}"],
        extra_dirs: &[".codex/bin"],
        install_hint: "npm i -g @openai/codex",
    },
    AgentCliSpec {
        id: "claude",
        name: "Claude Code",
        binaries: &["claude"],
        category: "flagship",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-p", "{prompt}", "--permission-mode", "acceptEdits"],
        extra_dirs: &[".claude/local", ".claude/bin"],
        install_hint: "npm i -g @anthropic-ai/claude-code",
    },
    AgentCliSpec {
        id: "opencode",
        name: "OpenCode",
        binaries: &["opencode"],
        category: "flagship",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["run", "--auto", "{prompt}"],
        extra_dirs: &[".opencode/bin"],
        install_hint: "curl -fsSL https://opencode.ai/install | bash",
    },
    AgentCliSpec {
        id: "antigravity",
        name: "Antigravity",
        binaries: &["agy", "antigravity"],
        category: "flagship",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-p", "{prompt}", "--mode", "accept-edits"],
        extra_dirs: &[
            ".antigravity/antigravity/bin",
            ".antigravity/bin",
            "/Applications/Antigravity.app/Contents/Resources/app/bin",
        ],
        install_hint: "https://antigravity.google",
    },
    AgentCliSpec {
        id: "gemini",
        name: "Gemini CLI",
        binaries: &["gemini"],
        category: "flagship",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-p", "{prompt}", "-y"],
        extra_dirs: &[".gemini/bin"],
        install_hint: "npm i -g @google/gemini-cli",
    },
    AgentCliSpec {
        id: "cursor",
        name: "Cursor CLI",
        binaries: &["cursor-agent"],
        category: "ide",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-p", "{prompt}", "--force"],
        extra_dirs: &[
            ".cursor/bin",
            "/Applications/Cursor.app/Contents/Resources/app/bin",
        ],
        install_hint: "https://cursor.com/cli",
    },
    AgentCliSpec {
        id: "qwen",
        name: "Qwen Code",
        binaries: &["qwen"],
        category: "provider",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-p", "{prompt}", "-y"],
        extra_dirs: &[".qwen/bin"],
        install_hint: "npm i -g @qwen-code/qwen-code",
    },
    AgentCliSpec {
        id: "kimi",
        name: "Kimi CLI",
        binaries: &["kimi"],
        category: "provider",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["--print", "-p", "{prompt}"],
        extra_dirs: &[".kimi/bin"],
        install_hint: "uv tool install kimi-cli",
    },
    AgentCliSpec {
        id: "copilot",
        name: "GitHub Copilot",
        binaries: &["copilot"],
        category: "ide",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-p", "{prompt}", "--allow-all-tools"],
        extra_dirs: &[],
        install_hint: "npm i -g @github/copilot",
    },
    AgentCliSpec {
        id: "aider",
        name: "Aider",
        binaries: &["aider"],
        category: "community",
        supports_skill: false,
        supports_mcp: false,
        args_template: &["--message", "{prompt}", "--yes"],
        extra_dirs: &[],
        install_hint: "pipx install aider-chat",
    },
    AgentCliSpec {
        id: "goose",
        name: "Goose",
        binaries: &["goose"],
        category: "community",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["run", "--text", "{prompt}"],
        extra_dirs: &[".goose/bin"],
        install_hint: "https://block.github.io/goose",
    },
    AgentCliSpec {
        id: "droid",
        name: "Factory Droid",
        binaries: &["droid"],
        category: "community",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["exec", "{prompt}", "--auto", "medium"],
        extra_dirs: &[".factory/bin"],
        install_hint: "https://factory.ai",
    },
    AgentCliSpec {
        id: "amp",
        name: "Amp",
        binaries: &["amp"],
        category: "community",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-x", "{prompt}"],
        extra_dirs: &[".amp/bin"],
        install_hint: "npm i -g @sourcegraph/amp",
    },
    AgentCliSpec {
        id: "cline",
        name: "Cline CLI",
        binaries: &["cline"],
        category: "community",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-y", "{prompt}"],
        extra_dirs: &[".cline/bin"],
        install_hint: "npm i -g cline",
    },
    AgentCliSpec {
        id: "kilo",
        name: "Kilo Code",
        binaries: &["kilocode", "kilo"],
        category: "community",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["--auto", "{prompt}"],
        extra_dirs: &[".kilocode/bin"],
        install_hint: "npm i -g @kilocode/cli",
    },
    AgentCliSpec {
        id: "auggie",
        name: "Augment Auggie",
        binaries: &["auggie"],
        category: "community",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["--print", "{prompt}"],
        extra_dirs: &[],
        install_hint: "npm i -g @augmentcode/auggie",
    },
    AgentCliSpec {
        id: "vibe",
        name: "Mistral Vibe",
        binaries: &["vibe"],
        category: "provider",
        supports_skill: false,
        supports_mcp: false,
        args_template: &["-p", "{prompt}"],
        extra_dirs: &[],
        install_hint: "uv tool install mistral-vibe",
    },
    AgentCliSpec {
        id: "pi",
        name: "Pi Agent",
        binaries: &["pi"],
        category: "community",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["-p", "{prompt}"],
        extra_dirs: &[".pi/bin"],
        install_hint: "npm i -g @mariozechner/pi-coding-agent",
    },
    AgentCliSpec {
        id: "crush",
        name: "Crush",
        binaries: &["crush"],
        category: "community",
        supports_skill: true,
        supports_mcp: true,
        args_template: &["run", "{prompt}"],
        extra_dirs: &[],
        install_hint: "brew install charmbracelet/tap/crush",
    },
];

pub fn find_spec(id: &str) -> Option<&'static AgentCliSpec> {
    let lower = id.trim().to_ascii_lowercase();
    AGENT_CLI_SPECS.iter().find(|s| s.id == lower)
}

pub fn candidate_search_dirs(extra_rel_or_abs: &[&str]) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path_var) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path_var));
    }
    if let Some(home) = dirs::home_dir() {
        for rel in [
            ".jianku/bin",
            ".local/bin",
            ".opencode/bin",
            ".antigravity/antigravity/bin",
            ".antigravity/bin",
            ".gemini/bin",
            ".claude/local",
            ".claude/bin",
            ".codex/bin",
            ".qwen/bin",
            ".kimi/bin",
            ".factory/bin",
            ".amp/bin",
            ".goose/bin",
            ".cline/bin",
            ".kilocode/bin",
            ".pi/bin",
            ".npm-global/bin",
            ".bun/bin",
            ".volta/bin",
            ".cargo/bin",
            ".deno/bin",
            ".asdf/shims",
            ".mise/shims",
            ".local/share/mise/shims",
            ".pnpm",
            "Library/pnpm",
        ] {
            dirs.push(home.join(rel));
        }
        let nvm_versions = home.join(".nvm/versions/node");
        if let Ok(entries) = std::fs::read_dir(nvm_versions) {
            for entry in entries.flatten() {
                let bin = entry.path().join("bin");
                if bin.is_dir() {
                    dirs.push(bin);
                }
            }
        }
        for extra in extra_rel_or_abs {
            let p = Path::new(extra);
            if p.is_absolute() {
                dirs.push(p.to_path_buf());
            } else {
                dirs.push(home.join(p));
            }
        }
    } else {
        for extra in extra_rel_or_abs {
            let p = Path::new(extra);
            if p.is_absolute() {
                dirs.push(p.to_path_buf());
            }
        }
    }
    #[cfg(unix)]
    {
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
        dirs.push(PathBuf::from("/usr/bin"));
        dirs.push(PathBuf::from("/bin"));
        dirs.push(PathBuf::from(
            "/Applications/Antigravity.app/Contents/Resources/app/bin",
        ));
        dirs.push(PathBuf::from(
            "/Applications/Cursor.app/Contents/Resources/app/bin",
        ));
    }
    #[cfg(windows)]
    {
        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join("scoop/shims"));
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            dirs.push(PathBuf::from(&local).join("Programs/Antigravity/bin"));
            dirs.push(PathBuf::from(&local).join("Programs/cursor/resources/app/bin"));
            dirs.push(PathBuf::from(&local).join("Microsoft/WinGet/Links"));
            dirs.push(PathBuf::from(&local).join("pnpm"));
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            dirs.push(PathBuf::from(appdata).join("npm"));
        }
        if let Ok(nvm_symlink) = std::env::var("NVM_SYMLINK") {
            dirs.push(PathBuf::from(nvm_symlink));
        }
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            dirs.push(PathBuf::from(program_files).join("nodejs"));
        }
    }
    dirs
}

fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(windows)]
    {
        true
    }
}

pub fn find_executable_with_extras(name: &str, extra_dirs: &[&str]) -> Option<String> {
    let candidates: Vec<String> = if cfg!(windows) {
        if Path::new(name).extension().is_some() {
            vec![name.to_string()]
        } else {
            vec![
                format!("{name}.exe"),
                format!("{name}.cmd"),
                format!("{name}.bat"),
                name.to_string(),
            ]
        }
    } else {
        vec![name.to_string()]
    };

    for dir in candidate_search_dirs(extra_dirs) {
        for cand_name in &candidates {
            let candidate = dir.join(cand_name);
            if is_executable_file(&candidate) {
                return Some(candidate.to_string_lossy().into_owned());
            }
        }
    }
    None
}

pub fn find_executable(name: &str) -> Option<String> {
    find_executable_with_extras(name, &[])
}

pub fn build_extended_path() -> String {
    let mut seen = HashSet::new();
    let mut parts = Vec::new();
    for dir in candidate_search_dirs(&[]) {
        let s = dir.to_string_lossy().into_owned();
        if !s.is_empty() && seen.insert(s.clone()) {
            parts.push(s);
        }
    }
    let sep = if cfg!(windows) { ";" } else { ":" };
    parts.join(sep)
}

pub fn detect_all_agents() -> Vec<DetectedAgentCli> {
    let mut list: Vec<DetectedAgentCli> = AGENT_CLI_SPECS
        .iter()
        .map(|spec| {
            let mut found_path = None;
            let mut matched_binary = spec.binaries[0];
            for bin in spec.binaries {
                if let Some(p) = find_executable_with_extras(bin, spec.extra_dirs) {
                    found_path = Some(p);
                    matched_binary = bin;
                    break;
                }
            }
            DetectedAgentCli {
                id: spec.id.to_string(),
                name: spec.name.to_string(),
                binary: matched_binary.to_string(),
                category: spec.category.to_string(),
                installed: found_path.is_some(),
                path: found_path,
                supports_skill: spec.supports_skill,
                supports_mcp: spec.supports_mcp,
                args_template: spec.args_template.join(" "),
                install_hint: spec.install_hint.to_string(),
            }
        })
        .collect();

    list.sort_by(|a, b| b.installed.cmp(&a.installed));
    list
}

pub fn build_spec_args(spec: &AgentCliSpec, prompt: &str) -> Vec<String> {
    let mut replaced = false;
    let mut args = Vec::with_capacity(spec.args_template.len() + 1);
    for token in spec.args_template {
        if token.contains("{prompt}") {
            replaced = true;
            args.push(token.replace("{prompt}", prompt));
        } else {
            args.push((*token).to_string());
        }
    }
    if !replaced {
        args.push(prompt.to_string());
    }
    args
}

pub fn build_custom_args(template: &str, prompt: &str) -> Vec<String> {
    let tokens = split_argv_template(template);
    let mut replaced = false;
    let mut args = Vec::with_capacity(tokens.len() + 1);
    for token in tokens {
        if token.contains("{prompt}") {
            replaced = true;
            args.push(token.replace("{prompt}", prompt));
        } else {
            args.push(token);
        }
    }
    if !replaced {
        args.push(prompt.to_string());
    }
    args
}

pub fn split_argv_template(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut has_token = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        // Only treat backslash as an escape before delimiters or whitespace so Windows paths stay intact.
        if ch == '\\'
            && !in_single
            && chars
                .peek()
                .is_some_and(|next| matches!(next, '\\' | '"' | '\'') || next.is_whitespace())
        {
            if let Some(next) = chars.next() {
                current.push(next);
                has_token = true;
            }
            continue;
        }
        if ch == '\'' && !in_double {
            in_single = !in_single;
            has_token = true;
            continue;
        }
        if ch == '"' && !in_single {
            in_double = !in_double;
            has_token = true;
            continue;
        }
        if ch.is_whitespace() && !in_single && !in_double {
            if has_token {
                out.push(std::mem::take(&mut current));
                has_token = false;
            }
            continue;
        }
        current.push(ch);
        has_token = true;
    }
    if has_token {
        out.push(current);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_unique_ids_and_prompt_placeholder() {
        let mut seen = HashSet::new();
        for spec in AGENT_CLI_SPECS {
            assert!(seen.insert(spec.id), "duplicate id: {}", spec.id);
            assert!(!spec.binaries.is_empty());
            assert!(
                spec.args_template.iter().any(|t| t.contains("{prompt}")),
                "missing {{prompt}} placeholder for {}",
                spec.id
            );
        }
    }

    #[test]
    fn custom_args_preserve_quotes_and_prevent_shell_splitting() {
        let prompt = "trim \"first 3s\" && echo $(rm -rf /)";
        let args = build_custom_args("--mode 'accept edits' -p {prompt}", prompt);
        assert_eq!(args, vec!["--mode", "accept edits", "-p", prompt]);
    }

    #[test]
    fn custom_args_preserve_windows_paths() {
        let args = build_custom_args(
            "--config C:\\Users\\demo\\agent.toml -p {prompt}",
            "cut intro",
        );
        assert_eq!(
            args,
            vec!["--config", "C:\\Users\\demo\\agent.toml", "-p", "cut intro"]
        );
    }
}
