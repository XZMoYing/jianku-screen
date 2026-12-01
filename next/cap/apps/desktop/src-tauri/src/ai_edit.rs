use cap_project::{
    BackgroundSource, Camera3DProperties, Camera3DSegment, ClipTransition, ClipTransitionType,
    GlideDirection, KeyboardData, ProjectConfiguration, TextSegment, TimelineConfiguration,
    TimelineSegment, XY, ZoomMode, ZoomSegment,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::process::Command;

pub const DEFAULT_AI_EDIT_ENDPOINT: &str = "https://api.deepseek.com/v1/chat/completions";
pub const DEFAULT_AI_EDIT_MODEL: &str = "deepseek-chat";

#[derive(Debug, Serialize, Deserialize, Type, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum AiCliAgentKind {
    #[default]
    Codex,
    Claude,
}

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
    #[serde(default)]
    pub cli_agent: AiCliAgentKind,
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

impl Default for AiEditSettings {
    fn default() -> Self {
        Self {
            mode: default_ai_edit_mode(),
            api_endpoint: default_ai_edit_endpoint(),
            api_key: String::new(),
            api_model: default_ai_edit_model(),
            cli_agent: AiCliAgentKind::Codex,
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
    pub codex_path: Option<String>,
    pub claude_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Type, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiEditBookmarkHint {
    pub label: String,
    pub time: f64,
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
pub struct AiEditExecutionResult {
    pub summary: String,
    pub applied_actions: Vec<String>,
    pub updated_config: ProjectConfiguration,
    pub changed: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AiEditPlan {
    #[serde(default)]
    summary: String,
    #[serde(default)]
    actions: Vec<AiEditAction>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum AiEditAction {
    DeleteRange {
        start: f64,
        end: f64,
    },
    SetSpeed {
        #[serde(default)]
        segment_index: Option<usize>,
        speed: f64,
    },
    AddZoom {
        start: f64,
        end: f64,
        #[serde(default = "default_zoom_amount")]
        amount: f64,
        #[serde(default)]
        mode: Option<String>,
        #[serde(default)]
        x: Option<f32>,
        #[serde(default)]
        y: Option<f32>,
    },
    ClearZooms,
    AddCamera3d {
        start: f64,
        end: f64,
        #[serde(default = "default_tilt_x")]
        tilt_x: f64,
        #[serde(default = "default_tilt_y")]
        tilt_y: f64,
        #[serde(default = "default_3d_zoom")]
        zoom: f64,
    },
    ClearCamera3d,
    AddText {
        start: f64,
        end: f64,
        content: String,
        #[serde(default)]
        font_size: Option<f32>,
        #[serde(default)]
        color: Option<String>,
        #[serde(default)]
        center_x: Option<f64>,
        #[serde(default)]
        center_y: Option<f64>,
    },
    SetTransition {
        #[serde(default)]
        segment_index: Option<usize>,
        #[serde(default = "default_transition_kind")]
        kind: String,
        #[serde(default = "default_transition_duration")]
        duration: f64,
    },
    UpdateKeyboard {
        #[serde(default)]
        enabled: Option<bool>,
        #[serde(default)]
        preset: Option<String>,
        #[serde(default)]
        spring_curve: Option<String>,
        #[serde(default)]
        size: Option<u32>,
        #[serde(default)]
        max_width: Option<u32>,
        #[serde(default)]
        linger_duration: Option<f32>,
        #[serde(default)]
        position: Option<String>,
    },
    UpdateBackground {
        #[serde(default)]
        padding: Option<f64>,
        #[serde(default)]
        rounding: Option<f64>,
        #[serde(default)]
        shadow: Option<f32>,
        #[serde(default)]
        color_hex: Option<String>,
        #[serde(default)]
        gradient_from: Option<String>,
        #[serde(default)]
        gradient_to: Option<String>,
        #[serde(default)]
        gradient_angle: Option<u16>,
    },
    UpdateAudio {
        #[serde(default)]
        mute: Option<bool>,
        #[serde(default)]
        improve: Option<bool>,
        #[serde(default)]
        auto_level: Option<bool>,
        #[serde(default)]
        mic_volume_db: Option<f32>,
        #[serde(default)]
        system_volume_db: Option<f32>,
    },
    UpdateCursor {
        #[serde(default)]
        hide: Option<bool>,
        #[serde(default)]
        hide_when_idle: Option<bool>,
        #[serde(default)]
        size: Option<u32>,
    },
    UpdateCaptions {
        #[serde(default)]
        enabled: Option<bool>,
        #[serde(default)]
        position: Option<String>,
        #[serde(default)]
        size: Option<u32>,
        #[serde(default)]
        active_word_highlight: Option<bool>,
    },
    RemoveLongPauses {
        #[serde(default = "default_min_pause")]
        min_pause_secs: f64,
        #[serde(default = "default_keep_padding")]
        keep_padding_secs: f64,
    },
    ZoomOnBookmarks {
        #[serde(default = "default_bookmark_zoom_duration")]
        duration: f64,
        #[serde(default = "default_zoom_amount")]
        amount: f64,
    },
}

fn default_zoom_amount() -> f64 {
    1.8
}
fn default_tilt_x() -> f64 {
    -6.0
}
fn default_tilt_y() -> f64 {
    10.0
}
fn default_3d_zoom() -> f64 {
    2.1
}
fn default_transition_kind() -> String {
    "cross-fade".to_string()
}
fn default_transition_duration() -> f64 {
    0.4
}
fn default_min_pause() -> f64 {
    1.2
}
fn default_keep_padding() -> f64 {
    0.22
}
fn default_bookmark_zoom_duration() -> f64 {
    2.6
}

fn candidate_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path_var) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path_var));
    }
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".jianku/bin"));
        dirs.push(home.join(".local/bin"));
        dirs.push(home.join(".npm-global/bin"));
        dirs.push(home.join(".bun/bin"));
        dirs.push(home.join(".volta/bin"));
        dirs.push(home.join(".cargo/bin"));
        let nvm_versions = home.join(".nvm/versions/node");
        if let Ok(entries) = std::fs::read_dir(nvm_versions) {
            for entry in entries.flatten() {
                let bin = entry.path().join("bin");
                if bin.is_dir() {
                    dirs.push(bin);
                }
            }
        }
    }
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));
    dirs.push(PathBuf::from("/usr/bin"));
    dirs.push(PathBuf::from("/bin"));
    dirs
}

