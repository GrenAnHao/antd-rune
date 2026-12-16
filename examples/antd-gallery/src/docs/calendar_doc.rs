//! Dedicated 1:1 Official Ant Design v6.7.3 `Calendar 日历` documentation page.

use antd_rune::data_display::calendar::{Calendar, CalendarHeaderCtx, CalendarMode, iso_week_number};
use antd_rune::data_entry::choice::{ChoiceOption, RadioOptionType};
use antd_rune::data_entry::picker::CalendarDate;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct CalendarDocState {
    selected: CalendarDate,
    week_selected: CalendarDate,
    custom_selected: CalendarDate,
    custom_mode: CalendarMode,
}

impl Default for CalendarDocState {
    fn default() -> Self {
        Self {
            selected: CalendarDate::new(2017, 1, 25),
            week_selected: CalendarDate::new(2026, 12, 16),
            custom_selected: CalendarDate::new(2026, 12, 16),
            custom_mode: CalendarMode::Month,
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_calendar(meta, s, cx)
}

pub fn doc_calendar(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: CalendarDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = Calendar::new("cal-doc-basic", CalendarDate::new(2026, 12, 16))
        .today(CalendarDate::new(2026, 12, 16))
        .fullscreen(true)
        .build(cx);

    // 2. Card (`demo/card.tsx`)
    let d_card = el().w(300.0).child(
        Calendar::new("cal-doc-card", CalendarDate::new(2026, 12, 16))
            .today(CalendarDate::new(2026, 12, 16))
            .fullscreen(false)
            .build(cx),
    );

    // 3. Select (`demo/select.tsx`)
    let sel_iso = st.selected.format_iso();
    let d_select = col()
        .w_full()
        .gap(12.0)
        .child(
            el().w_full()
                .px(12.0)
                .py(8.0)
                .radius(theme.border_radius_lg)
                .fill(theme.info.bg)
                .border(1.0, theme.info.border)
                .child(text(format!("You selected date: {sel_iso}")).font(theme.font_base()).color(theme.color_text)),
        )
        .child(
            Calendar::new("cal-doc-select", st.selected)
                .today(CalendarDate::new(2026, 12, 16))
                .on_select(|gs: &mut GalleryState, d, _| {
                    mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| c.selected = d);
                })
                .on_month_step(|gs: &mut GalleryState, d, _| {
                    mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| c.selected = d);
                })
                .build(cx),
        );

