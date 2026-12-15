//! Time subpanel, presets rails, footer bar, and standalone embeddable `DatePanel` /
//! `push_external_panel` for `DatePicker` & `RangePicker`.

use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, Tx, TxHandler, col, el, row, text};

use super::picker_chrome_mod::{finish_picker_popup_placed, get_date_ui, update_date_ui};
use super::picker_date_mod::{
    CalendarDate, CellRenderFn, CustomPanelFn, DateChangeCb, DatePickerPart, DatePreset,
    DateViewCb, DisabledDateFn, DisabledTime, ExtraFooterFn, PickerCellInfo, PickerMode,
    PickerPanelMode, PickerPopupStyles, RangePreset,
};
use super::picker_panel_mod::{
    CalendarPanelOpts, DualSide, PanelExtraOpts, build_calendar_panel,
};
use crate::context::UiCtx;
use crate::data_entry::time_picker::TimeValue;
use crate::primitives::PartModifiers;
use crate::theme::{AntTheme, AntThemeExt};

pub(crate) fn build_time_subpanel(
    key: &str,
    time: TimeValue,
    show_seconds: bool,
    disabled_t: &DisabledTime,
    hide_disabled: bool,
    header_bg: Option<Color>,
    body_bg: Option<Color>,
    theme: &AntTheme,
    on_time_change: Rc<dyn Fn(rune::StateAccess<'_>, TimeValue, &mut Tx)>,
) -> El {
    let time_hdr_str = if show_seconds { time.format_hms() } else { time.format_hm() };
    let mut hdr = row()
        .w_full()
        .h(40.0)
        .center()
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
        .border_layout()
        .child(text(time_hdr_str).font(theme.font_strong()).color(theme.color_text));
    if let Some(bg) = header_bg {
        hdr = hdr.fill(bg);
    }

    let col_h = 224.0;
    let cell_h = 28.0;

    let make_col = |sub: &str, count: u8, active: u8| {
        let mut list = col()
            .key(format!("{key}/t-{sub}"))
            .w(56.0)
            .h(col_h)
            .padding(4.0)
            .gap(0.0)
            .scroll(ScrollSpec { stick_bottom: false });
        for n in 0..count {
            let dis = match sub {
                "hr" => disabled_t.is_hour_disabled(n),
                "min" => disabled_t.is_minute_disabled(n),
                _ => disabled_t.is_second_disabled(n),
            };
            if dis && hide_disabled {
                continue;
            }
            let sel = n == active;
            let next = match sub {
                "hr" => TimeValue::new(n, time.minute, time.second),
                "min" => TimeValue::new(time.hour, n, time.second),
                _ => TimeValue::new(time.hour, time.minute, n),
            };
            let lbl = format!("{n:02}");
            let mut cell = el()
                .key(format!("{key}/t-{sub}-{n}"))
                .role("button")
                .label(format!("{sub} {lbl}"))
                .w_full()
                .h(cell_h)
                .center()
                .radius(theme.border_radius_sm)
                .fill(if sel { theme.primary.bg } else { Color::TRANSPARENT })
                .keyboard_focus_only()
                .child(
                    text(lbl)
                        .font(if sel { theme.font_strong() } else { theme.font_base() })
                        .color(if dis {
                            theme.color_text_disabled
                        } else if sel {
                            theme.primary.base
                        } else {
                            theme.color_text
                        }),
                );
            if dis {
                cell = cell.disabled(true).cursor(Cursor::NotAllowed);
            } else {
                let cb = on_time_change.clone();
                cell = cell
                    .hover_fill(if sel { theme.primary.bg } else { theme.color_fill_tertiary })
                    .cursor(Cursor::Pointer)
                    .on_press(TxHandler::from_erased(move |s, tx| cb(s, next, tx)));
            }
            list = list.child(cell);
        }
        list
    };

    let mut cols = row()
        .child(make_col("hr", 24, time.hour))
        .child(el().w(1.0).h(col_h).fill(theme.color_split))
        .child(make_col("min", 60, time.minute));
    if show_seconds {
        cols = cols
            .child(el().w(1.0).h(col_h).fill(theme.color_split))
            .child(make_col("sec", 60, time.second));
    }
    if let Some(bg) = body_bg {
        cols = cols.fill(bg);
    }

    col()
        .key(format!("{key}/time"))
        .border_sides([0.0, 0.0, 0.0, 1.0], theme.color_split)
        .border_layout()
        .child(hdr)
        .child(cols)
}

pub(crate) fn build_date_presets_rail(
    key: &str,
    presets: &[DatePreset],
    emit_pick: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, Option<TimeValue>, &mut Tx)>,
    emit_view: DateViewCb,
    close_handler: TxHandler,
    theme: &AntTheme,
) -> El {
    let mut rail = col()
        .key(format!("{key}/presets"))
        .min_w(120.0)
        .max_w(200.0)
        .max_h(300.0)
        .padding(8.0)
        .gap(2.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .border_sides([0.0, 1.0, 0.0, 0.0], theme.color_split)
        .border_layout();
    for (i, preset) in presets.iter().enumerate() {
        let d = preset.date;
        let t = preset.time;
        let lbl = preset.label.clone();
        let chg = emit_pick.clone();
        let vw = emit_view.clone();
        let cl = close_handler.clone();
        rail = rail.child(
            row()
                .key(format!("{key}/preset-{i}"))
                .role("button")
                .label(lbl.clone())
                .w_full()
                .h(28.0)
                .px(8.0)
                .center_y()
                .radius(theme.border_radius_sm)
                .hover_fill(theme.color_fill_tertiary)
                .cursor(Cursor::Pointer)
                .keyboard_focus_only()
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    vw(s.reborrow(), CalendarDate::new(d.year, d.month, 1), tx);
                    chg(s.reborrow(), d, t, tx);
                    cl.call(s, tx);
                }))
                .child(text(lbl).font(theme.font_base()).color(theme.color_text).truncate()),
        );
    }
    rail
}

