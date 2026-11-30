struct KeycapInstance {
    // [left, top, width, height] in output framebuffer pixels
    rect: vec4<f32>,
    // [outer_radius, top_inset_x, top_inset_top, top_inset_bottom]
    bevel: vec4<f32>,
    // [opacity, led_indicator (0 or 1), dish_strength, underglow_strength]
    params: vec4<f32>,
    // [viewport_min_x, viewport_max_x, left_fade_width, border_width]
    clip_info: vec4<f32>,
    skirt_top: vec4<f32>,
    skirt_bottom: vec4<f32>,
    top_center: vec4<f32>,
    top_edge: vec4<f32>,
    border_color: vec4<f32>,
    glow_color: vec4<f32>,
};

struct KeycapBatch {
    // [output_width, output_height, count, 0]
    screen: vec4<f32>,
    items: array<KeycapInstance, 24>,
};

@group(0) @binding(0) var<uniform> batch: KeycapBatch;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) idx: u32,
};

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_index: u32,
    @builtin(instance_index) instance_index: u32,
) -> VertexOutput {
    let item = batch.items[instance_index];
    // Expand quad generously for soft drop shadow & underglow
    let pad_x = max(18.0, item.rect.z * 0.35);
    let pad_top = max(14.0, item.rect.w * 0.25);
    let pad_bottom = max(28.0, item.rect.w * 0.55);

    let x0 = item.rect.x - pad_x;
    let y0 = item.rect.y - pad_top;
    let x1 = item.rect.x + item.rect.z + pad_x;
    let y1 = item.rect.y + item.rect.w + pad_bottom;

    var corners = array<vec2<f32>, 6>(
        vec2<f32>(x0, y0),
        vec2<f32>(x1, y0),
        vec2<f32>(x0, y1),
        vec2<f32>(x0, y1),
        vec2<f32>(x1, y0),
        vec2<f32>(x1, y1),
    );

    let px = corners[vertex_index];
    let ndc_x = (px.x / max(batch.screen.x, 1.0)) * 2.0 - 1.0;
    let ndc_y = 1.0 - (px.y / max(batch.screen.y, 1.0)) * 2.0;

    var out: VertexOutput;
    out.position = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    out.idx = instance_index;
    return out;
}