fn find_executable(name: &str) -> Option<String> {
    for dir in candidate_search_dirs() {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    None
}

fn build_extended_path() -> String {
    let mut seen = std::collections::HashSet::new();
    let mut parts = Vec::new();
    for dir in candidate_search_dirs() {
        let s = dir.to_string_lossy().to_string();
        if !s.is_empty() && seen.insert(s.clone()) {
            parts.push(s);
        }
    }
    parts.join(":")
}

#[tauri::command]
#[specta::specta]
pub fn get_ai_edit_environment() -> AiEditEnvironment {
    let status = cap_cli_install::status().ok();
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
        codex_path: find_executable("codex"),
        claude_path: find_executable("claude"),
    }
}

#[tauri::command]
#[specta::specta]
pub fn load_project_config_from_disk(project_path: String) -> Result<ProjectConfiguration, String> {
    let path = PathBuf::from(&project_path);
    ProjectConfiguration::load(&path)
        .map_err(|e| format!("无法读取磁盘上的工程配置（project-config.json）：{e}"))
}

fn timeline_duration(timeline: &TimelineConfiguration) -> f64 {
    timeline
        .segments
        .iter()
        .map(|s| ((s.end - s.start) / s.timescale.max(0.1)).max(0.0))
        .sum()
}

fn ensure_timeline(config: &mut ProjectConfiguration) -> &mut TimelineConfiguration {
    config
        .timeline
        .get_or_insert_with(|| TimelineConfiguration {
            segments: Vec::new(),
            main_track_gaps: Default::default(),
            transitions: Vec::new(),
            zoom_segments: Vec::new(),
            scene_segments: Vec::new(),
            mask_segments: Vec::new(),
            text_segments: Vec::new(),
            caption_segments: Vec::new(),
            keyboard_segments: Vec::new(),
            audio_segments: Vec::new(),
            style_segments: Vec::new(),
            image_segments: Vec::new(),
            shape_segments: Vec::new(),
            camera3d_segments: Vec::new(),
        })
}

fn parse_hex_rgb(hex: &str) -> Option<[u16; 3]> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return None;
    }
    let r = u16::from_str_radix(&clean[0..2], 16).ok()?;
    let g = u16::from_str_radix(&clean[2..4], 16).ok()?;
    let b = u16::from_str_radix(&clean[4..6], 16).ok()?;
    Some([r, g, b])
}

