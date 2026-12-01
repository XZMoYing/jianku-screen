use bytemuck::{Pod, Zeroable};
use cap_project::XY;
use glyphon::{
    Attrs, Buffer, Cache, Color, Family, FontSystem, Metrics, Resolution, Shaping, SwashCache,
    TextArea, TextAtlas, TextBounds, TextRenderer, Viewport, Weight,
};
use log::warn;
use wgpu::{Device, Queue, include_wgsl, util::DeviceExt};

use super::captions::{CaptionOverlayLayout, CaptionPosition};
use crate::{DecodedSegmentFrames, ProjectUniforms, RenderVideoConstants};

const MAX_KEYCAP_INSTANCES: usize = 24;
const MIN_OVERLAY_GAP: f32 = 15.0;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable, Debug, Default)]
struct KeycapInstanceUniform {
    rect: [f32; 4],
    bevel: [f32; 4],
    params: [f32; 4],
    clip_info: [f32; 4],
    skirt_top: [f32; 4],
    skirt_bottom: [f32; 4],
    top_center: [f32; 4],
    top_edge: [f32; 4],
    border_color: [f32; 4],
    glow_color: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable, Debug)]
struct KeycapBatchUniforms {
    screen: [f32; 4],
    items: [KeycapInstanceUniform; MAX_KEYCAP_INSTANCES],
}

