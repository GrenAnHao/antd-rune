//! Calendar panel headers and interactive grids for `Date`, `Week`, `Month`, `Quarter`,
//! `Year`, and `Decade` modes (`Ant Design v6` parity).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, TxHandler, col, el, row, text};

use super::picker_date_mod::{
    CalendarDate, CellRenderFn, CustomPanelContext, CustomPanelFn, DateChangeCb, DateViewCb,
    DisabledDateFn, DisabledDateInfo, PickerCellInfo, PickerMode, PickerPanelMode,
    PickerPopupStyles,
};
use super::picker_panel_extra_mod::{FooterOpts, append_panel_footer};
use super::picker_panel_matrix_mod::{
    build_decade_grid, build_month_grid, build_quarter_grid, build_year_grid,
};
use crate::icons::AntIcon;
use crate::theme::AntTheme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DualSide {
    Single,
    DualLeft,
    DualRight,
}

pub(crate) struct PanelExtraOpts<'a> {
    pub(crate) show_today: bool,
    pub(crate) show_now: bool,
    pub(crate) need_confirm: bool,
    pub(crate) extra_footer: Option<El>,
    pub(crate) popup_styles: &'a PickerPopupStyles,
    pub(crate) on_today_pick: Option<DateChangeCb>,
    pub(crate) on_now_pick: Option<TxHandler>,
    pub(crate) on_confirm: Option<TxHandler>,
    pub(crate) on_close: Option<TxHandler>,
    pub(crate) on_today_close: Option<TxHandler>,
}

pub(crate) struct CalendarPanelOpts<'a> {
    pub(crate) key: &'a str,
    pub(crate) view_month: CalendarDate,
    pub(crate) panel_mode: PickerPanelMode,
    pub(crate) target_mode: PickerMode,
    pub(crate) dual_side: DualSide,
    pub(crate) selected_start: Option<CalendarDate>,
    pub(crate) selected_end: Option<CalendarDate>,
    pub(crate) selected_multi: &'a [CalendarDate],
    pub(crate) hover_date: Option<CalendarDate>,
    pub(crate) hover_from: Option<CalendarDate>,
    pub(crate) today: CalendarDate,
    pub(crate) buddhist_era: bool,
    pub(crate) min_date: Option<CalendarDate>,
    pub(crate) max_date: Option<CalendarDate>,
    pub(crate) disabled_date: Option<&'a DisabledDateFn>,
    pub(crate) cell_render: Option<&'a CellRenderFn>,
    pub(crate) custom_panel: Option<&'a CustomPanelFn>,
    pub(crate) theme: &'a AntTheme,
    pub(crate) on_view_change: Option<DateViewCb>,
    pub(crate) on_panel_mode_change: Option<Rc<dyn Fn(PickerPanelMode)>>,
    pub(crate) on_hover_cell: Option<Rc<dyn Fn(CalendarDate, bool, &mut Tx)>>,
    pub(crate) on_pick: Option<DateChangeCb>,
    pub(crate) extra: PanelExtraOpts<'a>,
}

pub(crate) fn dual_right_view(mode: PickerMode, base: CalendarDate) -> CalendarDate {
    match mode {
        PickerMode::Date | PickerMode::Week => base.add_months(1),
        PickerMode::Month | PickerMode::Quarter => base.add_years(1),
        PickerMode::Year => base.add_years(10),
    }
}