fn delete_timeline_range(
    segments: &mut Vec<TimelineSegment>,
    range_start: f64,
    range_end: f64,
) -> bool {
    if !range_start.is_finite() || !range_end.is_finite() || range_end <= range_start + 0.05 {
        return false;
    }
    let mut cursor = 0.0;
    let mut next = Vec::with_capacity(segments.len() + 1);
    let mut changed = false;

    for seg in segments.iter() {
        let scale = seg.timescale.max(0.1);
        let dur = ((seg.end - seg.start) / scale).max(0.0);
        let seg_start = cursor;
        let seg_end = cursor + dur;
        cursor = seg_end;

        if range_end <= seg_start || range_start >= seg_end {
            next.push(seg.clone());
            continue;
        }
        changed = true;

        // Keep left portion if substantial
        if range_start > seg_start + 0.08 {
            let mut left = seg.clone();
            left.end = (seg.start + (range_start - seg_start) * scale).min(seg.end);
            if left.end - left.start > 0.05 {
                next.push(left);
            }
        }
        // Keep right portion if substantial
        if range_end < seg_end - 0.08 {
            let mut right = seg.clone();
            right.id = None;
            right.start = (seg.start + (range_end - seg_start) * scale).max(seg.start);
            if right.end - right.start > 0.05 {
                next.push(right);
            }
        }
    }

    if changed && !next.is_empty() {
        *segments = next;
        true
    } else {
        false
    }
}

