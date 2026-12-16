//! Per-item rendering helper for Ant Design `Steps`.

use std::rc::Rc;

use rune::{Color, Cursor, El, TextStyle, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::data_display::Tooltip;
use crate::icons::AntIcon;

use super::steps_parts::{
    build_nav_ink, build_step_indicator, build_step_rail_h, build_step_rail_v, make_step_label,
    resolve_step_palette,
};
use super::steps_styles::{DisplayStep, StepsCurrentState, StepsPart, StepsStyles};
use super::{StepStatus, StepsVariant};
use crate::primitives::PartModifiers;

pub(super) struct StepsBuildEnv<'a> {
    pub key: &'a str,
    pub initial: usize,
    pub active_idx: usize,
    pub count: usize,
    pub small: bool,
    pub ellipsis: bool,
    pub has_max_count: bool,
    pub horizontal: bool,
    pub is_dot: bool,
    pub is_inline: bool,
    pub is_nav: bool,
    pub vert_label: bool,
    pub icon_sz: f32,
    pub outer_icon_sz: f32,
    pub heading_h: f32,
    pub rail_thick: f32,
    pub eff_percent: Option<f32>,
    pub variant: StepsVariant,
    pub controlled: bool,
    pub clickable_uncontrolled: bool,
    pub on_change: &'a Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
    pub title_ov: Option<Color>,
    pub sub_ov: Option<Color>,
    pub rail_ov: Option<Color>,
    pub eff_styles: &'a StepsStyles,
    pub parts: &'a PartModifiers<StepsPart>,
    pub title_font: TextStyle,
    pub sub_font: TextStyle,
    pub desc_font: TextStyle,
    pub statuses: &'a [StepStatus],
}

