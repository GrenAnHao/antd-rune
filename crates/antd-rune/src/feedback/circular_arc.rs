//! Analytic 4× RGSS supersampled WGSL shader for circular arcs (`Progress`, `Spin`, `Steps`,
//! `FloatButton::progress`), eliminating polyline facet notches and overlapping round-cap knots.

use std::sync::OnceLock;

use rune::{Color, ElementShader, El, ShaderSpec, ShaderUniforms, el};

use crate::types::{linear_to_srgb, mix};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ArcCap {
    #[default]
    Round = 0,
    Butt = 1,
    Square = 2,
}

#[derive(Clone, Debug)]
pub(crate) struct CircularArcSpec {
    pub size: f32,
    pub stroke_width: f32,
    pub start_rad: f32,
    pub sweep_rad: f32,
    pub frac: f32,
    pub success_frac: Option<f32>,
    pub cap: ArcCap,
    pub steps: Option<usize>,
    pub trail_color: Color,
    pub active_color: Color,
    pub success_color: Color,
    pub gradient_stops: Option<Vec<(f32, Color)>>,
}

const CIRCULAR_ARC_WGSL: &str = r#"
const TAU: f32 = 6.28318530718;

fn sd_arc(sp: vec2<f32>, rad: f32, hw: f32, start_a: f32, span_a: f32, cap: u32) -> f32 {
    if (span_a <= 1e-4) {
        return 1e6;
    }
    let r = length(sp);
    let d_ring = abs(r - rad) - hw;
    if (span_a >= 6.2830) {
        return d_ring;
    }
    let half_span = span_a * 0.5;
    let mid = start_a + half_span;
    let cm = cos(mid);
    let sm = sin(mid);
    let q = vec2<f32>(sp.x * cm + sp.y * sm, abs(-sp.x * sm + sp.y * cm));
    let theta = atan2(q.y, q.x);
    let ed = vec2<f32>(cos(half_span), sin(half_span));
    let ep = ed * rad;

    if (cap == 0u) {
        if (theta <= half_span) {
            return d_ring;
        }
        return length(q - ep) - hw;
    }

    let u = clamp(dot(q, ed), max(rad - hw, 0.0), rad + hw);
    let d_cap = length(q - ed * u);
    var d_butt = d_cap;
    if (theta <= half_span) {
        if (d_ring <= 0.0) {
            d_butt = max(d_ring, -d_cap);
        } else {
            d_butt = d_ring;
        }
    }
    if (cap == 1u) {
        return d_butt;
    }

    // Square cap: extend tangential box [0, hw] x [-hw, hw] past ep along t_dir = (-ed.y, ed.x).
    let b = q - ep;
    let px = dot(b, ed);
    let py = dot(b, vec2<f32>(-ed.y, ed.x));
    let bc = vec2<f32>(abs(px) - hw, abs(py - hw * 0.5) - hw * 0.5);
    let d_sq = min(max(bc.x, bc.y), 0.0) + length(max(bc, vec2<f32>(0.0)));
    return min(d_butt, d_sq);
}

fn grad_color_at(idx: u32) -> vec4<f32> {
    switch (idx) {
        case 0u: { return u_rune.params[6u]; }
        case 1u: { return u_rune.params[7u]; }
        case 2u: { return u_rune.params[8u]; }
        case 3u: { return u_rune.params[9u]; }
        case 4u: { return u_rune.params[10u]; }
        default: { return u_rune.params[11u]; }
    }
}

fn grad_pos_at(idx: u32) -> f32 {
    switch (idx) {
        case 0u: { return u_rune.params[12u].x; }
        case 1u: { return u_rune.params[12u].y; }
        case 2u: { return u_rune.params[12u].z; }
        case 3u: { return u_rune.params[12u].w; }
        case 4u: { return u_rune.params[13u].x; }
        default: { return u_rune.params[13u].y; }
    }
}

fn sample_gradient(t_raw: f32, count: u32) -> vec4<f32> {
    let t = clamp(t_raw, 0.0, 1.0);
    if (count < 2u) {
        return u_rune.params[3u];
    }
    let last = count - 1u;
    if (t <= grad_pos_at(0u)) {
        return grad_color_at(0u);
    }
    for (var i = 0u; i < 5u; i = i + 1u) {
        if (i >= last) {
            break;
        }
        let p0 = grad_pos_at(i);
        let p1 = grad_pos_at(i + 1u);
        if (t <= p1) {
            let span = p1 - p0;
            let k = select(1.0, (t - p0) / span, abs(span) > 1e-5);
            return mix(grad_color_at(i), grad_color_at(i + 1u), clamp(k, 0.0, 1.0));
        }
    }
    return grad_color_at(last);
}

fn wrap_rel(sp: vec2<f32>, start_a: f32) -> f32 {
    let rel = atan2(sp.y, sp.x) - start_a;
    return rel - TAU * floor(rel / TAU);
}

