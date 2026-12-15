//! Semantic part identifiers, spotlight gap geometry, custom render slots, target probes,
//! and WGSL SDF rounded-rect cutout backdrop shader for [`Tour`](super::Tour).

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;

use rune::{Align, Color, El, ElementShader, Live, ShaderSpec, ShaderUniforms, Side, Tx, el};

use crate::context::UiCtx;
use crate::store::WidgetStore;
use crate::types::linear_to_srgb;

/// Semantic part identifiers for `Tour` styling overrides via `PartModifiers<TourPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TourPart {
    Root,
    Mask,
    Spotlight,
    Card,
    Cover,
    Header,
    Title,
    CloseButton,
    Description,
    Footer,
    Indicators,
    Actions,
}

/// Spotlight padding (`offset_x`, `offset_y`) and corner radius around a `Tour` target (`gap` prop).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TourGap {
    pub offset_x: f32,
    pub offset_y: f32,
    pub radius: f32,
}

impl Default for TourGap {
    fn default() -> Self {
        Self {
            offset_x: 6.0,
            offset_y: 6.0,
            radius: 2.0,
        }
    }
}

impl TourGap {
    /// Creates uniform horizontal & vertical padding with default `2.0px` corner radius.
    pub fn uniform(offset: f32) -> Self {
        Self {
            offset_x: offset.max(0.0),
            offset_y: offset.max(0.0),
            radius: 2.0,
        }
    }

    /// Sets uniform horizontal and vertical spotlight offset in points.
    pub fn offset(mut self, offset: f32) -> Self {
        let v = offset.max(0.0);
        self.offset_x = v;
        self.offset_y = v;
        self
    }

    /// Sets independent `[offset_x, offset_y]` spotlight padding around the target.
    pub fn offset_xy(mut self, offset_x: f32, offset_y: f32) -> Self {
        self.offset_x = offset_x.max(0.0);
        self.offset_y = offset_y.max(0.0);
        self
    }

    /// Sets corner radius of the spotlight hole in points.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.max(0.0);
        self
    }
}

/// Context passed into `Tour::actions_render` (`actionsRender(originNode, { current, total })`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionsRenderInfo {
    pub current: usize,
    pub total: usize,
}

pub(crate) type ActionsRenderFn = Rc<dyn Fn(El, &ActionsRenderInfo, &UiCtx) -> El>;
pub(crate) type IndicatorsRenderFn = Rc<dyn Fn(usize, usize, &UiCtx) -> El>;

#[derive(Clone, Debug)]
pub(crate) struct TourUiState {
    pub(crate) current: Option<usize>,
    pub(crate) open: Option<bool>,
    pub(crate) tl: HashMap<String, [f32; 2]>,
    pub(crate) br: HashMap<String, [f32; 2]>,
    pub(crate) was_open: bool,
    pub(crate) had_spotlight: bool,
    pub(crate) live_hole: Live<[f32; 4]>,
}

