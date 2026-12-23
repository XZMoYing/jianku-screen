use bytemuck::{Pod, Zeroable};
use cap_project::{CursorEvents, CursorTrailConfig, CursorType};
use wgpu::{include_wgsl, util::DeviceExt};

use crate::{ProjectUniforms, RenderVideoConstants};

const MAX_TRAIL_NODES: usize = 128;
const REST_ANGLE_RAD: f32 = -2.024_581_9;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct FluidCursorUniforms {
    viewport_size: [f32; 4],
    head_state: [f32; 4],
    geom_params: [f32; 4],
    style_params: [f32; 4],
    shape_state: [f32; 4],
    variant_params: [f32; 4],
    screen_bounds: [f32; 4],
    active_bounds: [f32; 4],
    arrow_fill: [f32; 4],
    arrow_rim: [f32; 4],
    arrow_shadow: [f32; 4],
    trail_core: [f32; 4],
    trail_edge: [f32; 4],
    trail_nodes: [[f32; 4]; MAX_TRAIL_NODES],
}

impl Default for FluidCursorUniforms {
    fn default() -> Self {
        Self {
            viewport_size: [1920.0, 1080.0, 0.0, 0.0],
            head_state: [0.0, 0.0, 0.0, REST_ANGLE_RAD],
            geom_params: [28.0, 10.0, 1.0, 0.0],
            style_params: [0.48, 0.22, 0.0, 0.0],
            shape_state: [0.0, 0.0, 1.0, 0.0],
            variant_params: [0.0, -1.0, 0.0, 0.0],
            screen_bounds: [0.0, 0.0, 1920.0, 1080.0],
            active_bounds: [0.0, 0.0, 1920.0, 1080.0],
            arrow_fill: [0.86, 0.89, 0.94, 0.95],
            arrow_rim: [1.0, 1.0, 1.0, 0.9],
            arrow_shadow: [0.0, 0.0, 0.0, 0.35],
            trail_core: [0.86, 0.89, 0.94, 1.0],
            trail_edge: [0.49, 0.78, 1.0, 0.85],
            trail_nodes: [[0.0; 4]; MAX_TRAIL_NODES],
        }
    }
}

pub struct FluidCursorLayer {
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    active: bool,
}

