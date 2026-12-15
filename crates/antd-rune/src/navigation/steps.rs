//! Ant Design v6 `Steps` (`Default`, `Dot`, `Navigation`, `Panel`, `Inline`; `Filled` & `Outlined`) (`Navigation`).

#[path = "steps_panel.rs"]
mod steps_panel;
#[path = "steps_parts.rs"]
mod steps_parts;

use std::rc::Rc;

use rune::{Color, Cursor, El, TextStyle, Tx, col, el, row, text};

use crate::data_display::Tooltip;
use crate::icons::AntIcon;
use crate::layout::Breakpoint;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;

pub use steps_parts::{
    DisplayStep, StepsStyleInfo, StepsStyles, clear_steps_cache, compute_display_steps,
};
use steps_parts::{
    STEPS_CURRENT, apply_root_styles, build_nav_ink, build_step_indicator, build_step_rail_h,
    build_step_rail_v, make_step_label, resolve_step_palette,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepStatus {
    #[default]
    Wait,
    Process,
    Finish,
    Error,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsDirection {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsStyle {
    #[default]
    Default,
    Dot,
    Navigation,
    Panel,
    Inline,
}

/// Visual icon/panel variant introduced in Ant Design v6.7.0 (`filled` | `outlined`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsVariant {
    #[default]
    Filled,
    Outlined,
}

/// Title/description placement relative to step icon (`Horizontal` right vs `Vertical` below).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsTitlePlacement {
    #[default]
    Horizontal,
    Vertical,
}

/// One step item in `Steps`.
#[derive(Clone)]
pub struct StepItem {
    pub title: String,
    pub sub_title: Option<String>,
    pub description: Option<String>,
    pub icon: Option<&'static rune::Icon>,
    pub icon_spin: bool,
    pub status: Option<StepStatus>,
    pub disabled: bool,
}

impl StepItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            sub_title: None,
            description: None,
            icon: None,
            icon_spin: false,
            status: None,
            disabled: false,
        }
    }

    pub fn sub_title(mut self, sub: impl Into<String>) -> Self {
        self.sub_title = Some(sub.into());
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Ant Design v6 canonical alias for `description`.
    pub fn content(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Custom vector icon replacing the default step number/check circle.
    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Spins the custom step icon (e.g. `LOADING` in official `icon.tsx`).
    pub fn icon_spin(mut self, spin: bool) -> Self {
        self.icon_spin = spin;
        self
    }

    pub fn status(mut self, status: StepStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Multi-step workflow progress indicator (`Steps`).
pub struct Steps {
    key: String,
    current: usize,
    initial: usize,
    items: Vec<StepItem>,
    direction: StepsDirection,
    style: StepsStyle,
    variant: StepsVariant,
    title_placement: StepsTitlePlacement,
    status: Option<StepStatus>,
    percent: Option<f32>,
    small: bool,
    responsive: bool,
    ellipsis: bool,
    max_count: Option<usize>,
    offset: usize,
    title_color: Option<Color>,
    subtitle_color: Option<Color>,
    rail_color: Option<Color>,
    styles: StepsStyles,
    styles_fn: Option<Rc<dyn Fn(&StepsStyleInfo) -> StepsStyles>>,
    clickable_uncontrolled: bool,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
}

impl Steps {
    pub fn new(key: impl Into<String>, current: usize, items: Vec<StepItem>) -> Self {
        Self {
            key: key.into(),
            current,
            initial: 0,
            items,
            direction: StepsDirection::Horizontal,
            style: StepsStyle::Default,
            variant: StepsVariant::Filled,
            title_placement: StepsTitlePlacement::Horizontal,
            status: None,
            percent: None,
            small: false,
            responsive: true,
            ellipsis: false,
            max_count: None,
            offset: 0,
            title_color: None,
            subtitle_color: None,
            rail_color: None,
            styles: StepsStyles::default(),
            styles_fn: None,
            clickable_uncontrolled: false,
            on_change: None,
        }
    }

    pub fn direction(mut self, dir: StepsDirection) -> Self {
        self.direction = dir;
        self
    }

    /// Ant Design v6 canonical alias for `direction`.
    pub fn orientation(mut self, dir: StepsDirection) -> Self {
        self.direction = dir;
        self
    }

    pub fn steps_style(mut self, style: StepsStyle) -> Self {
        self.style = style;
        self
    }

    /// Ant Design v6.7.0 style variant (`Filled` default | `Outlined`).
    pub fn variant(mut self, variant: StepsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn title_placement(mut self, placement: StepsTitlePlacement) -> Self {
        self.title_placement = placement;
        self
    }

    /// Overrides the status of the active `current` step (e.g. `StepStatus::Error`).
    pub fn status(mut self, status: StepStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Displays progress percentage (`0..=100`) on the current `Process` step (non-inline).
    pub fn percent(mut self, percent: f32) -> Self {
        self.percent = Some(percent.clamp(0.0, 100.0));
        self
    }

    /// Starting index offset for step numbers (default `0` → displays `1, 2, 3...`).
    pub fn initial(mut self, initial: usize) -> Self {
        self.initial = initial;
        self
    }

    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// Automatically switches to vertical layout below `576px` (`Breakpoint::Xs`, default `true`).
    pub fn responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Truncates long titles, subtitles, and descriptions with ellipsis (`steps.ellipsis`).
    pub fn ellipsis(mut self, ellipsis: bool) -> Self {
        self.ellipsis = ellipsis;
        self
    }

    /// Maximum visible step items (`>= 3`); collapsed ranges show disabled ellipsis steps.
    pub fn max_count(mut self, max_count: usize) -> Self {
        self.max_count = Some(max_count);
        self
    }

    /// Leading empty flex cells for `StepsStyle::Inline` (`steps.offset`).
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = offset;
        self
    }

    pub fn title_color(mut self, color: Color) -> Self {
        self.title_color = Some(color);
        self
    }

    pub fn subtitle_color(mut self, color: Color) -> Self {
        self.subtitle_color = Some(color);
        self
    }

    pub fn rail_color(mut self, color: Color) -> Self {
        self.rail_color = Some(color);
        self
    }

    /// Semantic slot style overrides (`StepsProps['styles']`, AntD v6.0.0).
    pub fn styles(mut self, styles: StepsStyles) -> Self {
        self.styles = self.styles.merge(styles);
        self
    }

    /// Dynamic semantic slot style resolver (`(info) => StepsStyles`, AntD v6.0.0).
    pub fn styles_fn(mut self, f: impl Fn(&StepsStyleInfo) -> StepsStyles + 'static) -> Self {
        self.styles_fn = Some(Rc::new(f));
        self
    }

    /// Enables uncontrolled step switching when clicked without passing `on_change`.
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable_uncontrolled = clickable;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        self.build_inner(theme, None)
    }

    /// Builds `Steps` with `OverlayLayer` support (renders real Ant Design `Tooltip` popups for `Inline` step descriptions).
    pub fn build_with_layer(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        self.build_inner(theme, Some(layer))
    }

    fn build_inner(self, theme: &AntTheme, mut layer: Option<&mut OverlayLayer>) -> El {
        let controlled = self.on_change.is_some();
        let current = if controlled || !self.clickable_uncontrolled {
            self.current
        } else {
            STEPS_CURRENT.with(|m| m.borrow().get(&self.key).copied().unwrap_or(self.current))
        };

        let mapped_cur = current.saturating_sub(self.initial);
        let (display_steps, active_pos) =
            compute_display_steps(&self.items, current, self.initial, self.max_count);
        let active_idx = active_pos.unwrap_or(usize::MAX);
        let count = display_steps.len();

        let is_dot = matches!(self.style, StepsStyle::Dot | StepsStyle::Inline);
        let is_inline = self.style == StepsStyle::Inline;
        let is_nav = self.style == StepsStyle::Navigation;
        let is_panel = self.style == StepsStyle::Panel;
        let auto_vertical = self.responsive
            && theme.breakpoint() == Breakpoint::Xs
            && !is_inline
            && !is_panel;
        let horizontal = is_panel || (self.direction == StepsDirection::Horizontal && !auto_vertical);
        let eff_dir = if horizontal { StepsDirection::Horizontal } else { StepsDirection::Vertical };
        let style_info = StepsStyleInfo { steps_style: self.style, variant: self.variant, direction: eff_dir, small: self.small, current };
        let eff_styles = if let Some(ref f) = self.styles_fn { self.styles.clone().merge(f(&style_info)) } else { self.styles.clone() };
        let title_ov = eff_styles.item_title_color.or(self.title_color);
        let sub_ov = eff_styles.item_subtitle_color.or(self.subtitle_color);
        let rail_ov = eff_styles.item_rail_color.or(self.rail_color);

        let statuses: Vec<StepStatus> = display_steps
            .iter()
            .map(|ds| {
                ds.item.status.unwrap_or_else(|| match ds.origin_index {
                    Some(orig) if orig < mapped_cur => StepStatus::Finish,
                    Some(orig) if orig == mapped_cur => self.status.unwrap_or(StepStatus::Process),
                    _ => StepStatus::Wait,
                })
            })
            .collect();

        if is_panel {
            let panel = steps_panel::build_panel_steps(
                &self.key,
                display_steps,
                &statuses,
                active_idx,
                self.initial,
                self.small,
                self.variant,
                title_ov,
                sub_ov,
                self.clickable_uncontrolled,
                controlled,
                self.on_change,
                theme,
            );
            return apply_root_styles(panel, &eff_styles);
        }

        let eff_percent = if is_inline { None } else { self.percent };
        let vert_label = if !horizontal || is_nav {
            false
        } else if is_dot {
            true
        } else {
            self.title_placement == StepsTitlePlacement::Vertical
        };

        let icon_sz: f32 = if is_inline {
            6.0
        } else if is_dot {
            10.0
        } else if self.small {
            24.0
        } else {
            32.0
        };
        let outer_icon_sz = if eff_percent.is_some() && !is_dot {
            icon_sz + 8.0
        } else {
            icon_sz
        };
        let rail_thick = if is_dot && !is_inline { 2.0 } else { 1.0 };

        let title_base = if is_inline {
            theme.font_sm()
        } else if self.small {
            theme.font_base()
        } else {
            theme.font_lg()
        };
        let title_font = TextStyle::new(title_base.size, 400.0).lh(title_base.line_height);
        let sub_font = if is_inline || self.small {
            theme.font_sm()
        } else {
            theme.font_base()
        };
        let desc_base = theme.font_base();
        let desc_font = if eff_styles.item_content_italic {
            TextStyle::new(desc_base.size, 400.0).lh(desc_base.line_height).italic()
        } else {
            desc_base
        };
        let heading_h = if is_inline {
            6.0
        } else if is_dot {
            if horizontal { 10.0 } else { title_font.line_height }
        } else {
            outer_icon_sz.max(title_font.line_height)
        };

        let mut container = if horizontal {
            let mut r = row().w_full().items_start().gap(0.0);
            if is_inline {
                for i in 0..self.offset {
                    r = r.child(el().key(format!("{}/offset-{i}", self.key)).grow(1.0).shrink().w(0.0));
                }
            } else if is_nav {
                r = r.items_center();
                if eff_styles.root_border_width.is_none() && eff_styles.root_border_color.is_none() {
                    r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
                }
            }
            r
        } else {
            col().w_full().gap(0.0)
        }
        .key(self.key.clone())
        .instant_changes();
        container = apply_root_styles(container, &eff_styles);

        let has_max_count = self.max_count.is_some();

        for (idx, ds) in display_steps.into_iter().enumerate() {
            let status = statuses[idx];
            let next_status = statuses.get(idx + 1).copied();
            let is_last = idx + 1 == count;
            let is_active = idx == active_idx;
            let is_ellipsis = ds.origin_index.is_none();
            let clickable = !is_ellipsis
                && !ds.item.disabled
                && (controlled || self.clickable_uncontrolled);

            let pal = resolve_step_palette(status, is_ellipsis, self.variant, theme);
            let hover_text_c = (clickable && !is_active).then_some(pal.hover_text);

            let step_key = format!("{}/{}", self.key, ds.key_suffix);
            let ind = build_step_indicator(
                &step_key,
                &ds.item,
                ds.origin_index,
                status,
                is_active,
                is_nav,
                clickable,
                self.initial,
                self.small,
                is_dot,
                is_inline,
                icon_sz,
                heading_h,
                eff_percent,
                eff_styles.item_icon_radius_pct,
                &pal,
                theme,
            );

            let title_c = title_ov
                .unwrap_or_else(|| if is_inline { theme.color_text_secondary } else { pal.title });
            let sub_c = sub_ov
                .unwrap_or_else(|| if is_inline { theme.color_text_quaternary } else { pal.subtitle });
            let has_title = !ds.item.title.is_empty();
            let mut title_txt = text(ds.item.title.clone()).key(format!("{step_key}/title")).font(title_font).color(title_c);
            if self.ellipsis || is_inline {
                title_txt = title_txt.truncate();
            }
            if let Some(hc) = hover_text_c {
                title_txt = title_txt.group_color(hc);
            }

            let title_rail_gap = if self.small { theme.margin_xs } else { theme.margin };
            let title_header = if is_inline {
                let mut hcol = col().items_center().gap(0.0).child(title_txt);
                if let Some(sub) = ds.item.sub_title {
                    hcol = hcol.child(text(sub).key(format!("{step_key}/sub")).font(sub_font).color(sub_c).truncate());
                }
                hcol
            } else {
                let mut trow = row()
                    .center_y()
                    .gap(if has_title || ds.item.sub_title.is_some() { 8.0 } else { 0.0 });
                if has_title {
                    trow = trow.child(title_txt);
                }
                if !vert_label {
                    trow = trow.min_h(heading_h);
                }
                if !is_nav && !vert_label && (!is_last || !horizontal) {
                    trow = trow.w_full();
                }
                if let Some(sub) = ds.item.sub_title {
                    let mut sub_txt = text(sub).key(format!("{step_key}/sub")).font(sub_font).color(sub_c);
                    sub_txt = if self.ellipsis {
                        sub_txt.truncate()
                    } else if is_nav {
                        sub_txt.wrap()
                    } else {
                        sub_txt
                    };
                    trow = trow.child(sub_txt);
                }
                if horizontal && !is_last && !is_nav && !vert_label {
                    let mut rail_el = build_step_rail_h(
                        format!("{step_key}/rail"),
                        status,
                        next_status,
                        rail_ov,
                        rail_thick,
                        true,
                        theme,
                    )
                    .shrink()
                    .w(0.0)
                    .min_w(0.0);
                    if has_title {
                        rail_el = rail_el.ml(title_rail_gap);
                    }
                    trow = trow.child(rail_el);
                }
                trow
            };

            let mut text_col = col().gap(if vert_label { 0.0 } else { 2.0 }).min_w(0.0);
            if vert_label {
                text_col = text_col.items_center();
            } else if is_nav {
                text_col = text_col.shrink();
            } else if !is_last || !horizontal {
                text_col = text_col.grow(1.0);
            }
            text_col = text_col.child(title_header);

            let desc_for_tooltip = ds.item.description.clone();
            if let Some(desc) = ds.item.description
                && !is_inline
            {
                let mut desc_txt = text(desc)
                    .key(format!("{step_key}/desc"))
                    .font(desc_font)
                    .color(eff_styles.item_content_color.unwrap_or_else(|| {
                        if is_active && status != StepStatus::Error {
                            theme.color_text
                        } else {
                            pal.content
                        }
                    }));
                desc_txt = if self.ellipsis {
                    desc_txt.truncate()
                } else {
                    desc_txt.wrap()
                };
                if let Some(hc) = hover_text_c {
                    desc_txt = desc_txt.group_color(hc);
                }
                text_col = text_col.child(desc_txt);
            }

            let mut step_el = if horizontal {
                if is_nav {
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
                        .children(is_active.then(|| build_nav_ink(&self.key, &step_key, true, theme)))
                } else if vert_label {
                    let rail_gap = if is_inline { 0.0 } else { 4.0 };
                    let prev_status = if idx > 0 { statuses[idx - 1] } else { StepStatus::Wait };
                    let rail_l = build_step_rail_h(
                        format!("{step_key}/rail-l"),
                        prev_status,
                        Some(status),
                        rail_ov,
                        rail_thick,
                        idx > 0,
                        theme,
                    );
                    let rail_r = build_step_rail_h(
                        format!("{step_key}/rail-r"),
                        status,
                        next_status,
                        rail_ov,
                        rail_thick,
                        !is_last,
                        theme,
                    );
                    let col_inner = if is_inline {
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
                            .h(heading_h)
                            .center_y()
                            .child(rail_l)
                            .child(el().w(icon_sz).h(heading_h))
                            .child(rail_r);
                        col().w_full().min_w(0.0).px(2.0).child(hover_card).child(rail_overlay)
                    } else {
                        let mut ind_wrap = el().h(heading_h).center().child(ind);
                        if eff_percent.is_some() && !is_dot && !(status == StepStatus::Process) {
                            ind_wrap = ind_wrap.w(outer_icon_sz);
                        }
                        let top_rail = row()
                            .w_full()
                            .h(heading_h)
                            .center_y()
                            .child(rail_l.mr(rail_gap))
                            .child(ind_wrap)
                            .child(rail_r.ml(rail_gap));
                        let row_gap = if self.small { 8.0 } else { 12.0 };
                        col().w_full().min_w(0.0).items_center().gap(row_gap).child(top_rail).child(text_col)
                    };
                    if is_inline && desc_for_tooltip.is_some() && layer.is_some() {
                        col_inner
                    } else {
                        col_inner.grow(1.0).shrink().w(0.0)
                    }
                } else {
                    let mut ind_wrap = el().h(heading_h).center().child(ind);
                    if eff_percent.is_some() && !is_dot {
                        ind_wrap = ind_wrap.w(outer_icon_sz);
                    }
                    let mut r = row().items_start().gap(8.0).child(ind_wrap).child(text_col);
                    if idx > 0 {
                        r = r.ml(if self.small { 12.0 } else { 16.0 });
                    }
                    if !is_last {
                        r = r.grow(1.0).shrink().w(0.0).min_w(outer_icon_sz);
                    }
                    r
                }
            } else if is_nav {
                row()
                    .w_full()
                    .center_y()
                    .justify_center()
                    .py(theme.padding_sm)
                    .px(theme.padding_xs)
                    .gap(8.0)
                    .child(ind)
                    .child(text_col)
                    .children(is_active.then(|| build_nav_ink(&self.key, &step_key, false, theme)))
            } else {
                let rail_col_w = if is_dot { 12.0 } else { outer_icon_sz };
                let left_rail = col()
                    .w(rail_col_w)
                    .items_center()
                    .gap(6.0)
                    .pt(((heading_h - outer_icon_sz) * 0.5).max(0.0))
                    .child(ind)
                    .children((!is_last).then(|| {
                        build_step_rail_v(
                            format!("{step_key}/rail"),
                            status,
                            next_status,
                            rail_ov,
                            rail_thick,
                            theme,
                        )
                    }));
                let mut vr = row()
                    .w_full()
                    .items_stretch()
                    .gap(if is_dot { 12.0 } else { 16.0 })
                    .child(left_rail)
                    .child(text_col.pb(if is_last { 0.0 } else { theme.padding_sm }));
                if !is_last {
                    vr = vr.min_h(theme.control_height * 1.5);
                }
                vr
            };

            let step_label = make_step_label(&ds.item.title, idx);
            step_el = step_el.key(step_key.clone());
            if has_max_count {
                step_el = step_el
                    .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                    .frame_motion(rune::Anim::INSTANT);
            }

            if clickable && let Some(orig) = ds.origin_index {
                let k_steps = self.key.clone();
                let on_chg = self.on_change.clone();
                let target_val = self.initial + orig;
                let w_key = step_key.clone();
                let should_wave = !is_dot && !is_nav && ds.item.icon.is_none();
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
                            crate::wave::trigger(&w_key);
                        }
                        if !controlled {
                            STEPS_CURRENT.with(|m| {
                                m.borrow_mut().insert(k_steps.clone(), target_val);
                            });
                        }
                        if let Some(h) = &on_chg {
                            h(s, target_val, tx);
                        }
                    }));
            } else if ds.item.disabled {
                step_el = step_el.disabled(true).cursor(Cursor::NotAllowed);
            } else if is_inline {
                step_el = step_el.cursor(Cursor::Pointer);
            }

            if is_inline && let Some(tip_text) = desc_for_tooltip {
                if let Some(ov_layer) = layer.as_deref_mut() {
                    step_el = Tooltip::new(format!("{}/tip-{idx}", self.key), tip_text, step_el)
                        .build(theme, ov_layer)
                        .grow(1.0)
                        .shrink()
                        .w(0.0)
                        .min_w(0.0);
                } else {
                    step_el = step_el.help(tip_text).help_delay(0.1);
                }
            }

            container = container.child(step_el);
            if horizontal && is_nav && !is_last {
                container = container.child(
                    AntIcon::new(&crate::icons::RIGHT)
                        .size(12.0)
                        .color(theme.color_text_disabled)
                        .build(theme),
                );
            } else if !horizontal && is_nav && !is_last {
                container = container.child(
                    row().w_full().justify_center().py(4.0).child(
                        AntIcon::new(&crate::icons::DOWN)
                            .size(10.0)
                            .color(theme.color_text_disabled)
                            .build(theme),
                    ),
                );
            }
        }

        container
    }
}
