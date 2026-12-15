//! Ant Design v6 `BorderBeam` luminous animated perimeter shader container (`Other`).

use std::sync::OnceLock;

use rune::{Color, El, ElementShader, ShaderSpec, ShaderUniforms, col, el};

use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;
use crate::types::{PresetColor, linear_to_srgb};

/// Semantic sub-part keys for customizing `BorderBeam`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BorderBeamPart {
    Root,
    Beam,
    Content,
}

/// Individual beam specification inside [`BorderBeam::items`] (`border-beam/demo/count.tsx`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderBeamItem {
    pub color: Color,
    pub size: Option<f32>,
}

impl BorderBeamItem {
    pub const fn new(color: Color) -> Self {
        Self { color, size: None }
    }

    pub const fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BorderBeamHoverState(bool);

const BORDER_BEAM_WGSL: &str = r#"
const PI_HALF: f32 = 1.57079632679;

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: vec4<f32>) -> f32 {
    // r: (top-right, bottom-right, top-left, bottom-left) in box coords
    let rx = select(r.zw, r.xy, p.x > 0.0);
    let rad = select(rx.x, rx.y, p.y > 0.0);
    let q = abs(p) - b + vec2<f32>(rad, rad);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - rad;
}

fn perimeter_pos(pt: vec2<f32>, w: f32, h: f32, rtl: f32, rtr: f32, rbr: f32, rbl: f32) -> vec2<f32> {
    let l0 = max(w - rtl - rtr, 0.0);
    let l1 = PI_HALF * rtr;
    let l2 = max(h - rtr - rbr, 0.0);
    let l3 = PI_HALF * rbr;
    let l4 = max(w - rbr - rbl, 0.0);
    let l5 = PI_HALF * rbl;
    let l6 = max(h - rtl - rbl, 0.0);
    let l7 = PI_HALF * rtl;
    let total = max(l0 + l1 + l2 + l3 + l4 + l5 + l6 + l7, 1.0);

    var s = 0.0;
    if (pt.x < rtl && pt.y < rtl && rtl > 0.5) {
        let ang = atan2(pt.y - rtl, pt.x - rtl); // [-PI, -PI/2]
        let a = clamp(ang + 3.14159265, 0.0, PI_HALF);
        s = l0 + l1 + l2 + l3 + l4 + l5 + l6 + rtl * a;
    } else if (pt.x > w - rtr && pt.y < rtr && rtr > 0.5) {
        let ang = atan2(pt.y - rtr, pt.x - (w - rtr)); // [-PI/2, 0]
        let a = clamp(ang + PI_HALF, 0.0, PI_HALF);
        s = l0 + rtr * a;
    } else if (pt.x > w - rbr && pt.y > h - rbr && rbr > 0.5) {
        let ang = atan2(pt.y - (h - rbr), pt.x - (w - rbr)); // [0, PI/2]
        let a = clamp(ang, 0.0, PI_HALF);
        s = l0 + l1 + l2 + rbr * a;
    } else if (pt.x < rbl && pt.y > h - rbl && rbl > 0.5) {
        let ang = atan2(pt.y - (h - rbl), pt.x - rbl); // [PI/2, PI]
        let a = clamp(ang - PI_HALF, 0.0, PI_HALF);
        s = l0 + l1 + l2 + l3 + l4 + rbl * a;
    } else {
        let d_top = pt.y;
        let d_right = w - pt.x;
        let d_bottom = h - pt.y;
        let d_left = pt.x;
        let m = min(min(d_top, d_right), min(d_bottom, d_left));
        if (m == d_top) {
            s = clamp(pt.x - rtl, 0.0, l0);
        } else if (m == d_right) {
            s = l0 + l1 + clamp(pt.y - rtr, 0.0, l2);
        } else if (m == d_bottom) {
            s = l0 + l1 + l2 + l3 + clamp((w - rbr) - pt.x, 0.0, l4);
        } else {
            s = l0 + l1 + l2 + l3 + l4 + l5 + clamp((h - rbl) - pt.y, 0.0, l6);
        }
    }
    return vec2<f32>(s, total);
}