pub(crate) fn build_calendar_panel(opts: CalendarPanelOpts<'_>) -> El {
    let key = opts.key;
    let pmode = opts.panel_mode;
    let theme = opts.theme;
    let popup_styles = opts.extra.popup_styles;

    if let Some(custom) = opts.custom_panel {
        let on_sel = opts.on_pick.clone();
        let on_cl = opts.extra.on_close.clone();
        let sel_cb: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)> =
            Rc::new(move |mut s, d, tx| {
                if let Some(p) = &on_sel {
                    p(s.reborrow(), Some(d), tx);
                }
                if let Some(cl) = &on_cl {
                    cl.call(s, tx);
                }
            });
        let hov_cb: Rc<dyn Fn(CalendarDate)> = if let Some(h) = &opts.on_hover_cell {
            let hc = h.clone();
            Rc::new(move |d| {
                let _ = (&hc, d);
            })
        } else {
            Rc::new(|_| {})
        };
        let body = custom(
            CustomPanelContext {
                key: key.to_owned(),
                value: opts.selected_start,
                today: opts.today,
                on_select: sel_cb,
                on_hover: hov_cb,
            },
            theme,
        );
        return col()
            .key(format!("{key}/panel"))
            .min_w(288.0)
            .child(body)
            .instant_changes();
    }

    let header = build_panel_header(&opts);
    let body = match pmode {
        PickerPanelMode::Date => build_date_grid(&opts),
        PickerPanelMode::Week => build_week_grid(&opts),
        PickerPanelMode::Month => build_month_grid(&opts),
        PickerPanelMode::Quarter => build_quarter_grid(&opts),
        PickerPanelMode::Year => build_year_grid(&opts),
        PickerPanelMode::Decade => build_decade_grid(&opts),
    };
    let styled_body = if let Some(bg) = popup_styles.body_bg {
        body.fill(bg)
    } else {
        body
    }
    .key(format!("{key}/body-{pmode:?}"));

    let mut panel = col()
        .key(format!("{key}/panel"))
        .w(288.0)
        .child(header)
        .child(styled_body);

    let today_disabled = is_cell_disabled(
        opts.today,
        PickerPanelMode::Date,
        opts.min_date,
        opts.max_date,
        opts.disabled_date,
        opts.hover_from,
    );
    let today_btn_action = {
        let vw = opts.on_view_change.clone();
        let tp = opts.extra.on_today_pick.clone().or_else(|| opts.on_pick.clone());
        let tc = opts.extra.on_today_close.clone().or_else(|| opts.extra.on_close.clone());
        let t = opts.today;
        TxHandler::from_erased(move |mut s, tx| {
            if let Some(v) = &vw {
                v(s.reborrow(), CalendarDate::new(t.year, t.month, 1), tx);
            }
            if let Some(p) = &tp {
                p(s.reborrow(), Some(t), tx);
            }
            if let Some(c) = &tc {
                c.call(s, tx);
            }
        })
    };

    let show_today = opts.extra.show_today && pmode == PickerPanelMode::Date;
    panel = append_panel_footer(
        panel,
        key,
        FooterOpts {
            show_today,
            show_now: opts.extra.show_now,
            need_confirm: opts.extra.need_confirm,
            ok_disabled: false,
            today_disabled,
            extra_footer: opts.extra.extra_footer,
            footer_bg: popup_styles.footer_bg,
            on_today: Some(today_btn_action),
            on_now: opts.extra.on_now_pick,
            on_ok: opts.extra.on_confirm,
        },
        theme,
    );
    panel.instant_changes()
}