impl FluidCursorLayer {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Fluid Cursor Layout"),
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
        let shader = device.create_shader_module(include_wgsl!("../shaders/fluid_cursor.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Fluid Cursor Pipeline"),
            layout: Some(
                &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("Fluid Cursor Pipeline Layout"),
                    bind_group_layouts: &[&layout],
                    push_constant_ranges: &[],
                }),
            ),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Fluid Cursor Uniform Buffer"),
            contents: bytemuck::cast_slice(&[FluidCursorUniforms::default()]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Fluid Cursor Bind Group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });
        Self {
            uniform_buffer,
            bind_group,
            pipeline,
            active: false,
        }
    }

    pub fn prepare(
        &mut self,
        cursor: &CursorEvents,
        uniforms: &ProjectUniforms,
        constants: &RenderVideoConstants,
        recording_time_ms: f64,
        cursor_opacity: f32,
        cursor_size_px: f32,
        cursor_type: &CursorType,
        click_scale: f32,
    ) {
        let fluid_style = cursor_type.fluid_style_index();
        let trail_cfg = uniforms.project.cursor.trail.as_ref();
        let trail_style = trail_cfg
            .filter(|c| c.enabled)
            .and_then(|c| c.style.shader_index());

        if fluid_style.is_none() && trail_style.is_none() {
            self.active = false;
            return;
        }
        let Some(interp) = &uniforms.interpolated_cursor else {
            self.active = false;
            return;
        };

        let head_pt = uniforms.display.source_uv_to_target(interp.position.coord);
        let head = [head_pt.x as f32, head_pt.y as f32];
        let dpi = (uniforms.output_size.1 as f32 / 1080.0).max(0.75);
        let cfg = trail_cfg.cloned().unwrap_or_default();
        let (fill, rim, trail_core, trail_edge) = resolve_palette(&cfg);

        let duration_ms = cfg.duration_ms.clamp(60.0, 600.0) as f64;
        let max_nodes = (cfg.max_nodes as usize).clamp(12, MAX_TRAIL_NODES);
        let (nodes, node_count, speed_px_s, move_angle, curve_spin) = if trail_style.is_some() {
            sample_centripetal_trail(
                uniforms,
                recording_time_ms,
                head,
                duration_ms,
                cfg.width * dpi * 0.5,
                max_nodes,
                cfg.physics_motion_blur,
            )
        } else {
            ([[0.0; 4]; MAX_TRAIL_NODES], 0, 0.0, REST_ANGLE_RAD, 0.0)
        };

        let morph = if fluid_style.is_some() && trail_style.is_some() {
            let start = cfg.morph_start_speed.max(60.0) * dpi;
            let full = cfg.morph_full_speed.max(start + 120.0) * dpi;
            smoothstep(start, full, speed_px_s)
        } else {
            0.0
        };
        let render_angle = if morph > 0.02 {
            lerp_angle(REST_ANGLE_RAD, move_angle, morph)
        } else {
            REST_ANGLE_RAD
        };

        let curr_shape = classify_cursor_shape(&interp.cursor_id);
        let (prev_shape, shape_blend) =
            resolve_shape_transition(cursor, recording_time_ms, curr_shape);

        let vw = uniforms.output_size.0 as f32;
        let vh = uniforms.output_size.1 as f32;
        let effective_cursor_size = cursor_size_px * click_scale;
        let r_head = (cfg.width * dpi * 0.5).max(2.5);
        let active_trail_count = if trail_style.is_some() { node_count } else { 0 };
        let active_bounds = compute_active_bounds(
            vw,
            vh,
            head,
            fluid_style.is_some(),
            effective_cursor_size,
            r_head,
            dpi,
            trail_style,
            &nodes[..active_trail_count],
        );
        let Some(active_bounds) = active_bounds else {
            self.active = false;
            return;
        };

        let u = FluidCursorUniforms {
            viewport_size: [vw, vh, 0.0, 0.0],
            head_state: [head[0], head[1], morph, render_angle],
            geom_params: [
                effective_cursor_size,
                r_head,
                dpi,
                if fluid_style.is_some() { 1.0 } else { 0.0 },
            ],
            style_params: [
                cfg.opacity.clamp(0.05, 1.0),
                cfg.glow_strength.clamp(0.0, 1.0),
                active_trail_count as f32,
                cursor_opacity,
            ],
            shape_state: [
                prev_shape as f32,
                curr_shape as f32,
                shape_blend,
                if cfg.directional_recovery {
                    curve_spin
                } else {
                    0.0
                },
            ],
            variant_params: [
                fluid_style.unwrap_or(0) as f32,
                trail_style.map(|v| v as f32).unwrap_or(-1.0),
                (recording_time_ms / 1000.0) as f32,
                0.0,
            ],
            screen_bounds: uniforms.display.target_bounds,
            active_bounds,
            arrow_fill: fill,
            arrow_rim: rim,
            arrow_shadow: [0.0, 0.0, 0.0, 0.36],
            trail_core,
            trail_edge,
            trail_nodes: nodes,
        };

        constants
            .queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[u]));
        self.active = true;
    }

    pub fn render(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.active {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..4, 0..1);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_active_bounds(
    viewport_w: f32,
    viewport_h: f32,
    head: [f32; 2],
    show_cursor: bool,
    cursor_size: f32,
    r_head: f32,
    dpi: f32,
    trail_style: Option<u32>,
    trail_nodes: &[[f32; 4]],
) -> Option<[f32; 4]> {
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    let mut expand = |cx: f32, cy: f32, pad: f32| {
        min_x = min_x.min(cx - pad);
        min_y = min_y.min(cy - pad);
        max_x = max_x.max(cx + pad);
        max_y = max_y.max(cy + pad);
    };

    if show_cursor {
        let cursor_pad = cursor_size * 1.6 + 14.0 * dpi;
        expand(head[0], head[1], cursor_pad);
    }

    if trail_style.is_some() && trail_nodes.len() >= 2 {
        let aa_trail = 0.85_f32.max(0.95 * dpi);
        let glow_radius = (3.6 * dpi).max(r_head * 2.35);
        let fluid_pad = if trail_style == Some(4) {
            r_head * 0.45
        } else {
            0.0
        };
        let extra = glow_radius + aa_trail + fluid_pad + 4.0 * dpi;
        for nd in trail_nodes {
            expand(nd[0], nd[1], nd[2] * 1.05 + extra);
        }
    }

    if !min_x.is_finite() || !min_y.is_finite() {
        return None;
    }

    let clamped = [
        min_x.max(0.0),
        min_y.max(0.0),
        max_x.min(viewport_w),
        max_y.min(viewport_h),
    ];
    (clamped[2] > clamped[0] && clamped[3] > clamped[1]).then_some(clamped)
}

fn parse_hex(hex: &str, fallback: [f32; 4]) -> [f32; 4] {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return fallback;
    }
    let (Ok(r), Ok(g), Ok(b)) = (
        u8::from_str_radix(&clean[0..2], 16),
        u8::from_str_radix(&clean[2..4], 16),
        u8::from_str_radix(&clean[4..6], 16),
    ) else {
        return fallback;
    };
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

fn resolve_palette(cfg: &CursorTrailConfig) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
    match cfg.preset.as_str() {
        "skydive" => (
            [0.88, 0.95, 1.0, 0.95],
            [1.0, 1.0, 1.0, 0.92],
            [0.49, 0.78, 1.0, 1.0],
            [0.32, 0.65, 1.0, 0.85],
        ),
        "obsidian" => (
            [0.14, 0.15, 0.18, 0.96],
            [0.75, 0.78, 0.84, 0.85],
            [0.24, 0.27, 0.32, 1.0],
            [0.82, 0.23, 0.18, 0.75],
        ),
        "pure" => (
            [1.0, 1.0, 1.0, 0.96],
            [0.08, 0.09, 0.12, 0.7],
            [1.0, 1.0, 1.0, 1.0],
            [0.82, 0.85, 0.92, 0.7],
        ),
        "custom" => {
            let fill = parse_hex(&cfg.custom_color, [0.86, 0.89, 0.94, 0.95]);
            let accent = parse_hex(&cfg.custom_accent, [0.49, 0.78, 1.0, 0.85]);
            let core = if cfg.custom_trail_color.trim().is_empty() {
                [
                    (fill[0] + accent[0]) * 0.5,
                    (fill[1] + accent[1]) * 0.5,
                    (fill[2] + accent[2]) * 0.5,
                    1.0,
                ]
            } else {
                parse_hex(&cfg.custom_trail_color, accent)
            };
            (fill, [1.0, 1.0, 1.0, 0.85], core, accent)
        }
        _ => (
            [0.92, 0.94, 0.97, 0.95],
            [0.15, 0.17, 0.22, 0.55],
            [0.86, 0.89, 0.94, 1.0],
            [0.49, 0.78, 1.0, 0.82],
        ),
    }
}

