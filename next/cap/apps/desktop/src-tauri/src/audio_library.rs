use std::path::PathBuf;

use cap_audio::sfx::{
    SfxAction, SfxActionKind, SfxMixPreset, SfxPlan, SfxRenderReport, render_sfx_to_wav,
};
use cap_enc_ffmpeg::remux::get_media_duration;
use cap_project::{CursorData, ProjectConfiguration};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, path::BaseDirectory};

use crate::editor_window::WindowEditorInstance;

const AUDIO_IMPORT_EXTENSIONS: &[&str] = &["ogg", "m4a", "mp3", "wav", "aac", "flac"];

const AUDIO_LIBRARY: &[(&str, &str, &str, &str, &str)] = &[
    ("lofi-beats-mirostar", "Lofi Beats", "Lo-Fi", "music", "mp3"),
    (
        "raindrops-lofi-sleep-bluelike",
        "Raindrops",
        "Lo-Fi",
        "music",
        "mp3",
    ),
    (
        "sunday-mood-lofi-cafe-upbeat-bluelike",
        "Sunday Mood",
        "Lo-Fi",
        "music",
        "mp3",
    ),
    (
        "good-night-lofi-cozy-chill-fassounds",
        "Good Night",
        "Lo-Fi",
        "music",
        "mp3",
    ),
    (
        "ambient-trap-empty-streets-dreamstate-openmindaudio",
        "Empty Streets",
        "Lo-Fi",
        "music",
        "mp3",
    ),
    (
        "lofi-study-calm-peaceful-chill-hop-fassounds",
        "Study",
        "Lo-Fi",
        "music",
        "mp3",
    ),
    (
        "lofi-cinematic-pulsebox",
        "Cinematic",
        "Lo-Fi",
        "music",
        "mp3",
    ),
    ("lofi-hip-hop-leberch", "Hip Hop", "Lo-Fi", "music", "mp3"),
    ("cassette-retrositive", "Cassette", "Lo-Fi", "music", "mp3"),
    ("lofi-smooth-pulsebox", "Smooth", "Lo-Fi", "music", "mp3"),
    ("click-single", "单击", "点击", "sfx", "wav"),
    ("click-soft", "轻点", "点击", "sfx", "wav"),
    ("click-press", "按下", "点击", "sfx", "wav"),
    ("click-release", "松开", "点击", "sfx", "wav"),
    ("click-double", "双击", "点击", "sfx", "wav"),
    ("type-key", "敲键", "打字", "sfx", "wav"),
    ("type-enter", "回车", "打字", "sfx", "wav"),
    ("type-backspace", "退格", "打字", "sfx", "wav"),
    ("select-confirm", "确认", "选中", "sfx", "wav"),
    ("select-hover", "悬停", "选中", "sfx", "wav"),
    ("select-toggle-on", "开启", "选中", "sfx", "wav"),
    ("select-toggle-off", "关闭", "选中", "sfx", "wav"),
    ("select-drag", "框选", "选中", "sfx", "wav"),
    ("whoosh-short", "短扫", "转场", "sfx", "wav"),
    ("whoosh-mid", "中扫", "转场", "sfx", "wav"),
    ("whoosh-long", "长扫", "转场", "sfx", "wav"),
    ("whoosh-reverse-in", "吸入", "转场", "sfx", "wav"),
];

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AudioLibraryTrack {
    pub id: String,
    pub name: String,
    pub category: String,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ImportedAudioTrack {
    /// Path relative to the project directory, e.g. `assets/audio/<file>`.
    pub path: String,
    pub name: String,
    pub duration: f64,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedSfxResult {
    pub track: ImportedAudioTrack,
    pub cue_count: u32,
    pub warnings: Vec<String>,
    pub peak_dbfs: f64,
}

#[tauri::command]
#[specta::specta]
pub fn list_audio_library() -> Vec<AudioLibraryTrack> {
    AUDIO_LIBRARY
        .iter()
        .map(|(id, name, category, _, _)| AudioLibraryTrack {
            id: (*id).to_string(),
            name: (*name).to_string(),
            category: (*category).to_string(),
        })
        .collect()
}

fn probe_duration(path: &std::path::Path) -> f64 {
    get_media_duration(path)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0)
}

#[tauri::command]
#[specta::specta]
#[tracing::instrument(skip(app, editor_instance))]
pub async fn add_audio_library_track(
    app: AppHandle,
    editor_instance: WindowEditorInstance,
    id: String,
) -> Result<ImportedAudioTrack, String> {
    let (_, name, _, folder, ext) = AUDIO_LIBRARY
        .iter()
        .find(|(track_id, _, _, _, _)| *track_id == id)
        .ok_or_else(|| format!("Unknown library track: {id}"))?;
    let name = (*name).to_string();
    let folder = *folder;
    let ext = *ext;

    let source = app
        .path()
        .resolve(
            format!("assets/{folder}/{id}.{ext}"),
            BaseDirectory::Resource,
        )
        .map_err(|e| format!("Failed to resolve bundled track: {e}"))?;

    let project_path = editor_instance.project_path.clone();

    tokio::task::spawn_blocking(move || {
        let audio_dir = project_path.join("assets").join("audio");
        std::fs::create_dir_all(&audio_dir)
            .map_err(|e| format!("Failed to create audio directory: {e}"))?;

        let dest_name = format!("library-{id}.{ext}");
        let dest = audio_dir.join(&dest_name);

        if !dest.exists() {
            std::fs::copy(&source, &dest).map_err(|e| {
                format!(
                    "Failed to copy bundled track from {}: {e}",
                    source.display()
                )
            })?;
        }

        Ok(ImportedAudioTrack {
            path: format!("assets/audio/{dest_name}"),
            name,
            duration: probe_duration(&dest),
        })
    })
    .await
    .map_err(|e| format!("Audio import task failed: {e}"))?
}

pub fn build_sfx_plan_for_project(
    project_path: &std::path::Path,
    config: &ProjectConfiguration,
    preset: SfxMixPreset,
) -> SfxPlan {
    let mut actions = Vec::new();
    let tl = config.timeline.as_ref();
    let total_dur = tl
        .map(cap_project::ai_actions::timeline_duration)
        .filter(|d| *d > 0.2)
        .unwrap_or(8.0);

    let cursor_path = project_path.join("content/segments/segment-0/cursor.json");
    let cursor_alt = project_path.join("content/cursor.json");
    let cursor_data = CursorData::load_from_file(&cursor_path)
        .or_else(|_| CursorData::load_from_file(&cursor_alt))
        .ok();

    if let Some(cd) = cursor_data {
        let mut last_click_sec = -10.0;
        let click_limit = match preset {
            SfxMixPreset::Minimal => 12,
            _ => 120,
        };
        let mut added_clicks = 0;
        for ev in cd.clicks.iter().filter(|c| c.down) {
            let t = ev.time_ms / 1000.0;
            if t < 0.0 || t > total_dur || t - last_click_sec < 0.14 {
                continue;
            }
            if added_clicks >= click_limit {
                break;
            }
            last_click_sec = t;
            added_clicks += 1;
            let kind = if added_clicks % 3 == 0 {
                SfxActionKind::SoftClick
            } else {
                SfxActionKind::Click
            };
            actions.push(SfxAction {
                action: kind,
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
                label: Some("鼠标点击".to_string()),
            });
        }
    }

    if let Some(tl) = tl {
        if preset != SfxMixPreset::Minimal {
            let mut seg_cursor = 0.0;
            for (idx, seg) in tl.segments.iter().enumerate() {
                if idx > 0
                    && let Some(tr) = tl
                        .transitions
                        .iter()
                        .find(|t| t.segment_index as usize == idx)
                {
                    actions.push(SfxAction {
                        action: SfxActionKind::MatchCut,
                        at_sec: Some(seg_cursor),
                        peak_at_sec: Some(seg_cursor),
                        duration_sec: Some(tr.duration.clamp(0.2, 1.4)),
                        pan: None,
                        pan_from: None,
                        pan_to: None,
                        gain_db: None,
                        easing: Some("expo-in-out".to_string()),
                        direction: Some(if idx % 2 == 0 {
                            "rtl".to_string()
                        } else {
                            "ltr".to_string()
                        }),
                        velocity_curve: Vec::new(),
                        key_times_sec: Vec::new(),
                        count: None,
                        text: None,
                        label: Some("片段转场".to_string()),
                    });
                }
                let dur = ((seg.end - seg.start) / seg.timescale.max(0.1)).max(0.0);
                seg_cursor += dur;
            }
        }

        for (i, z) in tl.zoom_segments.iter().enumerate() {
            if preset == SfxMixPreset::Minimal && i % 2 == 1 {
                continue;
            }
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
                label: Some("镜头缩放".to_string()),
            });
        }

        for (i, c3d) in tl.camera3d_segments.iter().enumerate() {
            actions.push(SfxAction {
                action: SfxActionKind::Whoosh,
                at_sec: Some(c3d.start),
                peak_at_sec: Some(c3d.start + 0.24),
                duration_sec: Some(0.75),
                pan: None,
                pan_from: Some(if i % 2 == 0 { -0.35 } else { 0.35 }),
                pan_to: Some(if i % 2 == 0 { 0.35 } else { -0.35 }),
                gain_db: None,
                easing: Some("cubic-in-out".to_string()),
                direction: None,
                velocity_curve: Vec::new(),
                key_times_sec: Vec::new(),
                count: None,
                text: None,
                label: Some("3D 运镜".to_string()),
            });
        }

        let mut select_count = 0usize;
        let max_selects = (actions.len() / 4).max(1).min(8);
        for txt in &tl.text_segments {
            if select_count >= max_selects {
                break;
            }
            if preset == SfxMixPreset::Minimal && select_count >= 2 {
                break;
            }
            select_count += 1;
            actions.push(SfxAction {
                action: SfxActionKind::Select,
                at_sec: None,
                peak_at_sec: Some(txt.start + 0.08),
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
                label: Some("文字定格".to_string()),
            });
        }
    }

    if let Some(kb) = &config.keyboard
        && kb.settings.enabled
        && preset != SfxMixPreset::Minimal
    {
        let mut last_key_sec = -10.0;
        for seg in tl.map(|t| t.keyboard_segments.as_slice()).unwrap_or(&[]) {
            let mut key_times = Vec::new();
            for key in &seg.keys {
                let t = seg.start + key.time_offset as f64;
                if t >= 0.0 && t <= total_dur && t - last_key_sec >= 0.045 {
                    last_key_sec = t;
                    key_times.push(t);
                }
            }
            if !key_times.is_empty() {
                actions.push(SfxAction {
                    action: SfxActionKind::Typing,
                    at_sec: Some(key_times[0]),
                    peak_at_sec: None,
                    duration_sec: None,
                    pan: None,
                    pan_from: None,
                    pan_to: None,
                    gain_db: None,
                    easing: None,
                    direction: None,
                    velocity_curve: Vec::new(),
                    key_times_sec: key_times,
                    count: None,
                    text: None,
                    label: Some("键盘输入".to_string()),
                });
            }
        }
    }

    actions.sort_by(|a, b| {
        let ta = a.at_sec.or(a.peak_at_sec).unwrap_or(0.0);
        let tb = b.at_sec.or(b.peak_at_sec).unwrap_or(0.0);
        ta.total_cmp(&tb)
    });

    SfxPlan {
        duration_sec: total_dur,
        seed: 42,
        preset,
        actions,
    }
}