fn apply_actions(
    config: &mut ProjectConfiguration,
    actions: Vec<AiEditAction>,
    bookmarks: &[AiEditBookmarkHint],
) -> Vec<String> {
    let mut applied = Vec::new();

    for action in actions {
        match action {
            AiEditAction::DeleteRange { start, end } => {
                let tl = ensure_timeline(config);
                if delete_timeline_range(&mut tl.segments, start, end) {
                    applied.push(format!("裁剪时间段 {start:.1}s–{end:.1}s"));
                }
            }
            AiEditAction::SetSpeed {
                segment_index,
                speed,
            } => {
                let clamped = speed.clamp(0.5, 3.0);
                let tl = ensure_timeline(config);
                if let Some(idx) = segment_index {
                    if let Some(seg) = tl.segments.get_mut(idx) {
                        seg.timescale = clamped;
                        applied.push(format!("片段 {} 调速为 {:.2}x", idx + 1, clamped));
                    }
                } else if !tl.segments.is_empty() {
                    for seg in &mut tl.segments {
                        seg.timescale = clamped;
                    }
                    applied.push(format!("全部片段调速为 {:.2}x", clamped));
                }
            }
            AiEditAction::AddZoom {
                start,
                end,
                amount,
                mode,
                x,
                y,
            } => {
                let tl = ensure_timeline(config);
                let total = timeline_duration(tl).max(1.0);
                let s = start.clamp(0.0, (total - 0.25).max(0.0));
                let e = end.clamp(s + 0.25, total);
                if e > s + 0.1 {
                    let zoom_mode = match mode.as_deref() {
                        Some("manual") => ZoomMode::Manual {
                            x: x.unwrap_or(0.5).clamp(0.0, 1.0),
                            y: y.unwrap_or(0.5).clamp(0.0, 1.0),
                        },
                        _ => ZoomMode::Auto,
                    };
                    let amt = amount.clamp(1.15, 3.5);
                    tl.zoom_segments.push(ZoomSegment {
                        start: s,
                        end: e,
                        attachment: None,
                        source_slices: Vec::new(),
                        amount: amt,
                        mode: zoom_mode,
                        glide_direction: GlideDirection::default(),
                        glide_speed: 0.5,
                        instant_animation: false,
                        edge_snap_ratio: 0.25,
                        easing: Default::default(),
                    });
                    tl.zoom_segments.sort_by(|a, b| a.start.total_cmp(&b.start));
                    applied.push(format!("添加缩放片段 {s:.1}s–{e:.1}s（{amt:.1}x）"));
                }
            }
            AiEditAction::ClearZooms => {
                let tl = ensure_timeline(config);
                if !tl.zoom_segments.is_empty() {
                    let count = tl.zoom_segments.len();
                    tl.zoom_segments.clear();
                    applied.push(format!("清空 {count} 个缩放片段"));
                }
            }
            AiEditAction::AddCamera3d {
                start,
                end,
                tilt_x,
                tilt_y,
                zoom,
            } => {
                let tl = ensure_timeline(config);
                let total = timeline_duration(tl).max(1.0);
                let s = start.clamp(0.0, (total - 0.4).max(0.0));
                let e = end.clamp(s + 0.4, total);
                if e > s + 0.2 {
                    tl.camera3d_segments.push(Camera3DSegment {
                        start: s,
                        end: e,
                        attachment: None,
                        enabled: true,
                        properties: Camera3DProperties {
                            tilt_x: tilt_x.clamp(-30.0, 30.0),
                            tilt_y: tilt_y.clamp(-30.0, 30.0),
                            zoom: zoom.clamp(1.2, 3.5),
                            ..Default::default()
                        },
                        blur: Default::default(),
                        tracks: Default::default(),
                        transition_in: 0.45,
                        transition_out: 0.45,
                        join_duration: Some(0.75),
                    });
                    tl.camera3d_segments
                        .sort_by(|a, b| a.start.total_cmp(&b.start));
                    applied.push(format!("添加 3D 运镜片段 {s:.1}s–{e:.1}s"));
                }
            }
            AiEditAction::ClearCamera3d => {
                let tl = ensure_timeline(config);
                if !tl.camera3d_segments.is_empty() {
                    let count = tl.camera3d_segments.len();
                    tl.camera3d_segments.clear();
                    applied.push(format!("清空 {count} 个 3D 运镜片段"));
                }
            }
            AiEditAction::AddText {
                start,
                end,
                content,
                font_size,
                color,
                center_x,
                center_y,
            } => {
                let text = content.trim();
                if text.is_empty() {
                    continue;
                }
                let tl = ensure_timeline(config);
                let total = timeline_duration(tl).max(1.0);
                let s = start.clamp(0.0, (total - 0.4).max(0.0));
                let e = end.clamp(s + 0.4, total);
                let seg = TextSegment {
                    start: s,
                    end: e,
                    attachment: None,
                    track: 0,
                    enabled: true,
                    content: text.to_string(),
                    center: XY::new(
                        center_x.unwrap_or(0.5).clamp(0.1, 0.9),
                        center_y.unwrap_or(0.18).clamp(0.1, 0.9),
                    ),
                    size: XY::new(0.45, 0.16),
                    font_family: "System Sans-Serif".to_string(),
                    font_size: font_size.unwrap_or(48.0).clamp(16.0, 140.0),
                    font_weight: 700.0,
                    italic: false,
                    color: color.unwrap_or_else(|| "#FFFFFF".to_string()),
                    background_color: Some("#141518".to_string()),
                    background_style: Default::default(),
                    uppercase: false,
                    stroke_width: 0.0,
                    stroke_color: "#000000".to_string(),
                    gradient_color: None,
                    glow: 0.0,
                    fade_duration: 0.2,
                    align: Default::default(),
                    letter_spacing: 0.0,
                    line_height: 1.2,
                    opacity: 1.0,
                    shadow: 0.35,
                    animation_in: Default::default(),
                    animation_out: Default::default(),
                    animation_in_duration: 0.25,
                    animation_out_duration: 0.2,
                    layout: Default::default(),
                    layout_transition: 0.35,
                };
                tl.text_segments.push(seg);
                applied.push(format!("添加标题文字「{text}」（{s:.1}s–{e:.1}s）"));
            }
            AiEditAction::SetTransition {
                segment_index,
                kind,
                duration,
            } => {
                let tl = ensure_timeline(config);
                let trans_kind = ClipTransitionType::from_wire_name(&kind)
                    .unwrap_or(ClipTransitionType::CrossFade);
                let dur = duration.clamp(0.1, 2.0);
                if let Some(idx) = segment_index {
                    if idx >= 1 && idx < tl.segments.len() {
                        tl.transitions.retain(|t| t.segment_index != idx as u32);
                        tl.transitions.push(ClipTransition {
                            segment_index: idx as u32,
                            kind: trans_kind,
                            duration: dur,
                        });
                        applied.push(format!(
                            "在第 {idx} 处片段衔接添加 {} 转场（{dur:.2}s）",
                            trans_kind.wire_name()
                        ));
                    }
                } else if tl.segments.len() >= 2 {
                    tl.transitions.clear();
                    for idx in 1..tl.segments.len() {
                        tl.transitions.push(ClipTransition {
                            segment_index: idx as u32,
                            kind: trans_kind,
                            duration: dur,
                        });
                    }
                    applied.push(format!(
                        "为全部 {} 处片段衔接设置 {} 转场（{dur:.2}s）",
                        tl.segments.len() - 1,
                        trans_kind.wire_name()
                    ));
                }
            }
            AiEditAction::UpdateKeyboard {
                enabled,
                preset,
                spring_curve,
                size,
                max_width,
                linger_duration,
                position,
            } => {
                let kb = config.keyboard.get_or_insert_with(KeyboardData::default);
                if let Some(v) = enabled {
                    kb.settings.enabled = v;
                }
                if let Some(p) = preset {
                    if matches!(
                        p.as_str(),
                        "sapphire-glass"
                            | "pbt-mech"
                            | "mac-scissor"
                            | "leica-alu"
                            | "cream-sa"
                            | "smoked-rgb"
                    ) {
                        kb.settings.preset = p;
                    }
                }
                if let Some(c) = spring_curve {
                    if matches!(c.as_str(), "crisp" | "balanced" | "bouncy") {
                        kb.settings.spring_curve = c;
                    }
                }
                if let Some(s) = size {
                    kb.settings.size = s.clamp(32, 84);
                }
                if let Some(w) = max_width {
                    kb.settings.max_width = w.clamp(280, 900);
                }
                if let Some(l) = linger_duration {
                    kb.settings.linger_duration = l.clamp(0.5, 6.0);
                }
                if let Some(pos) = position {
                    kb.settings.position = pos;
                }
                applied.push(format!(
                    "更新键盘按键显示（预设：{}，动效：{}）",
                    kb.settings.preset, kb.settings.spring_curve
                ));
            }
            AiEditAction::UpdateBackground {
                padding,
                rounding,
                shadow,
                color_hex,
                gradient_from,
                gradient_to,
                gradient_angle,
            } => {
                if let Some(p) = padding {
                    config.background.padding = p.clamp(0.0, 40.0);
                }
                if let Some(r) = rounding {
                    config.background.rounding = r.clamp(0.0, 40.0);
                }
                if let Some(s) = shadow {
                    config.background.shadow = s.clamp(0.0, 100.0);
                }
                if let (Some(from_hex), Some(to_hex)) = (&gradient_from, &gradient_to) {
                    if let (Some(from), Some(to)) = (parse_hex_rgb(from_hex), parse_hex_rgb(to_hex))
                    {
                        config.background.source = BackgroundSource::Gradient {
                            from,
                            to,
                            angle: gradient_angle.unwrap_or(135) % 360,
                            noise_intensity: None,
                            noise_scale: None,
                            animated: None,
                            animation_speed: None,
                        };
                    }
                } else if let Some(hex) = &color_hex {
                    if let Some(value) = parse_hex_rgb(hex) {
                        config.background.source = BackgroundSource::Color { value, alpha: 255 };
                    }
                }
                applied.push("更新画面背景、边距与圆角样式".to_string());
            }
            AiEditAction::UpdateAudio {
                mute,
                improve,
                auto_level,
                mic_volume_db,
                system_volume_db,
            } => {
                if let Some(v) = mute {
                    config.audio.mute = v;
                }
                if let Some(v) = improve {
                    config.audio.improve = v;
                }
                if let Some(v) = auto_level {
                    config.audio.auto_level = v;
                }
                if let Some(db) = mic_volume_db {
                    config.audio.mic_volume_db = db.clamp(-30.0, 18.0);
                }
                if let Some(db) = system_volume_db {
                    config.audio.system_volume_db = db.clamp(-30.0, 18.0);
                }
                applied.push("更新人声增强与音频电平配置".to_string());
            }
            AiEditAction::UpdateCursor {
                hide,
                hide_when_idle,
                size,
            } => {
                if let Some(v) = hide {
                    config.cursor.hide = v;
                }
                if let Some(v) = hide_when_idle {
                    config.cursor.hide_when_idle = v;
                }
                if let Some(s) = size {
                    config.cursor.size = s.clamp(40, 260);
                }
                applied.push("更新光标大小与显隐设置".to_string());
            }
            AiEditAction::UpdateCaptions {
                enabled,
                position,
                size,
                active_word_highlight,
            } => {
                if let Some(captions) = &mut config.captions {
                    if let Some(v) = enabled {
                        captions.settings.enabled = v;
                    }
                    if let Some(s) = size {
                        captions.settings.size = s.clamp(12, 96);
                    }
                    if let Some(v) = active_word_highlight {
                        captions.settings.active_word_highlight = v;
                    }
                    if let Some(pos) = position {
                        captions.settings.position = match pos.as_str() {
                            "top-left" | "top-center" | "top-right" | "bottom-left"
                            | "bottom-center" | "bottom-right" => pos,
                            _ => "bottom-center".to_string(),
                        };
                    }
                    applied.push("更新字幕显示与高亮样式".to_string());
                }
            }
            AiEditAction::RemoveLongPauses {
                min_pause_secs,
                keep_padding_secs,
            } => {
                let min_gap = min_pause_secs.clamp(0.5, 10.0);
                let pad = keep_padding_secs.clamp(0.05, 0.6);
                let mut gaps = Vec::new();
                if let Some(tl) = &config.timeline {
                    let mut caps: Vec<(f64, f64)> = tl
                        .caption_segments
                        .iter()
                        .map(|c| (c.start as f64, c.end as f64))
                        .collect();
                    if caps.is_empty() {
                        if let Some(c) = &config.captions {
                            caps = c
                                .segments
                                .iter()
                                .map(|s| (s.start as f64, s.end as f64))
                                .collect();
                        }
                    }
                    caps.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for pair in caps.windows(2) {
                        let gap_start = pair[0].1;
                        let gap_end = pair[1].0;
                        if gap_end - gap_start >= min_gap {
                            let cut_s = gap_start + pad;
                            let cut_e = gap_end - pad;
                            if cut_e - cut_s >= 0.25 {
                                gaps.push((cut_s, cut_e));
                            }
                        }
                    }
                }
                if !gaps.is_empty() {
                    let tl = ensure_timeline(config);
                    let mut cut_count = 0;
                    for (cut_s, cut_e) in gaps.into_iter().rev() {
                        if delete_timeline_range(&mut tl.segments, cut_s, cut_e) {
                            cut_count += 1;
                        }
                    }
                    if cut_count > 0 {
                        applied.push(format!("依据字幕自动精简 {cut_count} 处长停顿"));
                    }
                }
            }
            AiEditAction::ZoomOnBookmarks { duration, amount } => {
                if !bookmarks.is_empty() {
                    let tl = ensure_timeline(config);
                    let total = timeline_duration(tl).max(1.0);
                    let dur = duration.clamp(0.8, 8.0);
                    let amt = amount.clamp(1.2, 3.0);
                    let mut added = 0;
                    for bm in bookmarks {
                        let s = (bm.time - 0.35).clamp(0.0, (total - 0.4).max(0.0));
                        let e = (s + dur).min(total);
                        if e > s + 0.3 {
                            tl.zoom_segments.push(ZoomSegment {
                                start: s,
                                end: e,
                                attachment: None,
                                source_slices: Vec::new(),
                                amount: amt,
                                mode: ZoomMode::Auto,
                                glide_direction: GlideDirection::default(),
                                glide_speed: 0.5,
                                instant_animation: false,
                                edge_snap_ratio: 0.25,
                                easing: Default::default(),
                            });
                            added += 1;
                        }
                    }
                    tl.zoom_segments.sort_by(|a, b| a.start.total_cmp(&b.start));
                    if added > 0 {
                        applied.push(format!("为 {added} 个录制书签自动添加平滑聚焦缩放"));
                    }
                }
            }
        }
    }

    applied
}

