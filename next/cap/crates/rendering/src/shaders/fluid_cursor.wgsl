struct Uniforms {
    viewport_size: vec4<f32>,
    head_state: vec4<f32>,
    geom_params: vec4<f32>,
    style_params: vec4<f32>,
    shape_state: vec4<f32>,
    variant_params: vec4<f32>,
    screen_bounds: vec4<f32>,
    active_bounds: vec4<f32>,
    arrow_fill: vec4<f32>,
    arrow_rim: vec4<f32>,
    arrow_shadow: vec4<f32>,
    trail_core: vec4<f32>,
    trail_edge: vec4<f32>,
    trail_nodes: array<vec4<f32>, 128>,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

const PI: f32 = 3.14159265359;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) pix: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOutput {
    let t = array<vec2<f32>, 4>(
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
    );
    let pix = mix(u.active_bounds.xy, u.active_bounds.zw, t[vid]);
    let uv = pix / max(u.viewport_size.xy, vec2<f32>(1.0));
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    var out: VertexOutput;
    out.position = vec4<f32>(ndc, 0.0, 1.0);
    out.pix = pix;
    return out;
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    if (k <= 1e-4) {
        return min(a, b);
    }
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn smax(a: f32, b: f32, k: f32) -> f32 {
    return -smin(-a, -b, k);
}

fn sd_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return length(pa - ba * h);
}

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn sd_arc_ring(p: vec2<f32>, spin: f32, half_ap: f32, radius: f32, thick: f32) -> f32 {
    let ca = cos(-spin);
    let sa = sin(-spin);
    var q = vec2<f32>(p.x * ca - p.y * sa, p.x * sa + p.y * ca);
    q.y = abs(q.y);
    let sc = vec2<f32>(cos(half_ap), sin(half_ap));
    let d = select(abs(length(q) - radius), length(q - sc * radius), sc.y * q.x > sc.x * q.y);
    return d - thick;
}

fn sd_triangle(p: vec2<f32>, p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>) -> f32 {
    let e0 = p1 - p0;
    let e1 = p2 - p1;
    let e2 = p0 - p2;
    let v0 = p - p0;
    let v1 = p - p1;
    let v2 = p - p2;
    let pq0 = v0 - e0 * clamp(dot(v0, e0) / max(dot(e0, e0), 1e-6), 0.0, 1.0);
    let pq1 = v1 - e1 * clamp(dot(v1, e1) / max(dot(e1, e1), 1e-6), 0.0, 1.0);
    let pq2 = v2 - e2 * clamp(dot(v2, e2) / max(dot(e2, e2), 1e-6), 0.0, 1.0);
    let s = select(-1.0, 1.0, (e0.x * e2.y - e0.y * e2.x) >= 0.0);
    let d0 = vec2<f32>(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x));
    let d1 = vec2<f32>(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x));
    let d2 = vec2<f32>(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x));
    let d = min(min(d0, d1), d2);
    return sqrt(max(d.x, 0.0)) * select(1.0, -1.0, d.y > 0.0);
}

