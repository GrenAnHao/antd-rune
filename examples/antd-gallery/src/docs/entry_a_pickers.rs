//! Submodule for `ColorPicker` documentation page.

use antd_rune::data_entry::color_picker::format_color_text;
use antd_rune::prelude::*;
use antd_rune::generate_palette;
use rune::{Color, El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct PickerDemoState {
    fmt_hex_color: Color,
    fmt_hex: ColorFormat,
    fmt_hsb_color: Color,
    fmt_hsb: ColorFormat,
    fmt_rgb_color: Color,
    fmt_rgb: ColorFormat,
    preset_color: Color,
}

impl Default for PickerDemoState {
    fn default() -> Self {
        Self {
            fmt_hex_color: hex(0x1677FF),
            fmt_hex: ColorFormat::Hex,
            fmt_hsb_color: hex(0x1677FF),
            fmt_hsb: ColorFormat::Hsb,
            fmt_rgb_color: hex(0x1677FF),
            fmt_rgb: ColorFormat::Rgb,
            preset_color: hex(0x1677FF),
        }
    }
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
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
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
                .build(cx),
        )
        .child(
            Tag::new(hex_badge)
                .color(if s.picked_color.a <= 0.001 { TagColor::Default } else { TagColor::Custom(s.picked_color) })
                .build(cx),
        );

    let d_size = row()
        .flex_wrap().gap(12.0).center_y()
        .child(ColorPicker::new("cp-doc-sm", s.picked_color).size(ComponentSize::Small).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx))
        .child(ColorPicker::new("cp-doc-md", s.picked_color).size(ComponentSize::Middle).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx))
        .child(ColorPicker::new("cp-doc-lg", s.picked_color).size(ComponentSize::Large).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx))
        .child(ColorPicker::new("cp-doc-dis", s.picked_color).show_text(true).disabled(true).build(cx));

    let local: PickerDemoState = read_doc(cx, "state");
    let (c_hex, f_hex, c_hsb, f_hsb, c_rgb, f_rgb, c_pre) = (
        local.fmt_hex_color,
        local.fmt_hex,
        local.fmt_hsb_color,
        local.fmt_hsb,
        local.fmt_rgb_color,
        local.fmt_rgb,
        local.preset_color,
    );
    let d_format = col()
        .gap(10.0)
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(
                    ColorPicker::new("cp-doc-fmt-hex", c_hex)
                        .format(f_hex)
                        .on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "state", |l| l.fmt_hex_color = c))
                        .on_format_change(|st: &mut GalleryState, f, _| mutate_doc::<PickerDemoState>(st, "color-picker", "state", |l| l.fmt_hex = f))
                        .build(cx),
                )
                .child(text(format!("{}: {}", f_hex.label(), format_color_text(c_hex, f_hex, true))).grow(1.0).min_w(0.0).wrap().font(theme.font_code()).color(theme.color_text_secondary)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(
                    ColorPicker::new("cp-doc-fmt-hsb", c_hsb)
                        .format(f_hsb)
                        .on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "state", |l| l.fmt_hsb_color = c))
                        .on_format_change(|st: &mut GalleryState, f, _| mutate_doc::<PickerDemoState>(st, "color-picker", "state", |l| l.fmt_hsb = f))
                        .build(cx),
                )
                .child(text(format!("{}: {}", f_hsb.label(), format_color_text(c_hsb, f_hsb, true))).grow(1.0).min_w(0.0).wrap().font(theme.font_code()).color(theme.color_text_secondary)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(
                    ColorPicker::new("cp-doc-fmt-rgb", c_rgb)
                        .format(f_rgb)
                        .on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "state", |l| l.fmt_rgb_color = c))
                        .on_format_change(|st: &mut GalleryState, f, _| mutate_doc::<PickerDemoState>(st, "color-picker", "state", |l| l.fmt_rgb = f))
                        .build(cx),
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
                .on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "state", |l| l.preset_color = c))
                .build(cx),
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
                .build(cx),
        )
        .child(
            ColorPicker::new("cp-doc-clear", s.picked_color)
                .show_text(true)
                .allow_clear(true)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(cx),
        )
        .child(
            ColorPicker::new("cp-doc-custom-txt", s.picked_color)
                .custom_text("Custom Text")
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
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
