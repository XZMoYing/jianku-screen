use std::path::PathBuf;

use cap_project::ProjectConfiguration;
use cap_project::ai_actions::{
    AiEditAction, AiEditPlan, ai_action_schema_json, apply_ai_actions, extract_json_object,
};
use clap::{Args, Subcommand};

use crate::{OutputFormat, finish_json, resolve_format, write_json};

#[derive(Args)]
pub struct EditArgs {
    #[command(subcommand)]
    command: EditCommands,
}

#[derive(Subcommand)]
enum EditCommands {
    /// Apply incremental AI edit actions to a project's project-config.json
    Apply(ApplyArgs),
    /// Print the JSON schema and prompt for incremental edit actions
    Schema(SchemaArgs),
}

#[derive(Args)]
struct ApplyArgs {
    project_path: PathBuf,
    /// JSON string containing either `{"summary":"...","actions":[...]}` or a bare action array `[...]`
    #[arg(long, conflicts_with = "actions_file")]
    actions_json: Option<String>,
    /// Path to a JSON file containing edit actions
    #[arg(long, conflicts_with = "actions_json")]
    actions_file: Option<PathBuf>,
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,
}

#[derive(Args)]
struct SchemaArgs {
    #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
    format: OutputFormat,
}

impl EditArgs {
    pub fn run(self, global_json: bool) -> Result<(), String> {
        match self.command {
            EditCommands::Apply(args) => {
                let format = resolve_format(global_json, args.format);
                finish_json(format, apply(args, format))
            }
            EditCommands::Schema(args) => {
                let format = resolve_format(global_json, args.format);
                match format {
                    OutputFormat::Json => write_json(&ai_action_schema_json()),
                    OutputFormat::Text => {
                        println!("{}", cap_project::ai_actions::AI_EDIT_SYSTEM_PROMPT);
                        Ok(())
                    }
                }
            }
        }
    }
}

fn parse_plan(raw: &str) -> Result<AiEditPlan, String> {
    let trimmed = raw.trim();
    if trimmed.starts_with('[') {
        let actions: Vec<AiEditAction> = serde_json::from_str(trimmed)
            .map_err(|e| format!("Invalid actions JSON array: {e}"))?;
        return Ok(AiEditPlan {
            summary: String::new(),
            actions,
        });
    }
    let obj = extract_json_object(trimmed)?;
    serde_json::from_str(&obj).map_err(|e| format!("Invalid edit plan JSON: {e}"))
}

fn apply(args: ApplyArgs, format: OutputFormat) -> Result<(), String> {
    let raw = if let Some(json) = args.actions_json {
        json
    } else if let Some(path) = args.actions_file {
        std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read actions file {}: {e}", path.display()))?
    } else {
        return Err("Provide either --actions-json or --actions-file".to_string());
    };

    let plan = parse_plan(&raw)?;
    let mut config = ProjectConfiguration::load(&args.project_path)
        .map_err(|e| format!("Failed to load project config: {e}"))?;
    let before = serde_json::to_string(&config).map_err(|e| e.to_string())?;
    let applied = apply_ai_actions(&mut config, plan.actions, &[]);
    let after = serde_json::to_string(&config).map_err(|e| e.to_string())?;
    let changed = before != after;

    if changed {
        config
            .write(&args.project_path)
            .map_err(|e| format!("Failed to write project config: {e}"))?;
    }

    let summary = if !plan.summary.trim().is_empty() {
        plan.summary.trim().to_string()
    } else if !applied.is_empty() {
        format!("Applied {} edit action(s)", applied.len())
    } else {
        "No changes applied".to_string()
    };

    match format {
        OutputFormat::Json => write_json(&serde_json::json!({
            "ok": true,
            "changed": changed,
            "summary": summary,
            "appliedActions": applied,
        })),
        OutputFormat::Text => {
            println!("{summary}");
            for act in applied {
                println!("  - {act}");
            }
            Ok(())
        }
    }
}
