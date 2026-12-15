//! Dedicated Ant Design v6 documentation page for `DatePicker` (all 25 official visible demos).

#[path = "date_picker_doc_extra.rs"]
mod date_picker_doc_extra;
#[path = "date_picker_doc_more.rs"]
mod date_picker_doc_more;

use std::cell::RefCell;

use antd_rune::prelude::*;
use rune::{El, col, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub(super) struct DatePickerDemoState {
    pub switch_mode: String,
    pub switch_open: bool,
    pub size_mode: ComponentSize,
    pub placement: Placement,
    pub comp_slider_day: f32,
    pub comp_open: bool,
    pub comp_val: Option<CalendarDate>,
    pub ext_dd_open: bool,
    pub ext_panel_open: bool,
    pub ext_date: CalendarDate,
    pub ext_rdd_open: bool,
    pub ext_rpanel_open: bool,
    pub ext_rstart: Option<CalendarDate>,
    pub ext_rend: Option<CalendarDate>,
    pub ext_rview: CalendarDate,
    pub ext_rsel_start: Option<CalendarDate>,
    pub ext_rsel_end: Option<CalendarDate>,
}

impl Default for DatePickerDemoState {
    fn default() -> Self {
        let today = CalendarDate::new(2026, 12, 12);
        Self {
            switch_mode: "time".into(),
            switch_open: false,
            size_mode: ComponentSize::Middle,
            placement: Placement::TopLeft,
            comp_slider_day: 0.0,
            comp_open: false,
            comp_val: None,
            ext_dd_open: false,
            ext_panel_open: false,
            ext_date: today,
            ext_rdd_open: false,
            ext_rpanel_open: false,
            ext_rstart: Some(today),
            ext_rend: Some(today.add_days(1)),
            ext_rview: CalendarDate::new(2026, 12, 1),
            ext_rsel_start: Some(today),
            ext_rsel_end: Some(today.add_days(1)),
        }
    }
}

thread_local! {
    pub(super) static DP_DEMO: RefCell<DatePickerDemoState> = RefCell::new(DatePickerDemoState::default());
}

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let today = CalendarDate::new(2026, 12, 12);
    let view = s.date_view;
    let (sw_mode, sw_open) = DP_DEMO.with(|d| {
        let st = d.borrow();
        (st.switch_mode.clone(), st.switch_open)
    });

    // 1. basic.tsx
    let d_basic = col()
        .w_full()
        .gap(8.0)
        .child(
            DatePicker::new("dp-basic-date", s.date_val, view)
                .open(s.date_open)
                .on_toggle(|st: &mut GalleryState| st.date_open = !st.date_open)
                .on_close(|st: &mut GalleryState, _| st.date_open = false)
                .on_change(|st: &mut GalleryState, d, _| st.date_val = d)
                .on_view_change(|st: &mut GalleryState, m, _| st.date_view = m)
                .build(theme, layer),
        )
        .child(DatePicker::new("dp-basic-week", None, view).picker(PickerMode::Week).build(theme, layer))
        .child(DatePicker::new("dp-basic-month", None, view).picker(PickerMode::Month).build(theme, layer))
        .child(DatePicker::new("dp-basic-quarter", None, view).picker(PickerMode::Quarter).build(theme, layer))
        .child(DatePicker::new("dp-basic-year", None, view).picker(PickerMode::Year).build(theme, layer));

    // 2. range-picker.tsx
    let d_range_picker = col()
        .w_full()
        .gap(12.0)
        .child(RangePicker::new("dp-rp-date", None, None, view).build(theme, layer))
        .child(RangePicker::new("dp-rp-time", None, None, view).show_time(true).build(theme, layer))
        .child(RangePicker::new("dp-rp-week", None, None, view).picker(PickerMode::Week).build(theme, layer))
        .child(RangePicker::new("dp-rp-month", None, None, view).picker(PickerMode::Month).build(theme, layer))
        .child(RangePicker::new("dp-rp-quarter", None, None, view).picker(PickerMode::Quarter).build(theme, layer))
        .child(
            RangePicker::new("dp-rp-year", None, None, view)
                .picker(PickerMode::Year)
                .ids("startInput", "endInput")
                .build(theme, layer),
        );

    // 3. multiple.tsx
    let mul_defaults = vec![
        CalendarDate::new(2000, 1, 1),
        CalendarDate::new(2000, 1, 3),
        CalendarDate::new(2000, 1, 5),
    ];
    let mul_view = CalendarDate::new(2000, 1, 1);
    let d_multiple = col()
        .w_full()
        .gap(8.0)
        .child(
            DatePicker::new("dp-mul-sm", None, mul_view)
                .multiple(true)
                .values(mul_defaults.clone())
                .max_tag_count_responsive(true)
                .size(ComponentSize::Small)
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-mul-md", None, mul_view)
                .multiple(true)
                .values(mul_defaults.clone())
                .max_tag_count_responsive(true)
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-mul-lg", None, mul_view)
                .multiple(true)
                .values(mul_defaults)
                .max_tag_count_responsive(true)
                .size(ComponentSize::Large)
                .build(theme, layer),
        );

    // 4. needConfirm.tsx
    let d_need_confirm = DatePicker::new("dp-nc", None, view)
        .need_confirm(true)
        .build(theme, layer);

    // 5. switchable.tsx
    let sw_opts = vec![
        SelectOption::new("time", "Time"),
        SelectOption::new("date", "Date"),
        SelectOption::new("week", "Week"),
        SelectOption::new("month", "Month"),
        SelectOption::new("quarter", "Quarter"),
        SelectOption::new("year", "Year"),
    ];
    let sw_picker = match sw_mode.as_str() {
        "time" => TimePicker::new("dp-sw-time", None).build(theme, layer),
        "week" => DatePicker::new("dp-sw-week", None, view).picker(PickerMode::Week).build(theme, layer),
        "month" => DatePicker::new("dp-sw-month", None, view).picker(PickerMode::Month).build(theme, layer),
        "quarter" => DatePicker::new("dp-sw-quarter", None, view).picker(PickerMode::Quarter).build(theme, layer),
        "year" => DatePicker::new("dp-sw-year", None, view).picker(PickerMode::Year).build(theme, layer),
        _ => DatePicker::new("dp-sw-date", None, view).build(theme, layer),
    };
    let d_switchable = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Select::new("dp-sw-select", sw_opts)
                .value(Some(&sw_mode))
                .open(sw_open)
                .on_toggle(|_: &mut GalleryState| DP_DEMO.with(|d| { let mut st = d.borrow_mut(); st.switch_open = !st.switch_open; }))
                .on_close(|_: &mut GalleryState, _| DP_DEMO.with(|d| d.borrow_mut().switch_open = false))
                .on_choose(|_: &mut GalleryState, v, _| DP_DEMO.with(|d| d.borrow_mut().switch_mode = v.to_owned()))
                .build(theme, layer),
        )
        .child(sw_picker);

    // 6. format.tsx
    let d2015 = CalendarDate::new(2015, 1, 1);
    let d_format = col()
        .w_full()
        .gap(12.0)
        .child(
            DatePicker::new("dp-fmt-1", Some(d2015), d2015)
                .format("YYYY/MM/DD")
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-fmt-2", Some(d2015), d2015)
                .format_list(vec!["DD/MM/YYYY".into(), "DD/MM/YY".into(), "DD-MM-YYYY".into(), "DD-MM-YY".into()])
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-fmt-3", Some(d2015), d2015)
                .picker(PickerMode::Month)
                .format("YYYY/MM")
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-fmt-4", Some(today), view)
                .picker(PickerMode::Week)
                .format_fn(|d, _| {
                    let s = d.start_of_week().format_pattern("MM/DD", None, false);
                    let e = d.end_of_week().format_pattern("MM/DD", None, false);
                    format!("{s} ~ {e}")
                })
                .build(theme, layer),
        )
        .child(
            RangePicker::new("dp-fmt-5", Some(d2015), Some(d2015), d2015)
                .format("YYYY/MM/DD")
                .build(theme, layer),
        )
        .child(
            DatePicker::new("dp-fmt-6", Some(d2015), d2015)
                .format_fn(|d, _| format!("custom format: {}", d.format_pattern("YYYY/MM/DD", None, false)))
                .build(theme, layer),
        );

    // 7. time.tsx
    let d_time = col()
        .w_full()
        .gap(12.0)
        .child(DatePicker::new("dp-time-single", None, view).show_time(true).build(theme, layer))
        .child(
            RangePicker::new("dp-time-range", None, None, view)
                .show_time_config(ShowTimeConfig::hm())
                .format("YYYY-MM-DD HH:mm")
                .build(theme, layer),
        );

    // 8. mask.tsx
    let d_mask = col()
        .w_full()
        .gap(8.0)
        .child(DatePicker::new("dp-mask-date", None, view).format_mask("YYYY-MM-DD").build(theme, layer))
        .child(
            DatePicker::new("dp-mask-dt", None, view)
                .format_mask("YYYY-MM-DD HH:mm:ss")
                .build(theme, layer),
        );

    // 9. date-range.tsx
    let d_date_range = DatePicker::new(
        "dp-dr-limit",
        Some(CalendarDate::new(2019, 9, 3)),
        CalendarDate::new(2019, 9, 1),
    )
    .min_date(CalendarDate::new(2019, 8, 1))
    .max_date(CalendarDate::new(2020, 10, 31))
    .build(theme, layer);

    let mut demos = vec![
        CodeBoxSpec::new("dp-basic", "基本", "最简单的用法，在浮层中可以选择或者输入日期（支持 Date / Week / Month / Quarter / Year）。", "DatePicker::new(\"dp\", val, view).picker(PickerMode::Week).build(&theme, &mut layer)", d_basic),
        CodeBoxSpec::new("dp-range-picker", "范围选择器", "通过 RangePicker 设置范围选择器，支持日期、日期时间、周、月、季度及年份范围选择。", "RangePicker::new(\"rp\", start, end, view).picker(PickerMode::Month).build(&theme, &mut layer)", d_range_picker),
        CodeBoxSpec::new("dp-multiple", "多选", "多选模式，通过 multiple(true) 启用并配合 max_tag_count_responsive 自适应折叠。", "DatePicker::new(\"dp\", None, view).multiple(true).values(list).max_tag_count_responsive(true).build(&theme, &mut layer)", d_multiple).ribbon("5.14.0"),
        CodeBoxSpec::new("dp-need-confirm", "选择确认", "通过 need_confirm(true) 要求用户点击 OK 按钮后才确认所选值。", "DatePicker::new(\"dp\", val, view).need_confirm(true).build(&theme, &mut layer)", d_need_confirm).ribbon("5.14.0"),
        CodeBoxSpec::new("dp-switchable", "切换不同的选择器", "提供选择器，自由切换不同类型的日期选择器（Time / Date / Week / Month / Quarter / Year）。", "Select::new(\"type\", opts).on_change(...) + DatePicker::new(...).picker(mode)", d_switchable),
        CodeBoxSpec::new("dp-format", "日期格式", "使用 format 属性自定义日期显示格式，或传入 format_fn 返回自定义文案。", "DatePicker::new(\"dp\", Some(d), d).format(\"YYYY/MM/DD\").build(&theme, &mut layer)", d_format),
        CodeBoxSpec::new("dp-time", "日期时间选择", "增加选择时间功能，当 show_time 启用时，RangePicker / DatePicker 需要点击 OK 确认。", "DatePicker::new(\"dp\", val, view).show_time(true).build(&theme, &mut layer)", d_time),
        CodeBoxSpec::new("dp-mask", "格式对齐", "通过 format_mask 配置掩码输入格式，支持键盘输入日期与日历面板双向联动。", "DatePicker::new(\"dp\", None, view).format_mask(\"YYYY-MM-DD\").build(&theme, &mut layer)", d_mask).ribbon("5.14.0"),
        CodeBoxSpec::new("dp-date-range", "日期限定范围", "使用 min_date 和 max_date 限定可选择的起止边界日期。", "DatePicker::new(\"dp\", Some(d), v).min_date(lo).max_date(hi).build(&theme, &mut layer)", d_date_range).ribbon("5.14.0"),
    ];
    demos.extend(date_picker_doc_more::demos_part_b(theme, layer));
    demos.extend(date_picker_doc_extra::demos_part_c(theme, layer));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        demos,
        vec![
            ApiRow::new("picker", "设置选择器类型 (Date / Week / Month / Quarter / Year)", "PickerMode", "Date"),
            ApiRow::new("multiple / max_tag_count_responsive", "开启多选 Tag 模式 / 响应式折叠溢出 Tag", "bool / bool", "false / false"),
            ApiRow::new("show_time / need_confirm / show_now", "增加时间选择 / 是否需点击 OK 确认 / 展示 Now 链接", "bool / ShowTimeConfig / Option<bool>", "false / None / true"),
            ApiRow::new("format / format_mask / buddhist_era", "自定义展示格式、掩码输入或佛历 (+543 年)", "String / Fn / bool", "YYYY-MM-DD / false"),
            ApiRow::new("min_date / max_date / disabled_date / disabled_time", "限制可选边界、禁用特定日期 (含 info.from) 与禁用时刻", "Option<CalendarDate> / Fn", "None"),
            ApiRow::new("cell_render / custom_panel / extra_footer", "定制日期单元格内容、整套自定义面板或额外页脚", "Fn / El", "None"),
            ApiRow::new("presets / preset_items / DatePanel", "左侧快捷预设栏 / 可独立嵌入的日历面板组件", "Vec<DatePreset> / Vec<RangePreset>", "[]"),
            ApiRow::new("RangePicker::disabled_pair / allow_empty / separator", "双侧独立禁用 / 允许单端留空 / 分隔符 (默认 SwapRightOutlined)", "[bool; 2] / El", "[false, false]"),
            ApiRow::new("variant / size / status / placement", "形态变体 / 三档尺寸 / 校验状态 / 四角弹出位置", "Variant / ComponentSize / ValidateStatus / Placement", "Outlined / Middle / BottomLeft"),
            ApiRow::new("prefix / suffix / styles / styles_fn", "自定义前后缀与对象/函数形式的语义结构样式", "El / PickerStyles / Fn", "None"),
        ],
        vec![
            TokenRow::new("cellWidth / cellHeight", "日期单元格宽与选中徽章高度", "f32", "36.0 / 24.0"),
            TokenRow::new("cellHoverBg / cellActiveWithRangeBg", "悬浮单元格背景 / 区间选中底带色", "Color", "rgba(0,0,0,0.04) / #E6F4FF"),
            TokenRow::new("cellBgDisabled / withoutTimeCellHeight", "禁用日背景 / 月年面板行高", "Color / f32", "rgba(0,0,0,0.04) / 66.0"),
            TokenRow::new("timeColumnWidth / timeColumnHeight / timeCellHeight", "时间选择列宽、高与行高", "f32", "56.0 / 224.0 / 28.0"),
            TokenRow::new("presetsWidth / presetsMaxWidth", "预设边栏最小与最大宽度", "f32", "120.0 / 200.0"),
        ],
    )
}