pub(super) fn append_step_item(
    mut container: El,
    idx: usize,
    ds: DisplayStep,
    env: &StepsBuildEnv<'_>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let status = env.statuses[idx];
    let next_status = env.statuses.get(idx + 1).copied();
    let is_last = idx + 1 == env.count;
    let is_active = idx == env.active_idx;
    let is_ellipsis = ds.origin_index.is_none();
    let clickable = !is_ellipsis
        && !ds.item.disabled
        && (env.controlled || env.clickable_uncontrolled);

    let pal = resolve_step_palette(status, is_ellipsis, env.variant, theme);
    let hover_text_c = (clickable && !is_active).then_some(pal.hover_text);

    let step_key = format!("{}/{}", env.key, ds.key_suffix);
    let ind = env.parts.apply_part(
        StepsPart::Icon,
        build_step_indicator(
            &step_key,
            &ds.item,
            ds.origin_index,
            status,
            is_active,
            env.is_nav,
            clickable,
            env.initial,
            env.small,
            env.is_dot,
            env.is_inline,
            env.icon_sz,
            env.heading_h,
            env.eff_percent,
            env.eff_styles.item_icon_radius_pct,
            &pal,
            cx,
        ),
        theme,
    );

    let title_c = env.title_ov.unwrap_or_else(|| {
        if env.is_inline {
            theme.color_text_secondary
        } else {
            pal.title
        }
    });
    let sub_c = env.sub_ov.unwrap_or_else(|| {
        if env.is_inline {
            theme.color_text_quaternary
        } else {
            pal.subtitle
        }
    });
    let has_title = !ds.item.title.is_empty() || ds.item.title_slot.is_some();
    let title_inner = if let Some(ref slot) = ds.item.title_slot {
        slot.render_styled(cx, env.title_font, title_c)
            .key(format!("{step_key}/title"))
    } else {
        let mut t = text(ds.item.title.clone())
            .key(format!("{step_key}/title"))
            .font(env.title_font)
            .color(title_c);
        if env.ellipsis || env.is_inline {
            t = t.truncate();
        } else if env.has_max_count {
            t = t.wrap().min_w(0.0).shrink();
        }
        if let Some(hc) = hover_text_c {
            t = t.group_color(hc);
        }
        t
    };
    let title_txt = env.parts.apply_part(StepsPart::Title, title_inner, theme);

    let title_rail_gap = if env.small { theme.margin_xs } else { theme.margin };
    let title_header = if env.is_inline {
        let mut hcol = col().items_center().gap(0.0).child(title_txt);
        if ds.item.sub_title_slot.is_some() || ds.item.sub_title.is_some() {
            let sub_el = if let Some(ref slot) = ds.item.sub_title_slot {
                slot.render_styled(cx, env.sub_font, sub_c)
                    .key(format!("{step_key}/sub"))
            } else {
                text(ds.item.sub_title.as_deref().unwrap_or_default())
                    .key(format!("{step_key}/sub"))
                    .font(env.sub_font)
                    .color(sub_c)
                    .truncate()
            };
            hcol = hcol.child(env.parts.apply_part(StepsPart::SubTitle, sub_el, theme));
        }
        hcol
    } else {
        let has_sub = ds.item.sub_title_slot.is_some() || ds.item.sub_title.is_some();
        let mut trow = row()
            .min_w(0.0)
            .center_y()
            .gap(if has_title || has_sub { 8.0 } else { 0.0 });
        if has_title {
            trow = trow.child(title_txt);
        }
        if !env.vert_label {
            trow = trow.min_h(env.heading_h);
        }
        if !env.is_nav && !env.vert_label && (!is_last || !env.horizontal) {
            trow = trow.w_full();
        }
        if has_sub {
            let sub_el = if let Some(ref slot) = ds.item.sub_title_slot {
                slot.render_styled(cx, env.sub_font, sub_c)
                    .key(format!("{step_key}/sub"))
            } else {
                let mut sub_txt = text(ds.item.sub_title.as_deref().unwrap_or_default())
                    .key(format!("{step_key}/sub"))
                    .font(env.sub_font)
                    .color(sub_c);
                sub_txt = if env.ellipsis {
                    sub_txt.truncate()
                } else if env.is_nav {
                    sub_txt.wrap().min_w(0.0).shrink()
                } else {
                    sub_txt
                };
                sub_txt
            };
            trow = trow.child(env.parts.apply_part(StepsPart::SubTitle, sub_el, theme));
        }
        if env.horizontal && !is_last && !env.is_nav && !env.vert_label && !env.has_max_count {
            let mut rail_el = build_step_rail_h(
                format!("{step_key}/rail"),
                status,
                next_status,
                env.rail_ov,
                env.rail_thick,
                true,
                theme,
            )
            .shrink()
            .w(0.0)
            .min_w(0.0);
            if has_title {
                rail_el = rail_el.ml(title_rail_gap);
            }
            trow = trow.child(env.parts.apply_part(StepsPart::Rail, rail_el, theme));
        }
        trow
    };

    let mut text_col = col()
        .gap(if env.vert_label { 0.0 } else { 2.0 })
        .min_w(0.0);
    if env.vert_label {
        text_col = text_col.items_center();
    } else if env.is_nav {
        text_col = text_col.shrink();
    } else if !is_last || !env.horizontal {
        text_col = text_col.grow(1.0);
    }
    text_col = text_col.child(title_header);

    let desc_for_tooltip = ds.item.description.clone();
    if (ds.item.description_slot.is_some() || ds.item.description.is_some()) && !env.is_inline {
        let desc_c = env.eff_styles.item_content_color.unwrap_or_else(|| {
            if is_active && status != StepStatus::Error {
                theme.color_text
            } else {
                pal.content
            }
        });
        let desc_el = if let Some(ref slot) = ds.item.description_slot {
            slot.render_styled(cx, env.desc_font, desc_c)
                .key(format!("{step_key}/desc"))
        } else {
            let mut desc_txt = text(ds.item.description.unwrap_or_default())
                .key(format!("{step_key}/desc"))
                .font(env.desc_font)
                .color(desc_c);
            desc_txt = if env.ellipsis {
                desc_txt.truncate()
            } else {
                desc_txt.wrap()
            };
            if let Some(hc) = hover_text_c {
                desc_txt = desc_txt.group_color(hc);
            }
            desc_txt
        };
        text_col = text_col.child(env.parts.apply_part(StepsPart::Description, desc_el, theme));
    }

    let mut step_el = if env.horizontal {
        if env.is_nav {
            row()
                .grow(1.0)
                .shrink()
                .w(0.0)
                .min_w(0.0)
                .justify_center()
                .center_y()
                .py(theme.padding_sm)
                .px(theme.padding_xs)
                .gap(8.0)
                .child(ind)
                .child(text_col)
                .children(is_active.then(|| {
                    env.parts.apply_part(
                        StepsPart::NavIndicator,
                        build_nav_ink(env.key, &step_key, true, theme),
                        theme,
                    )
                }))
        } else if env.vert_label {
            let rail_gap = if env.is_inline { 0.0 } else { 4.0 };
            let prev_status = if idx > 0 {
                env.statuses[idx - 1]
            } else {
                StepStatus::Wait
            };
            let rail_l = env.parts.apply_part(
                StepsPart::Rail,
                build_step_rail_h(
                    format!("{step_key}/rail-l"),
                    prev_status,
                    Some(status),
                    env.rail_ov,
                    env.rail_thick,
                    idx > 0,
                    theme,
                ),
                theme,
            );
            let rail_r = env.parts.apply_part(
                StepsPart::Rail,
                build_step_rail_h(
                    format!("{step_key}/rail-r"),
                    status,
                    next_status,
                    env.rail_ov,
                    env.rail_thick,
                    !is_last,
                    theme,
                ),
                theme,
            );
            let col_inner = if env.is_inline {
                let hover_card = col()
                    .w_full()
                    .min_w(0.0)
                    .items_center()
                    .px(4.0)
                    .pt(11.0)
                    .pb(0.0)
                    .gap(8.0)
                    .radius(theme.border_radius_sm)
                    .hover_fill(theme.color_bg_text_hover)
                    .child(ind)
                    .child(text_col);
                let rail_overlay = row()
                    .inert()
                    .pin(Some(0.0), Some(11.0), Some(0.0), None)
                    .h(env.heading_h)
                    .center_y()
                    .child(rail_l)
                    .child(el().w(env.icon_sz).h(env.heading_h))
                    .child(rail_r);
                col().w_full().min_w(0.0).px(2.0).child(hover_card).child(rail_overlay)
            } else {
                let mut ind_wrap = el().h(env.heading_h).center().child(ind);
                if env.eff_percent.is_some() && !env.is_dot && status != StepStatus::Process {
                    ind_wrap = ind_wrap.w(env.outer_icon_sz);
                }
                let top_rail = row()
                    .w_full()
                    .h(env.heading_h)
                    .center_y()
                    .child(rail_l.mr(rail_gap))
                    .child(ind_wrap)
                    .child(rail_r.ml(rail_gap));
                let row_gap = if env.small { 8.0 } else { 12.0 };
                col().w_full().min_w(0.0).items_center().gap(row_gap).child(top_rail).child(text_col)
            };
            if env.is_inline && desc_for_tooltip.is_some() {
                col_inner
            } else {
                col_inner.grow(1.0).shrink().w(0.0)
            }
        } else {
            let mut ind_wrap = el().h(env.heading_h).center().child(ind);
            if env.eff_percent.is_some() && !env.is_dot {
                ind_wrap = ind_wrap.w(env.outer_icon_sz);
            }
            let mut r = row().items_start().gap(8.0).child(ind_wrap).child(text_col);
            if idx > 0 {
                r = r.ml(if env.small { 12.0 } else { 16.0 });
            }
            if !is_last {
                r = r.grow(1.0).shrink().w(0.0).min_w(env.outer_icon_sz);
            }
            r
        }
    } else if env.is_nav {
        row()
            .w_full()
            .center_y()
            .justify_center()
            .py(theme.padding_sm)
            .px(theme.padding_xs)
            .gap(8.0)
            .child(ind)
            .child(text_col)
            .children(is_active.then(|| {
                env.parts.apply_part(
                    StepsPart::NavIndicator,
                    build_nav_ink(env.key, &step_key, false, theme),
                    theme,
                )
            }))
    } else {
        let rail_col_w = if env.is_dot { 12.0 } else { env.outer_icon_sz };
        let left_rail = col()
            .w(rail_col_w)
            .items_center()
            .gap(6.0)
            .pt(((env.heading_h - env.outer_icon_sz) * 0.5).max(0.0))
            .child(ind)
            .children((!is_last).then(|| {
                env.parts.apply_part(
                    StepsPart::Rail,
                    build_step_rail_v(
                        format!("{step_key}/rail"),
                        status,
                        next_status,
                        env.rail_ov,
                        env.rail_thick,
                        theme,
                    ),
                    theme,
                )
            }));
        let mut vr = row()
            .w_full()
            .items_stretch()
            .gap(if env.is_dot { 12.0 } else { 16.0 })
            .child(left_rail)
            .child(text_col.pb(if is_last { 0.0 } else { theme.padding_sm }));
        if !is_last {
            vr = vr.min_h(theme.control_height * 1.5);
        }
        vr
    };

    let step_label = make_step_label(&ds.item.title, idx);
    step_el = step_el.key(step_key.clone());
    if env.has_max_count {
        step_el = step_el
            .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
            .frame_motion(rune::Anim::INSTANT);
    }

    if clickable && let Some(orig) = ds.origin_index {
        let k_steps = env.key.to_owned();
        let on_chg = env.on_change.clone();
        let target_val = env.initial + orig;
        let w_key = step_key;
        let should_wave = !env.is_dot && !env.is_nav && ds.item.icon.is_none();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let controlled = env.controlled;
        step_el = step_el
            .role("button")
            .label(step_label)
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .focus_ring(2.0, 1.0, theme.primary.border)
            .on_press(rune::TxHandler::from_erased(move |s, tx| {
                if should_wave {
                    crate::wave::trigger_scoped(&store, &scope, &w_key);
                }
                if !controlled {
                    store.set(&scope, &k_steps, StepsCurrentState(target_val));
                }
                if let Some(h) = &on_chg {
                    h(s, target_val, tx);
                }
            }));
    } else if ds.item.disabled {
        step_el = step_el.disabled(true).cursor(Cursor::NotAllowed);
    } else if env.is_inline {
        step_el = step_el.cursor(Cursor::Pointer);
    }

    if env.is_inline && let Some(tip_text) = desc_for_tooltip {
        step_el = Tooltip::new(format!("{}/tip-{idx}", env.key), tip_text, step_el)
            .build(cx)
            .grow(1.0)
            .shrink()
            .w(0.0)
            .min_w(0.0);
    }
    step_el = env.parts.apply_part(StepsPart::Item, step_el, theme);

    container = container.child(step_el);
    if env.horizontal && env.is_nav && !is_last {
        container = container.child(
            AntIcon::new(&crate::icons::RIGHT)
                .size(12.0)
                .color(theme.color_text_disabled)
                .build(cx),
        );
    } else if !env.horizontal && env.is_nav && !is_last {
        container = container.child(
            row().w_full().justify_center().py(4.0).child(
                AntIcon::new(&crate::icons::DOWN)
                    .size(10.0)
                    .color(theme.color_text_disabled)
                    .build(cx),
            ),
        );
    }

    container
}
