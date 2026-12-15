//! Dual-month and `show_time` popup assembly for `RangePicker`.

use std::rc::Rc;

use rune::{Align, Cursor, Side, Tx, TxHandler, el, row, text};

use super::picker_chrome_mod::{get_range_ui_scoped, update_range_ui};
use super::picker_date_mod::{
    CalendarDate, CellRenderFn, DateChangeCb, DatePickerPart, DateViewCb, DisabledDateFn,
    DisabledRangeTimeFn, DisabledTime, ExtraFooterFn, PickerMode, PickerPanelMode,
    PickerPopupStyles, RangePart, RangePreset,
};
use super::picker_panel_extra_mod::{build_range_presets_rail, build_time_subpanel};
use super::picker_panel_mod::{
    CalendarPanelOpts, DualSide, PanelExtraOpts, build_calendar_panel, dual_right_view,
};
use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::data_entry::time_picker::TimeValue;
use crate::primitives::PartModifiers;
use crate::types::Placement;

pub(crate) type EmitRangeFn = Rc<
    dyn Fn(
        rune::StateAccess<'_>,
        Option<CalendarDate>,
        Option<CalendarDate>,
        Option<(TimeValue, TimeValue)>,
        &mut Tx,
    ),
>;

pub(crate) struct RangePopupCfg<'a> {
    pub(crate) key: &'a str,
    pub(crate) trigger_key: String,
    pub(crate) cur_start: Option<CalendarDate>,
    pub(crate) cur_end: Option<CalendarDate>,
    pub(crate) cur_st_t: TimeValue,
    pub(crate) cur_en_t: TimeValue,
    pub(crate) cur_view: CalendarDate,
    pub(crate) pmode: PickerPanelMode,
    pub(crate) mode: PickerMode,
    pub(crate) today: CalendarDate,
    pub(crate) has_time: bool,
    pub(crate) show_sec: bool,
    pub(crate) need_conf: bool,
    pub(crate) hide_disabled: bool,
    pub(crate) active_part: RangePart,
    pub(crate) arrow_x: f32,
    pub(crate) half_w: f32,
    pub(crate) disabled_pair: [bool; 2],
    pub(crate) buddhist_era: bool,
    pub(crate) placement: Placement,
    pub(crate) flipped_top: Option<bool>,
    pub(crate) hover_date: Option<CalendarDate>,
    pub(crate) min_date: Option<CalendarDate>,
    pub(crate) max_date: Option<CalendarDate>,
    pub(crate) disabled_date: Option<&'a DisabledDateFn>,
    pub(crate) disabled_time: Option<&'a DisabledRangeTimeFn>,
    pub(crate) cell_render: Option<&'a CellRenderFn>,
    pub(crate) presets: &'a [RangePreset],
    pub(crate) extra_footer: Option<ExtraFooterFn>,
    pub(crate) popup_styles: &'a PickerPopupStyles,
    pub(crate) enter_tween: Option<rune::Tween<f32>>,
    pub(crate) user_pick: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    pub(crate) user_view: Option<DateViewCb>,
    pub(crate) user_ok: Option<TxHandler>,
    pub(crate) emit_range: EmitRangeFn,
    pub(crate) close_handler: TxHandler,
    pub(crate) parts: &'a PartModifiers<DatePickerPart>,
}

