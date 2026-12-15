//! Locale-aware week picker calendar grid (`PickerPanelMode::Week`).

use rune::{Color, Cursor, El, TxHandler, col, el, row, text};

use super::picker_date_mod::{CalendarDate, PickerPanelMode};
use super::picker_panel_mod::{CalendarPanelOpts, is_cell_disabled, ordered_range};

pub(crate) fn build_week_grid(opts: &CalendarPanelOpts<'_>) -> El {
    let view = opts.view_month;
    let theme = opts.cx.theme();
    let dp_loc = &opts.cx.locale().date_picker;
    let first_day_of_week = dp_loc.first_day_of_week;

    let week_hdr = row()
        .w_full()
        .child(el().w(30.0).h(28.0).center())
        .children(dp_loc.ordered_short_weekdays().into_iter().map(|d| {
            el().w(34.0)
                .h(28.0)
                .center()
                .child(text(d).font(theme.font_sm()).color(theme.color_text))
        }));

    let first_of_month = CalendarDate::new(view.year, view.month, 1);
    let first_offset = dp_loc.leading_weekday_offset(first_of_month.weekday()) as i32;
    let start_date = first_of_month.add_days(-first_offset);
    let range = ordered_range(
        opts.selected_start.map(|d| d.start_of_week_with(first_day_of_week)),
        opts.selected_end.map(|d| d.start_of_week_with(first_day_of_week)),
    );
    let hover_wk_range = if range.is_none() {
        ordered_range(
            opts.hover_from.map(|d| d.start_of_week_with(first_day_of_week)),
            opts.hover_date.map(|d| d.start_of_week_with(first_day_of_week)),
        )
    } else {
        None
    };
    let active_range = range.or(hover_wk_range);
    let sel_start_wk = opts
        .selected_start
        .map(|d| d.start_of_week_with(first_day_of_week));
    let sel_end_wk = opts
        .selected_end
        .map(|d| d.start_of_week_with(first_day_of_week));

    let mut grid = col().w_full().gap(0.0);
    for wk in 0..6 {
        let wk_start = start_date.add_days(wk * 7);
        let wk_num = wk_start.week_of_year_with(first_day_of_week);
        let wk_end = wk_start.end_of_week_with(first_day_of_week);
        let wk_disabled = (0..7).all(|i| {
            is_cell_disabled(
                wk_start.add_days(i),
                PickerPanelMode::Week,
                opts.min_date,
                opts.max_date,
                opts.disabled_date,
                opts.hover_from,
            )
        });
        let is_selected = !wk_disabled
            && (sel_start_wk == Some(wk_start)
                || sel_end_wk == Some(wk_start)
                || active_range.is_some_and(|(lo, hi)| wk_start == lo || wk_start == hi));
        let in_range =
            !wk_disabled && active_range.is_some_and(|(lo, hi)| lo < wk_start && wk_start < hi);

        let row_bg = if wk_disabled {
            Color::TRANSPARENT
        } else if is_selected {
            theme.primary.base
        } else if in_range {
            theme.primary.bg
        } else {
            Color::TRANSPARENT
        };

        let mut day_cells = row().w_full().h(24.0).radius(theme.border_radius_sm).fill(row_bg);
        if !wk_disabled && !is_selected {
            day_cells = day_cells.hover_fill(if in_range {
                theme.primary.bg_hover
            } else {
                theme.color_fill_tertiary
            });
        }
        day_cells = day_cells.child(
            el().w(30.0).h(24.0).center().child(
                text(wk_num.to_string()).font(theme.font_sm()).color(if is_selected {
                    theme.color_text_light_solid.alpha(0.65)
                } else {
                    theme.color_text_disabled
                }),
            ),
        );

        for wd in 0..7 {
            let d = wk_start.add_days(wd);
            let in_view = d.year == view.year && d.month == view.month;
            let tc = if wk_disabled {
                theme.color_text_disabled
            } else if is_selected {
                theme.color_text_light_solid
            } else if !in_view {
                theme.color_text_disabled
            } else {
                theme.color_text
            };
            let mut dc = el().w(34.0).h(24.0).center().child(
                text(d.day.to_string()).font(theme.font_base()).color(tc),
            );
            if in_view {
                dc = dc.key(format!("{}/d-{}", opts.key, d.day));
            }
            day_cells = day_cells.child(dc);
        }

        let mut wk_wrap = row()
            .key(format!("{}/w-{wk}", opts.key))
            .role("button")
            .label(format!("{} ~ {}", wk_start.format_iso(), wk_end.format_iso()))
            .w_full()
            .h(30.0)
            .center_y()
            .keyboard_focus_only()
            .child(day_cells);
        if wk_disabled {
            wk_wrap = wk_wrap.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            wk_wrap = wk_wrap.cursor(Cursor::Pointer);
            if let Some(hov) = opts.on_hover_cell.clone() {
                wk_wrap = wk_wrap.on_hover_change_any(move |entered, tx| {
                    hov(wk_start, entered, tx);
                });
            }
            if let Some(pick) = opts.on_pick.clone() {
                let cl = (!opts.extra.need_confirm).then(|| opts.extra.on_close.clone()).flatten();
                wk_wrap = wk_wrap.on_press(TxHandler::from_erased(move |mut s, tx| {
                    pick(s.reborrow(), Some(wk_start), tx);
                    if let Some(c) = &cl {
                        c.call(s, tx);
                    }
                }));
            }
        }
        grid = grid.child(wk_wrap);
    }

    col().w_full().px(10.0).py(8.0).gap(2.0).child(week_hdr).child(grid)
}