pub(crate) fn build_range_presets_rail(
    key: &str,
    presets: &[RangePreset],
    emit_range: Rc<
        dyn Fn(
            rune::StateAccess<'_>,
            Option<CalendarDate>,
            Option<CalendarDate>,
            Option<(TimeValue, TimeValue)>,
            &mut Tx,
        ),
    >,
    emit_view: DateViewCb,
    close_handler: TxHandler,
    theme: &AntTheme,
) -> El {
    let mut rail = col()
        .key(format!("{key}/presets"))
        .min_w(120.0)
        .max_w(200.0)
        .max_h(300.0)
        .padding(8.0)
        .gap(2.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .border_sides([0.0, 1.0, 0.0, 0.0], theme.color_split)
        .border_layout();
    for (i, preset) in presets.iter().enumerate() {
        let (a, b) = (preset.start, preset.end);
        let times = match (preset.start_time, preset.end_time) {
            (Some(ta), Some(tb)) => Some((ta, tb)),
            (Some(ta), None) => Some((ta, TimeValue::new(23, 59, 59))),
            _ => None,
        };
        let lbl = preset.label.clone();
        let rc = emit_range.clone();
        let vw = emit_view.clone();
        let cl = close_handler.clone();
        rail = rail.child(
            row()
                .key(format!("{key}/preset-{i}"))
                .role("button")
                .label(lbl.clone())
                .w_full()
                .h(28.0)
                .px(8.0)
                .center_y()
                .radius(theme.border_radius_sm)
                .hover_fill(theme.color_fill_tertiary)
                .cursor(Cursor::Pointer)
                .keyboard_focus_only()
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    vw(s.reborrow(), CalendarDate::new(a.year, a.month, 1), tx);
                    rc(s.reborrow(), Some(a), Some(b), times, tx);
                    cl.call(s, tx);
                }))
                .child(text(lbl).font(theme.font_base()).color(theme.color_text).truncate()),
        );
    }
    rail
}

pub(crate) struct FooterOpts<'a> {
    pub(crate) show_today: bool,
    pub(crate) show_now: bool,
    pub(crate) need_confirm: bool,
    pub(crate) ok_disabled: bool,
    pub(crate) today_disabled: bool,
    pub(crate) extra_footer: Option<El>,
    pub(crate) footer_bg: Option<Color>,
    pub(crate) on_today: Option<TxHandler>,
    pub(crate) on_now: Option<TxHandler>,
    pub(crate) on_ok: Option<TxHandler>,
    pub(crate) parts: Option<&'a PartModifiers<DatePickerPart>>,
}

