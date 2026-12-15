//! Month, Quarter, Year, and Decade matrix grids shared by `DatePicker`, `RangePicker`, and `DatePanel`.

use rune::{Color, Cursor, El, TxHandler, col, el, row, text};

use super::picker_date_mod::{CalendarDate, PickerPanelMode};
use super::picker_panel_mod::{CalendarPanelOpts, is_cell_disabled};
use crate::theme::AntTheme;

fn ordered_idx_range(
    a: Option<CalendarDate>,
    b: Option<CalendarDate>,
    idx: impl Fn(CalendarDate) -> i32,
) -> Option<(i32, i32)> {
    match (a, b) {
        (Some(x), Some(y)) => {
            let (ix, iy) = (idx(x), idx(y));
            Some(if ix <= iy { (ix, iy) } else { (iy, ix) })
        }
        _ => None,
    }
}

fn active_matrix_range(
    opts: &CalendarPanelOpts<'_>,
    idx: impl Fn(CalendarDate) -> i32 + Copy,
) -> Option<(i32, i32)> {
    let committed = ordered_idx_range(opts.selected_start, opts.selected_end, idx);
    committed.or_else(|| ordered_idx_range(opts.hover_from, opts.hover_date, idx))
}

#[derive(Clone, Copy)]
struct MatrixCellState {
    in_view: bool,
    disabled: bool,
    is_selected: bool,
    is_range_start: bool,
    is_range_end: bool,
    in_active_range: bool,
    has_span: bool,
}

impl MatrixCellState {
    fn compute(
        cell_idx: i32,
        in_view: bool,
        disabled: bool,
        selected_single: bool,
        active_range: Option<(i32, i32)>,
    ) -> Self {
        let is_selected = !disabled && in_view && selected_single;
        let (is_range_start, is_range_end, in_active_range, has_span) = if !disabled && in_view {
            if let Some((lo, hi)) = active_range {
                (cell_idx == lo, cell_idx == hi, lo < cell_idx && cell_idx < hi, lo < hi)
            } else {
                (false, false, false, false)
            }
        } else {
            (false, false, false, false)
        };
        Self {
            in_view,
            disabled,
            is_selected,
            is_range_start,
            is_range_end,
            in_active_range,
            has_span,
        }
    }

    fn is_highlighted(self) -> bool {
        self.is_selected || self.is_range_start || self.is_range_end
    }
}

pub(crate) fn build_month_grid(opts: &CalendarPanelOpts<'_>) -> El {
    let view = opts.view_month;
    let theme = opts.cx.theme();
    let dp_loc = &opts.cx.locale().date_picker;
    let active_range = active_matrix_range(opts, |d| d.month_index());

    let mut grid = col().w_full().px(8.0).py(4.0);
    for r in 0..4 {
        let mut line = row().w_full().h(64.0).center_y();
        for c in 0..3 {
            let month = (r * 3 + c + 1) as u8;
            let d = CalendarDate::new(view.year, month, 1);
            let m_idx = d.month_index();
            let dis = is_cell_disabled(
                d,
                PickerPanelMode::Month,
                opts.min_date,
                opts.max_date,
                opts.disabled_date,
                opts.hover_from,
            );
            let sel = opts.selected_start.is_some_and(|s| s.month_index() == m_idx)
                || opts.selected_end.is_some_and(|e| e.month_index() == m_idx);
            let state = MatrixCellState::compute(m_idx, true, dis, sel, active_range);

            let pill = build_matrix_pill(
                format!("{}/m-{month}", opts.key),
                dp_loc.short_month(month).to_owned(),
                60.0,
                state,
                theme,
            );
            let pill = wire_submode_cell(pill, d, false, opts);
            line = line.child(build_matrix_range_cell(
                format!("{}/m-{month}-cell", opts.key),
                pill,
                state,
                theme,
            ));
        }
        grid = grid.child(line);
    }
    grid
}