fn sd_skydive_dart(rel: vec2<f32>, l: f32, r_head: f32, angle: f32, morph: f32, spin: f32) -> f32 {
    let ca = cos(angle);
    let sa = sin(angle);
    let p = vec2<f32>(dot(rel, vec2<f32>(ca, sa)), dot(rel, vec2<f32>(-sa, ca)));
    let m_wing = smoothstep(0.06, 0.80, morph);
    let m_len = smoothstep(0.08, 0.88, morph);
    let m_corner = smoothstep(0.18, 0.88, morph);
    let m_merge = smoothstep(0.32, 0.96, morph);

    let base_tip_r = l * 0.100;
    let base_w = l * 0.435;
    let mid_pulse = sin(clamp(morph, 0.0, 1.0) * PI);
    let target_r = r_head * (1.0 - 0.12 * mid_pulse);
    let r_corner = mix(base_tip_r, target_r, m_corner);

    let pivot_x = mix(-l * 0.40, 0.0, m_merge);
    let ax = mix(-base_tip_r, pivot_x, m_len);
    let back_x = mix(-(l - base_tip_r), pivot_x, m_len);
    let half_w = mix(max(base_w - base_tip_r, 0.5), 0.0, pow(m_wing, 0.85));
    let asym = clamp(spin, -1.0, 1.0) * mid_pulse * 0.18;

    let a_pt = vec2<f32>(ax, 0.0);
    let d_seg = sd_segment(p, a_pt, vec2<f32>(back_x, 0.0)) - r_corner;
    var d_tri = d_seg;
    if (half_w > 0.15 && abs(ax - back_x) > 0.15) {
        let b_pt = vec2<f32>(back_x + asym * l * 0.08, max(half_w * (1.0 + asym), 0.0));
        let c_pt = vec2<f32>(back_x - asym * l * 0.08, -max(half_w * (1.0 - asym), 0.0));
        let tri_raw = sd_triangle(p, a_pt, b_pt, c_pt) - r_corner;
        d_tri = mix(d_seg, tri_raw, smoothstep(0.15, 1.0, half_w));
    }

    let notch_fade = 1.0 - smoothstep(0.05, 0.52, morph);
    if (notch_fade > 0.001) {
        let nc = vec2<f32>(-(l * 1.18 + (1.0 - notch_fade) * l * 0.72), 0.0);
        let d_notch = length(p - nc) - l * 0.39;
        d_tri = smax(d_tri, -d_notch, l * 0.09);
    }
    return d_tri;
}

fn sd_classic_arrow(rel: vec2<f32>, l: f32, r_head: f32, angle: f32, morph: f32, spin: f32) -> f32 {
    let ca = cos(angle);
    let sa = sin(angle);
    let p = vec2<f32>(dot(rel, vec2<f32>(ca, sa)), dot(rel, vec2<f32>(-sa, ca)));
    let m_wing = smoothstep(0.06, 0.78, morph);
    let m_len = smoothstep(0.08, 0.88, morph);
    let m_corner = smoothstep(0.18, 0.88, morph);
    let m_merge = smoothstep(0.32, 0.96, morph);

    let base_tip_r = l * 0.055;
    let head_len = l * 0.82;
    let base_w = l * 0.385;
    let mid_pulse = sin(clamp(morph, 0.0, 1.0) * PI);
    let r_corner = mix(base_tip_r, r_head * (1.0 - 0.12 * mid_pulse), m_corner);
    let pivot_x = mix(-l * 0.38, 0.0, m_merge);
    let ax = mix(-base_tip_r, pivot_x, m_len);
    let back_x = mix(-(head_len - base_tip_r), pivot_x, m_len);
    let half_w = mix(max(base_w - base_tip_r, 0.5), 0.0, pow(m_wing, 0.85));
    let asym = clamp(spin, -1.0, 1.0) * mid_pulse * 0.15;

    let d_seg = sd_segment(p, vec2<f32>(ax, 0.0), vec2<f32>(back_x, 0.0)) - r_corner;
    var d_tri = d_seg;
    if (half_w > 0.15 && abs(ax - back_x) > 0.15) {
        let a_pt = vec2<f32>(ax, 0.0);
        let b_pt = vec2<f32>(back_x, max(half_w * (1.0 + asym), 0.0));
        let c_pt = vec2<f32>(back_x, -max(half_w * (1.0 - asym), 0.0));
        d_tri = mix(d_seg, sd_triangle(p, a_pt, b_pt, c_pt) - r_corner, smoothstep(0.15, 1.0, half_w));
    }

    let stem_vis = 1.0 - smoothstep(0.04, 0.54, morph);
    if (stem_vis > 0.01) {
        let stem_end = mix(back_x, -l * 1.12, stem_vis);
        let d_stem = sd_segment(p, vec2<f32>(back_x * 0.78, 0.0), vec2<f32>(stem_end, 0.0)) - l * 0.088 * stem_vis;
        d_tri = smin(d_tri, d_stem, 0.045 * l * stem_vis);
    }
    return d_tri;
}

fn sd_osu_cursor(rel: vec2<f32>, l: f32, r_head: f32, morph: f32) -> f32 {
    let dist = length(rel);
    let d_rest = min(abs(dist - l * 0.40) - l * 0.078, dist - l * 0.105);
    if (morph <= 0.001) {
        return d_rest;
    }
    let d_ball = dist - r_head * (1.0 - 0.12 * sin(clamp(morph, 0.0, 1.0) * PI));
    return mix(d_rest, d_ball, smoothstep(0.06, 0.82, morph));
}

