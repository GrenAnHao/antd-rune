//! Dedicated Ant Design v6 documentation page for `TimePicker` & `TimeRangePicker`
//! (covering all 14 official non-debug demos: basic, value, size, need-confirm, disabled,
//! hide-column, interval-options, addon, 12hours, change-on-scroll, range-picker,
//! variant, status, suffix).

use antd_rune::data_entry::time_picker::{TimePickerPart, TimeRangePicker};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TimeDemoState {
    need_confirm_val: Option<TimeValue>,
    addon_val: Option<TimeValue>,
    addon_open: bool,
    scroll_val: Option<TimeValue>,
    range_start: Option<TimeValue>,
    range_end: Option<TimeValue>,
    val_12h_a: Option<TimeValue>,
    val_12h_b: Option<TimeValue>,
    val_12h_c: Option<TimeValue>,
}

impl Default for TimeDemoState {
    fn default() -> Self {
        Self {
            need_confirm_val: None,
            addon_val: None,
            addon_open: false,
            scroll_val: None,
            range_start: Some(TimeValue::new(12, 8, 23)),
            range_end: Some(TimeValue::new(12, 8, 23)),
            val_12h_a: None,
            val_12h_b: None,
            val_12h_c: None,
        }
    }
}

fn el_w(w: f32, child: El) -> El {
    el().w(w).child(child)
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: TimeDemoState = read_doc(cx, "tp");
    let cur_str = s.time_val.map_or_else(|| "未选择".into(), |v| v.format_hms());

    // 1. basic.tsx + value.tsx
    let d_basic = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(el_w(
            180.0,
            TimePicker::new("tp-doc-main", s.time_val)
                .open(s.time_open)
                .on_toggle(|st: &mut GalleryState| st.time_open = !st.time_open)
                .on_close(|st: &mut GalleryState, _| st.time_open = false)
                .on_change(|st: &mut GalleryState, t, _| st.time_val = Some(t))
                .on_clear(|st: &mut GalleryState, _| st.time_val = None)
                .build(cx),
        ))
        .child(Tag::new(cur_str).preset(PresetColor::Blue).build(cx));

    // 2. size.tsx
    let t_def = Some(TimeValue::new(12, 8, 23));
    let d_size = row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(el_w(160.0, TimePicker::new("tp-doc-sz-lg", t_def).size(ComponentSize::Large).build(cx)))
        .child(el_w(150.0, TimePicker::new("tp-doc-sz-md", t_def).size(ComponentSize::Middle).build(cx)))
        .child(el_w(140.0, TimePicker::new("tp-doc-sz-sm", t_def).size(ComponentSize::Small).build(cx)));

    // 3. need-confirm.tsx
    let nc_txt = local.need_confirm_val.map_or_else(|| "未确认".into(), |t| t.format_hms());
    let d_need_confirm = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(el_w(
            172.0,
            TimePicker::new("tp-doc-need-conf", local.need_confirm_val)
                .need_confirm(true)
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.need_confirm_val = Some(v));
                })
                .on_clear(|st: &mut GalleryState, _| {
                    mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.need_confirm_val = None);
                })
                .build(cx),
        ))
        .child(text(format!("已确认: {nc_txt}")).font(theme.font_sm()).color(theme.color_text_secondary));

    // 4. disabled.tsx
    let d_disabled = el_w(160.0, TimePicker::new("tp-doc-disabled", t_def).disabled(true).build(cx));

    // 5. hide-column.tsx
    let d_hide_col = el_w(
        140.0,
        TimePicker::new("tp-doc-hide-col", Some(TimeValue::new(12, 8, 0)))
            .format("HH:mm")
            .build(cx),
    );

    // 6. interval-options.tsx
    let d_interval = el_w(
        172.0,
        TimePicker::new("tp-doc-interval", Some(TimeValue::new(10, 15, 20)))
            .hour_step(1)
            .minute_step(15)
            .second_step(10)
            .build(cx),
    );

    // 7. addon.tsx
    let d_addon = el_w(
        172.0,
        TimePicker::new("tp-doc-addon", local.addon_val)
            .open(local.addon_open)
            .need_confirm(false)
            .on_toggle(|st: &mut GalleryState| {
                mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.addon_open = !l.addon_open);
            })
            .on_close(|st: &mut GalleryState, _| {
                mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.addon_open = false);
            })
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.addon_val = Some(v));
            })
            .render_extra_footer(|ui_cx| {
                Button::new("OK")
                    .key("tp-doc-addon-ok")
                    .primary()
                    .size(ComponentSize::Small)
                    .on_press(|st: &mut GalleryState| {
                        mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.addon_open = false);
                    })
                    .build(ui_cx)
            })
            .build(cx),
    );

    // 8. 12hours.tsx
    let d_12h = row()
        .flex_wrap()
        .gap(10.0)
        .child(el_w(
            188.0,
            TimePicker::new("tp-doc-12h-def", local.val_12h_a)
                .use_12_hours(true)
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.val_12h_a = Some(v));
                })
                .build(cx),
        ))
        .child(el_w(
            188.0,
            TimePicker::new("tp-doc-12h-upper", local.val_12h_b)
                .use_12_hours(true)
                .format("h:mm:ss A")
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.val_12h_b = Some(v));
                })
                .build(cx),
        ))
        .child(el_w(
            156.0,
            TimePicker::new("tp-doc-12h-lower", local.val_12h_c)
                .use_12_hours(true)
                .format("h:mm a")
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.val_12h_c = Some(v));
                })
                .build(cx),
        ));

    // 9. change-on-scroll.tsx
    let cos_txt = local.scroll_val.map_or_else(|| "滚轮调节时间".into(), |v| v.format_hms());
    let d_scroll = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(el_w(
            172.0,
            TimePicker::new("tp-doc-cos", local.scroll_val)
                .change_on_scroll(true)
                .need_confirm(false)
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.scroll_val = Some(v));
                })
                .on_clear(|st: &mut GalleryState, _| {
                    mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| l.scroll_val = None);
                })
                .build(cx),
        ))
        .child(text(cos_txt).font(theme.font_sm()).color(theme.color_text_secondary));

    // 10. range-picker.tsx
    let d_range = TimeRangePicker::new("tp-doc-range", local.range_start, local.range_end)
        .format("HH:mm:ss")
        .on_change(|st: &mut GalleryState, a, b, _| {
            mutate_doc::<TimeDemoState>(st, "time-picker", "tp", |l| {
                l.range_start = a;
                l.range_end = b;
            });
        })
        .build(cx);

    // 11. variant.tsx
    let d_variants = row()
        .flex_wrap()
        .gap(10.0)
        .child(el_w(150.0, TimePicker::new("tp-doc-v-out", Some(TimeValue::new(8, 0, 0))).variant(Variant::Outlined).build(cx)))
        .child(el_w(150.0, TimePicker::new("tp-doc-v-fill", Some(TimeValue::new(9, 30, 0))).variant(Variant::Filled).build(cx)))
        .child(el_w(150.0, TimePicker::new("tp-doc-v-none", Some(TimeValue::new(12, 0, 0))).variant(Variant::Borderless).build(cx)))
        .child(el_w(150.0, TimePicker::new("tp-doc-v-under", Some(TimeValue::new(18, 15, 0))).variant(Variant::Underlined).build(cx)));

    // 12. status.tsx
    let d_status = row()
        .flex_wrap()
        .gap(10.0)
        .child(el_w(160.0, TimePicker::new("tp-doc-err", Some(TimeValue::new(14, 0, 0))).status(ValidateStatus::Error).build(cx)))
        .child(el_w(160.0, TimePicker::new("tp-doc-warn", Some(TimeValue::new(14, 0, 0))).status(ValidateStatus::Warning).build(cx)));

    // 13. suffix.tsx
    let d_suffix = col()
        .gap(12.0)
        .child(el_w(
            172.0,
            TimePicker::new("tp-doc-suf-icon", None)
                .suffix_icon(&icons::SMILE)
                .default_open_value(TimeValue::new(0, 0, 0))
                .build(cx),
        ))
        .child(el_w(
            172.0,
            TimePicker::new("tp-doc-pre-icon", None)
                .prefix_icon(&icons::SMILE)
                .build(cx),
        ))
        .child(
            TimeRangePicker::new("tp-doc-range-pre", None, None)
                .prefix_icon(&icons::SMILE)
                .map_part(TimePickerPart::Trigger, |el_node, _| el_node)
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tp-basic", "基本与受控组件", "点击弹出 56px 列宽 HH : mm : ss 滚动列面板，支持 Now / OK 确认及一键清除。", "TimePicker::new(\"tp\", s.time_val).open(s.time_open).on_change(...).build(cx)", d_basic),
            CodeBoxSpec::new("tp-size", "三种大小", "Large (40px) / Middle (32px) / Small (24px) 三档高度时间输入框。", "TimePicker::new(\"tp\", val).size(ComponentSize::Large).build(cx)", d_size),
            CodeBoxSpec::new("tp-need-confirm", "选择确认 (needConfirm)", "开启 need_confirm 后，点击列仅暂存预览，按 OK 确认或 Esc 取消丢弃。", "TimePicker::new(\"tp\", val).need_confirm(true).build(cx)", d_need_confirm),
            CodeBoxSpec::new("tp-disabled", "禁用状态", "禁用全部时间选择与弹出操作。", "TimePicker::new(\"tp\", val).disabled(true).build(cx)", d_disabled),
            CodeBoxSpec::new("tp-hide-column", "选择时分 (format)", "通过 format(\"HH:mm\") 自动隐藏秒列，只选择小时与分钟。", "TimePicker::new(\"tp\", val).format(\"HH:mm\").build(cx)", d_hide_col),
            CodeBoxSpec::new("tp-interval-options", "步长选项", "利用 hour_step / minute_step / second_step 自定义各列步进间隔。", "TimePicker::new(\"tp\", val).minute_step(15).second_step(10).build(cx)", d_interval),
            CodeBoxSpec::new("tp-addon", "附加内容 (renderExtraFooter)", "通过 render_extra_footer 在选择框底部渲染自定义扩展操作区。", "TimePicker::new(\"tp\", val).render_extra_footer(|cx| ...).build(cx)", d_addon),
            CodeBoxSpec::new("tp-12hours", "12 小时制", "支持 use_12_hours(true) 及 h:mm:ss A / h:mm a 大小写 AM/PM 格式。", "TimePicker::new(\"tp\", val).use_12_hours(true).format(\"h:mm:ss A\").build(cx)", d_12h),
            CodeBoxSpec::new("tp-change-on-scroll", "滚动即时变更 (changeOnScroll)", "开启 change_on_scroll(true) 后在弹出列内滚动鼠标滚轮直接切换选中时刻。", "TimePicker::new(\"tp\", val).change_on_scroll(true).need_confirm(false).build(cx)", d_scroll),
            CodeBoxSpec::new("tp-range-picker", "时间范围选择器 (TimeRangePicker)", "双端触发器配合平滑滑动指示条选择开始与结束时间，支持自动排序与 Esc 回滚。", "TimeRangePicker::new(\"trp\", start, end).format(\"HH:mm:ss\").build(cx)", d_range),
            CodeBoxSpec::new("tp-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "TimePicker::new(\"tp\", val).variant(Variant::Filled).build(cx)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("tp-size-status", "校验状态", "为 TimePicker 配置 Error / Warning 状态高亮。", "TimePicker::new(\"tp\", val).status(ValidateStatus::Error).build(cx)", d_status),
            CodeBoxSpec::new("tp-suffix", "自定义前后缀 (prefix / suffix)", "通过 prefix_icon / suffix_icon / prefix / suffix 自定义前后缀元素及 defaultOpenValue。", "TimePicker::new(\"tp\", None).suffix_icon(&icons::SMILE).build(cx)", d_suffix),
        ],
        vec![
            ApiRow::new("value / default_open_value", "当前时刻与无值弹出时的默认聚焦时间", "Option<TimeValue> / TimeValue", "None / 00:00:00"),
            ApiRow::new("format / show_seconds / use_12_hours", "时间格式串、是否显示秒列、是否 12 小时制", "Option<String> / bool", "HH:mm:ss"),
            ApiRow::new("hour_step / minute_step / second_step", "时 / 分 / 秒选项间隔步长", "u8", "1"),
            ApiRow::new("need_confirm / change_on_scroll", "需要点击 OK 确认 / 滚轮滚动列即选中", "bool", "true / false"),
            ApiRow::new("disabled_time / hide_disabled_options", "不可选时段过滤与隐藏禁用选项", "Fn() -> DisabledTime / bool", "false"),
            ApiRow::new("render_extra_footer / extra_footer", "在时间面板底部追加自定义控件", "Fn(&UiCtx) -> El", "None"),
            ApiRow::new("TimeRangePicker", "时间范围选择器（双输入 + 滑动指示条）", "TimeRangePicker", "-"),
            ApiRow::new("parts / map_part / map_root", "TimePickerPart 语义子节点定制钩子", "PartModifiers<TimePickerPart>", "-"),
        ],
        vec![
            TokenRow::new("timeColumnWidth", "单列数字选择宽度", "f32", "56.0"),
            TokenRow::new("timeCellHeight", "时间单元格高度", "f32", "22.0 / 28.0"),
            TokenRow::new("controlItemBgActive", "选中时间单元格背景色", "Color", "#E6F4FF"),
        ],
    )
}
