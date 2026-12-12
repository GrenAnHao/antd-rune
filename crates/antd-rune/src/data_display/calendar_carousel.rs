//! Ant Design `Calendar` and `Carousel` components (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};

use crate::data_entry::picker::CalendarDate;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, rgba};

// ─────────────────────────────────────────────────────────────────────────────
// Calendar
// ─────────────────────────────────────────────────────────────────────────────

/// Full-bleed or card `Calendar` display.
pub struct Calendar {
    key: String,
    selected: CalendarDate,
    today: CalendarDate,
    fullscreen: bool,
    on_select: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_month_step: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
}

impl Calendar {
    pub fn new(key: impl Into<String>, selected: CalendarDate) -> Self {
        Self {
            key: key.into(),
            selected,
            today: CalendarDate::new(2026, 12, 12),
            fullscreen: true,
            on_select: None,
            on_month_step: None,
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = today;
        self
    }

    pub fn fullscreen(mut self, full: bool) -> Self {
        self.fullscreen = full;
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| {
            f(s.downcast::<S>(), d, tx);
        }));
        self
    }

    pub fn on_month_step<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_month_step = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| {
            f(s.downcast::<S>(), d, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let cell_h = if self.fullscreen { 74.0 } else { 32.0 };
        let prev_d = self.selected.add_months(-1);
        let next_d = self.selected.add_months(1);

        let mut prev_btn = Button::icon_only(&crate::icons::LEFT)
            .key(format!("{}/prev", self.key))
            .size(ComponentSize::Small);
        let mut next_btn = Button::icon_only(&crate::icons::RIGHT)
            .key(format!("{}/next", self.key))
            .size(ComponentSize::Small);
        if let Some(h) = self.on_month_step.clone() {
            let h2 = h.clone();
            prev_btn = prev_btn.on_press_handler(rune::TxHandler::from_erased(move |s, tx| h(s, prev_d, tx)));
            next_btn = next_btn.on_press_handler(rune::TxHandler::from_erased(move |s, tx| h2(s, next_d, tx)));
        }

        let hdr = row()
            .w_full()
            .px(if self.fullscreen { 16.0 } else { 12.0 })
            .py(if self.fullscreen { 12.0 } else { 10.0 })
            .center_y()
            .justify_between()
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
            .child(
                text(format!("{} {}", CalendarDate::month_name(self.selected.month), self.selected.year))
                    .font(if self.fullscreen { theme.font_lg_strong() } else { theme.font_strong() })
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(prev_btn.build(theme).label("Previous month"))
                    .child(next_btn.build(theme).label("Next month")),
            );

        let week_hdr = row().w_full().px(8.0).pt(8.0).pb(4.0).gap(4.0).children(
            ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
                .into_iter()
                .map(|w| {
                    let mut col_hdr = el().w(0.0).grow(1.0).min_w(0.0);
                    col_hdr = if self.fullscreen {
                        col_hdr.pr(8.0).justify_end().center_y()
                    } else {
                        col_hdr.center()
                    };
                    col_hdr.child(text(w).font(theme.font_sm()).color(theme.color_text_secondary))
                }),
        );

        let first_of_month = CalendarDate::new(self.selected.year, self.selected.month, 1);
        let first_wd = first_of_month.weekday() as usize;
        let dim = CalendarDate::days_in_month(self.selected.year, self.selected.month) as usize;
        let prev_m = first_of_month.add_months(-1);
        let prev_dim = CalendarDate::days_in_month(prev_m.year, prev_m.month) as usize;
        let next_m = first_of_month.add_months(1);

        let mut grid = col().w_full().px(8.0).pt(2.0).pb(8.0).gap(4.0);
        for wk in 0..6 {
            let mut r = row().w_full().gap(4.0);
            for wd in 0..7 {
                let idx = wk * 7 + wd;
                let (d, in_month) = if idx < first_wd {
                    let day = (prev_dim - first_wd + idx + 1) as u8;
                    (CalendarDate::new(prev_m.year, prev_m.month, day), false)
                } else if idx < first_wd + dim {
                    let day = (idx - first_wd + 1) as u8;
                    (CalendarDate::new(self.selected.year, self.selected.month, day), true)
                } else {
                    let day = (idx - first_wd - dim + 1) as u8;
                    (CalendarDate::new(next_m.year, next_m.month, day), false)
                };

                let is_sel = in_month && d == self.selected;
                let is_today = d == self.today;
                let cell_key = if in_month {
                    format!("{}/d-{}", self.key, d.day)
                } else {
                    format!("{}/adj-{}-{}-{}", self.key, d.year, d.month, d.day)
                };

                if self.fullscreen {
                    let mut cell = col()
                        .key(cell_key)
                        .role("button")
                        .label(d.format_iso())
                        .w(0.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .h(cell_h)
                        .px(8.0)
                        .pt(4.0)
                        .pb(6.0)
                        .radius(2.0)
                        .fill(if is_sel { theme.primary.bg } else { Color::TRANSPARENT })
                        .hover_fill(if is_sel {
                            theme.primary.bg_hover
                        } else {
                            theme.color_fill_tertiary
                        })
                        .border_sides(
                            [2.0, 0.0, 0.0, 0.0],
                            if is_sel || is_today {
                                theme.primary.base
                            } else {
                                theme.color_border_secondary
                            },
                        )
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only();

                    let fg = if is_sel {
                        theme.primary.base
                    } else if in_month {
                        theme.color_text
                    } else {
                        theme.color_text_disabled
                    };
                    let mut num = el()
                        .px(4.0)
                        .h(22.0)
                        .radius(theme.border_radius_sm)
                        .center()
                        .child(
                            text(format!("{:02}", d.day))
                                .font(if is_sel || is_today { theme.font_strong() } else { theme.font_base() })
                                .color(fg),
                        );
                    if is_today && !is_sel {
                        num = num.border(1.0, theme.primary.base);
                    }
                    cell = cell.child(row().w_full().justify_end().child(num));
                    if let Some(sh) = self.on_select.clone() {
                        cell = cell.on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, d, tx)));
                    }
                    r = r.child(cell);
                } else {
                    let (bg, hover_bg, fg) = if is_sel {
                        (
                            theme.primary.base,
                            theme.primary.hover,
                            theme.components.button_primary_color,
                        )
                    } else if in_month {
                        (Color::TRANSPARENT, theme.color_fill_tertiary, theme.color_text)
                    } else {
                        (Color::TRANSPARENT, theme.color_fill_tertiary, theme.color_text_disabled)
                    };
                    let mut pill = el()
                        .key(cell_key)
                        .role("button")
                        .label(d.format_iso())
                        .min_w(26.0)
                        .h(24.0)
                        .px(4.0)
                        .radius(theme.border_radius_sm)
                        .center()
                        .fill(bg)
                        .hover_fill(hover_bg)
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .child(
                            text(format!("{}", d.day))
                                .font(if is_sel { theme.font_strong() } else { theme.font_base() })
                                .color(fg),
                        );
                    if is_today && !is_sel {
                        pill = pill.border(1.0, theme.primary.base);
                    }
                    if let Some(sh) = self.on_select.clone() {
                        pill = pill.on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, d, tx)));
                    }
                    r = r.child(el().w(0.0).grow(1.0).min_w(0.0).h(cell_h).center().child(pill));
                }
            }
            grid = grid.child(r);
        }

        col()
            .key(self.key)
            .w_full()
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .child(hdr)
            .child(week_hdr)
            .child(grid)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Carousel
