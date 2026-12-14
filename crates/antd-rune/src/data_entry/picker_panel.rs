//! Calendar month grid panel and official presets sidebar rails for `DatePicker` & `RangePicker`.

use rune::{Color, Cursor, El, ScrollSpec, col, el, row, text};

use super::{CalendarDate, DateChangeCb, DateViewCb, RangeChangeCb};
use crate::icons::AntIcon;
use crate::theme::AntTheme;

pub(super) struct CalendarPanelOpts<'a> {
    pub(super) key: &'a str,
    pub(super) view_month: CalendarDate,
    pub(super) nav_base_month: CalendarDate,
    pub(super) selected_start: Option<CalendarDate>,
    pub(super) selected_end: Option<CalendarDate>,
    pub(super) today: CalendarDate,
    pub(super) min_date: Option<CalendarDate>,
    pub(super) max_date: Option<CalendarDate>,
    pub(super) show_today: bool,
    pub(super) need_confirm: bool,
    pub(super) extra_footer: Option<El>,
    pub(super) theme: &'a AntTheme,
    pub(super) on_view_change: Option<DateViewCb>,
    pub(super) on_pick: Option<DateChangeCb>,
    pub(super) on_today_pick: Option<DateChangeCb>,
    pub(super) on_confirm: Option<rune::TxHandler>,
    pub(super) on_close: Option<rune::TxHandler>,
    pub(super) on_today_close: Option<rune::TxHandler>,
}