fn build_panel_header(opts: &CalendarPanelOpts<'_>) -> El {
    let key = opts.key;
    let view = opts.view_month;
    let theme = opts.theme;
    let pmode = opts.panel_mode;

    let step_months_big = match pmode {
        PickerPanelMode::Decade => 1200,
        PickerPanelMode::Year => 120,
        _ => 12,
    };
    let show_month_arrows = matches!(pmode, PickerPanelMode::Date | PickerPanelMode::Week);
    let show_left = opts.dual_side != DualSide::DualRight;
    let show_right = opts.dual_side != DualSide::DualLeft;

    let nav_btn = |sub: &str, lbl: &str, glyph: &'static rune::Icon, delta_months: i32| {
        let mut b = el()
            .key(format!("{key}/{sub}"))
            .role("button")
            .label(lbl.to_owned())
            .w(24.0)
            .h(24.0)
            .center()
            .radius(theme.border_radius_sm)
            .hover_group_pointer()
            .hover_fill(theme.color_fill_tertiary)
            .cursor(Cursor::Pointer)
            .keyboard_focus_only()
            .child(
                AntIcon::new(glyph)
                    .size(11.0)
                    .color(theme.color_text_tertiary)
                    .group_color(theme.color_text)
                    .build(theme),
            );
        if let Some(vh) = opts.on_view_change.clone() {
            let target = view.add_months(delta_months);
            b = b.on_press(TxHandler::from_erased(move |s, tx| vh(s, target, tx)));
        }
        b
    };

    let mut left_group = row().key(format!("{key}/hdr-l-{show_month_arrows}")).gap(2.0).center_y();
    if show_left {
        left_group = left_group.child(nav_btn(
            "py",
            "Previous year",
            &crate::icons::DOUBLE_LEFT,
            -step_months_big,
        ));
        if show_month_arrows {
            left_group = left_group.child(nav_btn("pm", "Previous month", &crate::icons::LEFT, -1));
        }
    } else {
        left_group = left_group.w(if show_month_arrows { 50.0 } else { 24.0 }).h(24.0);
    }

    let mut right_group = row().key(format!("{key}/hdr-r-{show_month_arrows}")).gap(2.0).center_y();
    if show_right {
        if show_month_arrows {
            right_group =
                right_group.child(nav_btn("nm", "Next month", &crate::icons::RIGHT, 1));
        }
        right_group = right_group.child(nav_btn(
            "ny",
            "Next year",
            &crate::icons::DOUBLE_RIGHT,
            step_months_big,
        ));
    } else {
        right_group = right_group.w(if show_month_arrows { 50.0 } else { 24.0 }).h(24.0);
    }

    let year_label = if opts.buddhist_era {
        view.buddhist_year().to_string()
    } else {
        view.year.to_string()
    };

    let hdr_btn = |sub: &str, label: String, next_mode: PickerPanelMode| {
        let mut b = el()
            .key(format!("{key}/{sub}"))
            .role("button")
            .label(label.clone())
            .px(4.0)
            .py(2.0)
            .center()
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .keyboard_focus_only()
            .child(
                text(label)
                    .font(theme.font_strong())
                    .color(theme.color_text)
                    .group_color(theme.primary.base),
            );
        if let Some(pm_cb) = opts.on_panel_mode_change.clone() {
            b = b.on_press(TxHandler::from_erased(move |_, _| pm_cb(next_mode)));
        }
        b
    };

    let center_view = match pmode {
        PickerPanelMode::Date | PickerPanelMode::Week => row()
            .gap(4.0)
            .center_y()
            .child(hdr_btn(
                "month-btn",
                CalendarDate::month_name(view.month).to_owned(),
                PickerPanelMode::Month,
            ))
            .child(hdr_btn("year-btn", year_label, PickerPanelMode::Year)),
        PickerPanelMode::Month | PickerPanelMode::Quarter => {
            row().center_y().child(hdr_btn("year-btn", year_label, PickerPanelMode::Year))
        }
        PickerPanelMode::Year => {
            let ds = view.decade_start();
            let lo = if opts.buddhist_era { ds + 543 } else { ds };
            row().center_y().child(hdr_btn(
                "decade-btn",
                format!("{lo}-{}", lo + 9),
                PickerPanelMode::Decade,
            ))
        }
        PickerPanelMode::Decade => {
            let cs = view.century_start();
            let lo = if opts.buddhist_era { cs + 543 } else { cs };
            row().center_y().child(
                text(format!("{lo}-{}", lo + 99))
                    .font(theme.font_strong())
                    .color(theme.color_text),
            )
        }
    }
    .key(format!("{key}/hdr-center-{pmode:?}"));

    let mut hdr = row()
        .key(format!("{key}/hdr"))
        .w_full()
        .h(40.0)
        .px(8.0)
        .center_y()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
        .border_layout()
        .child(left_group)
        .child(center_view)
        .child(right_group);
    if let Some(bg) = opts.extra.popup_styles.header_bg {
        hdr = hdr.fill(bg);
    }
    hdr
}

pub(crate) fn is_cell_disabled(
    date: CalendarDate,
    mode: PickerPanelMode,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled_date: Option<&DisabledDateFn>,
    hover_from: Option<CalendarDate>,
) -> bool {
    let min_hit = min_date.is_some_and(|lo| match mode {
        PickerPanelMode::Month => date.month_index() < lo.month_index(),
        PickerPanelMode::Quarter => {
            date.year * 4 + date.quarter() as i32 - 1 < lo.year * 4 + lo.quarter() as i32 - 1
        }
        PickerPanelMode::Year => date.year < lo.year,
        PickerPanelMode::Decade => date.decade_start() < lo.decade_start(),
        _ => date < lo,
    });
    let max_hit = max_date.is_some_and(|hi| match mode {
        PickerPanelMode::Month => date.month_index() > hi.month_index(),
        PickerPanelMode::Quarter => {
            date.year * 4 + date.quarter() as i32 - 1 > hi.year * 4 + hi.quarter() as i32 - 1
        }
        PickerPanelMode::Year => date.year > hi.year,
        PickerPanelMode::Decade => date.decade_start() > hi.decade_start(),
        _ => date > hi,
    });
    if min_hit || max_hit {
        return true;
    }
    disabled_date.is_some_and(|f| f(date, DisabledDateInfo { from: hover_from, mode }))
}