impl Default for TourUiState {
    fn default() -> Self {
        Self {
            current: None,
            open: None,
            tl: HashMap::new(),
            br: HashMap::new(),
            was_open: false,
            had_spotlight: false,
            live_hole: Live::new([0.0; 4]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TourBoundRect(pub(crate) [f32; 4]);

pub(crate) fn target_store_key(target: &str) -> String {
    format!("__antd_tour_target/{target}")
}

pub(crate) fn resolve_target_rect(
    store: &WidgetStore,
    scope: &str,
    ui: &TourUiState,
    target: &str,
) -> Option<[f32; 4]> {
    if let Some(bound) = store.get::<TourBoundRect>(scope, &target_store_key(target)) {
        let r = bound.0;
        if r[2] > 0.5 && r[3] > 0.5 {
            return Some(r);
        }
    }
    let tl = ui.tl.get(target)?;
    let br = ui.br.get(target)?;
    let w = br[0] - tl[0];
    let h = br[1] - tl[1];
    (w > 0.5 && h > 0.5).then_some([tl[0], tl[1], w, h])
}

pub(crate) fn push_target_probes(
    cx: &UiCtx,
    tour_key: &str,
    targets: &[String],
) {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let bound_prefix_check = |t: &str| store.contains::<TourBoundRect>(&scope, &target_store_key(t));

    for target in targets {
        if bound_prefix_check(target) {
            continue;
        }
        let k_tl = tour_key.to_owned();
        let t_tl = target.clone();
        let st_tl = store.clone();
        let sc_tl = scope.clone();
        let probe_tl = el()
            .key(format!("{tour_key}/probe-tl-{target}"))
            .w(0.0)
            .h(0.0)
            .inert()
            .anchored(target.clone(), Side::Top, Align::Start, 0.0)
            .anchored_margin(0.0)
            .on_layout_any(move |rect, tx| {
                let mut changed = false;
                st_tl.update(&sc_tl, &k_tl, TourUiState::default, |st| {
                    let prev = st.tl.get(&t_tl).copied();
                    let next = [rect[0], rect[1]];
                    if prev.is_none_or(|p| (p[0] - next[0]).abs() > 0.5 || (p[1] - next[1]).abs() > 0.5) {
                        st.tl.insert(t_tl.clone(), next);
                        changed = true;
                    }
                });
                if changed {
                    tx.instant();
                } else {
                    tx.live_only();
                }
            });

        let k_br = tour_key.to_owned();
        let t_br = target.clone();
        let st_br = store.clone();
        let sc_br = scope.clone();
        let probe_br = el()
            .key(format!("{tour_key}/probe-br-{target}"))
            .w(0.0)
            .h(0.0)
            .inert()
            .anchored(target.clone(), Side::Bottom, Align::End, 0.0)
            .anchored_margin(0.0)
            .on_layout_any(move |rect, tx| {
                let mut changed = false;
                st_br.update(&sc_br, &k_br, TourUiState::default, |st| {
                    let prev = st.br.get(&t_br).copied();
                    let next = [rect[0], rect[1]];
                    if prev.is_none_or(|p| (p[0] - next[0]).abs() > 0.5 || (p[1] - next[1]).abs() > 0.5) {
                        st.br.insert(t_br.clone(), next);
                        changed = true;
                    }
                });
                if changed {
                    tx.instant();
                } else {
                    tx.live_only();
                }
            });

        cx.push_popup(probe_tl);
        cx.push_popup(probe_br);
    }
}

const TOUR_CUTOUT_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let sc = max(u_rune.scale, 0.1);
    let hole = u_rune.params[0u];
    let mask_c = u_rune.params[1u];
    let radius = max(u_rune.params[2u].x, 0.0);

    var cov = 1.0;
    if (hole.z > 0.5 && hole.w > 0.5) {
        let pt = in.uv * (u_rune.pixel_size / sc);
        let half = hole.zw * 0.5;
        let center = hole.xy + half;
        let r = min(radius, min(half.x, half.y));
        let q = abs(pt - center) - half + vec2<f32>(r, r);
        let sd = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
        cov = clamp(0.5 + sd * sc, 0.0, 1.0);
    }

    let out_a = clamp(mask_c.a * cov, 0.0, 1.0);
    if (out_a <= 1e-5) {
        return vec4<f32>(0.0);
    }
    return rune_from_srgb(vec4<f32>(mask_c.rgb, out_a));
}
"#;

static TOUR_CUTOUT_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

pub(crate) fn build_cutout_mask_el(live_hole: &Live<[f32; 4]>, mask_bg: Color, radius: f32) -> El {
    let spec = TOUR_CUTOUT_SHADER
        .get_or_init(|| ShaderSpec::new(TOUR_CUTOUT_WGSL))
        .clone();
    let mask_srgb = [
        linear_to_srgb(mask_bg.r),
        linear_to_srgb(mask_bg.g),
        linear_to_srgb(mask_bg.b),
        mask_bg.a.clamp(0.0, 1.0),
    ];
    let uniforms = ShaderUniforms::new()
        .live_vec4(live_hole)
        .vec4(mask_srgb)
        .vec4([radius.max(0.0), 0.0, 0.0, 0.0]);
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .inert()
        .shader(ElementShader::new(spec).uniforms(uniforms))
}

pub(crate) fn store_bound_target_rect(
    store: &WidgetStore,
    scope: &str,
    target_key: &str,
    rect: [f32; 4],
    tx: &mut Tx,
) {
    let sk = target_store_key(target_key);
    let prev = store.get::<TourBoundRect>(scope, &sk);
    let diff = prev.is_none_or(|p| {
        (p.0[0] - rect[0]).abs() > 0.5
            || (p.0[1] - rect[1]).abs() > 0.5
            || (p.0[2] - rect[2]).abs() > 0.5
            || (p.0[3] - rect[3]).abs() > 0.5
    });
    if diff {
        store.set(scope, &sk, TourBoundRect(rect));
        tx.instant();
    } else {
        tx.live_only();
    }
}