pub(crate) fn build_quarter_grid(opts: &CalendarPanelOpts<'_>) -> El {
    let view = opts.view_month;
    let theme = opts.cx.theme();
    let q_idx = |d: CalendarDate| d.year * 4 + d.quarter() as i32 - 1;
    let active_range = active_matrix_range(opts, q_idx);

    let mut line = row().w_full().h(56.0).px(8.0).center_y();
    for q in 1u8..=4 {
        let d = CalendarDate::new(view.year, (q - 1) * 3 + 1, 1);
        let qi = q_idx(d);
        let dis = is_cell_disabled(
            d,
            PickerPanelMode::Quarter,
            opts.min_date,
            opts.max_date,
            opts.disabled_date,
            opts.hover_from,
        );
        let sel = opts.selected_start.is_some_and(|s| q_idx(s) == qi)
            || opts.selected_end.is_some_and(|e| q_idx(e) == qi);
        let state = MatrixCellState::compute(qi, true, dis, sel, active_range);

        let pill = build_matrix_pill(
            format!("{}/q-{q}", opts.key),
            format!("Q{q}"),
            56.0,
            state,
            theme,
        );
        let pill = wire_submode_cell(pill, d, false, opts);
        line = line.child(build_matrix_range_cell(
            format!("{}/q-{q}-cell", opts.key),
            pill,
            state,
            theme,
        ));
    }
    line
}

pub(crate) fn build_year_grid(opts: &CalendarPanelOpts<'_>) -> El {
    let view = opts.view_month;
    let theme = opts.cx.theme();
    let ds = view.decade_start();
    let active_range = active_matrix_range(opts, |d| d.year);

    let mut grid = col().w_full().px(8.0).py(4.0);
    for r in 0..4 {
        let mut line = row().w_full().h(64.0).center_y();
        for c in 0..3 {
            let yr = ds - 1 + (r * 3 + c) as i32;
            let in_decade = yr >= ds && yr <= ds + 9;
            let d = CalendarDate::new(yr, view.month, 1);
            let dis = is_cell_disabled(
                d,
                PickerPanelMode::Year,
                opts.min_date,
                opts.max_date,
                opts.disabled_date,
                opts.hover_from,
            );
            let sel = opts.selected_start.is_some_and(|s| s.year == yr)
                || opts.selected_end.is_some_and(|e| e.year == yr);
            let state = MatrixCellState::compute(yr, in_decade, dis, sel, active_range);
            let lbl = if opts.buddhist_era { yr + 543 } else { yr }.to_string();

            let pill = build_matrix_pill(
                format!("{}/y-{yr}", opts.key),
                lbl,
                60.0,
                state,
                theme,
            );
            let pill = wire_submode_cell(pill, d, !in_decade, opts);
            line = line.child(build_matrix_range_cell(
                format!("{}/y-{yr}-cell", opts.key),
                pill,
                state,
                theme,
            ));
        }
        grid = grid.child(line);
    }
    grid
}

pub(crate) fn build_decade_grid(opts: &CalendarPanelOpts<'_>) -> El {
    let view = opts.view_month;
    let theme = opts.cx.theme();
    let cs = view.century_start();

    let mut grid = col().w_full().px(8.0).py(4.0);
    for r in 0..4 {
        let mut line = row().w_full().h(64.0).center_y();
        for c in 0..3 {
            let dec_start = cs - 10 + (r * 3 + c) as i32 * 10;
            let in_century = dec_start >= cs && dec_start <= cs + 90;
            let d = CalendarDate::new(dec_start, view.month, 1);
            let is_sel = dec_start == view.decade_start();
            let lo_disp = if opts.buddhist_era { dec_start + 543 } else { dec_start };
            let state = MatrixCellState {
                in_view: in_century,
                disabled: false,
                is_selected: is_sel,
                is_range_start: false,
                is_range_end: false,
                in_active_range: false,
                has_span: false,
            };
            let mut pill = build_matrix_pill(
                format!("{}/dec-{dec_start}", opts.key),
                format!("{lo_disp}-{}", lo_disp + 9),
                82.0,
                state,
                theme,
            );
            if let Some(vw) = opts.on_view_change.clone() {
                let pm = opts.on_panel_mode_change.clone();
                pill = pill.cursor(Cursor::Pointer).on_press(TxHandler::from_erased(move |s, tx| {
                    vw(s, d, tx);
                    if let Some(cb) = &pm {
                        cb(PickerPanelMode::Year);
                    }
                }));
            }
            line = line.child(el().grow(1.0).h(30.0).center().child(pill));
        }
        grid = grid.child(line);
    }
    grid
}

