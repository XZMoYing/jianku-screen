//! Deterministic spring-simulated zoom transform timeline.
//!
//! Replaces both the duration-based easing state machine that used to live in
//! `zoom.rs` (spring_ease / spring_ease_out / instant_ease over
//! `ZOOM_DURATION`) and the cursor-following `ZoomFocusInterpolator` layer.
//!
//! Three channels — `amount` (zoom scale), `center` (2D framing center in
//! `SegmentBounds::from_amount_center` travel space) and `activity` (the 0/1
//! "any zoom active" step that drives camera scale-during-zoom) — are each
//! integrated by an analytic [`SpringMassDamperSimulation`] chasing
//! step-function targets, retargeted every 8 ms step with velocity always
//! carried across retargets. There are no fixed animation durations and no
//! boundary special-cases: segment starts/ends/re-aims are just target changes
//! the spring smooths through for continuous motion.
//!
//! The timeline lives in TIMELINE time. Cursor events are in RECORDING time,
//! so click-cluster construction and the "active cluster at time t" lookup map
//! through the project's [`TimelineConfiguration`] (identity when absent).
//!
//! Precompute is lazy (`ensure_precomputed_until`) and must happen in the same
//! mutable phase render loops already used for the focus interpolator; the
//! render hot path only calls [`ZoomTransformTimeline::sample`], which is an
//! index + lerp over the cached samples with no allocation and no locking.
//! The result is a pure function of (segments, cursor events, spring config),
//! so sequential playback and seeking produce bit-identical transforms, and
//! export matches playback by construction.

use cap_project::{
    Crop, CursorEvents, OverlayAttachment, ProjectConfiguration, ScreenMovementSpring,
    TimelineConfiguration, XY, ZoomEasing, ZoomMode, ZoomSegment, ZoomSourceSlice,
};

use crate::{
    spring_mass_damper::{SpringMassDamperSimulation, SpringMassDamperSimulationConfig},
    zoom::{InterpolatedZoom, SegmentBounds},
};

/// Fixed precompute step (125 Hz), matching the sampling density the old
/// focus interpolator used.
const STEP_MS: f64 = 8.0;

/// Instant-animation segments snap all channels (no spring) while inside the
/// segment and within this window of its boundaries.
const INSTANT_SNAP_WINDOW_SECS: f64 = 0.1;

/// While the zoom amount is at (or within a hair of) identity the viewport
/// covers the whole frame regardless of the center, so the center channel is
/// free to track its target instantly — this pre-aims upcoming zooms so they
/// scale straight toward their focus. Any center jump while amount <= this
/// bound moves the viewport by at most (bound - 1) of the card: sub-pixel.
const CENTER_PREAIM_MAX_AMOUNT: f32 = 1.0005;

/// Greedy click-cluster bounding-box limits, as a fraction of the visible
/// zoomed viewport (50% width x 70% height).
const CLUSTER_WIDTH_RATIO: f64 = 0.5;
const CLUSTER_HEIGHT_RATIO: f64 = 0.7;

/// Fallback focus when a segment has no usable cursor data.
const FALLBACK_FOCUS: (f64, f64) = (0.5, 0.5);

/// Maps raw display-UV cursor coordinates into cropped-content UV space.
///
/// Cursor events are normalized to the FULL recorded display, but zoom
/// centers ([`SegmentBounds::from_amount_center`]) are proportions of the
/// rendered (cropped) content. Without this remap a cropped recording aims
/// its auto zoom at the wrong spot — and clustering dead-zone distances are
/// measured in the wrong scale. Identity when the recording is uncropped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorCropMap {
    /// Crop top-left in raw display UV.
    offset: XY<f64>,
    /// Crop size in raw display UV.
    scale: XY<f64>,
}

impl CursorCropMap {
    /// `None` when the crop covers the whole screen (identity) or when the
    /// inputs are degenerate.
    pub fn from_crop(crop: &Crop, screen_size: XY<u32>) -> Option<Self> {
        if screen_size.x == 0 || screen_size.y == 0 || crop.size.x == 0 || crop.size.y == 0 {
            return None;
        }
        if crop.position.x == 0
            && crop.position.y == 0
            && crop.size.x >= screen_size.x
            && crop.size.y >= screen_size.y
        {
            return None;
        }
        let screen = XY::new(f64::from(screen_size.x), f64::from(screen_size.y));
        Some(Self {
            offset: XY::new(
                f64::from(crop.position.x) / screen.x,
                f64::from(crop.position.y) / screen.y,
            ),
            scale: XY::new(
                f64::from(crop.size.x) / screen.x,
                f64::from(crop.size.y) / screen.y,
            ),
        })
    }

    /// Raw display UV -> content UV. Positions outside the crop map outside
    /// [0, 1]; consumers clamp at the point of use so movement into a
    /// cropped-away strip still aims the camera at that content edge.
    fn map(&self, x: f64, y: f64) -> (f64, f64) {
        (
            (x - self.offset.x) / self.scale.x,
            (y - self.offset.y) / self.scale.y,
        )
    }
}

struct TimedCursorCropMap {
    start: f64,
    end: f64,
    crop: Option<CursorCropMap>,
}

struct CursorCropMaps {
    base: Option<CursorCropMap>,
    styles: Vec<TimedCursorCropMap>,
}

impl CursorCropMaps {
    fn from_project(project: &ProjectConfiguration, screen_size: XY<u32>) -> Self {
        let base = project
            .background
            .crop
            .as_ref()
            .and_then(|crop| CursorCropMap::from_crop(crop, screen_size));
        let mut maps = Self {
            base,
            styles: Vec::new(),
        };
        let Some(timeline) = &project.timeline else {
            return maps;
        };
        if timeline.style_segments.is_empty()
            || !timeline
                .zoom_segments
                .iter()
                .any(|segment| matches!(segment.mode, ZoomMode::Auto))
        {
            return maps;
        }

        let mut styles: Vec<_> = timeline
            .style_segments
            .iter()
            .enumerate()
            .filter_map(|(index, segment)| {
                segment
                    .overrides
                    .background
                    .as_ref()
                    .filter(|_| segment.is_active_at(segment.start))
                    .map(|background| (index, segment, background))
            })
            .collect();
        styles.sort_unstable_by(|(left_index, left, _), (right_index, right, _)| {
            left.track
                .cmp(&right.track)
                .then_with(|| {
                    left.start
                        .partial_cmp(&right.start)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| left_index.cmp(right_index))
        });
        maps.styles = styles
            .into_iter()
            .map(|(_, segment, background)| TimedCursorCropMap {
                start: segment.start,
                end: segment.end,
                crop: background
                    .crop
                    .as_ref()
                    .and_then(|crop| CursorCropMap::from_crop(crop, screen_size)),
            })
            .collect();
        maps
    }

    fn for_original_phases(&self, spans: &[PhaseSpan]) -> Self {
        let styles = self
            .styles
            .iter()
            .flat_map(|style| {
                spans.iter().filter_map(|span| {
                    let start = style.start.max(span.start);
                    let end = style.end.min(span.end);
                    (span.rate > 0.0 && start < end).then(|| TimedCursorCropMap {
                        start: span.original_time(start),
                        end: span.original_time(end),
                        crop: style.crop,
                    })
                })
            })
            .collect();
        Self {
            base: self.base,
            styles,
        }
    }
}

struct CroppedClusters {
    crop: Option<CursorCropMap>,
    clusters: Vec<ClickCluster>,
}

struct TimedClusterVariant {
    start: f64,
    end: f64,
    variant: usize,
}

enum ZoomClusters {
    Static(Vec<ClickCluster>),
    Styled {
        variants: Vec<CroppedClusters>,
        styles: Vec<TimedClusterVariant>,
    },
}

impl ZoomClusters {
    fn new(
        cursor_events: &CursorEvents,
        recording_start: f64,
        recording_end: f64,
        segment: &ZoomSegment,
        crops: &CursorCropMaps,
    ) -> Self {
        let build = |crop| {
            build_clusters(
                cursor_events,
                recording_start,
                recording_end,
                segment.amount,
                crop,
            )
        };
        let base = build(crops.base);
        let overlaps =
            |style: &&TimedCursorCropMap| style.start <= segment.end && style.end > segment.start;
        if !crops
            .styles
            .iter()
            .filter(overlaps)
            .any(|style| style.crop != crops.base)
        {
            return Self::Static(base);
        }

        let mut variants = vec![CroppedClusters {
            crop: crops.base,
            clusters: base,
        }];
        let styles = crops
            .styles
            .iter()
            .filter(overlaps)
            .map(|style| {
                let variant = variants
                    .iter()
                    .position(|variant| variant.crop == style.crop)
                    .unwrap_or_else(|| {
                        let index = variants.len();
                        variants.push(CroppedClusters {
                            crop: style.crop,
                            clusters: build(style.crop),
                        });
                        index
                    });
                TimedClusterVariant {
                    start: style.start,
                    end: style.end,
                    variant,
                }
            })
            .collect();
        Self::Styled { variants, styles }
    }

    fn center_at(&self, timeline_secs: f64, recording_ms: f64) -> Option<(f64, f64)> {
        let clusters = match self {
            Self::Static(clusters) => clusters,
            Self::Styled { variants, styles } => {
                let variant = styles
                    .iter()
                    .rev()
                    .find(|style| timeline_secs >= style.start && timeline_secs < style.end)
                    .map_or(0, |style| style.variant);
                &variants[variant].clusters
            }
        };
        cluster_center_at_time(clusters, recording_ms)
    }
}

#[derive(Debug)]
pub(crate) struct ClickCluster {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
    start_time_ms: f64,
    last_time_ms: f64,
}

impl ClickCluster {
    fn new(x: f64, y: f64, time_ms: f64) -> Self {
        Self {
            min_x: x,
            max_x: x,
            min_y: y,
            max_y: y,
            start_time_ms: time_ms,
            last_time_ms: time_ms,
        }
    }

    fn can_add(&self, x: f64, y: f64, max_w: f64, max_h: f64) -> bool {
        let new_w = self.max_x.max(x) - self.min_x.min(x);
        let new_h = self.max_y.max(y) - self.min_y.min(y);
        new_w <= max_w && new_h <= max_h
    }

    fn add(&mut self, x: f64, y: f64, time_ms: f64) {
        self.min_x = self.min_x.min(x);
        self.max_x = self.max_x.max(x);
        self.min_y = self.min_y.min(y);
        self.max_y = self.max_y.max(y);
        self.last_time_ms = time_ms;
    }

    fn center(&self) -> (f64, f64) {
        (
            (self.min_x + self.max_x) / 2.0,
            (self.min_y + self.max_y) / 2.0,
        )
    }
}

/// Greedily clusters ALL mouse movement inside a segment's RECORDING-time
/// range into bounding boxes limited to a fraction of the visible zoomed
/// viewport. Every move participates — not just clicks — so the camera
/// re-aims whenever the cursor travels outside the current cluster's
/// dead-zone box (hovering into a corner pans the view there even without a
/// click). Click positions are inherently part of the move stream, so they
/// need no separate pass.
pub(crate) fn build_clusters(
    cursor_events: &CursorEvents,
    segment_start_secs: f64,
    segment_end_secs: f64,
    zoom_amount: f64,
    crop: Option<CursorCropMap>,
) -> Vec<ClickCluster> {
    let start_ms = segment_start_secs * 1000.0;
    let end_ms = segment_end_secs * 1000.0;
    let cluster_w = CLUSTER_WIDTH_RATIO / zoom_amount.max(1.0);
    let cluster_h = CLUSTER_HEIGHT_RATIO / zoom_amount.max(1.0);
    // Clustering happens in CONTENT UV space: dead-zone box limits are
    // fractions of the visible (cropped) viewport, so raw display UVs must be
    // remapped before distances mean what the constants say they mean.
    let map_uv = |x: f64, y: f64| crop.map_or((x, y), |c| c.map(x, y));

    // Non-finite coordinates (corrupted files, synthetic event generators)
    // must never reach the cluster math: NaN propagates through min/max and
    // clamp, which would poison the spring targets for the whole timeline.
    let finite = |m: &&cap_project::CursorMoveEvent| {
        m.x.is_finite() && m.y.is_finite() && m.time_ms.is_finite()
    };

    let events_in_range: Vec<&cap_project::CursorMoveEvent> = cursor_events
        .moves
        .iter()
        .filter(finite)
        .filter(|m| m.time_ms >= start_ms && m.time_ms <= end_ms)
        .collect();

    if events_in_range.is_empty() {
        let fallback = cursor_events
            .moves
            .iter()
            .filter(finite)
            .rev()
            .find(|m| m.time_ms <= start_ms)
            .or_else(|| {
                cursor_events
                    .moves
                    .iter()
                    .filter(finite)
                    .find(|m| m.time_ms >= start_ms)
            });

        if let Some(evt) = fallback {
            let (x, y) = map_uv(evt.x, evt.y);
            return vec![ClickCluster::new(x, y, evt.time_ms)];
        }
        return vec![];
    }

    let mut clusters = Vec::new();
    let first = events_in_range[0];
    let (first_x, first_y) = map_uv(first.x, first.y);
    let mut current = ClickCluster::new(first_x, first_y, first.time_ms);

    for evt in &events_in_range[1..] {
        let (x, y) = map_uv(evt.x, evt.y);
        if current.can_add(x, y, cluster_w, cluster_h) {
            current.add(x, y, evt.time_ms);
        } else {
            clusters.push(current);
            current = ClickCluster::new(x, y, evt.time_ms);
        }
    }
    clusters.push(current);

    clusters
}

/// The active cluster at `time_ms` (RECORDING time) is the last cluster whose
/// first event time is <= t; the spring smooths the discrete re-aims.
pub(crate) fn cluster_center_at_time(
    clusters: &[ClickCluster],
    time_ms: f64,
) -> Option<(f64, f64)> {
    clusters
        .iter()
        .rev()
        .find(|c| c.start_time_ms <= time_ms)
        .or_else(|| clusters.first())
        .map(|c| c.center())
}

/// One entry of the timeline-time -> recording-time mapping derived from
/// [`TimelineConfiguration::get_segment_time`]'s accumulation logic.
#[derive(Clone, Copy)]
struct TimeMapSegment {
    segment_index: usize,
    timeline_start: f64,
    timeline_end: f64,
    recording_start: f64,
    timescale: f64,
    recording_clip: u32,
}

fn build_time_map(timeline: Option<&TimelineConfiguration>) -> Vec<TimeMapSegment> {
    let Some(timeline) = timeline else {
        return Vec::new();
    };

    let mut map = Vec::with_capacity(timeline.segments.len());
    let mut accum = 0.0;
    for (segment_index, segment) in timeline.segments.iter().enumerate() {
        accum += timeline.gap_before(segment_index);
        if !timeline.transitions.is_empty() {
            accum -= timeline
                .effective_transition(segment_index)
                .map_or(0.0, |transition| transition.duration);
        }
        let duration = segment.duration();
        if !duration.is_finite() || duration <= 0.0 {
            continue;
        }
        map.push(TimeMapSegment {
            segment_index,
            timeline_start: accum,
            timeline_end: accum + duration,
            recording_start: segment.start,
            timescale: segment.timescale,
            recording_clip: segment.recording_clip,
        });
        accum += duration;
    }

    let holds = timeline.hold_windows();
    if holds.is_empty() {
        return map;
    }

    let mut shift = 0.0;
    let held_clock: Vec<_> = holds
        .into_iter()
        .map(|(start, end)| {
            let hold = (start - shift, start, end, shift);
            shift += end - start;
            hold
        })
        .collect();
    let mut out = Vec::with_capacity(map.len() + held_clock.len());
    // Each overlapping clip crosses the same output hold independently.
    for segment in map {
        let source_at =
            |time| segment.recording_start + (time - segment.timeline_start) * segment.timescale;
        let mut effective_start = segment.timeline_start;
        let first_hold = held_clock.partition_point(|(position, ..)| *position < effective_start);
        let mut shift = held_clock
            .get(first_hold)
            .map_or(shift, |&(_, _, _, before)| before);
        for &(effective_hold, hold_start, hold_end, _) in &held_clock[first_hold..] {
            if effective_hold >= segment.timeline_end {
                break;
            }
            if effective_hold > effective_start {
                out.push(TimeMapSegment {
                    timeline_start: effective_start + shift,
                    timeline_end: hold_start,
                    recording_start: source_at(effective_start),
                    ..segment
                });
            }
            out.push(TimeMapSegment {
                timeline_start: hold_start,
                timeline_end: hold_end,
                recording_start: source_at(effective_hold),
                timescale: 0.0,
                ..segment
            });
            effective_start = effective_hold;
            shift += hold_end - hold_start;
        }
        out.push(TimeMapSegment {
            timeline_start: effective_start + shift,
            timeline_end: segment.timeline_end + shift,
            recording_start: source_at(effective_start),
            ..segment
        });
    }
    out
}

/// Maps a timeline timestamp to recording seconds. Identity when no timeline
/// is configured; clamps to the nearest edit boundary outside the timeline.
fn map_timeline_to_recording_secs(
    map: &[TimeMapSegment],
    timeline_secs: f64,
    recording_clip: Option<u32>,
    prefer_outgoing: bool,
) -> f64 {
    let Some(first) = map.first() else {
        return timeline_secs;
    };

    if timeline_secs <= first.timeline_start {
        return first.recording_start;
    }

    if let Some(segment) =
        active_time_map_segment(map, timeline_secs, recording_clip, prefer_outgoing)
    {
        return segment.recording_start
            + (timeline_secs - segment.timeline_start) * segment.timescale;
    }

    let last = map.last().expect("map is non-empty");
    last.recording_start + (last.timeline_end - last.timeline_start) * last.timescale
}

fn active_time_map_segment(
    map: &[TimeMapSegment],
    timeline_secs: f64,
    recording_clip: Option<u32>,
    prefer_outgoing: bool,
) -> Option<&TimeMapSegment> {
    let contains = |segment: &&TimeMapSegment| {
        timeline_secs >= segment.timeline_start && timeline_secs < segment.timeline_end
    };
    recording_clip
        .and_then(|recording_clip| {
            if prefer_outgoing {
                map.iter()
                    .filter(contains)
                    .find(|segment| segment.recording_clip == recording_clip)
            } else {
                map.iter()
                    .rev()
                    .filter(contains)
                    .find(|segment| segment.recording_clip == recording_clip)
            }
        })
        .or_else(|| map.iter().rev().find(contains))
}

/// Default transition duration (seconds) for parametric zoom easing curves.
const DEFAULT_CURVE_DURATION_SECS: f64 = 0.65;

/// Evaluates one of the parametric zoom easing curves for normalized `t` in `[0, 1]`.
pub fn eval_zoom_easing(easing: ZoomEasing, t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    match easing {
        ZoomEasing::Default => t,
        ZoomEasing::None => {
            if t >= 1.0 {
                1.0
            } else {
                0.0
            }
        }
        ZoomEasing::Linear => t,
        ZoomEasing::EaseIn => 1.0 - (t * std::f64::consts::FRAC_PI_2).cos(),
        ZoomEasing::QuadIn => t * t,
        ZoomEasing::CubicIn => t * t * t,
        ZoomEasing::EaseOut => (t * std::f64::consts::FRAC_PI_2).sin(),
        ZoomEasing::QuadOut => 1.0 - (1.0 - t).powi(2),
        ZoomEasing::CubicOut => 1.0 - (1.0 - t).powi(3),
        ZoomEasing::EaseInOut => 0.5 * (1.0 - (std::f64::consts::PI * t).cos()),
        ZoomEasing::QuadInOut => {
            if t < 0.5 {
                2.0 * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
            }
        }
        ZoomEasing::CubicInOut => {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
            }
        }
        ZoomEasing::BackOut => {
            const C1: f64 = 1.70158;
            const C3: f64 = C1 + 1.0;
            1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
        }
    }
}

