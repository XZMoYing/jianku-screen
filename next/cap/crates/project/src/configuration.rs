use std::{
    borrow::Cow,
    collections::BTreeMap,
    fmt,
    io::Write,
    ops::{Add, Div, Mul, Range, Sub, SubAssign},
    path::Path,
    sync::LazyLock,
};

use cap_cursor_info::CursorFamily;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;

use crate::{DisplayNotch, OverlayAttachment};

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AspectRatio {
    #[default]
    Wide,
    Vertical,
    Square,
    Classic,
    Tall,
    WideScreen,
    TallScreen,
    Landscape,
    Portrait,
    Photo,
    Social,
    Ultrawide,
    Cinema,
}

impl AspectRatio {
    pub const fn ratio(&self) -> f64 {
        match self {
            Self::Wide => 16.0 / 9.0,
            Self::Vertical => 9.0 / 16.0,
            Self::Square => 1.0,
            Self::Classic => 4.0 / 3.0,
            Self::Tall => 3.0 / 4.0,
            Self::WideScreen => 16.0 / 10.0,
            Self::TallScreen => 10.0 / 16.0,
            Self::Landscape => 3.0 / 2.0,
            Self::Portrait => 2.0 / 3.0,
            Self::Photo => 5.0 / 4.0,
            Self::Social => 4.0 / 5.0,
            Self::Ultrawide => 21.0 / 9.0,
            Self::Cinema => 239.0 / 100.0,
        }
    }
}

pub type Color = [u16; 3];

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum BackgroundSource {
    Wallpaper {
        path: Option<String>,
    },
    Image {
        path: Option<String>,
    },
    Color {
        value: Color,
        #[serde(default = "default_alpha")]
        alpha: u8,
    },
    Gradient {
        from: Color,
        to: Color,
        #[serde(default = "default_gradient_angle")]
        angle: u16,
        #[serde(default)]
        noise_intensity: Option<f32>,
        #[serde(default)]
        noise_scale: Option<f32>,
        #[serde(default)]
        animated: Option<bool>,
        #[serde(default)]
        animation_speed: Option<f32>,
    },
    AnimatedGradient {
        #[serde(deserialize_with = "crate::animated_gradient::deserialize_config")]
        config: crate::AnimatedGradientConfig,
    },
}

fn default_gradient_angle() -> u16 {
    90
}

fn default_alpha() -> u8 {
    u8::MAX
}