fn sd_dot_cursor(rel: vec2<f32>, l: f32, r_head: f32, morph: f32) -> f32 {
    let dist = length(rel);
    let r = mix(l * 0.25, r_head * (1.0 - 0.12 * sin(clamp(morph, 0.0, 1.0) * PI)), smoothstep(0.08, 0.82, morph));
    return dist - r;
}

fn sd_ibeam(rel: vec2<f32>, l: f32) -> f32 {
    let h = l * 0.42;
    let w = l * 0.16;
    let t = l * 0.06;
    let stem = sd_segment(rel, vec2<f32>(0.0, -h), vec2<f32>(0.0, h)) - t;
    let top = sd_segment(rel, vec2<f32>(-w, -h), vec2<f32>(w, -h)) - t * 0.9;
    let bot = sd_segment(rel, vec2<f32>(-w, h), vec2<f32>(w, h)) - t * 0.9;
    return smin(stem, min(top, bot), l * 0.05);
}

fn sd_hand(rel: vec2<f32>, l: f32) -> f32 {
    let palm = sd_rounded_box(rel - vec2<f32>(0.0, l * 0.18), vec2<f32>(l * 0.24, l * 0.22), l * 0.11);
    let idx = sd_segment(rel, vec2<f32>(-l * 0.12, -l * 0.28), vec2<f32>(-l * 0.12, l * 0.08)) - l * 0.085;
    let mid = sd_segment(rel, vec2<f32>(l * 0.05, -l * 0.08), vec2<f32>(l * 0.05, l * 0.10)) - l * 0.08;
    let ring = sd_segment(rel, vec2<f32>(l * 0.20, -l * 0.02), vec2<f32>(l * 0.20, l * 0.14)) - l * 0.075;
    let thumb = sd_segment(rel, vec2<f32>(-l * 0.28, l * 0.04), vec2<f32>(-l * 0.16, l * 0.18)) - l * 0.075;
    return smin(smin(palm, idx, l * 0.07), min(min(mid, ring), thumb), l * 0.06);
}

fn sd_crosshair(rel: vec2<f32>, l: f32) -> f32 {
    let r = l * 0.36;
    let t = l * 0.055;
    return min(
        sd_segment(rel, vec2<f32>(-r, 0.0), vec2<f32>(r, 0.0)) - t,
        sd_segment(rel, vec2<f32>(0.0, -r), vec2<f32>(0.0, r)) - t,
    );
}

fn sd_resize(rel: vec2<f32>, l: f32, theta: f32) -> f32 {
    let ca = cos(-theta);
    let sa = sin(-theta);
    let p = vec2<f32>(rel.x * ca - rel.y * sa, rel.x * sa + rel.y * ca);
    let half = l * 0.36;
    let t = l * 0.055;
    let shaft = sd_segment(p, vec2<f32>(-half, 0.0), vec2<f32>(half, 0.0)) - t;
    let left_h = sd_triangle(p, vec2<f32>(-half - l * 0.14, 0.0), vec2<f32>(-half + l * 0.06, -l * 0.15), vec2<f32>(-half + l * 0.06, l * 0.15));
    let right_h = sd_triangle(p, vec2<f32>(half + l * 0.14, 0.0), vec2<f32>(half - l * 0.06, l * 0.15), vec2<f32>(half - l * 0.06, -l * 0.15));
    return min(shaft, min(left_h, right_h));
}

fn sd_spinner(rel: vec2<f32>, l: f32, time_sec: f32) -> f32 {
    return sd_arc_ring(rel, time_sec * 6.0, 1.85, l * 0.34, l * 0.075);
}