#[derive(Clone, Copy)]
struct CurveTransition {
    easing: ZoomEasing,
    start_time: f64,
    duration: f64,
    from_amount: f32,
    from_center: XY<f32>,
    from_activity: f32,
}

/// One precomputed step. Sample times are implicit: `samples[i]` is the state
/// at `i * STEP_MS`, so lookup is pure index math.
#[derive(Clone, Copy, Debug)]
struct TimelineSample {
    amount: f32,
    center: XY<f32>,
    activity: f32,
    snapped: bool,
}

struct PrecomputeState {
    /// 2D framing center in `from_amount_center` travel space.
    center_sim: SpringMassDamperSimulation,
    /// x = zoom amount, y = zoom activity (0/1 step -> smooth camera driver).
    aux_sim: SpringMassDamperSimulation,
    /// Last center target while a segment was active. Held during zoom-out so
    /// the outgoing framing stays anchored instead of re-aiming mid-flight.
    held_center_target: XY<f32>,
    /// Index of the active zoom segment on the previous step, used to detect
    /// segment entry/exit/handoff for parametric easing curves.
    last_active_segment: Option<usize>,
    /// Active parametric easing transition when a segment uses a non-spring curve.
    active_curve: Option<CurveTransition>,
}

struct StepTargets {
    amount: f32,
    center: XY<f32>,
    activity: f32,
    segment_active: bool,
    active_segment: Option<usize>,
    easing: ZoomEasing,
    snap: bool,
}

#[derive(Clone, Copy)]
struct PhaseSpan {
    segment_index: usize,
    slice_index: usize,
    start: f64,
    end: f64,
    original_start: f64,
    rate: f64,
    move_start: f64,
    move_end: f64,
    source_rate: f64,
}

impl PhaseSpan {
    fn original_time(&self, output_time: f64) -> f64 {
        self.original_start + (output_time - self.start) * self.rate
    }

    fn within(&self, start: f64, end: f64) -> Self {
        Self {
            start,
            end,
            original_start: self.original_time(start),
            ..*self
        }
    }
}

struct PhaseTrack {
    spans: Vec<PhaseSpan>,
    original: ZoomTransformTimeline,
}

struct ZoomRenderPlan {
    segments: Vec<ZoomSegment>,
    time_map: Vec<TimeMapSegment>,
    phase_tracks: Vec<PhaseTrack>,
}

#[derive(serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ZoomTrackProjection {
    pub group_index: u32,
    pub spans: Vec<ZoomTrackSpan>,
    pub has_conflict: bool,
    pub has_missing_source: bool,
}

#[derive(serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ZoomTrackSpan {
    pub segment_index: u32,
    pub slice_index: u32,
    pub start: f64,
    pub end: f64,
    pub phase_start: f64,
    pub phase_end: f64,
    pub available_start: f64,
    pub available_end: f64,
    pub move_start: f64,
    pub move_end: f64,
    pub source_rate: f64,
}

struct ProjectedPhases {
    spans: Vec<PhaseSpan>,
    original_map: Vec<TimeMapSegment>,
    has_missing_source: bool,
}

struct PlacedZoomGroup<'a> {
    group_index: usize,
    segment: &'a ZoomSegment,
    phase_origin: f64,
    original: ProjectedPhases,
    visible: Vec<VisibleZoomSpan>,
    has_conflict: bool,
}

struct VisibleZoomSpan {
    span: PhaseSpan,
    available: PhaseSpan,
}

fn slice_trim(slice: &ZoomSourceSlice) -> Option<cap_project::ZoomSliceTrim> {
    slice.trim.filter(|trim| {
        trim.start.is_finite()
            && trim.end.is_finite()
            && trim.start < trim.end
            && (trim.start > slice.phase_start || trim.end < slice.phase_end)
    })
}

fn trim_visible_span(
    available: PhaseSpan,
    slice: &ZoomSourceSlice,
    phase_origin: f64,
) -> Option<VisibleZoomSpan> {
    let span = if let Some(trim) = slice_trim(slice) {
        let low = phase_origin + trim.start.max(slice.phase_start);
        let high = phase_origin + trim.end.min(slice.phase_end);
        if available.rate == 0.0 {
            if !(low..high).contains(&available.original_start) {
                return None;
            }
            available
        } else {
            let time_at_phase =
                |phase| available.start + (phase - available.original_start) / available.rate;
            let start = available.start.max(time_at_phase(low));
            let end = available.end.min(time_at_phase(high));
            if end <= start {
                return None;
            }
            available.within(start, end)
        }
    } else {
        available
    };
    Some(VisibleZoomSpan { span, available })
}

fn visible_phase_spans(
    spans: &[PhaseSpan],
    stationary: &[&ZoomSegment],
    claimed: &[PhaseSpan],
) -> (Vec<PhaseSpan>, bool) {
    let mut visible = Vec::new();
    let mut has_conflict = false;
    for span in spans {
        let mut blocked: Vec<_> = stationary
            .iter()
            .filter(|segment| segment.start < segment.end)
            .map(|segment| (segment.start.next_up(), segment.end.next_up()))
            .chain(
                claimed
                    .iter()
                    .filter(|other| other.segment_index == span.segment_index)
                    .map(|other| (other.start, other.end)),
            )
            .filter(|&(start, end)| start < span.end && end > span.start)
            .collect();
        has_conflict |= blocked
            .iter()
            .any(|&(start, end)| end.min(span.end) - start.max(span.start) > 1e-7);
        blocked.sort_unstable_by(|left, right| left.0.total_cmp(&right.0));
        let mut start = span.start;
        for (blocked_start, blocked_end) in blocked {
            if blocked_start > start {
                visible.push(span.within(start, blocked_start));
            }
            start = start.max(blocked_end);
            if start >= span.end {
                break;
            }
        }
        if start < span.end {
            visible.push(span.within(start, span.end));
        }
    }
    (visible, has_conflict)
}

fn project_zoom_phases(
    segment: &ZoomSegment,
    timeline: &TimelineConfiguration,
    time_map: &[TimeMapSegment],
    phase_origin: f64,
) -> Option<ProjectedPhases> {
    if segment.attachment.is_some()
        || !matches!(segment.mode, ZoomMode::Auto)
        || segment.source_slices.len() < 2
        || !segment.start.is_finite()
        || !segment.end.is_finite()
    {
        return None;
    }
    let mut spans = Vec::new();
    let mut original_map = Vec::new();
    let mut previous_end = 0.0;
    let mut changed = false;
    let mut has_missing_source = false;
    for (slice_index, slice) in segment.source_slices.iter().enumerate() {
        changed |= slice_trim(slice).is_some();
        let phase_duration = slice.phase_end - slice.phase_start;
        if !phase_duration.is_finite()
            || phase_duration <= 0.0
            || (slice.phase_start - previous_end).abs() > 1e-6
        {
            return None;
        }
        previous_end = slice.phase_end;
        if slice.attachment.is_none() && slice.source_end.is_none() {
            continue;
        }
        let Some(OverlayAttachment::Clip {
            clip_id,
            source_time,
            ..
        }) = &slice.attachment
        else {
            return None;
        };
        let source_end = slice.source_end?;
        let original_rate = (source_end - source_time) / phase_duration;
        if !original_rate.is_finite() || original_rate < 0.0 {
            return None;
        }
        let offset = slice
            .source_offset
            .filter(|offset| offset.is_finite())
            .unwrap_or(0.0);
        changed |= offset != 0.0;
        let shifted_start = source_time + offset;
        let shifted_end = source_end + offset;
        let current_clip = timeline.segments.iter().enumerate().find(|(_, clip)| {
            clip.id.as_ref() == Some(clip_id)
                && slice
                    .recording_segment
                    .is_none_or(|recording| recording == clip.recording_clip)
        });
        let original_start = phase_origin + slice.phase_start;
        if let Some(recording_clip) = slice
            .recording_segment
            .or_else(|| current_clip.map(|(_, clip)| clip.recording_clip))
        {
            original_map.push(TimeMapSegment {
                segment_index: current_clip.map_or(usize::MAX, |(index, _)| index),
                timeline_start: original_start,
                timeline_end: phase_origin + slice.phase_end,
                recording_start: *source_time,
                timescale: original_rate,
                recording_clip,
            });
        }
        let Some((segment_index, clip)) = current_clip else {
            changed = true;
            has_missing_source = true;
            continue;
        };
        let mut covered_phase = 0.0;
        for current in time_map
            .iter()
            .filter(|entry| entry.segment_index == segment_index)
        {
            let span = if current.timescale == 0.0 {
                let frozen_source = current.recording_start;
                if original_rate == 0.0 && (shifted_start - frozen_source).abs() <= 1e-6 {
                    Some(PhaseSpan {
                        segment_index,
                        slice_index,
                        start: current.timeline_start,
                        end: current.timeline_end,
                        original_start,
                        rate: phase_duration / (current.timeline_end - current.timeline_start),
                        move_start: current.timeline_start,
                        move_end: current.timeline_end,
                        source_rate: 0.0,
                    })
                } else if original_rate > 0.0
                    && frozen_source >= shifted_start
                    && frozen_source < shifted_end
                    && !segment.source_slices.iter().any(|other| {
                        matches!(&other.attachment, Some(OverlayAttachment::Clip {
                            clip_id: other_id, source_time: frozen_at, ..
                        }) if other_id == clip_id
                            && other.source_end == Some(*frozen_at)
                            && (*frozen_at + other.source_offset.unwrap_or(0.0) - frozen_source).abs() <= 1e-6)
                    })
                {
                    Some(PhaseSpan {
                        segment_index,
                        slice_index,
                        start: current.timeline_start,
                        end: current.timeline_end,
                        original_start: original_start
                            + (frozen_source - shifted_start) / original_rate,
                        rate: 0.0,
                        move_start: current.timeline_start,
                        move_end: current.timeline_end,
                        source_rate: 0.0,
                    })
                } else {
                    None
                }
            } else if original_rate > 0.0 {
                let current_source_end = current.recording_start
                    + (current.timeline_end - current.timeline_start) * current.timescale;
                let retained_start = shifted_start.max(current.recording_start);
                let retained_end = shifted_end.min(clip.end).min(current_source_end);
                (retained_start < retained_end).then(|| PhaseSpan {
                    segment_index,
                    slice_index,
                    start: current.timeline_start
                        + (retained_start - current.recording_start) / current.timescale,
                    end: current.timeline_start
                        + (retained_end - current.recording_start) / current.timescale,
                    original_start: original_start
                        + (retained_start - shifted_start) / original_rate,
                    rate: current.timescale / original_rate,
                    move_start: current.timeline_start,
                    move_end: current.timeline_end,
                    source_rate: current.timescale,
                })
            } else {
                None
            };
            let Some(span) = span else { continue };
            let duration = span.end - span.start;
            covered_phase += duration * span.rate;
            changed |= (span.start - segment.start - (span.original_start - phase_origin)).abs()
                > 1e-6
                || (duration * (1.0 - span.rate)).abs() > 1e-6;
            spans.push(span);
        }
        changed |= (covered_phase - phase_duration).abs() > 1e-6;
    }
    if !changed || (previous_end - (segment.end - segment.start)).abs() > 1e-6 {
        return None;
    }
    spans.sort_by(|a, b| a.start.total_cmp(&b.start));
    Some(ProjectedPhases {
        spans,
        original_map,
        has_missing_source,
    })
}