#[tauri::command]
#[specta::specta]
pub async fn generate_project_sfx(
    editor_instance: WindowEditorInstance,
    preset: String,
) -> Result<GeneratedSfxResult, String> {
    let mix_preset = match preset.as_str() {
        "demo" => SfxMixPreset::Demo,
        "minimal" => SfxMixPreset::Minimal,
        _ => SfxMixPreset::Narration,
    };
    let project_path = editor_instance.project_path.clone();

    tokio::task::spawn_blocking(move || {
        let config = ProjectConfiguration::load(&project_path)
            .map_err(|e| format!("无法读取工程配置：{e}"))?;
        let plan = build_sfx_plan_for_project(&project_path, &config, mix_preset);
        let cue_count = plan.actions.len();
        if cue_count == 0 {
            return Err("当前时间线暂无可配音的点击、按键、缩放或转场事件。".to_string());
        }

        let audio_dir = project_path.join("assets").join("audio");
        std::fs::create_dir_all(&audio_dir).map_err(|e| format!("无法创建音效目录：{e}"))?;

        let preset_slug = match mix_preset {
            SfxMixPreset::Narration => "narration",
            SfxMixPreset::Demo => "demo",
            SfxMixPreset::Minimal => "minimal",
        };
        let dest_name = format!(
            "auto-sfx-{preset_slug}-{}.wav",
            uuid::Uuid::new_v4().simple()
        );
        let dest = audio_dir.join(&dest_name);
        let report: SfxRenderReport = render_sfx_to_wav(&plan, &dest)?;

        let label = match mix_preset {
            SfxMixPreset::Narration => "智能音效 · 人声讲解",
            SfxMixPreset::Demo => "智能音效 · 纯演示",
            SfxMixPreset::Minimal => "智能音效 · 极简",
        };

        Ok(GeneratedSfxResult {
            track: ImportedAudioTrack {
                path: format!("assets/audio/{dest_name}"),
                name: label.to_string(),
                duration: plan.duration_sec,
            },
            cue_count: report.cues.len() as u32,
            warnings: report.warnings,
            peak_dbfs: report.peak_dbfs_before_limiter,
        })
    })
    .await
    .map_err(|e| format!("生成智能音效失败：{e}"))?
}