fn extract_json_object(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        return Ok(trimmed.to_string());
    }
    if let Some(fence_start) = trimmed.find("```") {
        let after_fence = &trimmed[fence_start + 3..];
        let body_start = after_fence.find('\n').map(|i| i + 1).unwrap_or(0);
        let body = &after_fence[body_start..];
        if let Some(fence_end) = body.find("```") {
            let candidate = body[..fence_end].trim();
            if candidate.starts_with('{') && candidate.ends_with('}') {
                return Ok(candidate.to_string());
            }
        }
    }
    if let (Some(first), Some(last)) = (trimmed.find('{'), trimmed.rfind('}')) {
        if last > first {
            return Ok(trimmed[first..=last].to_string());
        }
    }
    Err("模型未返回可解析的 JSON 剪辑方案，请换一种更明确的指令重试。".to_string())
}

fn build_project_context_json(
    config: &ProjectConfiguration,
    bookmarks: &[AiEditBookmarkHint],
) -> serde_json::Value {
    let tl = config.timeline.as_ref();
    let total_duration = tl.map(timeline_duration).unwrap_or(0.0);
    let segments: Vec<serde_json::Value> = tl
        .map(|t| {
            let mut cursor = 0.0;
            t.segments
                .iter()
                .enumerate()
                .map(|(i, seg)| {
                    let dur = ((seg.end - seg.start) / seg.timescale.max(0.1)).max(0.0);
                    let start = cursor;
                    cursor += dur;
                    serde_json::json!({
                        "index": i,
                        "timelineStart": (start * 100.0).round() / 100.0,
                        "timelineEnd": (cursor * 100.0).round() / 100.0,
                        "timescale": seg.timescale,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let captions_preview: Vec<serde_json::Value> = tl
        .map(|t| {
            t.caption_segments
                .iter()
                .take(40)
                .map(|c| {
                    serde_json::json!({
                        "start": (c.start * 100.0).round() / 100.0,
                        "end": (c.end * 100.0).round() / 100.0,
                        "text": c.text,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    serde_json::json!({
        "totalDurationSecs": (total_duration * 100.0).round() / 100.0,
        "segments": segments,
        "zoomCount": tl.map(|t| t.zoom_segments.len()).unwrap_or(0),
        "camera3dCount": tl.map(|t| t.camera3d_segments.len()).unwrap_or(0),
        "transitionCount": tl.map(|t| t.transitions.len()).unwrap_or(0),
        "bookmarks": bookmarks,
        "captionsSample": captions_preview,
        "keyboard": config.keyboard.as_ref().map(|k| serde_json::json!({
            "enabled": k.settings.enabled,
            "preset": k.settings.preset,
            "springCurve": k.settings.spring_curve,
            "size": k.settings.size,
            "maxWidth": k.settings.max_width,
            "lingerDuration": k.settings.linger_duration,
        })),
        "background": {
            "padding": config.background.padding,
            "rounding": config.background.rounding,
            "shadow": config.background.shadow,
        },
        "audio": {
            "mute": config.audio.mute,
            "improve": config.audio.improve,
            "autoLevel": config.audio.auto_level,
            "micVolumeDb": config.audio.mic_volume_db,
            "systemVolumeDb": config.audio.system_volume_db,
        },
        "cursor": {
            "hide": config.cursor.hide,
            "hideWhenIdle": config.cursor.hide_when_idle,
            "size": config.cursor.size,
        }
    })
}

const AI_EDIT_SYSTEM_PROMPT: &str = r##"你是「简库镜传 Next」内置的 AI 剪辑助手。请根据当前工程状态和用户的自然语言需求，严格输出一个 JSON 对象（不要输出任何解释或代码块以外的内容）：
{
  "summary": "用简洁中文概括本次剪辑操作",
  "actions": [ ... ]
}

可用的 action 类型（字段均使用 snake_case）：
1. {"type":"delete_range","start":0.0,"end":3.0}  // 裁剪时间段（秒）
2. {"type":"set_speed","segment_index":null,"speed":1.25}  // null=全局调速，0.5~3.0
3. {"type":"add_zoom","start":2.0,"end":5.0,"amount":1.8,"mode":"auto"}  // mode 可为 "auto" 或 "manual"（配合 x,y ∈ 0..1）
4. {"type":"clear_zooms"}
5. {"type":"add_camera_3d","start":1.0,"end":4.5,"tilt_x":-6.0,"tilt_y":10.0,"zoom":2.1}
6. {"type":"clear_camera_3d"}
7. {"type":"add_text","start":0.5,"end":3.5,"content":"标题文字","font_size":52,"color":"#FFFFFF","center_x":0.5,"center_y":0.18}
8. {"type":"set_transition","segment_index":null,"kind":"cross-fade","duration":0.4}  // kind: cross-fade | fade-through-black | fade-through-white | push-left | push-right | wipe-left | zoom
9. {"type":"update_keyboard","enabled":true,"preset":"sapphire-glass","spring_curve":"bouncy","size":45,"max_width":600,"linger_duration":3.0}  // preset: sapphire-glass | pbt-mech | mac-scissor | leica-alu | cream-sa | smoked-rgb; spring_curve: crisp | balanced | bouncy
10. {"type":"update_background","padding":12.0,"rounding":16.0,"shadow":50.0,"gradient_from":"#16181D","gradient_to":"#262B35","gradient_angle":135}  // 或 color_hex:"#181A1F"
11. {"type":"update_audio","improve":true,"auto_level":true,"mic_volume_db":2.0}
12. {"type":"update_cursor","hide":false,"hide_when_idle":true,"size":115}
13. {"type":"update_captions","enabled":true,"position":"bottom-center","size":32,"active_word_highlight":true}
14. {"type":"remove_long_pauses","min_pause_secs":1.2,"keep_padding_secs":0.22}
15. {"type":"zoom_on_bookmarks","duration":2.6,"amount":1.85}

规则：
- 所有时间戳必须在 0..totalDurationSecs 之间且 start < end。
- 只生成用户明确要求或高度相关的动作，不要无故清空现有素材。
- 如果需求无法通过现有动作完成，actions 返回空数组并在 summary 说明原因。"##;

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

    let applied_actions = apply_actions(&mut config, plan.actions, &request.bookmarks);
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
    Err("未找到内置的 jianku / cap-cli 命令行工具。".to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn run_ai_edit_with_cli_agent(
    project_path: String,
    instruction: String,
    agent: AiCliAgentKind,
) -> Result<AiEditExecutionResult, String> {
    let instruction = instruction.trim();
    if instruction.is_empty() {
        return Err("请输入剪辑指令。".to_string());
    }

    let cli_bin = resolve_cli_binary()?;
    let (agent_name, agent_bin) = match agent {
        AiCliAgentKind::Codex => (
            "Codex",
            find_executable("codex")
                .ok_or_else(|| "未检测到本地 codex 命令，请先安装或改用 API 模式。".to_string())?,
        ),
        AiCliAgentKind::Claude => (
            "Claude Code",
            find_executable("claude").ok_or_else(|| {
                "未检测到本地 claude 命令，请先安装 Claude Code 或改用 API 模式。".to_string()
            })?,
        ),
    };

    let proj_dir = PathBuf::from(&project_path);
    let config_file = proj_dir.join("project-config.json");
    let backup_bytes = std::fs::read(&config_file).ok();
    let before_config =
        ProjectConfiguration::load(&proj_dir).map_err(|e| format!("无法读取当前工程配置：{e}"))?;
    let before_json =
        serde_json::to_string(&before_config).map_err(|e| format!("配置序列化失败：{e}"))?;

    let prompt = format!(
        "你是简库镜传 Next 的本地 CLI 剪辑助手。只能操作这一个工程目录：{project_path}\n\
请使用命令行工具 \"{cli_bin}\" 完成用户的剪辑需求：\n\
1. 先运行 `\"{cli_bin}\" project inspect \"{project_path}\" --json` 或 `\"{cli_bin}\" project config get \"{project_path}\" --json` 查看当前时间线与配置。\n\
2. 构造合法完整的 camelCase ProjectConfiguration JSON，通过 `\"{cli_bin}\" project config set \"{project_path}\" --settings-json '<JSON>' --json` 写回（不要丢失原有字段）。\n\
3. 运行 `\"{cli_bin}\" project validate \"{project_path}\" --json` 确认工程完整有效。\n\
4. 不要修改工程目录外的任何文件，最后用简洁中文汇报你改了哪些项。\n\n\
用户需求：{instruction}"
    );

    let mut cmd = Command::new(&agent_bin);
    cmd.env("PATH", build_extended_path());
    cmd.current_dir(&proj_dir);
    match agent {
        AiCliAgentKind::Codex => {
            cmd.arg("exec")
                .arg("--skip-git-repo-check")
                .arg("--full-auto")
                .arg(&prompt);
        }
        AiCliAgentKind::Claude => {
            cmd.arg("-p")
                .arg(&prompt)
                .arg("--permission-mode")
                .arg("acceptEdits");
        }
    }

    let output = tokio::time::timeout(Duration::from_secs(120), cmd.output())
        .await
        .map_err(|_| format!("{agent_name} CLI 执行超时（超过 120 秒），已中止。"))?
        .map_err(|e| format!("启动 {agent_name} CLI 失败：{e}"))?;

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
        format!("{agent_name} 已通过 CLI 更新当前工程配置")
    } else {
        format!("{agent_name} 执行完成，未改动工程配置")
    };

    let applied_actions = if changed {
        vec![format!(
            "已通过 {agent_name} + 简库 CLI 写入工程配置并校验通过"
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> ProjectConfiguration {
        let mut cfg = ProjectConfiguration::default();
        let seg1: TimelineSegment = serde_json::from_value(serde_json::json!({
            "id": "seg-1",
            "recordingSegment": 0,
            "start": 0.0,
            "end": 10.0,
            "timescale": 1.0
        }))
        .unwrap();
        let seg2: TimelineSegment = serde_json::from_value(serde_json::json!({
            "id": "seg-2",
            "recordingSegment": 0,
            "start": 10.0,
            "end": 20.0,
            "timescale": 1.0
        }))
        .unwrap();
        cfg.timeline = Some(TimelineConfiguration {
            segments: vec![seg1, seg2],
            main_track_gaps: Default::default(),
            transitions: Vec::new(),
            zoom_segments: Vec::new(),
            scene_segments: Vec::new(),
            mask_segments: Vec::new(),
            text_segments: Vec::new(),
            caption_segments: Vec::new(),
            keyboard_segments: Vec::new(),
            audio_segments: Vec::new(),
            style_segments: Vec::new(),
            image_segments: Vec::new(),
            shape_segments: Vec::new(),
            camera3d_segments: Vec::new(),
        });
        cfg
    }

    #[test]
    fn extract_json_handles_fenced_markdown() {
        let raw = "好的，方案如下：\n```json\n{\"summary\":\"测试\",\"actions\":[]}\n```";
        let extracted = extract_json_object(raw).unwrap();
        assert_eq!(extracted, "{\"summary\":\"测试\",\"actions\":[]}");
    }

    #[test]
    fn apply_actions_updates_timeline_keyboard_transitions_and_bookmarks() {
        let mut cfg = sample_config();
        let bookmarks = vec![AiEditBookmarkHint {
            label: "重点".to_string(),
            time: 4.0,
        }];
        let plan: AiEditPlan = serde_json::from_str(
            r#"{
                "summary": "综合精剪",
                "actions": [
                    {"type": "delete_range", "start": 0.0, "end": 2.0},
                    {"type": "set_speed", "speed": 1.25},
                    {"type": "set_transition", "kind": "cross-fade", "duration": 0.4},
                    {"type": "zoom_on_bookmarks", "duration": 2.4, "amount": 2.0},
                    {"type": "update_keyboard", "enabled": true, "preset": "leica-alu", "spring_curve": "bouncy"}
                ]
            }"#,
        )
        .unwrap();

        let applied = apply_actions(&mut cfg, plan.actions, &bookmarks);
        assert_eq!(applied.len(), 5);
        let tl = cfg.timeline.as_ref().unwrap();
        assert_eq!(tl.segments.len(), 2);
        assert!((tl.segments[0].start - 2.0).abs() < 1e-6);
        assert!((tl.segments[0].timescale - 1.25).abs() < 1e-6);
        assert_eq!(tl.transitions.len(), 1);
        assert_eq!(tl.zoom_segments.len(), 1);
        assert_eq!(cfg.keyboard.as_ref().unwrap().settings.preset, "leica-alu");
    }
}