fn build_matrix_range_cell(key: String, pill: El, state: MatrixCellState, theme: &AntTheme) -> El {
    let (left_bg, right_bg) = if state.disabled {
        (theme.color_bg_container_disabled, theme.color_bg_container_disabled)
    } else if state.in_view && state.in_active_range {
        (theme.primary.bg, theme.primary.bg)
    } else if state.in_view && state.is_range_start && state.has_span {
        (Color::TRANSPARENT, theme.primary.bg)
    } else if state.in_view && state.is_range_end && state.has_span {
        (theme.primary.bg, Color::TRANSPARENT)
    } else {
        (Color::TRANSPARENT, Color::TRANSPARENT)
    };
    el().key(key.clone())
        .grow(1.0)
        .h(30.0)
        .center()
        .child(
            row()
                .key(format!("{key}/band"))
                .pin(Some(0.0), Some(3.0), Some(0.0), Some(3.0))
                .motion(rune::Spring::NONE)
                .frame_motion(rune::Anim::INSTANT)
                .instant_changes()
                .inert()
                .child(el().grow(1.0).h_full().fill(left_bg).motion(rune::Spring::NONE).instant_changes())
                .child(el().grow(1.0).h_full().fill(right_bg).motion(rune::Spring::NONE).instant_changes()),
        )
        .child(pill)
}

fn build_matrix_pill(
    key: String,
    label: String,
    width: f32,
    state: MatrixCellState,
    theme: &AntTheme,
) -> El {
    let highlighted = state.is_highlighted();
    let fill = if state.disabled {
        Color::TRANSPARENT
    } else if highlighted {
        theme.primary.base
    } else {
        Color::TRANSPARENT
    };
    let fg = if state.disabled || !state.in_view {
        theme.color_text_disabled
    } else if highlighted {
        theme.color_text_light_solid
    } else {
        theme.color_text
    };
    let r = theme.border_radius_sm;
    let corners = if state.is_range_start && state.has_span {
        [r, 0.0, 0.0, r]
    } else if state.is_range_end && state.has_span {
        [0.0, r, r, 0.0]
    } else {
        [r; 4]
    };
    let mut pill = el()
        .key(key)
        .role("button")
        .label(label.clone())
        .w(width)
        .h(24.0)
        .center()
        .corners(corners)
        .fill(fill)
        .keyboard_focus_only()
        .child(text(label).font(theme.font_base()).color(fg));
    if state.disabled {
        pill = pill.disabled(true).cursor(Cursor::NotAllowed);
    } else {
        pill = pill.cursor(Cursor::Pointer).hover_fill(if highlighted {
            theme.primary.base
        } else {
            theme.color_fill_tertiary
        });
    }
    pill
}

fn wire_submode_cell(
    mut pill: El,
    target: CalendarDate,
    out_of_range_decade: bool,
    opts: &CalendarPanelOpts<'_>,
) -> El {
    let dis = is_cell_disabled(
        target,
        opts.panel_mode,
        opts.min_date,
        opts.max_date,
        opts.disabled_date,
        opts.hover_from,
    );
    if dis {
        return pill;
    }
    let drilled_in = opts.panel_mode != opts.target_mode.as_panel_mode();
    if !drilled_in && let Some(hov) = opts.on_hover_cell.clone() {
        pill = pill.on_hover_change_any(move |entered, tx| {
            hov(target, entered, tx);
        });
    }
    let vw = opts.on_view_change.clone();
    let pm = opts.on_panel_mode_change.clone();
    let pick = opts.on_pick.clone();
    let cl = (!opts.extra.need_confirm).then(|| opts.extra.on_close.clone()).flatten();
    let back_mode = opts.target_mode.as_panel_mode();

    pill = pill.on_press(TxHandler::from_erased(move |mut s, tx| {
        if let Some(v) = &vw {
            v(s.reborrow(), target, tx);
        }
        if drilled_in || out_of_range_decade {
            if let Some(cb) = &pm {
                cb(back_mode);
            }
        } else {
            if let Some(p) = &pick {
                p(s.reborrow(), Some(target), tx);
            }
            if let Some(c) = &cl {
                c.call(s, tx);
            }
        }
    }));
    pill
}