fn classify_cursor_shape(cursor_id: &str) -> i32 {
    let lower = cursor_id.to_ascii_lowercase();
    if lower.contains("ibeam") || lower.contains("text") {
        2
    } else if lower.contains("hand") || lower.contains("pointer") || lower.contains("link") {
        1
    } else if lower.contains("cross") {
        7
    } else if lower.contains("ew") || lower.contains("leftright") || lower.contains("horizontal") {
        3
    } else if lower.contains("ns") || lower.contains("updown") || lower.contains("vertical") {
        4
    } else if lower.contains("nwse") {
        5
    } else if lower.contains("nesw") {
        6
    } else if lower.contains("move") || lower.contains("allscroll") {
        8
    } else if lower.contains("wait") || lower.contains("busy") || lower.contains("progress") {
        10
    } else {
        0
    }
}

fn resolve_shape_transition(cursor: &CursorEvents, now_ms: f64, curr_shape: i32) -> (i32, f32) {
    let idx = cursor.moves.partition_point(|e| e.time_ms <= now_ms);
    if idx == 0 {
        return (curr_shape, 1.0);
    }
    let mut change_time = now_ms;
    let mut prev_shape = curr_shape;
    for i in (0..idx).rev() {
        let s = classify_cursor_shape(&cursor.moves[i].cursor_id);
        if s != curr_shape {
            prev_shape = s;
            break;
        }
        change_time = cursor.moves[i].time_ms;
        if now_ms - change_time > 160.0 {
            return (curr_shape, 1.0);
        }
    }
    if prev_shape == curr_shape {
        return (curr_shape, 1.0);
    }
    let elapsed = (now_ms - change_time).max(0.0);
    let t = (elapsed / 145.0).clamp(0.0, 1.0) as f32;
    let eased = 1.0 - (1.0 - t).powi(3);
    (prev_shape, eased)
}