pub(crate) fn push_range_popup(cfg: RangePopupCfg<'_>, cx: &UiCtx) {
    let theme = cx.theme();
    let ok_label = &cx.locale().date_picker.ok;
    let store = cx.store();
    let scope = cx.scope();

    let k_pk = cfg.key.to_owned();
    let user_pick = cfg.user_pick;
    let dis_p = cfg.disabled_pair;
    let cur_start = cfg.cur_start;
    let cur_end = cfg.cur_end;
    let active_part = cfg.active_part;
    let er_pick = cfg.emit_range.clone();
    let need_conf = cfg.need_conf;
    let close_after_pick = cfg.close_handler.clone();
    let store_pk = store.clone();
    let scope_pk = scope.to_owned();

    let emit_pick: DateChangeCb = Rc::new(move |mut s, d, tx| {
        let Some(date) = d else { return; };
        if let Some(p) = &user_pick {
            let should_close = !need_conf && cur_start.is_some() && cur_end.is_none();
            p(s.reborrow(), date, tx);
            if should_close {
                close_after_pick.call(s, tx);
            }
            return;
        }
        let (na, nb, next_part) = match dis_p {
            [false, true] => (Some(date), cur_end, RangePart::Start),
            [true, false] => (cur_start, Some(date), RangePart::End),
            _ if need_conf => {
                if active_part == RangePart::Start {
                    let next_end = if cur_end.is_some_and(|e| date > e) {
                        None
                    } else {
                        cur_end
                    };
                    (Some(date), next_end, RangePart::Start)
                } else if let Some(st_d) = cur_start && date < st_d {
                    (Some(date), Some(st_d), RangePart::End)
                } else {
                    (cur_start, Some(date), RangePart::End)
                }
            }
            _ if active_part == RangePart::Start => {
                if let Some(e) = cur_end && date > e && dis_p == [false, false] && cur_start.is_none() {
                    (Some(date), None, RangePart::End)
                } else if cur_start.is_some() && cur_end.is_some() {
                    (Some(date), None, RangePart::End)
                } else {
                    (Some(date), cur_end, RangePart::End)
                }
            }
            _ => {
                if let Some(st_d) = cur_start {
                    if date < st_d {
                        (Some(date), Some(st_d), RangePart::Start)
                    } else {
                        (Some(st_d), Some(date), RangePart::End)
                    }
                } else {
                    (None, Some(date), RangePart::Start)
                }
            }
        };
        update_range_ui(&store_pk, &scope_pk, &k_pk, |st| {
            if st.open_snapshot.is_none() {
                st.open_snapshot = Some((cur_start, cur_end));
            }
            st.active_part = next_part;
            st.hover_date = None;
        });
        let complete = !need_conf && (dis_p != [false, false] || (na.is_some() && nb.is_some()));
        er_pick(s.reborrow(), na, nb, None, tx);
        if complete {
            update_range_ui(&store_pk, &scope_pk, &k_pk, |st| st.open_snapshot = None);
            close_after_pick.call(s, tx);
        }
    });

    let k_vw = cfg.key.to_owned();
    let user_view = cfg.user_view;
    let store_vw = store.clone();
    let scope_vw = scope.to_owned();
    let emit_view: DateViewCb = Rc::new(move |s, d, tx| {
        if let Some(cb) = &user_view {
            cb(s, d, tx);
        } else {
            update_range_ui(&store_vw, &scope_vw, &k_vw, |st| st.view_month = Some(d));
        }
    });

    let k_pm = cfg.key.to_owned();
    let store_pm = store.clone();
    let scope_pm = scope.to_owned();
    let on_pm = Rc::new(move |m: PickerPanelMode| {
        update_range_ui(&store_pm, &scope_pm, &k_pm, |st| st.panel_mode = Some(m));
    });

    let hover_from = match (active_part, cur_start, cur_end) {
        (RangePart::End, Some(a), None) => Some(a),
        (RangePart::Start, None, Some(b)) => Some(b),
        _ => None,
    };
    let k_hov = cfg.key.to_owned();
    let store_hov = store.clone();
    let scope_hov = scope.to_owned();
    let on_hover: Option<Rc<dyn Fn(CalendarDate, bool, &mut Tx)>> = hover_from.is_some().then(|| {
        Rc::new(move |d: CalendarDate, entered: bool, tx: &mut Tx| {
            let cur = get_range_ui_scoped(&store_hov, &scope_hov, &k_hov).hover_date;
            let next = if entered {
                Some(d)
            } else if cur == Some(d) {
                None
            } else {
                cur
            };
            if cur == next {
                tx.live_only();
            } else {
                update_range_ui(&store_hov, &scope_hov, &k_hov, |st| st.hover_date = next);
            }
        }) as Rc<dyn Fn(CalendarDate, bool, &mut Tx)>
    });

    let make_extra = || PanelExtraOpts {
        show_today: false,
        show_now: false,
        need_confirm: false,
        extra_footer: None,
        popup_styles: cfg.popup_styles,
        on_today_pick: None,
        on_now_pick: None,
        on_confirm: None,
        on_close: None,
        on_today_close: None,
    };

    let left_p = build_calendar_panel(CalendarPanelOpts {
        key: &format!("{}-l", cfg.key),
        view_month: cfg.cur_view,
        panel_mode: cfg.pmode,
        target_mode: cfg.mode,
        dual_side: if cfg.has_time { DualSide::Single } else { DualSide::DualLeft },
        selected_start: cur_start,
        selected_end: cur_end,
        selected_multi: &[],
        hover_date: cfg.hover_date,
        hover_from,
        today: cfg.today,
        buddhist_era: cfg.buddhist_era,
        min_date: cfg.min_date,
        max_date: cfg.max_date,
        disabled_date: cfg.disabled_date,
        cell_render: cfg.cell_render,
        custom_panel: None,
        cx,
        on_view_change: Some(emit_view.clone()),
        on_panel_mode_change: Some(on_pm.clone()),
        on_hover_cell: on_hover.clone(),
        on_pick: Some(emit_pick.clone()),
        extra: make_extra(),
        parts: Some(cfg.parts),
    });

    let panels_row = if cfg.has_time {
        let active_date = if active_part == RangePart::Start {
            cur_start.unwrap_or(cfg.today)
        } else {
            cur_end.unwrap_or(cfg.today)
        };
        let active_time = if active_part == RangePart::Start {
            cfg.cur_st_t
        } else {
            cfg.cur_en_t
        };
        let dis_t = cfg
            .disabled_time
            .map_or_else(DisabledTime::default, |f| f(active_date, active_part));
        let er_t = cfg.emit_range.clone();
        let (st_t, en_t) = (cfg.cur_st_t, cfg.cur_en_t);
        let on_time_chg = Rc::new(move |s: rune::StateAccess<'_>, tv: TimeValue, tx: &mut Tx| {
            let pair = if active_part == RangePart::Start { (tv, en_t) } else { (st_t, tv) };
            er_t(s, cur_start, cur_end, Some(pair), tx);
        });
        let time_sub = build_time_subpanel(
            &format!("{}-time", cfg.key),
            active_time,
            cfg.show_sec,
            &dis_t,
            cfg.hide_disabled,
            cfg.popup_styles.header_bg,
            cfg.popup_styles.body_bg,
            theme,
            on_time_chg,
        );
        row().gap(0.0).child(left_p).child(time_sub)
    } else {
        let right_view = dual_right_view(cfg.mode, cfg.cur_view);
        let right_p = build_calendar_panel(CalendarPanelOpts {
            key: &format!("{}-r", cfg.key),
            view_month: right_view,
            panel_mode: cfg.pmode,
            target_mode: cfg.mode,
            dual_side: DualSide::DualRight,
            selected_start: cur_start,
            selected_end: cur_end,
            selected_multi: &[],
            hover_date: cfg.hover_date,
            hover_from,
            today: cfg.today,
            buddhist_era: cfg.buddhist_era,
            min_date: cfg.min_date,
            max_date: cfg.max_date,
            disabled_date: cfg.disabled_date,
            cell_render: cfg.cell_render,
            custom_panel: None,
            cx,
            on_view_change: Some(emit_view.clone()),
            on_panel_mode_change: Some(on_pm),
            on_hover_cell: on_hover,
            on_pick: Some(emit_pick),
            extra: make_extra(),
            parts: Some(cfg.parts),
        });
        row()
            .gap(0.0)
            .child(left_p)
            .child(el().w(1.0).h_full().fill(theme.color_split))
            .child(right_p)
    };

    let mut main_col = rune::col().child(panels_row);
    if let Some(ex_fn) = cfg.extra_footer {
        let ex = ex_fn(cfg.pmode, theme);
        let mut ex_row = row()
            .w_full()
            .h(38.0)
            .px(12.0)
            .center_y()
            .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
            .border_layout()
            .child(ex);
        if let Some(bg) = cfg.popup_styles.footer_bg {
            ex_row = ex_row.fill(bg);
        }
        main_col = main_col.child(ex_row);
    }
    if need_conf {
        let ok_disabled = (active_part == RangePart::Start && cur_start.is_none())
            || (active_part == RangePart::End && cur_end.is_none());
        let mut ok_btn = el()
            .key(format!("{}/ok", cfg.key))
            .role("button")
            .label(ok_label.clone())
            .h(24.0)
            .px(8.0)
            .center()
            .radius(theme.border_radius_sm)
            .keyboard_focus_only();
        if ok_disabled {
            ok_btn = ok_btn
                .disabled(true)
                .fill(theme.color_bg_container_disabled)
                .border(1.0, theme.color_border)
                .border_layout()
                .cursor(Cursor::NotAllowed)
                .child(text(ok_label.clone()).font(theme.font_sm()).color(theme.color_text_disabled));
        } else {
            let k_ok = cfg.key.to_owned();
            let u_ok = cfg.user_ok;
            let cl_ok = cfg.close_handler.clone();
            let store_ok = store.clone();
            let scope_ok = scope.to_owned();
            let ok_h = TxHandler::from_erased(move |mut s, tx| {
                if let Some(cb) = &u_ok {
                    cb.call(s.reborrow(), tx);
                }
                let confirmed_start = get_range_ui_scoped(&store_ok, &scope_ok, &k_ok).confirmed_start_in_session;
                if active_part == RangePart::Start && !dis_p[1] && (cur_end.is_none() || !confirmed_start) {
                    update_range_ui(&store_ok, &scope_ok, &k_ok, |st| {
                        st.active_part = RangePart::End;
                        st.confirmed_start_in_session = true;
                        st.hover_date = None;
                    });
                } else if active_part == RangePart::End && !dis_p[0] && cur_start.is_none() {
                    update_range_ui(&store_ok, &scope_ok, &k_ok, |st| {
                        st.active_part = RangePart::Start;
                        st.hover_date = None;
                    });
                } else {
                    update_range_ui(&store_ok, &scope_ok, &k_ok, |st| {
                        st.open_snapshot = None;
                        st.open_time_snapshot = None;
                        st.confirmed_start_in_session = false;
                    });
                    cl_ok.call(s, tx);
                }
            });
            ok_btn = ok_btn
                .fill(theme.primary.base)
                .hover_fill(theme.primary.hover)
                .press_fill(theme.primary.active)
                .cursor(Cursor::Pointer)
                .on_press(ok_h)
                .child(text(ok_label.clone()).font(theme.font_sm()).color(theme.color_text_light_solid));
        }
        let footer_row = row().w_full()
            .h(38.0)
            .px(12.0)
            .center_y()
            .justify_end()
            .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
            .border_layout()
            .child(ok_btn);
        main_col = main_col.child(cfg.parts.apply_part(DatePickerPart::Footer, footer_row, theme));
    }

    let radius = cfg.popup_styles.container_radius.unwrap_or(theme.border_radius_lg);
    let bg = cfg.popup_styles.container_bg.unwrap_or(theme.color_bg_elevated);
    let card_inner = if cfg.presets.is_empty() {
        main_col
    } else {
        let rail = build_range_presets_rail(
            cfg.key,
            cfg.presets,
            cfg.emit_range,
            emit_view,
            cfg.close_handler.clone(),
            theme,
        );
        row().gap(0.0).child(rail).child(main_col)
    };
    let mut card = card_inner
        .key(format!("{}/card", cfg.key))
        .hit()
        .on_press(TxHandler::any(|tx: &mut Tx| tx.live_only()))
        .radius(radius)
        .fill(bg)
        .instant_changes();
    if let Some(bc) = cfg.popup_styles.container_border_color {
        let bw = cfg.popup_styles.container_border_width.unwrap_or(1.0);
        card = card.border(bw, bc).border_layout();
    } else if theme.dark {
        card = card.border(1.0, theme.color_border_secondary);
    }
    card = cfg.parts.apply_part(DatePickerPart::Popup, theme.apply_shadow(card, &theme.box_shadow_secondary), theme);

    let (side, align) = cfg.placement.to_side_align();
    let default_top = side == Side::Top;
    let is_top = cfg.flipped_top.unwrap_or(default_top);
    let eff_placement = if is_top == default_top {
        cfg.placement
    } else if is_top {
        match align {
            Align::End => Placement::TopRight,
            Align::Center => Placement::Top,
            Align::Start => Placement::TopLeft,
        }
    } else {
        match align {
            Align::End => Placement::BottomRight,
            Align::Center => Placement::Bottom,
            Align::Start => Placement::BottomLeft,
        }
    };
    let arrow_border = cfg.popup_styles.container_border_color.unwrap_or_else(|| {
        if theme.dark {
            theme.color_border_secondary
        } else {
            theme.color_border_secondary.alpha(0.55)
        }
    });
    let arrow_sides = if is_top { [0.0, 1.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0, 1.0] };
    let arrow_anim = crate::motion::range_bar_anim(theme);
    let mut arrow = el()
        .key(format!("{}/range-arrow", cfg.key))
        .w(8.0)
        .h(8.0)
        .radius(1.5)
        .fill(bg)
        .border_sides(arrow_sides, arrow_border)
        .rotate(std::f32::consts::FRAC_PI_4)
        .inert();
    let mut arrow_strip = row().h(8.0).inert();
    if align == Align::End {
        let right_inset = match active_part {
            RangePart::Start => (cfg.half_w + 32.0 + cfg.half_w).max(16.0),
            RangePart::End => cfg.half_w.max(16.0),
        };
        arrow_strip = arrow_strip.justify_end().pr(12.0);
        arrow = arrow
            .offset(-right_inset, 0.0)
            .offset_motion(arrow_anim)
            .animated_changes();
    } else {
        let clamped_x = cfg.arrow_x.max(12.0);
        arrow = arrow
            .offset(clamped_x, 0.0)
            .offset_motion(arrow_anim)
            .animated_changes();
    }
    arrow_strip = if is_top {
        arrow_strip.pin(Some(0.0), None, Some(0.0), Some(2.0))
    } else {
        arrow_strip.pin(Some(0.0), Some(2.0), Some(0.0), None)
    }
    .child(arrow);

    let k_any = cfg.key.to_owned();
    let k_flip = cfg.key.to_owned();
    let cl_any = cfg.close_handler.clone();
    let store_flip = store.clone();
    let scope_flip = scope.to_owned();
    let store_any = store.clone();
    let scope_any = scope.to_owned();
    let mut outer = rune::col().key(format!("{}/popup", cfg.key)).child(card);
    outer = if is_top { outer.pb(6.0) } else { outer.pt(6.0) };
    outer = outer
        .child(arrow_strip)
        .instant_changes()
        .anchored_fit(cfg.trigger_key.clone(), side, align, 4.0)
        .focus_return(cfg.trigger_key)
        .on_escape_handler(cfg.close_handler)
        .on_layout_any(move |pop_rect, tx| {
            let st = get_range_ui_scoped(&store_flip, &scope_flip, &k_flip);
            if let Some(tr_rect) = st.box_rect {
                let actually_above = pop_rect[1] + pop_rect[3] <= tr_rect[1] + 2.0;
                let cur_top = st.popup_flipped_top.unwrap_or(default_top);
                if cur_top != actually_above {
                    update_range_ui(&store_flip, &scope_flip, &k_flip, |u| {
                        u.popup_flipped_top = Some(actually_above);
                    });
                    return;
                }
            }
            tx.live_only();
        })
        .on_any_press_handler(rune::AnyPressHandler::from_erased(
            move |s, _btn, ev, tx| {
                let in_popup = ev.x >= 0.0 && ev.y >= 0.0 && ev.x <= ev.w && ev.y <= ev.h;
                let in_box = get_range_ui_scoped(&store_any, &scope_any, &k_any)
                    .box_rect
                    .is_some_and(|[x, y, w, h]| {
                        ev.window_x >= x
                            && ev.window_x <= x + w
                            && ev.window_y >= y
                            && ev.window_y <= y + h
                    });
                if !in_popup && !in_box {
                    cl_any.call(s, tx);
                } else {
                    tx.live_only();
                }
            },
        ));
    outer = crate::motion::apply_picker_slide_transition(
        outer,
        eff_placement,
        theme,
        cfg.enter_tween.as_ref(),
    );
    cx.push_popup(outer);
}
