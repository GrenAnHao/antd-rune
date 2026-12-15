//! Ant Design `Calendar` (card / fullscreen + month/year mode) and `Carousel`
//! (arrows, 4 dot positions, fade, autoplay badge, uncontrolled fallback) (`Data Display`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, LoopSpec, Transition, Tx, col, el, row, text};

use crate::data_entry::picker::CalendarDate;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, rgba};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarMode {
    #[default]
    Month,
    Year,
}

#[derive(Clone, Copy, Debug)]
struct CalendarUiState {
    selected: CalendarDate,
    mode: CalendarMode,
}

thread_local! {
    static CALENDAR_UI: RefCell<HashMap<String, CalendarUiState>> = RefCell::new(HashMap::new());
    static CAROUSEL_UI: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Calendar` and `Carousel` state caches (for tests).
pub fn clear_calendar_carousel_cache() {
    CALENDAR_UI.with(|m| m.borrow_mut().clear());
    CAROUSEL_UI.with(|m| m.borrow_mut().clear());
}

type CellRenderFn = Rc<dyn Fn(CalendarDate, &AntTheme) -> Option<El>>;
type ModeChangeFn = Rc<dyn Fn(rune::StateAccess<'_>, CalendarMode, &mut Tx)>;

// ─────────────────────────────────────────────────────────────────────────────
// Calendar
// ─────────────────────────────────────────────────────────────────────────────

/// Full-bleed or card `Calendar` display with `Month`/`Year` mode toggle and uncontrolled fallback.
pub struct Calendar {
    key: String,
    selected: CalendarDate,
    today: CalendarDate,
    fullscreen: bool,
    mode: Option<CalendarMode>,
    cell_render: Option<CellRenderFn>,
    on_select: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_month_step: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_mode_change: Option<ModeChangeFn>,
}

impl Calendar {
    pub fn new(key: impl Into<String>, selected: CalendarDate) -> Self {
        Self {
            key: key.into(),
            selected,
            today: CalendarDate::new(2026, 12, 12),
            fullscreen: true,
            mode: None,
            cell_render: None,
            on_select: None,
            on_month_step: None,
            on_mode_change: None,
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

    pub fn mode(mut self, mode: CalendarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Optional cell content renderer for fullscreen notice/event calendars (`calendar/demo/notice-calendar.tsx`).
    pub fn cell_render(mut self, f: impl Fn(CalendarDate, &AntTheme) -> Option<El> + 'static) -> Self {
        self.cell_render = Some(Rc::new(f));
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

    pub fn on_mode_change<S: 'static>(mut self, f: impl Fn(&mut S, CalendarMode, &mut Tx) + 'static) -> Self {
        self.on_mode_change = Some(Rc::new(move |s: rune::StateAccess<'_>, m, tx| {
            f(s.downcast::<S>(), m, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let cached = CALENDAR_UI.with(|m| m.borrow().get(&self.key).copied());
        let cur_date = if self.on_select.is_some() || self.on_month_step.is_some() {
            self.selected
        } else {
            cached.map(|c| c.selected).unwrap_or(self.selected)
        };
        let cur_mode = if self.on_mode_change.is_some() {
            self.mode.unwrap_or(CalendarMode::Month)
        } else {
            cached
                .map(|c| c.mode)
                .unwrap_or_else(|| self.mode.unwrap_or(CalendarMode::Month))
        };

        let key_sel = self.key.clone();
        let user_select = self.on_select.clone();
        let emit_select: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)> = Rc::new(move |s, d, tx| {
            if let Some(cb) = &user_select {
                cb(s, d, tx);
            } else {
                CALENDAR_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let entry = map.entry(key_sel.clone()).or_insert(CalendarUiState {
                        selected: cur_date,
                        mode: cur_mode,
                    });
                    entry.selected = d;
                });
            }
        });

        let key_step = self.key.clone();
        let user_step = self.on_month_step.clone();
        let emit_step: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)> = Rc::new(move |s, d, tx| {
            if let Some(cb) = &user_step {
                cb(s, d, tx);
            } else {
                CALENDAR_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let entry = map.entry(key_step.clone()).or_insert(CalendarUiState {
                        selected: cur_date,
                        mode: cur_mode,
                    });
                    entry.selected = d;
                });
            }
        });

        let key_mode = self.key.clone();
        let user_mode = self.on_mode_change.clone();
        let emit_mode: ModeChangeFn = Rc::new(move |s, mode, tx| {
            if let Some(cb) = &user_mode {
                cb(s, mode, tx);
            } else {
                CALENDAR_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let entry = map.entry(key_mode.clone()).or_insert(CalendarUiState {
                        selected: cur_date,
                        mode: cur_mode,
                    });
                    entry.mode = mode;
                });
            }
        });

        let step_delta = if cur_mode == CalendarMode::Year { 12 } else { 1 };
        let prev_d = cur_date.add_months(-step_delta);
        let next_d = cur_date.add_months(step_delta);

        let es1 = emit_step.clone();
        let es2 = emit_step;
        let prev_btn = Button::icon_only(&crate::icons::LEFT)
            .key(format!("{}/prev", self.key))
            .size(ComponentSize::Small)
            .on_press_handler(rune::TxHandler::from_erased(move |s, tx| es1(s, prev_d, tx)))
            .build(theme)
            .label(if cur_mode == CalendarMode::Year { "Previous year" } else { "Previous month" });
        let next_btn = Button::icon_only(&crate::icons::RIGHT)
            .key(format!("{}/next", self.key))
            .size(ComponentSize::Small)
            .on_press_handler(rune::TxHandler::from_erased(move |s, tx| es2(s, next_d, tx)))
            .build(theme)
            .label(if cur_mode == CalendarMode::Year { "Next year" } else { "Next month" });

        let mode_pill = |sub: &str, lbl: &str, target: CalendarMode| {
            let active = cur_mode == target;
            let em = emit_mode.clone();
            el()
                .key(format!("{}/mode-{sub}", self.key))
                .role("radio")
                .label(lbl.to_owned())
                .checked(active)
                .h(24.0)
                .px(8.0)
                .center()
                .radius(theme.border_radius_sm)
                .fill(if active { theme.primary.bg } else { Color::TRANSPARENT })
                .hover_fill(if active { theme.primary.bg } else { theme.color_fill_tertiary })
                .border(1.0, if active { theme.primary.base } else { Color::TRANSPARENT })
                .border_layout()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |s, tx| em(s, target, tx)))
                .child(
                    text(lbl)
                        .font(theme.font_sm())
                        .color(if active { theme.primary.base } else { theme.color_text_secondary }),
                )
        };
        let mode_switch = row()
            .gap(2.0)
            .padding(2.0)
            .radius(theme.border_radius)
            .fill(theme.color_fill_quaternary)
            .border(1.0, theme.color_border_secondary)
            .child(mode_pill("month", "Month", CalendarMode::Month))
            .child(mode_pill("year", "Year", CalendarMode::Year));

        let hdr_title = if cur_mode == CalendarMode::Year {
            format!("{}", cur_date.year)
        } else {
            format!("{} {}", CalendarDate::month_name(cur_date.month), cur_date.year)
        };
        let hdr = row()
            .w_full()
            .flex_wrap()
            .px(if self.fullscreen { 16.0 } else { 12.0 })
            .py(if self.fullscreen { 12.0 } else { 10.0 })
            .gap(8.0)
            .center_y()
            .justify_between()
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
            .child(
                text(hdr_title)
                    .font(if self.fullscreen { theme.font_lg_strong() } else { theme.font_strong() })
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22)),
            )
            .child(
                row()
                    .gap(8.0)
                    .center_y()
                    .child(mode_switch)
                    .child(row().gap(4.0).child(prev_btn).child(next_btn)),
            );

        let body = if cur_mode == CalendarMode::Year {
            self.render_year_grid(cur_date, emit_select, theme)
        } else {
            self.render_month_grid(cur_date, emit_select, theme)
        };

        col()
            .key(self.key)
            .w_full()
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .child(hdr)
            .child(body)
    }

    fn render_year_grid(
        &self,
        cur_date: CalendarDate,
        emit_select: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>,
        theme: &AntTheme,
    ) -> El {
        let cell_h = if self.fullscreen { 84.0 } else { 42.0 };
        let mut grid = col()
            .key(format!("{}/year-grid", self.key))
            .w_full()
            .padding(if self.fullscreen { 12.0 } else { 8.0 })
            .gap(8.0);
        for row_idx in 0..4 {
            let mut r = row().w_full().gap(8.0);
            for col_idx in 0..3 {
                let m = (row_idx * 3 + col_idx + 1) as u8;
                let max_d = CalendarDate::days_in_month(cur_date.year, m);
                let target = CalendarDate::new(cur_date.year, m, cur_date.day.min(max_d));
                let is_sel = m == cur_date.month;
                let is_this_month = cur_date.year == self.today.year && m == self.today.month;
                let sh = emit_select.clone();
                let mut cell = el()
                    .key(format!("{}/m-{m}", self.key))
                    .role("button")
                    .label(format!("{} {}", CalendarDate::month_name(m), cur_date.year))
                    .w(0.0)
                    .grow(1.0)
                    .min_w(0.0)
                    .h(cell_h)
                    .radius(theme.border_radius)
                    .center()
                    .fill(if is_sel {
                        if self.fullscreen { theme.primary.bg } else { theme.primary.base }
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover_fill(if is_sel {
                        if self.fullscreen { theme.primary.bg_hover } else { theme.primary.hover }
                    } else {
                        theme.color_fill_tertiary
                    })
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, target, tx)));
                if self.fullscreen {
                    cell = cell.border_sides(
                        [2.0, 0.0, 0.0, 0.0],
                        if is_sel || is_this_month {
                            theme.primary.base
                        } else {
                            theme.color_border_secondary
                        },
                    );
                } else if is_this_month && !is_sel {
                    cell = cell.border(1.0, theme.primary.base);
                }
                let fg = if is_sel {
                    if self.fullscreen {
                        theme.primary.base
                    } else {
                        theme.components.button_primary_color
                    }
                } else {
                    theme.color_text
                };
                cell = cell.child(
                    text(CalendarDate::month_name(m))
                        .font(if is_sel || is_this_month { theme.font_strong() } else { theme.font_base() })
                        .color(fg),
                );
                r = r.child(cell);
            }
            grid = grid.child(r);
        }
        grid
    }

    fn render_month_grid(
        &self,
        cur_date: CalendarDate,
        emit_select: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>,
        theme: &AntTheme,
    ) -> El {
        let cell_h = if self.fullscreen { 78.0 } else { 32.0 };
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

        let first_of_month = CalendarDate::new(cur_date.year, cur_date.month, 1);
        let first_wd = first_of_month.weekday() as usize;
        let dim = CalendarDate::days_in_month(cur_date.year, cur_date.month) as usize;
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
                    (CalendarDate::new(cur_date.year, cur_date.month, day), true)
                } else {
                    let day = (idx - first_wd - dim + 1) as u8;
                    (CalendarDate::new(next_m.year, next_m.month, day), false)
                };

                let is_sel = in_month && d == cur_date;
                let is_today = d == self.today;
                let cell_key = if in_month {
                    format!("{}/d-{}", self.key, d.day)
                } else {
                    format!("{}/adj-{}-{}-{}", self.key, d.year, d.month, d.day)
                };
                let sh = emit_select.clone();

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
                        .pb(4.0)
                        .gap(2.0)
                        .clip_y()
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
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, d, tx)));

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
                    if in_month {
                        if let Some(ref render_fn) = self.cell_render {
                            if let Some(extra) = render_fn(d, theme) {
                                cell = cell.child(extra);
                            }
                        }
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
                        .on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, d, tx)))
                        .child(
                            text(format!("{}", d.day))
                                .font(if is_sel { theme.font_strong() } else { theme.font_base() })
                                .color(fg),
                        );
                    if is_today && !is_sel {
                        pill = pill.border(1.0, theme.primary.base);
                    }
                    r = r.child(el().w(0.0).grow(1.0).min_w(0.0).h(cell_h).center().child(pill));
                }
            }
            grid = grid.child(r);
        }

        col()
            .key(format!("{}/month-grid", self.key))
            .w_full()
            .child(week_hdr)
            .child(grid)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Carousel
// ─────────────────────────────────────────────────────────────────────────────

/// Indicator placement for `Carousel` (`Top`, `Bottom`, `Left`, `Right`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DotPosition {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

/// Slide `Carousel` with configurable arrows, 4 dot positions, fade transition, autoplay indicator,
/// and uncontrolled fallback.
pub struct Carousel {
    key: String,
    active: usize,
    slides: Vec<El>,
    height: f32,
    arrows: bool,
    dots: bool,
    dot_position: DotPosition,
    autoplay: bool,
    fade: bool,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
}

impl Carousel {
    pub fn new(key: impl Into<String>, active: usize, slides: Vec<El>) -> Self {
        Self {
            key: key.into(),
            active,
            slides,
            height: 160.0,
            arrows: true,
            dots: true,
            dot_position: DotPosition::Bottom,
            autoplay: false,
            fade: false,
            on_change: None,
        }
    }

    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }

    pub fn arrows(mut self, arrows: bool) -> Self {
        self.arrows = arrows;
        self
    }

    pub fn dots(mut self, dots: bool) -> Self {
        self.dots = dots;
        self
    }

    pub fn dot_position(mut self, pos: DotPosition) -> Self {
        self.dot_position = pos;
        self
    }

    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }

    pub fn fade(mut self, fade: bool) -> Self {
        self.fade = fade;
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
        let effective_active = if self.on_change.is_some() {
            self.active
        } else {
            CAROUSEL_UI.with(|m| m.borrow().get(&self.key).copied().unwrap_or(self.active))
        };
        let cur = effective_active % len;
        let active_el = self.slides.drain(..).nth(cur).unwrap_or_else(el).w_full().h_full();
        let active_el = if self.fade && theme.motion {
            el().key(format!("{}/slide-{cur}", self.key))
                .w_full()
                .h_full()
                .animated_changes()
                .transition(Transition::opacity())
                .child(active_el.instant_changes())
        } else {
            active_el
        };

        let prev_idx = (cur + len - 1) % len;
        let next_idx = (cur + 1) % len;

        let k_chg = self.key.clone();
        let user_chg = self.on_change.clone();
        let emit_change: Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)> = Rc::new(move |s, idx, tx| {
            if let Some(cb) = &user_chg {
                cb(s, idx, tx);
            } else {
                CAROUSEL_UI.with(|m| {
                    m.borrow_mut().insert(k_chg.clone(), idx);
                });
            }
        });

        let mut root = el()
            .key(self.key.clone())
            .w_full()
            .h(self.height)
            .radius(theme.border_radius_lg)
            .clip_soft(0.0)
            .child(active_el);

        if self.arrows {
            let nav_arrow = |sub: &str, glyph: &'static rune::Icon, target: usize| {
                let ec = emit_change.clone();
                el()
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
                    .on_press(rune::TxHandler::from_erased(move |s, tx| ec(s, target, tx)))
                    .child(
                        AntIcon::new(glyph)
                            .size(13.0)
                            .color(Color::WHITE.alpha(0.78))
                            .group_color(Color::WHITE)
                            .build(theme),
                    )
            };
            root = root
                .child(
                    nav_arrow("prev", &crate::icons::LEFT, prev_idx)
                        .pin(Some(10.0), Some(self.height * 0.5 - 14.0), None, None),
                )
                .child(
                    nav_arrow("next", &crate::icons::RIGHT, next_idx)
                        .pin(None, Some(self.height * 0.5 - 14.0), Some(10.0), None),
                );
        }

        if self.autoplay {
            let mut pulse = el().w(6.0).h(6.0).radius(3.0).fill(theme.color_text_light_solid);
            if theme.motion {
                pulse = pulse.looping(LoopSpec::opacity(1.8, 0.0, 0.25, 1.0));
            }
            root = root.child(
                row()
                    .key(format!("{}/autoplay-badge", self.key))
                    .pin(None, Some(10.0), Some(12.0), None)
                    .px(8.0)
                    .h(20.0)
                    .gap(5.0)
                    .center_y()
                    .radius(10.0)
                    .fill(rgba(0, 0, 0, 0.35))
                    .child(pulse)
                    .child(text("Auto").font(rune::TextStyle::new(11.0, 500.0)).color(Color::WHITE)),
            );
        }

        if self.dots {
            let vertical = matches!(self.dot_position, DotPosition::Left | DotPosition::Right);
            let mut dots_box = if vertical { col().gap(8.0).items_center() } else { row().gap(8.0).center_y() };
            for i in 0..len {
                let is_cur = i == cur;
                let ec = emit_change.clone();
                let (dw, dh) = if vertical {
                    (3.0, if is_cur { 24.0 } else { 16.0 })
                } else {
                    (if is_cur { 24.0 } else { 16.0 }, 3.0)
                };
                let mut dot = el()
                    .key(format!("{}/dot-{i}", self.key))
                    .role("button")
                    .label(format!("Slide {}", i + 1))
                    .w(dw)
                    .h(dh)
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
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| ec(s, i, tx)));
                if theme.motion {
                    dot = dot.animated_changes();
                }
                dots_box = dots_box.child(dot);
            }

            let dots_wrap = match self.dot_position {
                DotPosition::Bottom => row()
                    .w_full()
                    .justify_center()
                    .pin(Some(0.0), None, Some(0.0), Some(12.0))
                    .child(dots_box),
                DotPosition::Top => row()
                    .w_full()
                    .justify_center()
                    .pin(Some(0.0), Some(12.0), Some(0.0), None)
                    .child(dots_box),
                DotPosition::Left => col()
                    .h_full()
                    .justify_center()
                    .pin(Some(12.0), Some(0.0), None, Some(0.0))
                    .child(dots_box),
                DotPosition::Right => col()
                    .h_full()
                    .justify_center()
                    .pin(None, Some(0.0), Some(12.0), Some(0.0))
                    .child(dots_box),
            };
            root = root.child(dots_wrap);
        }
        root
    }
}
