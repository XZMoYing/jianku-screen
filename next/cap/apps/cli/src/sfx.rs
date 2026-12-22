use std::path::{Path, PathBuf};

use cap_audio::sfx::{SfxAction, SfxActionKind, SfxMixPreset, SfxPlan, render_sfx_to_wav};
use cap_project::{CursorData, ProjectConfiguration};
use clap::{Args, Subcommand, ValueEnum};

use crate::{OutputFormat, finish_json, resolve_format, write_json};

#[derive(Args)]
pub struct SfxArgs {
    #[command(subcommand)]
    command: SfxCommands,
}

#[derive(Subcommand)]
enum SfxCommands {
    /// Generate an auto-synced SFX track directly from a project's recorded events
    Generate(GenerateArgs),
    /// Render a stereo 48kHz WAV and cue sheet JSON from an actions.json plan
    Render(RenderArgs),
}

#[derive(Clone, Copy, ValueEnum)]
enum MixPresetArg {
    Narration,
    Demo,
    Minimal,
}

impl From<MixPresetArg> for SfxMixPreset {
    fn from(value: MixPresetArg) -> Self {
        match value {
            MixPresetArg::Narration => Self::Narration,
            MixPresetArg::Demo => Self::Demo,
            MixPresetArg::Minimal => Self::Minimal,
        }
    }
}

#[derive(Args)]
struct GenerateArgs {
    project_path: PathBuf,
    #[arg(long, value_enum, default_value_t = MixPresetArg::Narration)]
    preset: MixPresetArg,
    #[arg(long)]
    out: Option<PathBuf>,
    #[arg(long)]
    seed: Option<u64>,
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,
}

#[derive(Args)]
struct RenderArgs {
    actions_file: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, value_enum)]
    preset: Option<MixPresetArg>,
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,
}

impl SfxArgs {
    pub fn run(self, global_json: bool) -> Result<(), String> {
        match self.command {
            SfxCommands::Generate(args) => {
                let format = resolve_format(global_json, args.format);
                finish_json(format, generate(args, format))
            }
            SfxCommands::Render(args) => {
                let format = resolve_format(global_json, args.format);
                finish_json(format, render(args, format))
            }
        }
    }
}

fn build_plan_from_project(
    project_path: &Path,
    config: &ProjectConfiguration,
    preset: SfxMixPreset,
    seed: u64,
) -> SfxPlan {
    let mut actions = Vec::new();
    let tl = config.timeline.as_ref();
    let total_dur = tl
        .map(cap_project::ai_actions::timeline_duration)
        .filter(|d| *d > 0.2)
        .unwrap_or(8.0);

    let cursor_data =
        CursorData::load_from_file(&project_path.join("content/segments/segment-0/cursor.json"))
            .or_else(|_| CursorData::load_from_file(&project_path.join("content/cursor.json")))
            .ok();

    if let Some(cd) = cursor_data {
        let mut last = -10.0;
        let mut count = 0usize;
        let cap = if preset == SfxMixPreset::Minimal {
            12
        } else {
            120
        };
        for ev in cd.clicks.iter().filter(|c| c.down) {
            let t = ev.time_ms / 1000.0;
            if t < 0.0 || t > total_dur || t - last < 0.14 || count >= cap {
                continue;
            }
            last = t;
            count += 1;
            actions.push(SfxAction {
                action: if count.is_multiple_of(3) {
                    SfxActionKind::SoftClick
                } else {
                    SfxActionKind::Click
                },
                at_sec: Some(t),
                peak_at_sec: None,
                duration_sec: None,
                pan: None,
                pan_from: None,
                pan_to: None,
                gain_db: None,
                easing: None,
                direction: None,
                velocity_curve: Vec::new(),
                key_times_sec: Vec::new(),
                count: None,
                text: None,
                label: Some("cursor click".to_string()),
            });
        }
    }

    if let Some(tl) = tl {
        for z in &tl.zoom_segments {
            actions.push(SfxAction {
                action: SfxActionKind::Whoosh,
                at_sec: Some(z.start),
                peak_at_sec: Some(z.start + 0.16),
                duration_sec: Some(0.55),
                pan: None,
                pan_from: Some(-0.18),
                pan_to: Some(0.18),
                gain_db: None,
                easing: Some("expo-out".to_string()),
                direction: Some("ltr".to_string()),
                velocity_curve: Vec::new(),
                key_times_sec: Vec::new(),
                count: None,
                text: None,
                label: Some("zoom".to_string()),
            });
        }
        let mut cursor = 0.0;
        for (idx, seg) in tl.segments.iter().enumerate() {
            if idx > 0
                && let Some(tr) = tl
                    .transitions
                    .iter()
                    .find(|t| t.segment_index as usize == idx)
            {
                actions.push(SfxAction {
                    action: SfxActionKind::MatchCut,
                    at_sec: Some(cursor),
                    peak_at_sec: Some(cursor),
                    duration_sec: Some(tr.duration.clamp(0.2, 1.4)),
                    pan: None,
                    pan_from: None,
                    pan_to: None,
                    gain_db: None,
                    easing: Some("expo-in-out".to_string()),
                    direction: Some("ltr".to_string()),
                    velocity_curve: Vec::new(),
                    key_times_sec: Vec::new(),
                    count: None,
                    text: None,
                    label: Some("transition".to_string()),
                });
            }
            cursor += ((seg.end - seg.start) / seg.timescale.max(0.1)).max(0.0);
        }
    }

    SfxPlan {
        duration_sec: total_dur,
        seed,
        preset,
        actions,
    }
}