    // 4. Week (`demo/week.tsx`)
    let _wk_num = iso_week_number(st.week_selected);
    let d_week = col()
        .w_full()
        .gap(16.0)
        .child(
            Calendar::new("cal-doc-week-full", st.week_selected)
                .today(CalendarDate::new(2026, 12, 16))
                .fullscreen(true)
                .show_week(true)
                .on_select(|gs: &mut GalleryState, d, _| {
                    mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| c.week_selected = d);
                })
                .on_month_step(|gs: &mut GalleryState, d, _| {
                    mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| c.week_selected = d);
                })
                .build(cx),
        )
        .child(
            Calendar::new("cal-doc-week", st.week_selected)
                .today(CalendarDate::new(2026, 12, 16))
                .fullscreen(false)
                .show_week(true)
                .on_select(|gs: &mut GalleryState, d, _| {
                    mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| c.week_selected = d);
                })
                .on_month_step(|gs: &mut GalleryState, d, _| {
                    mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| c.week_selected = d);
                })
                .build(cx),
        );

    // 5. Customize Header (`demo/customize-header.tsx`)
    let cur_cust = st.custom_selected;
    let cur_mode = st.custom_mode;
    let d_cust_header = el().w(300.0).child(
        Calendar::new("cal-doc-cust", cur_cust)
            .today(CalendarDate::new(2026, 12, 16))
            .fullscreen(false)
            .mode(cur_mode)
            .header_render(|hctx: &CalendarHeaderCtx, hcx: &UiCtx| {
                let d = hctx.value;
                let year_opts: Vec<SelectOption> = ((d.year - 10)..(d.year + 10))
                    .map(|y| SelectOption::new(y.to_string(), y.to_string()))
                    .collect();
                let month_opts: Vec<SelectOption> = (1..=12u8)
                    .map(|m| SelectOption::new(m.to_string(), hcx.locale().calendar.short_month(m)))
                    .collect();
                col()
                    .w_full()
                    .padding(8.0)
                    .gap(8.0)
                    .child(Title::new("Custom header", 4).build(hcx))
                    .child(
                        row()
                            .gap(8.0)
                            .center_y()
                            .child(
                                RadioGroup::new(
                                    "cal-ch-mode",
                                    vec![
                                        ChoiceOption::new("month", "Month"),
                                        ChoiceOption::new("year", "Year"),
                                    ],
                                    if hctx.mode == CalendarMode::Year { "year" } else { "month" },
                                )
                                .option_type(RadioOptionType::Button)
                                .size(ComponentSize::Small)
                                .on_change(|gs: &mut GalleryState, val, _| {
                                    mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| {
                                        c.custom_mode = if val == "year" {
                                            CalendarMode::Year
                                        } else {
                                            CalendarMode::Month
                                        };
                                    });
                                })
                                .build(hcx),
                            )
                            .child(
                                Select::new("cal-ch-year", year_opts)
                                    .value(Some(&d.year.to_string()))
                                    .size(ComponentSize::Small)
                                    .width(76.0)
                                    .on_choose(|gs: &mut GalleryState, val, _| {
                                        if let Ok(ny) = val.parse::<i32>() {
                                            mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| {
                                                let max_d = CalendarDate::days_in_month(ny, c.custom_selected.month);
                                                c.custom_selected = CalendarDate::new(ny, c.custom_selected.month, c.custom_selected.day.min(max_d));
                                            });
                                        }
                                    })
                                    .build(hcx),
                            )
                            .child(
                                Select::new("cal-ch-month", month_opts)
                                    .value(Some(&d.month.to_string()))
                                    .size(ComponentSize::Small)
                                    .width(68.0)
                                    .on_choose(|gs: &mut GalleryState, val, _| {
                                        if let Ok(nm) = val.parse::<u8>() {
                                            mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| {
                                                let max_d = CalendarDate::days_in_month(c.custom_selected.year, nm);
                                                c.custom_selected = CalendarDate::new(c.custom_selected.year, nm, c.custom_selected.day.min(max_d));
                                            });
                                        }
                                    })
                                    .build(hcx),
                            ),
                    )
            })
            .on_select(|gs: &mut GalleryState, d, _| {
                mutate_doc::<CalendarDocState>(gs, "calendar", "state", |c| c.custom_selected = d);
            })
            .build(cx),
    );

    let demos = vec![
        CodeBoxSpec::new("cal-basic", "基本 (basic)", "一个通用的全尺寸日历面板，支持年月切换与今日跳转。", "Calendar::new(\"cal-basic\", date).fullscreen(true).build(cx)", d_basic),
        CodeBoxSpec::new("cal-card", "卡片模式 (card)", "用于嵌套在空间有限的容器（如侧边栏或弹窗）中。", "Calendar::new(\"cal-card\", date).fullscreen(false).build(cx)", d_card),
        CodeBoxSpec::new("cal-select", "选择功能 (select)", "点击日期单元格触发 on_select 并更新上方选中提示条。", "Calendar::new(\"cal-select\", date).on_select(...).build(cx)", d_select),
        CodeBoxSpec::new("cal-week", "周模式列 (week)", "设置 show_week(true) 显示左侧 ISO 周次列并高亮当前选中周。", "Calendar::new(\"cal-week\", date).show_week(true).build(cx)", d_week),
        CodeBoxSpec::new("cal-customize-header", "自定义头部 (customize-header)", "通过 header_render 完全定制顶部年/月切换控件。", "Calendar::new(\"cal-ch\", date).header_render(|ctx, cx| ...).build(cx)", d_cust_header),
    ];

    let apis = vec![
        ApiRow::new("fullscreen", "是否全量展示（false 为卡片模式）", "bool", "true"),
        ApiRow::new("mode / on_mode_change", "月/年视图切换模式", "Option<CalendarMode>", "Month"),
        ApiRow::new("show_week", "显示 ISO-8601 周数列", "bool", "false"),
        ApiRow::new("header_render", "自定义日历头部渲染回调", "Fn(&CalendarHeaderCtx, &UiCtx) -> El", "None"),
        ApiRow::new("cell_render_ctx", "自定义日期单元格追加内容", "Fn(CalendarDate, &UiCtx) -> Option<El>", "None"),
        ApiRow::new("on_select / on_month_step", "日期点击与翻月事件回调", "Fn(&mut S, CalendarDate, &mut Tx)", "None"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<CalendarPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("color_bg_container", "日历主体背景色", "Color", "#FFFFFF"),
        TokenRow::new("primary.base", "选中日期胶囊及今日标识框色彩", "Color", "#1677FF"),
        TokenRow::new("border_radius_lg", "日历外框圆角", "f32", "8.0"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