fn sample_stop_rgb(t: f32, count: u32) -> vec3<f32> {
    let p0 = u_rune.params[2u];
    let p1 = u_rune.params[3u];
    let p2 = u_rune.params[4u];
    let stops = u_rune.params[5u];
    if (count <= 1u) { return p0.rgb; }
    let s0 = stops.x;
    let s1 = stops.y;
    let s2 = stops.z;
    if (t <= s0) { return p0.rgb; }
    if (t <= s1 || count == 2u) {
        let k = clamp((t - s0) / max(s1 - s0, 1e-4), 0.0, 1.0);
        return mix(p0.rgb, p1.rgb, k);
    }
    let k = clamp((t - s1) / max(s2 - s1, 1e-4), 0.0, 1.0);
    return mix(p1.rgb, p2.rgb, k);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let sc = max(u_rune.scale, 0.1);
    let sz = u_rune.pixel_size / sc;
    let w = sz.x;
    let h = sz.y;
    if (w < 2.0 || h < 2.0) {
        return vec4<f32>(0.0);
    }

    let line_w = u_rune.params[0u].x;
    let dur = max(u_rune.params[0u].y, 0.25);
    let delay = u_rune.params[0u].z;
    let dir = u_rune.params[0u].w; // 1.0 or -1.0

    let max_r = min(w, h) * 0.5;
    let rtl = clamp(u_rune.params[1u].x, 0.0, max_r);
    let rtr = clamp(u_rune.params[1u].y, 0.0, max_r);
    let rbr = clamp(u_rune.params[1u].z, 0.0, max_r);
    let rbl = clamp(u_rune.params[1u].w, 0.0, max_r);

    let pt = in.uv * sz;
    let sd = sd_rounded_box(pt - sz * 0.5, sz * 0.5, vec4<f32>(rtr, rbr, rtl, rbl));
    let band_dist = abs(sd + line_w * 0.5) - line_w * 0.5;
    let band_cov = clamp(0.5 - band_dist * sc, 0.0, 1.0);
    if (band_cov <= 0.001) {
        return vec4<f32>(0.0);
    }

    let arc = perimeter_pos(pt, w, h, rtl, rtr, rbr, rbl);
    let pos_s = arc.x;
    let perim = arc.y;

    let stop_count = u32(u_rune.params[5u].w + 0.5);
    let beam_count = u32(clamp(u_rune.params[6u].x + 0.5, 1.0, 4.0));
    let motion_on = u_rune.params[6u].y;
    let active_vis = u_rune.params[6u].z;
    if (active_vis <= 0.001) {
        return vec4<f32>(0.0);
    }

    let base_t = select(0.18, fract((u_rune.time - delay) / dur * dir), motion_on > 0.5);
    var acc_rgb = vec3<f32>(0.0);
    var acc_a = 0.0;

    for (var b = 0u; b < 4u; b = b + 1u) {
        if (b >= beam_count) {
            break;
        }
        let b_param = u_rune.params[7u + b];
        let b_len = clamp(b_param.w, 12.0, perim * 0.92);
        let head = fract(base_t + f32(b) / f32(beam_count)) * perim;
        let raw_delta = select(pos_s - head, head - pos_s, dir > 0.0);
        let trail = raw_delta - perim * floor(raw_delta / perim);
        if (trail <= b_len) {
            let u = 1.0 - (trail / b_len); // 0 at tail -> 1 at head
            let fade = smoothstep(0.0, 0.85, u) * smoothstep(1.0, 0.94, u);
            let col_rgb = select(b_param.rgb, sample_stop_rgb(u, stop_count), beam_count == 1u && stop_count >= 2u);
            let a = clamp(fade * band_cov * active_vis, 0.0, 1.0);
            acc_rgb = max(acc_rgb, col_rgb * a);
            acc_a = max(acc_a, a);
        }
    }

    if (acc_a <= 0.001) {
        return vec4<f32>(0.0);
    }
    return rune_from_srgb(vec4<f32>(clamp(acc_rgb / acc_a, vec3<f32>(0.0), vec3<f32>(1.0)), acc_a));
}
"#;

static BORDER_BEAM_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

#[inline]
fn srgb_rgb(c: Color) -> [f32; 3] {
    [
        linear_to_srgb(c.r).clamp(0.0, 1.0),
        linear_to_srgb(c.g).clamp(0.0, 1.0),
        linear_to_srgb(c.b).clamp(0.0, 1.0),
    ]
}