fn place_zoom_groups<'a>(
    zoom_segments: &'a [ZoomSegment],
    timeline: Option<&TimelineConfiguration>,
    time_map: &[TimeMapSegment],
) -> (Vec<&'a ZoomSegment>, Vec<PlacedZoomGroup<'a>>) {
    let mut ordered: Vec<_> = zoom_segments.iter().enumerate().collect();
    ordered.sort_by(|(_, a), (_, b)| a.start.total_cmp(&b.start).then(a.end.total_cmp(&b.end)));
    let mut stationary = Vec::new();
    let mut projected = Vec::new();
    for (index, segment) in ordered {
        let phase_origin = (STEP_MS + (segment.start * 1000.0).rem_euclid(STEP_MS)) / 1000.0;
        if let Some(phases) = timeline
            .and_then(|timeline| project_zoom_phases(segment, timeline, time_map, phase_origin))
        {
            projected.push((index, segment, phase_origin, phases));
        } else {
            stationary.push(segment);
        }
    }
    let mut claimed = Vec::new();
    let groups = projected
        .into_iter()
        .map(|(group_index, segment, phase_origin, original)| {
            let (available, has_conflict) =
                visible_phase_spans(&original.spans, &stationary, &claimed);
            let visible: Vec<_> = available
                .into_iter()
                .filter_map(|span| {
                    trim_visible_span(span, &segment.source_slices[span.slice_index], phase_origin)
                })
                .collect();
            let has_conflict = has_conflict && {
                let requested: f64 = original
                    .spans
                    .iter()
                    .filter_map(|span| {
                        trim_visible_span(
                            *span,
                            &segment.source_slices[span.slice_index],
                            phase_origin,
                        )
                    })
                    .map(|visible| visible.span.end - visible.span.start)
                    .sum();
                let shown: f64 = visible
                    .iter()
                    .map(|visible| visible.span.end - visible.span.start)
                    .sum();
                requested - shown > 1e-7
            };
            claimed.extend(visible.iter().map(|visible| visible.span));
            PlacedZoomGroup {
                group_index,
                segment,
                phase_origin,
                original,
                visible,
                has_conflict,
            }
        })
        .collect();
    (stationary, groups)
}

pub fn zoom_track_projection(timeline: &TimelineConfiguration) -> Vec<ZoomTrackProjection> {
    if !timeline
        .zoom_segments
        .iter()
        .any(|segment| !segment.source_slices.is_empty())
    {
        return Vec::new();
    }
    let time_map = build_time_map(Some(timeline));
    let (_, groups) = place_zoom_groups(&timeline.zoom_segments, Some(timeline), &time_map);
    groups
        .into_iter()
        .map(|group| ZoomTrackProjection {
            group_index: group.group_index as u32,
            spans: group
                .visible
                .into_iter()
                .map(|VisibleZoomSpan { span, available }| ZoomTrackSpan {
                    segment_index: span.segment_index as u32,
                    slice_index: span.slice_index as u32,
                    start: span.start,
                    end: span.end,
                    phase_start: span.original_start - group.phase_origin,
                    phase_end: span.original_time(span.end) - group.phase_origin,
                    available_start: available.start,
                    available_end: available.end,
                    move_start: span.move_start,
                    move_end: span.move_end,
                    source_rate: span.source_rate,
                })
                .collect(),
            has_conflict: group.has_conflict,
            has_missing_source: group.original.has_missing_source,
        })
        .collect()
}

/// Deterministic, lazily precomputed zoom transform timeline.
///
/// Construction is cheap (clusters only); integration happens on demand via
/// [`Self::ensure_precomputed_until`] which must be called from a mutable
/// phase (exactly where the old focus interpolator's precompute ran) before
/// [`Self::sample`] is used for the corresponding frame times.
pub struct ZoomTransformTimeline {
    samples: Vec<TimelineSample>,
    state: Option<PrecomputeState>,
    zoom_segments: Vec<ZoomSegment>,
    /// Parallel to `zoom_segments`: prebuilt clusters (RECORDING-time ms) for
    /// Auto segments, `None` for Manual ones.
    clusters: Vec<Option<ZoomClusters>>,
    time_map: Vec<TimeMapSegment>,
    phase_tracks: Vec<PhaseTrack>,
    recording_clip: Option<u32>,
    prefer_outgoing: bool,
    /// Total number of samples covering [0, duration] plus one lerp partner.
    total_samples: usize,
}

#[derive(Clone, Copy)]
struct RecordingClipSelection {
    recording_clip: Option<u32>,
    prefer_outgoing: bool,
}

impl ZoomTransformTimeline {
    pub fn new(
        zoom_segments: &[ZoomSegment],
        timeline: Option<&TimelineConfiguration>,
        cursor_events: &CursorEvents,
        spring: ScreenMovementSpring,
        duration_secs: f64,
        crop: Option<CursorCropMap>,
    ) -> Self {
        Self::new_for_recording_clip(
            zoom_segments,
            timeline,
            cursor_events,
            spring,
            duration_secs,
            CursorCropMaps {
                base: crop,
                styles: Vec::new(),
            },
            RecordingClipSelection {
                recording_clip: None,
                prefer_outgoing: false,
            },
        )
    }

    fn new_for_recording_clip(
        zoom_segments: &[ZoomSegment],
        timeline: Option<&TimelineConfiguration>,
        cursor_events: &CursorEvents,
        spring: ScreenMovementSpring,
        duration_secs: f64,
        crops: CursorCropMaps,
        selection: RecordingClipSelection,
    ) -> Self {
        let time_map = if zoom_segments.is_empty() {
            Vec::new()
        } else {
            build_time_map(timeline)
        };
        let (stationary, groups) = place_zoom_groups(zoom_segments, timeline, &time_map);
        let mut phase_tracks = Vec::new();
        for group in groups {
            if group.visible.is_empty() {
                continue;
            }
            let mut original_segment = group.segment.clone();
            original_segment.start = group.phase_origin;
            original_segment.end = group.phase_origin + (group.segment.end - group.segment.start);
            let original_duration = original_segment.end;
            let original_crops = crops.for_original_phases(&group.original.spans);
            let original = Self::from_render_plan(
                ZoomRenderPlan {
                    segments: vec![original_segment],
                    time_map: group.original.original_map,
                    phase_tracks: Vec::new(),
                },
                cursor_events,
                spring,
                original_duration,
                &original_crops,
                selection,
            );
            phase_tracks.push(PhaseTrack {
                spans: group
                    .visible
                    .into_iter()
                    .map(|visible| visible.span)
                    .collect(),
                original,
            });
        }
        Self::from_render_plan(
            ZoomRenderPlan {
                segments: stationary.into_iter().cloned().collect(),
                time_map,
                phase_tracks,
            },
            cursor_events,
            spring,
            duration_secs,
            &crops,
            selection,
        )
    }

    fn from_render_plan(
        plan: ZoomRenderPlan,
        cursor_events: &CursorEvents,
        spring: ScreenMovementSpring,
        duration_secs: f64,
        crops: &CursorCropMaps,
        selection: RecordingClipSelection,
    ) -> Self {
        let RecordingClipSelection {
            recording_clip,
            prefer_outgoing,
        } = selection;
        let ZoomRenderPlan {
            segments: zoom_segments,
            time_map,
            phase_tracks,
        } = plan;
        let clusters = zoom_segments
            .iter()
            .map(|segment| match segment.mode {
                ZoomMode::Auto => {
                    let recording_start = map_timeline_to_recording_secs(
                        &time_map,
                        segment.start,
                        recording_clip,
                        prefer_outgoing,
                    );
                    let recording_end = map_timeline_to_recording_secs(
                        &time_map,
                        segment.end,
                        recording_clip,
                        prefer_outgoing,
                    )
                    .max(recording_start);
                    Some(ZoomClusters::new(
                        cursor_events,
                        recording_start,
                        recording_end,
                        segment,
                        crops,
                    ))
                }
                ZoomMode::Manual { .. } => None,
            })
            .collect();

        let duration_secs = if duration_secs.is_finite() {
            duration_secs.max(0.0)
        } else {
            0.0
        };
        // One sample per step across the duration, plus one trailing sample so
        // a lookup right at the end always has a lerp partner.
        let total_samples = (duration_secs * 1000.0 / STEP_MS).ceil() as usize + 2;
        if zoom_segments.is_empty() && phase_tracks.is_empty() {
            return Self {
                samples: Vec::new(),
                state: None,
                zoom_segments,
                clusters,
                time_map,
                phase_tracks,
                recording_clip,
                prefer_outgoing,
                total_samples: 1,
            };
        }

        let spring_config = SpringMassDamperSimulationConfig {
            tension: spring.stiffness,
            mass: spring.mass,
            friction: spring.damping,
        };

        let mut timeline = Self {
            samples: Vec::new(),
            state: None,
            zoom_segments,
            clusters,
            time_map,
            phase_tracks,
            recording_clip,
            prefer_outgoing,
            total_samples,
        };

        // Seed the simulations at rest on the t=0 target so the very first
        // frame is already correct and `samples` is never empty.
        timeline.prepare_phase_samples(0.0);
        let initial = timeline.targets_at(0.0, XY::new(0.5, 0.5));
        let initial_sample = timeline.phase_sample_at(0.0).map(|(sample, _)| sample);
        let initial_amount = initial_sample.map_or(initial.amount, |sample| sample.amount);
        let initial_center = initial_sample.map_or(initial.center, |sample| sample.center);
        let initial_activity = initial_sample.map_or(initial.activity, |sample| sample.activity);
        let mut center_sim = SpringMassDamperSimulation::new(spring_config);
        center_sim.set_position(initial_center);
        center_sim.set_velocity(XY::new(0.0, 0.0));
        center_sim.set_target_position(initial.center);

        let mut aux_sim = SpringMassDamperSimulation::new(spring_config);
        aux_sim.set_position(XY::new(initial_amount, initial_activity));
        aux_sim.set_velocity(XY::new(0.0, 0.0));
        aux_sim.set_target_position(XY::new(initial.amount, initial.activity));

        timeline.samples.push(TimelineSample {
            amount: initial_amount.max(1.0),
            center: XY::new(
                initial_center.x.clamp(0.0, 1.0),
                initial_center.y.clamp(0.0, 1.0),
            ),
            activity: initial_activity.clamp(0.0, 1.0),
            snapped: false,
        });
        timeline.state = Some(PrecomputeState {
            center_sim,
            aux_sim,
            held_center_target: initial_center,
            last_active_segment: initial.active_segment,
            active_curve: None,
        });
        timeline
    }

    /// Convenience constructor pulling zoom segments, edit mapping, spring
    /// config and crop mapping out of a [`ProjectConfiguration`].
    /// `screen_size` is the raw recorded display size in px
    /// (`RenderOptions::screen_size`), needed to normalize the project's
    /// pixel-space crop into cursor UV space.
    pub fn from_project(
        project: &ProjectConfiguration,
        cursor_events: &CursorEvents,
        duration_secs: f64,
        screen_size: XY<u32>,
    ) -> Self {
        Self::from_project_for_recording_clip(
            project,
            cursor_events,
            duration_secs,
            screen_size,
            None,
            false,
        )
    }

    pub fn from_project_for_clip(
        project: &ProjectConfiguration,
        cursor_events: &CursorEvents,
        duration_secs: f64,
        screen_size: XY<u32>,
        recording_clip: u32,
    ) -> Self {
        Self::from_project_for_recording_clip(
            project,
            cursor_events,
            duration_secs,
            screen_size,
            Some(recording_clip),
            false,
        )
    }

    pub fn from_project_for_outgoing_clip(
        project: &ProjectConfiguration,
        cursor_events: &CursorEvents,
        duration_secs: f64,
        screen_size: XY<u32>,
        recording_clip: u32,
    ) -> Self {
        Self::from_project_for_recording_clip(
            project,
            cursor_events,
            duration_secs,
            screen_size,
            Some(recording_clip),
            true,
        )
    }

    fn from_project_for_recording_clip(
        project: &ProjectConfiguration,
        cursor_events: &CursorEvents,
        duration_secs: f64,
        screen_size: XY<u32>,
        recording_clip: Option<u32>,
        prefer_outgoing: bool,
    ) -> Self {
        Self::new_for_recording_clip(
            project
                .timeline
                .as_ref()
                .map(|t| t.zoom_segments.as_slice())
                .unwrap_or(&[]),
            project.timeline.as_ref(),
            cursor_events,
            project.screen_movement_spring,
            duration_secs,
            CursorCropMaps::from_project(project, screen_size),
            RecordingClipSelection {
                recording_clip,
                prefer_outgoing,
            },
        )
    }

    /// Extends the precomputed cache to cover `timeline_secs`. Amortized and
    /// cheap (125 trivial steps per second of content); a no-op once the
    /// requested range — or the whole duration — is covered.
    pub fn ensure_precomputed_until(&mut self, timeline_secs: f32) {
        if self.state.is_none() {
            return;
        }
        let need_ms = (f64::from(timeline_secs).max(0.0)) * 1000.0;
        // +2: floor index plus its lerp partner.
        let need_samples = ((need_ms / STEP_MS).ceil() as usize + 2).min(self.total_samples);
        self.prepare_phase_samples((need_samples.saturating_sub(1)) as f64 * STEP_MS / 1000.0);
        while self.samples.len() < need_samples && self.state.is_some() {
            self.advance_one_step();
        }
    }

    /// Precomputes the full duration.
    pub fn precompute(&mut self) {
        for track in &mut self.phase_tracks {
            track.original.precompute();
        }
        while self.state.is_some() {
            self.advance_one_step();
        }
    }

    /// Samples the transform at a TIMELINE timestamp: binary index + lerp over
    /// the precomputed steps. No allocation, no locks, no simulation work —
    /// safe for the render hot path. Times outside the precomputed range clamp
    /// to the nearest cached sample.
    pub fn sample(&self, timeline_secs: f32) -> InterpolatedZoom {
        let time = f64::from(timeline_secs);
        let Some(sample) = self
            .phase_sample_at(time)
            .map(|(sample, _)| sample)
            .or_else(|| self.sample_state(time))
        else {
            return InterpolatedZoom {
                t: 0.0,
                bounds: SegmentBounds::default(),
            };
        };

        InterpolatedZoom {
            t: f64::from(sample.activity).clamp(0.0, 1.0),
            bounds: SegmentBounds::from_amount_center(
                f64::from(sample.amount),
                XY::new(f64::from(sample.center.x), f64::from(sample.center.y)),
            ),
        }
    }

    fn sample_state(&self, timeline_secs: f64) -> Option<TimelineSample> {
        let last = self.samples.len().checked_sub(1)?;
        let pos = timeline_secs.max(0.0) * 1000.0 / STEP_MS;
        let idx = (pos as usize).min(last);
        let next = (idx + 1).min(last);
        let frac = (pos - idx as f64).clamp(0.0, 1.0) as f32;

        let a = self.samples[idx];
        let b = self.samples[next];

        Some(TimelineSample {
            amount: a.amount + (b.amount - a.amount) * frac,
            center: XY::new(
                a.center.x + (b.center.x - a.center.x) * frac,
                a.center.y + (b.center.y - a.center.y) * frac,
            ),
            activity: a.activity + (b.activity - a.activity) * frac,
            snapped: a.snapped || b.snapped,
        })
    }

    fn prepare_phase_samples(&mut self, until: f64) {
        for track in &mut self.phase_tracks {
            let phase = track
                .spans
                .iter()
                .filter(|span| span.start <= until)
                .map(|span| span.original_time(until.min(span.end)))
                .max_by(f64::total_cmp);
            if let Some(phase) = phase {
                track.original.ensure_precomputed_until(phase as f32);
            }
        }
    }