pub(crate) fn append_panel_footer(cx: &UiCtx, mut panel: El, key: &str, opts: FooterOpts<'_>) -> El {
    let theme = cx.theme();
    let dp_loc = &cx.locale().date_picker;
    if let Some(extra) = opts.extra_footer {
        let mut ex_row = row()
            .w_full()
            .h(38.0)
            .px(12.0)
            .center_y()
            .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
            .border_layout()
            .child(extra);
        if let Some(bg) = opts.footer_bg {
            ex_row = ex_row.fill(bg);
        }
        panel = panel.child(ex_row);
    }
    let has_action = opts.show_today || opts.show_now || opts.need_confirm;
    if !has_action {
        return panel;
    }

    let mut footer = row()
        .w_full()
        .h(38.0)
        .px(12.0)
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
        .border_layout();
    if let Some(bg) = opts.footer_bg {
        footer = footer.fill(bg);
    }
    footer = if opts.need_confirm {
        footer.justify_between()
    } else {
        footer.center()
    };

    if opts.show_now {
        let mut now_btn = el()
            .key(format!("{key}/now"))
            .role("button")
            .label(dp_loc.now.clone())
            .py(4.0)
            .px(8.0)
            .radius(theme.border_radius_sm)
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .keyboard_focus_only()
            .child(
                text(dp_loc.now.clone())
                    .font(theme.font_base())
                    .color(theme.primary.base)
                    .group_color(theme.primary.hover),
            );
        if let Some(h) = opts.on_now {
            now_btn = now_btn.on_press(h);
        }
        footer = footer.child(now_btn);
    } else if opts.show_today {
        let mut today_btn = el()
            .key(format!("{key}/today"))
            .role("button")
            .label(dp_loc.today.clone())
            .py(4.0)
            .px(8.0)
            .radius(theme.border_radius_sm)
            .keyboard_focus_only()
            .child(
                text(dp_loc.today.clone())
                    .font(theme.font_base())
                    .color(if opts.today_disabled {
                        theme.color_text_disabled
                    } else {
                        theme.primary.base
                    })
                    .group_color(if opts.today_disabled {
                        theme.color_text_disabled
                    } else {
                        theme.primary.hover
                    }),
            );
        if opts.today_disabled {
            today_btn = today_btn.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            today_btn = today_btn.hover_group_pointer().cursor(Cursor::Pointer);
            if let Some(h) = opts.on_today {
                today_btn = today_btn.on_press(h);
            }
        }
        footer = footer.child(today_btn);
    } else if opts.need_confirm {
        footer = footer.child(el().w(1.0).h(1.0));
    }

    if opts.need_confirm {
        let mut ok_btn = el()
            .key(format!("{key}/ok"))
            .role("button")
            .label(dp_loc.ok.clone())
            .h(24.0)
            .px(8.0)
            .center()
            .radius(theme.border_radius_sm)
            .keyboard_focus_only();
        if opts.ok_disabled {
            ok_btn = ok_btn
                .disabled(true)
                .fill(theme.color_bg_container_disabled)
                .border(1.0, theme.color_border)
                .border_layout()
                .cursor(Cursor::NotAllowed)
                .child(text(dp_loc.ok.clone()).font(theme.font_sm()).color(theme.color_text_disabled));
        } else {
            ok_btn = ok_btn
                .fill(theme.primary.base)
                .hover_fill(theme.primary.hover)
                .press_fill(theme.primary.active)
                .cursor(Cursor::Pointer)
                .child(text(dp_loc.ok.clone()).font(theme.font_sm()).color(theme.color_text_light_solid));
            if let Some(ok_h) = opts.on_ok {
                ok_btn = ok_btn.on_press(ok_h);
            }
        }
        footer = footer.child(ok_btn);
    }
    let footer = if let Some(p) = opts.parts {
        p.apply_part(DatePickerPart::Footer, footer, theme)
    } else {
        footer
    };
    panel.child(footer)
}

/// Standalone embeddable Ant Design Calendar Panel (usable inline or inside `Dropdown`, matching `external-panel.tsx`).
pub struct DatePanel {
    key: String,
    value: Option<CalendarDate>,
    view_month: CalendarDate,
    today: CalendarDate,
    mode: PickerMode,
    buddhist_era: bool,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled_date: Option<DisabledDateFn>,
    cell_render: Option<CellRenderFn>,
    custom_panel: Option<CustomPanelFn>,
    extra_footer: Option<ExtraFooterFn>,
    on_select: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    parts: PartModifiers<DatePickerPart>,
}