// ─────────────────────────────────────────────────────────────────────────────

/// Slide `Carousel` with prev/next arrows and animated pill dot indicators.
pub struct Carousel {
    key: String,
    active: usize,
    slides: Vec<El>,
    height: f32,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
}

impl Carousel {
    pub fn new(key: impl Into<String>, active: usize, slides: Vec<El>) -> Self {
        Self {
            key: key.into(),
            active,
            slides,
            height: 160.0,
            on_change: None,
        }
    }

    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx);
        }));
        self
    }

    pub fn build(mut self, theme: &AntTheme) -> El {
        let len = self.slides.len().max(1);
        let cur = self.active % len;
        let active_el = self.slides.drain(..).nth(cur).unwrap_or_else(el);

        let prev_idx = (cur + len - 1) % len;
        let next_idx = (cur + 1) % len;

        let mut dots = row().gap(8.0).center_y();
        for i in 0..len {
            let is_cur = i == cur;
            let mut dot = el()
                .key(format!("{}/dot-{i}", self.key))
                .role("button")
                .label(format!("Slide {}", i + 1))
                .w(if is_cur { 24.0 } else { 16.0 })
                .h(3.0)
                .radius(1.5)
                .fill(if is_cur {
                    theme.color_text_light_solid
                } else {
                    Color::WHITE.alpha(0.35)
                })
                .hover_fill(if is_cur {
                    theme.color_text_light_solid
                } else {
                    Color::WHITE.alpha(0.75)
                })
                .motion(rune::tok::motion::SNAPPY)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only();
            if let Some(ch) = self.on_change.clone() {
                dot = dot.on_press(rune::TxHandler::from_erased(move |s, tx| ch(s, i, tx)));
            }
            dots = dots.child(dot);
        }

        let nav_arrow = |sub: &str, glyph: &'static rune::Icon, target: usize| {
            let mut b = el()
                .key(format!("{}/{sub}", self.key))
                .role("button")
                .label(sub.to_owned())
                .w(28.0)
                .h(28.0)
                .radius(14.0)
                .center()
                .fill(rgba(0, 0, 0, 0.25))
                .hover_fill(rgba(0, 0, 0, 0.50))
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(
                    AntIcon::new(glyph)
                        .size(13.0)
                        .color(Color::WHITE.alpha(0.78))
                        .group_color(Color::WHITE)
                        .build(theme),
                );
            if let Some(ch) = self.on_change.clone() {
                b = b.on_press(rune::TxHandler::from_erased(move |s, tx| ch(s, target, tx)));
            }
            b
        };

        el()
            .key(self.key.clone())
            .w_full()
            .h(self.height)
            .radius(theme.border_radius_lg)
            .clip_x()
            .clip_y()
            .child(active_el.w_full().h_full())
            .child(
                nav_arrow("prev", &crate::icons::LEFT, prev_idx)
                    .pin(Some(10.0), Some(self.height * 0.5 - 14.0), None, None),
            )
            .child(
                nav_arrow("next", &crate::icons::RIGHT, next_idx)
                    .pin(None, Some(self.height * 0.5 - 14.0), Some(10.0), None),
            )
            .child(
                row()
                    .w_full()
                    .justify_center()
                    .pin(Some(0.0), None, Some(0.0), Some(12.0))
                    .child(dots),
            )
    }
}