    fn phase_sample_at(&self, time: f64) -> Option<(TimelineSample, TimelineSample)> {
        if self.phase_tracks.is_empty() {
            return None;
        }
        let owner = active_time_map_segment(
            &self.time_map,
            time,
            self.recording_clip,
            self.prefer_outgoing,
        )?;
        let step = STEP_MS / 1000.0;
        for track in &self.phase_tracks {
            if let Some(span) = track.spans.iter().find(|span| {
                span.segment_index == owner.segment_index && time >= span.start && time < span.end
            }) {
                let phase = span.original_time(time);
                let mut sample = track.original.sample_state(phase)?;
                let previous = track.original.sample_state(phase - step * span.rate)?;
                let previous_output = time - step;
                if previous_output < span.start {
                    let expected_phase = phase - step * span.rate;
                    sample.snapped |= !track.spans.iter().any(|earlier| {
                        earlier.segment_index == span.segment_index
                            && previous_output >= earlier.start
                            && previous_output < earlier.end
                            && (earlier.original_time(previous_output) - expected_phase).abs()
                                <= 1e-7
                    });
                }
                return Some((sample, previous));
            }
        }
        None
    }

    /// Whether any precomputed step in `[from_secs, to_secs]` was an instant
    /// snap (no spring). Motion-effect consumers can use this to suppress
    /// velocity-derived effects across intentional discontinuities.
    pub fn snapped_within(&self, from_secs: f32, to_secs: f32) -> bool {
        if self.samples.is_empty() {
            return false;
        }
        let last = self.samples.len() - 1;
        let lo_ms = f64::from(from_secs.min(to_secs)).max(0.0) * 1000.0;
        let hi_ms = f64::from(from_secs.max(to_secs)).max(0.0) * 1000.0;
        let lo = ((lo_ms / STEP_MS) as usize).min(last);
        let hi = ((hi_ms / STEP_MS).ceil() as usize).min(last);
        self.samples[lo..=hi].iter().any(|s| s.snapped)
    }

    fn advance_one_step(&mut self) {
        let Some(state) = self.state.as_ref() else {
            return;
        };
        let held_center = state.held_center_target;

        let step_index = self.samples.len();
        let step_secs = step_index as f64 * STEP_MS / 1000.0;
        if let Some((sample, previous)) = self.phase_sample_at(step_secs)
            && let Some(state) = &mut self.state
        {
            state.held_center_target = sample.center;
            state.center_sim.set_position(sample.center);
            state.center_sim.set_velocity(XY::new(
                (sample.center.x - previous.center.x) / STEP_MS as f32,
                (sample.center.y - previous.center.y) / STEP_MS as f32,
            ));
            state
                .aux_sim
                .set_position(XY::new(sample.amount, sample.activity));
            state.aux_sim.set_velocity(XY::new(
                (sample.amount - previous.amount) / STEP_MS as f32,
                (sample.activity - previous.activity) / STEP_MS as f32,
            ));
            self.samples.push(sample);
            if self.samples.len() >= self.total_samples {
                self.state = None;
            }
            return;
        }
        let targets = self.targets_at(step_secs, held_center);

        let Some(state) = self.state.as_mut() else {
            return;
        };

        if targets.segment_active {
            state.held_center_target = targets.center;
        }

        let prev_segment = state.last_active_segment;
        if targets.active_segment != prev_segment {
            let governing_easing = match (targets.active_segment, prev_segment) {
                (Some(idx), _) => self.zoom_segments[idx].easing,
                (None, Some(prev_idx)) => self.zoom_segments[prev_idx].easing,
                (None, None) => ZoomEasing::Default,
            };
            let governing_duration = match (targets.active_segment, prev_segment) {
                (Some(idx), _) => {
                    let seg = &self.zoom_segments[idx];
                    ((seg.end - seg.start) * 0.45).clamp(0.15, DEFAULT_CURVE_DURATION_SECS)
                }
                (None, Some(prev_idx)) => {
                    let seg = &self.zoom_segments[prev_idx];
                    ((seg.end - seg.start) * 0.45).clamp(0.15, DEFAULT_CURVE_DURATION_SECS)
                }
                (None, None) => DEFAULT_CURVE_DURATION_SECS,
            };

            state.last_active_segment = targets.active_segment;
            if matches!(governing_easing, ZoomEasing::Default | ZoomEasing::None) || targets.snap {
                state.active_curve = None;
            } else {
                let from_amount = state.aux_sim.position.x.max(1.0);
                // Pre-aim center when launching from unzoomed state so the curve
                // zooms straight toward the focus without stale-center pan blur.
                let from_center = if from_amount <= CENTER_PREAIM_MAX_AMOUNT {
                    targets.center
                } else {
                    state.center_sim.position
                };
                state.active_curve = Some(CurveTransition {
                    easing: governing_easing,
                    start_time: step_secs - STEP_MS / 1000.0,
                    duration: governing_duration,
                    from_amount,
                    from_center,
                    from_activity: state.aux_sim.position.y.clamp(0.0, 1.0),
                });
            }
        }

        state.center_sim.set_target_position(targets.center);
        state
            .aux_sim
            .set_target_position(XY::new(targets.amount, targets.activity));

        let should_snap = targets.snap
            || targets.easing == ZoomEasing::None
            || (targets.active_segment.is_none()
                && prev_segment
                    .is_some_and(|idx| self.zoom_segments[idx].easing == ZoomEasing::None));

        if should_snap {
            // Instant animation: park the springs on the target with zero
            // velocity so no motion (or motion-derived effect) leaks through.
            state.active_curve = None;
            state.center_sim.set_position(targets.center);
            state.center_sim.set_velocity(XY::new(0.0, 0.0));
            state
                .aux_sim
                .set_position(XY::new(targets.amount, targets.activity));
            state.aux_sim.set_velocity(XY::new(0.0, 0.0));
        } else if let Some(curve) = state.active_curve {
            let u = ((step_secs - curve.start_time) / curve.duration).clamp(0.0, 1.0);
            let p = eval_zoom_easing(curve.easing, u) as f32;
            let prev_amount = state.aux_sim.position.x;
            let prev_activity = state.aux_sim.position.y;
            let prev_center = state.center_sim.position;

            let next_amount =
                (curve.from_amount + (targets.amount - curve.from_amount) * p).max(1.0);
            let next_center = XY::new(
                (curve.from_center.x + (targets.center.x - curve.from_center.x) * p)
                    .clamp(0.0, 1.0),
                (curve.from_center.y + (targets.center.y - curve.from_center.y) * p)
                    .clamp(0.0, 1.0),
            );
            let next_activity = (curve.from_activity
                + (targets.activity - curve.from_activity) * p)
                .clamp(0.0, 1.0);

            let dt_ms = STEP_MS as f32;
            state.center_sim.set_position(next_center);
            state.center_sim.set_velocity(XY::new(
                (next_center.x - prev_center.x) / dt_ms,
                (next_center.y - prev_center.y) / dt_ms,
            ));
            state
                .aux_sim
                .set_position(XY::new(next_amount, next_activity));
            state.aux_sim.set_velocity(XY::new(
                (next_amount - prev_amount) / dt_ms,
                (next_activity - prev_activity) / dt_ms,
            ));

            if u >= 1.0 {
                state.active_curve = None;
            }
        } else {
            // While the amount spring sits at identity the viewport shows the
            // whole frame no matter where the center is — the center channel
            // is unobservable, so track its target instantly (free pre-aim).
            // An incoming zoom then launches already aimed at its focus and
            // scales straight toward it, instead of zooming about the stale
            // center and dragging over at high magnification (a huge late pan
            // that also detonated the motion blur). The epsilon bounds any
            // theoretical pop to sub-pixel: (amount - 1) * |center jump| of
            // the card, i.e. < 0.05% of the card size.
            if state.aux_sim.position.x <= CENTER_PREAIM_MAX_AMOUNT {
                state.center_sim.set_position(targets.center);
                state.center_sim.set_velocity(XY::new(0.0, 0.0));
            }
            state.center_sim.run(STEP_MS as f32);
            state.aux_sim.run(STEP_MS as f32);
        }

        // Geometric safety: a sprung amount below 1 would show out-of-bounds
        // background ("bounce-out"), so clamp and kill velocity on that axis
        // only. Centers are clamped per-sample instead (the spring target is
        // always in-band, so overshoot is transient and tiny).
        if state.aux_sim.position.x < 1.0 {
            state.aux_sim.position.x = 1.0;
            state.aux_sim.velocity.x = 0.0;
        }

        self.samples.push(TimelineSample {
            amount: state.aux_sim.position.x,
            center: XY::new(
                state.center_sim.position.x.clamp(0.0, 1.0),
                state.center_sim.position.y.clamp(0.0, 1.0),
            ),
            activity: state.aux_sim.position.y.clamp(0.0, 1.0),
            snapped: should_snap,
        });

        if self.samples.len() >= self.total_samples {
            self.state = None;
        }
    }

