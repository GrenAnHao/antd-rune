//! Demos 10-18 for the Ant Design v6 `DatePicker` documentation page.

use antd_rune::prelude::*;
use rune::{El, TextStyle, col, el, text};

use super::DatePickerDemoState;
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

pub(super) fn demos_part_b(cx: &UiCtx) -> Vec<crate::code_box::CodeBoxSpec> {
    let theme = cx.theme();
    let today = CalendarDate::new(2026, 12, 12);
    let view = CalendarDate::new(2026, 12, 1);

    // 10. disabled.tsx
    let d15 = CalendarDate::new(2015, 6, 6);
    let d_disabled = col()
        .w_full()
        .gap(12.0)
        .child(DatePicker::new("dp-dis-1", Some(d15), d15).disabled(true).build(cx))
        .child(DatePicker::new("dp-dis-2", Some(d15), d15).picker(PickerMode::Month).format("YYYY-MM").disabled(true).build(cx))
        .child(RangePicker::new("dp-dis-3", Some(d15), Some(d15), d15).disabled(true).build(cx))
        .child(
            RangePicker::new(
                "dp-dis-4",
                Some(CalendarDate::new(2019, 9, 3)),
                Some(CalendarDate::new(2019, 11, 22)),
                CalendarDate::new(2019, 9, 1),
            )
            .disabled_pair([false, true])
            .build(cx),
        )
        .child(
            DatePicker::new(
                "dp-dis-5",
                Some(CalendarDate::new(2019, 9, 3)),
                CalendarDate::new(2019, 9, 1),
            )
            .min_date(CalendarDate::new(2019, 6, 1))
            .max_date(CalendarDate::new(2020, 6, 30))
            .build(cx),
        );

    // 11. disabled-date.tsx
    let dis_before_eq_today = move |d: CalendarDate, _| d <= today;
    let dis_before_month = move |d: CalendarDate, _| d.month_index() < today.month_index();
    let d_disabled_date = col()
        .w_full()
        .gap(12.0)
        .child(
            DatePicker::new("dp-dd-1", None, view)
                .format("YYYY-MM-DD HH:mm:ss")
                .disabled_date(dis_before_eq_today)
                .disabled_time(|_| DisabledTime {
                    hours: (4..24).collect(),
                    minutes: (30..60).collect(),
                    seconds: vec![55, 56],
                })
                .show_time_config(ShowTimeConfig::hms().default_open_value(TimeValue::new(0, 0, 0)))
                .build(cx),
        )
        .child(
            DatePicker::new("dp-dd-2", None, view)
                .picker(PickerMode::Month)
                .disabled_date(dis_before_month)
                .build(cx),
        )
        .child(
            RangePicker::new("dp-dd-3", None, None, view)
                .disabled_date(dis_before_eq_today)
                .build(cx),
        )
        .child(
            RangePicker::new("dp-dd-4", None, None, view)
                .disabled_date(dis_before_eq_today)
                .disabled_time(|_, part| match part {
                    RangePart::Start => DisabledTime {
                        hours: (4..24).collect(),
                        minutes: (30..60).collect(),
                        seconds: vec![55, 56],
                    },
                    RangePart::End => DisabledTime {
                        hours: (20..24).collect(),
                        minutes: (0..31).collect(),
                        seconds: vec![55, 56],
                    },
                })
                .show_time_config(
                    ShowTimeConfig::hms()
                        .hide_disabled_options(true)
                        .default_range_open_values(TimeValue::new(0, 0, 0), TimeValue::new(11, 59, 59)),
                )
                .format("YYYY-MM-DD HH:mm:ss")
                .build(cx),
        );

    // 12. allow-empty.tsx
    let d_allow_empty = RangePicker::new("dp-ae", None, None, view)
        .placeholders("Start Date", "Till Now")
        .allow_empty([false, true])
        .build(cx);

    // 13. select-in-range.tsx
    let d_select_in_range = col()
        .w_full()
        .gap(8.0)
        .child(text("7 days range").font(TextStyle::new(16.0, 600.0).lh(24.0)).color(theme.color_text))
        .child(
            RangePicker::new("dp-sir-7d", None, None, view)
                .disabled_date(|cur, info| {
                    let Some(from) = info.from else { return false; };
                    let min_d = from.add_days(-6);
                    let max_d = from.add_days(6);
                    match info.mode {
                        PickerPanelMode::Year => cur.year < min_d.year || cur.year > max_d.year,
                        PickerPanelMode::Month => {
                            cur.month_index() < min_d.month_index() || cur.month_index() > max_d.month_index()
                        }
                        _ => cur.diff_days(from).abs() >= 7,
                    }
                })
                .build(cx),
        )
        .child(text("6 months range").font(TextStyle::new(16.0, 600.0).lh(24.0)).color(theme.color_text))
        .child(
            RangePicker::new("dp-sir-6m", None, None, view)
                .picker(PickerMode::Month)
                .disabled_date(|cur, info| {
                    let Some(from) = info.from else { return false; };
                    let min_d = from.add_months(-5);
                    let max_d = from.add_months(5);
                    match info.mode {
                        PickerPanelMode::Year => cur.year < min_d.year || cur.year > max_d.year,
                        _ => cur.month_index() < min_d.month_index() || cur.month_index() > max_d.month_index(),
                    }
                })
                .build(cx),
        );

    // 14. preset-ranges.tsx
    let range_presets = vec![
        RangePreset::new("Last 7 Days", today.add_days(-7), today),
        RangePreset::new("Last 14 Days", today.add_days(-14), today),
        RangePreset::new("Last 30 Days", today.add_days(-30), today),
        RangePreset::new("Last 90 Days", today.add_days(-90), today),
    ];
    let mut time_presets = vec![
        RangePreset::new("Now ~ EOD", today, today)
            .with_times(TimeValue::new(0, 0, 0), TimeValue::new(23, 59, 59)),
    ];
    time_presets.extend(range_presets.clone());
    let d_presets = col()
        .w_full()
        .gap(12.0)
        .child(
            DatePicker::new("dp-pre-single", None, view)
                .presets(vec![
                    ("Yesterday".into(), today.add_days(-1)),
                    ("Last Week".into(), today.add_days(-7)),
                    ("Last Month".into(), today.add_months(-1)),
                ])
                .build(cx),
        )
        .child(
            RangePicker::new("dp-pre-range", None, None, view)
                .preset_items(range_presets)
                .build(cx),
        )
        .child(
            RangePicker::new("dp-pre-range-time", None, None, view)
                .preset_items(time_presets)
                .show_time(true)
                .format("YYYY/MM/DD HH:mm:ss")
                .build(cx),
        );

    // 15. extra-footer.tsx
    let d_extra_footer = col()
        .w_full()
        .gap(12.0)
        .child(DatePicker::new("dp-ef-1", None, view).extra_footer_text("extra footer").build(cx))
        .child(DatePicker::new("dp-ef-2", None, view).extra_footer_text("extra footer").show_time(true).build(cx))
        .child(RangePicker::new("dp-ef-3", None, None, view).extra_footer_text("extra footer").build(cx))
        .child(RangePicker::new("dp-ef-4", None, None, view).extra_footer_text("extra footer").show_time(true).build(cx))
        .child(DatePicker::new("dp-ef-5", None, view).picker(PickerMode::Month).extra_footer_text("extra footer").build(cx));

    // 16. size.tsx
    let sz_mode = read_doc::<DatePickerDemoState>(cx, "state").size_mode;
    let sz_key = match sz_mode {
        ComponentSize::Large => "large",
        ComponentSize::Small => "small",
        ComponentSize::Middle => "medium",
    };
    let d_size = col()
        .w_full()
        .gap(12.0)
        .child(
            RadioGroup::new(
                "dp-size-rg",
                vec![
                    ChoiceOption::new("large", "Large"),
                    ChoiceOption::new("medium", "Medium"),
                    ChoiceOption::new("small", "Small"),
                ],
                sz_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<DatePickerDemoState>(st, "date-picker", "state", |l| {
                    l.size_mode = match v {
                        "large" => ComponentSize::Large,
                        "small" => ComponentSize::Small,
                        _ => ComponentSize::Middle,
                    };
                });
            })
            .build(cx),
        )
        .child(DatePicker::new("dp-sz-1", None, view).size(sz_mode).build(cx))
        .child(DatePicker::new("dp-sz-2", None, view).size(sz_mode).picker(PickerMode::Month).build(cx))
        .child(RangePicker::new("dp-sz-3", None, None, view).size(sz_mode).build(cx))
        .child(DatePicker::new("dp-sz-4", None, view).size(sz_mode).picker(PickerMode::Week).build(cx));

    // 17. cell-render.tsx
    let render_day1 = |d: CalendarDate, info: PickerCellInfo, origin: El, t: &AntTheme| -> El {
        if info.mode != PickerPanelMode::Date || d.day != 1 {
            return origin;
        }
        let inner_fill = if info.selected {
            t.primary.base
        } else {
            t.color_bg_elevated
        };
        let fg = if info.selected {
            t.color_text_light_solid
        } else if info.disabled || !info.in_view {
            t.color_text_disabled
        } else {
            t.color_text
        };
        el().w(24.0)
            .h(24.0)
            .center()
            .radius(999.0)
            .fill(t.primary.base)
            .child(
                el().w(22.0)
                    .h(22.0)
                    .center()
                    .radius(999.0)
                    .fill(inner_fill)
                    .child(text(d.day.to_string()).font(t.font_base()).color(fg)),
            )
    };
    let d_cell_render = col()
        .w_full()
        .gap(12.0)
        .child(DatePicker::new("dp-cr-1", None, view).cell_render(render_day1).build(cx))
        .child(RangePicker::new("dp-cr-2", None, None, view).cell_render(render_day1).build(cx));

    // 18. components.tsx
    let dp = read_doc::<DatePickerDemoState>(cx, "state");
    let (comp_slider_day, comp_open, comp_val) = (dp.comp_slider_day, dp.comp_open, dp.comp_val);
    let jan1_2026 = CalendarDate::new(2026, 1, 1);
    let panel_cx = cx.clone();
    let d_components = DatePicker::new("dp-comp-dp", comp_val, jan1_2026)
        .open(comp_open)
        .show_now(false)
        .on_toggle(|st: &mut GalleryState| mutate_doc::<DatePickerDemoState>(st, "date-picker", "state", |l| l.comp_open = !l.comp_open))
        .on_close(|st: &mut GalleryState, _| mutate_doc::<DatePickerDemoState>(st, "date-picker", "state", |l| l.comp_open = false))
        .on_change(|st: &mut GalleryState, v, _| mutate_doc::<DatePickerDemoState>(st, "date-picker", "state", |l| l.comp_val = v))
        .custom_panel(move |ctx, t| {
            let pick_date = jan1_2026.add_days(comp_slider_day.round() as i32);
            let p_cx = panel_cx.with_theme(t.clone());
            col()
                .w(288.0)
                .padding(16.0)
                .gap(10.0)
                .child(text("The BEST Picker Panel").font(TextStyle::new(18.0, 600.0).lh(26.0)).color(t.color_text))
                .child(
                    Slider::new("dp-comp-slider", comp_slider_day)
                        .min(0.0)
                        .max(364.0)
                        .on_change(|st: &mut GalleryState, v, _| mutate_doc::<DatePickerDemoState>(st, "date-picker", "state", |l| l.comp_slider_day = v))
                        .build(&p_cx),
                )
                .child(
                    Button::new("That's It!")
                        .key("dp-comp-btn")
                        .primary()
                        .on_press_handler(ctx.select_handler(pick_date))
                        .build(&p_cx),
                )
        })
        .build(cx);

    vec![
        crate::code_box::CodeBoxSpec::new("dp-disabled", "禁用", "选择框的不可用状态。你也可以通过数组单独禁用 RangePicker 的其中一项。", "RangePicker::new(\"rp\", a, b, view).disabled_pair([false, true]).build(&theme, &mut layer)", d_disabled),
        crate::code_box::CodeBoxSpec::new("dp-disabled-date", "不可选择日期和时间", "可用 disabled_date 和 disabled_time 分别禁止选择部分日期和时间，支持 hide_disabled_options。", "DatePicker::new(\"dp\", None, v).disabled_date(...).disabled_time(...).show_time(true)", d_disabled_date),
        crate::code_box::CodeBoxSpec::new("dp-allow-empty", "允许留空", "在 RangePicker 范围选择中，可通过 allow_empty 单独控制起始或结束日期是否允许留空。", "RangePicker::new(\"rp\", None, None, v).placeholders(\"Start Date\", \"Till Now\").allow_empty([false, true])", d_allow_empty),
        crate::code_box::CodeBoxSpec::new("dp-select-in-range", "选择不超过一定的范围", "使用 disabled_date 结合参数中的 info.from 动态限定用户可选择的日期或月份跨度。", "RangePicker::new(\"rp\", None, None, v).disabled_date(|cur, info| ...)", d_select_in_range),
        crate::code_box::CodeBoxSpec::new("dp-presets", "预设范围", "可以预设常用的日期或日期范围以提高用户体验，支持函数式及时间范围预设。", "RangePicker::new(\"rp\", None, None, v).preset_items(presets).build(&theme, &mut layer)", d_presets),
        crate::code_box::CodeBoxSpec::new("dp-extra-footer", "额外的页脚", "在浮层中加入额外的页脚，以满足某些定制信息的需求。", "DatePicker::new(\"dp\", None, v).extra_footer_text(\"extra footer\").build(&theme, &mut layer)", d_extra_footer),
        crate::code_box::CodeBoxSpec::new("dp-size", "三种大小", "三种大小的输入框，若不设置，则为 Medium (32px)。", "DatePicker::new(\"dp\", None, v).size(ComponentSize::Large).build(&theme, &mut layer)", d_size),
        crate::code_box::CodeBoxSpec::new("dp-cell-render", "定制单元格", "使用 cell_render 可以自定义日期单元格的内容和样式（如为每月 1 日绘制主色圆环）。", "DatePicker::new(\"dp\", None, v).cell_render(|d, info, origin, t| ...)", d_cell_render),
        crate::code_box::CodeBoxSpec::new("dp-components", "定制面板", "支持通过 custom_panel 完全替换弹出面板内部控件与确认交互。", "DatePicker::new(\"dp\", val, v).custom_panel(|ctx, theme| ...).build(&theme, &mut layer)", d_components).ribbon("5.14.0"),
    ]
}