pub(super) fn build_calendar_panel(opts: CalendarPanelOpts<'_>) -> El {
    let CalendarPanelOpts {
        key,
        view_month,
        nav_base_month,
        selected_start,
        selected_end,
        today,
        min_date,
        max_date,
        show_today,
        need_confirm,
        extra_footer,
        theme,
        on_view_change,
        on_pick,
        on_today_pick,
        on_confirm,
        on_close,
        on_today_close,
    } = opts;

    let nav_btn = |sub: &str, lbl: &str, glyph: &'static rune::Icon, delta_months: i32| {
        let mut b = el()
            .key(format!("{key}/{sub}")).role("button").label(lbl.to_owned())
            .w(24.0).h(24.0).center().radius(theme.border_radius_sm)
            .hover_group_pointer().hover_fill(theme.color_fill_tertiary).cursor(Cursor::Pointer).keyboard_focus_only()
            .child(AntIcon::new(glyph).size(11.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(theme));
        if let Some(vh) = on_view_change.clone() {
            let target = nav_base_month.add_months(delta_months);
            b = b.on_press(rune::TxHandler::from_erased(move |s, tx| vh(s, target, tx)));
        }
        b
    };

    let header = row()
        .w_full().h(40.0).px(8.0).center_y().justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split).border_layout()
        .child(row().gap(2.0).child(nav_btn("py", "Previous year", &crate::icons::DOUBLE_LEFT, -12)).child(nav_btn("pm", "Previous month", &crate::icons::LEFT, -1)))
        .child(text(format!("{} {}", CalendarDate::month_name(view_month.month), view_month.year)).font(theme.font_strong()).color(theme.color_text))
        .child(row().gap(2.0).child(nav_btn("nm", "Next month", &crate::icons::RIGHT, 1)).child(nav_btn("ny", "Next year", &crate::icons::DOUBLE_RIGHT, 12)));

    let week_hdr = row().w_full().children(
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            .into_iter()
            .map(|d| el().w(36.0).h(28.0).center().child(text(d).font(theme.font_sm()).color(theme.color_text))),
    );
    let range_bounds = match (selected_start, selected_end) {
        (Some(a), Some(b)) => Some(if a <= b { (a, b) } else { (b, a) }),
        _ => None,
    };

    let first_wd = CalendarDate::new(view_month.year, view_month.month, 1).weekday() as usize;
    let dim = CalendarDate::days_in_month(view_month.year, view_month.month) as usize;
    let prev_m = view_month.add_months(-1);
    let prev_dim = CalendarDate::days_in_month(prev_m.year, prev_m.month) as usize;
    let mut grid = col().w_full().gap(0.0);

    for wk in 0..6 {
        let mut wk_row = row().w_full().gap(0.0);
        for wd in 0..7 {
            let cell_idx = wk * 7 + wd;
            if cell_idx < first_wd || cell_idx - first_wd >= dim {
                let d_num = if cell_idx < first_wd { prev_dim - (first_wd - 1 - cell_idx) } else { (cell_idx - first_wd - dim) + 1 };
                wk_row = wk_row.child(
                    el().w(36.0).h(30.0).center().child(text(d_num.to_string()).font(theme.font_base()).color(theme.color_text_disabled)),
                );
            } else {
                let day = (cell_idx - first_wd + 1) as u8;
                let d = CalendarDate::new(view_month.year, view_month.month, day);
                let out_of_bounds = min_date.is_some_and(|lo| d < lo) || max_date.is_some_and(|hi| d > hi);
                let is_sel = selected_start == Some(d) || selected_end == Some(d);
                let in_range = range_bounds.is_some_and(|(lo, hi)| lo < d && d < hi);
                let is_today = d == today;

                let mut badge = el()
                    .w(24.0).h(24.0).center().radius(theme.border_radius_sm)
                    .fill(if is_sel { theme.primary.base } else { Color::TRANSPARENT })
                    .child(text(day.to_string()).font(theme.font_base()).color(
                        if out_of_bounds {
                            theme.color_text_disabled
                        } else if is_sel {
                            theme.color_text_light_solid
                        } else if is_today {
                            theme.primary.base
                        } else {
                            theme.color_text
                        },
                    ));
                if !out_of_bounds {
                    badge = badge.hover_fill(if is_sel {
                        theme.primary.hover
                    } else if in_range {
                        theme.primary.bg_hover
                    } else {
                        theme.color_fill_tertiary
                    });
                }
                if is_today && !is_sel && !out_of_bounds {
                    badge = badge.border(1.0, theme.primary.base).border_layout();
                }

                let mut cell = el()
                    .key(format!("{key}/d-{day}")).role("button").label(d.format_iso())
                    .w(36.0).h(30.0).center().keyboard_focus_only();
                if out_of_bounds {
                    cell = cell
                        .disabled(true)
                        .cursor(Cursor::NotAllowed)
                        .child(el().pin(Some(0.0), Some(3.0), Some(0.0), Some(3.0)).fill(theme.color_bg_container_disabled))
                        .child(badge);
                } else {
                    cell = cell.cursor(Cursor::Pointer);
                    if in_range {
                        cell = cell.child(el().pin(Some(0.0), Some(3.0), Some(0.0), Some(3.0)).fill(theme.primary.bg));
                    } else if let Some((lo, hi)) = range_bounds {
                        if lo < hi && d == lo {
                            cell = cell.child(el().pin(Some(18.0), Some(3.0), Some(0.0), Some(3.0)).fill(theme.primary.bg));
                        } else if lo < hi && d == hi {
                            cell = cell.child(el().pin(Some(0.0), Some(3.0), Some(18.0), Some(3.0)).fill(theme.primary.bg));
                        }
                    }
                    cell = cell.child(badge);
                    if let Some(pick) = on_pick.clone() {
                        let cl = on_close.clone();
                        cell = cell.on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                            pick(s.reborrow(), Some(d), tx);
                            if let Some(c) = &cl { c.call(s, tx); }
                        }));
                    }
                }
                wk_row = wk_row.child(cell);
            }
        }
        grid = grid.child(wk_row);
    }

    let body = col().w_full().px(14.0).py(8.0).gap(2.0).child(week_hdr).child(grid);
    let mut panel = col().key(format!("{key}/panel")).w(280.0).child(header).child(body);

    if let Some(extra) = extra_footer {
        panel = panel.child(
            row().w_full().px(12.0).py(6.0).center_y()
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout()
                .child(extra),
        );
    }

    if show_today || need_confirm {
        let mut footer = row()
            .w_full().h(38.0).px(12.0).center_y()
            .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout();
        footer = if need_confirm { footer.justify_between() } else { footer.center() };

        if show_today {
            let today_disabled = min_date.is_some_and(|lo| today < lo) || max_date.is_some_and(|hi| today > hi);
            let mut today_btn = el()
                .key(format!("{key}/today")).role("button").label("Today").py(4.0).px(8.0)
                .radius(theme.border_radius_sm).keyboard_focus_only()
                .child(
                    text("Today").font(theme.font_base()).color(if today_disabled {
                        theme.color_text_disabled
                    } else {
                        theme.primary.base
                    }).group_color(if today_disabled { theme.color_text_disabled } else { theme.primary.hover }),
                );
            if today_disabled {
                today_btn = today_btn.disabled(true).cursor(Cursor::NotAllowed);
            } else {
                today_btn = today_btn.hover_group_pointer().cursor(Cursor::Pointer);
                let tp = on_today_pick.or(on_pick);
                let tc = on_today_close.or(on_close);
                if tp.is_some() || on_view_change.is_some() || tc.is_some() {
                    today_btn = today_btn.on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                        if let Some(vh) = &on_view_change { vh(s.reborrow(), today, tx); }
                        if let Some(pick) = &tp { pick(s.reborrow(), Some(today), tx); }
                        if let Some(c) = &tc { c.call(s, tx); }
                    }));
                }
            }
            footer = footer.child(today_btn);
        }

        if need_confirm {
            let mut ok_btn = el()
                .key(format!("{key}/ok")).role("button").label("OK")
                .h(24.0).px(8.0).center().radius(theme.border_radius_sm)
                .fill(theme.primary.base).hover_fill(theme.primary.hover).press_fill(theme.primary.active)
                .cursor(Cursor::Pointer).keyboard_focus_only()
                .child(text("OK").font(theme.font_sm()).color(theme.color_text_light_solid));
            if let Some(ok_h) = on_confirm {
                ok_btn = ok_btn.on_press(ok_h);
            }
            footer = footer.child(ok_btn);
        }
        panel = panel.child(footer);
    }
    panel
}