    fn targets_at(&self, timeline_secs: f64, held_center: XY<f32>) -> StepTargets {
        // Same active predicate `SegmentsCursor` used: (start, end].
        let active = self
            .zoom_segments
            .iter()
            .position(|s| timeline_secs > s.start && timeline_secs <= s.end);

        let snap = self.zoom_segments.iter().any(|s| {
            (s.instant_animation || s.easing == ZoomEasing::None)
                && timeline_secs >= s.start - INSTANT_SNAP_WINDOW_SECS
                && timeline_secs <= s.end + INSTANT_SNAP_WINDOW_SECS
        });

        match active {
            Some(index) => {
                let segment = &self.zoom_segments[index];
                let amount = if segment.amount.is_finite() {
                    segment.amount.max(1.0)
                } else {
                    1.0
                };
                let center = match segment.mode {
                    ZoomMode::Manual { x, y } => {
                        (f64::from(x).clamp(0.0, 1.0), f64::from(y).clamp(0.0, 1.0))
                    }
                    ZoomMode::Auto => {
                        let recording_ms = map_timeline_to_recording_secs(
                            &self.time_map,
                            timeline_secs,
                            self.recording_clip,
                            self.prefer_outgoing,
                        ) * 1000.0;
                        let focus = self.clusters[index]
                            .as_ref()
                            .and_then(|clusters| clusters.center_at(timeline_secs, recording_ms))
                            .unwrap_or(FALLBACK_FOCUS);
                        SegmentBounds::calculate_follow_center(
                            (focus.0.clamp(0.0, 1.0), focus.1.clamp(0.0, 1.0)),
                            segment.edge_snap_ratio,
                        )
                    }
                };

                StepTargets {
                    amount: amount as f32,
                    center: XY::new(center.0 as f32, center.1 as f32),
                    activity: 1.0,
                    segment_active: true,
                    active_segment: Some(index),
                    easing: segment.easing,
                    snap,
                }
            }
            None => StepTargets {
                amount: 1.0,
                // Hold the last active framing while zooming out so the
                // outgoing shot stays anchored (irrelevant once amount = 1).
                center: held_center,
                activity: 0.0,
                segment_active: false,
                active_segment: None,
                easing: ZoomEasing::Default,
                snap,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use cap_project::{
        BackgroundConfiguration, ClipTransition, ClipTransitionType, CursorClickEvent,
        CursorMoveEvent, GlideDirection, StyleOverrides, StyleSegment, TimelineSegment, ZoomMode,
    };

    use super::*;

    fn manual_segment(start: f64, end: f64, amount: f64, x: f64, y: f64) -> ZoomSegment {
        ZoomSegment {
            attachment: None,
            source_slices: Vec::new(),
            start,
            end,
            amount,
            mode: ZoomMode::Manual {
                x: x as f32,
                y: y as f32,
            },
            glide_direction: GlideDirection::default(),
            glide_speed: 0.5,
            instant_animation: false,
            edge_snap_ratio: 0.25,
            easing: ZoomEasing::Default,
        }
    }

    fn auto_segment(start: f64, end: f64, amount: f64) -> ZoomSegment {
        ZoomSegment {
            mode: ZoomMode::Auto,
            ..manual_segment(start, end, amount, 0.5, 0.5)
        }
    }

    fn move_event(time_ms: f64, x: f64, y: f64) -> CursorMoveEvent {
        CursorMoveEvent {
            active_modifiers: vec![],
            cursor_id: "default".to_string(),
            time_ms,
            x,
            y,
        }
    }

    fn click_event(time_ms: f64) -> CursorClickEvent {
        CursorClickEvent {
            active_modifiers: vec![],
            cursor_num: 0,
            cursor_id: "default".to_string(),
            time_ms,
            down: true,
        }
    }

    fn timeline_for(
        segments: &[ZoomSegment],
        cursor: &CursorEvents,
        duration: f64,
    ) -> ZoomTransformTimeline {
        ZoomTransformTimeline::new(
            segments,
            None,
            cursor,
            ScreenMovementSpring::default(),
            duration,
            None,
        )
    }

    fn project_with_sliced_zoom(right_source_start: f64) -> ProjectConfiguration {
        serde_json::from_value(serde_json::json!({
            "timeline": {
                "segments": [
                    {"id":"left","recordingSegment":0,"start":0,"end":4,"timescale":1},
                    {"id":"right","recordingSegment":0,"start":right_source_start,"end":right_source_start + 4.0,"timescale":1}
                ],
                "zoomSegments": [{
                    "start":3.0,"end":5.0,"amount":2.0,"mode":"auto",
                    "sourceSlices":[
                        {"phaseStart":0.0,"phaseEnd":1.0,"sourceEnd":4.0,
                         "attachment":{"kind":"clip","id":"a","clipId":"left","sourceTime":3.0}},
                        {"phaseStart":1.0,"phaseEnd":2.0,"sourceEnd":right_source_start + 1.0,
                         "attachment":{"kind":"clip","id":"b","clipId":"right","sourceTime":right_source_start}}
                    ]
                }]
            }
        }))
        .unwrap()
    }

    #[test]
    fn relocated_zoom_slice_samples_its_original_phase_after_trim_and_speed_change() {
        let mut project = project_with_sliced_zoom(4.0);
        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(4200.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut reference = ZoomTransformTimeline::from_project(&project, &cursor, 9.0, size);
        assert!(reference.phase_tracks.is_empty());
        reference.precompute();

        let timeline = project.timeline.as_mut().unwrap();
        timeline.segments[1].start = 4.25;
        timeline.segments[1].timescale = 2.0;
        timeline
            .main_track_gaps
            .before_clip
            .insert("right".into(), 2.0);
        let mut edited = ZoomTransformTimeline::from_project(&project, &cursor, 9.0, size);
        assert_eq!(edited.phase_tracks.len(), 1);
        edited.ensure_precomputed_until(6.3);
        for (output, original) in [(3.25, 3.25), (6.0, 4.25), (6.1, 4.45), (6.3, 4.85)] {
            let projected = edited.sample(output);
            let expected = reference.sample(original);
            assert!(
                (projected.t - expected.t).abs() < 1e-5,
                "{output} -> {original}: {projected:?} != {expected:?}"
            );
            assert!((projected.bounds.top_left.x - expected.bounds.top_left.x).abs() < 1e-5);
            assert!(
                (projected.bounds.bottom_right.y - expected.bounds.bottom_right.y).abs() < 1e-5
            );
        }
        assert!(edited.sample(5.75).t < 0.01);
    }

    #[test]
    fn transition_samples_the_distinct_zoom_phases_of_two_instances_of_one_recording() {
        let mut project = project_with_sliced_zoom(6.0);
        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(6000.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut reference =
            ZoomTransformTimeline::from_project_for_clip(&project, &cursor, 8.0, size, 0);
        reference.precompute();
        let before_cut = reference.sample(3.75);
        let after_cut = reference.sample(4.25);
        assert!((before_cut.bounds.top_left.x - after_cut.bounds.top_left.x).abs() > 0.1);

        project.timeline.as_mut().unwrap().transitions = vec![ClipTransition {
            segment_index: 1,
            kind: ClipTransitionType::CrossFade,
            duration: 0.5,
        }];
        let mut outgoing =
            ZoomTransformTimeline::from_project_for_outgoing_clip(&project, &cursor, 7.5, size, 0);
        let mut incoming =
            ZoomTransformTimeline::from_project_for_clip(&project, &cursor, 7.5, size, 0);
        for (timeline, expected) in [(&mut outgoing, before_cut), (&mut incoming, after_cut)] {
            assert_eq!(timeline.phase_tracks.len(), 1);
            timeline.ensure_precomputed_until(3.75);
            let actual = timeline.sample(3.75);
            assert!((actual.t - expected.t).abs() < 1e-5);
            assert!((actual.bounds.top_left.x - expected.bounds.top_left.x).abs() < 1e-5);
            assert!((actual.bounds.bottom_right.y - expected.bounds.bottom_right.y).abs() < 1e-5);
        }
    }

    #[test]
    fn an_inserted_hold_freezes_phase_without_consuming_the_original_gap() {
        let mut project = project_with_sliced_zoom(4.0);
        let timeline = project.timeline.as_mut().unwrap();
        timeline
            .main_track_gaps
            .before_clip
            .insert("right".into(), 0.5);
        let zoom = &mut timeline.zoom_segments[0];
        zoom.end = 5.5;
        zoom.source_slices[1].phase_start += 0.5;
        zoom.source_slices[1].phase_end += 0.5;
        zoom.source_slices.insert(
            1,
            serde_json::from_value(serde_json::json!({
                "phaseStart": 1.0, "phaseEnd": 1.5
            }))
            .unwrap(),
        );

        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(4200.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut reference = ZoomTransformTimeline::from_project(&project, &cursor, 9.0, size);
        assert!(reference.phase_tracks.is_empty());
        reference.precompute();

        let timeline = project.timeline.as_mut().unwrap();
        timeline
            .main_track_gaps
            .before_clip
            .insert("right".into(), 2.0);
        timeline.text_segments = serde_json::from_value(serde_json::json!([
            {"start":6.25,"end":7.25,"layout":"fullscreen","content":"Hold"}
        ]))
        .unwrap();
        let mut edited = ZoomTransformTimeline::from_project(&project, &cursor, 12.0, size);
        assert_eq!(edited.phase_tracks.len(), 1);
        edited.ensure_precomputed_until(7.5);
        for (output, original) in [(6.1, 4.6), (6.25, 4.75), (7.0, 4.75), (7.5, 5.0)] {
            let actual = edited.sample(output);
            let expected = reference.sample(original);
            assert!((actual.t - expected.t).abs() < 1e-5);
            assert!((actual.bounds.top_left.x - expected.bounds.top_left.x).abs() < 1e-5);
            assert!((actual.bounds.bottom_right.y - expected.bounds.bottom_right.y).abs() < 1e-5);
        }
    }

    #[test]
    fn an_original_hold_reuses_its_saved_phase_when_retimed() {
        let mut project = project_with_sliced_zoom(4.0);
        let timeline = project.timeline.as_mut().unwrap();
        timeline.text_segments = serde_json::from_value(serde_json::json!([
            {"start":4.25,"end":4.75,"layout":"fullscreen","content":"Hold"}
        ]))
        .unwrap();
        let zoom = &mut timeline.zoom_segments[0];
        zoom.end = 5.5;
        zoom.source_slices[1].phase_end = 1.25;
        zoom.source_slices[1].source_end = Some(4.25);
        zoom.source_slices.extend(
            serde_json::from_value::<Vec<_>>(serde_json::json!([
                {"phaseStart":1.25,"phaseEnd":1.75,"sourceEnd":4.25,
                 "attachment":{"kind":"clip","id":"hold","clipId":"right","sourceTime":4.25}},
                {"phaseStart":1.75,"phaseEnd":2.5,"sourceEnd":5.0,
                 "attachment":{"kind":"clip","id":"after","clipId":"right","sourceTime":4.25}}
            ]))
            .unwrap(),
        );

        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(4200.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut reference = ZoomTransformTimeline::from_project(&project, &cursor, 9.0, size);
        assert!(reference.phase_tracks.is_empty());
        reference.precompute();

        project.timeline.as_mut().unwrap().text_segments[0].end = 5.25;
        let mut edited = ZoomTransformTimeline::from_project(&project, &cursor, 10.0, size);
        assert_eq!(edited.phase_tracks.len(), 1);
        edited.ensure_precomputed_until(5.5);
        for (output, original) in [(4.25, 4.25), (4.75, 4.5), (5.25, 4.75), (5.5, 5.0)] {
            let actual = edited.sample(output);
            let expected = reference.sample(original);
            assert!((actual.t - expected.t).abs() < 1e-5);
            assert!((actual.bounds.top_left.x - expected.bounds.top_left.x).abs() < 1e-5);
        }
    }

    #[test]
    fn a_hold_in_a_transition_preserves_the_clock_on_both_layers() {
        let mut project = project_with_sliced_zoom(6.0);
        let timeline = project.timeline.as_mut().unwrap();
        timeline.transitions = vec![ClipTransition {
            segment_index: 1,
            kind: ClipTransitionType::CrossFade,
            duration: 0.5,
        }];
        timeline.text_segments = serde_json::from_value(serde_json::json!([
            {"start":3.75,"end":4.25,"layout":"fullscreen","content":"Hold"}
        ]))
        .unwrap();
        let map = build_time_map(Some(timeline));
        assert_eq!(
            map_timeline_to_recording_secs(&map, 4.0, Some(0), true),
            3.75
        );
        assert_eq!(
            map_timeline_to_recording_secs(&map, 4.0, Some(0), false),
            6.25
        );
        assert_eq!(
            map_timeline_to_recording_secs(&map, 4.375, Some(0), true),
            3.875
        );
        assert_eq!(
            map_timeline_to_recording_secs(&map, 4.375, Some(0), false),
            6.375
        );
    }

    #[test]
    fn deleted_zoom_sources_preserve_the_remaining_phase_without_zooming_another_clip() {
        let mut project = project_with_sliced_zoom(6.0);
        let timeline = project.timeline.as_mut().unwrap();
        let mut unrelated = timeline.segments[0].clone();
        unrelated.id = Some("repeated".into());
        timeline.segments.push(unrelated);
        for slice in &mut timeline.zoom_segments[0].source_slices {
            slice.recording_segment = Some(0);
        }
        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(6000.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut reference = ZoomTransformTimeline::from_project(&project, &cursor, 12.0, size);
        reference.precompute();
        let expected = reference.sample(4.125);

        project.timeline.as_mut().unwrap().segments.remove(0);
        let mut edited = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        edited.ensure_precomputed_until(4.25);
        let actual = edited.sample(0.125);
        assert!((actual.t - expected.t).abs() < 1e-5);
        assert!((actual.bounds.top_left.x - expected.bounds.top_left.x).abs() < 1e-5);
        assert!(edited.sample(4.25).t < 0.01);

        project.timeline.as_mut().unwrap().segments.remove(0);
        let mut removed = ZoomTransformTimeline::from_project(&project, &cursor, 4.0, size);
        removed.ensure_precomputed_until(3.75);
        assert_eq!(removed.sample(3.75).t, 0.0);
        assert_eq!(removed.sample(3.75).bounds, SegmentBounds::default());
    }

    fn project_with_crop_styles(
        zoom_segments: Vec<ZoomSegment>,
        style_segments: Vec<StyleSegment>,
    ) -> ProjectConfiguration {
        ProjectConfiguration {
            timeline: Some(TimelineConfiguration {
                main_track_gaps: Default::default(),
                segments: Vec::new(),
                transitions: Vec::new(),
                zoom_segments,
                scene_segments: Vec::new(),
                style_segments,
                image_segments: Vec::new(),
                mask_segments: Vec::new(),
                text_segments: Vec::new(),
                caption_segments: Vec::new(),
                keyboard_segments: Vec::new(),
                audio_segments: Vec::new(),
                shape_segments: Vec::new(),
                camera3d_segments: Vec::new(),
            }),
            ..Default::default()
        }
    }

    fn crop_style(start: f64, end: f64, track: u32, crop: Option<Crop>) -> StyleSegment {
        StyleSegment {
            start,
            end,
            track,
            overrides: StyleOverrides {
                background: Some(BackgroundConfiguration {
                    crop,
                    ..Default::default()
                }),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    fn assert_samples_identical(left: &ZoomTransformTimeline, right: &ZoomTransformTimeline) {
        assert_eq!(left.samples.len(), right.samples.len());
        for (index, (left, right)) in left.samples.iter().zip(&right.samples).enumerate() {
            assert_eq!(
                [left.amount, left.center.x, left.center.y, left.activity].map(f32::to_bits),
                [right.amount, right.center.x, right.center.y, right.activity].map(f32::to_bits),
                "sample {index}"
            );
            assert_eq!(left.snapped, right.snapped, "sample {index}");
        }
    }

    fn follow_center(focus: (f64, f64)) -> XY<f32> {
        let (x, y) = SegmentBounds::calculate_follow_center(focus, 0.25);
        XY::new(x as f32, y as f32)
    }

    #[test]
    fn relocated_zoom_uses_the_crop_styles_at_its_new_output_time() {
        let mut project = project_with_sliced_zoom(4.0);
        let bottom = Crop {
            position: XY::new(0, 500),
            size: XY::new(1000, 500),
        };
        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.5, 0.75), move_event(4200.0, 0.5, 0.75)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        project.timeline.as_mut().unwrap().style_segments = vec![
            crop_style(4.25, 4.75, 0, Some(bottom.clone())),
            crop_style(4.5, 4.625, 1, None),
        ];
        let mut reference = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        reference.precompute();
        assert!(
            (reference.sample(4.125).bounds.top_left.y
                - reference.sample(4.4375).bounds.top_left.y)
                .abs()
                > 0.1
        );

        let timeline = project.timeline.as_mut().unwrap();
        timeline.segments[1].timescale = 2.0;
        timeline
            .main_track_gaps
            .before_clip
            .insert("right".into(), 2.0);
        timeline.style_segments = vec![
            crop_style(6.125, 6.375, 0, Some(bottom)),
            crop_style(6.25, 6.3125, 1, None),
            crop_style(
                4.0,
                5.0,
                9,
                Some(Crop {
                    position: XY::new(0, 0),
                    size: XY::new(500, 1000),
                }),
            ),
        ];
        let mut edited = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        assert_eq!(edited.phase_tracks.len(), 1);
        edited.ensure_precomputed_until(6.5);
        for original in [4.125, 4.4375, 4.5625, 4.6875, 4.875] {
            let output = 6.0 + (original - 4.0) * 0.5;
            let actual = edited.sample(output);
            let expected = reference.sample(original);
            assert!(
                (actual.t - expected.t).abs() < 1e-5,
                "{output} -> {original}"
            );
            assert!(
                (actual.bounds.top_left.y - expected.bounds.top_left.y).abs() < 1e-5,
                "{output} -> {original}"
            );
            assert!(
                (actual.bounds.bottom_right.x - expected.bounds.bottom_right.x).abs() < 1e-5,
                "{output} -> {original}"
            );
        }
    }

    #[test]
    fn a_placed_zoom_only_overrides_the_overlapping_portion_of_a_relocated_slice() {
        let mut project = project_with_sliced_zoom(4.0);
        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(4200.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut reference = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        reference.precompute();

        let timeline = project.timeline.as_mut().unwrap();
        timeline
            .main_track_gaps
            .before_clip
            .insert("right".into(), 2.0);
        let mut placed = manual_segment(6.25, 6.5, 3.0, 0.5, 0.5);
        placed.instant_animation = true;
        timeline.zoom_segments.push(placed);
        let projected = zoom_track_projection(timeline);
        assert_eq!(projected.len(), 1);
        assert_eq!(projected[0].group_index, 0);
        assert!(projected[0].has_conflict);
        assert_eq!(
            projected[0]
                .spans
                .iter()
                .map(|span| (span.segment_index, span.start, span.end))
                .collect::<Vec<_>>(),
            [
                (0, 3.0, 4.0),
                (1, 6.0, 6.25_f64.next_up()),
                (1, 6.5_f64.next_up(), 7.0)
            ]
        );
        let mut edited = ZoomTransformTimeline::from_project(&project, &cursor, 10.0, size);
        edited.ensure_precomputed_until(7.0);
        assert!(edited.phase_sample_at(6.25).is_some());
        assert!(edited.phase_sample_at(6.5).is_none());
        assert_eq!(
            edited.sample(6.375).bounds,
            SegmentBounds::from_amount_center(3.0, XY::new(0.5, 0.5)),
        );
        assert!(edited.snapped_within(6.49, 6.52));
        for output in [6.125, 6.75] {
            let expected = reference.sample(output - 2.0);
            let actual = edited.sample(output);
            assert!((actual.t - expected.t).abs() < 1e-5);
            assert!((actual.bounds.top_left.x - expected.bounds.top_left.x).abs() < 1e-5);
        }
    }

    #[test]
    fn overlapping_projected_groups_keep_the_first_claim_only_for_the_same_clip_instance() {
        let first = PhaseSpan {
            segment_index: 0,
            slice_index: 0,
            start: 4.0,
            end: 5.0,
            original_start: 0.0,
            rate: 1.0,
            move_start: 0.0,
            move_end: 8.0,
            source_rate: 1.0,
        };
        let next = PhaseSpan {
            start: 4.5,
            end: 6.0,
            original_start: 1.0,
            rate: 2.0,
            ..first
        };
        let other_clip = PhaseSpan {
            segment_index: 1,
            ..next
        };
        let (visible, has_conflict) = visible_phase_spans(&[next, other_clip], &[], &[first]);
        assert!(has_conflict);
        let [same, other] = visible.as_slice() else {
            panic!("expected both clips to retain their visible interval");
        };
        assert_eq!((same.start, same.end, same.original_start), (5.0, 6.0, 2.0));
        assert_eq!(
            (other.start, other.end, other.original_start),
            (4.5, 6.0, 1.0)
        );
    }

    #[test]
    fn splitting_a_visible_zoom_slice_keeps_the_original_trajectory_and_blur_window() {
        let mut project = project_with_sliced_zoom(4.0);
        let timeline = project.timeline.as_mut().unwrap();
        timeline.segments[1].timescale = 2.0;
        timeline
            .main_track_gaps
            .before_clip
            .insert("right".into(), 2.0);
        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(4200.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut before = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        before.precompute();
        let timeline = project.timeline.as_mut().unwrap();
        let slices = &mut timeline.zoom_segments[0].source_slices;
        let mut right = slices[1].clone();
        slices[1].phase_end = 1.5;
        slices[1].source_end = Some(4.5);
        right.phase_start = 1.5;
        let Some(OverlayAttachment::Clip {
            id, source_time, ..
        }) = &mut right.attachment
        else {
            panic!("expected a source anchor")
        };
        *id = "right-half".into();
        *source_time = 4.5;
        slices.push(right);
        let projected = zoom_track_projection(timeline);
        let spans = &projected[0].spans;
        assert_eq!(
            (spans[1].slice_index, spans[1].start, spans[1].end),
            (1, 6.0, 6.25)
        );
        assert_eq!(
            (spans[2].slice_index, spans[2].start, spans[2].end),
            (2, 6.25, 6.5)
        );
        let mut after = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        after.precompute();
        for time in [6.125, 6.24, 6.25, 6.26, 6.375] {
            let a = before.sample(time);
            let b = after.sample(time);
            assert!((a.t - b.t).abs() < 1e-6);
            assert!((a.bounds.top_left.x - b.bounds.top_left.x).abs() < 1e-6);
        }
        assert_eq!(
            before.snapped_within(6.23, 6.27),
            after.snapped_within(6.23, 6.27)
        );
        assert!(!after.snapped_within(6.23, 6.27));
    }

    #[test]
    fn trim_keeps_source_bounds_and_samples_the_same_surviving_phase() {
        let mut project = project_with_sliced_zoom(4.0);
        let timeline = project.timeline.as_mut().unwrap();
        timeline.segments[1].timescale = 2.0;
        timeline
            .main_track_gaps
            .before_clip
            .insert("right".into(), 2.0);
        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(4200.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut reference = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        reference.precompute();
        let timeline = project.timeline.as_mut().unwrap();
        timeline.zoom_segments[0].source_slices[1].trim = Some(cap_project::ZoomSliceTrim {
            start: 1.25,
            end: 1.75,
        });
        let projected = zoom_track_projection(timeline);
        let span = &projected[0].spans[1];
        assert_eq!((span.start, span.end), (6.125, 6.375));
        assert_eq!((span.available_start, span.available_end), (6.0, 6.5));
        assert_eq!(
            timeline.zoom_segments[0].source_slices[1].source_end,
            Some(5.0)
        );
        let mut trimmed = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        trimmed.precompute();
        assert!(trimmed.phase_sample_at(6.05).is_none());
        assert!(trimmed.phase_sample_at(6.45).is_none());
        let actual = trimmed.sample(6.25);
        let expected = reference.sample(6.25);
        assert_eq!(actual.t, expected.t);
        assert_eq!(actual.bounds, expected.bounds);
    }

    #[test]
    fn source_relative_move_follows_clip_speed_without_retiming_the_original_phase() {
        let mut project = project_with_sliced_zoom(4.0);
        let timeline = project.timeline.as_mut().unwrap();
        timeline.segments[1].timescale = 2.0;
        timeline
            .main_track_gaps
            .before_clip
            .insert("right".into(), 2.0);
        let cursor = CursorEvents {
            moves: vec![move_event(3100.0, 0.2, 0.3), move_event(4200.0, 0.8, 0.7)],
            ..Default::default()
        };
        let size = XY::new(1000, 1000);
        let mut reference = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        reference.precompute();
        let timeline = project.timeline.as_mut().unwrap();
        timeline.zoom_segments[0].source_slices[1].source_offset = Some(0.5);
        let moved = zoom_track_projection(timeline);
        assert_eq!(
            (moved[0].spans[1].start, moved[0].spans[1].end),
            (6.25, 6.75)
        );
        assert_eq!(moved[0].spans[1].source_rate, 2.0);
        let mut shifted = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        shifted.precompute();
        assert_eq!(shifted.sample(6.5).bounds, reference.sample(6.25).bounds);
        let timeline = project.timeline.as_mut().unwrap();
        timeline.segments[1].timescale = 4.0;
        let faster = zoom_track_projection(timeline);
        assert_eq!(
            (faster[0].spans[1].start, faster[0].spans[1].end),
            (6.125, 6.375)
        );
        let mut retimed = ZoomTransformTimeline::from_project(&project, &cursor, 8.0, size);
        retimed.precompute();
        assert_eq!(retimed.sample(6.25).bounds, reference.sample(6.25).bounds);
    }

    #[test]
    fn style_crop_retargets_auto_focus_at_start_and_restores_at_end() {
        let project = project_with_crop_styles(
            vec![auto_segment(0.5, 9.0, 2.0)],
            vec![crop_style(
                2.0,
                5.0,
                0,
                Some(Crop {
                    position: XY::new(0, 500),
                    size: XY::new(1000, 500),
                }),
            )],
        );
        let cursor = CursorEvents {
            moves: vec![move_event(0.0, 0.5, 0.75)],
            clicks: Vec::new(),
        };
        let mut timeline =
            ZoomTransformTimeline::from_project(&project, &cursor, 10.0, XY::new(1000, 1000));
        for (time, expected_y) in [(1.999, 0.75), (2.0, 0.5), (4.999, 0.5), (5.0, 0.75)] {
            assert_eq!(
                timeline.targets_at(time, XY::new(0.5, 0.5)).center,
                follow_center((0.5, expected_y)),
                "focus at {time}"
            );
        }
        timeline.precompute();
        let centered = SegmentBounds::from_amount_center(2.0, XY::new(0.5, 0.5));
        assert!((timeline.sample(4.5).bounds.top_left.y - centered.top_left.y).abs() < 1e-3);
        let bottom = SegmentBounds::from_amount_center(2.0, XY::new(0.5, 1.0));
        assert!((timeline.sample(7.5).bounds.top_left.y - bottom.top_left.y).abs() < 1e-3);
    }

    #[test]
    fn style_crop_focus_matches_model_precedence_and_explicit_crop_removal() {
        let bottom = Crop {
            position: XY::new(0, 500),
            size: XY::new(1000, 500),
        };
        let left = Crop {
            position: XY::new(0, 0),
            size: XY::new(500, 1000),
        };
        let mut disabled = crop_style(0.0, 10.0, 99, Some(left.clone()));
        disabled.enabled = false;
        let project = ProjectConfiguration {
            background: BackgroundConfiguration {
                crop: Some(left.clone()),
                ..Default::default()
            },
            ..project_with_crop_styles(
                vec![auto_segment(0.0, 9.0, 2.0)],
                vec![
                    crop_style(2.0, 6.0, 2, Some(bottom.clone())),
                    crop_style(3.0, 7.0, 0, None),
                    crop_style(1.0, 8.0, 2, Some(left.clone())),
                    crop_style(2.0, 4.0, 2, None),
                    crop_style(0.0, 9.0, 1, Some(left.clone())),
                    crop_style(-0.0, 9.0, 1, Some(bottom.clone())),
                    disabled,
                    crop_style(-1.0, 10.0, 99, None),
                    crop_style(0.0, f64::INFINITY, 99, None),
                    StyleSegment {
                        end: 10.0,
                        track: 99,
                        overrides: StyleOverrides {
                            camera_only_padding: Some(20.0),
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                ],
            )
        };
        let cursor = CursorEvents {
            moves: vec![move_event(0.0, 0.4, 0.75)],
            clicks: Vec::new(),
        };
        let timeline =
            ZoomTransformTimeline::from_project(&project, &cursor, 10.0, XY::new(1000, 1000));
        for time in [0.5, 1.0, 1.999, 2.0, 3.0, 4.0, 6.0, 7.0, 8.0, 9.0] {
            let resolved = project.style_at(time);
            let crop = resolved
                .background
                .crop
                .as_ref()
                .and_then(|crop| CursorCropMap::from_crop(crop, XY::new(1000, 1000)));
            let reference = ZoomTransformTimeline::new(
                &project.timeline.as_ref().unwrap().zoom_segments,
                project.timeline.as_ref(),
                &cursor,
                project.screen_movement_spring,
                10.0,
                crop,
            );
            assert_eq!(
                timeline.targets_at(time, XY::new(0.5, 0.5)).center,
                reference.targets_at(time, XY::new(0.5, 0.5)).center,
                "style precedence at {time}"
            );
        }
        let Some(ZoomClusters::Styled { variants, .. }) = &timeline.clusters[0] else {
            panic!("Crop styles must produce timed cluster variants");
        };
        assert_eq!(variants.len(), 3);
    }

    #[test]
    fn style_crop_rebuilds_cluster_dead_zones_in_content_space() {
        let project = project_with_crop_styles(
            vec![auto_segment(0.5, 8.0, 2.0)],
            vec![crop_style(
                1.0,
                6.0,
                0,
                Some(Crop {
                    position: XY::new(250, 0),
                    size: XY::new(500, 1000),
                }),
            )],
        );
        let cursor = CursorEvents {
            moves: vec![move_event(1000.0, 0.4, 0.5), move_event(2000.0, 0.6, 0.5)],
            clicks: Vec::new(),
        };
        let timeline =
            ZoomTransformTimeline::from_project(&project, &cursor, 10.0, XY::new(1000, 1000));
        let expected = SegmentBounds::calculate_follow_center((0.3, 0.5), 0.25);
        assert!(
            (f64::from(timeline.targets_at(1.5, XY::new(0.5, 0.5)).center.x) - expected.0).abs()
                < 1e-6
        );
        let base = timeline_for(
            &project.timeline.as_ref().unwrap().zoom_segments,
            &cursor,
            10.0,
        );
        assert_eq!(
            base.targets_at(1.5, XY::new(0.5, 0.5)).center,
            follow_center((0.5, 0.5))
        );
    }

    #[test]
    fn style_crop_uses_output_time_with_trimmed_and_transitioning_recordings() {
        let mut project = project_with_crop_styles(
            vec![auto_segment(0.5, 5.0, 2.0)],
            vec![crop_style(
                1.0,
                4.0,
                0,
                Some(Crop {
                    position: XY::new(0, 500),
                    size: XY::new(1000, 500),
                }),
            )],
        );
        let config = project.timeline.as_mut().unwrap();
        config.segments = vec![
            TimelineSegment {
                id: None,
                recording_clip: 0,
                timescale: 2.0,
                start: 10.0,
                end: 14.0,
                name: None,
                speed_audio_mode: None,
                hide_cursor: None,
                volume: None,
                voice_eq: None,
            },
            TimelineSegment {
                id: None,
                recording_clip: 0,
                timescale: 1.0,
                start: 30.0,
                end: 34.0,
                name: None,
                speed_audio_mode: None,
                hide_cursor: None,
                volume: None,
                voice_eq: None,
            },
        ];
        config.transitions = vec![ClipTransition {
            segment_index: 1,
            kind: ClipTransitionType::CrossFade,
            duration: 0.5,
        }];
        let cursor = CursorEvents {
            moves: vec![
                move_event(11000.0, 0.5, 0.75),
                move_event(30000.0, 0.5, 0.1),
            ],
            clicks: Vec::new(),
        };
        let incoming = ZoomTransformTimeline::from_project_for_clip(
            &project,
            &cursor,
            6.0,
            XY::new(1000, 1000),
            0,
        );
        let outgoing = ZoomTransformTimeline::from_project_for_outgoing_clip(
            &project,
            &cursor,
            6.0,
            XY::new(1000, 1000),
            0,
        );
        assert_eq!(
            incoming.targets_at(0.999, XY::new(0.5, 0.5)).center,
            follow_center((0.5, 0.75))
        );
        assert_eq!(
            incoming.targets_at(1.0, XY::new(0.5, 0.5)).center,
            follow_center((0.5, 0.5))
        );
        assert_eq!(incoming.targets_at(1.75, XY::new(0.5, 0.5)).center.y, 0.0);
        assert_eq!(
            outgoing.targets_at(1.75, XY::new(0.5, 0.5)).center,
            follow_center((0.5, 0.5))
        );
    }

    #[test]
    fn crop_styles_preserve_manual_zoom_and_the_static_no_style_path() {
        let crop = Crop {
            position: XY::new(0, 500),
            size: XY::new(1000, 500),
        };
        let cursor = CursorEvents {
            moves: vec![move_event(1000.0, 0.3, 0.7), move_event(3000.0, 0.8, 0.9)],
            clicks: Vec::new(),
        };
        for (segments, styles) in [
            (vec![auto_segment(0.5, 8.0, 2.0)], Vec::new()),
            (
                vec![auto_segment(0.5, 8.0, 2.0)],
                vec![crop_style(1.0, 6.0, 0, Some(crop.clone()))],
            ),
            (
                vec![manual_segment(0.5, 8.0, 2.0, 0.2, 0.8)],
                vec![crop_style(1.0, 6.0, 0, None)],
            ),
            (Vec::new(), vec![crop_style(1.0, 6.0, 0, None)]),
        ] {
            let project = ProjectConfiguration {
                background: BackgroundConfiguration {
                    crop: Some(crop.clone()),
                    ..Default::default()
                },
                ..project_with_crop_styles(segments.clone(), styles)
            };
            let mut styled =
                ZoomTransformTimeline::from_project(&project, &cursor, 10.0, XY::new(1000, 1000));
            let mut reference = ZoomTransformTimeline::new(
                &segments,
                project.timeline.as_ref(),
                &cursor,
                project.screen_movement_spring,
                10.0,
                CursorCropMap::from_crop(&crop, XY::new(1000, 1000)),
            );
            assert!(
                styled
                    .clusters
                    .iter()
                    .all(|clusters| matches!(clusters, None | Some(ZoomClusters::Static(_))))
            );
            styled.precompute();
            reference.precompute();
            assert_samples_identical(&styled, &reference);
        }
    }

    #[test]
    fn style_crop_boundaries_are_identical_during_playback_and_seeking() {
        let project = project_with_crop_styles(
            vec![
                auto_segment(0.5, 7.0, 2.0),
                manual_segment(7.0, 9.0, 3.0, 0.2, 0.8),
            ],
            vec![
                crop_style(
                    2.0,
                    5.0,
                    0,
                    Some(Crop {
                        position: XY::new(0, 500),
                        size: XY::new(1000, 500),
                    }),
                ),
                crop_style(3.0, 4.0, 1, None),
            ],
        );
        let cursor = CursorEvents {
            moves: vec![
                move_event(0.0, 0.4, 0.75),
                move_event(2500.0, 0.9, 0.1),
                move_event(5500.0, 0.2, 0.65),
            ],
            clicks: Vec::new(),
        };
        let build =
            || ZoomTransformTimeline::from_project(&project, &cursor, 10.0, XY::new(1000, 1000));
        let mut sequential = build();
        for frame in 0..=600 {
            sequential.ensure_precomputed_until(frame as f32 / 60.0);
        }
        let mut seeked = build();
        for time in [7.75, 2.0, 1.999, 5.0, 3.0, 4.0, 9.0, 0.0, 10.0] {
            seeked.ensure_precomputed_until(time);
            let expected = sequential.sample(time);
            let actual = seeked.sample(time);
            assert_eq!(actual.bounds, expected.bounds, "seek to {time}");
            assert_eq!(actual.t.to_bits(), expected.t.to_bits(), "seek to {time}");
        }
        assert_samples_identical(&sequential, &seeked);
    }

    #[test]
    fn empty_zoom_timeline_stays_constant_without_precompute_work() {
        let mut timeline = timeline_for(&[], &CursorEvents::default(), 60.0 * 60.0);
        for seconds in [
            f32::NEG_INFINITY,
            -1.0,
            -0.0,
            0.0,
            0.5,
            60.0 * 60.0,
            f32::MAX,
            f32::INFINITY,
            f32::NAN,
        ] {
            timeline.ensure_precomputed_until(seconds);
            timeline.precompute();
            let sample = timeline.sample(seconds);
            assert_eq!(
                [
                    sample.t,
                    sample.bounds.top_left.x,
                    sample.bounds.top_left.y,
                    sample.bounds.bottom_right.x,
                    sample.bounds.bottom_right.y,
                ]
                .map(f64::to_bits),
                [0.0, 0.0, 0.0, 1.0, 1.0].map(f64::to_bits)
            );
            assert!(!timeline.snapped_within(seconds, 0.0));
        }

        assert!(timeline.state.is_none());
    }

    /// Max |value delta| and |slope delta| between adjacent 8ms sample
    /// intervals across the whole precomputed range, measured on the VISIBLE
    /// viewport rect (bounds corners + amount), not the latent channels: the
    /// center channel deliberately snaps to its target while the amount sits
    /// at identity (free pre-aim, geometrically invisible), and bounds are
    /// what the renderer — and the motion-blur velocity analysis — consume.
    fn max_step_discontinuities(timeline: &ZoomTransformTimeline) -> (f64, f64) {
        let step_secs = STEP_MS / 1000.0;
        let values: Vec<[f64; 5]> = timeline
            .samples
            .iter()
            .map(|s| {
                let bounds = SegmentBounds::from_amount_center(
                    f64::from(s.amount),
                    XY::new(f64::from(s.center.x), f64::from(s.center.y)),
                );
                [
                    f64::from(s.amount),
                    bounds.top_left.x,
                    bounds.top_left.y,
                    bounds.bottom_right.x,
                    bounds.bottom_right.y,
                ]
            })
            .collect();

        let mut max_value_jump = 0.0f64;
        let mut max_slope_jump = 0.0f64;
        for window in values.windows(3) {
            for ((v0, v1), v2) in window[0].iter().zip(&window[1]).zip(&window[2]) {
                let slope_a = (v1 - v0) / step_secs;
                let slope_b = (v2 - v1) / step_secs;
                max_value_jump = max_value_jump.max((v1 - v0).abs()).max((v2 - v1).abs());
                max_slope_jump = max_slope_jump.max((slope_b - slope_a).abs());
            }
        }
        (max_value_jump, max_slope_jump)
    }

    fn assert_viewport_in_bounds(zoom: &InterpolatedZoom, context: &str) {
        // The display rect must cover the full output on both axes; anything
        // less shows out-of-bounds background.
        assert!(
            zoom.bounds.top_left.x <= 1e-6 && zoom.bounds.top_left.y <= 1e-6,
            "{context}: top_left out of bounds: {:?}",
            zoom.bounds
        );
        assert!(
            zoom.bounds.bottom_right.x >= 1.0 - 1e-6 && zoom.bounds.bottom_right.y >= 1.0 - 1e-6,
            "{context}: bottom_right out of bounds: {:?}",
            zoom.bounds
        );
        assert!(
            zoom.display_amount() >= 1.0 - 1e-6,
            "{context}: amount below 1: {}",
            zoom.display_amount()
        );
        assert!(
            (0.0..=1.0).contains(&zoom.t),
            "{context}: t out of [0,1]: {}",
            zoom.t
        );
    }

    #[test]
    fn sequential_and_seek_precompute_are_identical() {
        let cursor = CursorEvents {
            moves: vec![
                move_event(0.0, 0.2, 0.3),
                move_event(1500.0, 0.8, 0.7),
                move_event(4000.0, 0.4, 0.9),
            ],
            clicks: vec![click_event(1200.0), click_event(3600.0)],
        };
        let segments = vec![
            auto_segment(1.0, 4.0, 2.0),
            manual_segment(6.0, 8.0, 3.0, 0.2, 0.8),
        ];

        let mut sequential = timeline_for(&segments, &cursor, 10.0);
        let mut chunk_time = 0.0f32;
        while chunk_time < 10.5 {
            sequential.ensure_precomputed_until(chunk_time);
            chunk_time += 0.037; // deliberately not a multiple of the step
        }
        sequential.precompute();

        let mut seeked = timeline_for(&segments, &cursor, 10.0);
        seeked.precompute();

        assert_eq!(sequential.samples.len(), seeked.samples.len());
        for (index, (a, b)) in sequential
            .samples
            .iter()
            .zip(seeked.samples.iter())
            .enumerate()
        {
            assert_eq!(a.amount.to_bits(), b.amount.to_bits(), "amount @ {index}");
            assert_eq!(
                a.center.x.to_bits(),
                b.center.x.to_bits(),
                "center.x @ {index}"
            );
            assert_eq!(
                a.center.y.to_bits(),
                b.center.y.to_bits(),
                "center.y @ {index}"
            );
            assert_eq!(
                a.activity.to_bits(),
                b.activity.to_bits(),
                "activity @ {index}"
            );
        }

        // Sampling backwards after a forward precompute is pure cache lookup
        // and must equal a fresh sample of the same time.
        let early = sequential.sample(1.5);
        let late = sequential.sample(9.0);
        let early_again = sequential.sample(1.5);
        assert_eq!(early.bounds, early_again.bounds);
        assert!(late.display_amount().is_finite());
    }

    #[test]
    fn velocity_is_continuous_across_segment_boundaries() {
        // The old easing scheme had C1 breaks at segment start/end that
        // required `segment_end_focus` patches; the spring must not. Bounds
        // derived from the default spring: |accel| <= (k*disp + c*v)/m with
        // disp <= 2, v <= ~7/s => ~300/s^2, i.e. slope deltas of at most
        // ~2.4/s between adjacent 8ms intervals. A duration-eased jump would
        // show up as a slope delta of tens per second.
        let cursor = CursorEvents {
            moves: vec![move_event(0.0, 0.7, 0.4)],
            clicks: vec![],
        };
        let segments = vec![
            auto_segment(1.0, 3.0, 3.0),
            manual_segment(3.5, 5.0, 2.0, 0.1, 0.9), // retarget mid-flight of the zoom-out
        ];
        let mut timeline = timeline_for(&segments, &cursor, 7.0);
        timeline.precompute();

        let (max_value_jump, max_slope_jump) = max_step_discontinuities(&timeline);
        assert!(
            max_value_jump < 0.1,
            "C0 violated: sample-to-sample jump {max_value_jump}"
        );
        assert!(
            max_slope_jump < 4.0,
            "velocity discontinuity across retargets: slope jump {max_slope_jump}/s"
        );
    }

    #[test]
    fn viewport_stays_in_bounds_for_all_t() {
        let cursor = CursorEvents {
            moves: vec![
                move_event(0.0, 0.02, 0.02),
                move_event(1000.0, 0.98, 0.03),
                move_event(2500.0, 0.97, 0.96),
                move_event(4000.0, 0.01, 0.99),
            ],
            clicks: vec![click_event(900.0), click_event(2400.0), click_event(3900.0)],
        };
        // Edge-hugging focus + manual corners + amounts up to 4x.
        let segments = vec![
            auto_segment(0.5, 4.5, 4.0),
            manual_segment(5.0, 6.0, 2.0, 0.0, 0.0),
            manual_segment(6.0, 7.0, 3.0, 1.0, 1.0),
        ];
        let mut timeline = timeline_for(&segments, &cursor, 9.0);
        timeline.precompute();

        let mut t = 0.0f32;
        while t <= 9.0 {
            let zoom = timeline.sample(t);
            assert_viewport_in_bounds(&zoom, &format!("t={t}"));
            t += 0.003; // off-grid sampling exercises the lerp too
        }
    }

    #[test]
    fn instant_segments_snap_without_spring() {
        let cursor = CursorEvents::default();
        let mut segment = manual_segment(1.0, 2.0, 2.5, 0.5, 0.5);
        segment.instant_animation = true;
        let mut timeline = timeline_for(&[segment], &cursor, 4.0);
        timeline.precompute();

        // One step into the segment the amount is already at target.
        let inside = timeline.sample(1.016);
        assert!(
            (inside.display_amount() - 2.5).abs() < 1e-4,
            "instant zoom-in did not snap: {}",
            inside.display_amount()
        );

        // One step past the end (still inside the +-100ms snap window) it is
        // already back at identity.
        let after = timeline.sample(2.016);
        assert!(
            (after.display_amount() - 1.0).abs() < 1e-4,
            "instant zoom-out did not snap: {}",
            after.display_amount()
        );

        assert!(timeline.snapped_within(0.95, 1.05));
        assert!(timeline.snapped_within(1.95, 2.05));
        assert!(!timeline.snapped_within(3.0, 4.0));
    }

    #[test]
    fn cluster_re_aim_is_smooth() {
        // Two click clusters far apart inside one long auto segment: the
        // target re-aims discretely, the sprung center must move smoothly.
        let cursor = CursorEvents {
            moves: vec![
                move_event(0.0, 0.1, 0.1),
                move_event(2000.0, 0.12, 0.12),
                move_event(5000.0, 0.9, 0.9),
                move_event(8000.0, 0.88, 0.88),
            ],
            clicks: vec![click_event(1000.0), click_event(6000.0)],
        };
        let segments = vec![auto_segment(0.5, 9.0, 2.0)];
        let mut timeline = timeline_for(&segments, &cursor, 10.0);
        timeline.precompute();

        let (max_value_jump, max_slope_jump) = max_step_discontinuities(&timeline);
        assert!(max_value_jump < 0.06, "re-aim value jump {max_value_jump}");
        assert!(max_slope_jump < 4.0, "re-aim slope jump {max_slope_jump}");

        // And it actually re-aims: early framing differs from late framing.
        let early = timeline.sample(3.0);
        let late = timeline.sample(8.9);
        assert!(
            (early.bounds.top_left.x - late.bounds.top_left.x).abs() > 0.05,
            "cluster re-aim never moved the framing"
        );
    }

    /// Raw-UV viewport of a sampled zoom: (left, top, size).
    fn visible_viewport(zoom: &InterpolatedZoom) -> (f64, f64, f64) {
        let amount = zoom.display_amount();
        (
            -zoom.bounds.top_left.x / amount,
            -zoom.bounds.top_left.y / amount,
            1.0 / amount,
        )
    }

    #[test]
    fn hovering_into_a_corner_re_aims_without_a_click() {
        // Regression for the real-recording report: clicks early near the
        // center, then the cursor HOVERS (no click) into the bottom-right
        // corner mid-segment. All movement participates in clustering, so
        // leaving the dead-zone box must re-aim the camera and bring the
        // hovered corner into the settled viewport.
        let corner = (0.95, 0.9);
        let mut moves = Vec::new();
        for i in 0..50 {
            moves.push(move_event(i as f64 * 100.0, 0.5, 0.5));
        }
        for i in 0..=20 {
            let t = i as f64 / 20.0;
            moves.push(move_event(
                5000.0 + t * 1000.0,
                0.5 + (corner.0 - 0.5) * t,
                0.5 + (corner.1 - 0.5) * t,
            ));
        }
        for i in 1..=30 {
            moves.push(move_event(6000.0 + i as f64 * 200.0, corner.0, corner.1));
        }
        let cursor = CursorEvents {
            moves,
            clicks: vec![click_event(1500.0), click_event(2000.0)],
        };
        let segments = vec![auto_segment(1.0, 15.1, 2.0)];
        let mut timeline = timeline_for(&segments, &cursor, 16.0);
        timeline.precompute();

        // Two seconds after arriving in the corner the spring has settled.
        let settled = timeline.sample(8.0);
        let (left, top, size) = visible_viewport(&settled);
        assert!(
            corner.0 >= left && corner.0 <= left + size,
            "hovered corner x {} outside viewport [{left}, {}]",
            corner.0,
            left + size
        );
        assert!(
            corner.1 >= top && corner.1 <= top + size,
            "hovered corner y {} outside viewport [{top}, {}]",
            corner.1,
            top + size
        );

        // And the framing genuinely moved from the early click-cluster view.
        let early = timeline.sample(4.0);
        let (early_left, early_top, _) = visible_viewport(&early);
        assert!(
            (left - early_left).abs() > 0.1 || (top - early_top).abs() > 0.1,
            "camera never re-aimed toward the hovered corner"
        );
        assert_viewport_in_bounds(&settled, "corner hover settle");
    }

    #[test]
    fn hostile_cursor_data_never_breaks_the_timeline() {
        // Simulated/corrupted input: NaN and infinite coordinates, positions
        // far outside the crop (cursor on another monitor), and full-screen
        // teleports between consecutive events (automation tools). The
        // timeline must stay finite, in bounds and smooth throughout.
        let moves = vec![
            move_event(0.0, 0.5, 0.5),
            move_event(500.0, f64::NAN, 0.5),
            move_event(600.0, 0.5, f64::INFINITY),
            move_event(1000.0, -3.0, 7.5),
            move_event(1500.0, 0.02, 0.98),
            move_event(1550.0, 0.98, 0.02),
            move_event(1600.0, 0.02, 0.02),
            move_event(1650.0, 0.98, 0.98),
            move_event(4000.0, 1.4, -0.4),
            move_event(8000.0, 0.5, 0.5),
        ];
        let cursor = CursorEvents {
            moves,
            clicks: vec![click_event(f64::NAN), click_event(1500.0)],
        };
        let segments = vec![auto_segment(0.5, 9.0, 2.0)];
        let mut timeline = timeline_for(&segments, &cursor, 10.0);
        timeline.precompute();

        for sample in &timeline.samples {
            assert!(
                sample.amount.is_finite()
                    && sample.center.x.is_finite()
                    && sample.center.y.is_finite()
                    && sample.activity.is_finite(),
                "non-finite sample: {sample:?}"
            );
        }
        let mut t = 0.0f32;
        while t <= 10.0 {
            let zoom = timeline.sample(t);
            assert!(
                zoom.bounds.top_left.x.is_finite() && zoom.bounds.bottom_right.y.is_finite(),
                "non-finite bounds at t={t}"
            );
            assert_viewport_in_bounds(&zoom, &format!("hostile input at t={t}"));
            t += 0.037;
        }
        let (max_value_jump, _) = max_step_discontinuities(&timeline);
        assert!(
            max_value_jump < 0.08,
            "teleporting input caused a visible jump: {max_value_jump}"
        );
    }

    #[test]
    fn empty_cursor_events_fall_back_to_centered_focus() {
        let cursor = CursorEvents::default();
        let segments = vec![auto_segment(0.5, 5.0, 2.0)];
        let mut timeline = timeline_for(&segments, &cursor, 6.0);
        timeline.precompute();

        // Well after the spring has settled (~1s), framing is centered.
        let settled = timeline.sample(4.5);
        let expected = SegmentBounds::from_amount_center(
            2.0,
            XY::new(
                SegmentBounds::calculate_follow_center(FALLBACK_FOCUS, 0.25).0,
                SegmentBounds::calculate_follow_center(FALLBACK_FOCUS, 0.25).1,
            ),
        );
        assert!((settled.bounds.top_left.x - expected.top_left.x).abs() < 1e-3);
        assert!((settled.bounds.bottom_right.y - expected.bottom_right.y).abs() < 1e-3);
        assert!((settled.t - 1.0).abs() < 1e-3);
    }

    #[test]
    fn steady_state_matches_manual_target_framing() {
        // Parity anchor with the retired easing implementation: a settled
        // manual zoom must land on exactly the same framing formula.
        let cursor = CursorEvents::default();
        let segments = vec![manual_segment(0.5, 6.0, 2.0, 0.3, 0.7)];
        let mut timeline = timeline_for(&segments, &cursor, 7.0);
        timeline.precompute();

        let settled = timeline.sample(5.5);
        let expected = SegmentBounds::from_amount_center(2.0, XY::new(0.3, 0.7));
        assert!((settled.bounds.top_left.x - expected.top_left.x).abs() < 1e-3);
        assert!((settled.bounds.top_left.y - expected.top_left.y).abs() < 1e-3);
        assert!((settled.bounds.bottom_right.x - expected.bottom_right.x).abs() < 1e-3);
        assert!((settled.bounds.bottom_right.y - expected.bottom_right.y).abs() < 1e-3);
    }

    #[test]
    fn manual_corner_zoom_launches_already_aimed() {
        // A manual zoom to the top-left corner must scale straight into the
        // corner from the first visible frame — not zoom about the stale
        // (centered) framing and pan over at high magnification. While the
        // amount is at identity the center is unobservable, so the timeline
        // pre-aims it; with a corner-flush target (0,0) the viewport's
        // top-left then stays pinned to the content's top-left for the whole
        // ramp.
        let cursor = CursorEvents::default();
        let segments = vec![manual_segment(1.0, 5.0, 2.862, 0.0, 0.0)];
        let mut timeline = timeline_for(&segments, &cursor, 6.0);
        timeline.precompute();

        for t in [1.05f32, 1.2, 1.5, 2.0, 3.0] {
            let z = timeline.sample(t);
            assert!(
                z.bounds.top_left.x.abs() < 5e-3 && z.bounds.top_left.y.abs() < 5e-3,
                "viewport must stay corner-anchored during the ramp at t={t}: {:?}",
                z.bounds
            );
        }

        // Guard against the assertion above passing trivially (identity
        // bounds also have top_left = 0): the zoom must actually engage and
        // settle on the full manual amount.
        let settled = timeline.sample(4.5);
        assert!(
            (settled.display_amount() - 2.862).abs() < 1e-2,
            "zoom failed to settle on the manual amount: {}",
            settled.display_amount()
        );

        // And the pre-aim must never cause a visible pop: the viewport stays
        // continuous across the segment start. Thresholds mirror the other
        // continuity tests — a 2.862x ramp legitimately sweeps ~0.054/step at
        // peak spring velocity, while a center pop at (say) amount 1.5 would
        // jump ~0.25 in one step.
        let (max_value_jump, max_slope_jump) = max_step_discontinuities(&timeline);
        assert!(
            max_value_jump < 0.1,
            "pre-aim introduced a step discontinuity: {max_value_jump}"
        );
        assert!(
            max_slope_jump < 4.0,
            "pre-aim introduced a velocity discontinuity: {max_slope_jump}/s"
        );
    }

    #[test]
    fn zoom_out_returns_to_identity_and_zero_activity() {
        let cursor = CursorEvents::default();
        let segments = vec![manual_segment(0.5, 2.0, 2.0, 0.5, 0.5)];
        let mut timeline = timeline_for(&segments, &cursor, 6.0);
        timeline.precompute();

        let rest = timeline.sample(5.5);
        assert!((rest.display_amount() - 1.0).abs() < 1e-4);
        assert!(rest.t < 1e-3);
        assert!((rest.bounds.top_left.x).abs() < 1e-4);
        assert!((rest.bounds.bottom_right.x - 1.0).abs() < 1e-4);
    }

    #[test]
    fn degenerate_segments_do_not_break_the_timeline() {
        let cursor = CursorEvents {
            moves: vec![move_event(0.0, 0.5, 0.5)],
            clicks: vec![],
        };
        let segments = vec![
            manual_segment(1.0, 1.0, 2.0, 0.5, 0.5), // zero duration
            manual_segment(3.0, 2.5, 2.0, 0.5, 0.5), // reversed
            auto_segment(100.0, 105.0, 2.0),         // beyond duration
        ];
        let mut timeline = timeline_for(&segments, &cursor, 5.0);
        timeline.precompute();

        let mut t = 0.0f32;
        while t <= 5.0 {
            let zoom = timeline.sample(t);
            assert_viewport_in_bounds(&zoom, &format!("degenerate t={t}"));
            // None of these segments can activate, so the timeline is identity.
            assert!(
                (zoom.display_amount() - 1.0).abs() < 1e-6,
                "degenerate segment activated at t={t}"
            );
            t += 0.05;
        }

        // Zero-duration timelines (screenshot paths) still sample safely.
        let mut zero = timeline_for(&[], &CursorEvents::default(), 0.0);
        zero.ensure_precomputed_until(1.0);
        let frame0 = zero.sample(0.0);
        assert!((frame0.display_amount() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn sampling_before_precompute_clamps_to_seed_instead_of_diverging() {
        // The old focus interpolator silently fell back to a *different*
        // interpolation when precompute had not run (the scrub-path bug).
        // The timeline instead clamps to what is cached — callers must ensure
        // first, but an unensured sample can never disagree with an ensured
        // one at t=0.
        let cursor = CursorEvents::default();
        let segments = vec![manual_segment(0.5, 2.0, 2.0, 0.5, 0.5)];
        let unensured = timeline_for(&segments, &cursor, 6.0);
        let frame0 = unensured.sample(0.0);
        assert!((frame0.display_amount() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn precompute_cost_is_bounded_for_long_projects() {
        use std::time::{Duration, Instant};

        // Synthetic 30-minute project: 10 auto zoom segments and 50k cursor
        // move events with a click every 3 seconds.
        let duration_secs = 1800.0;
        let moves: Vec<CursorMoveEvent> = (0..50_000)
            .map(|i| {
                let t_ms = i as f64 * (duration_secs * 1000.0 / 50_000.0);
                move_event(
                    t_ms,
                    ((i as f64 * 0.0011).sin() + 1.0) / 2.0,
                    ((i as f64 * 0.0007).cos() + 1.0) / 2.0,
                )
            })
            .collect();
        let clicks: Vec<CursorClickEvent> =
            (0..600).map(|i| click_event(i as f64 * 3_000.0)).collect();
        let cursor = CursorEvents { moves, clicks };
        let segments: Vec<ZoomSegment> = (0..10)
            .map(|i| auto_segment(i as f64 * 170.0 + 10.0, i as f64 * 170.0 + 40.0, 2.0))
            .collect();

        // Amortization: ensuring an early time must NOT precompute the whole
        // 30-minute timeline. 1s of content is ~127 samples at the 8ms step;
        // the full timeline would be ~225k.
        let construct_start = Instant::now();
        let mut lazy = timeline_for(&segments, &cursor, duration_secs);
        let construct_elapsed = construct_start.elapsed();
        let ensure_start = Instant::now();
        lazy.ensure_precomputed_until(1.0);
        let ensure_elapsed = ensure_start.elapsed();
        let lazy_samples = lazy.samples.len();
        println!(
            "construct: {construct_elapsed:?}, ensure(1s): {ensure_elapsed:?}, samples after early ensure: {lazy_samples}"
        );
        assert!(
            lazy_samples < 1_000,
            "early ensure_precomputed_until precomputed {lazy_samples} samples; amortization is broken"
        );

        // Full precompute of the 30-minute timeline.
        let mut timeline = timeline_for(&segments, &cursor, duration_secs);
        let precompute_start = Instant::now();
        timeline.precompute();
        let precompute_elapsed = precompute_start.elapsed();
        let total_samples = timeline.samples.len();
        println!("precompute({total_samples} samples): {precompute_elapsed:?}");

        // 10k hot-path samples spread across the whole duration.
        let sample_start = Instant::now();
        let mut checksum = 0.0f64;
        for i in 0..10_000u32 {
            let t = (i as f32 * 0.18) % duration_secs as f32;
            checksum += timeline.sample(t).display_amount();
        }
        let sample_elapsed = sample_start.elapsed();
        println!("10k samples: {sample_elapsed:?} (checksum {checksum})");

        // Generous debug-mode bounds; release is far faster.
        assert!(
            precompute_elapsed < Duration::from_millis(500),
            "full precompute took {precompute_elapsed:?} (>500ms) for a 30-minute project"
        );
        assert!(
            sample_elapsed < Duration::from_millis(50),
            "10k samples took {sample_elapsed:?} (>50ms)"
        );
    }

    #[test]
    fn timeline_mapping_filters_clusters_in_recording_time() {
        // Timeline: single segment showing recording range [10s, 20s] at 1x,
        // so timeline t=1s corresponds to recording t=11s. A click at
        // recording 11s must aim the zoom; a click at recording 1s must not.
        let timeline_config = TimelineConfiguration {
            main_track_gaps: Default::default(),
            segments: vec![TimelineSegment {
                id: None,
                recording_clip: 0,
                timescale: 1.0,
                start: 10.0,
                end: 20.0,
                name: None,
                speed_audio_mode: None,
                hide_cursor: None,
                volume: None,
                voice_eq: None,
            }],
            transitions: vec![],
            zoom_segments: vec![],
            scene_segments: vec![],
            style_segments: vec![],
            image_segments: vec![],
            mask_segments: vec![],
            text_segments: vec![],
            caption_segments: vec![],
            keyboard_segments: vec![],
            audio_segments: vec![],
            shape_segments: Vec::new(),
            camera3d_segments: Vec::new(),
        };
        let cursor = CursorEvents {
            moves: vec![
                move_event(1_000.0, 0.05, 0.05), // recording 1s: outside edit
                move_event(11_000.0, 0.9, 0.9),  // recording 11s: inside edit
            ],
            clicks: vec![click_event(1_000.0), click_event(11_000.0)],
        };
        let segments = vec![auto_segment(0.5, 8.0, 2.0)];
        let mut timeline = ZoomTransformTimeline::new(
            &segments,
            Some(&timeline_config),
            &cursor,
            ScreenMovementSpring::default(),
            10.0,
            None,
        );
        timeline.precompute();

        // Settled framing aims at the in-edit click (0.9, 0.9), not (0.05, 0.05).
        let settled = timeline.sample(6.0);
        let toward_bottom_right = SegmentBounds::from_amount_center(
            2.0,
            XY::new(
                SegmentBounds::calculate_follow_center((0.9, 0.9), 0.25).0,
                SegmentBounds::calculate_follow_center((0.9, 0.9), 0.25).1,
            ),
        );
        assert!(
            (settled.bounds.top_left.x - toward_bottom_right.top_left.x).abs() < 1e-2,
            "expected framing near {:?}, got {:?}",
            toward_bottom_right,
            settled.bounds
        );
    }

    #[test]
    fn timeline_mapping_uses_incoming_source_during_transition() {
        let timeline = TimelineConfiguration {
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
                    hide_cursor: None,
                    volume: None,
                    voice_eq: None,
                },
                TimelineSegment {
                    id: None,
                    recording_clip: 0,
                    timescale: 1.0,
                    start: 10.0,
                    end: 14.0,
                    name: None,
                    speed_audio_mode: None,
                    hide_cursor: None,
                    volume: None,
                    voice_eq: None,
                },
            ],
            transitions: vec![ClipTransition {
                segment_index: 1,
                kind: ClipTransitionType::CrossFade,
                duration: 0.5,
            }],
            zoom_segments: Vec::new(),
            scene_segments: Vec::new(),
            style_segments: Vec::new(),
            image_segments: Vec::new(),
            mask_segments: Vec::new(),
            text_segments: Vec::new(),
            caption_segments: Vec::new(),
            keyboard_segments: Vec::new(),
            audio_segments: Vec::new(),
            shape_segments: Vec::new(),
            camera3d_segments: Vec::new(),
        };
        let map = build_time_map(Some(&timeline));

        assert_eq!(
            map_timeline_to_recording_secs(&map, 3.25, None, false),
            3.25
        );
        assert_eq!(
            map_timeline_to_recording_secs(&map, 3.75, None, false),
            10.25
        );
        assert_eq!(
            map_timeline_to_recording_secs(&map, 3.75, Some(0), false),
            10.25
        );
        assert_eq!(
            map_timeline_to_recording_secs(&map, 3.75, Some(0), true),
            3.75
        );
    }

    #[test]
    fn crop_map_identity_cases() {
        let screen = XY::new(1000u32, 1000u32);
        // Full-screen crop is the identity: no map.
        let full = Crop {
            position: XY::new(0, 0),
            size: XY::new(1000, 1000),
        };
        assert!(CursorCropMap::from_crop(&full, screen).is_none());
        // Degenerate inputs never produce a map.
        let degenerate = Crop {
            position: XY::new(0, 0),
            size: XY::new(0, 500),
        };
        assert!(CursorCropMap::from_crop(&degenerate, screen).is_none());
        assert!(CursorCropMap::from_crop(&full, XY::new(0, 0)).is_none());
    }

    #[test]
    fn crop_remaps_auto_zoom_focus_into_content_space() {
        // Screen 1000x1000 cropped to the bottom half: content = y 500..1000.
        let crop = Crop {
            position: XY::new(0, 500),
            size: XY::new(1000, 500),
        };
        let map = CursorCropMap::from_crop(&crop, XY::new(1000, 1000)).unwrap();

        // Cursor parked at raw (0.5, 0.75) = the exact CENTER of the visible
        // content. Uncropped this raw y would edge-snap to a bottom-flush
        // framing; content-space it must settle centered.
        let cursor = CursorEvents {
            moves: vec![move_event(0.0, 0.5, 0.75), move_event(8_000.0, 0.5, 0.75)],
            clicks: vec![],
        };
        let segments = vec![auto_segment(0.5, 8.0, 2.0)];
        let mut with_crop = ZoomTransformTimeline::new(
            &segments,
            None,
            &cursor,
            ScreenMovementSpring::default(),
            10.0,
            Some(map),
        );
        with_crop.precompute();

        let settled = with_crop.sample(6.0);
        let centered = SegmentBounds::from_amount_center(2.0, XY::new(0.5, 0.5));
        assert!(
            (settled.bounds.top_left.y - centered.top_left.y).abs() < 1e-2,
            "expected centered framing {:?}, got {:?}",
            centered,
            settled.bounds
        );

        let mut without_crop = timeline_for(&segments, &cursor, 10.0);
        without_crop.precompute();
        let raw_settled = without_crop.sample(6.0);
        assert!(
            (raw_settled.bounds.top_left.y - centered.top_left.y).abs() > 0.2,
            "control: uncropped framing should NOT be centered, got {:?}",
            raw_settled.bounds
        );
    }

    #[test]
    fn cursor_in_cropped_away_region_aims_at_content_edge() {
        // Bottom-half crop; the cursor hovers in the removed TOP strip
        // (raw y = 0.05 -> content y < 0). The framing must clamp to a
        // top-flush viewport, not wander or blow up.
        let crop = Crop {
            position: XY::new(0, 500),
            size: XY::new(1000, 500),
        };
        let map = CursorCropMap::from_crop(&crop, XY::new(1000, 1000)).unwrap();

        let cursor = CursorEvents {
            moves: vec![move_event(0.0, 0.5, 0.05), move_event(8_000.0, 0.5, 0.05)],
            clicks: vec![],
        };
        let segments = vec![auto_segment(0.5, 8.0, 2.0)];
        let mut timeline = ZoomTransformTimeline::new(
            &segments,
            None,
            &cursor,
            ScreenMovementSpring::default(),
            10.0,
            Some(map),
        );
        timeline.precompute();

        let settled = timeline.sample(6.0);
        let top_flush = SegmentBounds::from_amount_center(2.0, XY::new(0.5, 0.0));
        assert!(
            (settled.bounds.top_left.y - top_flush.top_left.y).abs() < 1e-2,
            "expected top-flush framing {:?}, got {:?}",
            top_flush,
            settled.bounds
        );
    }

    #[test]
    fn parametric_easing_curves_shape_zoom_velocity_and_preserve_motion_blur_signal() {
        let mut cubic_in = manual_segment(1.0, 4.0, 2.5, 0.5, 0.5);
        cubic_in.easing = ZoomEasing::CubicIn;
        let mut cubic_out = manual_segment(1.0, 4.0, 2.5, 0.5, 0.5);
        cubic_out.easing = ZoomEasing::CubicOut;
        let mut back_out = manual_segment(1.0, 4.0, 2.5, 0.5, 0.5);
        back_out.easing = ZoomEasing::BackOut;
        let mut instant = manual_segment(1.0, 4.0, 2.5, 0.5, 0.5);
        instant.easing = ZoomEasing::None;

        let empty = CursorEvents::default();
        let build = |seg: ZoomSegment| {
            let mut tl = ZoomTransformTimeline::new(
                &[seg],
                None,
                &empty,
                ScreenMovementSpring::default(),
                6.0,
                None,
            );
            tl.precompute();
            tl
        };

        let tl_in = build(cubic_in);
        let tl_out = build(cubic_out);
        let tl_back = build(back_out);
        let tl_none = build(instant);

        // Early in the transition (t = 1.2s), CubicOut launches much faster than CubicIn.
        assert!(
            tl_out.sample(1.2).display_amount() > tl_in.sample(1.2).display_amount() + 0.4,
            "expected cubicOut to rise faster early than cubicIn"
        );
        // BackOut gently overshoots 2.5x mid-flight, settles at 2.5x, and never drops below 1.0x.
        let peak_back = (0..80)
            .map(|i| tl_back.sample(1.0 + i as f32 * 0.01).display_amount())
            .fold(0.0f64, f64::max);
        assert!(
            peak_back > 2.55,
            "expected backOut overshoot > 2.55, got {peak_back}"
        );
        assert!((tl_back.sample(2.5).display_amount() - 2.5).abs() < 1e-3);
        assert!(tl_back.sample(5.5).display_amount() >= 1.0 - 1e-6);

        // Parametric curves are NOT marked snapped so GPU motion blur reads their exact velocity;
        // ZoomEasing::None IS marked snapped so hard cuts suppress blur cleanly.
        assert!(!tl_in.snapped_within(1.0, 1.5));
        assert!(!tl_out.snapped_within(1.0, 1.5));
        assert!(!tl_back.snapped_within(1.0, 1.5));
        assert!(tl_none.snapped_within(1.0, 1.5));
        assert!((tl_none.sample(1.05).display_amount() - 2.5).abs() < 1e-3);
    }
}