impl DatePanel {
    pub fn new(key: impl Into<String>, value: Option<CalendarDate>) -> Self {
        let v = value.unwrap_or(CalendarDate::new(2026, 12, 12));
        Self {
            key: key.into(),
            value,
            view_month: CalendarDate::new(v.year, v.month, 1),
            today: CalendarDate::new(2026, 12, 12),
            mode: PickerMode::Date,
            buddhist_era: false,
            min_date: None,
            max_date: None,
            disabled_date: None,
            cell_render: None,
            custom_panel: None,
            extra_footer: None,
            on_select: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn view_month(mut self, view: CalendarDate) -> Self { self.view_month = view; self }
    pub fn today(mut self, today: CalendarDate) -> Self { self.today = today; self }
    pub fn picker(mut self, mode: PickerMode) -> Self { self.mode = mode; self }
    pub fn buddhist_era(mut self, enable: bool) -> Self { self.buddhist_era = enable; self }
    pub fn min_date(mut self, min: CalendarDate) -> Self { self.min_date = Some(min); self }
    pub fn max_date(mut self, max: CalendarDate) -> Self { self.max_date = Some(max); self }
    pub fn cell_render(mut self, f: impl Fn(CalendarDate, PickerCellInfo, El, &AntTheme) -> El + 'static) -> Self {
        self.cell_render = Some(Rc::new(f));
        self
    }
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx)));
        self
    }
    pub fn parts(mut self, parts: PartModifiers<DatePickerPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
    pub fn map_part(mut self, part: DatePickerPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let ui = get_date_ui(cx, &self.key);
        let view = ui.view_month.unwrap_or(self.view_month);
        let pmode = ui.panel_mode.unwrap_or_else(|| self.mode.as_panel_mode());
        let k_vw = self.key.clone();
        let store_vw = store.clone();
        let scope_vw = scope.to_owned();
        let on_vw: DateViewCb = Rc::new(move |_, m, _| {
            update_date_ui(&store_vw, &scope_vw, &k_vw, |st| st.view_month = Some(m));
        });
        let k_pm = self.key.clone();
        let store_pm = store.clone();
        let scope_pm = scope.to_owned();
        let on_pm = Rc::new(move |m: PickerPanelMode| {
            update_date_ui(&store_pm, &scope_pm, &k_pm, |st| st.panel_mode = Some(m));
        });
        let user_sel = self.on_select;
        let on_pick: DateChangeCb = Rc::new(move |s, d, tx| {
            if let (Some(date), Some(cb)) = (d, &user_sel) {
                cb(s, date, tx);
            }
        });
        let extra = self.extra_footer.map(|f| f(pmode, theme));
        let panel = build_calendar_panel(CalendarPanelOpts {
            key: &self.key,
            view_month: view,
            panel_mode: pmode,
            target_mode: self.mode,
            dual_side: DualSide::Single,
            selected_start: self.value,
            selected_end: None,
            selected_multi: &[],
            hover_date: None,
            hover_from: None,
            today: self.today,
            buddhist_era: self.buddhist_era,
            min_date: self.min_date,
            max_date: self.max_date,
            disabled_date: self.disabled_date.as_ref(),
            cell_render: self.cell_render.as_ref(),
            custom_panel: self.custom_panel.as_ref(),
            cx,
            on_view_change: Some(on_vw),
            on_panel_mode_change: Some(on_pm),
            on_hover_cell: None,
            on_pick: Some(on_pick.clone()),
            extra: PanelExtraOpts {
                show_today: self.mode == PickerMode::Date,
                show_now: false,
                need_confirm: false,
                extra_footer: extra,
                popup_styles: &PickerPopupStyles::default(),
                on_today_pick: Some(on_pick),
                on_now_pick: None,
                on_confirm: None,
                on_close: None,
                on_today_close: None,
            },
            parts: Some(&self.parts),
        });
        let mut container = col()
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_elevated)
            .child(panel);
        if theme.dark {
            container = container.border(1.0, theme.color_border_secondary);
        }
        let container = theme.apply_shadow(container, &theme.box_shadow_secondary);
        self.parts.apply_root(self.parts.apply_part(DatePickerPart::Popup, container, theme), theme)
    }
}

/// Anchors a pre-built popup via `cx.push_popup` for external trigger controls (`external-panel.tsx`).
pub fn push_external_panel(
    cx: &UiCtx,
    trigger_key: impl Into<String>,
    scrim_key: impl Into<String>,
    content: El,
    on_close: TxHandler,
) {
    let trig = trigger_key.into();
    cx.push_popup(rune_headless::scrim_handler(scrim_key.into(), on_close.clone()));
    cx.push_popup(finish_picker_popup_placed(
        cx,
        content.hit().on_press(TxHandler::any(|tx: &mut Tx| tx.live_only())),
        trig,
        crate::types::Placement::BottomLeft,
        Some(on_close),
        &PickerPopupStyles::default(),
        None,
    ));
}