fn blend_over(dst_rgb: vec3<f32>, dst_a: f32, src_srgb: vec4<f32>, cov: f32) -> vec4<f32> {
    let a = clamp(src_srgb.a * cov, 0.0, 1.0);
    if (a <= 0.0) {
        return vec4<f32>(dst_rgb, dst_a);
    }
    let out_rgb = src_srgb.rgb * a + dst_rgb * (1.0 - a);
    let out_a = a + dst_a * (1.0 - a);
    return vec4<f32>(out_rgb, out_a);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let sc = max(u_rune.scale, 0.1);
    let rad = u_rune.params[0u].x * sc;
    let hw = u_rune.params[0u].y * 0.5 * sc;
    let start_rad = u_rune.params[0u].z;
    let sweep_rad = u_rune.params[0u].w;

    let frac = clamp(u_rune.params[1u].x, 0.0, 1.0);
    let succ_frac = clamp(u_rune.params[1u].y, 0.0, 1.0);
    let cap_mode = u32(u_rune.params[1u].z + 0.5);
    let steps_f = u_rune.params[1u].w;

    let trail_c = u_rune.params[2u];
    let active_c = u_rune.params[3u];
    let success_c = u_rune.params[4u];

    let grad_count = u32(u_rune.params[5u].x + 0.5);
    let step_gap_frac = u_rune.params[5u].y;
    let step_filled = u_rune.params[5u].z;

    let p = (in.uv - vec2<f32>(0.5, 0.5)) * u_rune.pixel_size;

    // Quick bounding-ring reject outside outer/inner AA apron to skip RGSS work for empty pixels.
    let pr = length(p);
    if (pr > rad + hw + 2.0 || pr < max(rad - hw - 2.0, 0.0)) {
        return vec4<f32>(0.0);
    }

    var acc_rgb = vec3<f32>(0.0);
    var acc_a = 0.0;

    // 4x Rotated Grid Supersampling (RGSS) for razor-smooth circular edges.
    for (var s = 0u; s < 4u; s = s + 1u) {
        var off = vec2<f32>(-0.125, 0.375);
        if (s == 0u) { off = vec2<f32>(-0.375, -0.125); }
        else if (s == 1u) { off = vec2<f32>(0.125, -0.375); }
        else if (s == 2u) { off = vec2<f32>(0.375, 0.125); }
        let sp = p + off;

        var layer = vec4<f32>(0.0);
        if (steps_f >= 1.5) {
            let n_steps = i32(steps_f + 0.5);
            let step_span = sweep_rad / steps_f;
            let gap_ang = step_gap_frac * sweep_rad;
            let s_len = max(step_span - gap_ang, 0.005);
            let full_circle = sweep_rad >= 6.2830;

            var rel = wrap_rel(sp, start_rad);
            if (rel > sweep_rad) {
                rel = select(sweep_rad, 0.0, (TAU - rel) < (rel - sweep_rad));
            }
            let base_idx = i32(floor(rel / step_span));
            var best_d = 1e6;
            var best_k = 0;
            for (var d_k = -1; d_k <= 1; d_k = d_k + 1) {
                var k = base_idx + d_k;
                if (full_circle) {
                    k = ((k % n_steps) + n_steps) % n_steps;
                } else {
                    k = clamp(k, 0, n_steps - 1);
                }
                let s0 = start_rad + f32(k) * step_span + gap_ang * 0.5;
                let d_step = sd_arc(sp, rad, hw, s0, s_len, 1u);
                if (d_step < best_d) {
                    best_d = d_step;
                    best_k = k;
                }
            }
            let cov = clamp(0.5 - best_d * 1.5, 0.0, 1.0);
            if (cov > 0.0) {
                var sc_col = trail_c;
                if (f32(best_k) < step_filled) {
                    if (grad_count >= 2u) {
                        sc_col = sample_gradient((f32(best_k) + 0.5) / steps_f, grad_count);
                    } else {
                        sc_col = active_c;
                    }
                }
                layer = blend_over(layer.rgb, layer.a, sc_col, cov);
            }
        } else {
            let d_trail = sd_arc(sp, rad, hw, start_rad, sweep_rad, cap_mode);
            let cov_trail = clamp(0.5 - d_trail * 1.5, 0.0, 1.0);
            layer = blend_over(layer.rgb, layer.a, trail_c, cov_trail);

            let active_span = sweep_rad * frac;
            if (frac > 0.002) {
                let d_act = sd_arc(sp, rad, hw, start_rad, active_span, cap_mode);
                let cov_act = clamp(0.5 - d_act * 1.5, 0.0, 1.0);
                if (cov_act > 0.0) {
                    var fill_c = active_c;
                    if (grad_count >= 2u) {
                        var rel = wrap_rel(sp, start_rad);
                        if (rel > active_span) {
                            rel = select(active_span, 0.0, (TAU - rel) < (rel - active_span));
                        }
                        fill_c = sample_gradient(rel / max(active_span, 1e-4), grad_count);
                    }
                    layer = blend_over(layer.rgb, layer.a, fill_c, cov_act);
                }
            }

            let succ_span = sweep_rad * succ_frac;
            if (succ_frac > 0.002) {
                let d_succ = sd_arc(sp, rad, hw, start_rad, succ_span, cap_mode);
                let cov_succ = clamp(0.5 - d_succ * 1.5, 0.0, 1.0);
                layer = blend_over(layer.rgb, layer.a, success_c, cov_succ);
            }
        }

        acc_rgb = acc_rgb + layer.rgb;
        acc_a = acc_a + layer.a;
    }

    let avg_a = acc_a * 0.25;
    if (avg_a <= 1e-5) {
        return vec4<f32>(0.0);
    }
    let straight_rgb = clamp((acc_rgb * 0.25) / avg_a, vec3<f32>(0.0), vec3<f32>(1.0));
    return rune_from_srgb(vec4<f32>(straight_rgb, avg_a));
}
"#;

