use crate::{
    BackgroundSource, Camera3DProperties, Camera3DSegment, ClipTransition, ClipTransitionType,
    CursorFollowTagConfig, CursorTrailConfig, CursorTrailStyle, CursorType, GlideDirection,
    KeyboardData, ProjectConfiguration, ShouzhuoCursorTheme, TextSegment, TimelineConfiguration,
    TimelineSegment, XY, ZoomMode, ZoomSegment,
};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Serialize, Deserialize, Type, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiEditBookmarkHint {
    pub label: String,
    pub time: f64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiEditPlan {
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub actions: Vec<AiEditAction>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AiEditAction {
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
        #[serde(default)]
        style: Option<String>,
        #[serde(default)]
        shouzhuo_theme: Option<String>,
        #[serde(default)]
        click_bounce: Option<bool>,
        #[serde(default)]
        trail_style: Option<String>,
        #[serde(default)]
        trail_preset: Option<String>,
        #[serde(default)]
        trail_opacity: Option<f32>,
        #[serde(default)]
        trail_duration_ms: Option<f32>,
        #[serde(default)]
        follow_tag_enabled: Option<bool>,
        #[serde(default)]
        follow_tag_label: Option<String>,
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

pub fn timeline_duration(timeline: &TimelineConfiguration) -> f64 {
    timeline
        .segments
        .iter()
        .map(|s| ((s.end - s.start) / s.timescale.max(0.1)).max(0.0))
        .sum()
}

pub fn ensure_timeline(config: &mut ProjectConfiguration) -> &mut TimelineConfiguration {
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

pub fn delete_timeline_range(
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

        if range_start > seg_start + 0.08 {
            let mut left = seg.clone();
            left.end = (seg.start + (range_start - seg_start) * scale).min(seg.end);
            if left.end - left.start > 0.05 {
                next.push(left);
            }
        }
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

pub fn apply_ai_actions(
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
                if let Some(p) = preset
                    && matches!(
                        p.as_str(),
                        "sapphire-glass"
                            | "pbt-mech"
                            | "mac-scissor"
                            | "leica-alu"
                            | "cream-sa"
                            | "smoked-rgb"
                    )
                {
                    kb.settings.preset = p;
                }
                if let Some(c) = spring_curve
                    && matches!(c.as_str(), "crisp" | "balanced" | "bouncy")
                {
                    kb.settings.spring_curve = c;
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
                } else if let Some(hex) = &color_hex
                    && let Some(value) = parse_hex_rgb(hex)
                {
                    config.background.source = BackgroundSource::Color { value, alpha: 255 };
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
                style,
                shouzhuo_theme,
                click_bounce,
                trail_style,
                trail_preset,
                trail_opacity,
                trail_duration_ms,
                follow_tag_enabled,
                follow_tag_label,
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
                if let Some(st) = style {
                    let next = match st.as_str() {
                        "auto" => Some(CursorType::Auto),
                        "macos" => Some(CursorType::MacOS),
                        "tahoe" => Some(CursorType::MacOSTahoe),
                        "windows" => Some(CursorType::Windows),
                        "circle" => Some(CursorType::Circle),
                        "shouzhuo" => Some(CursorType::Shouzhuo),
                        "fluidSkydive" | "fluid-skydive" | "skydive" => {
                            Some(CursorType::FluidSkydive)
                        }
                        "fluidClassic" | "fluid-classic" => Some(CursorType::FluidClassic),
                        "fluidOsu" | "fluid-osu" | "osu" => Some(CursorType::FluidOsu),
                        "fluidDot" | "fluid-dot" | "dot" => Some(CursorType::FluidDot),
                        _ => None,
                    };
                    if let Some(t) = next {
                        config.cursor.set_cursor_type(t);
                    }
                }
                if let Some(th) = shouzhuo_theme {
                    config.cursor.shouzhuo_theme = match th.as_str() {
                        "claude" => ShouzhuoCursorTheme::Claude,
                        "github" => ShouzhuoCursorTheme::Github,
                        "deepseek" => ShouzhuoCursorTheme::Deepseek,
                        _ => ShouzhuoCursorTheme::Shouzhuo,
                    };
                }
                if let Some(bounce) = click_bounce {
                    config.cursor.click_bounce = bounce;
                }
                if trail_style.is_some()
                    || trail_preset.is_some()
                    || trail_opacity.is_some()
                    || trail_duration_ms.is_some()
                {
                    let mut trail = config
                        .cursor
                        .trail
                        .clone()
                        .unwrap_or_else(CursorTrailConfig::default);
                    if let Some(ts) = trail_style {
                        trail.style = match ts.as_str() {
                            "comet" => CursorTrailStyle::Comet,
                            "neon" => CursorTrailStyle::Neon,
                            "beads" => CursorTrailStyle::Beads,
                            "minimal" => CursorTrailStyle::Minimal,
                            "fluid" => CursorTrailStyle::Fluid,
                            _ => CursorTrailStyle::None,
                        };
                        trail.enabled = trail.style != CursorTrailStyle::None;
                    }
                    if let Some(preset) = trail_preset {
                        trail.preset = preset;
                    }
                    if let Some(op) = trail_opacity {
                        trail.opacity = op.clamp(0.05, 1.0);
                    }
                    if let Some(ms) = trail_duration_ms {
                        trail.duration_ms = ms.clamp(60.0, 600.0);
                    }
                    config.cursor.trail = Some(trail);
                }
                if follow_tag_enabled.is_some() || follow_tag_label.is_some() {
                    let mut tag = config
                        .cursor
                        .follow_tag
                        .clone()
                        .unwrap_or_else(CursorFollowTagConfig::default);
                    if let Some(en) = follow_tag_enabled {
                        tag.enabled = en;
                    }
                    if let Some(label) = follow_tag_label {
                        tag.label = label.chars().take(24).collect();
                    }
                    config.cursor.follow_tag = Some(tag);
                }
                applied.push("更新光标样式、动态与拖尾设置".to_string());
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
                    if caps.is_empty()
                        && let Some(c) = &config.captions
                    {
                        caps = c
                            .segments
                            .iter()
                            .map(|s| (s.start as f64, s.end as f64))
                            .collect();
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

pub fn extract_json_object(raw: &str) -> Result<String, String> {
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
    if let (Some(first), Some(last)) = (trimmed.find('{'), trimmed.rfind('}'))
        && last > first
    {
        return Ok(trimmed[first..=last].to_string());
    }
    Err("模型未返回可解析的 JSON 剪辑方案，请换一种更明确的指令重试。".to_string())
}

pub fn build_project_context_json(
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
            "type": config.cursor.cursor_type(),
            "clickBounce": config.cursor.click_bounce,
            "trail": config.cursor.trail,
            "followTag": config.cursor.follow_tag,
        }
    })
}

pub const AI_EDIT_SYSTEM_PROMPT: &str = r##"你是「简库镜传 Next」内置的 AI 剪辑助手。请根据当前工程状态和用户的自然语言需求，严格输出一个 JSON 对象（不要输出任何解释或代码块以外的内容）：
{
  "summary": "用简洁中文概括本次剪辑操作",
  "actions": [ ... ]
}

可用的 action 类型（字段均使用 snake_case）：
1. {"type":"delete_range","start":0.0,"end":3.0}
2. {"type":"set_speed","segment_index":null,"speed":1.25}
3. {"type":"add_zoom","start":2.0,"end":5.0,"amount":1.8,"mode":"auto"}
4. {"type":"clear_zooms"}
5. {"type":"add_camera_3d","start":1.0,"end":4.5,"tilt_x":-6.0,"tilt_y":10.0,"zoom":2.1}
6. {"type":"clear_camera_3d"}
7. {"type":"add_text","start":0.5,"end":3.5,"content":"标题文字","font_size":52,"color":"#FFFFFF","center_x":0.5,"center_y":0.18}
8. {"type":"set_transition","segment_index":null,"kind":"cross-fade","duration":0.4}
9. {"type":"update_keyboard","enabled":true,"preset":"sapphire-glass","spring_curve":"bouncy","size":45,"max_width":600,"linger_duration":3.0}
10. {"type":"update_background","padding":12.0,"rounding":16.0,"shadow":50.0,"gradient_from":"#16181D","gradient_to":"#262B35","gradient_angle":135}
11. {"type":"update_audio","improve":true,"auto_level":true,"mic_volume_db":2.0}
12. {"type":"update_cursor","hide":false,"hide_when_idle":true,"size":115,"style":"fluidSkydive","shouzhuo_theme":"shouzhuo","click_bounce":true,"trail_style":"comet","trail_preset":"mist","follow_tag_enabled":false,"follow_tag_label":"Cursor"}
    style: auto | macos | tahoe | windows | circle | shouzhuo | fluidSkydive | fluidClassic | fluidOsu | fluidDot
    trail_style: none | comet | neon | beads | minimal | fluid
13. {"type":"update_captions","enabled":true,"position":"bottom-center","size":32,"active_word_highlight":true}
14. {"type":"remove_long_pauses","min_pause_secs":1.2,"keep_padding_secs":0.22}
15. {"type":"zoom_on_bookmarks","duration":2.6,"amount":1.85}

规则：
- 所有时间戳必须在 0..totalDurationSecs 之间且 start < end。
- 只生成用户明确要求或高度相关的动作，不要无故清空现有素材。
- 如果需求无法通过现有动作完成，actions 返回空数组并在 summary 说明原因。"##;

pub fn ai_action_schema_json() -> serde_json::Value {
    serde_json::json!({
        "version": 1,
        "format": "snake_case tagged objects inside {\"summary\": \"...\", \"actions\": [...]}",
        "actions": [
            "delete_range",
            "set_speed",
            "add_zoom",
            "clear_zooms",
            "add_camera_3d",
            "clear_camera_3d",
            "add_text",
            "set_transition",
            "update_keyboard",
            "update_background",
            "update_audio",
            "update_cursor",
            "update_captions",
            "remove_long_pauses",
            "zoom_on_bookmarks"
        ],
        "prompt": AI_EDIT_SYSTEM_PROMPT,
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
    fn apply_ai_actions_updates_cursor_and_timeline() {
        let mut cfg = sample_config();
        let plan: AiEditPlan = serde_json::from_str(
            r#"{
                "summary": "综合精剪",
                "actions": [
                    {"type": "delete_range", "start": 0.0, "end": 2.0},
                    {"type": "update_cursor", "style": "fluidSkydive", "trail_style": "comet", "click_bounce": true, "follow_tag_enabled": true, "follow_tag_label": "Demo"}
                ]
            }"#,
        )
        .unwrap();
        let applied = apply_ai_actions(&mut cfg, plan.actions, &[]);
        assert_eq!(applied.len(), 2);
        assert_eq!(*cfg.cursor.cursor_type(), CursorType::FluidSkydive);
        assert!(cfg.cursor.click_bounce);
        assert_eq!(
            cfg.cursor.trail.as_ref().unwrap().style,
            CursorTrailStyle::Comet
        );
        assert_eq!(cfg.cursor.follow_tag.as_ref().unwrap().label, "Demo");
    }
}