#[allow(clippy::too_many_arguments)]
fn sample_centripetal_trail(
    uniforms: &ProjectUniforms,
    recording_time_ms: f64,
    head: [f32; 2],
    duration_ms: f64,
    head_radius: f32,
    max_nodes: usize,
    physics_motion_blur: bool,
) -> ([[f32; 4]; MAX_TRAIL_NODES], usize, f32, f32, f32) {
    let samples = &uniforms.smoothed_cursor_trail;
    let display = &uniforms.display;
    sample_centripetal_trail_points(
        samples,
        |uv| {
            let p = display.source_uv_to_target(uv);
            [p.x as f32, p.y as f32]
        },
        recording_time_ms,
        head,
        duration_ms,
        head_radius,
        max_nodes,
        physics_motion_blur,
    )
}

#[allow(clippy::too_many_arguments)]
fn sample_centripetal_trail_points(
    samples: &[(cap_project::XY<f64>, f64)],
    map_uv: impl Fn(cap_project::XY<f64>) -> [f32; 2],
    fallback_now_ms: f64,
    head: [f32; 2],
    duration_ms: f64,
    head_radius: f32,
    max_nodes: usize,
    physics_motion_blur: bool,
) -> ([[f32; 4]; MAX_TRAIL_NODES], usize, f32, f32, f32) {
    let mut out = [[0.0_f32; 4]; MAX_TRAIL_NODES];
    let window_ms = if physics_motion_blur {
        (duration_ms * 0.35).max(32.0)
    } else {
        duration_ms
    };
    let now_ms = samples.first().map(|(_, t)| *t).unwrap_or(fallback_now_ms);
    let start_ms = (now_ms - window_ms).max(0.0);
    let mut pts: Vec<([f32; 2], f64)> = Vec::new();
    pts.push((head, now_ms));

    for (uv, sample_ms) in samples.iter().skip(1) {
        if *sample_ms > now_ms {
            continue;
        }
        let px = map_uv(*uv);
        if *sample_ms < start_ms {
            pts.push((px, *sample_ms));
            break;
        }
        if let Some((last, _)) = pts.last()
            && (px[0] - last[0]).hypot(px[1] - last[1]) < 0.75
        {
            continue;
        }
        pts.push((px, *sample_ms));
        if pts.len() >= 32 {
            break;
        }
    }

    if pts.len() < 2 {
        return (out, 0, 0.0, REST_ANGLE_RAD, 0.0);
    }

    let dt_s = ((pts[0].1 - pts[1].1).max(8.0) / 1000.0) as f32;
    let dx = pts[0].0[0] - pts[1].0[0];
    let dy = pts[0].0[1] - pts[1].0[1];
    let speed = dx.hypot(dy) / dt_s;
    let move_angle = if speed > 15.0 {
        dy.atan2(dx)
    } else {
        REST_ANGLE_RAD
    };

    let curve_spin = if pts.len() >= 3 {
        let v1 = [pts[0].0[0] - pts[1].0[0], pts[0].0[1] - pts[1].0[1]];
        let v2 = [pts[1].0[0] - pts[2].0[0], pts[1].0[1] - pts[2].0[1]];
        let cross = v1[0] * v2[1] - v1[1] * v2[0];
        let denom = (v1[0].hypot(v1[1]) * v2[0].hypot(v2[1])).max(1.0);
        (cross / denom).clamp(-1.0, 1.0)
    } else {
        0.0
    };

    let mut count = 0usize;
    let samples_per_seg = (max_nodes / pts.len().max(1)).clamp(2, 6);
    let total_segs = pts.len() - 1;

    for seg in 0..total_segs {
        let p0 = if seg == 0 { pts[0].0 } else { pts[seg - 1].0 };
        let p1 = pts[seg].0;
        let p2 = pts[seg + 1].0;
        let p3 = pts.get(seg + 2).map(|x| x.0).unwrap_or(pts[seg + 1].0);
        for s in 0..samples_per_seg {
            if count >= max_nodes {
                break;
            }
            let u = s as f32 / samples_per_seg as f32;
            let pos = catmull_rom(p0, p1, p2, p3, u);
            let frac = ((seg as f32 + u) / total_segs as f32).clamp(0.0, 1.0);
            let taper = (1.0 - frac).powf(1.35);
            out[count] = [pos[0], pos[1], (head_radius * taper).max(0.8), taper];
            count += 1;
        }
    }

    (out, count, speed, move_angle, curve_spin)
}

