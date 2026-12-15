//! Ant Design v6 `Steps` (`type = "panel"`) 4× RGSS supersampled chevron shader & cell builder.

use std::sync::OnceLock;

use rune::{Color, Cursor, El, ElementShader, ShaderSpec, ShaderUniforms, TextStyle, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::theme::AntTheme;
use crate::types::linear_to_srgb;

use crate::primitives::PartModifiers;

use super::steps_parts::{StepPalette, make_step_label, resolve_step_palette};
use super::steps_styles::{DisplayStep, StepsCurrentState, StepsPart};
use super::{StepStatus, StepsVariant};

const PANEL_CHEVRON_WGSL: &str = r#"
fn to_srgb_premul(c: vec4<f32>, cov: f32) -> vec4<f32> {
    let a = clamp(c.a * cov, 0.0, 1.0);
    return vec4<f32>(c.rgb * a, a);
}

fn over(dst: vec4<f32>, src_srgb: vec4<f32>, cov: f32) -> vec4<f32> {
    let a = clamp(src_srgb.a * cov, 0.0, 1.0);
    if (a <= 0.0) {
        return dst;
    }
    return vec4<f32>(src_srgb.rgb * a + dst.rgb * (1.0 - a), a + dst.a * (1.0 - a));
}

fn sd_panel_box(p: vec2<f32>, w: f32, h: f32, r_left: f32, r_right: f32, ext_l: bool, ext_r: bool) -> f32 {
    let x0 = select(0.0, -1000.0, ext_l);
    let x1 = select(w, w + 1000.0, ext_r);
    let half_w = (x1 - x0) * 0.5;
    let half_h = h * 0.5;
    let center = vec2<f32>((x0 + x1) * 0.5, half_h);
    let r = select(r_right, r_left, p.x < w * 0.5);
    let q = abs(p - center) - vec2<f32>(half_w - r, half_h - r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let sc = max(u_rune.scale, 0.1);
    let size_pt = u_rune.pixel_size / sc;
    let w = size_pt.x;
    let h = size_pt.y;
    if (w <= 1.0 || h <= 1.0) {
        return vec4<f32>(0.0);
    }

    let arrow_w = clamp(u_rune.params[0u].x, 0.0, w * 0.85);
    let rad = max(u_rune.params[0u].y, 0.0);
    let bw = max(u_rune.params[0u].z, 1.0);
    let flags = u32(u_rune.params[0u].w + 0.5);
    let is_first = (flags & 1u) != 0u;
    let is_last = (flags & 2u) != 0u;
    let is_outlined = (flags & 4u) != 0u;

    let cur_bg = u_rune.params[1u];
    let cur_bd = u_rune.params[2u];
    let prev_bg = u_rune.params[3u];
    let prev_bd = u_rune.params[4u];
    let enc_bg = u_rune.params[5u];

    let r_left = select(0.0, rad, is_first);
    let r_right = select(0.0, rad, is_last);
    let hh = h * 0.5;
    let px = in.uv * size_pt;

    var acc = vec4<f32>(0.0);
    for (var s = 0u; s < 4u; s = s + 1u) {
        var off = vec2<f32>(-0.125, 0.375);
        if (s == 0u) { off = vec2<f32>(-0.375, -0.125); }
        else if (s == 1u) { off = vec2<f32>(0.125, -0.375); }
        else if (s == 2u) { off = vec2<f32>(0.375, 0.125); }
        let sp = px + off / sc;

        let d_outer = sd_panel_box(sp, w, h, r_left, r_right, !is_first, !is_last);
        let cov_outer = clamp(0.5 - d_outer * sc, 0.0, 1.0);
        if (cov_outer <= 0.0) {
            continue;
        }

        let d_walled = sd_panel_box(sp, w, h, r_left, r_right, !is_first, !is_last);
        let d_bd = -(d_walled) - bw;
        let cov_bd = clamp(0.5 - d_bd * sc, 0.0, 1.0);

        var layer = vec4<f32>(0.0);
        if (is_first) {
            layer = to_srgb_premul(cur_bg, cov_outer);
            if (is_outlined) {
                layer = over(layer, cur_bd, cov_bd * cov_outer);
            }
        } else {
            let ay = abs(sp.y - hh);
            let x_chev = arrow_w * (1.0 - ay / max(hh, 1e-4));
            let signed_x = sp.x - x_chev;
            let pa = vec2<f32>(sp.x - arrow_w, ay);
            let ba = vec2<f32>(-arrow_w, hh);
            let t_proj = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-4), 0.0, 1.0);
            let dist_chev = length(pa - ba * t_proj);

            let cov_cur = clamp(0.5 + signed_x * sc, 0.0, 1.0);
            let cov_prev = 1.0 - cov_cur;
            layer = over(layer, prev_bg, cov_prev * cov_outer);
            layer = over(layer, cur_bg, cov_cur * cov_outer);

            if (is_outlined) {
                let cov_outer_bd = cov_bd * cov_outer * cov_cur;
                layer = over(layer, cur_bd, cov_outer_bd);
                let cov_chev = clamp(0.5 - (dist_chev - bw * 0.5) * sc, 0.0, 1.0) * cov_outer;
                layer = over(layer, prev_bd, cov_chev);
            } else {
                let gap_cov = clamp(0.5 - (dist_chev - bw * 0.75) * sc, 0.0, 1.0) * cov_outer;
                layer = over(layer, enc_bg, gap_cov);
            }
        }
        acc = acc + layer;
    }

    let avg = acc * 0.25;
    if (avg.a <= 1e-5) {
        return vec4<f32>(0.0);
    }
    return rune_from_srgb(vec4<f32>(clamp(avg.rgb / avg.a, vec3<f32>(0.0), vec3<f32>(1.0)), avg.a));
}
"#;