fn eval_single_shape(
    shape_id: i32,
    rel: vec2<f32>,
    l: f32,
    r_head: f32,
    angle: f32,
    morph: f32,
    spin: f32,
    cursor_style: i32,
    time_sec: f32,
) -> f32 {
    if (shape_id == 1) {
        return sd_hand(rel, l);
    }
    if (shape_id == 2) {
        return sd_ibeam(rel, l);
    }
    if (shape_id == 3) {
        return sd_resize(rel, l, 0.0);
    }
    if (shape_id == 4) {
        return sd_resize(rel, l, PI * 0.5);
    }
    if (shape_id == 5) {
        return sd_resize(rel, l, PI * 0.25);
    }
    if (shape_id == 6) {
        return sd_resize(rel, l, -PI * 0.25);
    }
    if (shape_id == 7) {
        return sd_crosshair(rel, l);
    }
    if (shape_id == 8) {
        return min(sd_resize(rel, l * 0.9, 0.0), sd_resize(rel, l * 0.9, PI * 0.5));
    }
    if (shape_id == 10) {
        return sd_spinner(rel, l, time_sec);
    }
    if (cursor_style == 1) {
        return sd_classic_arrow(rel, l, r_head, angle, morph, spin);
    }
    if (cursor_style == 2) {
        return sd_osu_cursor(rel, l, r_head, morph);
    }
    if (cursor_style == 3) {
        return sd_dot_cursor(rel, l, r_head, morph);
    }
    return sd_skydive_dart(rel, l, r_head, angle, morph, spin);
}

fn eval_unified_cursor(
    rel: vec2<f32>,
    l: f32,
    r_head: f32,
    angle: f32,
    morph: f32,
    prev_shape: i32,
    curr_shape: i32,
    blend: f32,
    spin: f32,
    cursor_style: i32,
    time_sec: f32,
) -> f32 {
    if (prev_shape == curr_shape || blend >= 0.999) {
        return eval_single_shape(curr_shape, rel, l, r_head, angle, morph, spin, cursor_style, time_sec);
    }
    let da = eval_single_shape(prev_shape, rel, l, r_head, angle, morph, spin, cursor_style, time_sec);
    let db = eval_single_shape(curr_shape, rel, l, r_head, angle, morph, spin, cursor_style, time_sec);
    return mix(da, db, blend);
}

fn screen_bounds_mask(pix: vec2<f32>) -> f32 {
    let b = u.screen_bounds;
    let inside = min(min(pix.x - b.x, b.z - pix.x), min(pix.y - b.y, b.w - pix.y));
    return clamp(inside + 0.5, 0.0, 1.0);
}

