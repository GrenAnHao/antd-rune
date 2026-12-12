//! Ant Design `Steps` (`Default`, `Navigation`, `Dot`, horizontal & vertical) (`Navigation`).

use std::rc::Rc;

use rune::{Color, Cursor, El, TextStyle, Tx, col, el, row, text};

use crate::icons::AntIcon;
use crate::theme::AntTheme;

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
}

/// One step item in `Steps`.
#[derive(Clone)]
pub struct StepItem {
    pub title: String,
    pub sub_title: Option<String>,
    pub description: Option<String>,
    pub status: Option<StepStatus>,
    pub disabled: bool,
}

impl StepItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            sub_title: None,
            description: None,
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
    items: Vec<StepItem>,
    direction: StepsDirection,
    style: StepsStyle,
    small: bool,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
}

impl Steps {
    pub fn new(key: impl Into<String>, current: usize, items: Vec<StepItem>) -> Self {
        Self {
            key: key.into(),
            current,
            items,
            direction: StepsDirection::Horizontal,
            style: StepsStyle::Default,
            small: false,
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

    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let count = self.items.len();
        let icon_sz: f32 = if self.small { 24.0 } else { 32.0 };
        let horizontal = self.direction == StepsDirection::Horizontal;
        let is_dot = self.style == StepsStyle::Dot;
        let is_nav = self.style == StepsStyle::Navigation;
        let rail_thick = if is_dot { 2.0 } else { 1.0 };

        let title_base = if self.small { theme.font_base() } else { theme.font_lg() };
        let title_active = TextStyle::new(title_base.size, 500.0).lh(title_base.line_height);
        let sub_font = if self.small { theme.font_sm() } else { theme.font_base() };
        let desc_font = if self.small { theme.font_sm() } else { theme.font_base() };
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
                    if idx < self.current {
                        StepStatus::Finish
                    } else if idx == self.current {
                        StepStatus::Process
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
                .gap(if is_nav {
                    0.0
                } else if self.small {
                    12.0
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
            let clickable = !item.disabled && self.on_change.is_some();
            let hover_text_c = (clickable && status != StepStatus::Process).then_some(
                if status == StepStatus::Error {
                    theme.error.hover
                } else {
                    theme.primary.hover
                },
            );

            let (badge_bg, badge_border, badge_fg, title_fg, desc_fg) = match status {
                StepStatus::Finish => (
                    if theme.wireframe {
                        theme.color_bg_container
                    } else {
                        theme.primary.bg
                    },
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

            let indicator = if is_dot {
                let dot_sz = if status == StepStatus::Process { 10.0 } else { 8.0 };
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
                    StepStatus::Finish => AntIcon::new(&crate::icons::CHECK)
                        .size(icon_glyph_sz)
                        .color(badge_fg)
                        .build(theme),
                    StepStatus::Error => AntIcon::new(&crate::icons::CLOSE)
                        .size(icon_glyph_sz)
                        .color(badge_fg)
                        .build(theme),
                    StepStatus::Process | StepStatus::Wait => {
                        text((idx + 1).to_string()).font(num_font).color(badge_fg)
                    }
                };
                el()
                    .w(icon_sz)
                    .h(icon_sz)
                    .radius(icon_sz * 0.5)
                    .fill(badge_bg)
                    .border(1.0, badge_border)
                    .border_layout()
                    .center()
                    .child(inner)
            };

            let mut title_txt = text(item.title.clone())
                .font(if status == StepStatus::Process {
                    title_active
                } else {
                    title_base
                })
                .color(title_fg);
            if let Some(hc) = hover_text_c {
                title_txt = title_txt.group_color(hc);
            }

            // `min_h(heading_h).center_y()` vertically centers both title text and the horizontal connecting
            // rail precisely on the 32px / 24px icon circle's midpoint.
            let mut title_row = row().min_h(heading_h).center_y().gap(8.0).child(title_txt);
            if !is_nav && (!is_last || !horizontal) {
                title_row = title_row.w_full();
            }
            if let Some(sub) = item.sub_title {
                title_row = title_row.child(text(sub).font(sub_font).color(theme.color_text_tertiary));
            }
            if horizontal && !is_last && !is_nav {
                title_row = title_row.child(
                    el()
                        .grow(1.0)
                        .shrink()
                        .w(0.0)
                        .min_w(16.0)
                        .h(rail_thick)
                        .ml(if self.small { 4.0 } else { 8.0 })
                        .fill(line_c),
                );
            }

            let mut text_col = col().gap(2.0).min_w(0.0);
            if !is_nav && (!is_last || !horizontal) {
                text_col = text_col.grow(1.0);
            }
            text_col = text_col.child(title_row);

            if let Some(desc) = item.description {
                let mut desc_txt = text(desc).font(desc_font).color(desc_fg).wrap();
                if let Some(hc) = hover_text_c {
                    desc_txt = desc_txt.group_color(hc);
                }
                text_col = text_col.child(desc_txt);
            }

            let mut step_el = if horizontal {
                if is_nav {
                    // Navigation steps share equal zero-basis flex columns across the header strip.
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
                            if status == StepStatus::Process {
                                theme.primary.base
                            } else {
                                Color::TRANSPARENT
                            },
                        )
                        .child(indicator)
                        .child(text_col)
                } else {
                    let mut r = row()
                        .items_start()
                        .gap(if self.small { 8.0 } else { 10.0 })
                        .child(indicator)
                        .child(text_col);
                    if !is_last {
                        // Zero flex-basis (`w(0.0)`) guarantees proportional connecting tails
                        // regardless of asymmetric title / subtitle / description lengths.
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
                step_el = step_el
                    .role("button")
                    .label(step_label)
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .focus_ring(2.0, 1.0, theme.primary.border);
                if let Some(h) = self.on_change.clone() {
                    step_el = step_el.on_press(rune::TxHandler::from_erased(move |s, tx| h(s, idx, tx)));
                }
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