fn catmull_rom(p0: [f32; 2], p1: [f32; 2], p2: [f32; 2], p3: [f32; 2], t: f32) -> [f32; 2] {
    let t2 = t * t;
    let t3 = t2 * t;
    [
        0.5 * ((2.0 * p1[0])
            + (-p0[0] + p2[0]) * t
            + (2.0 * p0[0] - 5.0 * p1[0] + 4.0 * p2[0] - p3[0]) * t2
            + (-p0[0] + 3.0 * p1[0] - 3.0 * p2[0] + p3[0]) * t3),
        0.5 * ((2.0 * p1[1])
            + (-p0[1] + p2[1]) * t
            + (2.0 * p0[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3[1]) * t2
            + (-p0[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3[1]) * t3),
    ]
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if edge1 <= edge0 {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut delta = (b - a) % (std::f32::consts::TAU);
    if delta > std::f32::consts::PI {
        delta -= std::f32::consts::TAU;
    } else if delta < -std::f32::consts::PI {
        delta += std::f32::consts::TAU;
    }
    a + delta * t
}

pub fn eval_shouzhuo_click_scale(cursor: &CursorEvents, now_ms: f64) -> f32 {
    let click_dur_ms = (4.0 / 30.0) * 1000.0;
    let idx = cursor.clicks.partition_point(|c| c.time_ms <= now_ms);
    for c in cursor.clicks[..idx].iter().rev() {
        if !c.down {
            continue;
        }
        let elapsed = now_ms - c.time_ms;
        if elapsed > click_dur_ms {
            break;
        }
        if elapsed >= 0.0 {
            let u = (elapsed / click_dur_ms).clamp(0.0, 1.0);
            return (1.0 - 0.18 * (std::f64::consts::PI * u.powf(0.75)).sin()) as f32;
        }
    }
    1.0
}

pub fn eval_shouzhuo_tilt_radians(motion_px: [f32; 2], tier: &str) -> Option<f32> {
    let max_deg = match tier {
        "subtle" => 22.0_f32,
        "approach" => 28.0_f32,
        "strike" => 48.0_f32,
        "exit" => 52.0_f32,
        _ => return None,
    };
    let speed = motion_px[0].hypot(motion_px[1]);
    if speed < 0.25 {
        return Some(0.0);
    }
    let ref_speed = 24.0_f32;
    let speed_norm = (speed / ref_speed).clamp(0.0, 1.0);
    let dir_x = (motion_px[0] / (0.35 * ref_speed)).tanh();
    let dir_fallback = (1.0 - dir_x.abs()) * (motion_px[1] / (1.2 * ref_speed)).tanh() * 0.25;
    let dir_factor = (dir_x + dir_fallback).clamp(-1.0, 1.0);
    Some((max_deg * speed_norm.powf(0.85) * dir_factor).to_radians())
}

pub fn is_primary_button_down(cursor: &CursorEvents, now_ms: f64) -> bool {
    let idx = cursor.clicks.partition_point(|c| c.time_ms <= now_ms);
    let mut down = false;
    for c in &cursor.clicks[..idx] {
        if c.cursor_num <= 1 {
            down = c.down;
        }
    }
    down
}

pub fn eval_lagged_follow_tag_pos(
    cursor: &CursorEvents,
    uniforms: &ProjectUniforms,
    now_ms: f64,
    stiffness: f32,
    damping: f32,
) -> Option<[f32; 2]> {
    if cursor.moves.is_empty() {
        return None;
    }
    let lookback_ms = 600.0;
    let t_start = (now_ms - lookback_ms).max(0.0);
    let span_s = ((now_ms - t_start) / 1000.0).max(0.0);
    let sample_pos = |ms: f64| -> [f32; 2] {
        let idx = cursor.moves.partition_point(|m| m.time_ms <= ms);
        let ev = if idx == 0 {
            &cursor.moves[0]
        } else {
            &cursor.moves[idx - 1]
        };
        let p = uniforms
            .display
            .source_uv_to_target(cap_project::XY::new(ev.x, ev.y));
        [p.x as f32, p.y as f32]
    };

    let init = sample_pos(t_start);
    if span_s < 0.001 {
        return Some(init);
    }
    let sub_hz = 120.0_f32;
    let steps = (span_s as f32 * sub_hz).round().max(1.0) as usize;
    let dt = span_s as f32 / steps as f32;
    let k = stiffness.clamp(40.0, 800.0);
    let d = damping.clamp(5.0, 80.0);
    let mut x = init[0];
    let mut y = init[1];
    let mut vx = 0.0_f32;
    let mut vy = 0.0_f32;
    for i in 1..=steps {
        let t = t_start + (i as f64 / steps as f64) * (now_ms - t_start);
        let target = sample_pos(t);
        let ax = k * (target[0] - x) - d * vx;
        let ay = k * (target[1] - y) - d * vy;
        vx += ax * dt;
        vy += ay * dt;
        x += vx * dt;
        y += vy * dt;
    }
    Some([x, y])
}

pub fn build_follow_tag_svg(label: &str, rgb: [u8; 3]) -> (String, u32, u32) {
    let trimmed = if label.trim().is_empty() {
        "Cursor"
    } else {
        label.trim()
    };
    let escaped = trimmed
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let char_units: f32 = trimmed
        .chars()
        .map(|c| if c.is_ascii() { 0.62 } else { 1.12 })
        .sum();
    let w = ((char_units * 22.0 + 36.0).ceil() as u32).clamp(96, 480);
    let h = 44u32;
    let hex = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect x="2" y="2" width="{}" height="{}" rx="12" fill="{hex}" stroke="#ffffff" stroke-width="2.5"/><text x="{}" y="29" text-anchor="middle" font-family="system-ui, -apple-system, PingFang SC, sans-serif" font-size="20" font-weight="600" fill="#ffffff">{escaped}</text></svg>"##,
        w - 4,
        h - 4,
        w / 2
    );
    (svg, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouzhuo_click_bounce_hits_floor_without_overshoot() {
        let cursor = CursorEvents {
            moves: Vec::new(),
            clicks: vec![cap_project::CursorClickEvent {
                active_modifiers: Vec::new(),
                cursor_num: 1,
                cursor_id: "arrow".to_string(),
                time_ms: 1000.0,
                down: true,
            }],
        };
        assert!((eval_shouzhuo_click_scale(&cursor, 999.0) - 1.0).abs() < 1e-5);
        let mid = eval_shouzhuo_click_scale(&cursor, 1060.0);
        assert!((0.81..=0.90).contains(&mid), "mid scale was {mid}");
        assert!((eval_shouzhuo_click_scale(&cursor, 1200.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn shouzhuo_tilt_respects_tier_caps() {
        let rad = eval_shouzhuo_tilt_radians([100.0, 0.0], "subtle").unwrap();
        assert!(rad.to_degrees() <= 22.01 && rad.to_degrees() > 18.0);
        assert!(eval_shouzhuo_tilt_radians([10.0, 0.0], "default").is_none());
    }

    #[test]
    fn smoothed_trail_stays_behind_head_only() {
        let samples = vec![
            (cap_project::XY::new(0.50, 0.50), 1000.0),
            (cap_project::XY::new(0.45, 0.50), 950.0),
            (cap_project::XY::new(0.40, 0.50), 900.0),
            (cap_project::XY::new(0.95, 0.10), 1050.0),
        ];
        let (nodes, count, speed, move_angle, _) = sample_centripetal_trail_points(
            &samples,
            |uv| [uv.x as f32 * 1000.0, uv.y as f32 * 1000.0],
            1000.0,
            [500.0, 500.0],
            175.0,
            5.0,
            64,
            false,
        );
        assert!(count > 0);
        assert!(speed > 500.0, "expected positive speed, got {speed}");
        assert!(
            move_angle.abs() < 0.05,
            "expected +x angle, got {move_angle}"
        );
        for node in &nodes[..count] {
            assert!(
                node[0] <= 500.01,
                "trail node escaped ahead of head: {node:?}"
            );
        }
    }

    #[test]
    fn active_bounds_cover_head_and_trail_without_full_frame_draw() {
        let nodes = [[400.0, 300.0, 6.0, 1.0], [350.0, 280.0, 4.0, 0.7]];
        let bounds = compute_active_bounds(
            3840.0,
            2160.0,
            [410.0, 305.0],
            true,
            28.0,
            6.0,
            2.0,
            Some(4),
            &nodes,
        )
        .expect("bounds should be active");
        assert!(bounds[0] >= 0.0 && bounds[0] < 350.0);
        assert!(bounds[1] >= 0.0 && bounds[1] < 280.0);
        assert!(bounds[2] > 410.0 && bounds[2] < 1000.0);
        assert!(bounds[3] > 305.0 && bounds[3] < 1000.0);
        assert!(
            compute_active_bounds(
                1920.0,
                1080.0,
                [50.0, 50.0],
                false,
                28.0,
                6.0,
                1.0,
                None,
                &[]
            )
            .is_none()
        );
    }

    #[test]
    fn shouzhuo_svgs_rasterize_cleanly() {
        for svg in [
            include_str!("../../../cursor-info/assets/shouzhuo/cursor-arrow-shouzhuo-blue.svg"),
            include_str!("../../../cursor-info/assets/shouzhuo/cursor-grab.svg"),
        ] {
            let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default())
                .expect("shouzhuo SVG should parse");
            let mut pixmap = tiny_skia::Pixmap::new(64, 64).expect("pixmap");
            let scale = 64.0 / tree.size().width().max(tree.size().height());
            resvg::render(
                &tree,
                tiny_skia::Transform::from_scale(scale, scale),
                &mut pixmap.as_mut(),
            );
            assert!(pixmap.pixels().iter().any(|p| p.alpha() > 128));
        }
    }
}