@fragment
fn fs_main(inp: VertexOutput) -> @location(0) vec4<f32> {
    let master_opacity = clamp(u.style_params.w, 0.0, 1.0) * screen_bounds_mask(inp.pix);
    if (master_opacity <= 0.002) {
        return vec4<f32>(0.0);
    }

    let pix = inp.pix;
    let head = u.head_state.xy;
    let morph = clamp(u.head_state.z, 0.0, 1.0);
    let angle = u.head_state.w;

    let cursor_size = u.geom_params.x;
    let r_head = u.geom_params.y;
    let dpi = max(u.geom_params.z, 0.5);
    let show_cursor = u.geom_params.w;

    let trail_opacity = u.style_params.x;
    let glow_boost = u.style_params.y;
    let trail_count = i32(u.style_params.z);

    let prev_shape = i32(round(u.shape_state.x));
    let curr_shape = i32(round(u.shape_state.y));
    let shape_blend = clamp(u.shape_state.z, 0.0, 1.0);
    let curve_spin = u.shape_state.w;

    let cursor_style = i32(round(u.variant_params.x));
    let trail_style = i32(round(u.variant_params.y));
    let time_sec = u.variant_params.z;

    let rel = pix - head;
    let max_cursor_r = cursor_size * 1.6 + 12.0 * dpi;
    let near_head = show_cursor > 0.5 && dot(rel, rel) <= max_cursor_r * max_cursor_r;
    let has_active_trail = trail_style >= 0 && i32(u.style_params.z) >= 2;
    let cursor_presence = select(
        0.0,
        select(1.0, mix(1.0, 0.72, smoothstep(0.15, 0.90, morph)), has_active_trail),
        near_head,
    );
    let rim_presence = select(
        0.0,
        select(1.0, mix(1.0, 0.35, smoothstep(0.08, 0.75, morph)), has_active_trail),
        near_head,
    );

    var d_cursor = 1e6;
    var d_shadow = 1e6;
    if (near_head) {
        d_cursor = eval_unified_cursor(rel, cursor_size, r_head, angle, morph, prev_shape, curr_shape, shape_blend, curve_spin, cursor_style, time_sec);
        d_shadow = eval_unified_cursor(rel - vec2<f32>(0.0, 1.5 * dpi), cursor_size, r_head, angle, morph, prev_shape, curr_shape, shape_blend, curve_spin, cursor_style, time_sec);
    }

    var trail_core_a = 0.0;
    var trail_glow_a = 0.0;
    var d_trail_near = 1e6;
    var trail_near_a = 0.0;
    var fluid_phase = 0.0;

    let aa_trail = max(0.85, 0.95 * dpi);
    let glow_scale = select(select(select(1.35, 0.85, trail_style == 3), 2.35, trail_style == 4), 2.15, trail_style == 1);
    let glow_radius = max(3.6 * dpi, r_head * glow_scale);

    if (trail_style >= 0 && trail_count >= 2) {
        if (trail_style == 2) {
            let n_beads = min(trail_count, 128);
            for (var i = 0; i < n_beads; i = i + 1) {
                let nd = u.trail_nodes[i];
                let bead_r = nd.z * 1.05;
                let dp = pix - nd.xy;
                let max_r = bead_r + glow_radius + aa_trail;
                if (abs(dp.x) > max_r || abs(dp.y) > max_r) {
                    continue;
                }
                let d_bead = length(dp) - bead_r;
                let cov = 1.0 - smoothstep(-aa_trail * 0.5, aa_trail * 1.1, d_bead);
                trail_core_a = max(trail_core_a, cov * nd.w);
                let g_cov = exp(-max(d_bead, 0.0) / max(glow_radius * 0.52, 1.0)) * (1.0 - smoothstep(0.0, glow_radius, d_bead));
                trail_glow_a = max(trail_glow_a, g_cov * nd.w);
                if (i < 3 && d_bead < d_trail_near) {
                    d_trail_near = d_bead;
                    trail_near_a = nd.w;
                }
            }
        } else {
            let seg_count = min(trail_count - 1, 127);
            let inv_seg = 1.0 / max(f32(seg_count), 1.0);
            for (var i = 0; i < seg_count; i = i + 1) {
                let na = u.trail_nodes[i];
                let nb = u.trail_nodes[i + 1];
                let fluid_pad = select(0.0, r_head * 0.45, trail_style == 4);
                let max_r = max(na.z, nb.z) + glow_radius + aa_trail + fluid_pad;
                let smin_pt = min(na.xy, nb.xy) - vec2<f32>(max_r);
                let smax_pt = max(na.xy, nb.xy) + vec2<f32>(max_r);
                if (pix.x < smin_pt.x || pix.x > smax_pt.x || pix.y < smin_pt.y || pix.y > smax_pt.y) {
                    continue;
                }
                let ba = nb.xy - na.xy;
                let pa = pix - na.xy;
                let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
                var r_seg = mix(na.z, nb.z, h);
                let a_seg = mix(na.w, nb.w, h);
                let d_raw = length(pa - ba * h);

                if (trail_style == 4) {
                    let s_arc = (f32(i) + h) * inv_seg;
                    let wave = sin(s_arc * 16.0 - time_sec * 7.5 + d_raw * 0.14 / dpi);
                    r_seg = r_seg * (1.0 + 0.24 * wave * (1.0 - s_arc * 0.35));
                    let cand = (1.0 - smoothstep(-aa_trail * 0.55, aa_trail * 0.95, d_raw - r_seg)) * a_seg;
                    if (cand >= trail_core_a) {
                        fluid_phase = s_arc * 5.2 - time_sec * 2.8 + wave * 0.65;
                    }
                }

                let d_seg = d_raw - r_seg;
                let cov = 1.0 - smoothstep(-aa_trail * 0.55, aa_trail * 0.95, d_seg);
                trail_core_a = max(trail_core_a, cov * a_seg);
                let g_cov = exp(-max(d_seg, 0.0) / max(glow_radius * 0.48, 1.0)) * (1.0 - smoothstep(0.0, glow_radius, d_seg));
                trail_glow_a = max(trail_glow_a, g_cov * a_seg);
                if (i < 5 && d_seg < d_trail_near) {
                    d_trail_near = d_seg;
                    trail_near_a = a_seg;
                }
            }
        }
    }

    let melt_strength = select(sin(morph * PI) * step(0.02, trail_near_a), 0.0, trail_style == 2);
    let d_fused = select(d_cursor, smin(d_cursor, d_trail_near, melt_strength * r_head * 0.38), near_head && melt_strength > 0.01 && d_trail_near < 1e5);

    let aa_cursor = max(0.62, 0.70 * dpi);
    let cursor_cov = select(0.0, 1.0 - smoothstep(-aa_cursor * 0.45, aa_cursor * 0.85, d_fused), near_head);
    let cursor_melt_mask = select(
        0.0,
        select(1.0, mix(1.0, 0.85, smoothstep(0.55, 0.95, morph)), has_active_trail),
        near_head,
    );
    let cursor_body_a = cursor_cov * mix(trail_opacity, u.arrow_fill.a, cursor_presence) * cursor_melt_mask;
    let trail_body_a = trail_core_a * trail_opacity;
    let body_a = clamp(max(trail_body_a, cursor_body_a), 0.0, 1.0);

    var dyn_core = u.trail_core.rgb;
    var dyn_edge = u.trail_edge.rgb;
    if (trail_style == 4) {
        let irid = vec3<f32>(0.56) + vec3<f32>(0.44) * cos(vec3<f32>(fluid_phase) + vec3<f32>(0.0, 2.094, 4.188));
        dyn_core = mix(u.trail_core.rgb, irid, 0.78);
        dyn_edge = mix(u.trail_edge.rgb, clamp(irid * 1.15, vec3<f32>(0.0), vec3<f32>(1.0)), 0.85);
    }

    let grad_t = clamp((rel.y + cursor_size * 0.35) / max(cursor_size * 1.1, 1.0), 0.0, 1.0);
    let rest_rgb = clamp(mix(u.arrow_fill.rgb * 1.04, u.arrow_fill.rgb * 0.91, grad_t), vec3<f32>(0.0), vec3<f32>(1.0));
    let body_rgb = mix(dyn_core, rest_rgb, clamp(cursor_cov * cursor_presence, 0.0, 1.0));

    var out_rgb = vec3<f32>(0.0);
    var out_a = 0.0;

    let halo_boost = select(0.38 + glow_boost * 0.85, 0.60 + glow_boost * 0.95, trail_style == 1 || trail_style == 4);
    let trail_halo_a = clamp(trail_glow_a * u.trail_edge.a * halo_boost, 0.0, 1.0);
    if (trail_halo_a > 0.0005) {
        out_rgb = dyn_edge * trail_halo_a;
        out_a = trail_halo_a;
    }

    if (near_head && cursor_presence > 0.005) {
        let shadow_blur = 3.1 * dpi;
        let s_cov = exp(-max(d_shadow + 0.35 * dpi, 0.0) / max(shadow_blur * 0.55, 1.0)) * (1.0 - smoothstep(-0.5 * dpi, shadow_blur * 1.5, d_shadow));
        let s_a = s_cov * u.arrow_shadow.a * cursor_presence;
        if (s_a > 0.0005) {
            out_rgb = u.arrow_shadow.rgb * s_a + out_rgb * (1.0 - s_a);
            out_a = s_a + out_a * (1.0 - s_a);
        }
    }

    if (body_a > 0.0005) {
        out_rgb = body_rgb * body_a + out_rgb * (1.0 - body_a);
        out_a = body_a + out_a * (1.0 - body_a);
    }

    if (near_head && rim_presence > 0.005) {
        let rim_w = 1.05 * dpi;
        let rim_mask = smoothstep(-rim_w - aa_cursor, -rim_w * 0.32, d_cursor) * (1.0 - smoothstep(-aa_cursor * 0.30, aa_cursor * 0.72, d_cursor));
        let r_a = rim_mask * u.arrow_rim.a * rim_presence;
        if (r_a > 0.0005) {
            out_rgb = u.arrow_rim.rgb * r_a + out_rgb * (1.0 - r_a);
            out_a = r_a + out_a * (1.0 - r_a);
        }
    }

    out_rgb = out_rgb * master_opacity;
    out_a = clamp(out_a * master_opacity, 0.0, 1.0);
    out_rgb = clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(out_a));
    return vec4<f32>(out_rgb, out_a);
}