static PANEL_CHEVRON_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

fn shader_spec() -> ShaderSpec {
    PANEL_CHEVRON_SHADER
        .get_or_init(|| ShaderSpec::new(PANEL_CHEVRON_WGSL))
        .clone()
}

#[inline]
fn srgb4(c: Color) -> [f32; 4] {
    [
        linear_to_srgb(c.r),
        linear_to_srgb(c.g),
        linear_to_srgb(c.b),
        c.a.clamp(0.0, 1.0),
    ]
}

fn panel_colors(
    status: StepStatus,
    active: bool,
    variant: StepsVariant,
    pal: &StepPalette,
    theme: &AntTheme,
) -> (Color, Color, Color) {
    let is_outlined = variant == StepsVariant::Outlined;
    if active {
        if is_outlined {
            (
                pal.icon_active_bg,
                pal.icon_active_border,
                pal.icon_active_text,
            )
        } else {
            (
                pal.icon_active_bg,
                pal.icon_active_bg,
                theme.color_text_light_solid,
            )
        }
    } else if is_outlined {
        let bd = match status {
            StepStatus::Wait => theme.color_border,
            StepStatus::Process | StepStatus::Finish => theme.primary.base,
            StepStatus::Error => theme.error.base,
        };
        (theme.color_bg_container, bd, pal.title)
    } else {
        (pal.icon_bg, Color::TRANSPARENT, pal.title)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_panel_steps(
    key: &str,
    items: Vec<DisplayStep>,
    statuses: &[StepStatus],
    active_idx: usize,
    initial: usize,
    small: bool,
    variant: StepsVariant,
    title_override: Option<Color>,
    subtitle_override: Option<Color>,
    clickable_uncontrolled: bool,
    controlled: bool,
    on_change: Option<std::rc::Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
    parts: &PartModifiers<StepsPart>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let count = items.len();
    let pad = if small { theme.padding_xs } else { theme.padding_sm };
    let icon_sz = if small { 24.0 } else { 32.0 };
    let title_font = if small { theme.font_base() } else { theme.font_lg() };
    let title_active = TextStyle::new(title_font.size, 500.0).lh(title_font.line_height);
    let sub_font = if small { theme.font_sm() } else { theme.font_base() };
    let desc_font = theme.font_base();
    let bw = 2.0_f32;
    let rad = if small { theme.border_radius_sm } else { theme.border_radius };
    let arrow_w = (pad * 2.0 + icon_sz + title_font.line_height) * 0.7071;

    let mut container = row()
        .key(key.to_owned())
        .instant_changes()
        .w_full()
        .items_stretch()
        .gap(0.0);
    let resolved_colors: Vec<(Color, Color, Color)> = items
        .iter()
        .enumerate()
        .map(|(idx, ds)| {
            let st = statuses[idx];
            let pal = resolve_step_palette(st, ds.origin_index.is_none(), variant, theme);
            panel_colors(st, idx == active_idx, variant, &pal, theme)
        })
        .collect();

    for (idx, ds) in items.into_iter().enumerate() {
        let st = statuses[idx];
        let is_first = idx == 0;
        let is_last = idx + 1 == count;
        let is_active = idx == active_idx;
        let (cur_bg, cur_bd, cur_fg) = resolved_colors[idx];
        let (prev_bg, prev_bd, _) = if idx > 0 {
            resolved_colors[idx - 1]
        } else {
            (Color::TRANSPARENT, Color::TRANSPARENT, Color::TRANSPARENT)
        };

        let mut flags = 0u32;
        if is_first {
            flags |= 1;
        }
        if is_last {
            flags |= 2;
        }
        if variant == StepsVariant::Outlined {
            flags |= 4;
        }

        let uniforms = ShaderUniforms::new()
            .vec4([if is_first { 0.0 } else { arrow_w }, rad, bw, flags as f32])
            .vec4(srgb4(cur_bg))
            .vec4(srgb4(cur_bd))
            .vec4(srgb4(prev_bg))
            .vec4(srgb4(prev_bd))
            .vec4(srgb4(theme.color_bg_container));

        let bg_layer = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .shader(ElementShader::new(shader_spec()).uniforms(uniforms));

        let clickable = ds.origin_index.is_some()
            && !ds.item.disabled
            && (on_change.is_some() || clickable_uncontrolled);
        let title_c = if is_active {
            cur_fg
        } else {
            title_override.unwrap_or(cur_fg)
        };
        let sub_c = if is_active {
            cur_fg
        } else {
            subtitle_override.unwrap_or(if st == StepStatus::Error {
                theme.error.base
            } else {
                theme.color_text_secondary
            })
        };
        let content_c = if is_active {
            cur_fg
        } else if st == StepStatus::Error {
            theme.error.base
        } else {
            theme.color_text_secondary
        };

        let title_font_resolved = if st == StepStatus::Process || is_active {
            title_active
        } else {
            title_font
        };
        let title_txt = if let Some(ref slot) = ds.item.title_slot {
            slot.render_styled(cx, title_font_resolved, title_c)
        } else {
            text(ds.item.title.clone())
                .font(title_font_resolved)
                .color(title_c)
        };
        let title_txt = parts.apply_part(StepsPart::Title, title_txt, theme);
        let mut hdr = row().center_y().gap(8.0).child(title_txt);
        if ds.item.sub_title_slot.is_some() || ds.item.sub_title.is_some() {
            let sub_el = if let Some(ref slot) = ds.item.sub_title_slot {
                slot.render_styled(cx, sub_font, sub_c)
            } else {
                text(ds.item.sub_title.as_deref().unwrap_or_default())
                    .font(sub_font)
                    .color(sub_c)
            };
            hdr = hdr.child(parts.apply_part(StepsPart::SubTitle, sub_el, theme));
        }

        let mut sec = col().grow(1.0).min_w(0.0).gap(2.0).child(hdr);
        if ds.item.description_slot.is_some() || ds.item.description.is_some() {
            let desc_el = if let Some(ref slot) = ds.item.description_slot {
                slot.render_styled(cx, desc_font, content_c)
            } else {
                text(ds.item.description.as_deref().unwrap_or_default())
                    .font(desc_font)
                    .color(content_c)
                    .wrap()
            };
            sec = sec.child(parts.apply_part(StepsPart::Description, desc_el, theme));
        }

        let pl = if is_first { pad + bw } else { pad + arrow_w };
        let pr = if is_last { pad + bw } else { pad };
        let py = pad + bw;

        let step_key = format!("{key}/{}", ds.key_suffix);
        let mut cell = el()
            .key(step_key)
            .grow(1.0)
            .shrink()
            .w(0.0)
            .min_w(0.0)
            .pl(pl)
            .pr(pr)
            .pt(py)
            .pb(py)
            .child(bg_layer)
            .child(sec);

        if clickable && let Some(orig) = ds.origin_index {
            let k_steps = key.to_owned();
            let on_chg = on_change.clone();
            let target_val = initial + orig;
            let step_lbl = make_step_label(&ds.item.title, idx);
            let store = store.clone();
            let scope = scope.clone();
            cell = cell
                .role("button")
                .label(step_lbl)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.border)
                .on_press(rune::TxHandler::from_erased(move |s, tx| {
                    if !controlled {
                        store.set(&scope, &k_steps, StepsCurrentState(target_val));
                    }
                    if let Some(h) = &on_chg {
                        h(s, target_val, tx);
                    }
                }));
        } else if ds.item.disabled {
            cell = cell.disabled(true).cursor(Cursor::NotAllowed);
        }
        cell = parts.apply_part(StepsPart::Item, cell, theme);

        container = container.child(cell);
    }

    container
}
