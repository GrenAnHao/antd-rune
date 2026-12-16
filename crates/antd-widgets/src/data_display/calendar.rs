//! Ant Design `Calendar` (card / fullscreen + month/year mode, lazy `cx.locale()` weekday/month
//! formatting, `first_day_of_week` rotation, `month_before_year`, `WidgetStore` uncontrolled state).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};

use crate::context::UiCtx;
use antd_tokens::CalendarDate;
use crate::general::Button;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Semantic sub-parts of [`Calendar`] customisable via [`PartModifiers<CalendarPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarPart {
    Root,
    Header,
    Grid,
    Cell,
}

/// Context passed to [`Calendar::header_render`] (`calendar/demo/customize-header.tsx`).
#[derive(Clone)]
pub struct CalendarHeaderCtx {
    pub value: CalendarDate,
    pub mode: CalendarMode,
    emit_date: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>,
    emit_mode: ModeChangeFn,
}

impl CalendarHeaderCtx {
    pub fn set_date(&self, s: rune::StateAccess<'_>, date: CalendarDate, tx: &mut Tx) {
        (self.emit_date)(s, date, tx);
    }

    pub fn set_mode(&self, s: rune::StateAccess<'_>, mode: CalendarMode, tx: &mut Tx) {
        (self.emit_mode)(s, mode, tx);
    }
}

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

type CellRenderFn = Rc<dyn Fn(CalendarDate, &AntTheme) -> Option<El>>;
type CellRenderCtxFn = Rc<dyn Fn(CalendarDate, &UiCtx) -> Option<El>>;
type HeaderRenderFn = Rc<dyn Fn(&CalendarHeaderCtx, &UiCtx) -> El>;
type ModeChangeFn = Rc<dyn Fn(rune::StateAccess<'_>, CalendarMode, &mut Tx)>;

/// Full-bleed or card `Calendar` display with `Month`/`Year` mode toggle, `show_week` ISO column,
/// custom `header_render`, lazy `cx.locale()` formatting, and `WidgetStore`-backed uncontrolled fallback.
pub struct Calendar {
    key: String,
    selected: CalendarDate,
    today: CalendarDate,
    fullscreen: bool,
    show_today: bool,
    show_week: bool,
    mode: Option<CalendarMode>,
    today_label: Option<String>,
    month_label: Option<String>,
    year_label: Option<String>,
    cell_render: Option<CellRenderFn>,
    cell_render_ctx: Option<CellRenderCtxFn>,
    header_render: Option<HeaderRenderFn>,
    on_select: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_month_step: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_mode_change: Option<ModeChangeFn>,
    parts: PartModifiers<CalendarPart>,
}

impl Calendar {
    pub fn new(key: impl Into<String>, selected: CalendarDate) -> Self {
        Self {
            key: key.into(),
            selected,
            today: CalendarDate::new(2026, 12, 12),
            fullscreen: true,
            show_today: true,
            show_week: false,
            mode: None,
            today_label: None,
            month_label: None,
            year_label: None,
            cell_render: None,
            cell_render_ctx: None,
            header_render: None,
            on_select: None,
            on_month_step: None,
            on_mode_change: None,
            parts: PartModifiers::default(),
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

    /// Shows or hides the quick `"Today"` jump button in the header (default `true`).
    pub fn show_today(mut self, show: bool) -> Self {
        self.show_today = show;
        self
    }

    /// Prepends an ISO-8601 week number column to each week row (`calendar/demo/week.tsx`).
    pub fn show_week(mut self, show: bool) -> Self {
        self.show_week = show;
        self
    }

    pub fn mode(mut self, mode: CalendarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Overrides the header `"Today"` button label (defaults to `cx.locale().calendar.today`).
    pub fn today_label(mut self, label: impl Into<String>) -> Self {
        self.today_label = Some(label.into());
        self
    }

    /// Overrides the `"Month"` mode label (defaults to `cx.locale().calendar.month`).
    pub fn month_label(mut self, label: impl Into<String>) -> Self {
        self.month_label = Some(label.into());
        self
    }

    /// Overrides the `"Year"` mode label (defaults to `cx.locale().calendar.year`).
    pub fn year_label(mut self, label: impl Into<String>) -> Self {
        self.year_label = Some(label.into());
        self
    }

    /// Optional cell content renderer for fullscreen notice/event calendars (`calendar/demo/notice-calendar.tsx`).
    pub fn cell_render(mut self, f: impl Fn(CalendarDate, &AntTheme) -> Option<El> + 'static) -> Self {
        self.cell_render = Some(Rc::new(f));
        self
    }

    /// Context-aware cell content renderer receiving `&UiCtx`.
    pub fn cell_render_ctx(mut self, f: impl Fn(CalendarDate, &UiCtx) -> Option<El> + 'static) -> Self {
        self.cell_render_ctx = Some(Rc::new(f));
        self
    }

    /// Customises the top header controls (`calendar/demo/customize-header.tsx`).
    pub fn header_render(mut self, f: impl Fn(&CalendarHeaderCtx, &UiCtx) -> El + 'static) -> Self {
        self.header_render = Some(Rc::new(f));
        self
    }

    /// Customises semantic sub-parts (`Root`, `Header`, `Grid`, `Cell`).
    pub fn parts(mut self, parts: PartModifiers<CalendarPart>) -> Self {
        self.parts = parts;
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let cal_loc = &cx.locale().calendar;
        let store = cx.store();
        let scope = cx.scope();

        let cached = store.get::<CalendarUiState>(scope, &self.key);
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

        let store_sel = store.clone();
        let scope_sel = scope.to_owned();
        let key_sel = self.key.clone();
        let user_select = self.on_select.clone();
        let emit_select: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)> = Rc::new(move |s, d, tx| {
            if let Some(cb) = &user_select {
                cb(s, d, tx);
            } else {
                store_sel.update(
                    &scope_sel,
                    &key_sel,
                    || CalendarUiState {
                        selected: cur_date,
                        mode: cur_mode,
                    },
                    |entry| entry.selected = d,
                );
            }
        });

        let store_step = store.clone();
        let scope_step = scope.to_owned();
        let key_step = self.key.clone();
        let user_step = self.on_month_step.clone();
        let emit_step: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)> = Rc::new(move |s, d, tx| {
            if let Some(cb) = &user_step {
                cb(s, d, tx);
            } else {
                store_step.update(
                    &scope_step,
                    &key_step,
                    || CalendarUiState {
                        selected: cur_date,
                        mode: cur_mode,
                    },
                    |entry| entry.selected = d,
                );
            }
        });

        let store_mode = store.clone();
        let scope_mode = scope.to_owned();
        let key_mode = self.key.clone();
        let user_mode = self.on_mode_change.clone();
        let emit_mode: ModeChangeFn = Rc::new(move |s, mode, tx| {
            if let Some(cb) = &user_mode {
                cb(s, mode, tx);
            } else {
                store_mode.update(
                    &scope_mode,
                    &key_mode,
                    || CalendarUiState {
                        selected: cur_date,
                        mode: cur_mode,
                    },
                    |entry| entry.mode = mode,
                );
            }
        });

        let step_delta = if cur_mode == CalendarMode::Year { 12 } else { 1 };
        let prev_d = cur_date.add_months(-step_delta);
        let next_d = cur_date.add_months(step_delta);
        let prev_lbl = if cur_mode == CalendarMode::Year {
            cal_loc.previous_year.clone()
        } else {
            cal_loc.previous_month.clone()
        };
        let next_lbl = if cur_mode == CalendarMode::Year {
            cal_loc.next_year.clone()
        } else {
            cal_loc.next_month.clone()
        };

        let es1 = emit_step.clone();
        let es2 = emit_step;
        let prev_btn = Button::icon_only(&crate::icons::LEFT)
            .key(format!("{}/prev", self.key))
            .size(ComponentSize::Small)
            .on_press_handler(rune::TxHandler::from_erased(move |s, tx| es1(s, prev_d, tx)))
            .build(cx)
            .label(prev_lbl);
        let next_btn = Button::icon_only(&crate::icons::RIGHT)
            .key(format!("{}/next", self.key))
            .size(ComponentSize::Small)
            .on_press_handler(rune::TxHandler::from_erased(move |s, tx| es2(s, next_d, tx)))
            .build(cx)
            .label(next_lbl);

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

        let month_txt = self
            .month_label
            .as_deref()
            .unwrap_or(cal_loc.month.as_str());
        let year_txt = self
            .year_label
            .as_deref()
            .unwrap_or(cal_loc.year.as_str());
        let mode_switch = row()
            .gap(2.0)
            .padding(2.0)
            .radius(theme.border_radius)
            .fill(theme.color_fill_quaternary)
            .border(1.0, theme.color_border_secondary)
            .child(mode_pill("month", month_txt, CalendarMode::Month))
            .child(mode_pill("year", year_txt, CalendarMode::Year));

        let today_btn = self.show_today.then(|| {
            let today_txt = self
                .today_label
                .as_deref()
                .unwrap_or(cal_loc.today.as_str());
            let today_d = self.today;
            let es_today = emit_select.clone();
            el()
                .key(format!("{}/today", self.key))
                .role("button")
                .label(today_txt.to_owned())
                .h(24.0)
                .px(8.0)
                .center()
                .radius(theme.border_radius_sm)
                .fill(Color::TRANSPARENT)
                .hover_fill(theme.color_fill_tertiary)
                .border(1.0, theme.color_border_secondary)
                .border_layout()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |s, tx| es_today(s, today_d, tx)))
                .child(text(today_txt).font(theme.font_sm()).color(theme.primary.base))
        });

        let hdr = if let Some(custom_hdr) = &self.header_render {
            let hctx = CalendarHeaderCtx {
                value: cur_date,
                mode: cur_mode,
                emit_date: emit_select.clone(),
                emit_mode: emit_mode.clone(),
            };
            el().w_full()
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
                .child(custom_hdr(&hctx, cx))
        } else {
            let hdr_title = if cur_mode == CalendarMode::Year {
                cal_loc.format_year(cur_date.year)
            } else {
                cal_loc.format_year_month(cur_date.year, cur_date.month)
            };
            row()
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
                        .flex_wrap()
                        .gap(6.0)
                        .center_y()
                        .children(today_btn)
                        .child(mode_switch)
                        .child(row().gap(4.0).child(prev_btn).child(next_btn)),
                )
        };
        let hdr = self.parts.apply_part(CalendarPart::Header, hdr, theme);

        let body = if cur_mode == CalendarMode::Year {
            self.render_year_grid(cur_date, emit_select, cx)
        } else {
            self.render_month_grid(cur_date, emit_select, cx)
        };
        let body = self.parts.apply_part(CalendarPart::Grid, body, theme);

        let mut root = col()
            .key(self.key)
            .w_full()
            .fill(theme.color_bg_container)
            .child(hdr)
            .child(body);
        if !self.fullscreen {
            root = root
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .border_layout()
                .clip_soft(0.0);
        }
        let root = self.parts.apply_part(CalendarPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }

    fn render_year_grid(
        &self,
        cur_date: CalendarDate,
        emit_select: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let cal_loc = &cx.locale().calendar;
        let cell_h = if self.fullscreen { 84.0 } else { 54.0 };
        let mut grid = col()
            .key(format!("{}/year-grid", self.key))
            .w_full()
            .padding(if self.fullscreen { 12.0 } else { 8.0 })
            .gap(if self.fullscreen { 8.0 } else { 4.0 });
        for row_idx in 0..4 {
            let mut r = row().w_full().gap(if self.fullscreen { 8.0 } else { 4.0 });
            for col_idx in 0..3 {
                let m = (row_idx * 3 + col_idx + 1) as u8;
                let max_d = CalendarDate::days_in_month(cur_date.year, m);
                let target = CalendarDate::new(cur_date.year, m, cur_date.day.min(max_d));
                let is_sel = m == cur_date.month;
                let is_this_month = cur_date.year == self.today.year && m == self.today.month;
                let sh = emit_select.clone();
                let fg = if is_sel {
                    if self.fullscreen {
                        theme.primary.base
                    } else {
                        theme.components.button_primary_color
                    }
                } else {
                    theme.color_text
                };
                let label_el = text(cal_loc.short_month(m))
                    .font(if is_sel || is_this_month { theme.font_strong() } else { theme.font_base() })
                    .color(fg);
                if self.fullscreen {
                    let cell = el()
                        .key(format!("{}/m-{m}", self.key))
                        .role("button")
                        .label(cal_loc.format_year_month(cur_date.year, m))
                        .w(0.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .h(cell_h)
                        .radius(theme.border_radius)
                        .center()
                        .fill(if is_sel { theme.primary.bg } else { Color::TRANSPARENT })
                        .hover_fill(if is_sel { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                        .border_sides(
                            [2.0, 0.0, 0.0, 0.0],
                            if is_sel || is_this_month {
                                theme.primary.base
                            } else {
                                theme.color_border_secondary
                            },
                        )
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, target, tx)))
                        .child(label_el);
                    r = r.child(cell);
                } else {
                    let mut pill = el()
                        .key(format!("{}/m-{m}", self.key))
                        .role("button")
                        .label(cal_loc.format_year_month(cur_date.year, m))
                        .min_w(60.0)
                        .h(24.0)
                        .px(8.0)
                        .radius(theme.border_radius_sm)
                        .center()
                        .fill(if is_sel { theme.primary.base } else { Color::TRANSPARENT })
                        .hover_fill(if is_sel { theme.primary.hover } else { theme.color_fill_tertiary })
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, target, tx)))
                        .child(label_el);
                    if is_this_month && !is_sel {
                        pill = pill.border(1.0, theme.primary.base);
                    }
                    r = r.child(el().w(0.0).grow(1.0).min_w(0.0).h(cell_h).center().child(pill));
                }
            }
            grid = grid.child(r);
        }
        grid
    }

    fn render_month_grid(
        &self,
        cur_date: CalendarDate,
        emit_select: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let cal_loc = &cx.locale().calendar;
        let cell_h = if self.fullscreen { 112.0 } else { 32.0 };
        let mut week_hdr = row().w_full().px(if self.fullscreen { 4.0 } else { 8.0 }).pt(8.0).pb(4.0).gap(4.0);
        if self.show_week {
            week_hdr = week_hdr.child(el().w(30.0));
        }
        week_hdr = week_hdr.children(
            cal_loc.ordered_short_weekdays().into_iter().map(|w| {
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
        let first_wd = cal_loc.leading_weekday_offset(first_of_month.weekday()) as usize;
        let dim = CalendarDate::days_in_month(cur_date.year, cur_date.month) as usize;
        let prev_m = first_of_month.add_months(-1);
        let prev_dim = CalendarDate::days_in_month(prev_m.year, prev_m.month) as usize;
        let next_m = first_of_month.add_months(1);
        let sel_iso_week = iso_week_number(cur_date);

        let mut grid = col().w_full().px(8.0).pt(2.0).pb(8.0).gap(4.0);
        for wk in 0..6 {
            let row_days: Vec<(CalendarDate, bool)> = (0..7)
                .map(|wd| {
                    let idx = wk * 7 + wd;
                    if idx < first_wd {
                        let day = (prev_dim - first_wd + idx + 1) as u8;
                        (CalendarDate::new(prev_m.year, prev_m.month, day), false)
                    } else if idx < first_wd + dim {
                        let day = (idx - first_wd + 1) as u8;
                        (CalendarDate::new(cur_date.year, cur_date.month, day), true)
                    } else {
                        let day = (idx - first_wd - dim + 1) as u8;
                        (CalendarDate::new(next_m.year, next_m.month, day), false)
                    }
                })
                .collect();
            let row_mid = row_days.get(3).map(|(d, _)| *d).unwrap_or(row_days[0].0);
            let row_wk_num = iso_week_number(row_mid);
            let is_sel_wk = self.show_week && row_days.iter().any(|(d, in_m)| *in_m && *d == cur_date);

            let mut r = row().w_full().gap(4.0);
            if is_sel_wk && !self.fullscreen {
                r = r.radius(theme.border_radius_sm).fill(theme.primary.bg.alpha(0.45));
            }
            if self.show_week {
                let mut wk_cell = el()
                    .w(30.0)
                    .h(cell_h)
                    .child(
                        text(format!("{row_wk_num}"))
                            .font(theme.font_tabular(theme.font_size_sm))
                            .color(if is_sel_wk || (!self.fullscreen && row_wk_num == sel_iso_week && row_mid.year == cur_date.year) {
                                theme.primary.base
                            } else {
                                theme.color_text_quaternary
                            }),
                    );
                wk_cell = if self.fullscreen {
                    wk_cell
                        .pt(4.0)
                        .pr(8.0)
                        .justify_end()
                        .border_sides([2.0, 0.0, 0.0, 0.0], theme.color_split)
                } else {
                    wk_cell.center()
                };
                r = r.child(wk_cell);
            }
            for (d, in_month) in row_days {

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
                                theme.color_split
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
                    let num = el()
                        .h(24.0)
                        .center_y()
                        .child(
                            text(format!("{:02}", d.day))
                                .font(theme.font_tabular(theme.font_size))
                                .color(fg),
                        );
                    cell = cell.child(row().w_full().justify_end().child(num));
                    if in_month {
                        if let Some(ref render_fn) = self.cell_render_ctx {
                            if let Some(extra) = render_fn(d, cx) {
                                cell = cell.child(extra);
                            }
                        } else if let Some(ref render_fn) = self.cell_render {
                            if let Some(extra) = render_fn(d, theme) {
                                cell = cell.child(extra);
                            }
                        }
                    }
                    r = r.child(self.parts.apply_part(CalendarPart::Cell, cell, theme));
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
                            text(format!("{:02}", d.day))
                                .font(theme.font_tabular(theme.font_size))
                                .color(fg),
                        );
                    if is_today && !is_sel {
                        pill = pill.border(1.0, theme.primary.base);
                    }
                    r = r.child(
                        self.parts.apply_part(
                            CalendarPart::Cell,
                            el().w(0.0).grow(1.0).min_w(0.0).h(cell_h).center().child(pill),
                            theme,
                        ),
                    );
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

fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let y = year as i64 - i64::from(month <= 2);
    let m = month as i64;
    let d = day as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn year_from_civil(rd: i64) -> i32 {
    let z = rd + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + i64::from(m <= 2)) as i32
}

/// Computes ISO-8601 week number (`1..=53`) for a [`CalendarDate`].
pub fn iso_week_number(date: CalendarDate) -> u8 {
    let rd = days_from_civil(date.year, date.month, date.day);
    let wd = (rd + 3).rem_euclid(7); // 0=Mon .. 6=Sun
    let thu_rd = rd + (3 - wd);
    let iso_year = year_from_civil(thu_rd);
    let jan1_rd = days_from_civil(iso_year, 1, 1);
    ((thu_rd - jan1_rd) / 7 + 1) as u8
}
