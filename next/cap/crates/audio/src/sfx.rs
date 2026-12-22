use serde::{Deserialize, Serialize};
use std::f64::consts::PI;
use std::io::Write;
use std::path::Path;

pub const SFX_SAMPLE_RATE: u32 = 48_000;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SfxMixPreset {
    Demo,
    #[default]
    Narration,
    Minimal,
}

impl SfxMixPreset {
    pub fn global_gain_db(self) -> f64 {
        match self {
            Self::Demo => 0.0,
            Self::Narration => -8.0,
            Self::Minimal => -4.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SfxActionKind {
    Click,
    SoftClick,
    Press,
    Release,
    DoubleClick,
    Typing,
    Key,
    Backspace,
    Enter,
    Select,
    Hover,
    ToggleOn,
    ToggleOff,
    DragSelect,
    Whoosh,
    Swipe,
    MatchCut,
    ReverseIn,
}

impl SfxActionKind {
    pub fn engine(self) -> &'static str {
        match self {
            Self::Click | Self::SoftClick | Self::Press | Self::Release | Self::DoubleClick => {
                "click"
            }
            Self::Typing | Self::Key | Self::Backspace | Self::Enter => "type",
            Self::Select | Self::Hover | Self::ToggleOn | Self::ToggleOff | Self::DragSelect => {
                "select"
            }
            Self::Whoosh | Self::Swipe | Self::MatchCut | Self::ReverseIn => "whoosh",
        }
    }

    pub fn default_gain_db(self) -> f64 {
        match self {
            Self::Click | Self::DoubleClick => -5.0,
            Self::Press => -6.0,
            Self::Release => -8.5,
            Self::SoftClick => -10.5,
            Self::Typing | Self::Key | Self::Enter => -8.0,
            Self::Backspace => -11.0,
            Self::Select | Self::ToggleOn | Self::ToggleOff => -7.0,
            Self::Hover => -12.0,
            Self::DragSelect => -10.0,
            Self::Whoosh | Self::Swipe | Self::MatchCut | Self::ReverseIn => -6.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SfxAction {
    pub action: SfxActionKind,
    #[serde(default)]
    pub at_sec: Option<f64>,
    #[serde(default)]
    pub peak_at_sec: Option<f64>,
    #[serde(default)]
    pub duration_sec: Option<f64>,
    #[serde(default)]
    pub pan: Option<f64>,
    #[serde(default)]
    pub pan_from: Option<f64>,
    #[serde(default)]
    pub pan_to: Option<f64>,
    #[serde(default)]
    pub gain_db: Option<f64>,
    #[serde(default)]
    pub easing: Option<String>,
    #[serde(default)]
    pub direction: Option<String>,
    #[serde(default)]
    pub velocity_curve: Vec<f64>,
    #[serde(default)]
    pub key_times_sec: Vec<f64>,
    #[serde(default)]
    pub count: Option<usize>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SfxPlan {
    pub duration_sec: f64,
    #[serde(default = "default_seed")]
    pub seed: u64,
    #[serde(default)]
    pub preset: SfxMixPreset,
    #[serde(default)]
    pub actions: Vec<SfxAction>,
}

fn default_seed() -> u64 {
    42
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfxCueRecord {
    pub action: SfxActionKind,
    pub engine: String,
    pub label: String,
    pub start_sec: f64,
    pub model_peak_sec: f64,
    pub duration_sec: f64,
    pub gain_db: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfxEngineSummary {
    pub click: usize,
    pub typing: usize,
    pub select: usize,
    pub whoosh: usize,
    pub select_ratio: f64,
    pub max_consecutive_select: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SfxRenderReport {
    pub sample_rate: u32,
    pub duration_sec: f64,
    pub peak_dbfs_before_limiter: f64,
    pub peak_dbfs_after_limiter: f64,
    pub engine_summary: SfxEngineSummary,
    pub warnings: Vec<String>,
    pub cues: Vec<SfxCueRecord>,
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9e37_79b9_7f4a_7c15))
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn noise(&mut self) -> f64 {
        self.f64() * 2.0 - 1.0
    }
}

fn db_to_lin(db: f64) -> f64 {
    10.0_f64.powf(db / 20.0)
}

fn lin_to_db(v: f64) -> f64 {
    if v <= 1e-9 { -120.0 } else { 20.0 * v.log10() }
}

fn pan_gains(pan: f64) -> (f64, f64) {
    let p = pan.clamp(-1.0, 1.0);
    let angle = (p + 1.0) * 0.25 * PI;
    (angle.cos(), angle.sin())
}

fn eval_easing_velocity(easing: Option<&str>, u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    match easing.unwrap_or("ease-in-out") {
        "linear" => 0.75,
        "ease-in" => 0.15 + 1.45 * u * u,
        "ease-out" => 0.15 + 1.45 * (1.0 - u) * (1.0 - u),
        "expo-out" => {
            let peak = (1.0 - u).powf(2.4) * (u * 8.5).min(1.0);
            (0.08 + peak * 1.4).min(1.0)
        }
        "expo-in-out" => (-(u - 0.5).powi(2) * 32.0).exp(),
        "quart-in-out" => (-(u - 0.5).powi(2) * 20.0).exp(),
        "cubic-in-out" => (-(u - 0.5).powi(2) * 14.0).exp(),
        "sine-in-out" => (u * PI).sin().max(0.0),
        "spring" => (1.0 - u) * (0.45 + 0.55 * (u * 3.0 * PI).sin().abs()),
        _ => (u * PI).sin().powf(1.25).max(0.0),
    }
}

fn sample_velocity_curve(curve: &[f64], easing: Option<&str>, u: f64) -> f64 {
    if curve.len() >= 2 {
        let pos = u.clamp(0.0, 1.0) * (curve.len() - 1) as f64;
        let idx = pos.floor() as usize;
        let frac = pos - idx as f64;
        let a = curve[idx].clamp(0.0, 1.0);
        let b = curve[(idx + 1).min(curve.len() - 1)].clamp(0.0, 1.0);
        return a + (b - a) * frac;
    }
    eval_easing_velocity(easing, u)
}

fn mix_sample(buf_l: &mut [f64], buf_r: &mut [f64], idx: usize, sample: f64, pan: f64) {
    if idx < buf_l.len() {
        let (gl, gr) = pan_gains(pan);
        buf_l[idx] += sample * gl;
        buf_r[idx] += sample * gr;
    }
}

fn render_click_burst(
    buf_l: &mut [f64],
    buf_r: &mut [f64],
    start_sec: f64,
    gain: f64,
    pan: f64,
    pitch_hz: f64,
    dur_ms: f64,
    soft: bool,
    rng: &mut Rng,
) {
    let sr = SFX_SAMPLE_RATE as f64;
    let start_idx = (start_sec * sr).max(0.0) as usize;
    let len = ((dur_ms / 1000.0) * sr).max(16.0) as usize;
    let mut lp = 0.0;

    for i in 0..len {
        let t = i as f64 / sr;
        let norm = i as f64 / len as f64;
        let env_snap = (-t * if soft { 190.0 } else { 310.0 }).exp();
        let env_body = (-t * if soft { 95.0 } else { 150.0 }).exp();
        let freq = pitch_hz * (1.0 - 0.35 * norm);
        let body = (2.0 * PI * freq * t).sin() * env_body;
        let harmonic =
            (2.0 * PI * freq * 2.4 * t).sin() * env_snap * if soft { 0.16 } else { 0.38 };
        let raw_n = rng.noise();
        let alpha = if soft { 0.18 } else { 0.42 };
        lp += alpha * (raw_n - lp);
        let transient = lp * env_snap * if soft { 0.35 } else { 0.72 };
        let s = (body * 0.62 + harmonic + transient) * gain;
        mix_sample(buf_l, buf_r, start_idx + i, s, pan);
    }
}

fn render_type_hit(
    buf_l: &mut [f64],
    buf_r: &mut [f64],
    start_sec: f64,
    gain: f64,
    pan: f64,
    base_hz: f64,
    rng: &mut Rng,
) {
    let sr = SFX_SAMPLE_RATE as f64;
    let start_idx = (start_sec * sr).max(0.0) as usize;
    let len = (0.068 * sr) as usize;
    let pitch_jitter = 0.92 + rng.f64() * 0.16;
    let freq = base_hz * pitch_jitter;
    let mut lp = 0.0;

    for i in 0..len {
        let t = i as f64 / sr;
        let thock = (2.0 * PI * (freq * (1.0 - 0.4 * (t / 0.068))) * t).sin() * (-t * 78.0).exp();
        let click = (2.0 * PI * freq * 3.1 * t).sin() * (-t * 280.0).exp() * 0.32;
        lp += 0.28 * (rng.noise() - lp);
        let cap_noise = lp * (-t * 165.0).exp() * 0.55;
        let s = (thock * 0.65 + click + cap_noise) * gain;
        mix_sample(buf_l, buf_r, start_idx + i, s, pan);
    }
}

fn render_select_chime(
    buf_l: &mut [f64],
    buf_r: &mut [f64],
    start_sec: f64,
    gain: f64,
    pan: f64,
    f1: f64,
    f2: f64,
    dur_sec: f64,
) {
    let sr = SFX_SAMPLE_RATE as f64;
    let start_idx = (start_sec * sr).max(0.0) as usize;
    let len = (dur_sec * sr).max(64.0) as usize;

    for i in 0..len {
        let t = i as f64 / sr;
        let u = t / dur_sec;
        let atk = (t / 0.008).min(1.0);
        let decay = (-t * (4.8 / dur_sec.max(0.08))).exp();
        let freq = f1 + (f2 - f1) * u.min(1.0);
        let fundamental = (2.0 * PI * freq * t).sin();
        let shimmer = (2.0 * PI * freq * 1.998 * t).sin() * 0.32 * (-t * 16.0).exp();
        let s = (fundamental * 0.72 + shimmer) * atk * decay * gain;
        mix_sample(buf_l, buf_r, start_idx + i, s, pan);
    }
}

fn render_drag_select(
    buf_l: &mut [f64],
    buf_r: &mut [f64],
    start_sec: f64,
    dur_sec: f64,
    gain: f64,
    pan_from: f64,
    pan_to: f64,
    action: &SfxAction,
    rng: &mut Rng,
) {
    let sr = SFX_SAMPLE_RATE as f64;
    let start_idx = (start_sec * sr).max(0.0) as usize;
    let len = (dur_sec.clamp(0.18, 5.0) * sr) as usize;
    let mut lp = 0.0;
    let mut hp_prev = 0.0;
    let mut prev_n = 0.0;

    for i in 0..len {
        let u = i as f64 / len.max(1) as f64;
        let vel = sample_velocity_curve(&action.velocity_curve, action.easing.as_deref(), u);
        let env = (u / 0.06).min(1.0) * ((1.0 - u) / 0.1).min(1.0) * (0.35 + 0.65 * vel);
        let n = rng.noise();
        let hp = 0.92 * (hp_prev + n - prev_n);
        hp_prev = hp;
        prev_n = n;
        lp += (0.08 + 0.16 * vel) * (hp - lp);
        let tone = (2.0 * PI * (1200.0 + 950.0 * u) * (i as f64 / sr)).sin() * 0.12 * vel;
        let pan = pan_from + (pan_to - pan_from) * u;
        mix_sample(
            buf_l,
            buf_r,
            start_idx + i,
            (lp * 0.55 + tone) * env * gain,
            pan,
        );
    }
    render_select_chime(
        buf_l,
        buf_r,
        start_sec + dur_sec * 0.92,
        gain * 0.55,
        pan_to,
        1180.0,
        1560.0,
        0.12,
    );
}

fn render_whoosh(
    buf_l: &mut [f64],
    buf_r: &mut [f64],
    start_sec: f64,
    dur_sec: f64,
    gain: f64,
    pan_from: f64,
    pan_to: f64,
    reverse: bool,
    action: &SfxAction,
    rng: &mut Rng,
) {
    let sr = SFX_SAMPLE_RATE as f64;
    let start_idx = (start_sec * sr).max(0.0) as usize;
    let dur = dur_sec.clamp(0.12, 6.0);
    let len = (dur * sr) as usize;
    let mut bp_y1 = 0.0;
    let mut bp_y2 = 0.0;
    let mut sub_lp = 0.0;

    for i in 0..len {
        let raw_u = i as f64 / len.max(1) as f64;
        let u = if reverse { 1.0 - raw_u } else { raw_u };
        let vel = sample_velocity_curve(&action.velocity_curve, action.easing.as_deref(), u);
        let edge_fade = (raw_u / 0.04).min(1.0) * ((1.0 - raw_u) / 0.05).min(1.0);
        let env = vel * edge_fade;
        let fc = 180.0 + vel * 1550.0 + (1.0 - (u - 0.5).abs() * 2.0) * 320.0;
        let f = (2.0 * PI * fc / sr).clamp(0.01, 0.9);
        let q = 0.42;
        let n = rng.noise();
        let bp_hp = n - q * bp_y1 - bp_y2;
        bp_y1 += f * bp_hp;
        bp_y2 += f * bp_y1;
        sub_lp += (f * 0.25) * (n - sub_lp);
        let air = bp_y1 * 0.72 + sub_lp * 0.48;
        let pan = pan_from + (pan_to - pan_from) * raw_u;
        mix_sample(buf_l, buf_r, start_idx + i, air * env * gain * 1.15, pan);
    }
}

fn soft_limit(x: f64) -> f64 {
    let thresh = db_to_lin(-3.0);
    let ceil = db_to_lin(-1.5);
    let mag = x.abs();
    if mag <= thresh {
        return x;
    }
    let excess = (mag - thresh) / (ceil - thresh).max(1e-6);
    let limited = thresh + (ceil - thresh) * excess.tanh();
    limited.copysign(x)
}

fn write_wav_stereo_16(path: &Path, left: &[f64], right: &[f64]) -> Result<(), String> {
    let frames = left.len().min(right.len());
    let data_bytes = (frames * 4) as u32;
    let file_size = 36u32.saturating_add(data_bytes);

    let mut file =
        std::fs::File::create(path).map_err(|e| format!("Failed to create WAV file: {e}"))?;
    file.write_all(b"RIFF").map_err(|e| e.to_string())?;
    file.write_all(&file_size.to_le_bytes())
        .map_err(|e| e.to_string())?;
    file.write_all(b"WAVE").map_err(|e| e.to_string())?;
    file.write_all(b"fmt ").map_err(|e| e.to_string())?;
    file.write_all(&16u32.to_le_bytes())
        .map_err(|e| e.to_string())?;
    file.write_all(&1u16.to_le_bytes())
        .map_err(|e| e.to_string())?;
    file.write_all(&2u16.to_le_bytes())
        .map_err(|e| e.to_string())?;
    file.write_all(&SFX_SAMPLE_RATE.to_le_bytes())
        .map_err(|e| e.to_string())?;
    let byte_rate = SFX_SAMPLE_RATE * 4;
    file.write_all(&byte_rate.to_le_bytes())
        .map_err(|e| e.to_string())?;
    file.write_all(&4u16.to_le_bytes())
        .map_err(|e| e.to_string())?;
    file.write_all(&16u16.to_le_bytes())
        .map_err(|e| e.to_string())?;
    file.write_all(b"data").map_err(|e| e.to_string())?;
    file.write_all(&data_bytes.to_le_bytes())
        .map_err(|e| e.to_string())?;

    let mut pcm = Vec::with_capacity(frames * 4);
    for i in 0..frames {
        let l = (left[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
        let r = (right[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
        pcm.extend_from_slice(&l.to_le_bytes());
        pcm.extend_from_slice(&r.to_le_bytes());
    }
    file.write_all(&pcm).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn render_sfx_to_wav(plan: &SfxPlan, out_wav: &Path) -> Result<SfxRenderReport, String> {
    let duration_sec = plan.duration_sec.clamp(0.2, 3600.0);
    let total_frames = (duration_sec * SFX_SAMPLE_RATE as f64).ceil() as usize;
    let mut left = vec![0.0_f64; total_frames];
    let mut right = vec![0.0_f64; total_frames];
    let mut rng = Rng::new(plan.seed);
    let global_db = plan.preset.global_gain_db();

    let mut cues = Vec::new();
    let mut click_n = 0usize;
    let mut type_n = 0usize;
    let mut select_n = 0usize;
    let mut whoosh_n = 0usize;
    let mut cur_select_streak = 0usize;
    let mut max_select_streak = 0usize;

    for action in &plan.actions {
        let engine = action.action.engine();
        match engine {
            "click" => {
                click_n += 1;
                cur_select_streak = 0;
            }
            "type" => {
                type_n += 1;
                cur_select_streak = 0;
            }
            "select" => {
                select_n += 1;
                cur_select_streak += 1;
                max_select_streak = max_select_streak.max(cur_select_streak);
            }
            _ => {
                whoosh_n += 1;
                cur_select_streak = 0;
            }
        }

        let gain_db = action
            .gain_db
            .unwrap_or_else(|| action.action.default_gain_db())
            + global_db;
        let gain = db_to_lin(gain_db);
        let dir_ltr = action.direction.as_deref() != Some("rtl");
        let pan = action.pan.unwrap_or(0.0);
        let pan_from = action
            .pan_from
            .unwrap_or(if dir_ltr { -0.35 } else { 0.35 });
        let pan_to = action.pan_to.unwrap_or(if dir_ltr { 0.35 } else { -0.35 });
        let label = action.label.clone().unwrap_or_else(|| engine.to_string());

        let (start_sec, peak_sec, dur_sec) = match action.action {
            SfxActionKind::Click => {
                let s = action.at_sec.or(action.peak_at_sec).unwrap_or(0.0);
                render_click_burst(
                    &mut left, &mut right, s, gain, pan, 1320.0, 26.0, false, &mut rng,
                );
                render_click_burst(
                    &mut left,
                    &mut right,
                    s + 0.062,
                    gain * 0.45,
                    pan,
                    820.0,
                    22.0,
                    true,
                    &mut rng,
                );
                (s, s, 0.09)
            }
            SfxActionKind::SoftClick => {
                let s = action.at_sec.or(action.peak_at_sec).unwrap_or(0.0);
                render_click_burst(
                    &mut left, &mut right, s, gain, pan, 940.0, 24.0, true, &mut rng,
                );
                (s, s, 0.04)
            }
            SfxActionKind::Press => {
                let s = action.at_sec.or(action.peak_at_sec).unwrap_or(0.0);
                render_click_burst(
                    &mut left, &mut right, s, gain, pan, 1280.0, 26.0, false, &mut rng,
                );
                (s, s, 0.04)
            }
            SfxActionKind::Release => {
                let s = action.at_sec.or(action.peak_at_sec).unwrap_or(0.0);
                render_click_burst(
                    &mut left, &mut right, s, gain, pan, 780.0, 22.0, true, &mut rng,
                );
                (s, s, 0.04)
            }
            SfxActionKind::DoubleClick => {
                let s = action.at_sec.or(action.peak_at_sec).unwrap_or(0.0);
                render_click_burst(
                    &mut left, &mut right, s, gain, pan, 1360.0, 24.0, false, &mut rng,
                );
                render_click_burst(
                    &mut left,
                    &mut right,
                    s + 0.088,
                    gain * 0.92,
                    pan,
                    1480.0,
                    24.0,
                    false,
                    &mut rng,
                );
                (s, s, 0.14)
            }
            SfxActionKind::Typing => {
                let s = action.at_sec.unwrap_or(0.0);
                let times: Vec<f64> = if !action.key_times_sec.is_empty() {
                    action.key_times_sec.clone()
                } else {
                    let count = action
                        .text
                        .as_ref()
                        .map(|t| t.chars().count())
                        .or(action.count)
                        .unwrap_or(6)
                        .max(1);
                    let total = action.duration_sec.unwrap_or(count as f64 * 0.11);
                    (0..count)
                        .map(|idx| s + total * (idx as f64 / count.max(1) as f64))
                        .collect()
                };
                let last_t = times.last().copied().unwrap_or(s);
                for (i, t) in times.iter().enumerate() {
                    let key_pan = pan + (((i % 5) as f64) - 2.0) * 0.05;
                    render_type_hit(&mut left, &mut right, *t, gain, key_pan, 310.0, &mut rng);
                }
                (s, s, (last_t - s + 0.08).max(0.08))
            }
            SfxActionKind::Key => {
                let s = action.at_sec.unwrap_or(0.0);
                render_type_hit(&mut left, &mut right, s, gain, pan, 320.0, &mut rng);
                (s, s, 0.07)
            }
            SfxActionKind::Backspace => {
                let s = action.at_sec.unwrap_or(0.0);
                let times: Vec<f64> = if !action.key_times_sec.is_empty() {
                    action.key_times_sec.clone()
                } else {
                    let n = action.count.unwrap_or(1).max(1);
                    let step = action.duration_sec.unwrap_or(0.08 * n as f64) / n as f64;
                    (0..n).map(|i| s + i as f64 * step).collect()
                };
                let last_t = times.last().copied().unwrap_or(s);
                for t in times {
                    render_type_hit(&mut left, &mut right, t, gain, pan, 210.0, &mut rng);
                }
                (s, s, (last_t - s + 0.07).max(0.07))
            }
            SfxActionKind::Enter => {
                let s = action.at_sec.unwrap_or(0.0);
                render_type_hit(&mut left, &mut right, s, gain * 1.15, pan, 190.0, &mut rng);
                (s, s, 0.09)
            }
            SfxActionKind::Select => {
                let (s, p) = if let Some(peak) = action.peak_at_sec {
                    ((peak - 0.08).max(0.0), peak)
                } else {
                    let start = action.at_sec.unwrap_or(0.0);
                    (start, start + 0.08)
                };
                render_select_chime(&mut left, &mut right, s, gain, pan, 1080.0, 1480.0, 0.16);
                (s, p, 0.16)
            }
            SfxActionKind::Hover => {
                let s = action.at_sec.unwrap_or(0.0);
                render_select_chime(&mut left, &mut right, s, gain, pan, 1420.0, 1520.0, 0.055);
                (s, s, 0.06)
            }
            SfxActionKind::ToggleOn => {
                let s = action.at_sec.or(action.peak_at_sec).unwrap_or(0.0);
                render_select_chime(&mut left, &mut right, s, gain, pan, 720.0, 1180.0, 0.11);
                (s, s + 0.06, 0.12)
            }
            SfxActionKind::ToggleOff => {
                let s = action.at_sec.or(action.peak_at_sec).unwrap_or(0.0);
                render_select_chime(&mut left, &mut right, s, gain, pan, 1040.0, 620.0, 0.11);
                (s, s + 0.06, 0.12)
            }
            SfxActionKind::DragSelect => {
                let s = action.at_sec.unwrap_or(0.0);
                let dur = action.duration_sec.unwrap_or(0.6).clamp(0.18, 5.0);
                render_drag_select(
                    &mut left, &mut right, s, dur, gain, pan_from, pan_to, action, &mut rng,
                );
                (s, s + dur * 0.5, dur)
            }
            SfxActionKind::Whoosh | SfxActionKind::Swipe => {
                let dur = action
                    .duration_sec
                    .unwrap_or(if matches!(action.action, SfxActionKind::Swipe) {
                        0.38
                    } else {
                        0.62
                    })
                    .clamp(0.12, 6.0);
                let (s, p) = match (action.at_sec, action.peak_at_sec) {
                    (Some(at), Some(pk)) => (at, pk),
                    (None, Some(pk)) => ((pk - dur * 0.45).max(0.0), pk),
                    (Some(at), None) => (at, at + dur * 0.45),
                    (None, None) => (0.0, dur * 0.45),
                };
                render_whoosh(
                    &mut left, &mut right, s, dur, gain, pan_from, pan_to, false, action, &mut rng,
                );
                (s, p, dur)
            }
            SfxActionKind::MatchCut => {
                let dur = action.duration_sec.unwrap_or(0.55).clamp(0.18, 3.0);
                let cut = action.peak_at_sec.or(action.at_sec).unwrap_or(0.0);
                let s = (cut - dur * 0.5).max(0.0);
                render_whoosh(
                    &mut left, &mut right, s, dur, gain, pan_from, pan_to, false, action, &mut rng,
                );
                (s, cut, dur)
            }
            SfxActionKind::ReverseIn => {
                let dur = action.duration_sec.unwrap_or(0.7).clamp(0.2, 4.0);
                let s = if let Some(pk) = action.peak_at_sec {
                    (pk - dur * 0.88).max(0.0)
                } else {
                    action.at_sec.unwrap_or(0.0)
                };
                render_whoosh(
                    &mut left, &mut right, s, dur, gain, pan_from, pan_to, true, action, &mut rng,
                );
                (s, s + dur * 0.88, dur)
            }
        };

        cues.push(SfxCueRecord {
            action: action.action,
            engine: engine.to_string(),
            label,
            start_sec,
            model_peak_sec: peak_sec,
            duration_sec: dur_sec,
            gain_db,
        });
    }

    let mut peak_before = 0.0_f64;
    let mut peak_after = 0.0_f64;
    for i in 0..total_frames {
        peak_before = peak_before.max(left[i].abs()).max(right[i].abs());
        left[i] = soft_limit(left[i]);
        right[i] = soft_limit(right[i]);
        peak_after = peak_after.max(left[i].abs()).max(right[i].abs());
    }

    if let Some(parent) = out_wav.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create output dir: {e}"))?;
    }
    write_wav_stereo_16(out_wav, &left, &right)?;

    let total_actions = (click_n + type_n + select_n + whoosh_n).max(1);
    let select_ratio = select_n as f64 / total_actions as f64;
    let mut warnings = Vec::new();
    if select_n >= 3 && select_ratio > 0.30 {
        warnings.push(format!(
            "select 引擎占比偏高（{:.0}%，建议 ≤30%），常规弹窗落位可改用 click / soft_click。",
            select_ratio * 100.0
        ));
    }
    if max_select_streak >= 3 {
        warnings.push(format!(
            "检测到连续 {max_select_streak} 个 select 音效，建议穿插 click / whoosh 以避免高频堆砌。"
        ));
    }

    Ok(SfxRenderReport {
        sample_rate: SFX_SAMPLE_RATE,
        duration_sec,
        peak_dbfs_before_limiter: lin_to_db(peak_before),
        peak_dbfs_after_limiter: lin_to_db(peak_after),
        engine_summary: SfxEngineSummary {
            click: click_n,
            typing: type_n,
            select: select_n,
            whoosh: whoosh_n,
            select_ratio,
            max_consecutive_select: max_select_streak,
        },
        warnings,
        cues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_all_four_engines_deterministically_with_limiter_ceiling() {
        let plan = SfxPlan {
            duration_sec: 2.5,
            seed: 42,
            preset: SfxMixPreset::Demo,
            actions: vec![
                SfxAction {
                    action: SfxActionKind::Click,
                    at_sec: Some(0.1),
                    peak_at_sec: None,
                    duration_sec: None,
                    pan: None,
                    pan_from: None,
                    pan_to: None,
                    gain_db: Some(4.0),
                    easing: None,
                    direction: None,
                    velocity_curve: Vec::new(),
                    key_times_sec: Vec::new(),
                    count: None,
                    text: None,
                    label: None,
                },
                SfxAction {
                    action: SfxActionKind::Typing,
                    at_sec: Some(0.35),
                    peak_at_sec: None,
                    duration_sec: None,
                    pan: None,
                    pan_from: None,
                    pan_to: None,
                    gain_db: None,
                    easing: None,
                    direction: None,
                    velocity_curve: Vec::new(),
                    key_times_sec: vec![0.35, 0.48, 0.62],
                    count: None,
                    text: None,
                    label: None,
                },
                SfxAction {
                    action: SfxActionKind::Whoosh,
                    at_sec: Some(0.9),
                    peak_at_sec: Some(1.2),
                    duration_sec: Some(0.65),
                    pan: None,
                    pan_from: Some(-0.4),
                    pan_to: Some(0.4),
                    gain_db: None,
                    easing: Some("expo-out".to_string()),
                    direction: None,
                    velocity_curve: Vec::new(),
                    key_times_sec: Vec::new(),
                    count: None,
                    text: None,
                    label: None,
                },
                SfxAction {
                    action: SfxActionKind::Select,
                    at_sec: None,
                    peak_at_sec: Some(1.8),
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
                    label: None,
                },
            ],
        };

        let dir = tempfile::tempdir().unwrap();
        let wav_a = dir.path().join("a.wav");
        let wav_b = dir.path().join("b.wav");
        let report_a = render_sfx_to_wav(&plan, &wav_a).unwrap();
        let report_b = render_sfx_to_wav(&plan, &wav_b).unwrap();

        let bytes_a = std::fs::read(&wav_a).unwrap();
        let bytes_b = std::fs::read(&wav_b).unwrap();
        assert_eq!(bytes_a, bytes_b);
        assert_eq!(&bytes_a[0..4], b"RIFF");
        assert_eq!(&bytes_a[8..12], b"WAVE");
        assert_eq!(
            bytes_a.len(),
            44 + (2.5 * SFX_SAMPLE_RATE as f64) as usize * 4
        );
        assert!(report_a.peak_dbfs_after_limiter <= -1.49);
        assert_eq!(report_a.cues.len(), 4);
        assert!(report_b.warnings.is_empty());
    }

    #[test]
    fn warns_when_select_engine_overused() {
        let mk = |t: f64| SfxAction {
            action: SfxActionKind::Select,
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
            label: None,
        };
        let plan = SfxPlan {
            duration_sec: 1.5,
            seed: 1,
            preset: SfxMixPreset::Demo,
            actions: vec![mk(0.1), mk(0.4), mk(0.7)],
        };
        let dir = tempfile::tempdir().unwrap();
        let report = render_sfx_to_wav(&plan, &dir.path().join("warn.wav")).unwrap();
        assert_eq!(report.warnings.len(), 2);
    }
}
