//! Submodule for `ColorPicker` and `DatePicker` / `RangePicker` documentation pages.

use std::cell::RefCell;

use antd_rune::data_entry::color_picker::format_color_text;
use antd_rune::prelude::*;
use antd_rune::generate_palette;
use rune::{Color, El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

struct PickerDemoState {
    fmt_hex_color: Color,
    fmt_hex: ColorFormat,
    fmt_hsb_color: Color,
    fmt_hsb: ColorFormat,
    fmt_rgb_color: Color,
    fmt_rgb: ColorFormat,
    preset_color: Color,
    dp_preset_val: Option<CalendarDate>,
    dp_preset_view: CalendarDate,
    rp_preset_start: Option<CalendarDate>,
    rp_preset_end: Option<CalendarDate>,
    rp_preset_view: CalendarDate,
    dp_size_mode: ComponentSize,
}

impl Default for PickerDemoState {
    fn default() -> Self {
        let today = CalendarDate::new(2026, 12, 12);
        Self {
            fmt_hex_color: hex(0x1677FF),
            fmt_hex: ColorFormat::Hex,
            fmt_hsb_color: hex(0x1677FF),
            fmt_hsb: ColorFormat::Hsb,
            fmt_rgb_color: hex(0x1677FF),
            fmt_rgb: ColorFormat::Rgb,
            preset_color: hex(0x1677FF),
            dp_preset_val: Some(today),
            dp_preset_view: CalendarDate::new(2026, 12, 1),
            rp_preset_start: Some(today.add_days(-7)),
            rp_preset_end: Some(today),
            rp_preset_view: CalendarDate::new(2026, 12, 1),
            dp_size_mode: ComponentSize::Middle,
        }
    }
}

thread_local! {
    static PICKER_DEMO: RefCell<PickerDemoState> = RefCell::new(PickerDemoState::default());
}

fn sync_picked_color(st: &mut GalleryState, c: Color) {
    st.picked_color = c;
    let next_hex = if c.a <= 0.001 {
        String::new()
    } else {
        antd_rune::to_hex(c)
    };
    let typed_matches = antd_rune::parse_hex(st.color_hex_edit.text.trim())
        .map(antd_rune::to_hex)
        .as_deref()
        == Some(next_hex.as_str());
    if !typed_matches {
        st.color_hex_edit = rune::TextEdit::new(next_hex);
    }
}

pub(super) fn doc_color_picker(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let hex_badge = if s.picked_color.a <= 0.001 {
        "transparent".to_owned()
    } else if s.picked_color.a < 0.995 {
        format!("{} ({:.0}%)", antd_rune::to_hex(s.picked_color), s.picked_color.a * 100.0)
    } else {
        antd_rune::to_hex(s.picked_color)
    };
    let d_basic = row()
        .flex_wrap().gap(16.0).center_y()
        .child(
            ColorPicker::new("cp-doc-main", s.picked_color)
                .open(s.color_open)
                .show_text(true)
                .allow_clear(true)
                .hex_input(&s.color_hex_edit, |st: &mut GalleryState| &mut st.color_hex_edit)
                .on_toggle(|st: &mut GalleryState| st.color_open = !st.color_open)
                .on_close(|st: &mut GalleryState, _| st.color_open = false)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        )
        .child(
            Tag::new(hex_badge)
                .color(if s.picked_color.a <= 0.001 { TagColor::Default } else { TagColor::Custom(s.picked_color) })
                .build(theme),
        );

    let d_size = row()
        .flex_wrap().gap(12.0).center_y()
        .child(ColorPicker::new("cp-doc-sm", s.picked_color).size(ComponentSize::Small).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(theme, layer))
        .child(ColorPicker::new("cp-doc-md", s.picked_color).size(ComponentSize::Middle).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(theme, layer))
        .child(ColorPicker::new("cp-doc-lg", s.picked_color).size(ComponentSize::Large).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(theme, layer))
        .child(ColorPicker::new("cp-doc-dis", s.picked_color).show_text(true).disabled(true).build(theme, layer));

    let (c_hex, f_hex, c_hsb, f_hsb, c_rgb, f_rgb, c_pre) = PICKER_DEMO.with(|d| {
        let st = d.borrow();
        (st.fmt_hex_color, st.fmt_hex, st.fmt_hsb_color, st.fmt_hsb, st.fmt_rgb_color, st.fmt_rgb, st.preset_color)
    });
    let d_format = col()
        .gap(10.0)
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(
                    ColorPicker::new("cp-doc-fmt-hex", c_hex)
                        .format(f_hex)
                        .on_change(|_: &mut GalleryState, c, _| PICKER_DEMO.with(|d| d.borrow_mut().fmt_hex_color = c))
                        .on_format_change(|_: &mut GalleryState, f, _| PICKER_DEMO.with(|d| d.borrow_mut().fmt_hex = f))
                        .build(theme, layer),
                )
                .child(text(format!("{}: {}", f_hex.label(), format_color_text(c_hex, f_hex, true))).grow(1.0).min_w(0.0).wrap().font(theme.font_code()).color(theme.color_text_secondary)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(
                    ColorPicker::new("cp-doc-fmt-hsb", c_hsb)
                        .format(f_hsb)
                        .on_change(|_: &mut GalleryState, c, _| PICKER_DEMO.with(|d| d.borrow_mut().fmt_hsb_color = c))
                        .on_format_change(|_: &mut GalleryState, f, _| PICKER_DEMO.with(|d| d.borrow_mut().fmt_hsb = f))
                        .build(theme, layer),
                )
                .child(text(format!("{}: {}", f_hsb.label(), format_color_text(c_hsb, f_hsb, true))).grow(1.0).min_w(0.0).wrap().font(theme.font_code()).color(theme.color_text_secondary)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(
                    ColorPicker::new("cp-doc-fmt-rgb", c_rgb)
                        .format(f_rgb)
                        .on_change(|_: &mut GalleryState, c, _| PICKER_DEMO.with(|d| d.borrow_mut().fmt_rgb_color = c))
                        .on_format_change(|_: &mut GalleryState, f, _| PICKER_DEMO.with(|d| d.borrow_mut().fmt_rgb = f))
                        .build(theme, layer),
                )
                .child(text(format!("{}: {}", f_rgb.label(), format_color_text(c_rgb, f_rgb, true))).grow(1.0).min_w(0.0).wrap().font(theme.font_code()).color(theme.color_text_secondary)),
        );

    let preset_groups = vec![
        ("Primary".into(), generate_palette(theme.primary.base, theme.dark, None).to_vec()),
        ("Red".into(), generate_palette(PresetColor::Red.seed(), theme.dark, None).to_vec()),
        ("Green".into(), generate_palette(PresetColor::Green.seed(), theme.dark, None).to_vec()),
    ];
    let d_presets = col()
        .w_full().gap(10.0)
        .child(
            ColorPicker::new("cp-doc-presets", c_pre)
                .show_text(true)
                .presets(preset_groups)
                .on_change(|_: &mut GalleryState, c, _| PICKER_DEMO.with(|d| d.borrow_mut().preset_color = c))
                .build(theme, layer),
        )
        .child(
            text("点击色块展开 Primary / Red / Green 10 阶色板")
                .font(theme.font_base())
                .color(theme.color_text_secondary)
                .wrap(),
        );

    let d_alpha_clear = row()
        .flex_wrap().gap(16.0).center_y()
        .child(
            ColorPicker::new("cp-doc-no-alpha", s.picked_color)
                .show_text(true)
                .disabled_alpha(true)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        )
        .child(
            ColorPicker::new("cp-doc-clear", s.picked_color)
                .show_text(true)
                .allow_clear(true)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        )
        .child(
            ColorPicker::new("cp-doc-custom-txt", s.picked_color)
                .custom_text("Custom Text")
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(theme, layer),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("cp-basic", "基本使用（2D 调色板 · 色相 · 透明度 · HEX 输入）", "支持 2D 饱和度/明度画板 1:1 拖拽与 Esc 取消、平滑彩虹色相滑块、透明度滑块、HEX 输入及 16 色推荐预设。", "ColorPicker::new(\"cp\", s.picked_color).open(s.color_open).show_text(true).allow_clear(true).hex_input(&s.hex_edit, ...).on_change(...).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("cp-size", "触发器尺寸大小与禁用态", "支持 Small (24px) / Middle (32px) / Large (40px) 三档可交互触发器及禁用态。", "ColorPicker::new(\"cp\", color).size(ComponentSize::Large).build(&theme, &mut layer)", d_size),
            CodeBoxSpec::new("cp-format", "颜色编码 (HEX / HSB / RGB)", "通过 format 与 on_format_change 控制颜色编码格式，实时输出对应 HEX / HSB / RGB 字符串。", "ColorPicker::new(\"cp\", color).format(ColorFormat::Hsb).on_format_change(...).build(&theme, &mut layer)", d_format),
            CodeBoxSpec::new("cp-presets", "预设颜色分组", "通过 presets(...) 传入分组色板（如官方 Primary / Red / Green 10 阶算法色板）。", "ColorPicker::new(\"cp\", color).presets(vec![(\"Primary\".into(), palette)]).build(&theme, &mut layer)", d_presets),
            CodeBoxSpec::new("cp-alpha-clear", "禁用透明度、清除颜色与自定义文本", "disabled_alpha 隐藏透明度通道，allow_clear 提供清除按钮，custom_text 自定义触发器文案。", "ColorPicker::new(\"cp\", color).disabled_alpha(true).allow_clear(true).build(&theme, &mut layer)", d_alpha_clear),
        ],
        vec![
            ApiRow::new("open / on_toggle / on_close", "受控开关态（省略时自动走非受控弹窗）", "Option<bool> / Fn", "Uncontrolled"),
            ApiRow::new("format / default_format / on_format_change", "受控或默认颜色编码格式 (HEX/RGB/HSB)", "ColorFormat / Fn", "ColorFormat::Hex"),
            ApiRow::new("presets", "自定义分组预设色板", "Vec<(String, Vec<Color>)>", "16 Recommended"),
            ApiRow::new("show_text / custom_text", "触发器内显示色值或自定义文案", "bool / String", "false / None"),
            ApiRow::new("disabled_alpha / disabled_format / allow_clear", "禁用透明度 / 禁用格式切换 / 允许清除", "bool", "false"),
            ApiRow::new("hex_input", "绑定可编辑 HEX 文本框", "(&TextEdit, Fn)", "None"),
            ApiRow::new("size / disabled / placement", "触发器尺寸 / 禁用态 / 弹窗位置", "ComponentSize / bool / Side", "Middle / false / Bottom"),
            ApiRow::new("on_change / on_clear", "拖拽画板、色相、透明度、预设或清除回调", "Fn(&mut S, ..., &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("colorPickerWidth", "调色板主体内容宽度", "f32", "234.0"),
            TokenRow::new("colorPickerPaletteHeight", "2D 饱和度/明度画板高度", "f32", "160.0"),
            TokenRow::new("colorPickerSliderHeight", "色相与透明度滑块轨道高度", "f32", "8.0"),
            TokenRow::new("colorPickerHandlerSize", "2D 画板手柄尺寸", "f32", "16.0"),
            TokenRow::new("colorPickerPresetColorSize", "预设色块尺寸", "f32", "22.0"),
        ],
    )
}

pub(super) fn doc_date_picker(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let today = CalendarDate::new(2026, 12, 12);
    let (pre_d, pre_dv, pre_rs, pre_re, pre_rv, sz_mode) = PICKER_DEMO.with(|d| {
        let st = d.borrow();
        (st.dp_preset_val, st.dp_preset_view, st.rp_preset_start, st.rp_preset_end, st.rp_preset_view, st.dp_size_mode)
    });

    let d_basic = col()
        .w_full().max_w(240.0).gap(10.0)
        .child(
            DatePicker::new("dp-doc-single", s.date_val, s.date_view)
                .open(s.date_open)
                .allow_clear(true)
                .on_toggle(|st: &mut GalleryState| st.date_open = !st.date_open)
                .on_close(|st: &mut GalleryState, _| st.date_open = false)
                .on_change(|st: &mut GalleryState, d, _| st.date_val = d)
                .on_view_change(|st: &mut GalleryState, m, _| st.date_view = m)
                .build(theme, layer),
        )
        .child(
            Text::new(format!("已选日期: {}", s.date_val.map_or_else(|| "未选择".into(), |d| d.format_iso())))
                .secondary()
                .build(theme),
        );

    let d_range = col()
        .w_full().max_w(290.0).gap(10.0)
        .child(
            RangePicker::new("dp-doc-range", s.range_start, s.range_end, s.range_view)
                .open(s.range_open)
                .allow_clear(true)
                .on_toggle(|st: &mut GalleryState| st.range_open = !st.range_open)
                .on_close(|st: &mut GalleryState, _| st.range_open = false)
                .on_pick(|st: &mut GalleryState, d, _| {
                    if st.range_start.is_none() || st.range_end.is_some() {
                        st.range_start = Some(d);
                        st.range_end = None;
                    } else if let Some(a) = st.range_start && d < a {
                        st.range_start = Some(d);
                        st.range_end = Some(a);
                    } else {
                        st.range_end = Some(d);
                    }
                })
                .on_view_change(|st: &mut GalleryState, m, _| st.range_view = m)
                .on_clear(|st: &mut GalleryState, _| {
                    st.range_start = None;
                    st.range_end = None;
                })
                .build(theme, layer),
        )
        .child(
            RangePicker::new("dp-doc-range-dis", s.range_start, s.range_end, s.range_view)
                .disabled(true)
                .build(theme, layer),
        );

    let d_presets = col()
        .w_full().max_w(290.0).gap(10.0)
        .child(
            DatePicker::new("dp-doc-presets-single", pre_d, pre_dv)
                .allow_clear(true)
                .presets(vec![
                    ("Yesterday".into(), today.add_days(-1)),
                    ("Last Week".into(), today.add_days(-7)),
                    ("Last Month".into(), today.add_months(-1)),
                ])
                .on_change(|_: &mut GalleryState, d, _| PICKER_DEMO.with(|p| p.borrow_mut().dp_preset_val = d))
                .on_view_change(|_: &mut GalleryState, m, _| PICKER_DEMO.with(|p| p.borrow_mut().dp_preset_view = m))
                .build(theme, layer),
        )
        .child(
            RangePicker::new("dp-doc-presets-range", pre_rs, pre_re, pre_rv)
                .allow_clear(true)
                .presets(vec![
                    ("Last 7 Days".into(), today.add_days(-7), today),
                    ("Last 14 Days".into(), today.add_days(-14), today),
                    ("Last 30 Days".into(), today.add_days(-30), today),
                    ("Last 90 Days".into(), today.add_days(-90), today),
                ])
                .on_range_change(|_: &mut GalleryState, a, b, _| {
                    PICKER_DEMO.with(|p| {
                        let mut st = p.borrow_mut();
                        st.rp_preset_start = a;
                        st.rp_preset_end = b;
                    });
                })
                .on_view_change(|_: &mut GalleryState, m, _| PICKER_DEMO.with(|p| p.borrow_mut().rp_preset_view = m))
                .build(theme, layer),
        );

    let sz_key = match sz_mode {
        ComponentSize::Large => "Large",
        ComponentSize::Small => "Small",
        ComponentSize::Middle => "Middle",
    };
    let d_size = col()
        .w_full().max_w(290.0).gap(10.0)
        .child(
            RadioGroup::new(
                "dp-doc-size-sw",
                vec![ChoiceOption::new("Large", "Large"), ChoiceOption::new("Middle", "Middle"), ChoiceOption::new("Small", "Small")],
                sz_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|_: &mut GalleryState, v, _| {
                PICKER_DEMO.with(|p| {
                    p.borrow_mut().dp_size_mode = match v {
                        "Large" => ComponentSize::Large,
                        "Small" => ComponentSize::Small,
                        _ => ComponentSize::Middle,
                    };
                });
            })
            .build(theme),
        )
        .child(DatePicker::new("dp-doc-sz-single", Some(today), s.date_view).size(sz_mode).build(theme, layer))
        .child(RangePicker::new("dp-doc-sz-range", s.range_start, s.range_end, s.range_view).size(sz_mode).build(theme, layer));

    let d_variants = col()
        .w_full().max_w(290.0).gap(10.0)
        .child(DatePicker::new("dp-doc-v-out", None, s.date_view).placeholder("Outlined").variant(Variant::Outlined).build(theme, layer))
        .child(DatePicker::new("dp-doc-filled", None, s.date_view).placeholder("Filled").variant(Variant::Filled).build(theme, layer))
        .child(DatePicker::new("dp-doc-v-none", None, s.date_view).placeholder("Borderless").variant(Variant::Borderless).build(theme, layer))
        .child(DatePicker::new("dp-doc-v-under", None, s.date_view).placeholder("Underlined").variant(Variant::Underlined).build(theme, layer));

    let d_status = col()
        .w_full().max_w(290.0).gap(10.0)
        .child(DatePicker::new("dp-doc-err", s.date_val, s.date_view).status(ValidateStatus::Error).build(theme, layer))
        .child(DatePicker::new("dp-doc-warn", s.date_val, s.date_view).status(ValidateStatus::Warning).build(theme, layer))
        .child(
            DatePicker::new("dp-doc-bounds", Some(CalendarDate::new(2026, 12, 12)), CalendarDate::new(2026, 12, 1))
                .placeholder("限定 12/05 ~ 12/25")
                .min_date(CalendarDate::new(2026, 12, 5))
                .max_date(CalendarDate::new(2026, 12, 25))
                .need_confirm(true)
                .extra_footer(text("可选范围: 2026-12-05 ~ 2026-12-25").font(theme.font_sm()).color(theme.color_text_tertiary))
                .build(theme, layer),
        )
        .child(DatePicker::new("dp-doc-dis", s.date_val, s.date_view).disabled(true).build(theme, layer));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("dp-basic", "基本日期选择框 (DatePicker)", "点击展开标准 24×24 日期徽章与今日边框指示器，支持年份/月份翻页、Today 快捷项、清除与 Escape 关闭。", "DatePicker::new(\"date\", s.date_val, s.date_view).open(s.date_open).allow_clear(true).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("dp-range", "范围选择器 (RangePicker)", "双月并排选择起始与结束日期，自动排序起止日期并以连续淡蓝底带高亮区间。", "RangePicker::new(\"range\", s.start, s.end, s.view).open(s.range_open).on_pick(...).build(&theme, &mut layer)", d_range),
            CodeBoxSpec::new("dp-presets", "预设范围 (presets)", "在日历面板左侧展示常用快捷日期与区间预设，一键选择并跳转对应月份。", "RangePicker::new(\"rp\", a, b, view).presets(vec![(\"Last 7 Days\".into(), start, end)]).build(&theme, &mut layer)", d_presets),
            CodeBoxSpec::new("dp-size", "三种大小", "支持 Large (40px) / Middle (32px) / Small (24px) 三种尺寸规格。", "DatePicker::new(\"dp\", val, view).size(ComponentSize::Large).build(&theme, &mut layer)", d_size),
            CodeBoxSpec::new("dp-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "DatePicker::new(\"dp\", val, view).variant(Variant::Filled).build(&theme, &mut layer)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("dp-status", "自定义状态、限定范围与选择确认", "支持 Error / Warning 状态、min_date/max_date 不可选区间、need_confirm 确认按钮及 extra_footer 页脚。", "DatePicker::new(\"dp\", val, view).min_date(lo).max_date(hi).need_confirm(true).build(&theme, &mut layer)", d_status),
        ],
        vec![
            ApiRow::new("presets", "左侧快捷预设日期或区间列表", "Vec<(String, CalendarDate[, CalendarDate])>", "[]"),
            ApiRow::new("min_date / max_date", "限制可选日期范围，超界日期禁用", "Option<CalendarDate>", "None"),
            ApiRow::new("need_confirm / extra_footer", "是否需点击 OK 确认 / 额外页脚内容", "bool / Option<El>", "false / None"),
            ApiRow::new("allow_clear / size / variant", "一键清除 / 尺寸 / 四种形态", "bool / ComponentSize / Variant", "true / Middle / Outlined"),
            ApiRow::new("status / disabled / placement", "校验状态 / 禁用态 / 弹窗位置", "Option<ValidateStatus> / bool / Side", "None / false / Bottom"),
            ApiRow::new("on_change / on_range_change / on_view_change", "选择日期、范围及翻页回调", "Fn(&mut S, ..., &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("cellWidth / cellHeight", "日历格宽与选中徽章高", "f32", "36.0 / 24.0"),
            TokenRow::new("cellHoverBg", "日期格悬浮态背景色", "Color", "rgba(0,0,0,0.04)"),
            TokenRow::new("cellActiveWithRangeBg", "RangePicker 区间底带色", "Color", "#E6F4FF"),
            TokenRow::new("cellBgDisabled", "不可选日期单元格背景色", "Color", "rgba(0,0,0,0.04)"),
            TokenRow::new("presetsWidth", "左侧预设面板宽度", "f32", "120.0"),
        ],
    )
}