impl Default for BackgroundSource {
    fn default() -> Self {
        BackgroundSource::Color {
            value: [255, 255, 255],
            alpha: 255,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct XY<T> {
    pub x: T,
    pub y: T,
}

impl<T> XY<T> {
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub fn map<U, F: Fn(T) -> U>(self, f: F) -> XY<U> {
        XY {
            x: f(self.x),
            y: f(self.y),
        }
    }
}

impl<T: Add<Output = T>> Add for XY<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl<T: Sub<Output = T>> Sub for XY<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl<T: Sub<Output = T> + Copy> Sub<T> for XY<T> {
    type Output = Self;

    fn sub(self, other: T) -> Self {
        Self {
            x: self.x - other,
            y: self.y - other,
        }
    }
}

impl<T: Mul<Output = T> + Copy> Mul<XY<T>> for XY<T> {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self {
            x: self.x * other.x,
            y: self.y * other.y,
        }
    }
}

impl<T: Mul<Output = T> + Copy> Mul<T> for XY<T> {
    type Output = Self;

    fn mul(self, other: T) -> Self {
        Self {
            x: self.x * other,
            y: self.y * other,
        }
    }
}

impl<T: Div<Output = T> + Copy> Div<T> for XY<T> {
    type Output = Self;

    fn div(self, other: T) -> Self {
        Self {
            x: self.x / other,
            y: self.y / other,
        }
    }
}

impl<T: Div<Output = T>> Div<XY<T>> for XY<T> {
    type Output = Self;

    fn div(self, other: XY<T>) -> Self {
        Self {
            x: self.x / other.x,
            y: self.y / other.y,
        }
    }
}

impl<T> SubAssign for XY<T>
where
    T: SubAssign + Copy,
{
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl From<XY<f32>> for XY<f64> {
    fn from(val: XY<f32>) -> Self {
        XY {
            x: val.x as f64,
            y: val.y as f64,
        }
    }
}

impl<T> From<(T, T)> for XY<T> {
    fn from(val: (T, T)) -> Self {
        XY { x: val.0, y: val.1 }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum CornerStyle {
    #[default]
    Squircle,
    Rounded,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Crop {
    pub position: XY<u32>,
    pub size: XY<u32>,
}

impl Crop {
    pub fn aspect_ratio(&self) -> f32 {
        self.size.x as f32 / self.size.y as f32
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct ShadowConfiguration {
    pub size: f32,
    pub opacity: f32,
    pub blur: f32,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct BorderConfiguration {
    pub enabled: bool,
    pub width: f32,
    pub color: Color,
    pub opacity: f32,
}

/// Decorative frame drawn around the screen recording (browser window,
/// macOS window, MacBook bezel, ...). The video is inset inside the frame's
/// chrome; the framed card as a whole follows padding / position / zoom
/// exactly like the bare video does today.
#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FrameStyle {
    /// No frame: the video renders bare, exactly as before this feature.
    #[default]
    None,
    /// A macOS window title bar with traffic-light buttons.
    MacOS,
    /// A Windows 11 window title bar with minimize/maximize/close controls.
    Windows,
    /// A browser toolbar: traffic lights plus a centered URL pill.
    Browser,
    /// A MacBook mockup: black bezel, aluminum body and deck.
    Macbook,
    Phone,
    Tablet,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FrameTheme {
    #[default]
    Dark,
    Light,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FrameConfiguration {
    pub style: FrameStyle,
    pub theme: FrameTheme,
    /// Text shown in the browser style's URL pill.
    pub url: String,
    /// Text shown in the macOS window style's title bar.
    pub title: String,
}

impl Default for FrameConfiguration {
    fn default() -> Self {
        Self {
            style: FrameStyle::None,
            theme: FrameTheme::default(),
            url: "jianku.local".to_string(),
            title: String::new(),
        }
    }
}

impl FrameConfiguration {
    pub fn active_style(config: Option<&FrameConfiguration>) -> FrameStyle {
        config.map(|f| f.style).unwrap_or(FrameStyle::None)
    }

    pub fn is_active(&self) -> bool {
        self.style != FrameStyle::None
    }
}

/// Draws a MacBook notch over the recording. Nothing here is inferred from the
/// video: a finished recording carries no evidence of the panel it came from.
#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct NotchConfiguration {
    pub enabled: bool,
    /// Manual placement, as fractions of the video. Each `None` falls back to
    /// the geometry measured at capture time, else [`DEFAULT_MACBOOK_NOTCH`].
    pub x: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

/// Notch of a 14" MacBook Pro, measured via `NSScreen` on a 1512x982pt display.
///
/// Only a starting point for placing one by hand on recordings that carry no
/// measurements of their own. The cutout is physically the same size across
/// MacBook models but the panels are not, so this reads a little wide on
/// 15"/16" machines until adjusted.
pub const DEFAULT_MACBOOK_NOTCH: DisplayNotch = DisplayNotch {
    x: 0.438_492_063_492_063_5,
    width: 0.122_354_497_354_497_35,
    height: 0.032_586_558_044_806_514,
};

impl NotchConfiguration {
    /// Notch rect to draw, in fractions of the recorded video, or `None` when
    /// the overlay is switched off.
    pub fn resolve(&self, recorded: Option<DisplayNotch>) -> Option<DisplayNotch> {
        if !self.enabled {
            return None;
        }

        let base = recorded.unwrap_or(DEFAULT_MACBOOK_NOTCH);

        let width = self.width.unwrap_or(base.width).clamp(0.0, 1.0);
        let height = self.height.unwrap_or(base.height).clamp(0.0, 1.0);
        if width <= 0.0 || height <= 0.0 {
            return None;
        }

        let x = self.x.unwrap_or(base.x).clamp(0.0, 1.0 - width);

        Some(DisplayNotch { x, width, height })
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct BackgroundConfiguration {
    pub source: BackgroundSource,
    pub blur: f64,
    pub padding: f64,
    pub rounding: f64,
    pub rounding_type: CornerStyle,
    pub inset: u32,
    pub inset_style: Option<InsetStyle>,
    pub crop: Option<Crop>,
    /// Normalized (0-1) center of the display rect in output-frame space.
    /// `None` keeps the display centered. When a frame is active this is the
    /// center of the framed card (chrome included), not the bare video.
    pub display_position: Option<XY<f64>>,
    pub shadow: f32,
    pub advanced_shadow: Option<ShadowConfiguration>,
    pub border: Option<BorderConfiguration>,
    /// Decorative frame around the recording. `None` (or `FrameStyle::None`)
    /// renders the bare video exactly as before the feature existed.
    pub frame: Option<FrameConfiguration>,
    /// Redraws the recording device's physical notch over the capture. Distinct
    /// from `frame`: the decorative MacBook style is a mockup, this restores
    /// something the capture really did hide, and the two are independent.
    pub notch: Option<NotchConfiguration>,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct InsetStyle {
    pub color: Color,
    pub opacity: f32,
}

impl Default for InsetStyle {
    fn default() -> Self {
        Self {
            color: [0; 3],
            opacity: 50.0,
        }
    }
}

impl Default for BorderConfiguration {
    fn default() -> Self {
        Self {
            enabled: false,
            width: 5.0,
            color: [255, 255, 255], // White
            opacity: 80.0,          // 80% opacity
        }
    }
}

impl Default for BackgroundConfiguration {
    fn default() -> Self {
        Self {
            source: BackgroundSource::default(),
            blur: 0.0,
            padding: 0.0,
            rounding: 0.0,
            rounding_type: CornerStyle::default(),
            inset: 0,
            inset_style: None,
            crop: None,
            display_position: None,
            shadow: 73.6,
            advanced_shadow: Some(ShadowConfiguration::default()),
            border: None, // Border is disabled by default for backwards compatibility
            frame: None,  // No decorative frame by default
            notch: None,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum CameraXPosition {
    Left,
    Center,
    #[default]
    Right,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum CameraYPosition {
    Top,
    #[default]
    Bottom,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CameraPosition {
    pub x: CameraXPosition,
    pub y: CameraYPosition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub enum BackgroundBlurMode {
    #[default]
    Off,
    Light,
    Heavy,
    Remove,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct BackgroundBlurConfig {
    pub mode: BackgroundBlurMode,
}

impl BackgroundBlurConfig {
    pub fn removes_background(&self) -> bool {
        cfg!(target_os = "macos") && self.mode == BackgroundBlurMode::Remove
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self.mode,
            BackgroundBlurMode::Light | BackgroundBlurMode::Heavy
        ) || self.removes_background()
    }
}

impl Default for BackgroundBlurConfig {
    fn default() -> Self {
        Self {
            mode: BackgroundBlurMode::Off,
        }
    }
}

/// Parametric color grade for a single layer (screen or camera). Every field
/// except `intensity` has 0 as its identity, so a default struct renders
/// exactly like no grade at all. Adjustment fields are normalized: -1..1 for
/// bipolar controls, 0..1 for unipolar ones.
#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ColorCorrection {
    /// UI preset id ("none", "cinematic", ..., or "custom"). The renderer
    /// ignores this; the numeric fields below are the source of truth.
    pub preset: String,
    /// 0..1 master strength applied to every adjustment except `grain`,
    /// which has its own dedicated control.
    pub intensity: f32,
    /// -1..1, full scale is ±1.5 stops.
    pub exposure: f32,
    /// -1..1 around a mid-gray pivot.
    pub contrast: f32,
    /// -1..1; -1 is grayscale.
    pub saturation: f32,
    /// -1..1; positive warms, negative cools.
    pub temperature: f32,
    /// -1..1; positive shifts magenta, negative green.
    pub tint: f32,
    /// 0..1 lifted-blacks film fade.
    pub fade: f32,
    /// -1..1 teal-shadows/orange-highlights split toning (negative reverses).
    pub split_tone: f32,
    /// 0..1 edge darkening within the layer's own rect.
    pub vignette: f32,
    /// 0..1 animated film grain.
    pub grain: f32,
}

impl ColorCorrection {
    pub const PRESET_NONE: &'static str = "none";
}

impl Default for ColorCorrection {
    fn default() -> Self {
        Self {
            preset: Self::PRESET_NONE.to_string(),
            intensity: 1.0,
            exposure: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            temperature: 0.0,
            tint: 0.0,
            fade: 0.0,
            split_tone: 0.0,
            vignette: 0.0,
            grain: 0.0,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ColorCorrectionConfiguration {
    pub screen: ColorCorrection,
    pub camera: ColorCorrection,
    /// Whether the screen grade also covers the rendered cursor. On by
    /// default so the pointer reads as part of the graded footage; off keeps
    /// it crisp for legibility over vignettes and grain.
    pub grade_cursor: bool,
}

impl Default for ColorCorrectionConfiguration {
    fn default() -> Self {
        Self {
            screen: ColorCorrection::default(),
            camera: ColorCorrection::default(),
            grade_cursor: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct Camera {
    pub hide: bool,
    pub mirror: bool,
    pub position: CameraPosition,
    /// Normalized (0-1) center of the camera rect in output-frame space.
    /// Overrides `position` when set.
    pub manual_position: Option<XY<f64>>,
    pub size: f32,
    #[serde(alias = "zoom_size")]
    pub zoom_size: Option<f32>,
    pub rounding: f32,
    pub shadow: f32,
    #[serde(alias = "advanced_shadow")]
    pub advanced_shadow: Option<ShadowConfiguration>,
    pub shape: CameraShape,
    #[serde(alias = "rounding_type")]
    pub rounding_type: CornerStyle,
    #[serde(default = "Camera::default_scale_during_zoom")]
    pub scale_during_zoom: f32,
    #[serde(default)]
    pub background_blur: BackgroundBlurConfig,
    #[serde(default)]
    pub beauty_smoothing: f32,
    #[serde(default)]
    pub beauty_whitening: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub enum CameraShape {
    #[default]
    Square,
    Source,
}

impl Camera {
    pub fn default_zoom_size() -> f32 {
        60.0
    }

    fn default_rounding() -> f32 {
        100.0
    }

    fn default_scale_during_zoom() -> f32 {
        0.7
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            hide: false,
            mirror: false,
            position: CameraPosition::default(),
            manual_position: None,
            size: 30.0,
            zoom_size: Some(Self::default_zoom_size()),
            rounding: Self::default_rounding(),
            shadow: 62.5,
            advanced_shadow: Some(ShadowConfiguration {
                size: 33.9,
                opacity: 44.2,
                blur: 10.5,
            }),
            shape: CameraShape::Square,
            rounding_type: CornerStyle::default(),
            scale_during_zoom: Self::default_scale_during_zoom(),
            background_blur: BackgroundBlurConfig::default(),
            beauty_smoothing: 0.0,
            beauty_whitening: 0.0,
        }
    }
}

impl Default for ShadowConfiguration {
    fn default() -> Self {
        Self {
            size: 14.4,
            opacity: 68.1,
            blur: 3.8,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub enum StereoMode {
    #[default]
    Stereo,
    MonoL,
    MonoR,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum VoiceIsolation {
    Light,
    #[default]
    Balanced,
    Strong,
}

impl VoiceIsolation {
    pub fn strength(self) -> f32 {
        match self {
            Self::Light => 0.7,
            Self::Balanced => 0.9,
            Self::Strong => 0.98,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AudioConfiguration {
    pub mute: bool,
    pub improve: bool,
    pub isolation: VoiceIsolation,
    pub auto_level: bool,
    pub mic_volume_db: f32,
    pub mic_stereo_mode: StereoMode,
    pub system_volume_db: f32,
}

impl Default for AudioConfiguration {
    fn default() -> Self {
        Self {
            mute: false,
            improve: false,
            isolation: VoiceIsolation::default(),
            auto_level: false,
            mic_volume_db: 0.0,
            mic_stereo_mode: StereoMode::default(),
            system_volume_db: 0.0,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum VoiceEqPreset {
    #[default]
    Natural,
    Clear,
    Warm,
    Bright,
    Broadcast,
    Custom,
}

impl VoiceEqPreset {
    pub const ALL: [Self; 5] = [
        Self::Natural,
        Self::Clear,
        Self::Warm,
        Self::Bright,
        Self::Broadcast,
    ];
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum VoiceDeclick {
    #[default]
    Off,
    Light,
    Strong,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VoiceEqBand {
    pub hz: f32,
    pub gain_db: f32,
    #[serde(default = "VoiceEqBand::default_q")]
    pub q: f32,
}

impl VoiceEqBand {
    const fn new(hz: f32, gain_db: f32, q: f32) -> Self {
        Self { hz, gain_db, q }
    }

    fn default_q() -> f32 {
        1.0
    }

    fn sanitized(self, kind: VoiceEqBandKind, fallback: Self) -> Self {
        Self {
            hz: clamp_finite(self.hz, kind.hz_range(), fallback.hz),
            gain_db: clamp_finite(self.gain_db, VoiceEq::GAIN_RANGE, fallback.gain_db),
            q: clamp_finite(self.q, VoiceEq::Q_RANGE, fallback.q),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VoiceEqBandKind {
    Low,
    LowMid,
    HighMid,
    High,
}

impl VoiceEqBandKind {
    pub const ALL: [Self; 4] = [Self::Low, Self::LowMid, Self::HighMid, Self::High];

    pub fn hz_range(self) -> (f32, f32) {
        match self {
            Self::Low => (40.0, 600.0),
            Self::LowMid => (100.0, 2_000.0),
            Self::HighMid => (600.0, 10_000.0),
            Self::High => (2_000.0, 16_000.0),
        }
    }

    pub fn is_shelf(self) -> bool {
        matches!(self, Self::Low | Self::High)
    }
}

/// `enabled` bypasses the EQ without losing it; de-click runs on its own
/// switch.
#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct VoiceEq {
    pub enabled: bool,
    pub preset: VoiceEqPreset,
    pub high_pass: bool,
    pub high_pass_hz: f32,
    pub low: VoiceEqBand,
    pub low_mid: VoiceEqBand,
    pub high_mid: VoiceEqBand,
    pub high: VoiceEqBand,
    pub declick: VoiceDeclick,
}

impl Default for VoiceEq {
    fn default() -> Self {
        Self::from_preset(VoiceEqPreset::Natural)
    }
}

impl VoiceEq {
    pub const GAIN_RANGE: (f32, f32) = (-12.0, 12.0);
    pub const Q_RANGE: (f32, f32) = (0.3, 4.0);
    pub const HIGH_PASS_RANGE: (f32, f32) = (20.0, 300.0);

    pub fn from_preset(preset: VoiceEqPreset) -> Self {
        let (high_pass_hz, low, low_mid, high_mid, high) = match preset {
            VoiceEqPreset::Natural | VoiceEqPreset::Custom => (
                80.0,
                VoiceEqBand::new(150.0, 0.0, 0.7),
                VoiceEqBand::new(300.0, -2.0, 1.0),
                VoiceEqBand::new(3_500.0, 1.5, 0.8),
                VoiceEqBand::new(10_000.0, 0.0, 0.7),
            ),
            VoiceEqPreset::Clear => (
                90.0,
                VoiceEqBand::new(150.0, -1.5, 0.7),
                VoiceEqBand::new(320.0, -3.0, 1.2),
                VoiceEqBand::new(3_500.0, 3.5, 0.9),
                VoiceEqBand::new(10_000.0, 2.0, 0.7),
            ),
            VoiceEqPreset::Warm => (
                70.0,
                VoiceEqBand::new(160.0, 3.0, 0.7),
                VoiceEqBand::new(400.0, -1.0, 1.0),
                VoiceEqBand::new(3_000.0, 1.0, 0.8),
                VoiceEqBand::new(9_000.0, -2.0, 0.7),
            ),
            VoiceEqPreset::Bright => (
                100.0,
                VoiceEqBand::new(180.0, -2.0, 0.7),
                VoiceEqBand::new(350.0, -2.0, 1.0),
                VoiceEqBand::new(4_500.0, 3.0, 0.8),
                VoiceEqBand::new(10_000.0, 4.5, 0.7),
            ),
            VoiceEqPreset::Broadcast => (
                80.0,
                VoiceEqBand::new(110.0, 3.5, 0.7),
                VoiceEqBand::new(380.0, -3.5, 1.4),
                VoiceEqBand::new(2_800.0, 3.0, 1.0),
                VoiceEqBand::new(9_000.0, 2.5, 0.7),
            ),
        };
        Self {
            enabled: true,
            preset,
            high_pass: true,
            high_pass_hz,
            low,
            low_mid,
            high_mid,
            high,
            declick: VoiceDeclick::Off,
        }
    }

    pub fn with_preset(self, preset: VoiceEqPreset) -> Self {
        Self {
            enabled: self.enabled,
            declick: self.declick,
            ..Self::from_preset(preset)
        }
    }

    pub fn band(&self, kind: VoiceEqBandKind) -> VoiceEqBand {
        match kind {
            VoiceEqBandKind::Low => self.low,
            VoiceEqBandKind::LowMid => self.low_mid,
            VoiceEqBandKind::HighMid => self.high_mid,
            VoiceEqBandKind::High => self.high,
        }
    }

    pub fn band_mut(&mut self, kind: VoiceEqBandKind) -> &mut VoiceEqBand {
        match kind {
            VoiceEqBandKind::Low => &mut self.low,
            VoiceEqBandKind::LowMid => &mut self.low_mid,
            VoiceEqBandKind::HighMid => &mut self.high_mid,
            VoiceEqBandKind::High => &mut self.high,
        }
    }

    pub fn sanitized(&self) -> Self {
        let fallback = Self::from_preset(self.preset);
        let mut clean = *self;
        clean.high_pass_hz = clamp_finite(
            self.high_pass_hz,
            Self::HIGH_PASS_RANGE,
            fallback.high_pass_hz,
        );
        for kind in VoiceEqBandKind::ALL {
            *clean.band_mut(kind) = self.band(kind).sanitized(kind, fallback.band(kind));
        }
        clean
    }

    pub fn shapes_tone(&self) -> bool {
        self.enabled
            && (self.high_pass
                || VoiceEqBandKind::ALL
                    .iter()
                    .any(|kind| self.sanitized().band(*kind).gain_db.abs() >= 0.01))
    }

    pub fn is_active(&self) -> bool {
        self.shapes_tone() || self.declick != VoiceDeclick::Off
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CursorType {
    #[default]
    Auto,
    // Legacy, unused by the renderer; kept so old configs keep loading.
    Pointer,
    Circle,
    #[serde(rename = "macos")]
    MacOS,
    #[serde(rename = "tahoe")]
    MacOSTahoe,
    Windows,
    Shouzhuo,
    FluidSkydive,
    FluidClassic,
    FluidOsu,
    FluidDot,
}

impl CursorType {
    /// The asset family an explicit selection forces; `None` renders exactly
    /// what was recorded.
    pub fn family(&self) -> Option<CursorFamily> {
        match self {
            Self::MacOS => Some(CursorFamily::MacOS),
            Self::MacOSTahoe => Some(CursorFamily::MacOSTahoe),
            Self::Windows => Some(CursorFamily::Windows),
            Self::Auto
            | Self::Pointer
            | Self::Circle
            | Self::Shouzhuo
            | Self::FluidSkydive
            | Self::FluidClassic
            | Self::FluidOsu
            | Self::FluidDot => None,
        }
    }

    pub fn fluid_style_index(&self) -> Option<u32> {
        match self {
            Self::FluidSkydive => Some(0),
            Self::FluidClassic => Some(1),
            Self::FluidOsu => Some(2),
            Self::FluidDot => Some(3),
            _ => None,
        }
    }

    pub fn is_shouzhuo(&self) -> bool {
        matches!(self, Self::Shouzhuo)
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ShouzhuoCursorTheme {
    #[default]
    Shouzhuo,
    Claude,
    Github,
    Deepseek,
    Vermilion,
}

impl ShouzhuoCursorTheme {
    pub fn accent_rgb(self) -> [u8; 3] {
        match self {
            Self::Shouzhuo | Self::Github => [47, 129, 247],
            Self::Claude => [217, 119, 87],
            Self::Deepseek => [77, 107, 254],
            Self::Vermilion => [208, 59, 47],
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CursorTrailStyle {
    #[default]
    None,
    Comet,
    Neon,
    Beads,
    Minimal,
    Fluid,
}

impl CursorTrailStyle {
    pub fn shader_index(self) -> Option<u32> {
        match self {
            Self::None => None,
            Self::Comet => Some(0),
            Self::Neon => Some(1),
            Self::Beads => Some(2),
            Self::Minimal => Some(3),
            Self::Fluid => Some(4),
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct CursorTrailConfig {
    pub enabled: bool,
    pub style: CursorTrailStyle,
    pub preset: String,
    pub width: f32,
    pub duration_ms: f32,
    pub opacity: f32,
    pub glow_strength: f32,
    pub morph_start_speed: f32,
    pub morph_full_speed: f32,
    pub physics_motion_blur: bool,
    pub directional_recovery: bool,
    pub max_nodes: u32,
    pub custom_color: String,
    pub custom_accent: String,
    pub custom_trail_color: String,
}

impl Default for CursorTrailConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            style: CursorTrailStyle::None,
            preset: "mist".to_string(),
            width: 10.5,
            duration_ms: 175.0,
            opacity: 0.48,
            glow_strength: 0.22,
            morph_start_speed: 240.0,
            morph_full_speed: 1050.0,
            physics_motion_blur: false,
            directional_recovery: true,
            max_nodes: 64,
            custom_color: "#DCE4F0".to_string(),
            custom_accent: "#7EC8FF".to_string(),
            custom_trail_color: String::new(),
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct CursorFollowTagConfig {
    pub enabled: bool,
    pub label: String,
    pub theme: ShouzhuoCursorTheme,
    pub custom_color: Option<String>,
    pub stiffness: f32,
    pub damping: f32,
}

impl Default for CursorFollowTagConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            label: "Cursor".to_string(),
            theme: ShouzhuoCursorTheme::Shouzhuo,
            custom_color: None,
            stiffness: 280.0,
            damping: 26.0,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct CursorRippleConfig {
    pub enabled: bool,
    pub color: Color,
    pub strength: f32,
    pub size: f32,
    pub duration: f32,
}

impl Default for CursorRippleConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            color: [71, 133, 255],
            strength: Self::DEFAULT_STRENGTH,
            size: Self::DEFAULT_SIZE,
            duration: Self::DEFAULT_DURATION,
        }
    }
}

impl CursorRippleConfig {
    pub const DEFAULT_STRENGTH: f32 = 0.7;
    pub const DEFAULT_SIZE: f32 = 1.0;
    pub const DEFAULT_DURATION: f32 = 0.6;

    pub const STRENGTH_RANGE: (f32, f32) = (0.0, 1.0);
    pub const SIZE_RANGE: (f32, f32) = (0.25, 3.0);
    pub const DURATION_RANGE: (f32, f32) = (0.2, 1.5);

    pub fn strength_clamped(&self) -> f32 {
        clamp_finite(self.strength, Self::STRENGTH_RANGE, Self::DEFAULT_STRENGTH)
    }

    pub fn size_clamped(&self) -> f32 {
        clamp_finite(self.size, Self::SIZE_RANGE, Self::DEFAULT_SIZE)
    }

    pub fn duration_clamped(&self) -> f32 {
        clamp_finite(self.duration, Self::DURATION_RANGE, Self::DEFAULT_DURATION)
    }
}

fn clamp_finite(value: f32, range: (f32, f32), fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(range.0, range.1)
    } else {
        fallback
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CursorAnimationStyle {
    Slow,
    Smooth,
    #[default]
    #[serde(alias = "regular", alias = "quick", alias = "rapid")]
    Mellow,
    Fast,
    Custom,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug)]
pub struct CursorSmoothingPreset {
    pub tension: f32,
    pub mass: f32,
    pub friction: f32,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClickSpringConfig {
    pub tension: f32,
    pub mass: f32,
    pub friction: f32,
}

impl Default for ClickSpringConfig {
    fn default() -> Self {
        Self {
            tension: 530.0,
            mass: 1.0,
            friction: 40.0,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ScreenMovementSpring {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

impl Default for ScreenMovementSpring {
    fn default() -> Self {
        Self {
            stiffness: 200.0,
            damping: 40.0,
            mass: 2.25,
        }
    }
}

impl CursorAnimationStyle {
    pub fn preset(self) -> Option<CursorSmoothingPreset> {
        match self {
            Self::Slow => Some(CursorSmoothingPreset {
                tension: 200.0,
                mass: 2.25,
                friction: 40.0,
            }),
            Self::Smooth => Some(CursorSmoothingPreset {
                tension: 80.0,
                mass: 2.5,
                friction: 28.0,
            }),
            Self::Mellow => Some(CursorSmoothingPreset {
                tension: 470.0,
                mass: 3.0,
                friction: 70.0,
            }),
            Self::Fast => Some(CursorSmoothingPreset {
                tension: 380.0,
                mass: 1.0,
                friction: 30.0,
            }),
            Self::Custom => None,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct CursorConfiguration {
    pub hide: bool,
    pub hide_when_idle: bool,
    pub hide_when_idle_delay: f32,
    pub size: u32,
    r#type: CursorType,
    pub animation_style: CursorAnimationStyle,
    pub tension: f32,
    pub mass: f32,
    pub friction: f32,
    pub raw: bool,
    pub motion_blur: f32,
    pub use_svg: bool,
    #[serde(default = "CursorConfiguration::default_rotation_amount")]
    pub rotation_amount: f32,
    #[serde(default)]
    pub base_rotation: f32,
    #[serde(default)]
    pub click_spring: Option<ClickSpringConfig>,
    #[serde(default)]
    pub stop_movement_in_last_seconds: Option<f32>,
    #[serde(default)]
    pub ripple: CursorRippleConfig,
    #[serde(default)]
    pub shouzhuo_theme: ShouzhuoCursorTheme,
    #[serde(default)]
    pub click_bounce: bool,
    #[serde(default = "CursorConfiguration::default_adaptive_tilt_tier")]
    pub adaptive_tilt_tier: String,
    #[serde(default)]
    pub trail: Option<CursorTrailConfig>,
    #[serde(default)]
    pub follow_tag: Option<CursorFollowTagConfig>,
}

impl Default for CursorConfiguration {
    fn default() -> Self {
        let animation_style = CursorAnimationStyle::default();
        let mut config = Self {
            hide: false,
            hide_when_idle: false,
            hide_when_idle_delay: Self::default_hide_when_idle_delay(),
            size: 100,
            r#type: CursorType::default(),
            animation_style,
            tension: 470.0,
            mass: 3.0,
            friction: 70.0,
            raw: false,
            // Matches default_screen_motion_blur (the editor drives both
            // fields with one slider, and load() re-couples them).
            motion_blur: 1.0,
            // Default to the real captured OS cursor bitmaps on both macOS and
            // Windows; users can opt into SVG redraws or explicit families.
            use_svg: false,
            rotation_amount: Self::default_rotation_amount(),
            base_rotation: 0.0,
            click_spring: None,
            stop_movement_in_last_seconds: None,
            ripple: CursorRippleConfig::default(),
            shouzhuo_theme: ShouzhuoCursorTheme::default(),
            click_bounce: false,
            adaptive_tilt_tier: Self::default_adaptive_tilt_tier(),
            trail: None,
            follow_tag: None,
        };

        if let Some(preset) = animation_style.preset() {
            config.tension = preset.tension;
            config.mass = preset.mass;
            config.friction = preset.friction;
        }

        config
    }
}
impl CursorConfiguration {
    fn default_hide_when_idle_delay() -> f32 {
        2.0
    }

    fn default_rotation_amount() -> f32 {
        0.15
    }

    fn default_adaptive_tilt_tier() -> String {
        "default".to_string()
    }

    pub fn cursor_type(&self) -> &CursorType {
        &self.r#type
    }

    pub fn set_cursor_type(&mut self, cursor_type: CursorType) {
        self.r#type = cursor_type;
    }

    pub fn click_spring_config(&self) -> ClickSpringConfig {
        self.click_spring.unwrap_or_default()
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct HotkeysConfiguration {
    show: bool,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct TimelineSegment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, rename = "recordingSegment")]
    pub recording_clip: u32,
    pub timescale: f64,
    pub start: f64,
    pub end: f64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_audio_mode: Option<ClipSpeedAudioMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_cursor: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_eq: Option<VoiceEq>,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ClipSpeedAudioMode {
    #[default]
    Mute,
    MaintainPitch,
    MatchSpeed,
}

impl TimelineSegment {
    pub fn hides_cursor(&self) -> bool {
        self.hide_cursor.unwrap_or(false)
    }

    pub fn active_voice_eq(&self) -> Option<VoiceEq> {
        self.voice_eq
            .filter(VoiceEq::is_active)
            .map(|voice_eq| voice_eq.sanitized())
    }

    pub fn volume(&self) -> f64 {
        self.volume
            .filter(|volume| volume.is_finite())
            .unwrap_or(1.0)
            .clamp(0.0, 2.0)
    }

    fn interpolate_time(&self, tick: f64) -> Option<f64> {
        if tick > self.duration() {
            None
        } else {
            Some(self.start + tick * self.timescale)
        }
    }

    /// in seconds
    pub fn duration(&self) -> f64 {
        (self.end - self.start) / self.timescale
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq, Copy)]
#[serde(rename_all = "kebab-case")]
pub enum GlideDirection {
    #[default]
    None,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ZoomEasing {
    #[default]
    Default,
    None,
    EaseIn,
    QuadIn,
    CubicIn,
    EaseOut,
    QuadOut,
    CubicOut,
    EaseInOut,
    QuadInOut,
    CubicInOut,
    BackOut,
    Linear,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ZoomSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub source_slices: Vec<ZoomSourceSlice>,
    pub amount: f64,
    pub mode: ZoomMode,
    #[serde(default)]
    pub glide_direction: GlideDirection,
    #[serde(default = "ZoomSegment::default_glide_speed")]
    pub glide_speed: f64,
    #[serde(default)]
    pub instant_animation: bool,
    #[serde(default = "ZoomSegment::default_edge_snap_ratio")]
    pub edge_snap_ratio: f64,
    #[serde(default)]
    pub easing: ZoomEasing,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ZoomSourceSlice {
    pub phase_start: f64,
    pub phase_end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording_segment: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_end: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trim: Option<ZoomSliceTrim>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_offset: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ZoomSliceTrim {
    pub start: f64,
    pub end: f64,
}

impl ZoomSegment {
    fn default_glide_speed() -> f64 {
        0.5
    }

    fn default_edge_snap_ratio() -> f64 {
        0.25
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub enum ZoomMode {
    Auto,
    Manual { x: f32, y: f32 },
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "camelCase")]
pub enum MaskKind {
    Sensitive,
    Highlight,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaskEffectContract {
    pub blur_encoding_offset: f64,
    pub default_amount: f64,
    pub min_amount: f64,
    pub max_amount: f64,
}

static MASK_EFFECT_CONTRACT: LazyLock<MaskEffectContract> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../mask-effects.json"))
        .expect("embedded mask effect contract must be valid JSON")
});

pub fn mask_effect_contract() -> &'static MaskEffectContract {
    &MASK_EFFECT_CONTRACT
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaskScalarKeyframe {
    pub time: f64,
    pub value: f64,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaskVectorKeyframe {
    pub time: f64,
    pub x: f64,
    pub y: f64,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaskKeyframes {
    #[serde(default)]
    pub position: Vec<MaskVectorKeyframe>,
    #[serde(default)]
    pub size: Vec<MaskVectorKeyframe>,
    #[serde(default)]
    pub intensity: Vec<MaskScalarKeyframe>,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MaskSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
    #[serde(default)]
    pub track: u32,
    #[serde(default = "MaskSegment::default_enabled")]
    pub enabled: bool,
    pub mask_type: MaskKind,
    pub center: XY<f64>,
    pub size: XY<f64>,
    #[serde(default)]
    pub feather: f64,
    #[serde(default = "MaskSegment::default_opacity")]
    pub opacity: f64,
    #[serde(default = "MaskSegment::default_pixelation")]
    pub pixelation: f64,
    #[serde(default)]
    pub darkness: f64,
    #[serde(default = "MaskSegment::default_fade_duration")]
    pub fade_duration: f64,
    #[serde(default)]
    pub keyframes: MaskKeyframes,
}

impl MaskSegment {
    fn default_enabled() -> bool {
        true
    }

    fn default_opacity() -> f64 {
        1.0
    }

    fn default_pixelation() -> f64 {
        mask_effect_contract().default_amount
    }

    fn default_fade_duration() -> f64 {
        0.15
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TextAnimation {
    None,
    #[default]
    Fade,
    SlideUp,
    SlideDown,
    SlideLeft,
    SlideRight,
    Pop,
    Zoom,
    Bounce,
    Wipe,
    Words,
    Letters,
    Tracking,
    Typewriter,
}

/// How a text segment's optional background hugs the text.
#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TextBackgroundStyle {
    /// One rounded rectangle behind the whole block.
    #[default]
    Box,
    /// A capsule: half-height radius and wider side padding.
    Pill,
    /// A marker stroke per laid-out line, hugging each line's ink.
    Highlight,
}

/// How a text segment shares the frame with the display recording. The
/// variants name where the TEXT sits; the display card makes room for it.
#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TextLayout {
    /// Text draws over the untouched display (the original behavior).
    #[default]
    Overlay,
    /// The display card shrinks and fades away; text owns the frame.
    Fullscreen,
    /// Text in the left half, display card contained in the right half.
    SplitLeft,
    /// Text in the right half, display card contained in the left half.
    SplitRight,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TextSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
    #[serde(default)]
    pub track: u32,
    #[serde(default = "TextSegment::default_enabled")]
    pub enabled: bool,
    #[serde(default = "TextSegment::default_content")]
    pub content: String,
    #[serde(default = "TextSegment::default_center")]
    pub center: XY<f64>,
    #[serde(default = "TextSegment::default_size")]
    pub size: XY<f64>,
    #[serde(default = "TextSegment::default_font_family")]
    pub font_family: String,
    #[serde(default = "TextSegment::default_font_size")]
    pub font_size: f32,
    #[serde(default = "TextSegment::default_font_weight")]
    pub font_weight: f32,
    #[serde(default)]
    pub italic: bool,
    #[serde(default = "TextSegment::default_color")]
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(default)]
    pub background_style: TextBackgroundStyle,
    #[serde(default)]
    pub uppercase: bool,
    /// Outline px at the 1080p reference height, like `font_size`; 0 disables.
    #[serde(default)]
    pub stroke_width: f32,
    #[serde(default = "TextSegment::default_stroke_color")]
    pub stroke_color: String,
    /// Second colour of a horizontal gradient that starts at `color`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gradient_color: Option<String>,
    /// 0..1 soft halo strength in the text colour.
    #[serde(default)]
    pub glow: f32,
    /// Legacy symmetric fade. Superseded by the animation fields below; kept
    /// so configs written by new builds still fade in old builds. The
    /// `text_anim_version` migration seeds the animation durations from it.
    #[serde(default = "TextSegment::default_fade_duration")]
    pub fade_duration: f64,
    #[serde(default)]
    pub align: TextAlign,
    /// Px at the 1080p reference height, like `font_size`.
    #[serde(default)]
    pub letter_spacing: f32,
    #[serde(default = "TextSegment::default_line_height")]
    pub line_height: f32,
    #[serde(default = "TextSegment::default_opacity")]
    pub opacity: f32,
    #[serde(default)]
    pub shadow: f32,
    #[serde(default)]
    pub animation_in: TextAnimation,
    #[serde(default)]
    pub animation_out: TextAnimation,
    #[serde(default = "TextSegment::default_fade_duration")]
    pub animation_in_duration: f64,
    #[serde(default = "TextSegment::default_fade_duration")]
    pub animation_out_duration: f64,
    #[serde(default)]
    pub layout: TextLayout,
    /// Seconds the display card takes to morph aside (and back) at the
    /// segment edges when `layout` is not `Overlay`.
    #[serde(default = "TextSegment::default_layout_transition")]
    pub layout_transition: f64,
}

impl TextSegment {
    fn default_enabled() -> bool {
        true
    }

    fn default_content() -> String {
        "Text".to_string()
    }

    fn default_center() -> XY<f64> {
        XY::new(0.5, 0.5)
    }

    fn default_size() -> XY<f64> {
        XY::new(0.35, 0.2)
    }

    fn default_font_family() -> String {
        "sans-serif".to_string()
    }

    fn default_font_size() -> f32 {
        48.0
    }

    fn default_font_weight() -> f32 {
        700.0
    }

    fn default_color() -> String {
        "#ffffff".to_string()
    }

    fn default_stroke_color() -> String {
        "#000000".to_string()
    }

    fn default_fade_duration() -> f64 {
        0.15
    }

    fn default_line_height() -> f32 {
        1.2
    }

    fn default_opacity() -> f32 {
        1.0
    }

    fn default_layout_transition() -> f64 {
        0.5
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum SceneMode {
    #[default]
    Default,
    CameraOnly,
    HideCamera,
    SplitScreen,
    /// Like [`SceneMode::SplitScreen`], but the screen and camera render as
    /// padded, rounded, shadowed cards floating over the background instead
    /// of full-bleed halves. Shares [`SplitLayout`] for per-pane pan/zoom.
    Floating,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct SplitLayout {
    pub screen_zoom: f64,
    pub screen_position: XY<f64>,
    pub camera_zoom: f64,
    pub camera_position: XY<f64>,
}

impl Default for SplitLayout {
    fn default() -> Self {
        Self {
            screen_zoom: 1.0,
            screen_position: XY::new(0.5, 0.5),
            camera_zoom: 1.0,
            camera_position: XY::new(0.5, 0.5),
        }
    }
}

fn default_scene_transition() -> f64 {
    0.3
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SceneSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
    #[serde(default)]
    pub mode: SceneMode,
    #[serde(default)]
    pub split_layout: Option<SplitLayout>,
    #[serde(default = "default_scene_transition")]
    pub transition_in: f64,
    #[serde(default = "default_scene_transition")]
    pub transition_out: f64,
}

// Shots cut straight into the pose; easing in and out is opt-in.
fn default_camera3d_transition() -> f64 {
    0.0
}

/// A 3D camera pose for the composed content plane. Angles are degrees.
///
/// Geometry: the content plane's longest side spans 2 world units, centered at
/// the origin facing +Z. `tilt_x`/`tilt_y`/`roll` orbit the CAMERA (Euler YXZ,
/// roll innermost); `rotate_x`/`rotate_y` rotate the CONTENT plane itself.
/// `zoom` is the camera DISTANCE in world units (larger = further = smaller on
/// screen); `fov` is the vertical field of view with no size compensation, so
/// apparent size ∝ 1 / (zoom · tan(fov/2)). `pan_x`/`pan_y` truck the camera in
/// its own plane (world units; +x moves the subject right, +y up).
#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Camera3DProperties {
    /// Camera orbit pitch.
    #[serde(default)]
    pub tilt_x: f64,
    /// Camera orbit yaw.
    #[serde(default)]
    pub tilt_y: f64,
    /// Camera roll (innermost camera rotation).
    #[serde(default)]
    pub roll: f64,
    /// Content plane pitch.
    #[serde(default)]
    pub rotate_x: f64,
    /// Content plane yaw.
    #[serde(default)]
    pub rotate_y: f64,
    #[serde(default = "Camera3DProperties::default_fov")]
    pub fov: f64,
    /// Camera distance in world units.
    #[serde(default = "Camera3DProperties::default_zoom")]
    pub zoom: f64,
    #[serde(default)]
    pub pan_x: f64,
    #[serde(default)]
    pub pan_y: f64,
}

impl Camera3DProperties {
    fn default_fov() -> f64 {
        45.0
    }

    fn default_zoom() -> f64 {
        2.0
    }
}

impl Default for Camera3DProperties {
    fn default() -> Self {
        Self {
            tilt_x: 0.0,
            tilt_y: 0.0,
            roll: 0.0,
            rotate_x: 0.0,
            rotate_y: 0.0,
            fov: Self::default_fov(),
            zoom: Self::default_zoom(),
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Camera3DBlurMode {
    #[default]
    None,
    Radial,
    Directional,
    TiltShift,
}

/// Screen-space focus blur applied over the composed frame while a 3d segment
/// is active (a UV-mask variable blur, not a depth-of-field). `strength` is a
/// blur radius in pixels at 1080p output height; the renderer scales it with
/// output size so preview and export match.
#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Camera3DBlur {
    #[serde(default)]
    pub mode: Camera3DBlurMode,
    #[serde(default)]
    pub strength: f64,
    /// Widens and flattens the sharp-to-blurred transition (0..1).
    #[serde(default)]
    pub falloff: f64,
    /// Focus center in screen UV (radial mode).
    #[serde(default = "Camera3DBlur::default_focus_x")]
    pub focus_x: f64,
    #[serde(default = "Camera3DBlur::default_focus_y")]
    pub focus_y: f64,
    /// Sharp region size: radius (radial) or band width (tilt-shift).
    #[serde(default = "Camera3DBlur::default_focus_size")]
    pub focus_size: f64,
    /// Degrees; blur direction (directional) or band angle (tilt-shift).
    #[serde(default)]
    pub angle: f64,
    /// Where the directional blur begins along its axis (0..1).
    #[serde(default = "Camera3DBlur::default_dir_position")]
    pub dir_position: f64,
    /// Swaps the gaussian kernel for a ring-disc bokeh kernel with highlight
    /// gain. Strength is capped at 20 while enabled.
    #[serde(default)]
    pub bokeh: bool,
}

impl Camera3DBlur {
    fn default_focus_x() -> f64 {
        0.37
    }

    fn default_focus_y() -> f64 {
        0.5
    }

    fn default_focus_size() -> f64 {
        0.5
    }

    fn default_dir_position() -> f64 {
        0.5
    }
}

impl Default for Camera3DBlur {
    fn default() -> Self {
        Self {
            mode: Camera3DBlurMode::None,
            strength: 0.0,
            falloff: 0.0,
            focus_x: Self::default_focus_x(),
            focus_y: Self::default_focus_y(),
            focus_size: Self::default_focus_size(),
            angle: 0.0,
            dir_position: Self::default_dir_position(),
            bokeh: false,
        }
    }
}

/// One scalar keyframe on a per-property track. Interpolation between two
/// keyframes is a linear value lerp with time remapped by a cubic bezier whose
/// P1 comes from the left keyframe's `out_easing` and P2 from the right one's
/// `in_easing` (a split-handle model). Absent handles default to cubic
/// ease-in-out: P1 [0.65, 0], P2 [0.35, 1].
#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Camera3DKeyframe {
    /// Seconds relative to the segment start.
    pub time: f64,
    pub value: f64,
    /// Bezier P1 for the track segment leaving this keyframe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_easing: Option<[f64; 2]>,
    /// Bezier P2 for the track segment entering this keyframe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_easing: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_spring: Option<Camera3DMotionSpring>,
}

/// Per-property keyframe tracks. A property with an empty track holds the
/// segment's base value; each track holds independently before its first and
/// after its last keyframe.
#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Camera3DTracks {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tilt_x: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tilt_y: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roll: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rotate_x: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rotate_y: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fov: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zoom: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pan_x: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pan_y: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blur_strength: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blur_falloff: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blur_focus_size: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blur_focus_x: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blur_focus_y: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blur_angle: Vec<Camera3DKeyframe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blur_dir_position: Vec<Camera3DKeyframe>,
}

impl Camera3DTracks {
    /// Every track, for whole-timeline operations like time remapping.
    pub fn all_tracks_mut(&mut self) -> [&mut Vec<Camera3DKeyframe>; 16] {
        [
            &mut self.tilt_x,
            &mut self.tilt_y,
            &mut self.roll,
            &mut self.rotate_x,
            &mut self.rotate_y,
            &mut self.fov,
            &mut self.zoom,
            &mut self.pan_x,
            &mut self.pan_y,
            &mut self.blur_strength,
            &mut self.blur_falloff,
            &mut self.blur_focus_size,
            &mut self.blur_focus_x,
            &mut self.blur_focus_y,
            &mut self.blur_angle,
            &mut self.blur_dir_position,
        ]
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Camera3DMotionSpring {
    #[serde(default = "Camera3DMotionSpring::full_range")]
    pub range: [f64; 2],
}

impl Camera3DMotionSpring {
    fn full_range() -> [f64; 2] {
        [0.0, 1.0]
    }
}

impl Default for Camera3DMotionSpring {
    fn default() -> Self {
        Self {
            range: Self::full_range(),
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Camera3DSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
    #[serde(default = "Camera3DSegment::default_enabled")]
    pub enabled: bool,
    /// Base pose; per-property tracks override individual values.
    #[serde(default)]
    pub properties: Camera3DProperties,
    #[serde(default)]
    pub blur: Camera3DBlur,
    #[serde(default)]
    pub tracks: Camera3DTracks,
    /// Seconds to ease from the flat frame into the pose at the segment start.
    #[serde(default = "default_camera3d_transition")]
    pub transition_in: f64,
    /// Seconds to ease back to the flat frame before the segment end.
    #[serde(default = "default_camera3d_transition")]
    pub transition_out: f64,
    #[serde(default = "Camera3DSegment::default_join_duration")]
    pub join_duration: Option<f64>,
}

impl Camera3DSegment {
    fn default_join_duration() -> Option<f64> {
        Some(0.75)
    }

    fn default_enabled() -> bool {
        true
    }
}

/// A timeline-positioned audio clip (background music or imported audio).
///
/// Unlike the recording's mic/system audio (which is keyed to recording clips),
/// these segments live in output/timeline time exactly like zoom/text/mask
/// segments. `path` is resolved relative to the project directory so projects
/// stay portable when moved.
#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AudioTrackSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
    #[serde(default)]
    pub track: u32,
    pub path: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default = "AudioTrackSegment::default_enabled")]
    pub enabled: bool,
    /// Offset into the source audio file (seconds) at which playback begins.
    #[serde(default)]
    pub trim_start: f64,
    #[serde(default)]
    pub volume_db: f32,
    #[serde(default)]
    pub fade_in: f64,
    #[serde(default)]
    pub fade_out: f64,
    /// Source duration in seconds, persisted so the UI can clamp resizing
    /// without re-decoding the file.
    #[serde(default)]
    pub duration: Option<f64>,
}

impl AudioTrackSegment {
    pub const SILENCE_DB: f32 = -60.0;

    fn default_enabled() -> bool {
        true
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct StyleOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<BackgroundConfiguration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<Camera>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<CursorConfiguration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera_only_padding: Option<f64>,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct StyleSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
    pub track: u32,
    pub enabled: bool,
    pub name: String,
    pub overrides: StyleOverrides,
}

impl Default for StyleSegment {
    fn default() -> Self {
        Self {
            attachment: None,
            start: 0.0,
            end: 0.0,
            track: 0,
            enabled: true,
            name: "Style".to_string(),
            overrides: StyleOverrides::default(),
        }
    }
}

impl StyleSegment {
    pub fn is_active_at(&self, time: f64) -> bool {
        self.enabled && is_timeline_interval_active(self.start, self.end, time)
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct ImageSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<OverlayAttachment>,
    pub track: u32,
    pub enabled: bool,
    pub path: String,
    pub name: String,
    pub center: XY<f64>,
    pub size: XY<f64>,
    pub opacity: f32,
    pub rotation: f32,
    pub rounding: f32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub lock_aspect: bool,
}

impl Default for ImageSegment {
    fn default() -> Self {
        Self {
            attachment: None,
            start: 0.0,
            end: 0.0,
            track: 0,
            enabled: true,
            path: String::new(),
            name: "Image".to_string(),
            center: XY::new(0.5, 0.5),
            size: XY::new(0.3, 0.3),
            opacity: 1.0,
            rotation: 0.0,
            rounding: 0.0,
            flip_x: false,
            flip_y: false,
            lock_aspect: true,
        }
    }
}

impl ImageSegment {
    pub fn is_active_at(&self, time: f64) -> bool {
        self.enabled && is_timeline_interval_active(self.start, self.end, time)
    }
}

fn is_timeline_interval_active(start: f64, end: f64, time: f64) -> bool {
    time.is_finite()
        && start.is_finite()
        && end.is_finite()
        && start >= 0.0
        && end > start
        && time >= start
        && time < end
}

pub const MIN_CLIP_TRANSITION_DURATION: f64 = 0.05;
/// How long the cursor takes to fade out after entering a clip that hides it
/// (and to fade back in before leaving the hidden run).
pub const CLIP_CURSOR_FADE_SECS: f64 = 0.3;

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum ClipTransitionType {
    #[default]
    CrossFade,
    FadeThroughBlack,
    FadeThroughWhite,
    PushLeft,
    PushRight,
    PushUp,
    PushDown,
    WipeLeft,
    WipeRight,
    WipeUp,
    WipeDown,
    Zoom,
}

impl ClipTransitionType {
    pub const ALL: [Self; 12] = [
        Self::CrossFade,
        Self::FadeThroughBlack,
        Self::FadeThroughWhite,
        Self::PushLeft,
        Self::PushRight,
        Self::PushUp,
        Self::PushDown,
        Self::WipeLeft,
        Self::WipeRight,
        Self::WipeUp,
        Self::WipeDown,
        Self::Zoom,
    ];

    pub fn wire_name(self) -> &'static str {
        match self {
            Self::CrossFade => "cross-fade",
            Self::FadeThroughBlack => "fade-through-black",
            Self::FadeThroughWhite => "fade-through-white",
            Self::PushLeft => "push-left",
            Self::PushRight => "push-right",
            Self::PushUp => "push-up",
            Self::PushDown => "push-down",
            Self::WipeLeft => "wipe-left",
            Self::WipeRight => "wipe-right",
            Self::WipeUp => "wipe-up",
            Self::WipeDown => "wipe-down",
            Self::Zoom => "zoom",
        }
    }

    pub fn from_wire_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.wire_name() == name)
    }

    pub fn legacy_fallback(self) -> Self {
        match self {
            Self::FadeThroughBlack | Self::FadeThroughWhite => Self::FadeThroughBlack,
            _ => Self::CrossFade,
        }
    }

    pub fn dips(self) -> bool {
        matches!(self, Self::FadeThroughBlack | Self::FadeThroughWhite)
    }
}

#[derive(Type, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClipTransition {
    pub segment_index: u32,
    #[serde(rename = "type")]
    pub kind: ClipTransitionType,
    pub duration: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClipTransitionIn {
    segment_index: u32,
    #[serde(rename = "type", default)]
    legacy_kind: Option<String>,
    #[serde(default)]
    effect: Option<String>,
    duration: f64,
}

impl<'de> Deserialize<'de> for ClipTransition {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = ClipTransitionIn::deserialize(deserializer)?;
        let parse = |name: Option<&str>| name.and_then(ClipTransitionType::from_wire_name);
        let kind = parse(wire.effect.as_deref())
            .or_else(|| parse(wire.legacy_kind.as_deref()))
            .unwrap_or_default();
        Ok(Self {
            segment_index: wire.segment_index,
            kind,
            duration: wire.duration,
        })
    }
}

fn deserialize_clip_transitions<'de, D>(deserializer: D) -> Result<Vec<ClipTransition>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let transitions = Vec::<ClipTransition>::deserialize(deserializer)?;
    let mut by_segment = BTreeMap::new();
    for transition in transitions {
        by_segment.insert(transition.segment_index, transition);
    }
    Ok(by_segment.into_values().collect())
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MainTrackGaps {
    #[serde(skip_serializing_if = "BTreeMap::is_empty", default)]
    pub before_clip: BTreeMap<String, f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trailing: Option<f64>,
    #[serde(skip)]
    #[specta(skip)]
    preserved_output_end: f64,
}

impl MainTrackGaps {
    fn is_empty(&self) -> bool {
        self.before_clip.is_empty() && self.trailing.is_none()
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TimelineConfiguration {
    pub segments: Vec<TimelineSegment>,
    #[serde(skip_serializing_if = "MainTrackGaps::is_empty", default)]
    pub main_track_gaps: MainTrackGaps,
    #[serde(
        default,
        deserialize_with = "deserialize_clip_transitions",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub transitions: Vec<ClipTransition>,
    pub zoom_segments: Vec<ZoomSegment>,
    #[serde(default)]
    pub scene_segments: Vec<SceneSegment>,
    #[serde(default)]
    pub mask_segments: Vec<MaskSegment>,
    #[serde(default)]
    pub text_segments: Vec<TextSegment>,
    #[serde(default)]
    pub caption_segments: Vec<CaptionTrackSegment>,
    #[serde(default)]
    pub keyboard_segments: Vec<crate::KeyboardTrackSegment>,
    #[serde(default)]
    pub audio_segments: Vec<AudioTrackSegment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub style_segments: Vec<StyleSegment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub image_segments: Vec<ImageSegment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shape_segments: Vec<crate::ShapeSegment>,
    // Explicit rename: the digit boundary makes rename_all's camelCase output
    // easy to second-guess, and the editor TypeScript hardcodes this name.
    #[serde(default, rename = "camera3dSegments")]
    pub camera3d_segments: Vec<Camera3DSegment>,
}

#[derive(Clone, Copy, Debug)]
pub struct TimelineSource<'a> {
    pub source_time: f64,
    pub segment_index: usize,
    pub segment: &'a TimelineSegment,
}

#[derive(Clone, Debug)]
pub struct TimelineSourceRange<'a> {
    pub output: Range<f64>,
    pub source_at_start: Option<TimelineSource<'a>>,
    pub source_frozen: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum TimelineFrameMapping<'a> {
    Gap {
        output_end: f64,
    },
    Single {
        source: TimelineSource<'a>,
        output_end: f64,
    },
    Transition {
        outgoing: TimelineSource<'a>,
        incoming: TimelineSource<'a>,
        kind: ClipTransitionType,
        progress: f64,
        duration: f64,
        output_end: f64,
    },
    /// The recording clock is paused under a fullscreen text segment: the
    /// frozen `source` frame stands until `output_end` (the hold's end in
    /// output time). Video shows the frozen frame (hidden behind the takeover
    /// anyway); audio renders silence.
    Hold {
        source: TimelineSource<'a>,
        output_end: f64,
    },
}

impl<'a> TimelineFrameMapping<'a> {
    pub fn primary_source(self) -> Option<TimelineSource<'a>> {
        match self {
            Self::Gap { .. } => None,
            Self::Single { source, .. } | Self::Hold { source, .. } => Some(source),
            Self::Transition { incoming, .. } => Some(incoming),
        }
    }

    fn output_end(self) -> f64 {
        match self {
            Self::Gap { output_end }
            | Self::Single { output_end, .. }
            | Self::Hold { output_end, .. }
            | Self::Transition { output_end, .. } => output_end,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CaptionTrackSegment {
    pub id: String,
    pub start: f64,
    pub end: f64,
    pub text: String,
    #[serde(default)]
    pub words: Vec<CaptionWord>,
    #[serde(default)]
    pub fade_duration_override: Option<f32>,
    #[serde(default)]
    pub linger_duration_override: Option<f32>,
    #[serde(default)]
    pub position_override: Option<String>,
    #[serde(default)]
    pub color_override: Option<String>,
    #[serde(default)]
    pub background_color_override: Option<String>,
    #[serde(default)]
    pub font_size_override: Option<u32>,
}

fn positive_gap(seconds: f64) -> f64 {
    if seconds.is_finite() && seconds > 0.0 {
        seconds
    } else {
        0.0
    }
}

impl TimelineConfiguration {
    pub fn gap_before(&self, index: usize) -> f64 {
        if self.main_track_gaps.before_clip.is_empty() {
            return 0.0;
        }
        self.segments
            .get(index)
            .and_then(|segment| segment.id.as_ref())
            .and_then(|id| self.main_track_gaps.before_clip.get(id))
            .copied()
            .map_or(0.0, positive_gap)
    }

    pub fn has_main_track_gaps(&self) -> bool {
        !self.main_track_gaps.before_clip.is_empty()
            && (0..self.segments.len()).any(|index| self.gap_before(index) > 0.0)
    }

    pub fn effective_transition(&self, segment_index: usize) -> Option<ClipTransition> {
        if segment_index == 0
            || segment_index >= self.segments.len()
            || self.gap_before(segment_index) > 0.0
        {
            return None;
        }

        debug_assert!(
            self.transitions.windows(2).all(|transitions| {
                transitions[0].segment_index <= transitions[1].segment_index
            })
        );

        let transition_position = self
            .transitions
            .partition_point(|transition| transition.segment_index as usize <= segment_index);
        let transition = self.transitions.get(transition_position.checked_sub(1)?)?;
        if transition.segment_index as usize != segment_index {
            return None;
        }
        if !transition.duration.is_finite() || transition.duration <= 0.0 {
            return None;
        }

        let maximum = self.segments[segment_index - 1]
            .duration()
            .min(self.segments[segment_index].duration())
            / 2.0;
        if !maximum.is_finite() || maximum < MIN_CLIP_TRANSITION_DURATION {
            return None;
        }

        Some(ClipTransition {
            duration: transition
                .duration
                .clamp(MIN_CLIP_TRANSITION_DURATION, maximum),
            ..*transition
        })
    }

    /// Output-time windows where a fullscreen text segment pauses the
    /// recording clock, sorted and merged. Empty for every project without
    /// fullscreen text — the mapping below then short-circuits to the exact
    /// pre-hold arithmetic.
    pub fn hold_windows(&self) -> Vec<(f64, f64)> {
        let mut windows: Vec<(f64, f64)> = self
            .text_segments
            .iter()
            .filter(|s| {
                s.enabled
                    && s.layout == TextLayout::Fullscreen
                    && valid_content_range(s.start, s.end)
            })
            .map(|s| (s.start, s.end))
            .collect();
        if windows.is_empty() {
            return windows;
        }
        windows.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut merged: Vec<(f64, f64)> = Vec::with_capacity(windows.len());
        for window in windows {
            match merged.last_mut() {
                Some(last) if window.0 <= last.1 => last.1 = last.1.max(window.1),
                _ => merged.push(window),
            }
        }
        merged
    }

    pub fn get_frame_mapping(&self, frame_time: f64) -> Option<TimelineFrameMapping<'_>> {
        let holds = self.hold_windows();
        if holds.is_empty() {
            return self
                .get_frame_mapping_unheld(frame_time)
                .or_else(|| self.independent_tail_mapping(frame_time));
        }

        if let Some((hold_start, hold_end)) = active_hold_window(&holds, frame_time) {
            let effective = hold_start - held_time_before(&holds, hold_start);
            let Some(mapping) = self.get_frame_mapping_unheld(effective) else {
                return self.independent_tail_mapping(frame_time);
            };
            let source = match mapping {
                TimelineFrameMapping::Gap { .. } => {
                    return Some(TimelineFrameMapping::Gap {
                        output_end: hold_end,
                    });
                }
                TimelineFrameMapping::Single { source, .. }
                | TimelineFrameMapping::Hold { source, .. } => source,
                TimelineFrameMapping::Transition { incoming, .. } => incoming,
            };
            return Some(TimelineFrameMapping::Hold {
                source,
                output_end: hold_end,
            });
        }

        let effective = frame_time - held_time_before(&holds, frame_time);
        let next_hold_start = holds
            .iter()
            .map(|(start, _)| *start)
            .find(|start| *start > frame_time);
        // The base mapping's output_end is in the un-held (gapless) domain;
        // put it back into output time and stop at the next hold so consumers
        // (audio chunking) never render contiguous recording samples across a
        // pause.
        let clamp_end = |output_end: f64| {
            let output_end = effective_to_output(&holds, output_end);
            next_hold_start.map_or(output_end, |hold| output_end.min(hold))
        };
        let Some(mut mapping) = self.get_frame_mapping_unheld(effective) else {
            return self.independent_tail_mapping(frame_time);
        };
        let unheld_end = mapping.output_end();
        // Removing a hold can round an exact output cut back into the outgoing span.
        if clamp_end(unheld_end) <= frame_time {
            let Some(next) = self.get_frame_mapping_unheld(unheld_end) else {
                return self.independent_tail_mapping(frame_time);
            };
            mapping = next;
        }
        Some(match mapping {
            TimelineFrameMapping::Gap { output_end } => TimelineFrameMapping::Gap {
                output_end: clamp_end(output_end),
            },
            TimelineFrameMapping::Single { source, output_end } => TimelineFrameMapping::Single {
                source,
                output_end: clamp_end(output_end),
            },
            TimelineFrameMapping::Transition {
                outgoing,
                incoming,
                kind,
                progress,
                duration,
                output_end,
            } => TimelineFrameMapping::Transition {
                outgoing,
                incoming,
                kind,
                progress,
                duration,
                output_end: clamp_end(output_end),
            },
            hold @ TimelineFrameMapping::Hold { .. } => hold,
        })
    }

    fn get_frame_mapping_unheld(&self, frame_time: f64) -> Option<TimelineFrameMapping<'_>> {
        if self.transitions.is_empty() && !self.has_main_track_gaps() {
            return self.get_segment_time_without_transitions(frame_time).map(
                |(source_time, segment, segment_index, output_end)| TimelineFrameMapping::Single {
                    source: TimelineSource {
                        source_time,
                        segment_index,
                        segment,
                    },
                    output_end,
                },
            );
        }

        let mut segment_start = 0.0;

        for (segment_index, segment) in self.segments.iter().enumerate() {
            let start_after_gap = segment_start + self.gap_before(segment_index);
            if frame_time >= segment_start && frame_time < start_after_gap {
                return Some(TimelineFrameMapping::Gap {
                    output_end: start_after_gap,
                });
            }
            segment_start = start_after_gap;
            let incoming = self.effective_transition(segment_index);
            let incoming_duration = incoming.as_ref().map_or(0.0, |value| value.duration);

            if let Some(transition) = incoming {
                let output_end = segment_start + transition.duration;
                if frame_time >= segment_start && frame_time < output_end {
                    let elapsed = frame_time - segment_start;
                    let outgoing_segment = &self.segments[segment_index - 1];
                    let outgoing_time = outgoing_segment.interpolate_time(
                        outgoing_segment.duration() - transition.duration + elapsed,
                    )?;
                    let incoming_time = segment.interpolate_time(elapsed)?;

                    return Some(TimelineFrameMapping::Transition {
                        outgoing: TimelineSource {
                            source_time: outgoing_time,
                            segment_index: segment_index - 1,
                            segment: outgoing_segment,
                        },
                        incoming: TimelineSource {
                            source_time: incoming_time,
                            segment_index,
                            segment,
                        },
                        kind: transition.kind,
                        progress: (elapsed / transition.duration).clamp(0.0, 1.0),
                        duration: transition.duration,
                        output_end,
                    });
                }
            }

            let next_transition = self.effective_transition(segment_index + 1);
            let next_duration = next_transition.as_ref().map_or(0.0, |value| value.duration);
            let single_start = segment_start + incoming_duration;
            let output_end = segment_start + segment.duration() - next_duration;

            if frame_time >= single_start && frame_time < output_end {
                let source_time = segment.interpolate_time(frame_time - segment_start)?;
                return Some(TimelineFrameMapping::Single {
                    source: TimelineSource {
                        source_time,
                        segment_index,
                        segment,
                    },
                    output_end,
                });
            }

            segment_start = output_end;
        }

        None
    }

    pub fn primary_source_ranges(&self, range: Range<f64>) -> Option<Vec<TimelineSourceRange<'_>>> {
        if !range.start.is_finite()
            || !range.end.is_finite()
            || range.start < 0.0
            || range.is_empty()
        {
            return None;
        }

        let mut ranges: Vec<TimelineSourceRange<'_>> = Vec::new();
        let mut time = range.start;
        while time < range.end {
            let mapping = self.get_frame_mapping(time)?;
            let end = mapping.output_end();
            if end <= time || !end.is_finite() {
                return None;
            }
            let end = end.min(range.end);
            let source_at_start = mapping.primary_source();
            let source_frozen = matches!(mapping, TimelineFrameMapping::Hold { .. });
            let segment_index = source_at_start.map(|source| source.segment_index);
            if let Some(previous) = ranges.last_mut()
                && previous.source_at_start.map(|source| source.segment_index) == segment_index
                && previous.source_frozen == source_frozen
            {
                previous.output.end = end;
            } else {
                ranges.push(TimelineSourceRange {
                    output: time..end,
                    source_at_start,
                    source_frozen,
                });
            }
            time = end;
        }
        Some(ranges)
    }

    pub fn get_segment_time(&self, frame_time: f64) -> Option<(f64, &TimelineSegment)> {
        let source = self.get_frame_mapping(frame_time)?.primary_source()?;
        Some((source.source_time, source.segment))
    }

    fn get_segment_time_without_transitions(
        &self,
        frame_time: f64,
    ) -> Option<(f64, &TimelineSegment, usize, f64)> {
        let mut accum_duration = 0.0;

        for (segment_index, segment) in self.segments.iter().enumerate() {
            if frame_time < accum_duration + segment.duration() {
                return segment
                    .interpolate_time(frame_time - accum_duration)
                    .map(|time| {
                        (
                            time,
                            segment,
                            segment_index,
                            accum_duration + segment.duration(),
                        )
                    });
            }

            accum_duration += segment.duration();
        }

        None
    }

    fn main_track_output_end(&self) -> f64 {
        let mut end = 0.0;
        for (index, segment) in self.segments.iter().enumerate() {
            end += self.gap_before(index);
            end -= self
                .effective_transition(index)
                .map_or(0.0, |transition| transition.duration);
            end += segment.duration();
        }
        effective_to_output_end(&self.hold_windows(), end)
    }

    fn independent_content_end(&self) -> f64 {
        let standalone = |attachment: &Option<OverlayAttachment>| {
            !matches!(attachment, Some(OverlayAttachment::Clip { .. }))
        };
        self.text_segments
            .iter()
            .filter(|row| row.enabled && standalone(&row.attachment))
            .map(|row| (row.start, row.end))
            .chain(
                self.image_segments
                    .iter()
                    .filter(|row| {
                        row.enabled
                            && !row.path.is_empty()
                            && row.opacity > 0.0
                            && standalone(&row.attachment)
                    })
                    .map(|row| (row.start, row.end)),
            )
            .chain(
                self.shape_segments
                    .iter()
                    .filter(|row| row.enabled && row.opacity > 0.0)
                    .map(|row| (row.start, row.end)),
            )
            .chain(
                self.audio_segments
                    .iter()
                    .filter(|row| {
                        row.enabled
                            && !row.path.is_empty()
                            && row.volume_db > AudioTrackSegment::SILENCE_DB
                            && standalone(&row.attachment)
                    })
                    .map(|row| (row.start, row.end)),
            )
            .filter(|(start, end)| valid_content_range(*start, *end))
            .map(|(_, end)| end)
            .fold(self.main_track_gaps.preserved_output_end, f64::max)
    }

    fn independent_tail_mapping(&self, frame_time: f64) -> Option<TimelineFrameMapping<'_>> {
        let output_end = self.independent_content_end();
        (frame_time >= 0.0 && frame_time < output_end)
            .then_some(TimelineFrameMapping::Gap { output_end })
    }

    pub fn has_independent_tail(&self) -> bool {
        let end = self.independent_content_end();
        end > 0.0 && end > self.main_track_output_end()
    }

    pub fn duration(&self) -> f64 {
        self.main_track_output_end()
            .max(self.independent_content_end())
    }

    pub fn preserve_output_end_for_render(&mut self) {
        self.main_track_gaps.preserved_output_end = self.independent_content_end();
    }

    /// Gapless-time windows covered by clips that hide the cursor, with
    /// touching windows merged so a run of hidden clips fades once at each
    /// end rather than at every boundary. A window opens where its clip's
    /// incoming transition starts and closes where the next transition
    /// starts, matching the frame mapping above.
    fn hidden_cursor_windows(&self) -> (Vec<(f64, f64)>, f64) {
        let mut windows: Vec<(f64, f64)> = Vec::new();
        let mut segment_start = 0.0;
        for (index, segment) in self.segments.iter().enumerate() {
            segment_start += self.gap_before(index);
            let next_duration = self
                .effective_transition(index + 1)
                .map_or(0.0, |transition| transition.duration);
            let end = segment_start + (segment.duration() - next_duration);
            if segment.hides_cursor() {
                match windows.last_mut() {
                    Some(last) if (last.1 - segment_start).abs() < 1e-9 => last.1 = end,
                    _ => windows.push((segment_start, end)),
                }
            }
            segment_start = end;
        }
        (windows, segment_start)
    }

    /// 0..1 multiplier for the cursor (and its click ripples) at an output
    /// time: 1 on ordinary clips, 0 inside a clip that hides the cursor, with
    /// a [`CLIP_CURSOR_FADE_SECS`] smoothstep ramp just inside each end of the
    /// hidden run. The ramp is skipped at the timeline's own start and end so
    /// the cursor never blinks in for a hidden first or last clip.
    pub fn cursor_visibility_at(&self, output_time: f64) -> f64 {
        if self.has_main_track_gaps()
            && matches!(
                self.get_frame_mapping(output_time),
                Some(TimelineFrameMapping::Gap { .. })
            )
        {
            return 0.0;
        }
        if !self.segments.iter().any(TimelineSegment::hides_cursor) {
            return 1.0;
        }
        let holds = self.hold_windows();
        let time = output_time - held_time_before(&holds, output_time);
        let (windows, total) = self.hidden_cursor_windows();
        for (start, end) in windows {
            if time < start || time >= end {
                continue;
            }
            let from_start = if start <= 1e-9 {
                f64::INFINITY
            } else {
                time - start
            };
            let from_end = if end >= total - 1e-9 {
                f64::INFINITY
            } else {
                end - time
            };
            let edge = from_start.min(from_end);
            if edge >= CLIP_CURSOR_FADE_SECS {
                return 0.0;
            }
            let t = (edge / CLIP_CURSOR_FADE_SECS).clamp(0.0, 1.0);
            return 1.0 - t * t * (3.0 - 2.0 * t);
        }
        1.0
    }
}

fn valid_content_range(start: f64, end: f64) -> bool {
    start.is_finite() && end.is_finite() && end > start && end > 0.0
}

fn active_hold_window(windows: &[(f64, f64)], time: f64) -> Option<(f64, f64)> {
    windows
        .iter()
        .find(|(start, end)| time >= *start && time < *end)
        .copied()
}

fn held_time_before(windows: &[(f64, f64)], time: f64) -> f64 {
    windows
        .iter()
        .map(|(start, end)| (time.min(*end) - start).max(0.0))
        .sum()
}

/// Inverse of the held-output -> gapless transform: places a gapless
/// timestamp back into output time, landing after every hold it passed.
fn effective_to_output(windows: &[(f64, f64)], effective: f64) -> f64 {
    output_time_at(windows, effective, true)
}

pub(crate) fn effective_to_output_end(windows: &[(f64, f64)], effective: f64) -> f64 {
    output_time_at(windows, effective, false)
}

fn output_time_at(windows: &[(f64, f64)], effective: f64, after_hold: bool) -> f64 {
    let mut output = effective;
    for (start, end) in windows {
        if output > *start || (after_hold && output == *start) {
            output += end - start;
        } else {
            break;
        }
    }
    output
}

pub const WALLPAPERS_PATH: &str = "assets/backgrounds/macOS";

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct CaptionWord {
    pub text: String,
    pub start: f32,
    pub end: f32,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct CaptionSegment {
    pub id: String,
    pub start: f32,
    pub end: f32,
    pub text: String,
    #[serde(default)]
    pub words: Vec<CaptionWord>,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum CaptionPosition {
    TopLeft,
    TopCenter,
    TopRight,
    #[default]
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct CaptionSettings {
    pub enabled: bool,
    pub font: String,
    pub size: u32,
    pub color: String,
    #[serde(alias = "backgroundColor")]
    pub background_color: String,
    #[serde(alias = "backgroundOpacity")]
    pub background_opacity: u32,
    pub position: String,
    pub italic: bool,
    #[serde(alias = "fontWeight")]
    pub font_weight: u32,
    pub outline: bool,
    #[serde(alias = "outlineColor")]
    pub outline_color: String,
    #[serde(alias = "exportWithSubtitles")]
    pub export_with_subtitles: bool,
    #[serde(alias = "highlightColor")]
    pub highlight_color: String,
    #[serde(alias = "fadeDuration")]
    pub fade_duration: f32,
    #[serde(alias = "lingerDuration")]
    pub linger_duration: f32,
    #[serde(alias = "wordTransitionDuration")]
    pub word_transition_duration: f32,
    #[serde(alias = "activeWordHighlight")]
    pub active_word_highlight: bool,
    #[serde(alias = "manualPosition")]
    pub manual_position: Option<XY<f32>>,
    pub preset: String,
    pub animation: String,
    #[serde(alias = "highlightStyle")]
    pub highlight_style: String,
    pub uppercase: bool,
}

impl CaptionSettings {
    fn default_highlight_color() -> String {
        "#FFFFFF".to_string()
    }

    fn default_font_weight() -> u32 {
        700
    }

    fn default_fade_duration() -> f32 {
        0.15
    }

    fn default_linger_duration() -> f32 {
        0.4
    }

    fn default_word_transition_duration() -> f32 {
        0.25
    }

    fn default_active_word_highlight() -> bool {
        false
    }

    fn default_preset() -> String {
        "classic".to_string()
    }

    fn default_animation() -> String {
        "bounce".to_string()
    }

    fn default_highlight_style() -> String {
        "color".to_string()
    }
}

impl Default for CaptionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            font: "System Sans-Serif".to_string(),
            size: 24,
            color: "#FFFFFF".to_string(),
            background_color: "#000000".to_string(),
            background_opacity: 90,
            position: "bottom-center".to_string(),
            italic: false,
            font_weight: Self::default_font_weight(),
            outline: false,
            outline_color: "#000000".to_string(),
            export_with_subtitles: false,
            highlight_color: Self::default_highlight_color(),
            fade_duration: Self::default_fade_duration(),
            linger_duration: Self::default_linger_duration(),
            word_transition_duration: Self::default_word_transition_duration(),
            active_word_highlight: Self::default_active_word_highlight(),
            manual_position: None,
            preset: Self::default_preset(),
            animation: Self::default_animation(),
            highlight_style: Self::default_highlight_style(),
            uppercase: false,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct CaptionsData {
    pub segments: Vec<CaptionSegment>,
    pub settings: CaptionSettings,
    /// When true, `segments` are stored in source/recording time and the
    /// rendered `timeline.caption_segments` are derived by projecting them
    /// through the current edit list, so captions stay aligned to their spoken
    /// content as clips are trimmed, deleted, reordered, or inserted. Legacy
    /// projects (false) stored segments in already-edited output time and are
    /// migrated to source time on first load.
    #[serde(default)]
    pub source_timed: bool,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct KeyboardSettings {
    pub enabled: bool,
    pub font: String,
    pub size: u32,
    pub color: String,
    pub background_color: String,
    pub background_opacity: u32,
    pub position: String,
    pub font_weight: u32,
    pub fade_duration: f32,
    pub linger_duration: f32,
    pub grouping_threshold_ms: f64,
    pub show_modifiers: bool,
    pub show_special_keys: bool,
    pub uppercase: bool,
    pub preset: String,
    pub spring_curve: String,
    pub max_width: u32,
}

impl Default for KeyboardSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            font: "System Sans-Serif".to_string(),
            size: 45,
            color: "#14171F".to_string(),
            background_color: "#000000".to_string(),
            background_opacity: 95,
            position: "bottom-center".to_string(),
            font_weight: 600,
            fade_duration: 0.15,
            linger_duration: 3.0,
            grouping_threshold_ms: 500.0,
            show_modifiers: true,
            show_special_keys: true,
            uppercase: true,
            preset: "sapphire-glass".to_string(),
            spring_curve: "bouncy".to_string(),
            max_width: 600,
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardData {
    pub settings: KeyboardSettings,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct ClipOffsets {
    #[serde(default)]
    pub camera: f32,
    #[serde(default)]
    pub mic: f32,
    #[serde(default)]
    pub system_audio: f32,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ClipConfiguration {
    pub index: u32,
    pub offsets: ClipOffsets,
    /// Whether `offsets` were computed automatically (recording start-time
    /// alignment + device sync calibration) rather than entered by the user.
    /// Cleared by the editor UI once the user edits an offset.
    #[serde(default)]
    pub offsets_auto_calculated: bool,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum AnnotationType {
    Arrow,
    Circle,
    Rectangle,
    Text,
    Mask,
    Draw,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum MaskType {
    Blur,
    Pixelate,
}

#[derive(Debug, PartialEq)]
pub enum AnnotationValidationError {
    MaskTypeMissing {
        id: String,
    },
    MaskLevelMissing {
        id: String,
    },
    MaskLevelInvalid {
        id: String,
        level: f64,
    },
    MaskDataNotAllowed {
        id: String,
        annotation_type: AnnotationType,
    },
}

impl fmt::Display for AnnotationValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MaskTypeMissing { id } => {
                write!(f, "annotation {id} of type mask is missing maskType")
            }
            Self::MaskLevelMissing { id } => {
                write!(f, "annotation {id} of type mask is missing maskLevel")
            }
            Self::MaskLevelInvalid { id, level } => {
                write!(f, "annotation {id} has invalid maskLevel {level}")
            }
            Self::MaskDataNotAllowed {
                id,
                annotation_type,
            } => write!(
                f,
                "annotation {id} with type {annotation_type:?} cannot include mask data"
            ),
        }
    }
}

impl std::error::Error for AnnotationValidationError {}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Annotation {
    pub id: String,
    #[serde(rename = "type")]
    pub annotation_type: AnnotationType,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub stroke_color: String,
    pub stroke_width: f64,
    pub fill_color: String,
    pub opacity: f64,
    pub rotation: f64,
    pub text: Option<String>,
    #[serde(default)]
    pub mask_type: Option<MaskType>,
    #[serde(default)]
    pub mask_level: Option<f64>,
    #[serde(default)]
    pub points: Option<Vec<[f64; 2]>>,
}

impl Annotation {
    pub fn validate(&self) -> Result<(), AnnotationValidationError> {
        match self.annotation_type {
            AnnotationType::Mask => {
                if self.mask_type.is_none() {
                    return Err(AnnotationValidationError::MaskTypeMissing {
                        id: self.id.clone(),
                    });
                }

                let level =
                    self.mask_level
                        .ok_or_else(|| AnnotationValidationError::MaskLevelMissing {
                            id: self.id.clone(),
                        })?;

                if !level.is_finite() || level <= 0.0 {
                    return Err(AnnotationValidationError::MaskLevelInvalid {
                        id: self.id.clone(),
                        level,
                    });
                }

                Ok(())
            }
            _ => {
                if self.mask_type.is_some() || self.mask_level.is_some() {
                    return Err(AnnotationValidationError::MaskDataNotAllowed {
                        id: self.id.clone(),
                        annotation_type: self.annotation_type,
                    });
                }

                Ok(())
            }
        }
    }
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum OverlayTrackKind {
    Mask,
    Image,
    Text,
    Shape,
}

#[derive(Type, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct OverlayTrack {
    pub kind: OverlayTrackKind,
    pub track: u32,
}

#[derive(Type, Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectConfiguration {
    pub aspect_ratio: Option<AspectRatio>,
    pub background: BackgroundConfiguration,
    pub camera: Camera,
    pub audio: AudioConfiguration,
    pub cursor: CursorConfiguration,
    pub hotkeys: HotkeysConfiguration,
    pub timeline: Option<TimelineConfiguration>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overlay_order: Vec<OverlayTrack>,
    pub captions: Option<CaptionsData>,
    pub keyboard: Option<KeyboardData>,
    pub clips: Vec<ClipConfiguration>,
    pub annotations: Vec<Annotation>,
    #[serde(skip_serializing)]
    pub hidden_text_segments: Vec<usize>,
    #[serde(default = "ProjectConfiguration::default_screen_motion_blur")]
    pub screen_motion_blur: f32,
    #[serde(default)]
    pub screen_movement_spring: ScreenMovementSpring,
    #[serde(skip)]
    pub screen_enhancement: ScreenEnhancement,
    /// Per-layer cinematic color grades. Field-level default keeps old
    /// project files (and old saved presets) deserializing to the identity
    /// grade.
    #[serde(default)]
    pub color_correction: ColorCorrectionConfiguration,
    /// How text segment font sizes are interpreted. 0 (legacy): the renderer
    /// multiplied `font_size` by `size.y / 0.2`, coupling glyph size to the
    /// box. 1: `font_size` alone determines glyph size (1080p-relative);
    /// legacy configs are migrated on load by baking the box factor into
    /// `font_size`. The field-level default keeps old files at 0 while
    /// `Default::default()` produces the current version.
    #[serde(default)]
    pub text_size_version: u32,
    /// 0 (legacy): text segments animate with the single symmetric
    /// `fade_duration`. 1: the enter/exit animation fields drive timing;
    /// legacy configs are migrated on load by seeding both animation
    /// durations from `fade_duration`.
    #[serde(default)]
    pub text_anim_version: u32,
}

pub const TEXT_SIZE_VERSION: u32 = 1;
pub const TEXT_ANIM_VERSION: u32 = 1;

fn camera_config_needs_migration(value: &Value) -> bool {
    value
        .get("camera")
        .and_then(|camera| camera.as_object())
        .is_some_and(|camera| {
            camera.contains_key("zoom_size")
                || camera.contains_key("advanced_shadow")
                || camera.contains_key("rounding_type")
        })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenEnhancement {
    pub enabled: bool,
    pub strength: f32,
}

impl ScreenEnhancement {
    pub const DEFAULT_STRENGTH: f32 = 0.5;

    pub const fn on() -> Self {
        Self {
            enabled: true,
            strength: Self::DEFAULT_STRENGTH,
        }
    }

    pub fn effective_strength(&self) -> f32 {
        if self.enabled && self.strength.is_finite() {
            self.strength.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

impl Default for ScreenEnhancement {
    fn default() -> Self {
        Self {
            enabled: false,
            strength: Self::DEFAULT_STRENGTH,
        }
    }
}

impl Default for ProjectConfiguration {
    fn default() -> Self {
        Self {
            aspect_ratio: Default::default(),
            background: Default::default(),
            camera: Default::default(),
            audio: Default::default(),
            cursor: Default::default(),
            hotkeys: Default::default(),
            timeline: Default::default(),
            overlay_order: Vec::new(),
            captions: Default::default(),
            keyboard: Default::default(),
            clips: Default::default(),
            annotations: Default::default(),
            hidden_text_segments: Default::default(),
            screen_motion_blur: Self::default_screen_motion_blur(),
            screen_movement_spring: Default::default(),
            screen_enhancement: Default::default(),
            color_correction: Default::default(),
            text_size_version: TEXT_SIZE_VERSION,
            text_anim_version: TEXT_ANIM_VERSION,
        }
    }
}

impl ProjectConfiguration {
    pub fn resolved_overlay_order(&self, available: &[OverlayTrack]) -> Vec<OverlayTrack> {
        let mut ordered = Vec::with_capacity(available.len());
        for track in available {
            if !self.overlay_order.contains(track) && !ordered.contains(track) {
                ordered.push(*track);
            }
        }
        for track in &self.overlay_order {
            if available.contains(track) && !ordered.contains(track) {
                ordered.push(*track);
            }
        }
        ordered
    }

    pub fn overlay_tracks(&self) -> Vec<OverlayTrack> {
        let Some(timeline) = &self.timeline else {
            return Vec::new();
        };
        let mut available = Vec::new();
        for (kind, mut tracks) in [
            (
                OverlayTrackKind::Text,
                timeline
                    .text_segments
                    .iter()
                    .map(|segment| segment.track)
                    .collect::<Vec<_>>(),
            ),
            (
                OverlayTrackKind::Shape,
                timeline
                    .shape_segments
                    .iter()
                    .map(|segment| segment.track)
                    .collect::<Vec<_>>(),
            ),
            (
                OverlayTrackKind::Image,
                timeline
                    .image_segments
                    .iter()
                    .map(|segment| segment.track)
                    .collect::<Vec<_>>(),
            ),
            (
                OverlayTrackKind::Mask,
                timeline
                    .mask_segments
                    .iter()
                    .map(|segment| segment.track)
                    .collect::<Vec<_>>(),
            ),
        ] {
            tracks.sort_unstable();
            tracks.dedup();
            available.extend(
                tracks
                    .into_iter()
                    .rev()
                    .map(|track| OverlayTrack { kind, track }),
            );
        }
        self.resolved_overlay_order(&available)
    }

    fn style_override_at<T>(
        &self,
        time: f64,
        select: impl Fn(&StyleOverrides) -> Option<&T>,
    ) -> Option<&T> {
        self.timeline
            .as_ref()?
            .style_segments
            .iter()
            .enumerate()
            .filter(|(_, segment)| segment.is_active_at(time))
            .filter_map(|(index, segment)| {
                select(&segment.overrides).map(|value| (index, segment, value))
            })
            .max_by(|(left_index, left, _), (right_index, right, _)| {
                left.track
                    .cmp(&right.track)
                    .then_with(|| {
                        left.start
                            .partial_cmp(&right.start)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .then_with(|| left_index.cmp(right_index))
            })
            .map(|(_, _, value)| value)
    }

    pub fn cursor_at(&self, time: f64) -> &CursorConfiguration {
        self.style_override_at(time, |overrides| overrides.cursor.as_ref())
            .unwrap_or(&self.cursor)
    }

    pub fn style_at(&self, time: f64) -> Cow<'_, Self> {
        let mut configuration = Cow::Borrowed(self);
        if let Some(background) =
            self.style_override_at(time, |overrides| overrides.background.as_ref())
        {
            configuration.to_mut().background = background.clone();
        }
        if let Some(camera) = self.style_override_at(time, |overrides| overrides.camera.as_ref()) {
            configuration.to_mut().camera = camera.clone();
        }
        if let Some(cursor) = self.style_override_at(time, |overrides| overrides.cursor.as_ref()) {
            configuration.to_mut().cursor = cursor.clone();
        }
        configuration
    }

    pub fn camera_only_padding_at(&self, time: f64) -> f64 {
        self.style_override_at(time, |overrides| {
            overrides
                .camera_only_padding
                .as_ref()
                .filter(|padding| padding.is_finite())
        })
        .copied()
        .unwrap_or(0.0)
        .clamp(0.0, 40.0)
    }

    pub fn requires_camera(&self) -> bool {
        !self.camera.hide
            || self.timeline.as_ref().is_some_and(|timeline| {
                timeline.style_segments.iter().any(|segment| {
                    segment.is_active_at(segment.start)
                        && segment
                            .overrides
                            .camera
                            .as_ref()
                            .is_some_and(|camera| !camera.hide)
                })
            })
    }

    fn default_screen_motion_blur() -> f32 {
        // Screen Studio's default blur amount is 1.0; with length-based blur
        // semantics (amount scales the smear length, output fully blurred)
        // 1.0 reproduces its out-of-the-box look.
        1.0
    }

    pub fn validate(&self) -> Result<(), AnnotationValidationError> {
        for annotation in &self.annotations {
            annotation.validate()?;
        }

        Ok(())
    }

    pub fn load_or_default(project_path: impl AsRef<Path>) -> std::io::Result<Self> {
        let project_path = project_path.as_ref();
        match Self::load(project_path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                match std::fs::symlink_metadata(project_path.join("project-config.json")) {
                    Ok(_) => Err(error),
                    Err(metadata_error)
                        if metadata_error.kind() == std::io::ErrorKind::NotFound =>
                    {
                        Ok(Self::default())
                    }
                    Err(metadata_error) => Err(metadata_error),
                }
            }
            result => result,
        }
    }

    pub fn load(project_path: impl AsRef<Path>) -> Result<Self, std::io::Error> {
        let project_path = project_path.as_ref();
        crate::append_publication::ensure_no_pending_append(project_path)?;
        let config_path = project_path.join("project-config.json");
        let config_str = String::from_utf8(std::fs::read(&config_path)?).map_err(|error| {
            keep_unreadable_config(&config_path, error.as_bytes());
            std::io::Error::new(std::io::ErrorKind::InvalidData, error.utf8_error())
        })?;
        let (config, needs_migration) =
            Self::parse_and_migrate(&config_str).inspect_err(|error| {
                if error.kind() == std::io::ErrorKind::InvalidData {
                    keep_unreadable_config(&config_path, config_str.as_bytes());
                }
            })?;
        if needs_migration {
            let result = (|| -> std::io::Result<()> {
                let _guard = crate::append_publication::project_write_guard(project_path)?;
                if std::fs::read_to_string(&config_path)? == config_str {
                    config.write_with(project_path, |file, bytes| {
                        file.write_all(bytes)?;
                        file.sync_all()
                    })?;
                }
                Ok(())
            })();
            if let Err(error) = result {
                eprintln!("Failed to migrate project-config.json: {error}");
            }
        }
        Ok(config)
    }

    pub(crate) fn parse_and_migrate(config_str: &str) -> std::io::Result<(Self, bool)> {
        let parsed_value = serde_json::from_str::<Value>(config_str).ok();
        let missing_screen_motion_blur = parsed_value.as_ref().is_some_and(|value| {
            value
                .as_object()
                .is_some_and(|object| !object.contains_key("screenMotionBlur"))
        });
        let needs_camera_migration = parsed_value
            .as_ref()
            .map(camera_config_needs_migration)
            .unwrap_or(false);
        let mut config: Self = serde_json::from_str(config_str)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        let cursor_motion_blur = config.cursor.motion_blur.clamp(0.0, 1.0);
        let screen_motion_blur = config.screen_motion_blur.clamp(0.0, 1.0);
        let needs_motion_blur_clamp = (config.cursor.motion_blur - cursor_motion_blur).abs()
            > f32::EPSILON
            || (config.screen_motion_blur - screen_motion_blur).abs() > f32::EPSILON;
        let needs_screen_motion_blur_migration = missing_screen_motion_blur
            || (screen_motion_blur - cursor_motion_blur).abs() > f32::EPSILON;
        config.cursor.motion_blur = cursor_motion_blur;
        if needs_screen_motion_blur_migration {
            config.screen_motion_blur = config.cursor.motion_blur;
        } else {
            config.screen_motion_blur = screen_motion_blur;
        }

        // Legacy text configs coupled glyph size to the box: the renderer
        // multiplied font_size by size.y / 0.2. Bake that factor into
        // font_size so the new decoupled law renders them identically.
        let mut needs_text_size_migration = false;
        if config.text_size_version == 0 {
            if let Some(timeline) = config.timeline.as_mut() {
                for segment in &mut timeline.text_segments {
                    let scale = (segment.size.y / 0.2).clamp(0.25, 4.0) as f32;
                    let migrated = (segment.font_size * scale).clamp(1.0, 480.0);
                    if (migrated - segment.font_size).abs() > f32::EPSILON {
                        segment.font_size = migrated;
                        needs_text_size_migration = true;
                    }
                }
            }
            config.text_size_version = TEXT_SIZE_VERSION;
        }

        if config.text_anim_version == 0 {
            if let Some(timeline) = config.timeline.as_mut() {
                for segment in &mut timeline.text_segments {
                    let fade = segment.fade_duration.max(0.0);
                    segment.animation_in_duration = fade;
                    segment.animation_out_duration = fade;
                    if fade == 0.0 {
                        segment.animation_in = TextAnimation::None;
                        segment.animation_out = TextAnimation::None;
                    }
                }
            }
            config.text_anim_version = TEXT_ANIM_VERSION;
        }

        config
            .validate()
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;

        Ok((
            config,
            needs_camera_migration
                || needs_motion_blur_clamp
                || needs_screen_motion_blur_migration
                || needs_text_size_migration,
        ))
    }

    pub fn write(&self, project_path: impl AsRef<Path>) -> Result<(), std::io::Error> {
        let project_path = project_path.as_ref();
        let _guard = crate::append_publication::project_write_guard(project_path)?;
        self.write_with(project_path, |file, bytes| {
            file.write_all(bytes)?;
            file.sync_all()
        })
    }

    pub fn write_for_source_count(
        &self,
        project: &Path,
        expected_sources: Option<usize>,
    ) -> std::io::Result<()> {
        let _guard = crate::append_publication::project_write_guard(project)?;
        let metadata = crate::RecordingMeta::load_for_project(project)
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        if metadata.studio_source_count() != expected_sources {
            return Err(std::io::Error::other(
                "The source list changed. Reopen the project before saving its timeline",
            ));
        }
        self.write_with(project, |file, bytes| {
            file.write_all(bytes)?;
            file.sync_all()
        })
    }

    fn write_with(
        &self,
        project_path: &Path,
        prepare: impl FnOnce(&mut std::fs::File, &[u8]) -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        self.validate()
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        let bytes = serde_json::to_vec_pretty(self)?;
        let config_path = project_path.join("project-config.json");
        let permissions = match std::fs::symlink_metadata(&config_path) {
            Ok(metadata) if !metadata.is_file() => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "Project configuration must be a regular file",
                ));
            }
            Ok(metadata) if metadata.permissions().readonly() => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "Project configuration is read-only",
                ));
            }
            Ok(metadata) => Some(metadata.permissions()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        let mut temporary = tempfile::Builder::new()
            .prefix(".project-config-")
            .suffix(".json.tmp")
            .tempfile_in(project_path)?;
        if let Some(permissions) = permissions {
            temporary.as_file().set_permissions(permissions)?;
        }
        prepare(temporary.as_file_mut(), &bytes)?;
        #[cfg(windows)]
        {
            // Match the metadata writer's open-reader rename fallback on Windows.
            let (file, path) = temporary.keep().map_err(|error| error.error)?;
            let mut path = tempfile::TempPath::from_path(path);
            std::fs::rename(&path, &config_path)?;
            path.disable_cleanup(true);
            drop(file);
        }
        #[cfg(not(windows))]
        drop(
            temporary
                .persist(&config_path)
                .map_err(|error| error.error)?,
        );
        Ok(())
    }

    pub fn get_segment_time(&self, frame_time: f64) -> Option<(f64, &TimelineSegment)> {
        self.timeline
            .as_ref()
            .and_then(|t| t.get_segment_time(frame_time))
    }

    pub fn get_frame_mapping(&self, frame_time: f64) -> Option<TimelineFrameMapping<'_>> {
        self.timeline.as_ref()?.get_frame_mapping(frame_time)
    }

    pub fn cursor_visibility_at(&self, output_time: f64) -> f64 {
        self.timeline
            .as_ref()
            .map_or(1.0, |timeline| timeline.cursor_visibility_at(output_time))
    }
}

pub const SLOW_SMOOTHING_SAMPLES: usize = 24;
pub const REGULAR_SMOOTHING_SAMPLES: usize = 16;
pub const FAST_SMOOTHING_SAMPLES: usize = 10;

pub const SLOW_VELOCITY_THRESHOLD: f64 = 0.003;
pub const REGULAR_VELOCITY_THRESHOLD: f64 = 0.008;
pub const FAST_VELOCITY_THRESHOLD: f64 = 0.015;

fn write_new_file(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(contents)
        .and_then(|()| file.sync_all())
        .inspect_err(|_| {
            let _ = std::fs::remove_file(path);
        })
}

fn keep_unreadable_config(config_path: &Path, contents: &[u8]) {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    contents.hash(&mut hasher);
    let backup = config_path.with_file_name(format!(
        "project-config.json.unreadable-{:016x}",
        hasher.finish()
    ));
    if backup.symlink_metadata().is_ok() {
        return;
    }
    let result = config_path
        .parent()
        .ok_or_else(|| std::io::Error::other("project config has no folder"))
        .and_then(tempfile::NamedTempFile::new_in)
        .and_then(|mut staged| {
            staged.write_all(contents)?;
            match staged.persist_noclobber(&backup) {
                Ok(_) => Ok(()),
                Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => {
                    Err(error.error)
                }
                Err(_) => write_new_file(&backup, contents),
            }
        });
    if let Err(error) = result {
        tracing::warn!(path = %backup.display(), %error, "could not keep a copy of an unreadable project config");
    }
}

#[cfg(test)]
mod unreadable_config_tests {
    use super::*;

    #[test]
    fn unreadable_config_is_backed_up_once_without_replacing_existing() {
        let project = tempfile::tempdir().unwrap();
        let config_path = project.path().join("project-config.json");
        let unreadable = r#"{"aspectRatio":"ultrawide","timeline":{"segments":[]}}"#;
        std::fs::write(&config_path, unreadable).unwrap();
        for _ in 0..2 {
            let err = ProjectConfiguration::load(project.path()).unwrap_err();
            assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
        }
        let backups: Vec<_> = std::fs::read_dir(project.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n.starts_with("project-config.json.unreadable-"))
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(
            std::fs::read_to_string(project.path().join(&backups[0])).unwrap(),
            unreadable
        );
    }

    #[test]
    fn screen_enhancement_is_never_persisted_in_project_config() {
        let config = ProjectConfiguration {
            screen_enhancement: ScreenEnhancement::on(),
            ..ProjectConfiguration::default()
        };
        let written = serde_json::to_value(&config).unwrap();
        assert!(written.get("screenEnhancement").is_none());
        let mut saved = written;
        saved["screenEnhancement"] = serde_json::json!({"enabled": true, "strength": 1.0});
        let loaded: ProjectConfiguration = serde_json::from_value(saved).unwrap();
        assert_eq!(loaded.screen_enhancement, ScreenEnhancement::default());
    }
}

#[cfg(test)]
mod notch_tests {
    use super::*;

    const RECORDED: DisplayNotch = DisplayNotch {
        x: 0.4,
        width: 0.2,
        height: 0.04,
    };

    fn enabled() -> NotchConfiguration {
        NotchConfiguration {
            enabled: true,
            ..Default::default()
        }
    }

    #[test]
    fn disabled_by_default() {
        assert_eq!(NotchConfiguration::default().resolve(Some(RECORDED)), None);
    }

    #[test]
    fn prefers_geometry_measured_at_capture_time() {
        assert_eq!(enabled().resolve(Some(RECORDED)), Some(RECORDED));
    }

    /// Recordings the recorder could not measure still get a notch on request;
    /// it just starts from the stock MacBook rect for the user to adjust.
    #[test]
    fn unmeasured_recordings_start_from_the_default_rect() {
        assert_eq!(enabled().resolve(None), Some(DEFAULT_MACBOOK_NOTCH));
    }

    /// Each field falls back independently, so resizing without repositioning
    /// leaves the notch where it was measured. Keeping the notch centred as it
    /// resizes is the editor's job, which lets its sliders show the real value.
    #[test]
    fn each_field_falls_back_on_its_own() {
        let resolved = NotchConfiguration {
            enabled: true,
            x: None,
            width: Some(0.1),
            height: Some(0.02),
        }
        .resolve(Some(RECORDED))
        .unwrap();

        assert_eq!(resolved.width, 0.1);
        assert_eq!(resolved.height, 0.02);
        assert_eq!(resolved.x, RECORDED.x);
    }

    #[test]
    fn explicit_x_overrides_the_centring() {
        let resolved = NotchConfiguration {
            enabled: true,
            x: Some(0.1),
            width: Some(0.2),
            height: None,
        }
        .resolve(Some(RECORDED))
        .unwrap();

        assert_eq!(resolved.x, 0.1);
    }

    #[test]
    fn placement_stays_inside_the_video() {
        let resolved = NotchConfiguration {
            enabled: true,
            x: Some(0.95),
            width: Some(0.2),
            height: None,
        }
        .resolve(Some(RECORDED))
        .unwrap();

        assert!(resolved.x + resolved.width <= 1.0, "{resolved:?}");
    }

    #[test]
    fn zero_sized_override_draws_nothing() {
        let config = NotchConfiguration {
            enabled: true,
            x: None,
            width: Some(0.0),
            height: None,
        };

        assert_eq!(config.resolve(Some(RECORDED)), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_track_gaps_are_stable_id_intervals_with_no_source() {
        let timeline: TimelineConfiguration = serde_json::from_value(serde_json::json!({
            "segments": [
                {"id": "a", "start": 0, "end": 2, "timescale": 1},
                {"id": "b", "start": 4, "end": 7, "timescale": 1}
            ],
            "transitions": [{"segmentIndex": 1, "type": "cross-fade", "duration": 0.5}],
            "zoomSegments": [],
            "mainTrackGaps": {"beforeClip": {"a": 1, "b": 0.75, "removed": 99}, "trailing": 0.5}
        }))
        .unwrap();
        assert_eq!(timeline.duration(), 6.75);
        assert_eq!(
            crate::caption_timing::clip_timeline_offsets(&timeline),
            vec![1.0, 3.75]
        );
        assert!(timeline.effective_transition(1).is_none());
        for (time, end) in [(0.0, 1.0), (3.0, 3.75)] {
            assert!(
                matches!(timeline.get_frame_mapping(time), Some(TimelineFrameMapping::Gap { output_end }) if output_end == end)
            );
            assert!(timeline.get_segment_time(time).is_none());
            assert_eq!(timeline.cursor_visibility_at(time), 0.0);
        }
        assert!(timeline.get_frame_mapping(6.75).is_none());
        assert!(timeline.get_frame_mapping(7.0).is_none());
        let (time, clip) = timeline.get_segment_time(3.75).unwrap();
        assert_eq!(time, 4.0);
        assert_eq!(clip.id.as_deref(), Some("b"));

        let encoded = serde_json::to_value(&timeline).unwrap();
        let mut legacy = encoded.clone();
        legacy.as_object_mut().unwrap().remove("mainTrackGaps");
        let legacy: TimelineConfiguration = serde_json::from_value(legacy).unwrap();
        assert_eq!(legacy.duration(), 4.5);
        assert_eq!(legacy.effective_transition(1).unwrap().duration, 0.5);
        assert!(
            serde_json::to_value(legacy)
                .unwrap()
                .get("mainTrackGaps")
                .is_none()
        );
    }

    #[test]
    fn tail_ends_at_independent_content_with_no_extra_hold_or_legacy_gap() {
        let mut timeline: TimelineConfiguration = serde_json::from_value(serde_json::json!({
            "segments": [{"id": "a", "start": 3, "end": 7, "timescale": 2}],
            "zoomSegments": [{"start": 0, "end": 20, "amount": 1.5, "mode": "auto"}],
            "mainTrackGaps": {"trailing": 10},
            "textSegments": [
                {"start": 1, "end": 2, "layout": "fullscreen", "content": "Interlude"},
                {"start": 3, "end": 4, "layout": "fullscreen", "content": "End title"},
                {"start": 5, "end": 8, "layout": "fullscreen", "attachment":
                    {"kind": "clip", "id": "orphan", "clipId": "removed", "sourceTime": 0}}
            ],
            "imageSegments": [{"start": 4, "end": 4.5, "path": "graphic.png"}],
            "audioSegments": [
                {"start": 4, "end": 5, "path": "music.wav"},
                {"start": 4, "end": 9, "path": "muted.wav", "volumeDb": -60}
            ]
        }))
        .unwrap();
        assert_eq!(timeline.duration(), 5.0);
        assert!(timeline.has_independent_tail());
        assert!(matches!(
            timeline.get_frame_mapping(2.95),
            Some(TimelineFrameMapping::Single {
                output_end: 3.0,
                ..
            })
        ));
        for time in [3.0, 4.0, 4.99] {
            assert!(matches!(
                timeline.get_frame_mapping(time),
                Some(TimelineFrameMapping::Gap { output_end: 5.0 })
            ));
        }
        assert!(timeline.get_frame_mapping(5.0).is_none());
        timeline.audio_segments.clear();
        timeline.image_segments.clear();
        assert_eq!(timeline.duration(), 4.0);
        timeline.text_segments[1].enabled = false;
        assert_eq!(timeline.duration(), 3.0);
        assert!(!timeline.has_independent_tail());
        assert!(timeline.get_frame_mapping(3.0).is_none());
    }

    #[test]
    fn a_hold_inside_a_main_track_gap_keeps_the_empty_interval() {
        let timeline: TimelineConfiguration = serde_json::from_value(serde_json::json!({
            "segments": [
                {"id": "a", "start": 0, "end": 2, "timescale": 1},
                {"id": "b", "start": 4, "end": 7, "timescale": 1}
            ],
            "zoomSegments": [],
            "mainTrackGaps": {"beforeClip": {"b": 1}},
            "textSegments": [{"start": 2.25, "end": 3.25, "layout": "fullscreen", "content": "Hold"}]
        })).unwrap();
        assert_eq!(timeline.duration(), 7.0);
        for (time, end) in [(2.0, 2.25), (2.5, 3.25), (3.5, 4.0)] {
            assert!(
                matches!(timeline.get_frame_mapping(time), Some(TimelineFrameMapping::Gap { output_end }) if output_end == end)
            );
        }
        assert_eq!(timeline.get_segment_time(4.0).unwrap().0, 4.0);
    }

    #[test]
    fn inset_preserves_legacy_values_and_round_trips_optional_style() {
        let legacy: BackgroundConfiguration =
            serde_json::from_str(r#"{"inset":32,"padding":17}"#).unwrap();
        assert_eq!(legacy.inset, 32);
        assert_eq!(legacy.padding, 17.0);
        assert!(legacy.inset_style.is_none());
        let fallback: InsetStyle = serde_json::from_str("{}").unwrap();
        assert_eq!(fallback.color, [0; 3]);
        assert_eq!(fallback.opacity, 50.0);
        let mut styled = legacy;
        styled.inset_style = Some(InsetStyle {
            color: [12, 34, 56],
            opacity: 72.0,
        });
        let restored: BackgroundConfiguration =
            serde_json::from_slice(&serde_json::to_vec(&styled).unwrap()).unwrap();
        assert_eq!(restored.inset, 32);
        assert_eq!(restored.padding, 17.0);
        let style = restored.inset_style.unwrap();
        assert_eq!(style.color, [12, 34, 56]);
        assert_eq!(style.opacity, 72.0);
        let fresh: BackgroundConfiguration = serde_json::from_str("{}").unwrap();
        assert_eq!(fresh.inset, 0);
    }

    #[test]
    fn studio_sound_defaults_old_projects_to_balanced_and_round_trips_tiers() {
        let legacy: AudioConfiguration =
            serde_json::from_str(r#"{"improve":true,"micVolumeDb":-3.0}"#).unwrap();
        assert!(legacy.improve);
        assert_eq!(legacy.isolation, VoiceIsolation::Balanced);
        assert_eq!(legacy.mic_volume_db, -3.0);
        for isolation in [
            VoiceIsolation::Light,
            VoiceIsolation::Balanced,
            VoiceIsolation::Strong,
        ] {
            let audio = AudioConfiguration {
                isolation,
                ..legacy.clone()
            };
            let restored: AudioConfiguration =
                serde_json::from_slice(&serde_json::to_vec(&audio).unwrap()).unwrap();
            assert_eq!(audio, restored);
        }
    }

    #[test]
    fn camera_background_removal_round_trips_without_rewriting_framing() {
        let camera: Camera = serde_json::from_value(serde_json::json!({
            "backgroundBlur": { "mode": "remove" },
            "rounding": 100.0,
            "shadow": 65.0,
            "shape": "square"
        }))
        .unwrap();
        let round_trip: Camera =
            serde_json::from_slice(&serde_json::to_vec(&camera).unwrap()).unwrap();
        assert_eq!(round_trip.background_blur.mode, BackgroundBlurMode::Remove);
        assert_eq!(round_trip.rounding, 100.0);
        assert_eq!(round_trip.shadow, 65.0);
        assert!(matches!(round_trip.shape, CameraShape::Square));
        let legacy: Camera = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy.background_blur.mode, BackgroundBlurMode::Off);
        assert_eq!(
            round_trip.background_blur.is_active(),
            cfg!(target_os = "macos")
        );
    }

    fn timeline_with_transitions(transitions: Vec<ClipTransition>) -> TimelineConfiguration {
        TimelineConfiguration {
            main_track_gaps: Default::default(),
            segments: vec![
                TimelineSegment {
                    id: None,
                    recording_clip: 0,
                    timescale: 1.0,
                    start: 0.0,
                    end: 4.0,
                    name: None,
                    speed_audio_mode: None,
                    volume: None,
                    hide_cursor: None,
                    voice_eq: None,
                },
                TimelineSegment {
                    id: None,
                    recording_clip: 1,
                    timescale: 1.0,
                    start: 10.0,
                    end: 16.0,
                    name: None,
                    speed_audio_mode: None,
                    volume: None,
                    hide_cursor: None,
                    voice_eq: None,
                },
            ],
            transitions,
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
        }
    }

    fn project_with_styles(style_segments: Vec<StyleSegment>) -> ProjectConfiguration {
        ProjectConfiguration {
            timeline: Some(TimelineConfiguration {
                style_segments,
                ..timeline_with_transitions(Vec::new())
            }),
            ..Default::default()
        }
    }

    #[test]
    fn legacy_project_json_defaults_to_no_style_or_image_segments() {
        let config: ProjectConfiguration = serde_json::from_value(serde_json::json!({
            "timeline": {
                "segments": [{ "timescale": 1.0, "start": 0.0, "end": 4.0 }],
                "zoomSegments": []
            }
        }))
        .unwrap();

        let timeline = config.timeline.as_ref().unwrap();
        assert!(timeline.style_segments.is_empty());
        assert!(timeline.image_segments.is_empty());
        assert_eq!(timeline.duration(), 4.0);
        assert!(matches!(config.style_at(2.0), Cow::Borrowed(_)));
        assert_eq!(config.camera_only_padding_at(2.0), 0.0);

        let json = serde_json::to_value(&config).unwrap();
        assert!(json["timeline"].get("styleSegments").is_none());
        assert!(json["timeline"].get("imageSegments").is_none());
    }

    #[test]
    fn style_and_image_serde_defaults_match_model_defaults() {
        let style: StyleSegment = serde_json::from_str("{}").unwrap();
        let style_json = serde_json::to_value(&style).unwrap();
        assert_eq!(
            style_json,
            serde_json::json!({
                "start": 0.0, "end": 0.0, "track": 0, "enabled": true,
                "name": "Style", "overrides": {}
            })
        );
        assert_eq!(
            style_json,
            serde_json::to_value(StyleSegment::default()).unwrap()
        );
        assert!(style.overrides.background.is_none());
        assert!(style.overrides.camera.is_none());
        assert!(style.overrides.cursor.is_none());
        assert!(style.overrides.camera_only_padding.is_none());

        let image: ImageSegment = serde_json::from_str("{}").unwrap();
        let image_json = serde_json::to_value(&image).unwrap();
        assert_eq!(
            image_json,
            serde_json::json!({
                "start": 0.0, "end": 0.0, "track": 0, "enabled": true,
                "path": "", "name": "Image", "center": { "x": 0.5, "y": 0.5 },
                "size": { "x": 0.3, "y": 0.3 }, "opacity": 1.0,
                "rotation": 0.0, "rounding": 0.0, "flipX": false,
                "flipY": false, "lockAspect": true
            })
        );
        assert_eq!(
            image_json,
            serde_json::to_value(ImageSegment::default()).unwrap()
        );
        assert!(!style.is_active_at(0.0));
        assert!(!image.is_active_at(0.0));
    }

    #[test]
    fn style_and_image_segments_round_trip_all_fields() {
        let config: ProjectConfiguration = serde_json::from_value(serde_json::json!({
            "timeline": {
                "segments": [], "zoomSegments": [],
                "styleSegments": [{
                    "start": 1.0, "end": 4.0, "track": 2, "enabled": false,
                    "name": "Focus", "overrides": {
                        "background": { "padding": 17.0 },
                        "camera": { "hide": true, "size": 45.0 },
                        "cursor": { "hide": true, "size": 150 },
                        "cameraOnlyPadding": 12.0
                    }
                }],
                "imageSegments": [{
                    "start": 2.0, "end": 5.0, "track": 3, "enabled": false,
                    "path": "content/images/logo.png", "name": "Logo",
                    "center": { "x": 0.25, "y": 0.75 },
                    "size": { "x": 0.4, "y": 0.2 }, "opacity": 0.5,
                    "rotation": 45.0, "rounding": 25.0, "flipX": true,
                    "flipY": true, "lockAspect": false
                }]
            }
        }))
        .unwrap();
        let json = serde_json::to_value(&config).unwrap();
        let reloaded: ProjectConfiguration =
            serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(&reloaded).unwrap(), json);

        let timeline = reloaded.timeline.as_ref().unwrap();
        let style = &timeline.style_segments[0];
        assert_eq!((style.start, style.end, style.track), (1.0, 4.0, 2));
        assert!(!style.enabled);
        assert_eq!(style.name, "Focus");
        assert_eq!(style.overrides.background.as_ref().unwrap().padding, 17.0);
        let camera = style.overrides.camera.as_ref().unwrap();
        assert!(camera.hide);
        assert_eq!(camera.size, 45.0);
        let cursor = style.overrides.cursor.as_ref().unwrap();
        assert!(cursor.hide);
        assert_eq!(cursor.size, 150);
        assert_eq!(style.overrides.camera_only_padding, Some(12.0));

        let image = &timeline.image_segments[0];
        assert_eq!((image.start, image.end, image.track), (2.0, 5.0, 3));
        assert!(!image.enabled);
        assert_eq!(image.path, "content/images/logo.png");
        assert_eq!(image.name, "Logo");
        assert_eq!(image.center, XY::new(0.25, 0.75));
        assert_eq!(image.size, XY::new(0.4, 0.2));
        assert_eq!(image.opacity, 0.5);
        assert_eq!(image.rotation, 45.0);
        assert_eq!(image.rounding, 25.0);
        assert!(image.flip_x);
        assert!(image.flip_y);
        assert!(!image.lock_aspect);
        assert_eq!(
            json["timeline"]["styleSegments"][0]["overrides"]["cameraOnlyPadding"],
            12.0
        );
        assert_eq!(json["timeline"]["imageSegments"][0]["lockAspect"], false);
    }

    #[test]
    fn styles_respect_boundaries_disabled_clips_and_group_inheritance() {
        let style = StyleSegment {
            start: 1.0,
            end: 3.0,
            overrides: StyleOverrides {
                background: Some(BackgroundConfiguration {
                    padding: 20.0,
                    ..Default::default()
                }),
                camera_only_padding: Some(15.0),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut disabled = style.clone();
        disabled.track = 10;
        disabled.enabled = false;
        disabled.overrides.background.as_mut().unwrap().padding = 99.0;
        disabled.overrides.camera_only_padding = Some(39.0);
        let mut config = project_with_styles(vec![style, disabled]);
        config.background.padding = 5.0;
        config.background.shadow = 12.0;
        config.camera.size = 55.0;
        config.cursor.size = 175;
        let original = serde_json::to_value(&config).unwrap();

        for time in [0.0, 0.999, 3.0, 4.0] {
            assert!(matches!(config.style_at(time), Cow::Borrowed(_)));
            assert_eq!(config.camera_only_padding_at(time), 0.0);
        }
        for time in [1.0, 2.0, 2.999] {
            let resolved = config.style_at(time);
            assert!(matches!(resolved, Cow::Owned(_)));
            assert_eq!(resolved.background.padding, 20.0);
            assert_eq!(
                resolved.background.shadow,
                BackgroundConfiguration::default().shadow
            );
            assert_eq!(resolved.camera.size, 55.0);
            assert_eq!(resolved.cursor.size, 175);
            assert_eq!(resolved.camera_only_padding_at(time), 15.0);
            let mut expected = original.clone();
            expected["background"] = serde_json::to_value(&resolved.background).unwrap();
            assert_eq!(serde_json::to_value(resolved.as_ref()).unwrap(), expected);
        }
        assert_eq!(serde_json::to_value(&config).unwrap(), original);
    }

    #[test]
    fn styles_use_track_then_start_then_original_index_precedence() {
        let make_style =
            |track, start, padding, camera_size: Option<f32>, cursor_size: Option<u32>| {
                StyleSegment {
                    start,
                    end: 6.0,
                    track,
                    overrides: StyleOverrides {
                        background: Some(BackgroundConfiguration {
                            padding,
                            ..Default::default()
                        }),
                        camera: camera_size.map(|size| Camera {
                            size,
                            ..Default::default()
                        }),
                        cursor: cursor_size.map(|size| CursorConfiguration {
                            size,
                            ..Default::default()
                        }),
                        camera_only_padding: Some(padding),
                    },
                    ..Default::default()
                }
            };
        let config = project_with_styles(vec![
            make_style(2, 2.0, 20.0, Some(20.0), None),
            make_style(0, 4.0, 39.0, Some(39.0), Some(190)),
            make_style(2, 1.0, 10.0, None, None),
            make_style(2, 2.0, 30.0, None, None),
            make_style(2, 0.0, 5.0, Some(5.0), None),
        ]);
        let original = serde_json::to_value(&config).unwrap();
        for (time, padding, camera_size, cursor_size) in [
            (0.0, 5.0, 5.0, 100),
            (1.0, 10.0, 5.0, 100),
            (2.0, 30.0, 20.0, 100),
            (4.0, 30.0, 20.0, 190),
        ] {
            let resolved = config.style_at(time);
            assert_eq!(resolved.background.padding, padding);
            assert_eq!(resolved.camera.size, camera_size);
            assert_eq!(resolved.cursor.size, cursor_size);
            assert_eq!(config.camera_only_padding_at(time), padding);
            let expected_cursor = if time >= 4.0 {
                config.timeline.as_ref().unwrap().style_segments[1]
                    .overrides
                    .cursor
                    .as_ref()
                    .unwrap()
            } else {
                &config.cursor
            };
            assert!(std::ptr::eq(config.cursor_at(time), expected_cursor));
        }
        assert!(matches!(config.style_at(6.0), Cow::Borrowed(_)));
        assert!(std::ptr::eq(config.cursor_at(6.0), &config.cursor));
        assert_eq!(serde_json::to_value(&config).unwrap(), original);
    }

    #[test]
    fn style_precedence_treats_signed_zero_start_times_as_equal() {
        let config = project_with_styles(
            [(0.0, 10.0), (-0.0, 20.0)]
                .into_iter()
                .map(|(start, padding)| StyleSegment {
                    start,
                    end: 5.0,
                    overrides: StyleOverrides {
                        background: Some(BackgroundConfiguration {
                            padding,
                            ..Default::default()
                        }),
                        camera_only_padding: Some(padding),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .collect(),
        );
        assert_eq!(config.style_at(0.0).background.padding, 20.0);
        assert_eq!(config.camera_only_padding_at(0.0), 20.0);
    }

    #[test]
    fn styles_borrow_the_base_when_no_configuration_group_is_overridden() {
        let without_timeline = ProjectConfiguration::default();
        assert!(matches!(without_timeline.style_at(1.0), Cow::Borrowed(_)));
        assert_eq!(without_timeline.camera_only_padding_at(1.0), 0.0);

        let config = project_with_styles(vec![
            StyleSegment {
                end: 5.0,
                ..Default::default()
            },
            StyleSegment {
                end: 5.0,
                overrides: StyleOverrides {
                    camera_only_padding: Some(15.0),
                    ..Default::default()
                },
                ..Default::default()
            },
        ]);
        let Cow::Borrowed(resolved) = config.style_at(1.0) else {
            panic!("Empty and padding-only styles must preserve the borrowed configuration");
        };
        assert!(std::ptr::eq(resolved, &config));
        assert_eq!(config.camera_only_padding_at(1.0), 15.0);
    }

    #[test]
    fn requires_camera_includes_a_style_that_reveals_a_hidden_base() {
        let config = ProjectConfiguration {
            camera: Camera {
                hide: true,
                ..Default::default()
            },
            ..project_with_styles(vec![StyleSegment {
                start: 10.0,
                end: 20.0,
                overrides: StyleOverrides {
                    camera: Some(Camera::default()),
                    ..Default::default()
                },
                ..Default::default()
            }])
        };

        assert!(config.requires_camera());
        assert!(config.camera.hide);
        assert!(config.style_at(0.0).camera.hide);
        assert!(!config.style_at(10.0).camera.hide);
    }

    #[test]
    fn requires_camera_ignores_disabled_and_invalid_revealing_styles() {
        for (start, end, enabled) in [
            (1.0, 5.0, false),
            (-1.0, 5.0, true),
            (1.0, 1.0, true),
            (5.0, 1.0, true),
            (f64::NAN, 5.0, true),
            (1.0, f64::NAN, true),
            (f64::NEG_INFINITY, 5.0, true),
            (1.0, f64::INFINITY, true),
        ] {
            let config = ProjectConfiguration {
                camera: Camera {
                    hide: true,
                    ..Default::default()
                },
                ..project_with_styles(vec![StyleSegment {
                    start,
                    end,
                    enabled,
                    overrides: StyleOverrides {
                        camera: Some(Camera::default()),
                        ..Default::default()
                    },
                    ..Default::default()
                }])
            };

            assert!(
                !config.requires_camera(),
                "{start}..{end}, enabled={enabled}"
            );
        }
    }

    #[test]
    fn requires_camera_inherits_the_base_without_a_revealing_style() {
        let mut config = ProjectConfiguration::default();
        assert!(config.requires_camera());
        config.camera.hide = true;
        assert!(!config.requires_camera());

        config.timeline = project_with_styles(vec![
            StyleSegment {
                end: 5.0,
                overrides: StyleOverrides {
                    background: Some(BackgroundConfiguration::default()),
                    ..Default::default()
                },
                ..Default::default()
            },
            StyleSegment {
                end: 5.0,
                overrides: StyleOverrides {
                    camera: Some(Camera {
                        hide: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                ..Default::default()
            },
        ])
        .timeline;
        assert!(!config.requires_camera());
        config.camera.hide = false;
        assert!(config.requires_camera());
    }

    #[test]
    fn camera_only_padding_clamps_finite_values_and_inherits_past_invalid_values() {
        for (padding, expected) in [
            (None, 12.0),
            (Some(f64::NAN), 12.0),
            (Some(f64::INFINITY), 12.0),
            (Some(f64::NEG_INFINITY), 12.0),
            (Some(-10.0), 0.0),
            (Some(0.0), 0.0),
            (Some(25.0), 25.0),
            (Some(40.0), 40.0),
            (Some(60.0), 40.0),
        ] {
            let config = project_with_styles(vec![
                StyleSegment {
                    end: 5.0,
                    track: 1,
                    overrides: StyleOverrides {
                        camera_only_padding: padding,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                StyleSegment {
                    end: 5.0,
                    overrides: StyleOverrides {
                        camera_only_padding: Some(12.0),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            ]);
            assert_eq!(config.camera_only_padding_at(1.0), expected);
            assert!(matches!(config.style_at(1.0), Cow::Borrowed(_)));
        }
    }

    #[test]
    fn style_and_image_segments_ignore_invalid_intervals_and_query_times() {
        for (start, end) in [
            (f64::NAN, 3.0),
            (0.0, f64::NAN),
            (0.0, f64::INFINITY),
            (f64::NEG_INFINITY, 3.0),
            (f64::INFINITY, f64::INFINITY),
            (-1.0, 3.0),
            (3.0, 2.0),
            (2.0, 2.0),
            (0.0, -1.0),
            (0.0, f64::NEG_INFINITY),
        ] {
            let config = project_with_styles(vec![StyleSegment {
                start,
                end,
                overrides: StyleOverrides {
                    background: Some(BackgroundConfiguration::default()),
                    camera_only_padding: Some(20.0),
                    ..Default::default()
                },
                ..Default::default()
            }]);
            let image = ImageSegment {
                start,
                end,
                ..Default::default()
            };
            for time in [
                -1.0,
                0.0,
                1.0,
                2.0,
                3.0,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ] {
                assert!(matches!(config.style_at(time), Cow::Borrowed(_)));
                assert_eq!(config.camera_only_padding_at(time), 0.0);
                assert!(!image.is_active_at(time));
            }
        }

        let config = project_with_styles(vec![StyleSegment {
            end: 5.0,
            overrides: StyleOverrides {
                camera: Some(Camera::default()),
                camera_only_padding: Some(20.0),
                ..Default::default()
            },
            ..Default::default()
        }]);
        let mut image = ImageSegment {
            end: 5.0,
            ..Default::default()
        };
        for time in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(config.style_at(time), Cow::Borrowed(_)));
            assert_eq!(config.camera_only_padding_at(time), 0.0);
            assert!(!image.is_active_at(time));
        }
        assert!(image.is_active_at(0.0));
        assert!(image.is_active_at(4.999));
        assert!(!image.is_active_at(5.0));
        image.enabled = false;
        assert!(!image.is_active_at(1.0));
    }

    fn fullscreen_text(start: f64, end: f64) -> TextSegment {
        TextSegment {
            attachment: None,
            start,
            end,
            track: 0,
            enabled: true,
            content: "Title".to_string(),
            center: XY::new(0.5, 0.5),
            size: XY::new(0.35, 0.2),
            font_family: "sans-serif".to_string(),
            font_size: 48.0,
            font_weight: 700.0,
            italic: false,
            color: "#ffffff".to_string(),
            background_color: None,
            background_style: TextBackgroundStyle::Box,
            uppercase: false,
            stroke_width: 0.0,
            stroke_color: "#000000".to_string(),
            gradient_color: None,
            glow: 0.0,
            fade_duration: 0.15,
            align: TextAlign::Center,
            letter_spacing: 0.0,
            line_height: 1.2,
            opacity: 1.0,
            shadow: 0.0,
            animation_in: TextAnimation::Fade,
            animation_out: TextAnimation::Fade,
            animation_in_duration: 0.15,
            animation_out_duration: 0.15,
            layout: TextLayout::Fullscreen,
            layout_transition: 0.5,
        }
    }

    #[test]
    fn fullscreen_text_inserts_output_time() {
        let mut timeline = timeline_with_transitions(Vec::new());
        timeline.text_segments = vec![fullscreen_text(2.0, 5.0)];

        assert_eq!(timeline.duration(), 13.0);

        // Before the hold: unchanged mapping, but the chunk ends at the hold.
        assert!(matches!(
            timeline.get_frame_mapping(1.0),
            Some(TimelineFrameMapping::Single { source, output_end })
                if source.source_time == 1.0 && output_end == 2.0
        ));

        // Inside the hold: frozen at the recording instant where it started.
        assert!(matches!(
            timeline.get_frame_mapping(3.5),
            Some(TimelineFrameMapping::Hold { source, output_end })
                if source.source_time == 2.0 && output_end == 5.0
        ));
        let (frozen, _) = timeline.get_segment_time(3.5).unwrap();
        assert_eq!(frozen, 2.0);

        // After the hold: resumes exactly where it paused.
        let (resumed, _) = timeline.get_segment_time(5.0).unwrap();
        assert_eq!(resumed, 2.0);
        let (later, segment) = timeline.get_segment_time(7.5).unwrap();
        assert_eq!(later, 10.5);
        assert_eq!(segment.recording_clip, 1);
    }

    #[test]
    fn overlay_and_disabled_texts_do_not_hold() {
        let mut timeline = timeline_with_transitions(Vec::new());
        let mut overlay = fullscreen_text(2.0, 5.0);
        overlay.layout = TextLayout::Overlay;
        let mut disabled = fullscreen_text(6.0, 8.0);
        disabled.enabled = false;
        timeline.text_segments = vec![overlay, disabled];

        assert_eq!(timeline.duration(), 10.0);
        assert!(timeline.hold_windows().is_empty());
        let (time, _) = timeline.get_segment_time(4.5).unwrap();
        assert_eq!(time, 10.5);
    }

    #[test]
    fn overlapping_fullscreen_texts_merge_into_one_hold() {
        let mut timeline = timeline_with_transitions(Vec::new());
        timeline.text_segments = vec![fullscreen_text(2.0, 5.0), fullscreen_text(4.0, 6.0)];

        assert_eq!(timeline.hold_windows(), vec![(2.0, 6.0)]);
        assert_eq!(timeline.duration(), 14.0);
        let (frozen, _) = timeline.get_segment_time(5.5).unwrap();
        assert_eq!(frozen, 2.0);
        let (after, _) = timeline.get_segment_time(6.5).unwrap();
        assert_eq!(after, 2.5);
    }

    #[test]
    fn holds_compose_with_transitions() {
        let mut timeline = timeline_with_transitions(vec![ClipTransition {
            segment_index: 1,
            kind: ClipTransitionType::CrossFade,
            duration: 1.0,
        }]);
        timeline.text_segments = vec![fullscreen_text(1.0, 2.0)];

        assert_eq!(timeline.duration(), 10.0);
        // 6.0 output = 5.0 effective = 2.0s into the second clip (whose
        // output start is 3.0 after the 1s cross-fade overlap).
        let (time, segment) = timeline.get_segment_time(6.0).unwrap();
        assert_eq!(segment.recording_clip, 1);
        assert_eq!(time, 12.0);
    }

    #[test]
    fn primary_source_ranges_preserve_clip_instances_and_unowned_time() {
        let mut timeline = timeline_with_transitions(Vec::new());
        timeline.segments[1].id = Some("incoming".into());
        timeline.segments[1].recording_clip = timeline.segments[0].recording_clip;

        let ranges = timeline.primary_source_ranges(3.5..4.0).unwrap();
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].source_at_start.unwrap().source_time, 3.5);
        let ranges = timeline.primary_source_ranges(3.5..4.00000005).unwrap();
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].output, 3.5..4.0);
        assert_eq!(ranges[1].output, 4.0..4.00000005);
        assert_eq!(ranges[1].source_at_start.unwrap().segment_index, 1);
        assert!(timeline.primary_source_ranges(9.0..11.0).is_none());

        timeline.transitions = vec![ClipTransition {
            segment_index: 1,
            kind: ClipTransitionType::CrossFade,
            duration: 1.0,
        }];
        timeline.text_segments = vec![fullscreen_text(1.0, 2.0)];

        let ranges = timeline.primary_source_ranges(0.5..5.5).unwrap();
        assert_eq!(ranges.len(), 4);
        assert_eq!(ranges[0].output, 0.5..1.0);
        assert_eq!(ranges[0].source_at_start.unwrap().source_time, 0.5);
        assert_eq!(ranges[1].output, 1.0..2.0);
        assert!(ranges[1].source_frozen);
        assert_eq!(ranges[1].source_at_start.unwrap().source_time, 1.0);
        assert_eq!(ranges[2].output, 2.0..4.0);
        assert_eq!(ranges[3].output, 4.0..5.5);
        assert_eq!(ranges[3].source_at_start.unwrap().source_time, 10.0);

        timeline
            .main_track_gaps
            .before_clip
            .insert("incoming".into(), 1.0);
        let ranges = timeline.primary_source_ranges(4.5..6.5).unwrap();
        assert_eq!(ranges.len(), 3);
        assert_eq!(ranges[0].output, 4.5..5.0);
        assert_eq!(ranges[0].source_at_start.unwrap().source_time, 3.5);
        assert_eq!(ranges[1].output, 5.0..6.0);
        assert!(ranges[1].source_at_start.is_none());
        assert_eq!(ranges[2].output, 6.0..6.5);
        assert_eq!(ranges[2].source_at_start.unwrap().source_time, 10.0);
    }

    #[test]
    fn outgoing_range_end_is_exactly_the_incoming_transition_start() {
        let mut timeline = timeline_with_transitions(vec![ClipTransition {
            segment_index: 2,
            kind: ClipTransitionType::CrossFade,
            duration: 0.1,
        }]);
        timeline.segments.push(timeline.segments[1].clone());
        timeline.segments[0].end = 0.7;
        timeline.segments[1].start = 0.0;
        timeline.segments[1].end = 1.4;

        let ranges = timeline.primary_source_ranges(1.5..2.1).unwrap();
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].output.end, ranges[1].output.start);
        assert_eq!(ranges[0].source_at_start.unwrap().segment_index, 1);
        assert_eq!(ranges[1].source_at_start.unwrap().segment_index, 2);
        assert!(matches!(
            timeline.get_frame_mapping(ranges[0].output.end),
            Some(TimelineFrameMapping::Transition { progress: 0.0, .. })
        ));
    }

    #[test]
    fn source_ranges_continue_at_a_decimal_cut_shifted_by_a_hold() {
        let mut timeline = timeline_with_transitions(Vec::new());
        timeline.segments[0].end = 0.8;
        timeline.text_segments = vec![fullscreen_text(0.1, 0.1 + 0.2)];

        let ranges = timeline.primary_source_ranges(0.5..1.5).unwrap();
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].output, 0.5..1.0);
        assert_eq!(ranges[1].output, 1.0..1.5);
        assert_eq!(ranges[1].source_at_start.unwrap().source_time, 10.0);
    }

    #[test]
    fn timeline_without_transitions_keeps_legacy_mapping() {
        let timeline = timeline_with_transitions(Vec::new());

        assert_eq!(timeline.duration(), 10.0);
        let (time, segment) = timeline.get_segment_time(4.5).unwrap();
        assert_eq!(time, 10.5);
        assert_eq!(segment.recording_clip, 1);
        assert!(matches!(
            timeline.get_frame_mapping(4.5),
            Some(TimelineFrameMapping::Single { source, output_end: 10.0 })
                if source.segment_index == 1 && source.source_time == 10.5
        ));
        assert!(
            serde_json::to_value(&timeline)
                .unwrap()
                .get("transitions")
                .is_none()
        );
    }

    #[test]
    fn timeline_maps_both_sources_inside_transition() {
        let timeline = timeline_with_transitions(vec![ClipTransition {
            segment_index: 1,
            kind: ClipTransitionType::CrossFade,
            duration: 1.0,
        }]);

        assert_eq!(timeline.duration(), 9.0);
        assert_eq!(
            serde_json::to_value(&timeline).unwrap()["transitions"][0]["type"],
            "cross-fade"
        );
        assert!(matches!(
            timeline.get_frame_mapping(3.5),
            Some(TimelineFrameMapping::Transition {
                outgoing,
                incoming,
                kind: ClipTransitionType::CrossFade,
                progress,
                duration: 1.0,
                output_end: 4.0,
            }) if outgoing.segment_index == 0
                && outgoing.source_time == 3.5
                && incoming.segment_index == 1
                && incoming.source_time == 10.5
                && progress == 0.5
        ));
    }

    #[test]
    fn timeline_segment_volume_is_backward_compatible_and_bounded() {
        let mut segment: TimelineSegment = serde_json::from_value(serde_json::json!({
            "recordingSegment": 0,
            "timescale": 1.0,
            "start": 0.0,
            "end": 4.0
        }))
        .unwrap();
        assert_eq!(segment.volume(), 1.0);
        assert!(
            serde_json::to_value(&segment)
                .unwrap()
                .get("volume")
                .is_none()
        );
        segment.volume = Some(0.35);
        let saved = serde_json::to_string(&segment).unwrap();
        let restored: TimelineSegment = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.volume(), 0.35);
        for (volume, expected) in [
            (-1.0, 0.0),
            (0.0, 0.0),
            (2.0, 2.0),
            (3.0, 2.0),
            (f64::NAN, 1.0),
            (f64::INFINITY, 1.0),
        ] {
            segment.volume = Some(volume);
            assert_eq!(segment.volume(), expected);
        }
    }

    #[test]
    fn timeline_segment_speed_audio_mode_is_backward_compatible() {
        let legacy: TimelineSegment = serde_json::from_value(serde_json::json!({
            "recordingSegment": 0,
            "timescale": 2.0,
            "start": 0.0,
            "end": 4.0
        }))
        .unwrap();
        assert_eq!(legacy.speed_audio_mode, None);

        let serialized = serde_json::to_value(&legacy).unwrap();
        assert!(serialized.get("speedAudioMode").is_none());

        let maintain_pitch: TimelineSegment = serde_json::from_value(serde_json::json!({
            "recordingSegment": 0,
            "timescale": 2.0,
            "start": 0.0,
            "end": 4.0,
            "speedAudioMode": "maintainPitch"
        }))
        .unwrap();
        assert_eq!(
            maintain_pitch.speed_audio_mode,
            Some(ClipSpeedAudioMode::MaintainPitch)
        );
    }

    #[test]
    fn timeline_clamps_transition_to_half_the_shorter_clip() {
        let timeline = timeline_with_transitions(vec![ClipTransition {
            segment_index: 1,
            kind: ClipTransitionType::FadeThroughBlack,
            duration: 9.0,
        }]);

        let transition = timeline.effective_transition(1).unwrap();
        assert_eq!(transition.duration, 2.0);
        assert_eq!(timeline.duration(), 8.0);
    }

    #[test]
    fn legacy_timeline_json_defaults_to_no_transitions() {
        let timeline: TimelineConfiguration = serde_json::from_value(serde_json::json!({
            "segments": [
                { "recordingSegment": 0, "timescale": 1.0, "start": 0.0, "end": 4.0 }
            ],
            "zoomSegments": []
        }))
        .unwrap();

        assert!(timeline.transitions.is_empty());
        assert_eq!(timeline.duration(), 4.0);
    }

    /// The editor TypeScript hardcodes these field names; the serialized
    /// form is a compatibility contract, not an implementation detail.
    #[test]
    fn camera3d_segments_serialize_with_stable_field_names() {
        let mut timeline = timeline_with_transitions(Vec::new());
        timeline.camera3d_segments = vec![Camera3DSegment {
            attachment: None,
            start: 1.0,
            end: 3.0,
            enabled: true,
            properties: Camera3DProperties {
                tilt_x: -28.0,
                tilt_y: 26.0,
                roll: 5.0,
                zoom: 1.59,
                pan_x: 0.37,
                pan_y: -0.15,
                ..Default::default()
            },
            blur: Camera3DBlur {
                mode: Camera3DBlurMode::Radial,
                strength: 19.0,
                falloff: 0.62,
                bokeh: true,
                ..Default::default()
            },
            tracks: Camera3DTracks {
                zoom: vec![
                    Camera3DKeyframe {
                        out_spring: None,
                        time: 0.0,
                        value: 0.715,
                        out_easing: Some([0.0, 0.0]),
                        in_easing: None,
                    },
                    Camera3DKeyframe {
                        out_spring: None,
                        time: 2.0,
                        value: 2.1,
                        out_easing: None,
                        in_easing: Some([1.0, 1.0]),
                    },
                ],
                ..Default::default()
            },
            transition_in: 0.3,
            transition_out: 0.3,
            join_duration: None,
        }];

        let json = serde_json::to_value(&timeline).unwrap();
        let segment = &json["camera3dSegments"][0];
        assert_eq!(segment["start"], 1.0);
        assert_eq!(segment["properties"]["tiltX"], -28.0);
        assert_eq!(segment["properties"]["tiltY"], 26.0);
        assert_eq!(segment["properties"]["panX"], 0.37);
        assert_eq!(segment["properties"]["fov"], 45.0);
        assert_eq!(segment["properties"]["rotateX"], 0.0);
        assert_eq!(segment["blur"]["mode"], "radial");
        assert_eq!(segment["blur"]["strength"], 19.0);
        assert_eq!(segment["blur"]["focusX"], 0.37);
        assert_eq!(segment["blur"]["dirPosition"], 0.5);
        assert_eq!(segment["blur"]["bokeh"], true);
        assert_eq!(segment["tracks"]["zoom"][0]["time"], 0.0);
        assert_eq!(segment["tracks"]["zoom"][0]["value"], 0.715);
        assert_eq!(segment["tracks"]["zoom"][0]["outEasing"][1], 0.0);
        assert!(segment["tracks"]["zoom"][0].get("inEasing").is_none());
        assert!(segment["tracks"]["zoom"][0].get("outSpring").is_none());
        assert!(segment["tracks"].get("tiltX").is_none());
        assert_eq!(segment["transitionIn"], 0.3);
        assert_eq!(
            serde_json::to_value(Camera3DBlurMode::TiltShift).unwrap(),
            serde_json::json!("tiltShift")
        );

        // Old configs without the field still load, and the loaded form
        // round-trips.
        let legacy: TimelineConfiguration = serde_json::from_value(serde_json::json!({
            "segments": [
                { "recordingSegment": 0, "timescale": 1.0, "start": 0.0, "end": 4.0 }
            ],
            "zoomSegments": []
        }))
        .unwrap();
        assert!(legacy.camera3d_segments.is_empty());

        let reloaded: TimelineConfiguration = serde_json::from_value(json).unwrap();
        assert_eq!(reloaded.camera3d_segments.len(), 1);
        assert_eq!(reloaded.camera3d_segments[0].tracks.zoom.len(), 2);
        assert_eq!(
            reloaded.camera3d_segments[0].tracks.zoom[0].out_easing,
            Some([0.0, 0.0])
        );
        assert_eq!(
            reloaded.camera3d_segments[0].blur.mode,
            Camera3DBlurMode::Radial
        );
    }

    #[test]
    fn clip_instance_identity_survives_save_and_legacy_clips_remain_readable() {
        let clip: TimelineSegment = serde_json::from_value(serde_json::json!({
            "id": "clip-instance-a", "recordingSegment": 0,
            "start": 0.0, "end": 4.0, "timescale": 1.0
        }))
        .unwrap();
        let saved = serde_json::to_value(&clip).unwrap();
        assert_eq!(saved["id"], "clip-instance-a");
        let reopened: TimelineSegment = serde_json::from_value(saved).unwrap();
        assert_eq!(reopened.id.as_deref(), Some("clip-instance-a"));
        let legacy: TimelineSegment = serde_json::from_value(serde_json::json!({
            "start": 0.0, "end": 4.0, "timescale": 1.0
        }))
        .unwrap();
        assert!(legacy.id.is_none());
        assert!(serde_json::to_value(legacy).unwrap().get("id").is_none());
    }

    fn clip(start: f64, end: f64, hide_cursor: bool) -> TimelineSegment {
        TimelineSegment {
            id: None,
            recording_clip: 0,
            timescale: 1.0,
            start,
            end,
            name: None,
            speed_audio_mode: None,
            volume: None,
            hide_cursor: hide_cursor.then_some(true),
            voice_eq: None,
        }
    }

    #[test]
    fn voice_eq_is_absent_until_set_and_survives_partial_or_out_of_range_values() {
        let mut segment: TimelineSegment = serde_json::from_value(serde_json::json!({
            "recordingSegment": 0,
            "timescale": 1.0,
            "start": 0.0,
            "end": 4.0
        }))
        .unwrap();
        assert!(segment.voice_eq.is_none());
        assert!(segment.active_voice_eq().is_none());
        assert!(
            serde_json::to_value(&segment)
                .unwrap()
                .get("voiceEq")
                .is_none()
        );

        segment.voice_eq = Some(VoiceEq {
            enabled: false,
            ..VoiceEq::from_preset(VoiceEqPreset::Warm)
        });
        assert!(segment.active_voice_eq().is_none());
        segment.voice_eq = Some(VoiceEq {
            declick: VoiceDeclick::Light,
            ..VoiceEq::from_preset(VoiceEqPreset::Warm)
        });
        let saved = serde_json::to_string(&segment).unwrap();
        let restored: TimelineSegment = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.voice_eq, segment.voice_eq);
        assert_eq!(restored.active_voice_eq(), segment.voice_eq);

        let partial: TimelineSegment = serde_json::from_value(serde_json::json!({
            "timescale": 1.0,
            "start": 0.0,
            "end": 4.0,
            "voiceEq": { "declick": "strong", "enabled": false }
        }))
        .unwrap();
        assert_eq!(
            partial.voice_eq,
            Some(VoiceEq {
                enabled: false,
                declick: VoiceDeclick::Strong,
                ..VoiceEq::default()
            })
        );
        assert!(partial.active_voice_eq().is_some());

        let damaged: TimelineSegment = serde_json::from_value(serde_json::json!({
            "timescale": 1.0,
            "start": 0.0,
            "end": 4.0,
            "voiceEq": {
                "highPassHz": 1e9,
                "low": { "hz": -5.0, "gainDb": 400.0 },
                "highMid": { "hz": 3500.0, "gainDb": -90.0, "q": 0.0 }
            }
        }))
        .unwrap();
        let active = damaged.active_voice_eq().unwrap();
        assert_eq!(active.high_pass_hz, VoiceEq::HIGH_PASS_RANGE.1);
        assert_eq!(active.low.hz, VoiceEqBandKind::Low.hz_range().0);
        assert_eq!(active.low.gain_db, VoiceEq::GAIN_RANGE.1);
        assert_eq!(active.high_mid.gain_db, VoiceEq::GAIN_RANGE.0);
        assert_eq!(active.high_mid.q, VoiceEq::Q_RANGE.0);
    }

    fn cursor_timeline(segments: Vec<TimelineSegment>) -> TimelineConfiguration {
        TimelineConfiguration {
            main_track_gaps: Default::default(),
            segments,
            ..timeline_with_transitions(Vec::new())
        }
    }

    #[test]
    fn hide_cursor_is_omitted_from_json_unless_set() {
        let visible = serde_json::to_value(clip(0.0, 1.0, false)).unwrap();
        assert!(visible.get("hideCursor").is_none());
        let hidden = serde_json::to_value(clip(0.0, 1.0, true)).unwrap();
        assert_eq!(hidden["hideCursor"], serde_json::Value::Bool(true));
        let legacy: TimelineSegment =
            serde_json::from_str(r#"{"timescale":1.0,"start":0.0,"end":1.0}"#).unwrap();
        assert!(!legacy.hides_cursor());
    }

    #[test]
    fn cursor_visibility_is_full_without_hidden_clips() {
        let timeline = cursor_timeline(vec![clip(0.0, 4.0, false), clip(4.0, 8.0, false)]);
        for time in [0.0, 3.9, 4.0, 7.9] {
            assert_eq!(timeline.cursor_visibility_at(time), 1.0);
        }
    }

    #[test]
    fn cursor_fades_at_both_edges_of_a_hidden_middle_clip() {
        let timeline = cursor_timeline(vec![
            clip(0.0, 4.0, false),
            clip(4.0, 8.0, true),
            clip(8.0, 12.0, false),
        ]);
        assert_eq!(timeline.cursor_visibility_at(3.99), 1.0);
        assert_eq!(timeline.cursor_visibility_at(4.0), 1.0);
        let half = timeline.cursor_visibility_at(4.0 + CLIP_CURSOR_FADE_SECS / 2.0);
        assert!((half - 0.5).abs() < 1e-9, "{half}");
        assert_eq!(
            timeline.cursor_visibility_at(4.0 + CLIP_CURSOR_FADE_SECS),
            0.0
        );
        assert_eq!(timeline.cursor_visibility_at(6.0), 0.0);
        let back = timeline.cursor_visibility_at(8.0 - CLIP_CURSOR_FADE_SECS / 2.0);
        assert!((back - 0.5).abs() < 1e-9, "{back}");
        assert_eq!(timeline.cursor_visibility_at(8.0), 1.0);
        assert_eq!(timeline.cursor_visibility_at(10.0), 1.0);
    }

    #[test]
    fn cursor_never_fades_in_at_the_timeline_ends() {
        let timeline = cursor_timeline(vec![clip(0.0, 4.0, true), clip(4.0, 8.0, true)]);
        assert_eq!(timeline.cursor_visibility_at(0.0), 0.0);
        assert_eq!(timeline.cursor_visibility_at(0.1), 0.0);
        assert_eq!(timeline.cursor_visibility_at(4.0), 0.0);
        assert_eq!(timeline.cursor_visibility_at(7.95), 0.0);
    }

    #[test]
    fn adjacent_hidden_clips_fade_as_one_run() {
        let timeline = cursor_timeline(vec![
            clip(0.0, 2.0, false),
            clip(2.0, 4.0, true),
            clip(4.0, 6.0, true),
            clip(6.0, 8.0, false),
        ]);
        assert_eq!(timeline.cursor_visibility_at(3.9), 0.0);
        assert_eq!(timeline.cursor_visibility_at(4.0), 0.0);
        assert_eq!(timeline.cursor_visibility_at(4.1), 0.0);
        assert!(timeline.cursor_visibility_at(5.9) > 0.0);
    }

    #[test]
    fn cursor_visibility_follows_held_output_time() {
        let mut timeline = cursor_timeline(vec![clip(0.0, 4.0, false), clip(4.0, 8.0, true)]);
        timeline.text_segments = vec![fullscreen_text(1.0, 3.0)];
        assert_eq!(timeline.cursor_visibility_at(5.0), 1.0);
        assert_eq!(timeline.cursor_visibility_at(6.0), 1.0);
        assert_eq!(
            timeline.cursor_visibility_at(6.0 + CLIP_CURSOR_FADE_SECS),
            0.0
        );
    }

    #[test]
    fn transition_json_is_normalized_by_segment_index() {
        let timeline: TimelineConfiguration = serde_json::from_value(serde_json::json!({
            "segments": [
                { "recordingSegment": 0, "timescale": 1.0, "start": 0.0, "end": 4.0 },
                { "recordingSegment": 0, "timescale": 1.0, "start": 4.0, "end": 8.0 },
                { "recordingSegment": 0, "timescale": 1.0, "start": 8.0, "end": 12.0 }
            ],
            "transitions": [
                { "segmentIndex": 2, "type": "cross-fade", "duration": 0.5 },
                { "segmentIndex": 1, "type": "cross-fade", "duration": 0.25 },
                { "segmentIndex": 2, "type": "fade-through-black", "duration": 1.0 }
            ],
            "zoomSegments": []
        }))
        .unwrap();

        assert_eq!(timeline.transitions.len(), 2);
        assert_eq!(timeline.transitions[0].segment_index, 1);
        assert_eq!(timeline.transitions[1].segment_index, 2);
        assert_eq!(
            timeline.transitions[1].kind,
            ClipTransitionType::FadeThroughBlack
        );
    }

    fn write_config_with_motion_blur_values(
        project_path: &std::path::Path,
        cursor_motion_blur: f64,
        screen_motion_blur: Option<f64>,
    ) {
        let mut value = serde_json::to_value(ProjectConfiguration::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        match screen_motion_blur {
            Some(value) => {
                object.insert("screenMotionBlur".to_string(), Value::from(value));
            }
            None => {
                object.remove("screenMotionBlur");
            }
        }
        object
            .get_mut("cursor")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("motionBlur".to_string(), Value::from(cursor_motion_blur));

        std::fs::write(
            project_path.join("project-config.json"),
            serde_json::to_string(&value).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn default_motion_blur_is_full() {
        // 1.0 matches Screen Studio's default amount under length-based blur
        // semantics; the two fields must agree because the editor drives them
        // with one slider and load() re-couples them.
        let config = ProjectConfiguration::default();

        assert_eq!(config.cursor.motion_blur, 1.0);
        assert_eq!(config.screen_motion_blur, 1.0);
    }

    #[test]
    fn mask_without_pixelation_uses_a_visible_safe_default() {
        let segment: MaskSegment = serde_json::from_value(serde_json::json!({
            "start": 0.0,
            "end": 1.0,
            "maskType": "sensitive",
            "center": { "x": 0.5, "y": 0.5 },
            "size": { "x": 0.25, "y": 0.25 }
        }))
        .unwrap();

        assert_eq!(segment.pixelation, 16.0);
    }

    #[test]
    fn load_uses_cursor_motion_blur_when_screen_motion_blur_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        write_config_with_motion_blur_values(dir.path(), 0.0, None);

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        assert_eq!(config.cursor.motion_blur, 0.0);
        assert_eq!(config.screen_motion_blur, 0.0);
    }

    #[test]
    fn load_uses_cursor_motion_blur_when_screen_motion_blur_is_stale() {
        let dir = tempfile::tempdir().unwrap();
        write_config_with_motion_blur_values(dir.path(), 0.0, Some(1.0));

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        assert_eq!(config.cursor.motion_blur, 0.0);
        assert_eq!(config.screen_motion_blur, 0.0);
    }

    #[test]
    fn load_caps_motion_blur_to_slider_range() {
        let dir = tempfile::tempdir().unwrap();
        write_config_with_motion_blur_values(dir.path(), 2.0, Some(2.0));

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        assert_eq!(config.cursor.motion_blur, 1.0);
        assert_eq!(config.screen_motion_blur, 1.0);
    }

    #[test]
    fn load_without_manual_positions_defaults_to_none() {
        let dir = tempfile::tempdir().unwrap();

        let mut value = serde_json::to_value(ProjectConfiguration::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        object
            .get_mut("camera")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("manualPosition");
        object
            .get_mut("background")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("displayPosition");
        std::fs::write(
            dir.path().join("project-config.json"),
            serde_json::to_string(&value).unwrap(),
        )
        .unwrap();

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        assert!(config.camera.manual_position.is_none());
        assert!(config.background.display_position.is_none());
    }

    #[test]
    fn manual_positions_round_trip() {
        let dir = tempfile::tempdir().unwrap();

        let mut config = ProjectConfiguration::default();
        config.camera.manual_position = Some(XY::new(0.25, 0.75));
        config.background.display_position = Some(XY::new(0.5, 0.4));
        std::fs::write(
            dir.path().join("project-config.json"),
            serde_json::to_string(&config).unwrap(),
        )
        .unwrap();

        let loaded = ProjectConfiguration::load(dir.path()).unwrap();

        assert_eq!(loaded.camera.manual_position, Some(XY::new(0.25, 0.75)));
        assert_eq!(loaded.background.display_position, Some(XY::new(0.5, 0.4)));
    }

    fn write_config_with_text_segment(
        project_path: &std::path::Path,
        font_size: f32,
        size_y: f64,
        text_size_version: Option<u32>,
    ) {
        let config = ProjectConfiguration {
            timeline: Some(TimelineConfiguration {
                main_track_gaps: Default::default(),
                segments: Vec::new(),
                transitions: Vec::new(),
                zoom_segments: Vec::new(),
                scene_segments: Vec::new(),
                mask_segments: Vec::new(),
                text_segments: vec![TextSegment {
                    attachment: None,
                    start: 0.0,
                    end: 1.0,
                    track: 0,
                    enabled: true,
                    content: "Text".to_string(),
                    center: XY::new(0.5, 0.5),
                    size: XY::new(0.35, size_y),
                    font_family: "sans-serif".to_string(),
                    font_size,
                    font_weight: 700.0,
                    italic: false,
                    color: "#ffffff".to_string(),
                    background_color: None,
                    background_style: TextBackgroundStyle::Box,
                    uppercase: false,
                    stroke_width: 0.0,
                    stroke_color: "#000000".to_string(),
                    gradient_color: None,
                    glow: 0.0,
                    fade_duration: 0.15,
                    align: TextAlign::Center,
                    letter_spacing: 0.0,
                    line_height: 1.2,
                    opacity: 1.0,
                    shadow: 0.0,
                    animation_in: TextAnimation::Fade,
                    animation_out: TextAnimation::Fade,
                    animation_in_duration: 0.15,
                    animation_out_duration: 0.15,
                    layout: TextLayout::Overlay,
                    layout_transition: 0.5,
                }],
                caption_segments: Vec::new(),
                keyboard_segments: Vec::new(),
                audio_segments: Vec::new(),
                style_segments: Vec::new(),
                image_segments: Vec::new(),
                shape_segments: Vec::new(),
                camera3d_segments: Vec::new(),
            }),
            ..Default::default()
        };

        let mut value = serde_json::to_value(&config).unwrap();
        let object = value.as_object_mut().unwrap();
        match text_size_version {
            Some(version) => {
                object.insert("textSizeVersion".to_string(), Value::from(version));
            }
            None => {
                object.remove("textSizeVersion");
            }
        }
        std::fs::write(
            project_path.join("project-config.json"),
            serde_json::to_string(&value).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn legacy_text_segment_bakes_box_scale_into_font_size() {
        let dir = tempfile::tempdir().unwrap();
        // Legacy renderer drew this at 96 * (0.4 / 0.2) = 2x glyph scale.
        write_config_with_text_segment(dir.path(), 96.0, 0.4, None);

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        let segment = &config.timeline.as_ref().unwrap().text_segments[0];
        assert_eq!(segment.font_size, 192.0);
        assert_eq!(config.text_size_version, TEXT_SIZE_VERSION);

        // The migration must persist so it never runs twice.
        let reloaded = ProjectConfiguration::load(dir.path()).unwrap();
        let segment = &reloaded.timeline.as_ref().unwrap().text_segments[0];
        assert_eq!(segment.font_size, 192.0);
    }

    #[test]
    fn legacy_text_segment_at_base_height_is_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        write_config_with_text_segment(dir.path(), 48.0, 0.2, None);

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        let segment = &config.timeline.as_ref().unwrap().text_segments[0];
        assert_eq!(segment.font_size, 48.0);
        assert_eq!(config.text_size_version, TEXT_SIZE_VERSION);
    }

    #[test]
    fn current_text_config_is_not_rebaked() {
        let dir = tempfile::tempdir().unwrap();
        write_config_with_text_segment(dir.path(), 96.0, 0.4, Some(TEXT_SIZE_VERSION));

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        let segment = &config.timeline.as_ref().unwrap().text_segments[0];
        assert_eq!(segment.font_size, 96.0);
    }

    fn write_config_with_text_fade(project_path: &std::path::Path, fade_duration: f64) {
        let mut config = ProjectConfiguration {
            timeline: Some(TimelineConfiguration {
                main_track_gaps: Default::default(),
                segments: Vec::new(),
                transitions: Vec::new(),
                zoom_segments: Vec::new(),
                scene_segments: Vec::new(),
                mask_segments: Vec::new(),
                text_segments: vec![TextSegment {
                    attachment: None,
                    start: 0.0,
                    end: 1.0,
                    track: 0,
                    enabled: true,
                    content: "Text".to_string(),
                    center: XY::new(0.5, 0.5),
                    size: XY::new(0.35, 0.2),
                    font_family: "sans-serif".to_string(),
                    font_size: 48.0,
                    font_weight: 700.0,
                    italic: false,
                    color: "#ffffff".to_string(),
                    background_color: None,
                    background_style: TextBackgroundStyle::Box,
                    uppercase: false,
                    stroke_width: 0.0,
                    stroke_color: "#000000".to_string(),
                    gradient_color: None,
                    glow: 0.0,
                    fade_duration,
                    align: TextAlign::Center,
                    letter_spacing: 0.0,
                    line_height: 1.2,
                    opacity: 1.0,
                    shadow: 0.0,
                    animation_in: TextAnimation::Fade,
                    animation_out: TextAnimation::Fade,
                    animation_in_duration: 0.15,
                    animation_out_duration: 0.15,
                    layout: TextLayout::Overlay,
                    layout_transition: 0.5,
                }],
                caption_segments: Vec::new(),
                keyboard_segments: Vec::new(),
                audio_segments: Vec::new(),
                style_segments: Vec::new(),
                image_segments: Vec::new(),
                shape_segments: Vec::new(),
                camera3d_segments: Vec::new(),
            }),
            ..Default::default()
        };
        config.text_anim_version = 0;

        let mut value = serde_json::to_value(&config).unwrap();
        let object = value.as_object_mut().unwrap();
        object.remove("textAnimVersion");
        // A legacy file predates the animation fields entirely.
        if let Some(segments) = value
            .pointer_mut("/timeline/textSegments")
            .and_then(Value::as_array_mut)
        {
            for segment in segments {
                let object = segment.as_object_mut().unwrap();
                for key in [
                    "align",
                    "letterSpacing",
                    "lineHeight",
                    "opacity",
                    "shadow",
                    "animationIn",
                    "animationOut",
                    "animationInDuration",
                    "animationOutDuration",
                ] {
                    object.remove(key);
                }
            }
        }
        std::fs::write(
            project_path.join("project-config.json"),
            serde_json::to_string(&value).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn legacy_text_fade_seeds_animation_durations() {
        let dir = tempfile::tempdir().unwrap();
        write_config_with_text_fade(dir.path(), 0.5);

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        let segment = &config.timeline.as_ref().unwrap().text_segments[0];
        assert_eq!(segment.animation_in, TextAnimation::Fade);
        assert_eq!(segment.animation_out, TextAnimation::Fade);
        assert_eq!(segment.animation_in_duration, 0.5);
        assert_eq!(segment.animation_out_duration, 0.5);
        assert_eq!(config.text_anim_version, TEXT_ANIM_VERSION);
    }

    #[test]
    fn legacy_text_zero_fade_disables_animation() {
        let dir = tempfile::tempdir().unwrap();
        write_config_with_text_fade(dir.path(), 0.0);

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        let segment = &config.timeline.as_ref().unwrap().text_segments[0];
        assert_eq!(segment.animation_in, TextAnimation::None);
        assert_eq!(segment.animation_out, TextAnimation::None);
        assert_eq!(segment.animation_in_duration, 0.0);
        assert_eq!(segment.animation_out_duration, 0.0);
    }

    #[test]
    fn text_background_color_is_optional_and_omitted_when_unset() {
        let segment: TextSegment = serde_json::from_value(serde_json::json!({
            "start": 0.0,
            "end": 1.0,
        }))
        .unwrap();
        assert_eq!(segment.background_color, None);
        assert!(
            serde_json::to_value(segment)
                .unwrap()
                .get("backgroundColor")
                .is_none()
        );

        let segment: TextSegment = serde_json::from_value(serde_json::json!({
            "start": 0.0,
            "end": 1.0,
            "backgroundColor": "#102030",
        }))
        .unwrap();
        assert_eq!(segment.background_color.as_deref(), Some("#102030"));
    }

    #[test]
    fn legacy_config_without_motion_rework_fields_resolves_defaults() {
        let dir = tempfile::tempdir().unwrap();

        // Hand-written pre-rework project-config.json: zoom segments carry
        // only start/end/amount/mode (no glideDirection / glideSpeed /
        // instantAnimation / edgeSnapRatio), the cursor uses the old spring
        // triple, and the camera uses the position enum.
        let legacy_json = r#"{
            "camera": {
                "hide": false,
                "mirror": false,
                "position": { "x": "left", "y": "top" },
                "size": 25.0
            },
            "cursor": {
                "animationStyle": "custom",
                "tension": 120.0,
                "mass": 2.0,
                "friction": 32.0
            },
            "timeline": {
                "segments": [
                    { "recordingSegment": 0, "timescale": 1.0, "start": 0.0, "end": 10.0 }
                ],
                "zoomSegments": [
                    { "start": 1.0, "end": 3.0, "amount": 2.0, "mode": "auto" },
                    {
                        "start": 5.0,
                        "end": 7.0,
                        "amount": 1.5,
                        "mode": { "manual": { "x": 0.25, "y": 0.75 } }
                    }
                ]
            }
        }"#;
        std::fs::write(dir.path().join("project-config.json"), legacy_json).unwrap();

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        let timeline = config.timeline.as_ref().expect("timeline should load");
        assert_eq!(timeline.zoom_segments.len(), 2);
        for segment in &timeline.zoom_segments {
            assert_eq!(segment.glide_direction, GlideDirection::None);
            assert_eq!(segment.glide_speed, 0.5);
            assert!(!segment.instant_animation);
            assert_eq!(segment.edge_snap_ratio, 0.25);
        }
        assert!(matches!(timeline.zoom_segments[0].mode, ZoomMode::Auto));
        assert!(matches!(
            timeline.zoom_segments[1].mode,
            ZoomMode::Manual { x, y }
                if (x - 0.25).abs() < f32::EPSILON && (y - 0.75).abs() < f32::EPSILON
        ));

        // The old cursor spring triple survives untouched.
        assert_eq!(config.cursor.animation_style, CursorAnimationStyle::Custom);
        assert_eq!(config.cursor.tension, 120.0);
        assert_eq!(config.cursor.mass, 2.0);
        assert_eq!(config.cursor.friction, 32.0);

        // The camera position enum still parses.
        assert!(matches!(config.camera.position.x, CameraXPosition::Left));
        assert!(matches!(config.camera.position.y, CameraYPosition::Top));

        // Config written back by the load migration must round-trip with the
        // resolved defaults intact.
        let reloaded = ProjectConfiguration::load(dir.path()).unwrap();
        let reloaded_timeline = reloaded.timeline.as_ref().unwrap();
        assert_eq!(reloaded_timeline.zoom_segments.len(), 2);
        assert_eq!(reloaded_timeline.zoom_segments[0].glide_speed, 0.5);
        assert_eq!(reloaded_timeline.zoom_segments[0].edge_snap_ratio, 0.25);
        assert!(!reloaded_timeline.zoom_segments[0].instant_animation);

        // The screen movement spring (which drives the new zoom timeline)
        // resolves to its default for legacy configs.
        let spring = config.screen_movement_spring;
        let default_spring = ScreenMovementSpring::default();
        assert_eq!(spring.stiffness, default_spring.stiffness);
        assert_eq!(spring.damping, default_spring.damping);
        assert_eq!(spring.mass, default_spring.mass);
    }

    #[test]
    fn legacy_cursor_config_loads_with_ripple_defaults() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("project-config.json"),
            r#"{ "cursor": { "type": "auto", "size": 120 } }"#,
        )
        .unwrap();

        let config = ProjectConfiguration::load(dir.path()).unwrap();

        assert_eq!(*config.cursor.cursor_type(), CursorType::Auto);
        assert_eq!(config.cursor.size, 120);
        assert_eq!(config.cursor.ripple, CursorRippleConfig::default());
        assert!(!config.cursor.ripple.enabled);
        assert_eq!(config.cursor.ripple.color, [71, 133, 255]);
    }

    #[test]
    fn cursor_type_families_round_trip() {
        for (token, expected, family) in [
            ("macos", CursorType::MacOS, Some(CursorFamily::MacOS)),
            (
                "tahoe",
                CursorType::MacOSTahoe,
                Some(CursorFamily::MacOSTahoe),
            ),
            ("windows", CursorType::Windows, Some(CursorFamily::Windows)),
            ("circle", CursorType::Circle, None),
            ("pointer", CursorType::Pointer, None),
            ("auto", CursorType::Auto, None),
        ] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(
                dir.path().join("project-config.json"),
                format!(r#"{{ "cursor": {{ "type": "{token}" }} }}"#),
            )
            .unwrap();

            let config = ProjectConfiguration::load(dir.path()).unwrap();
            assert_eq!(*config.cursor.cursor_type(), expected, "{token}");
            assert_eq!(config.cursor.cursor_type().family(), family, "{token}");

            let json = serde_json::to_value(&config.cursor).unwrap();
            assert_eq!(json["type"], token, "{token} does not re-serialise");
        }
    }

    #[test]
    fn set_cursor_type_replaces_the_private_field() {
        let mut cursor = CursorConfiguration::default();
        assert_eq!(*cursor.cursor_type(), CursorType::Auto);

        cursor.set_cursor_type(CursorType::MacOSTahoe);

        assert_eq!(*cursor.cursor_type(), CursorType::MacOSTahoe);
    }

    #[test]
    fn ripple_config_clamps_hand_edited_values() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("project-config.json"),
            r#"{ "cursor": { "ripple": {
                "enabled": true,
                "color": [10, 20, 30],
                "strength": 9.0,
                "size": 0.0,
                "duration": 40.0
            } } }"#,
        )
        .unwrap();

        let config = ProjectConfiguration::load(dir.path()).unwrap();
        let ripple = &config.cursor.ripple;

        assert!(ripple.enabled);
        assert_eq!(ripple.color, [10, 20, 30]);
        assert_eq!(ripple.strength_clamped(), 1.0);
        assert_eq!(ripple.size_clamped(), 0.25);
        assert_eq!(ripple.duration_clamped(), 1.5);

        let nonfinite = CursorRippleConfig {
            strength: f32::NAN,
            size: f32::INFINITY,
            duration: f32::NEG_INFINITY,
            ..Default::default()
        };
        assert_eq!(
            nonfinite.strength_clamped(),
            CursorRippleConfig::DEFAULT_STRENGTH
        );
        assert_eq!(nonfinite.size_clamped(), CursorRippleConfig::DEFAULT_SIZE);
        assert_eq!(
            nonfinite.duration_clamped(),
            CursorRippleConfig::DEFAULT_DURATION
        );
    }
}

#[cfg(test)]
mod overlay_order_tests {
    use super::{OverlayTrack, OverlayTrackKind, ProjectConfiguration};

    fn layer(kind: OverlayTrackKind, track: u32) -> OverlayTrack {
        OverlayTrack { kind, track }
    }

    #[test]
    fn old_projects_keep_the_default_stack() {
        let project: ProjectConfiguration = serde_json::from_str("{}").unwrap();
        let available = [
            layer(OverlayTrackKind::Text, 0),
            layer(OverlayTrackKind::Image, 0),
            layer(OverlayTrackKind::Mask, 0),
        ];
        assert_eq!(project.resolved_overlay_order(&available), available);
    }

    #[test]
    fn custom_stack_roundtrips_and_ignores_stale_duplicate_entries() {
        let text = layer(OverlayTrackKind::Text, 0);
        let image = layer(OverlayTrackKind::Image, 0);
        let project = ProjectConfiguration {
            overlay_order: vec![image, image, layer(OverlayTrackKind::Mask, 9), text],
            ..Default::default()
        };
        let restored: ProjectConfiguration =
            serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        assert_eq!(
            restored.resolved_overlay_order(&[text, image]),
            [image, text]
        );
    }

    #[test]
    fn new_layers_appear_above_the_saved_stack() {
        let text = layer(OverlayTrackKind::Text, 0);
        let image = layer(OverlayTrackKind::Image, 0);
        let new_image = layer(OverlayTrackKind::Image, 1);
        let project = ProjectConfiguration {
            overlay_order: vec![image, text],
            ..Default::default()
        };
        assert_eq!(
            project.resolved_overlay_order(&[text, new_image, image]),
            [new_image, image, text]
        );
    }
}

#[cfg(test)]
mod configuration_write_tests {
    use super::*;

    fn entries(path: &Path) -> Vec<String> {
        let mut names = std::fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    #[test]
    fn preparation_failures_preserve_original_and_remove_temporary_files() {
        let directory = tempfile::tempdir().unwrap();
        let original = ProjectConfiguration::default();
        original.write(directory.path()).unwrap();
        let path = directory.path().join("project-config.json");
        let before = std::fs::read(&path).unwrap();
        let mut changed = original.clone();
        changed.background.padding = 17.0;
        for full_write in [false, true] {
            let error = changed
                .write_with(directory.path(), |file, bytes| {
                    let count = if full_write {
                        bytes.len()
                    } else {
                        bytes.len() / 2
                    };
                    file.write_all(&bytes[..count])?;
                    Err(std::io::Error::other(
                        "injected write or synchronization failure",
                    ))
                })
                .unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::Other);
            assert_eq!(std::fs::read(&path).unwrap(), before);
            assert_eq!(entries(directory.path()), ["project-config.json"]);
        }
        changed.write(directory.path()).unwrap();
        let saved: ProjectConfiguration =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(saved.background.padding, 17.0);
        assert_eq!(entries(directory.path()), ["project-config.json"]);
    }

    #[test]
    fn initial_save_failure_removes_partial_temporary_file_and_can_retry() {
        let directory = tempfile::tempdir().unwrap();
        let config = ProjectConfiguration::default();
        let result = config.write_with(directory.path(), |file, bytes| {
            file.write_all(&bytes[..bytes.len() / 2])?;
            Err(std::io::Error::other("injected initial write failure"))
        });
        assert!(result.is_err());
        assert!(entries(directory.path()).is_empty());
        config.write(directory.path()).unwrap();
        let saved = ProjectConfiguration::load(directory.path()).unwrap();
        assert_eq!(saved.background.padding, config.background.padding);
        assert_eq!(entries(directory.path()), ["project-config.json"]);
    }

    #[test]
    fn replacement_failure_preserves_destination_and_removes_temporary_file() {
        let directory = tempfile::tempdir().unwrap();
        let config = ProjectConfiguration::default();
        let path = directory.path().join("project-config.json");
        let result = config.write_with(directory.path(), |file, bytes| {
            file.write_all(bytes)?;
            file.sync_all()?;
            std::fs::create_dir(&path)?;
            std::fs::write(path.join("keep"), b"external destination")
        });
        assert!(result.is_err());
        assert_eq!(
            std::fs::read(path.join("keep")).unwrap(),
            b"external destination"
        );
        assert_eq!(entries(directory.path()), ["project-config.json"]);
    }

    #[test]
    fn readonly_configuration_is_preserved_without_creating_temporary_files() {
        let directory = tempfile::tempdir().unwrap();
        let config = ProjectConfiguration::default();
        config.write(directory.path()).unwrap();
        let path = directory.path().join("project-config.json");
        let before = std::fs::read(&path).unwrap();
        let original_permissions = std::fs::metadata(&path).unwrap().permissions();
        let mut readonly = original_permissions.clone();
        readonly.set_readonly(true);
        std::fs::set_permissions(&path, readonly).unwrap();
        let result = config.write(directory.path());
        std::fs::set_permissions(&path, original_permissions).unwrap();
        assert_eq!(
            result.unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied
        );
        assert_eq!(std::fs::read(path).unwrap(), before);
        assert_eq!(entries(directory.path()), ["project-config.json"]);
    }

    #[test]
    fn configuration_directory_is_not_replaced() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("project-config.json");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("keep"), b"original").unwrap();
        let error = ProjectConfiguration::default()
            .write(directory.path())
            .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert_eq!(std::fs::read(path.join("keep")).unwrap(), b"original");
        assert_eq!(entries(directory.path()), ["project-config.json"]);
    }

    #[cfg(unix)]
    #[test]
    fn configuration_symlink_target_and_permissions_are_preserved() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let directory = tempfile::tempdir().unwrap();
        let target = directory.path().join("original.json");
        std::fs::write(&target, b"original").unwrap();
        let path = directory.path().join("project-config.json");
        symlink(&target, &path).unwrap();
        assert_eq!(
            ProjectConfiguration::default()
                .write(directory.path())
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidInput
        );
        assert!(
            std::fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"original");
        std::fs::remove_file(&path).unwrap();
        let config = ProjectConfiguration::default();
        config.write(directory.path()).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
        config.write(directory.path()).unwrap();
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o640
        );
    }
}