fn rounded_box_sdf(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let r = min(radius, min(half_size.x, half_size.y));
    let q = abs(p) - (half_size - vec2<f32>(r));
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn blend_over(dst: vec4<f32>, src: vec4<f32>) -> vec4<f32> {
    let out_a = src.a + dst.a * (1.0 - src.a);
    if out_a <= 0.0001 {
        return vec4<f32>(0.0);
    }
    let out_rgb = (src.rgb * src.a + dst.rgb * dst.a * (1.0 - src.a)) / out_a;
    return vec4<f32>(out_rgb, out_a);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let item = batch.items[in.idx];
    let opacity = item.params.x;
    if opacity <= 0.001 {
        discard;
    }

    // Conveyor horizontal viewport mask (smooth left-edge exit fade!)
    let vp_min = item.clip_info.x;
    let vp_max = item.clip_info.y;
    let fade_w = item.clip_info.z;
    var mask = 1.0;
    if fade_w > 0.5 {
        let left_m = smoothstep(vp_min, vp_min + fade_w, in.position.x);
        let right_m = 1.0 - smoothstep(vp_max - fade_w * 0.28, vp_max, in.position.x);
        mask = left_m * right_m;
    }
    if mask <= 0.001 {
        discard;
    }

    let rect_min = item.rect.xy;
    let rect_size = item.rect.zw;
    let center = rect_min + rect_size * 0.5;
    let half_size = rect_size * 0.5;
    let local = in.position.xy - center;
    let radius = item.bevel.x;

    var color = vec4<f32>(0.0);

    // 1. Soft tactile drop shadow beneath the keycap
    let shadow_offset = vec2<f32>(0.0, rect_size.y * 0.16);
    let shadow_d = rounded_box_sdf(local - shadow_offset, half_size * 0.96, radius);
    let shadow_blur = max(6.0, rect_size.y * 0.24);
    let shadow_alpha = (1.0 - smoothstep(-shadow_blur * 0.2, shadow_blur, shadow_d)) * 0.34;
    if shadow_alpha > 0.001 {
        color = blend_over(color, vec4<f32>(0.0, 0.0, 0.0, shadow_alpha));
    }

    // 2. Optional ambient underglow (smoked translucent RGB mechanical preset)
    let glow_strength = item.params.w;
    if glow_strength > 0.01 {
        let glow_d = rounded_box_sdf(local - vec2<f32>(0.0, rect_size.y * 0.05), half_size, radius);
        let glow_blur = max(8.0, rect_size.y * 0.32);
        let glow_a = (1.0 - smoothstep(-2.0, glow_blur, glow_d)) * glow_strength * item.glow_color.a;
        if glow_a > 0.001 {
            color = blend_over(color, vec4<f32>(item.glow_color.rgb, glow_a));
        }
    }

    // 3. Outer 3D keycap skirt / bevel housing
    let outer_d = rounded_box_sdf(local, half_size, radius);
    let outer_aa = 1.0 - smoothstep(-0.75, 0.75, outer_d);
    if outer_aa > 0.001 {
        let vy = clamp((in.position.y - rect_min.y) / max(rect_size.y, 1.0), 0.0, 1.0);
        let skirt_col = mix(item.skirt_top, item.skirt_bottom, pow(vy, 0.85));
        color = blend_over(color, vec4<f32>(skirt_col.rgb, skirt_col.a * outer_aa));

        // Top rim specular highlight along upper edge of skirt
        let top_rim = (1.0 - smoothstep(0.0, 2.2, abs(outer_d + 1.0))) * (1.0 - smoothstep(0.0, 0.28, vy));
        if top_rim > 0.001 {
            color = blend_over(color, vec4<f32>(1.0, 1.0, 1.0, top_rim * 0.32 * outer_aa));
        }

        // Bottom inner glow for translucent smoked mechanical keycap
        if glow_strength > 0.01 {
            let bot_glow = smoothstep(0.55, 1.0, vy) * glow_strength * 0.45 * outer_aa;
            color = blend_over(color, vec4<f32>(item.glow_color.rgb, bot_glow));
        }
    }

    // 4. Sculpted inner keycap top face (concave dish lighting)
    let inset_x = item.bevel.y;
    let inset_top = item.bevel.z;
    let inset_bot = item.bevel.w;
    let top_min = vec2<f32>(rect_min.x + inset_x, rect_min.y + inset_top);
    let top_size = max(
        vec2<f32>(rect_size.x - inset_x * 2.0, rect_size.y - inset_top - inset_bot),
        vec2<f32>(2.0, 2.0),
    );
    let top_center_px = top_min + top_size * 0.5;
    let top_half = top_size * 0.5;
    let top_local = in.position.xy - top_center_px;
    let top_radius = max(2.0, radius - max(inset_x, inset_top) * 0.65);
    let top_d = rounded_box_sdf(top_local, top_half, top_radius);
    let top_aa = 1.0 - smoothstep(-0.7, 0.7, top_d);

    if top_aa > 0.001 {
        let norm_p = top_local / max(top_half, vec2<f32>(1.0));
        let radial = clamp(length(norm_p * vec2<f32>(0.85, 1.05)), 0.0, 1.0);
        let top_vy = clamp((in.position.y - top_min.y) / max(top_size.y, 1.0), 0.0, 1.0);
        let dish_mix = mix(top_vy, radial * radial, clamp(item.params.z, 0.0, 1.0));
        let face_col = mix(item.top_center, item.top_edge, dish_mix);
        color = blend_over(color, vec4<f32>(face_col.rgb, face_col.a * top_aa));

        // Crisp upper specular bevel on top face
        let face_hi = (1.0 - smoothstep(0.0, 1.8, abs(top_d + 0.8))) * (1.0 - smoothstep(0.0, 0.35, top_vy));
        if face_hi > 0.001 {
            color = blend_over(color, vec4<f32>(1.0, 1.0, 1.0, face_hi * 0.38 * top_aa));
        }

        // Optional Leica vermilion indicator dot in top-right of modifier/accent keycaps
        if item.params.y > 0.5 {
            let dot_r = max(1.8, rect_size.y * 0.048);
            let dot_pos = vec2<f32>(top_min.x + top_size.x - dot_r * 2.4, top_min.y + dot_r * 2.4);
            let dd = length(in.position.xy - dot_pos);
            let dot_halo = (1.0 - smoothstep(dot_r * 0.5, dot_r * 2.8, dd)) * 0.45;
            let dot_core = 1.0 - smoothstep(dot_r - 0.5, dot_r + 0.5, dd);
            if dot_halo > 0.001 {
                color = blend_over(color, vec4<f32>(0.92, 0.28, 0.22, dot_halo * top_aa));
            }
            if dot_core > 0.001 {
                color = blend_over(color, vec4<f32>(0.96, 0.34, 0.26, dot_core * top_aa));
            }
        }
    }

    // 5. Crisp outer rim border
    let bw = max(1.0, item.clip_info.w);
    let border_aa = (1.0 - smoothstep(-0.6, 0.6, abs(outer_d + bw * 0.5) - bw * 0.5)) * outer_aa;
    if border_aa > 0.001 && item.border_color.a > 0.001 {
        color = blend_over(color, vec4<f32>(item.border_color.rgb, item.border_color.a * border_aa));
    }

    return vec4<f32>(color.rgb, color.a * opacity * mask);
}
