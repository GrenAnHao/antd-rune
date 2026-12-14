//! Ant Design `Steps` (`Default`, `Dot`, `Navigation`, `Panel`, `Inline`, horizontal & vertical) (`Navigation`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, TextStyle, Tx, col, el, row, text};

use crate::icons::AntIcon;
use crate::layout::Breakpoint;
use crate::theme::AntTheme;

thread_local! {
    /// Uncontrolled step index fallback when `clickable(true)` is used without `on_change`.
    static STEPS_CURRENT: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
}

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
    title_placement: StepsTitlePlacement,
    status: Option<StepStatus>,
    percent: Option<f32>,
    small: bool,
    responsive: bool,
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
            title_placement: StepsTitlePlacement::Horizontal,
            status: None,
            percent: None,
            small: false,
            responsive: true,
            clickable_uncontrolled: false,
            on_change: None,
        }
    }

    pub fn direction(mut self, dir: StepsDirection) -> Self {
        self.direction = dir;
        self
    }

    pub fn steps_style(mut self, style: StepsStyle) -> Self {
        self.style = style;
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

    /// Displays progress percentage (`0..=100`) on the current `Process` step.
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
        let controlled = self.on_change.is_some();
        let current = if controlled || !self.clickable_uncontrolled {
            self.current
        } else {
            STEPS_CURRENT.with(|m| m.borrow().get(&self.key).copied().unwrap_or(self.current))
        };

        let count = self.items.len();
        let icon_sz: f32 = if self.small { 24.0 } else { 32.0 };
        let auto_vertical = self.responsive && theme.breakpoint() == Breakpoint::Xs && self.style != StepsStyle::Inline;
        let horizontal = self.direction == StepsDirection::Horizontal && !auto_vertical;
        let is_dot = matches!(self.style, StepsStyle::Dot | StepsStyle::Inline);
        let is_inline = self.style == StepsStyle::Inline;
        let is_nav = self.style == StepsStyle::Navigation;
        let is_panel = self.style == StepsStyle::Panel;
        let vert_label = horizontal && self.title_placement == StepsTitlePlacement::Vertical && !is_nav && !is_panel;
        let rail_thick = if is_dot { 2.0 } else { 1.0 };

        let title_base = if self.small || is_inline { theme.font_base() } else { theme.font_lg() };
        let title_active = TextStyle::new(title_base.size, 500.0).lh(title_base.line_height);
        let sub_font = if self.small { theme.font_sm() } else { theme.font_base() };
        let desc_font = if self.small || is_inline { theme.font_sm() } else { theme.font_base() };
        let icon_glyph_sz = if self.small { 12.0 } else { 14.0 };
        let num_font = if self.small { theme.font_sm() } else { theme.font_base() };
        let heading_h = if is_dot {
            title_base.line_height
        } else {
            icon_sz.max(title_base.line_height)
        };

        let resolved_statuses: Vec<StepStatus> = self
            .items
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                item.status.unwrap_or_else(|| {
                    if idx < current {
                        StepStatus::Finish
                    } else if idx == current {
                        self.status.unwrap_or(StepStatus::Process)
                    } else {
                        StepStatus::Wait
                    }
                })
            })
            .collect();

        let mut container = if horizontal {
            let mut r = row()
                .w_full()
                .items_start()
                .gap(if is_nav || is_panel {
                    if is_panel { 8.0 } else { 0.0 }
                } else if self.small || is_inline {
                    10.0
                } else {
                    16.0
                });
            if is_nav {
                r = r
                    .items_center()
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
            }
            r
        } else {
            col().w_full().gap(4.0)
        }
        .key(self.key.clone());

        for (idx, item) in self.items.into_iter().enumerate() {
            let status = resolved_statuses[idx];
            let next_status = resolved_statuses.get(idx + 1).copied();
            let is_last = idx + 1 == count;
            let clickable = !item.disabled && (self.on_change.is_some() || self.clickable_uncontrolled);
            let hover_text_c = (clickable && status != StepStatus::Process).then_some(
                if status == StepStatus::Error { theme.error.hover } else { theme.primary.hover },
            );

            let (badge_bg, badge_border, badge_fg, title_fg, desc_fg) = match status {
                StepStatus::Finish => (
                    if theme.wireframe { theme.color_bg_container } else { theme.primary.bg },
                    theme.primary.base,
                    theme.primary.base,
                    theme.color_text,
                    theme.color_text_secondary,
                ),
                StepStatus::Process => (
                    theme.primary.base,
                    theme.primary.base,
                    theme.components.button_primary_color,
                    theme.color_text,
                    theme.color_text,
                ),
                StepStatus::Error => (
                    theme.error.base,
                    theme.error.base,
                    theme.color_text_light_solid,
                    theme.error.base,
                    theme.error.base,
                ),
                StepStatus::Wait => (
                    Color::TRANSPARENT,
                    theme.color_border,
                    theme.color_text_tertiary,
                    theme.color_text_tertiary,
                    theme.color_text_tertiary,
                ),
            };

            let line_c = if next_status == Some(StepStatus::Error) {
                theme.error.base
            } else if status == StepStatus::Finish {
                theme.primary.base
            } else {
                theme.color_border_secondary
            };

            let indicator = if let Some(custom_ic) = item.icon {
                let ic_color = match status {
                    StepStatus::Finish | StepStatus::Process => theme.primary.base,
                    StepStatus::Error => theme.error.base,
                    StepStatus::Wait => theme.color_text_tertiary,
                };
                el().w(icon_sz)
                    .h(icon_sz)
                    .center()
                    .child(AntIcon::new(custom_ic).size(if self.small { 18.0 } else { 22.0 }).color(ic_color).spin(item.icon_spin).build(theme))
            } else if is_dot {
                let dot_sz = if is_inline { 6.0 } else if status == StepStatus::Process { 10.0 } else { 8.0 };
                let dot = el()
                    .w(dot_sz)
                    .h(dot_sz)
                    .radius(dot_sz * 0.5)
                    .fill(match status {
                        StepStatus::Wait => theme.color_text_quaternary,
                        StepStatus::Error => theme.error.base,
                        StepStatus::Finish | StepStatus::Process => theme.primary.base,
                    });
                el().w(12.0).h(heading_h).center().child(dot)
            } else {
                let inner = match status {
                    StepStatus::Finish => AntIcon::new(&crate::icons::CHECK).size(icon_glyph_sz).color(badge_fg).build(theme),
                    StepStatus::Error => AntIcon::new(&crate::icons::CLOSE).size(icon_glyph_sz).color(badge_fg).build(theme),
                    StepStatus::Process | StepStatus::Wait => {
                        text((self.initial + idx + 1).to_string()).font(num_font).color(badge_fg)
                    }
                };
                let mut circle = el()
                    .w(icon_sz)
                    .h(icon_sz)
                    .radius(icon_sz * 0.5)
                    .fill(badge_bg)
                    .border(1.0, badge_border)
                    .border_layout()
                    .center()
                    .child(inner);
                if status == StepStatus::Process && self.percent.is_some() {
                    circle = el()
                        .w(icon_sz + 6.0)
                        .h(icon_sz + 6.0)
                        .radius((icon_sz + 6.0) * 0.5)
                        .border(2.0, theme.primary.base)
                        .center()
                        .child(circle);
                }
                circle
            };

            let mut title_txt = text(item.title.clone())
                .font(if status == StepStatus::Process { title_active } else { title_base })
                .color(title_fg);
            if let Some(hc) = hover_text_c {
                title_txt = title_txt.group_color(hc);
            }

            let pct_badge = (status == StepStatus::Process)
                .then_some(self.percent)
                .flatten()
                .map(|p| {
                    el().px(5.0)
                        .py(1.0)
                        .radius(4.0)
                        .fill(theme.primary.bg)
                        .child(text(format!("{:.0}%", p)).font(theme.font_sm()).color(theme.primary.base))
                });

            let mut title_row = row().min_h(heading_h).center_y().gap(8.0).child(title_txt);
            if !is_nav && !is_panel && !vert_label && (!is_last || !horizontal) {
                title_row = title_row.w_full();
            }
            if let Some(sub) = item.sub_title {
                title_row = title_row.child(text(sub).font(sub_font).color(theme.color_text_tertiary));
            }
            if let Some(pb) = pct_badge {
                title_row = title_row.child(pb);
            }
            if horizontal && !is_last && !is_nav && !is_panel && !vert_label {
                title_row = title_row.child(
                    el().grow(1.0)
                        .shrink()
                        .w(0.0)
                        .min_w(16.0)
                        .h(rail_thick)
                        .ml(if self.small { 4.0 } else { 8.0 })
                        .fill(line_c),
                );
            }

            let mut text_col = col().gap(2.0).min_w(0.0);
            if vert_label {
                text_col = text_col.items_center();
            } else if !is_nav && !is_panel && (!is_last || !horizontal) {
                text_col = text_col.grow(1.0);
            }
            text_col = text_col.child(title_row);

            if let Some(desc) = item.description {
                if !is_inline {
                    let mut desc_txt = text(desc).font(desc_font).color(desc_fg).wrap();
                    if let Some(hc) = hover_text_c {
                        desc_txt = desc_txt.group_color(hc);
                    }
                    text_col = text_col.child(desc_txt);
                }
            }

            let mut step_el = if horizontal {
                if is_panel {
                    let panel_bg = if status == StepStatus::Process {
                        theme.primary.bg
                    } else if status == StepStatus::Error {
                        theme.error.bg
                    } else {
                        theme.color_fill_quaternary
                    };
                    let panel_border = if status == StepStatus::Process {
                        theme.primary.base
                    } else if status == StepStatus::Error {
                        theme.error.border
                    } else {
                        theme.color_border_secondary
                    };
                    row()
                        .grow(1.0)
                        .shrink()
                        .w(0.0)
                        .min_w(0.0)
                        .px(theme.padding_sm)
                        .py(theme.padding_xs)
                        .gap(10.0)
                        .center_y()
                        .radius(theme.border_radius_lg)
                        .fill(panel_bg)
                        .border(1.0, panel_border)
                        .child(indicator)
                        .child(text_col.grow(1.0))
                } else if is_nav {
                    row()
                        .grow(1.0)
                        .shrink()
                        .w(0.0)
                        .min_w(0.0)
                        .justify_center()
                        .center_y()
                        .py(theme.padding_sm)
                        .px(theme.padding_xs)
                        .gap(if self.small { 8.0 } else { 10.0 })
                        .border_sides(
                            [0.0, 0.0, 2.0, 0.0],
                            if status == StepStatus::Process { theme.primary.base } else { Color::TRANSPARENT },
                        )
                        .child(indicator)
                        .child(text_col)
                } else if vert_label {
                    let top_rail = row()
                        .w_full()
                        .center_y()
                        .gap(6.0)
                        .child(el().grow(1.0).h(rail_thick).fill(if idx > 0 {
                            if resolved_statuses[idx - 1] == StepStatus::Finish { theme.primary.base } else { theme.color_border_secondary }
                        } else {
                            Color::TRANSPARENT
                        }))
                        .child(indicator)
                        .child(el().grow(1.0).h(rail_thick).fill(if !is_last { line_c } else { Color::TRANSPARENT }));
                    col()
                        .grow(1.0)
                        .shrink()
                        .w(0.0)
                        .min_w(0.0)
                        .items_center()
                        .gap(6.0)
                        .child(top_rail)
                        .child(text_col)
                } else {
                    let mut r = row()
                        .items_start()
                        .gap(if self.small || is_inline { 6.0 } else { 10.0 })
                        .child(indicator)
                        .child(text_col);
                    if !is_last {
                        r = r.grow(1.0).shrink().w(0.0).min_w(icon_sz);
                    }
                    r
                }
            } else {
                let rail_col_w = if is_dot { 12.0 } else { icon_sz };
                let left_rail = col()
                    .w(rail_col_w)
                    .items_center()
                    .gap(4.0)
                    .child(indicator)
                    .children((!is_last).then(|| el().w(rail_thick).min_h(22.0).grow(1.0).fill(line_c)));
                row()
                    .w_full()
                    .items_stretch()
                    .gap(if is_dot { 12.0 } else { 16.0 })
                    .child(left_rail)
                    .child(text_col.pb(if is_last { 0.0 } else { 12.0 }))
            };

            let step_label = if item.title.trim().is_empty() {
                format!("Step {}", idx + 1)
            } else {
                item.title.clone()
            };
            step_el = step_el.key(format!("{}/step-{idx}", self.key));
            if clickable {
                let k_steps = self.key.clone();
                let on_chg = self.on_change.clone();
                step_el = step_el
                    .role("button")
                    .label(step_label)
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .on_press(rune::TxHandler::from_erased(move |s, tx| {
                        if !controlled {
                            STEPS_CURRENT.with(|m| {
                                m.borrow_mut().insert(k_steps.clone(), idx);
                            });
                        }
                        if let Some(h) = &on_chg {
                            h(s, idx, tx);
                        }
                    }));
            } else if item.disabled {
                step_el = step_el.disabled(true).cursor(Cursor::NotAllowed);
            }

            container = container.child(step_el);
            if horizontal && is_nav && !is_last {
                container = container.child(
                    AntIcon::new(&crate::icons::RIGHT)
                        .size(12.0)
                        .color(theme.color_text_disabled)
                        .build(theme),
                );
            }
        }
        container
    }
}