pub(crate) fn ordered_range(a: Option<CalendarDate>, b: Option<CalendarDate>) -> Option<(CalendarDate, CalendarDate)> {
    match (a, b) {
        (Some(x), Some(y)) => Some(if x <= y { (x, y) } else { (y, x) }),
        _ => None,
    }
}

fn build_date_grid(opts: &CalendarPanelOpts<'_>) -> El {
    let view = opts.view_month;
    let theme = opts.theme;
    let week_hdr = row().w_full().children(
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].into_iter().map(|d| {
            el().w(36.0)
                .h(28.0)
                .center()
                .child(text(d).font(theme.font_sm()).color(theme.color_text))
        }),
    );

    let first_of_month = CalendarDate::new(view.year, view.month, 1);
    let first_wd = first_of_month.weekday() as i32;
    let start_date = first_of_month.add_days(-first_wd);
    let committed = ordered_range(opts.selected_start, opts.selected_end);
    let hover_band = if committed.is_none() {
        ordered_range(opts.hover_from, opts.hover_date)
    } else {
        None
    };
    let active_range = committed.or(hover_band);

    let mut grid = col().w_full().gap(0.0);
    for wk in 0..6 {
        let mut wk_row = row().w_full().gap(0.0);
        for wd in 0..7 {
            let d = start_date.add_days(wk * 7 + wd);
            let in_view = d.year == view.year && d.month == view.month;
            let disabled = is_cell_disabled(
                d,
                PickerPanelMode::Date,
                opts.min_date,
                opts.max_date,
                opts.disabled_date,
                opts.hover_from,
            );
            let is_sel_date = opts.selected_start == Some(d)
                || opts.selected_end == Some(d)
                || opts.selected_multi.contains(&d);
            let is_sel = !disabled && in_view && is_sel_date;
            let (is_range_start, is_range_end, in_active_range, has_span) =
                if !disabled && in_view {
                    if let Some((lo, hi)) = active_range {
                        (d == lo, d == hi, lo < d && d < hi, lo < hi)
                    } else {
                        (false, false, false, false)
                    }
                } else {
                    (false, false, false, false)
                };
            let is_highlighted = is_sel || is_range_start || is_range_end;
            let is_today = d == opts.today;
            let radius = opts.extra.popup_styles.item_radius.unwrap_or(theme.border_radius_sm);

            let cell_key = if in_view {
                format!("{}/d-{}", opts.key, d.day)
            } else if d < first_of_month {
                format!("{}/d-prev-{}", opts.key, d.day)
            } else {
                format!("{}/d-next-{}", opts.key, d.day)
            };

            let badge_fill = if disabled {
                if in_view && is_sel_date {
                    theme.color_fill_secondary
                } else {
                    Color::TRANSPARENT
                }
            } else if is_highlighted {
                theme.primary.base
            } else {
                Color::TRANSPARENT
            };
            let text_c = if disabled || !in_view {
                theme.color_text_disabled
            } else if is_highlighted {
                theme.color_text_light_solid
            } else {
                theme.color_text
            };
            let badge_corners = if is_range_start && has_span {
                [radius, 0.0, 0.0, radius]
            } else if is_range_end && has_span {
                [0.0, radius, radius, 0.0]
            } else {
                [radius; 4]
            };

            let mut badge = el()
                .key(format!("{cell_key}/badge"))
                .w(24.0)
                .h(24.0)
                .center()
                .corners(badge_corners)
                .fill(badge_fill)
                .child(text(d.day.to_string()).font(theme.font_base()).color(text_c));
            if !disabled {
                badge = badge.hover_fill(if is_highlighted {
                    theme.primary.base
                } else {
                    theme.color_fill_tertiary
                });
            }
            if is_today && !is_highlighted && in_view {
                let border_c = if disabled {
                    theme.color_text_disabled
                } else {
                    theme.primary.base
                };
                badge = badge.border(1.0, border_c).border_layout();
            }
            if let Some(cr) = opts.cell_render {
                badge = cr(
                    d,
                    PickerCellInfo {
                        mode: PickerPanelMode::Date,
                        today: is_today && in_view,
                        selected: is_highlighted,
                        in_view,
                        disabled,
                        in_range: in_active_range,
                    },
                    badge,
                    theme,
                );
            }

            let mut cell = el()
                .key(cell_key.clone())
                .role("button")
                .label(d.format_iso())
                .w(36.0)
                .h(30.0)
                .center()
                .keyboard_focus_only();

            let (band_l, band_r, band_fill) = if disabled {
                (0.0, 0.0, theme.color_bg_container_disabled)
            } else if in_active_range {
                (0.0, 0.0, theme.primary.bg)
            } else if is_range_start && has_span {
                (18.0, 0.0, theme.primary.bg)
            } else if is_range_end && has_span {
                (0.0, 18.0, theme.primary.bg)
            } else {
                (0.0, 0.0, Color::TRANSPARENT)
            };
            cell = cell
                .child(
                    el().key(format!("{cell_key}/band"))
                        .pin(Some(band_l), Some(3.0), Some(band_r), Some(3.0))
                        .fill(band_fill)
                        .motion(rune::Spring::NONE)
                        .frame_motion(rune::Anim::INSTANT)
                        .instant_changes()
                        .inert(),
                )
                .child(badge);

            if disabled {
                cell = cell.disabled(true).cursor(Cursor::NotAllowed);
            } else {
                cell = cell.cursor(Cursor::Pointer);
                if let Some(hov) = opts.on_hover_cell.clone() {
                    cell = cell.on_hover_change_any(move |entered, tx| {
                        hov(d, entered, tx);
                    });
                }
                if let Some(pick) = opts.on_pick.clone() {
                    let cl = (!opts.extra.need_confirm).then(|| opts.extra.on_close.clone()).flatten();
                    let vw = opts.on_view_change.clone();
                    cell = cell.on_press(TxHandler::from_erased(move |mut s, tx| {
                        if !in_view && let Some(v) = &vw {
                            v(s.reborrow(), CalendarDate::new(d.year, d.month, 1), tx);
                        }
                        pick(s.reborrow(), Some(d), tx);
                        if let Some(c) = &cl {
                            c.call(s, tx);
                        }
                    }));
                }
            }
            wk_row = wk_row.child(cell);
        }
        grid = grid.child(wk_row);
    }

    col().w_full().px(18.0).py(8.0).gap(2.0).child(week_hdr).child(grid)
}