pub(super) fn build_date_presets_rail(
    key: &str,
    presets: &[(String, CalendarDate)],
    emit_change: DateChangeCb,
    emit_view: DateViewCb,
    close_handler: rune::TxHandler,
    theme: &AntTheme,
) -> El {
    let mut rail = col()
        .key(format!("{key}/presets")).w(120.0).max_h(300.0).padding(8.0).gap(2.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .border_sides([0.0, 1.0, 0.0, 0.0], theme.color_split).border_layout();
    for (i, (label, date)) in presets.iter().enumerate() {
        let d = *date;
        let chg = emit_change.clone();
        let vw = emit_view.clone();
        let cl = close_handler.clone();
        rail = rail.child(
            row()
                .key(format!("{key}/preset-{i}")).role("button").label(label.clone())
                .w_full().h(28.0).px(8.0).center_y().radius(theme.border_radius_sm)
                .hover_fill(theme.color_fill_tertiary).cursor(Cursor::Pointer).keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    vw(s.reborrow(), CalendarDate::new(d.year, d.month, 1), tx);
                    chg(s.reborrow(), Some(d), tx);
                    cl.call(s, tx);
                }))
                .child(text(label.clone()).font(theme.font_base()).color(theme.color_text).truncate()),
        );
    }
    rail
}

pub(super) fn build_range_presets_rail(
    key: &str,
    presets: &[(String, CalendarDate, CalendarDate)],
    emit_range: RangeChangeCb,
    emit_view: DateViewCb,
    close_handler: rune::TxHandler,
    theme: &AntTheme,
) -> El {
    let mut rail = col()
        .key(format!("{key}/presets")).w(124.0).max_h(300.0).padding(8.0).gap(2.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .border_sides([0.0, 1.0, 0.0, 0.0], theme.color_split).border_layout();
    for (i, (label, start, end)) in presets.iter().enumerate() {
        let (a, b) = (*start, *end);
        let rc = emit_range.clone();
        let vw = emit_view.clone();
        let cl = close_handler.clone();
        rail = rail.child(
            row()
                .key(format!("{key}/preset-{i}")).role("button").label(label.clone())
                .w_full().h(28.0).px(8.0).center_y().radius(theme.border_radius_sm)
                .hover_fill(theme.color_fill_tertiary).cursor(Cursor::Pointer).keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    vw(s.reborrow(), CalendarDate::new(a.year, a.month, 1), tx);
                    rc(s.reborrow(), Some(a), Some(b), tx);
                    cl.call(s, tx);
                }))
                .child(text(label.clone()).font(theme.font_base()).color(theme.color_text).truncate()),
        );
    }
    rail
}