/// Decorative container rendering one or more animated luminous perimeter beams via WGSL SDF
/// arc-length tracing (Ant Design v6 `BorderBeam`).
pub struct BorderBeam {
    key: Option<String>,
    color_stops: Vec<(f32, Color)>,
    items: Vec<BorderBeamItem>,
    count: usize,
    size: f32,
    border_width: f32,
    duration: f64,
    delay: f64,
    reverse: bool,
    hover_only: bool,
    outset: f32,
    radii: Option<[f32; 4]>,
    child: El,
    parts: PartModifiers<BorderBeamPart>,
}

impl BorderBeam {
    pub fn new(child: El) -> Self {
        Self {
            key: None,
            color_stops: Vec::new(),
            items: Vec::new(),
            count: 1,
            size: 100.0,
            border_width: 1.5,
            duration: 6.0,
            delay: 0.0,
            reverse: false,
            hover_only: false,
            outset: 0.0,
            radii: None,
            child,
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn colors(mut self, from: Color, to: Color) -> Self {
        self.color_stops = vec![(0.0, Color::TRANSPARENT), (0.45, from), (1.0, to)];
        self
    }

    /// Multi-stop gradient stops (`(t_in_0_1, Color)`, matching `border-beam/demo/customized-color.tsx`).
    pub fn color_stops(mut self, stops: impl Into<Vec<(f32, Color)>>) -> Self {
        self.color_stops = stops.into();
        self
    }

    /// Number of evenly spaced perimeter beams (`border-beam/demo/count.tsx`).
    pub fn count(mut self, count: usize) -> Self {
        self.count = count.clamp(1, 4);
        self
    }

    /// Per-beam colors & arc lengths (`border-beam/demo/count.tsx`).
    pub fn items(mut self, items: impl Into<Vec<BorderBeamItem>>) -> Self {
        self.items = items.into();
        self
    }

    /// Visible perimeter arc length in logical pixels (default `100.0`, `border-beam/demo/size.tsx`).
    pub fn size(mut self, px: f32) -> Self {
        self.size = px.max(12.0);
        self
    }

    pub fn border_width(mut self, width: f32) -> Self {
        self.border_width = width.max(0.5);
        self
    }

    /// Ant Design v6 alias for [`Self::border_width`] (`border-beam/demo/line-width.tsx`).
    pub fn line_width(mut self, width: f32) -> Self {
        self.border_width = width.max(0.5);
        self
    }

    pub fn duration(mut self, secs: f64) -> Self {
        self.duration = secs.max(0.5);
        self
    }

    pub fn delay(mut self, secs: f64) -> Self {
        self.delay = secs;
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Only activates and reveals the beam while hovered (resting at 0 FPS otherwise).
    pub fn hover_only(mut self, hover_only: bool) -> Self {
        self.hover_only = hover_only;
        self
    }

    pub fn outset(mut self, px: f32) -> Self {
        self.outset = px;
        self
    }

    pub fn radius(mut self, r: f32) -> Self {
        self.radii = Some([r; 4]);
        self
    }

    /// Non-uniform `[top_left, top_right, bottom_right, bottom_left]` radii (`non-uniform-radius.tsx`).
    pub fn radii(mut self, radii: [f32; 4]) -> Self {
        self.radii = Some(radii);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<BorderBeamPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn map_part(
        mut self,
        part: BorderBeamPart,
        f: impl Fn(El, &AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let key_str = self.key.clone().unwrap_or_else(|| "border-beam".to_owned());
        let is_hovered = if self.hover_only {
            store
                .get::<BorderBeamHoverState>(scope, &key_str)
                .is_some_and(|h| h.0)
        } else {
            true
        };
        let active_clock = theme.motion && (!self.hover_only || is_hovered);
        let active_vis = if !self.hover_only || is_hovered { 1.0 } else { 0.0 };

        let radii = self.radii.unwrap_or([theme.border_radius_lg; 4]);
        let def_stops = vec![
            (0.0, theme.info.hover),
            (0.5, theme.primary.base),
            (1.0, theme.preset(PresetColor::Purple).base),
        ];
        let stops = if self.color_stops.is_empty() {
            &def_stops
        } else {
            &self.color_stops
        };
        let s0 = stops.first().copied().unwrap_or((0.0, theme.primary.base));
        let s1 = stops.get(1).copied().unwrap_or((0.5, theme.primary.hover));
        let s2 = stops.last().copied().unwrap_or((1.0, theme.primary.active));
        let c0 = srgb_rgb(s0.1);
        let c1 = srgb_rgb(s1.1);
        let c2 = srgb_rgb(s2.1);

        let effective_items: Vec<BorderBeamItem> = if !self.items.is_empty() {
            self.items.into_iter().take(4).collect()
        } else {
            let n = self.count.clamp(1, 4);
            (0..n)
                .map(|i| {
                    let col = if i % 2 == 0 { s1.1 } else { s2.1 };
                    BorderBeamItem::new(col).size(self.size)
                })
                .collect()
        };
        let beam_count = effective_items.len().max(1);

        let mut uniforms = ShaderUniforms::new()
            .vec4([
                self.border_width,
                self.duration as f32,
                self.delay as f32,
                if self.reverse { -1.0 } else { 1.0 },
            ])
            .vec4(radii)
            .vec4([c0[0], c0[1], c0[2], 1.0])
            .vec4([c1[0], c1[1], c1[2], 1.0])
            .vec4([c2[0], c2[1], c2[2], 1.0])
            .vec4([s0.0, s1.0, s2.0, stops.len().min(3) as f32])
            .vec4([
                beam_count as f32,
                if theme.motion { 1.0 } else { 0.0 },
                active_vis,
                0.0,
            ]);

        for b_idx in 0..4 {
            let item = effective_items
                .get(b_idx)
                .copied()
                .unwrap_or_else(|| BorderBeamItem::new(theme.primary.base).size(self.size));
            let rgb = srgb_rgb(item.color);
            uniforms = uniforms.vec4([rgb[0], rgb[1], rgb[2], item.size.unwrap_or(self.size)]);
        }

        let spec = BORDER_BEAM_SHADER
            .get_or_init(|| ShaderSpec::new(BORDER_BEAM_WGSL))
            .clone();
        let pad_out = -self.outset;
        let beam_overlay = el()
            .pin(Some(pad_out), Some(pad_out), Some(pad_out), Some(pad_out))
            .inert()
            .a11y_hidden()
            .shader(
                ElementShader::new(spec)
                    .uniforms(uniforms)
                    .clock(active_clock),
            );
        let beam_overlay = self.parts.apply_part(BorderBeamPart::Beam, beam_overlay, theme);

        let content = self
            .parts
            .apply_part(BorderBeamPart::Content, self.child, theme);
        let mut root = col()
            .key(key_str.clone())
            .w_full()
            .min_w(0.0)
            .corners(radii)
            .child(content)
            .child(beam_overlay);
        if self.hover_only {
            let st_h = store.clone();
            let sc_h = scope.to_owned();
            root = root.on_hover_change_any(move |hovered, tx| {
                tx.instant();
                st_h.set(&sc_h, &key_str, BorderBeamHoverState(hovered));
            });
        }
        self.parts.apply_part(BorderBeamPart::Root, root, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, el, text};

    use super::*;
    use crate::theme::ConfigProvider;

    #[test]
    fn border_beam_respects_theme_motion_via_ui_ctx() {
        fn view(motion: &bool, _: &mut Cx<bool>) -> El {
            let theme = ConfigProvider::new().motion(*motion).resolve();
            let cx = UiCtx::standalone(&theme);
            el().w(240.0).h(120.0).child(
                BorderBeam::new(text("Luminous panel").key("beam-child"))
                    .key("beam-box")
                    .border_width(2.0)
                    .build(&cx),
            )
        }

        let mut rt_static = Runtime::new(false, view, (240.0, 120.0), Env::new(true, 1.0));
        rt_static.frame(0.0);
        assert!(rt_static.elements().iter().any(|e| e.key.as_deref() == Some("beam-box")));
        assert!(!rt_static.frame(0.05), "motion=false BorderBeam must rest at 0 FPS");
    }
}