fn generate(args: GenerateArgs, format: OutputFormat) -> Result<(), String> {
    let config = ProjectConfiguration::load(&args.project_path)
        .map_err(|e| format!("Failed to load project config: {e}"))?;
    let preset: SfxMixPreset = args.preset.into();
    let plan =
        build_plan_from_project(&args.project_path, &config, preset, args.seed.unwrap_or(42));
    if plan.actions.is_empty() {
        return Err("No cursor clicks, zooms, or transitions found to score.".to_string());
    }
    let out_wav = args
        .out
        .unwrap_or_else(|| args.project_path.join("assets/audio/auto-sfx.wav"));
    let report = render_sfx_to_wav(&plan, &out_wav)?;
    let cues_path = out_wav.with_extension("cues.json");
    std::fs::write(
        &cues_path,
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    match format {
        OutputFormat::Json => write_json(&serde_json::json!({
            "ok": true,
            "wavPath": out_wav,
            "cuesPath": cues_path,
            "report": report,
        })),
        OutputFormat::Text => {
            println!(
                "Generated {} SFX cue(s) -> {}",
                report.cues.len(),
                out_wav.display()
            );
            for w in &report.warnings {
                println!("warn: {w}");
            }
            Ok(())
        }
    }
}

fn render(args: RenderArgs, format: OutputFormat) -> Result<(), String> {
    let raw = std::fs::read_to_string(&args.actions_file)
        .map_err(|e| format!("Failed to read actions file: {e}"))?;
    let mut plan: SfxPlan =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid SFX actions JSON: {e}"))?;
    if let Some(p) = args.preset {
        plan.preset = p.into();
    }
    let report = render_sfx_to_wav(&plan, &args.out)?;
    let cues_path = args.out.with_extension("cues.json");
    std::fs::write(
        &cues_path,
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    match format {
        OutputFormat::Json => write_json(&serde_json::json!({
            "ok": true,
            "wavPath": args.out,
            "cuesPath": cues_path,
            "report": report,
        })),
        OutputFormat::Text => {
            println!(
                "Rendered {} SFX cue(s) -> {}",
                report.cues.len(),
                args.out.display()
            );
            for w in &report.warnings {
                println!("warn: {w}");
            }
            Ok(())
        }
    }
}