fn build_week_grid(opts: &CalendarPanelOpts<'_>) -> El {
    let view = opts.view_month;
    let theme = opts.theme;
    let week_hdr = row()
        .w_full()
        .child(el().w(30.0).h(28.0).center())
        .children(["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].into_iter().map(|d| {
            el().w(34.0)
                .h(28.0)
                .center()
                .child(text(d).font(theme.font_sm()).color(theme.color_text))
        }));

    let first_of_month = CalendarDate::new(view.year, view.month, 1);
    let first_wd = first_of_month.weekday() as i32;
    let start_date = first_of_month.add_days(-first_wd);
    let range = ordered_range(
        opts.selected_start.map(|d| d.start_of_week()),
        opts.selected_end.map(|d| d.start_of_week()),
    );
    let hover_wk_range = if range.is_none() {
        ordered_range(
            opts.hover_from.map(|d| d.start_of_week()),
            opts.hover_date.map(|d| d.start_of_week()),
        )
    } else {
        None
    };
    let active_range = range.or(hover_wk_range);
    let sel_start_wk = opts.selected_start.map(|d| d.start_of_week());
    let sel_end_wk = opts.selected_end.map(|d| d.start_of_week());

    let mut grid = col().w_full().gap(0.0);
    for wk in 0..6 {
        let wk_start = start_date.add_days(wk * 7);
        let wk_num = wk_start.week_of_year();
        let wk_end = wk_start.end_of_week();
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