impl Default for KeycapBatchUniforms {
    fn default() -> Self {
        Self {
            screen: [0.0; 4],
            items: [KeycapInstanceUniform::default(); MAX_KEYCAP_INSTANCES],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeycapPreset {
    SapphireGlass,
    PbtMech,
    MacScissor,
    LeicaAlu,
    CreamSa,
    SmokedRgb,
}

impl KeycapPreset {
    pub fn from_str(s: &str) -> Self {
        match s {
            "pbt-mech" => Self::PbtMech,
            "mac-scissor" => Self::MacScissor,
            "leica-alu" => Self::LeicaAlu,
            "cream-sa" => Self::CreamSa,
            "smoked-rgb" => Self::SmokedRgb,
            _ => Self::SapphireGlass,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpringCurve {
    Crisp,
    Balanced,
    Bouncy,
}

impl SpringCurve {
    pub fn from_str(s: &str) -> Self {
        match s {
            "crisp" => Self::Crisp,
            "balanced" => Self::Balanced,
            _ => Self::Bouncy,
        }
    }

    fn pop_params(self) -> (f32, f32) {
        match self {
            Self::Crisp => (520.0, 32.0),
            Self::Balanced => (420.0, 23.0),
            Self::Bouncy => (360.0, 16.0),
        }
    }

    fn shift_params(self) -> (f32, f32) {
        match self {
            Self::Crisp => (280.0, 30.0),
            Self::Balanced => (240.0, 25.0),
            Self::Bouncy => (210.0, 20.0),
        }
    }
}

/// Deterministic analytical response of a 1D damped harmonic oscillator
/// moving from `initial` toward `target` with initial velocity `v0`, evaluated at time `t >= 0`.
fn eval_spring(t: f32, initial: f32, target: f32, v0: f32, stiffness: f32, damping: f32) -> f32 {
    if t <= 0.0 {
        return initial;
    }
    let x0 = initial - target;
    let omega_n = stiffness.sqrt();
    let zeta = damping / (2.0 * omega_n);

    let offset = if zeta < 0.999 {
        let omega_d = omega_n * (1.0 - zeta * zeta).sqrt();
        let decay = (-zeta * omega_n * t).exp();
        let b = (v0 + zeta * omega_n * x0) / omega_d;
        decay * (x0 * (omega_d * t).cos() + b * (omega_d * t).sin())
    } else {
        let decay = (-omega_n * t).exp();
        decay * (x0 + (v0 + omega_n * x0) * t)
    };

    target + offset
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyKind {
    Normal,
    Modifier,
    Accent,
}

#[derive(Debug, Clone)]
struct SpawnedKeycap {
    label: String,
    kind: KeyKind,
    width_unit: f32,
    spawn_time: f64,
    expire_time: f64,
    fade_duration: f64,
}

fn classify_key_label(raw: &str, uppercase: bool) -> (String, KeyKind, f32) {
    match raw {
        "⌘" => ("⌘".to_string(), KeyKind::Accent, 1.28),
        "⇧" => ("⇧".to_string(), KeyKind::Modifier, 1.36),
        "⌥" => ("⌥".to_string(), KeyKind::Modifier, 1.22),
        "⌃" => ("⌃".to_string(), KeyKind::Modifier, 1.24),
        "⏎" => ("⏎".to_string(), KeyKind::Accent, 1.48),
        "⌫" | "⌦" => (raw.to_string(), KeyKind::Modifier, 1.38),
        "⇥" => ("⇥".to_string(), KeyKind::Modifier, 1.32),
        "⎋" => ("esc".to_string(), KeyKind::Accent, 1.32),
        "␣" | " " => ("␣".to_string(), KeyKind::Normal, 2.05),
        "↑" | "↓" | "←" | "→" | "⇱" | "⇲" | "⇞" | "⇟" => {
            (raw.to_string(), KeyKind::Modifier, 1.0)
        }
        other => {
            let text = if uppercase {
                other.to_uppercase()
            } else {
                other.to_string()
            };
            let chars = text.chars().count();
            let unit = if chars <= 1 {
                1.0
            } else if chars == 2 {
                1.18
            } else {
                (1.0 + (chars as f32 - 1.0) * 0.26).min(1.9)
            };
            (text, KeyKind::Normal, unit)
        }
    }
}

fn collect_spawned_keycaps(
    current_time: f64,
    segments: &[cap_project::KeyboardTrackSegment],
    settings: &cap_project::KeyboardSettings,
) -> Vec<SpawnedKeycap> {
    let linger = (settings.linger_duration as f64).max(0.1);
    let default_fade = (settings.fade_duration as f64).clamp(0.05, 0.6);
    let mut events = Vec::new();

    for segment in segments {
        // Strictly honor the track segment's [start, end] display window so
        // dragging, trimming, or editing Start/End Time takes effect immediately.
        if segment.end <= segment.start
            || current_time < segment.start
            || current_time >= segment.end
        {
            continue;
        }
        let fade = segment
            .fade_duration_override
            .map(f64::from)
            .unwrap_or(default_fade)
            .clamp(0.05, 0.6);
        let uppercase = segment.uppercase_override.unwrap_or(settings.uppercase);
        let chars: Vec<char> = segment.display_text.chars().collect();
        if chars.is_empty() {
            continue;
        }

        if !segment.keys.is_empty() && segment.keys.len() == chars.len() {
            // Stretching `segment.end` beyond `last_spawn + linger` extends the
            // display tail; shortening `segment.end` strictly caps disappearance.
            let mut last_spawn = segment.start;
            for key in &segment.keys {
                let spawn = segment.start + (key.time_offset / 1000.0).max(0.0);
                if spawn < segment.end && spawn > last_spawn {
                    last_spawn = spawn;
                }
            }
            let segment_tail = (segment.end - last_spawn).max(0.05);
            let effective_linger = linger.max(segment_tail);

            for (idx, key) in segment.keys.iter().enumerate() {
                let spawn = segment.start + (key.time_offset / 1000.0).max(0.0);
                if spawn > current_time || spawn >= segment.end {
                    continue;
                }
                let expire = (spawn + effective_linger).min(segment.end);
                if current_time >= expire {
                    continue;
                }
                let s = chars[idx].to_string();
                let (label, kind, width_unit) = classify_key_label(&s, uppercase);
                events.push(SpawnedKeycap {
                    label,
                    kind,
                    width_unit,
                    spawn_time: spawn,
                    expire_time: expire,
                    fade_duration: fade,
                });
            }
        } else {
            // Combo, manually edited displayText (e.g. "⌘⇧4", "⌘T"), or trimmed
            // single-key segment: anchor strictly to `[segment.start, segment.end]`.
            let base_spawn = segment.start;
            for (idx, ch) in chars.iter().enumerate() {
                if ch.is_whitespace() && chars.len() > 1 {
                    continue;
                }
                let spawn = (base_spawn + (idx as f64) * 0.028).min(segment.end - 0.001);
                if spawn > current_time || spawn >= segment.end {
                    continue;
                }
                let expire = segment.end;
                if current_time >= expire {
                    continue;
                }
                let s = ch.to_string();
                let (label, kind, width_unit) = classify_key_label(&s, uppercase);
                events.push(SpawnedKeycap {
                    label,
                    kind,
                    width_unit,
                    spawn_time: spawn,
                    expire_time: expire,
                    fade_duration: fade,
                });
            }
        }
    }

    events.sort_by(|a, b| a.spawn_time.total_cmp(&b.spawn_time));
    // Keep at most the most recent MAX_KEYCAP_INSTANCES keycaps
    if events.len() > MAX_KEYCAP_INSTANCES {
        let drop_count = events.len() - MAX_KEYCAP_INSTANCES;
        events.drain(0..drop_count);
    }
    events
}

struct KeycapPalette {
    skirt_top: [f32; 4],
    skirt_bottom: [f32; 4],
    top_center: [f32; 4],
    top_edge: [f32; 4],
    border: [f32; 4],
    glow: [f32; 4],
    text_rgba: [u8; 4],
    radius_ratio: f32,
    inset_x_ratio: f32,
    inset_top_ratio: f32,
    inset_bot_ratio: f32,
    dish_strength: f32,
    glow_strength: f32,
    led_indicator: f32,
    border_width: f32,
}

fn palette_for(preset: KeycapPreset, kind: KeyKind) -> KeycapPalette {
    match preset {
        KeycapPreset::SapphireGlass => match kind {
            KeyKind::Accent => KeycapPalette {
                skirt_top: [0.85, 0.24, 0.18, 0.88],
                skirt_bottom: [0.70, 0.16, 0.11, 0.90],
                top_center: [0.87, 0.26, 0.19, 0.90],
                top_edge: [0.76, 0.18, 0.13, 0.88],
                border: [1.0, 1.0, 1.0, 0.42],
                glow: [0.0; 4],
                text_rgba: [255, 252, 250, 255],
                radius_ratio: 0.23,
                inset_x_ratio: 0.065,
                inset_top_ratio: 0.06,
                inset_bot_ratio: 0.13,
                dish_strength: 0.25,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.2,
            },
            _ => KeycapPalette {
                skirt_top: [0.95, 0.96, 0.98, 0.68],
                skirt_bottom: [0.82, 0.85, 0.90, 0.62],
                top_center: [0.99, 0.99, 1.0, 0.82],
                top_edge: [0.92, 0.94, 0.97, 0.72],
                border: [1.0, 1.0, 1.0, 0.65],
                glow: [0.0; 4],
                text_rgba: [20, 23, 31, 255],
                radius_ratio: 0.23,
                inset_x_ratio: 0.065,
                inset_top_ratio: 0.06,
                inset_bot_ratio: 0.13,
                dish_strength: 0.2,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.3,
            },
        },
        KeycapPreset::PbtMech => match kind {
            KeyKind::Accent => KeycapPalette {
                skirt_top: [0.79, 0.22, 0.16, 1.0],
                skirt_bottom: [0.50, 0.11, 0.07, 1.0],
                top_center: [0.83, 0.22, 0.16, 1.0],
                top_edge: [0.92, 0.34, 0.27, 1.0],
                border: [0.18, 0.08, 0.06, 0.55],
                glow: [0.0; 4],
                text_rgba: [255, 249, 247, 255],
                radius_ratio: 0.21,
                inset_x_ratio: 0.09,
                inset_top_ratio: 0.07,
                inset_bot_ratio: 0.19,
                dish_strength: 0.78,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.1,
            },
            KeyKind::Modifier => KeycapPalette {
                skirt_top: [0.60, 0.58, 0.54, 1.0],
                skirt_bottom: [0.38, 0.36, 0.33, 1.0],
                top_center: [0.71, 0.69, 0.65, 1.0],
                top_edge: [0.82, 0.80, 0.76, 1.0],
                border: [0.16, 0.14, 0.11, 0.45],
                glow: [0.0; 4],
                text_rgba: [32, 30, 28, 255],
                radius_ratio: 0.21,
                inset_x_ratio: 0.09,
                inset_top_ratio: 0.07,
                inset_bot_ratio: 0.19,
                dish_strength: 0.78,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.1,
            },
            KeyKind::Normal => KeycapPalette {
                skirt_top: [0.79, 0.77, 0.73, 1.0],
                skirt_bottom: [0.56, 0.53, 0.48, 1.0],
                top_center: [0.90, 0.89, 0.85, 1.0],
                top_edge: [0.98, 0.97, 0.94, 1.0],
                border: [0.18, 0.16, 0.13, 0.42],
                glow: [0.0; 4],
                text_rgba: [37, 35, 32, 255],
                radius_ratio: 0.21,
                inset_x_ratio: 0.09,
                inset_top_ratio: 0.07,
                inset_bot_ratio: 0.19,
                dish_strength: 0.78,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.1,
            },
        },
        KeycapPreset::MacScissor => match kind {
            KeyKind::Accent => KeycapPalette {
                skirt_top: [0.22, 0.23, 0.27, 1.0],
                skirt_bottom: [0.12, 0.13, 0.16, 1.0],
                top_center: [0.17, 0.18, 0.21, 1.0],
                top_edge: [0.12, 0.13, 0.16, 1.0],
                border: [0.0, 0.0, 0.0, 0.38],
                glow: [0.0; 4],
                text_rgba: [247, 248, 250, 255],
                radius_ratio: 0.18,
                inset_x_ratio: 0.055,
                inset_top_ratio: 0.055,
                inset_bot_ratio: 0.11,
                dish_strength: 0.15,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.0,
            },
            _ => KeycapPalette {
                skirt_top: [0.91, 0.92, 0.94, 1.0],
                skirt_bottom: [0.80, 0.82, 0.86, 1.0],
                top_center: [1.0, 1.0, 1.0, 1.0],
                top_edge: [0.95, 0.96, 0.98, 1.0],
                border: [0.0, 0.0, 0.0, 0.26],
                glow: [0.0; 4],
                text_rgba: [28, 30, 36, 255],
                radius_ratio: 0.18,
                inset_x_ratio: 0.055,
                inset_top_ratio: 0.055,
                inset_bot_ratio: 0.11,
                dish_strength: 0.12,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.0,
            },
        },
        KeycapPreset::LeicaAlu => KeycapPalette {
            skirt_top: [0.20, 0.21, 0.24, 1.0],
            skirt_bottom: [0.07, 0.075, 0.09, 1.0],
            top_center: [0.17, 0.18, 0.21, 1.0],
            top_edge: [0.11, 0.12, 0.145, 1.0],
            border: if kind == KeyKind::Accent {
                [0.92, 0.28, 0.22, 0.65]
            } else {
                [1.0, 1.0, 1.0, 0.16]
            },
            glow: [0.0; 4],
            text_rgba: [243, 243, 239, 255],
            radius_ratio: 0.18,
            inset_x_ratio: 0.06,
            inset_top_ratio: 0.055,
            inset_bot_ratio: 0.145,
            dish_strength: 0.22,
            glow_strength: 0.0,
            led_indicator: if kind == KeyKind::Normal { 0.0 } else { 1.0 },
            border_width: 1.1,
        },
        KeycapPreset::CreamSa => match kind {
            KeyKind::Accent => KeycapPalette {
                skirt_top: [0.81, 0.44, 0.25, 1.0],
                skirt_bottom: [0.53, 0.24, 0.11, 1.0],
                top_center: [0.81, 0.42, 0.23, 1.0],
                top_edge: [0.92, 0.55, 0.37, 1.0],
                border: [0.32, 0.18, 0.10, 0.42],
                glow: [0.0; 4],
                text_rgba: [255, 250, 244, 255],
                radius_ratio: 0.26,
                inset_x_ratio: 0.10,
                inset_top_ratio: 0.085,
                inset_bot_ratio: 0.20,
                dish_strength: 0.88,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.1,
            },
            KeyKind::Modifier => KeycapPalette {
                skirt_top: [0.41, 0.33, 0.26, 1.0],
                skirt_bottom: [0.23, 0.17, 0.13, 1.0],
                top_center: [0.35, 0.27, 0.21, 1.0],
                top_edge: [0.50, 0.40, 0.33, 1.0],
                border: [0.16, 0.11, 0.08, 0.48],
                glow: [0.0; 4],
                text_rgba: [251, 243, 230, 255],
                radius_ratio: 0.26,
                inset_x_ratio: 0.10,
                inset_top_ratio: 0.085,
                inset_bot_ratio: 0.20,
                dish_strength: 0.88,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.1,
            },
            KeyKind::Normal => KeycapPalette {
                skirt_top: [0.90, 0.85, 0.76, 1.0],
                skirt_bottom: [0.67, 0.59, 0.47, 1.0],
                top_center: [0.94, 0.90, 0.83, 1.0],
                top_edge: [1.0, 0.99, 0.96, 1.0],
                border: [0.33, 0.25, 0.16, 0.36],
                glow: [0.0; 4],
                text_rgba: [58, 45, 33, 255],
                radius_ratio: 0.26,
                inset_x_ratio: 0.10,
                inset_top_ratio: 0.085,
                inset_bot_ratio: 0.20,
                dish_strength: 0.88,
                glow_strength: 0.0,
                led_indicator: 0.0,
                border_width: 1.1,
            },
        },
        KeycapPreset::SmokedRgb => {
            let is_mod = kind == KeyKind::Modifier;
            KeycapPalette {
                skirt_top: [0.18, 0.20, 0.25, 0.90],
                skirt_bottom: [0.07, 0.08, 0.11, 0.95],
                top_center: [0.22, 0.24, 0.31, 0.76],
                top_edge: [0.10, 0.11, 0.15, 0.88],
                border: if is_mod {
                    [0.51, 0.80, 1.0, 0.32]
                } else {
                    [1.0, 1.0, 1.0, 0.18]
                },
                glow: if is_mod {
                    [0.35, 0.70, 1.0, 0.65]
                } else {
                    [1.0, 0.36, 0.26, 0.65]
                },
                text_rgba: if is_mod {
                    [217, 241, 255, 255]
                } else {
                    [255, 246, 242, 255]
                },
                radius_ratio: 0.21,
                inset_x_ratio: 0.085,
                inset_top_ratio: 0.07,
                inset_bot_ratio: 0.175,
                dish_strength: 0.35,
                glow_strength: 0.85,
                led_indicator: 0.0,
                border_width: 1.1,
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyboardPosition {
    AboveCaptions,
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl KeyboardPosition {
    fn from_str(s: &str) -> Self {
        match s {
            "top-left" => Self::TopLeft,
            "top-center" | "top" => Self::TopCenter,
            "top-right" => Self::TopRight,
            "bottom-left" => Self::BottomLeft,
            "bottom-right" => Self::BottomRight,
            "bottom-center" | "bottom" => Self::BottomCenter,
            _ => Self::AboveCaptions,
        }
    }

    fn y_factor(&self) -> f32 {
        match self {
            Self::TopLeft | Self::TopCenter | Self::TopRight => 0.08,
            Self::AboveCaptions => 0.75,
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight => 0.85,
        }
    }
}

fn shares_caption_lane(
    caption_position: CaptionPosition,
    keyboard_position: KeyboardPosition,
) -> bool {
    matches!(
        (caption_position, keyboard_position),
        (CaptionPosition::TopLeft, KeyboardPosition::TopLeft)
            | (CaptionPosition::TopCenter, KeyboardPosition::TopCenter)
            | (CaptionPosition::TopRight, KeyboardPosition::TopRight)
            | (CaptionPosition::BottomLeft, KeyboardPosition::BottomLeft)
            | (
                CaptionPosition::BottomCenter,
                KeyboardPosition::AboveCaptions
            )
            | (
                CaptionPosition::BottomCenter,
                KeyboardPosition::BottomCenter
            )
            | (CaptionPosition::BottomRight, KeyboardPosition::BottomRight)
    )
}

fn prefers_above_caption(keyboard_position: KeyboardPosition) -> bool {
    matches!(
        keyboard_position,
        KeyboardPosition::AboveCaptions
            | KeyboardPosition::BottomLeft
            | KeyboardPosition::BottomCenter
            | KeyboardPosition::BottomRight
    )
}

fn resolve_keyboard_position(
    keyboard_position: KeyboardPosition,
    caption_layout: Option<CaptionOverlayLayout>,
) -> KeyboardPosition {
    if keyboard_position == KeyboardPosition::AboveCaptions && caption_layout.is_none() {
        KeyboardPosition::BottomCenter
    } else {
        keyboard_position
    }
}

fn resolve_background_top(
    current_top: f32,
    box_height: f32,
    frame_height: f32,
    keyboard_position: KeyboardPosition,
    caption_layout: Option<CaptionOverlayLayout>,
) -> f32 {
    let Some(caption_layout) = caption_layout else {
        return current_top;
    };

    if !shares_caption_lane(caption_layout.position, keyboard_position) {
        return current_top;
    }

    let max_top = (frame_height - box_height).max(0.0);
    let caption_top = caption_layout.rect[1];
    let caption_bottom = caption_layout.rect[1] + caption_layout.rect[3];
    let current_bottom = current_top + box_height;

    if current_bottom + MIN_OVERLAY_GAP <= caption_top
        || current_top >= caption_bottom + MIN_OVERLAY_GAP
    {
        return current_top.clamp(0.0, max_top);
    }

    let above_candidate = caption_top - MIN_OVERLAY_GAP - box_height;
    let below_candidate = caption_bottom + MIN_OVERLAY_GAP;
    let above_valid = above_candidate >= 0.0;
    let below_valid = below_candidate <= max_top;

    let adjusted_top = if prefers_above_caption(keyboard_position) {
        if above_valid {
            above_candidate
        } else if below_valid {
            below_candidate
        } else {
            current_top
        }
    } else if below_valid {
        below_candidate
    } else if above_valid {
        above_candidate
    } else {
        current_top
    };

    adjusted_top.clamp(0.0, max_top)
}

/// Computes the conveyor offset at `current_time` with deterministic spring smoothing
/// whenever recent keys push the row wider than `viewport_width`.
fn compute_conveyor_offset(
    events: &[SpawnedKeycap],
    widths: &[f32],
    gap: f32,
    viewport_width: f32,
    pad_x: f32,
    current_time: f64,
    spring: SpringCurve,
) -> (f32, bool) {
    if events.is_empty() {
        return (0.0, false);
    }
    let total_w = widths.iter().sum::<f32>() + gap * (events.len().saturating_sub(1) as f32);
    let usable_w = (viewport_width - pad_x * 2.0).max(1.0);
    let overflow = total_w > usable_w;
    let target = if !overflow {
        (viewport_width - total_w) * 0.5
    } else {
        viewport_width - pad_x - total_w
    };

    if events.len() <= 1 {
        return (target, overflow);
    }

    // Smoothly interpolate from the pre-arrival conveyor offset using the latest key's age
    let prev_total_w =
        total_w - widths.last().copied().unwrap_or(0.0) - if events.len() > 1 { gap } else { 0.0 };
    let prev_target = if prev_total_w <= usable_w {
        (viewport_width - prev_total_w) * 0.5
    } else {
        viewport_width - pad_x - prev_total_w
    };

    let latest_age = (current_time - events.last().unwrap().spawn_time).max(0.0) as f32;
    let (stiff, damp) = spring.shift_params();
    let offset = eval_spring(latest_age, prev_target, target, 0.0, stiff, damp);
    (offset, overflow)
}

pub struct KeyboardLayer {
    font_system: FontSystem,
    swash_cache: SwashCache,
    text_atlas: TextAtlas,
    text_renderer: TextRenderer,
    text_buffers: Vec<Buffer>,
    viewport: Viewport,
    keycap_pipeline: wgpu::RenderPipeline,
    keycap_bind_group: wgpu::BindGroup,
    keycap_uniform_buffer: wgpu::Buffer,
    keycap_count: u32,
    scissor: Option<[u32; 4]>,
    output_size: (u32, u32),
    has_content: bool,
}

impl KeyboardLayer {
    pub fn new(device: &Device, queue: &Queue) -> Self {
        let font_system = super::new_font_system();
        let glyph_phase = crate::readiness::Phase::start("glyph.keyboard.gpu_resources");
        let swash_cache = SwashCache::new();
        let cache = Cache::new(device);
        let viewport = Viewport::new(device, &cache);
        let mut text_atlas = TextAtlas::new(device, queue, &cache, wgpu::TextureFormat::Rgba8Unorm);
        let text_renderer = TextRenderer::new(
            &mut text_atlas,
            device,
            wgpu::MultisampleState::default(),
            None,
        );
        glyph_phase.finish("returned");

        let batch_uniforms = KeycapBatchUniforms::default();
        let keycap_uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Keyboard Keycap Batch Uniform Buffer"),
            contents: bytemuck::bytes_of(&batch_uniforms),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let keycap_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Keyboard Keycap Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let keycap_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Keyboard Keycap Bind Group"),
            layout: &keycap_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: keycap_uniform_buffer.as_entire_binding(),
            }],
        });

        let keycap_shader = device.create_shader_module(include_wgsl!("../shaders/keycap.wgsl"));

        let keycap_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Keyboard Keycap Pipeline Layout"),
                bind_group_layouts: &[&keycap_bind_group_layout],
                push_constant_ranges: &[],
            });

        let keycap_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Keyboard Keycap Pipeline"),
            layout: Some(&keycap_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &keycap_shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &keycap_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            font_system,
            swash_cache,
            text_atlas,
            text_renderer,
            text_buffers: Vec::new(),
            viewport,
            keycap_pipeline,
            keycap_bind_group,
            keycap_uniform_buffer,
            keycap_count: 0,
            scissor: None,
            output_size: (0, 0),
            has_content: false,
        }
    }

    pub fn prepare(
        &mut self,
        uniforms: &ProjectUniforms,
        _segment_frames: &DecodedSegmentFrames,
        output_size: XY<u32>,
        constants: &RenderVideoConstants,
        caption_layout: Option<CaptionOverlayLayout>,
    ) {
        self.has_content = false;
        self.keycap_count = 0;
        self.scissor = None;
        self.output_size = (output_size.x, output_size.y);

        let Some(keyboard_data) = &uniforms.project.keyboard else {
            return;
        };
        if !keyboard_data.settings.enabled {
            return;
        }
        let Some(timeline) = &uniforms.project.timeline else {
            return;
        };
        if timeline.keyboard_segments.is_empty() {
            return;
        }

        let current_time = uniforms.frame_number as f64 / uniforms.frame_rate as f64;
        let takeover_fade = uniforms.takeover_overlay_fade();
        if takeover_fade <= 0.001 {
            return;
        }

        let settings = &keyboard_data.settings;
        let spawned = collect_spawned_keycaps(current_time, &timeline.keyboard_segments, settings);
        if spawned.is_empty() {
            return;
        }

        let (width, height) = (output_size.x, output_size.y);
        let scale_factor = (height as f32 / 1080.0).max(0.25);
        let key_h = (settings.size.clamp(28, 96) as f32) * scale_factor;
        let gap = key_h * 0.16;
        let pad_x = key_h * 0.28;
        let margin_x = width as f32 * 0.04;
        let max_vp_width = ((settings.max_width.clamp(240, 1200) as f32) * scale_factor)
            .min((width as f32 - margin_x * 2.0).max(key_h * 2.5));

        let preset = KeycapPreset::from_str(&settings.preset);
        let spring = SpringCurve::from_str(&settings.spring_curve);
        let position = KeyboardPosition::from_str(&settings.position);
        let resolved_position = resolve_keyboard_position(position, caption_layout);

        let widths: Vec<f32> = spawned.iter().map(|k| key_h * k.width_unit).collect();
        let (conveyor_offset, has_overflow) = compute_conveyor_offset(
            &spawned,
            &widths,
            gap,
            max_vp_width,
            pad_x,
            current_time,
            spring,
        );

        let vp_left = match resolved_position {
            KeyboardPosition::TopLeft | KeyboardPosition::BottomLeft => margin_x,
            KeyboardPosition::TopRight | KeyboardPosition::BottomRight => {
                (width as f32 - margin_x - max_vp_width).max(0.0)
            }
            _ => ((width as f32 - max_vp_width) * 0.5).max(0.0),
        };
        let vp_right = vp_left + max_vp_width;
        let left_fade_w = if has_overflow {
            (max_vp_width * 0.14).clamp(24.0 * scale_factor, 90.0 * scale_factor)
        } else {
            0.0
        };

        let row_height = key_h * 1.4;
        let center_y = height as f32 * resolved_position.y_factor();
        let max_top = (height as f32 - row_height).max(0.0);
        let base_top = (center_y - row_height * 0.5).clamp(0.0, max_top);
        let row_top = resolve_background_top(
            base_top,
            row_height,
            height as f32,
            position,
            caption_layout,
        );
        let key_base_y = row_top + (row_height - key_h) * 0.5;

        let font_family = match settings.font.as_str() {
            "System Serif" => Family::Serif,
            "System Monospace" => Family::Monospace,
            _ => {
                if preset == KeycapPreset::LeicaAlu {
                    Family::Monospace
                } else {
                    Family::SansSerif
                }
            }
        };
        let weight = if settings.font_weight >= 700 {
            Weight::BOLD
        } else if settings.font_weight >= 500 {
            Weight::MEDIUM
        } else {
            Weight::NORMAL
        };

        let (pop_stiff, pop_damp) = spring.pop_params();
        let mut batch = KeycapBatchUniforms {
            screen: [width as f32, height as f32, 0.0, 0.0],
            items: [KeycapInstanceUniform::default(); MAX_KEYCAP_INSTANCES],
        };

        struct PreparedText {
            buffer_idx: usize,
            left: f32,
            top: f32,
            bounds: TextBounds,
            color: Color,
        }

        self.text_buffers.clear();
        let mut prepared_texts: Vec<PreparedText> = Vec::new();
        let mut cursor_x = 0.0f32;
        let mut instance_count = 0usize;

        for (i, item) in spawned.iter().enumerate() {
            let slot_w = widths[i];
            let slot_x = vp_left + conveyor_offset + cursor_x;
            cursor_x += slot_w + gap;

            // Skip completely scrolled-off left keycaps
            if slot_x + slot_w < vp_left - key_h * 0.5 || slot_x > vp_right + key_h * 0.5 {
                continue;
            }
            if instance_count >= MAX_KEYCAP_INSTANCES {
                break;
            }

            let age = (current_time - item.spawn_time).max(0.0) as f32;
            let lifetime = (item.expire_time - item.spawn_time).max(0.01);
            let effective_fade = item.fade_duration.min(lifetime * 0.45).max(0.0);
            let fade_start = item.expire_time - effective_fade;
            let exit_t = if effective_fade > 0.0 && current_time > fade_start {
                ((current_time - fade_start) / effective_fade).clamp(0.0, 1.0) as f32
            } else if current_time >= item.expire_time {
                1.0
            } else {
                0.0
            };

            // Independent per-key non-linear spring pop-in (scale + Y bounce!)
            let mut scale = eval_spring(age, 0.36, 1.0, 4.6, pop_stiff, pop_damp).clamp(0.2, 1.32);
            let mut y_off = eval_spring(age, key_h * 0.42, 0.0, -key_h * 3.0, pop_stiff, pop_damp);
            let mut alpha = (age / 0.09).clamp(0.0, 1.0);

            // Gentle exit shrink & fade when keycap's own linger ends
            if exit_t > 0.0 {
                let ease = exit_t * exit_t;
                scale *= 1.0 - ease * 0.22;
                y_off += ease * key_h * 0.22;
                alpha *= 1.0 - exit_t;
            }

            alpha = (alpha * takeover_fade).clamp(0.0, 1.0);
            if alpha <= 0.01 {
                continue;
            }

            let draw_w = slot_w * scale;
            let draw_h = key_h * scale;
            let draw_x = slot_x + (slot_w - draw_w) * 0.5;
            let draw_y = key_base_y + (key_h - draw_h) * 0.5 + y_off;

            let pal = palette_for(preset, item.kind);
            batch.items[instance_count] = KeycapInstanceUniform {
                rect: [draw_x, draw_y, draw_w, draw_h],
                bevel: [
                    draw_h * pal.radius_ratio,
                    draw_h * pal.inset_x_ratio,
                    draw_h * pal.inset_top_ratio,
                    draw_h * pal.inset_bot_ratio,
                ],
                params: [
                    alpha,
                    pal.led_indicator,
                    pal.dish_strength,
                    pal.glow_strength,
                ],
                clip_info: [
                    vp_left,
                    vp_right,
                    left_fade_w,
                    pal.border_width * scale_factor,
                ],
                skirt_top: pal.skirt_top,
                skirt_bottom: pal.skirt_bottom,
                top_center: pal.top_center,
                top_edge: pal.top_edge,
                border_color: pal.border,
                glow_color: pal.glow,
            };
            instance_count += 1;

            // Compute left-edge fade alpha for text matching the shader's mask
            let center_x = draw_x + draw_w * 0.5;
            let mask_alpha = if left_fade_w > 0.5 {
                let left_m = ((center_x - vp_left) / left_fade_w).clamp(0.0, 1.0);
                let right_m = ((vp_right - center_x) / (left_fade_w * 0.28)).clamp(0.0, 1.0);
                left_m * right_m
            } else {
                1.0
            };
            let text_alpha = (alpha * mask_alpha).clamp(0.0, 1.0);
            if text_alpha <= 0.02 {
                continue;
            }

            let top_x = draw_x + draw_h * pal.inset_x_ratio;
            let top_y = draw_y + draw_h * pal.inset_top_ratio;
            let top_w = (draw_w - draw_h * pal.inset_x_ratio * 2.0).max(2.0);
            let top_h = (draw_h - draw_h * (pal.inset_top_ratio + pal.inset_bot_ratio)).max(2.0);

            let label_chars = item.label.chars().count();
            let font_ratio = if label_chars > 2 { 0.31 } else { 0.42 };
            let font_size = (draw_h * font_ratio).max(8.0);
            let metrics = Metrics::new(font_size, font_size * 1.15);
            let mut buffer = Buffer::new(&mut self.font_system, metrics);
            buffer.set_size(&mut self.font_system, Some(top_w * 1.4), Some(top_h * 1.4));

            let color = Color::rgba(
                pal.text_rgba[0],
                pal.text_rgba[1],
                pal.text_rgba[2],
                (pal.text_rgba[3] as f32 * text_alpha) as u8,
            );
            let attrs = Attrs::new().family(font_family).weight(weight).color(color);
            buffer.set_text(
                &mut self.font_system,
                &item.label,
                &attrs,
                Shaping::Advanced,
            );

            let mut lw = 0.0f32;
            let mut lh = 0.0f32;
            for run in glyphon::cosmic_text::LayoutRunIter::new(&buffer) {
                lw = lw.max(run.line_w);
                lh = lh.max(run.line_top + run.line_height);
            }
            if lw <= 0.0 {
                lw = font_size * 0.6;
            }
            if lh <= 0.0 {
                lh = font_size * 1.15;
            }

            let text_left = top_x + (top_w - lw) * 0.5;
            let text_top = top_y + (top_h - lh) * 0.5;
            let bounds = TextBounds {
                left: vp_left.max(top_x - 2.0).floor() as i32,
                top: (top_y - 2.0).floor() as i32,
                right: vp_right.min(top_x + top_w + 2.0).ceil() as i32,
                bottom: (top_y + top_h + 2.0).ceil() as i32,
            };

            let buffer_idx = self.text_buffers.len();
            self.text_buffers.push(buffer);
            prepared_texts.push(PreparedText {
                buffer_idx,
                left: text_left,
                top: text_top,
                bounds,
                color,
            });
        }

        if instance_count == 0 {
            return;
        }

        batch.screen[2] = instance_count as f32;
        let device = &constants.device;
        let queue = &constants.queue;

        queue.write_buffer(&self.keycap_uniform_buffer, 0, bytemuck::bytes_of(&batch));
        self.viewport.update(queue, Resolution { width, height });

        let text_areas: Vec<TextArea<'_>> = prepared_texts
            .iter()
            .map(|t| TextArea {
                buffer: &self.text_buffers[t.buffer_idx],
                left: t.left,
                top: t.top,
                scale: 1.0,
                bounds: t.bounds,
                default_color: t.color,
                custom_glyphs: &[],
            })
            .collect();

        if let Err(e) = self.text_renderer.prepare(
            device,
            queue,
            &mut self.font_system,
            &mut self.text_atlas,
            &self.viewport,
            text_areas,
            &mut self.swash_cache,
        ) {
            warn!("Error preparing keyboard keycap text: {e:?}");
        }

        let sc_pad_y = (key_h * 0.9).ceil();
        let sc_x = (vp_left - 24.0 * scale_factor).max(0.0).floor() as u32;
        let sc_y = (row_top - sc_pad_y).max(0.0).floor() as u32;
        let sc_w =
            ((max_vp_width + 48.0 * scale_factor).ceil() as u32).min(width.saturating_sub(sc_x));
        let sc_h = ((row_height + sc_pad_y * 2.0).ceil() as u32).min(height.saturating_sub(sc_y));

        if sc_w == 0 || sc_h == 0 {
            return;
        }

        self.scissor = Some([sc_x, sc_y, sc_w, sc_h]);
        self.keycap_count = instance_count as u32;
        self.has_content = true;
    }

    pub fn has_content(&self) -> bool {
        self.has_content
    }

    pub fn render<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        if !self.has_content || self.keycap_count == 0 {
            return;
        }

        if let Some([x, y, width, height]) = self.scissor {
            pass.set_scissor_rect(x, y, width, height);
        }

        pass.set_pipeline(&self.keycap_pipeline);
        pass.set_bind_group(0, &self.keycap_bind_group, &[]);
        pass.draw(0..6, 0..self.keycap_count);

        if let Err(e) = self
            .text_renderer
            .render(&self.text_atlas, &self.viewport, pass)
        {
            warn!("Error rendering keyboard keycap text: {e:?}");
        }

        if self.output_size.0 > 0 && self.output_size.1 > 0 {
            pass.set_scissor_rect(0, 0, self.output_size.0, self.output_size.1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        KeyboardPosition, SpringCurve, collect_spawned_keycaps, compute_conveyor_offset,
        eval_spring, resolve_background_top, resolve_keyboard_position,
    };
    use crate::layers::{CaptionOverlayLayout, CaptionPosition};

    #[test]
    fn bouncy_spring_overshoots_then_settles_at_target() {
        let (stiff, damp) = SpringCurve::Bouncy.pop_params();
        let peak = (1..40)
            .map(|i| eval_spring(i as f32 * 0.01, 0.36, 1.0, 4.6, stiff, damp))
            .fold(0.0f32, f32::max);
        let settled = eval_spring(1.2, 0.36, 1.0, 4.6, stiff, damp);
        assert!(peak > 1.08, "expected lively overshoot > 1.08, got {peak}");
        assert!(
            (settled - 1.0).abs() < 0.01,
            "expected settled ~1.0, got {settled}"
        );
    }

    #[test]
    fn rapid_keypresses_keep_independent_spawn_times_and_shift_left_on_overflow() {
        let mut settings = cap_project::KeyboardSettings::default();
        settings.linger_duration = 3.0;
        let segment = cap_project::KeyboardTrackSegment {
            id: "kb-burst".to_string(),
            start: 1.0,
            end: 4.5,
            display_text: "ABCDEFGHIJ".to_string(),
            keys: (0..10)
                .map(|i| cap_project::KeyPressDisplay {
                    key: ((b'a' + i as u8) as char).to_string(),
                    time_offset: i as f64 * 60.0,
                })
                .collect(),
            fade_duration_override: None,
            position_override: None,
            color_override: None,
            background_color_override: None,
            font_size_override: None,
            uppercase_override: None,
        };

        let spawned = collect_spawned_keycaps(1.6, &[segment], &settings);
        assert_eq!(spawned.len(), 10);
        assert!((spawned[0].spawn_time - 1.0).abs() < 1e-6);
        assert!((spawned[9].spawn_time - 1.54).abs() < 1e-6);

        let widths = vec![45.0; 10];
        let (offset, overflow) = compute_conveyor_offset(
            &spawned,
            &widths,
            7.2,
            320.0,
            12.0,
            2.0,
            SpringCurve::Bouncy,
        );
        assert!(overflow);
        assert!(
            offset < 0.0,
            "expected negative left-shift on overflow, got {offset}"
        );
    }

    #[test]
    fn shortcut_combos_split_into_individual_staggered_keycaps() {
        let settings = cap_project::KeyboardSettings::default();
        let segment = cap_project::KeyboardTrackSegment {
            id: "kb-1".to_string(),
            start: 1.0,
            end: 2.0,
            display_text: "⌘⇧4".to_string(),
            keys: vec![cap_project::KeyPressDisplay {
                key: "4".to_string(),
                time_offset: 0.0,
            }],
            fade_duration_override: None,
            position_override: None,
            color_override: None,
            background_color_override: None,
            font_size_override: None,
            uppercase_override: None,
        };

        let spawned = collect_spawned_keycaps(1.2, &[segment], &settings);
        assert_eq!(spawned.len(), 3);
        assert_eq!(spawned[0].label, "⌘");
        assert_eq!(spawned[1].label, "⇧");
        assert_eq!(spawned[2].label, "4");
        assert!(spawned[1].spawn_time > spawned[0].spawn_time);
    }

    #[test]
    fn above_captions_falls_back_to_bottom_center_without_caption_layout() {
        assert_eq!(
            resolve_keyboard_position(KeyboardPosition::AboveCaptions, None),
            KeyboardPosition::BottomCenter
        );
    }

    #[test]
    fn bottom_keyboard_moves_above_captions_with_gap() {
        let caption_layout = CaptionOverlayLayout {
            rect: [100.0, 760.0, 400.0, 140.0],
            position: CaptionPosition::BottomCenter,
        };

        let resolved_top = resolve_background_top(
            720.0,
            120.0,
            1080.0,
            KeyboardPosition::AboveCaptions,
            Some(caption_layout),
        );

        assert_eq!(resolved_top, 625.0);
    }

    #[test]
    fn top_keyboard_moves_below_captions_with_gap() {
        let caption_layout = CaptionOverlayLayout {
            rect: [100.0, 60.0, 400.0, 100.0],
            position: CaptionPosition::TopCenter,
        };

        let resolved_top = resolve_background_top(
            90.0,
            80.0,
            1080.0,
            KeyboardPosition::TopCenter,
            Some(caption_layout),
        );

        assert_eq!(resolved_top, 175.0);
    }

    #[test]
    fn different_lanes_do_not_shift_keyboard() {
        let caption_layout = CaptionOverlayLayout {
            rect: [100.0, 760.0, 400.0, 140.0],
            position: CaptionPosition::BottomLeft,
        };

        let resolved_top = resolve_background_top(
            720.0,
            120.0,
            1080.0,
            KeyboardPosition::BottomRight,
            Some(caption_layout),
        );

        assert_eq!(resolved_top, 720.0);
    }

    #[test]
    fn trimmed_and_extended_segment_bounds_control_keycap_visibility() {
        let mut settings = cap_project::KeyboardSettings::default();
        settings.linger_duration = 3.0;
        let shortened = cap_project::KeyboardTrackSegment {
            id: "kb-short".to_string(),
            start: 2.0,
            end: 3.1,
            display_text: "K".to_string(),
            keys: vec![cap_project::KeyPressDisplay {
                key: "k".to_string(),
                time_offset: 0.0,
            }],
            fade_duration_override: None,
            position_override: None,
            color_override: None,
            background_color_override: None,
            font_size_override: None,
            uppercase_override: None,
        };
        assert!(collect_spawned_keycaps(1.99, &[shortened.clone()], &settings).is_empty());
        let active = collect_spawned_keycaps(2.5, &[shortened.clone()], &settings);
        assert_eq!(active.len(), 1);
        assert!((active[0].expire_time - 3.1).abs() < 1e-6);
        assert!(collect_spawned_keycaps(3.1, &[shortened], &settings).is_empty());

        let extended = cap_project::KeyboardTrackSegment {
            id: "kb-long".to_string(),
            start: 2.0,
            end: 7.5,
            display_text: "K".to_string(),
            keys: vec![cap_project::KeyPressDisplay {
                key: "k".to_string(),
                time_offset: 0.0,
            }],
            fade_duration_override: None,
            position_override: None,
            color_override: None,
            background_color_override: None,
            font_size_override: None,
            uppercase_override: None,
        };
        let late = collect_spawned_keycaps(6.8, &[extended.clone()], &settings);
        assert_eq!(late.len(), 1);
        assert!((late[0].expire_time - 7.5).abs() < 1e-6);
        assert!(collect_spawned_keycaps(7.5, &[extended], &settings).is_empty());
    }
}