static CIRCULAR_ARC_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

fn shader_spec() -> ShaderSpec {
    CIRCULAR_ARC_SHADER
        .get_or_init(|| ShaderSpec::new(CIRCULAR_ARC_WGSL))
        .clone()
}

#[inline]
fn color_to_srgb_vec4(c: Color) -> [f32; 4] {
    [
        linear_to_srgb(c.r),
        linear_to_srgb(c.g),
        linear_to_srgb(c.b),
        c.a.clamp(0.0, 1.0),
    ]
}

fn sample_stops_linear_srgb(stops: &[(f32, Color)], t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    if stops.is_empty() {
        return Color::WHITE;
    }
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for win in stops.windows(2) {
        let (p0, c0) = win[0];
        let (p1, c1) = win[1];
        if t <= p1 {
            let local = if (p1 - p0).abs() < 1e-5 {
                1.0
            } else {
                (t - p0) / (p1 - p0)
            };
            return mix(c1, c0, local);
        }
    }
    stops.last().map_or(Color::WHITE, |s| s.1)
}

fn pack_gradient_stops(stops: Option<&[(f32, Color)]>) -> (usize, [[f32; 4]; 6], [f32; 6]) {
    let mut colors = [[0.0; 4]; 6];
    let mut pos = [1.0; 6];
    let Some(raw) = stops else {
        return (0, colors, pos);
    };
    if raw.len() < 2 {
        return (0, colors, pos);
    }
    if raw.len() <= 6 {
        for (i, &(p, c)) in raw.iter().enumerate() {
            colors[i] = color_to_srgb_vec4(c);
            pos[i] = p.clamp(0.0, 1.0);
        }
        return (raw.len(), colors, pos);
    }
    for i in 0..6 {
        let t = i as f32 / 5.0;
        colors[i] = color_to_srgb_vec4(sample_stops_linear_srgb(raw, t));
        pos[i] = t;
    }
    (6, colors, pos)
}

/// Renders an antialiased 4× RGSS WGSL circular arc / progress / dashboard / stepped ring.
pub(crate) fn build_circular_arc(spec: CircularArcSpec) -> El {
    let sz = spec.size.max(8.0);
    let sw = spec.stroke_width.clamp(1.0, sz * 0.45);
    let margin = if sz >= 28.0 { 1.0 } else { 0.75 };
    let rad_pt = (sz * 0.5 - sw * 0.5 - margin).max(2.0);
    let frac = spec.frac.clamp(0.0, 1.0);
    let succ_frac = spec.success_frac.map_or(0.0, |v| v.clamp(0.0, 1.0));
    let (steps_f, step_gap_frac, step_filled) = match spec.steps {
        Some(n) if n >= 2 => {
            let n_f = n as f32;
            let sweep_deg = spec.sweep_rad.to_degrees().max(1.0);
            let gap_frac = (4.0 / sweep_deg).min(0.45 / n_f);
            let filled = ((frac * n_f).round() as usize).min(n);
            (n_f, gap_frac, filled as f32)
        }
        _ => (0.0, 0.0, 0.0),
    };
    let (grad_count, grad_colors, grad_pos) = pack_gradient_stops(spec.gradient_stops.as_deref());

    let mut uniforms = ShaderUniforms::new()
        .vec4([rad_pt, sw, spec.start_rad, spec.sweep_rad])
        .vec4([frac, succ_frac, spec.cap as u32 as f32, steps_f])
        .vec4(color_to_srgb_vec4(spec.trail_color))
        .vec4(color_to_srgb_vec4(spec.active_color))
        .vec4(color_to_srgb_vec4(spec.success_color))
        .vec4([grad_count as f32, step_gap_frac, step_filled, 0.0]);
    for c in grad_colors {
        uniforms = uniforms.vec4(c);
    }
    uniforms = uniforms
        .vec4([grad_pos[0], grad_pos[1], grad_pos[2], grad_pos[3]])
        .vec4([grad_pos[4], grad_pos[5], 0.0, 0.0]);

    el().w(sz)
        .h(sz)
        .inert()
        .shader(ElementShader::new(shader_spec()).uniforms(uniforms))
}