#[tauri::command]
#[specta::specta]
#[tracing::instrument(skip(editor_instance))]
pub async fn import_audio_track_file(
    editor_instance: WindowEditorInstance,
    source_path: String,
) -> Result<ImportedAudioTrack, String> {
    let source = PathBuf::from(&source_path);

    let extension = source
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
        .ok_or_else(|| "Audio file has no extension".to_string())?;

    if !AUDIO_IMPORT_EXTENSIONS.contains(&extension.as_str()) {
        return Err(format!("Unsupported audio format: .{extension}"));
    }

    let display_name = source
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("Audio")
        .to_string();

    let project_path = editor_instance.project_path.clone();

    tokio::task::spawn_blocking(move || {
        if !source.exists() {
            return Err(format!("Audio file not found: {}", source.display()));
        }

        let audio_dir = project_path.join("assets").join("audio");
        std::fs::create_dir_all(&audio_dir)
            .map_err(|e| format!("Failed to create audio directory: {e}"))?;

        let dest_name = format!("{}.{extension}", uuid::Uuid::new_v4());
        let dest = audio_dir.join(&dest_name);
        std::fs::copy(&source, &dest).map_err(|e| format!("Failed to copy audio file: {e}"))?;

        Ok(ImportedAudioTrack {
            path: format!("assets/audio/{dest_name}"),
            name: display_name,
            duration: probe_duration(&dest),
        })
    })
    .await
    .map_err(|e| format!("Audio import task failed: {e}"))?
}
