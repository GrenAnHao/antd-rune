//! Dedicated Ant Design v6 documentation page for `ColorPicker` (covering all official
//! non-debug demos: base, size, controlled, line-gradient, text-render, disabled,
//! disabled-alpha, allowClear, trigger, trigger-event, format, presets, panel-render,
//! plus PureRenderColorPicker inline panel).

use antd_rune::data_entry::color_picker::{
    ColorPanelComponents, ColorPickerMode, ColorPickerPart, ColorPickerTrigger, ColorPresetGroup,
    ColorPresetItem, GradientStop, format_color_text, format_gradient_css,
};
use antd_rune::generate_palette;
use antd_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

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
    ctrl_live: Color,
    ctrl_complete: Color,
    grad_both: Vec<GradientStop>,
    grad_only: Vec<GradientStop>,
    trigger_btn_color: Color,
    pure_color: Color,
}

impl Default for PickerDemoState {
    fn default() -> Self {
        let g = vec![
            GradientStop::new(hex(0x108EE9), 0.0),
            GradientStop::new(hex(0x87D068), 100.0),
        ];
        Self {
            fmt_hex_color: hex(0x1677FF),
            fmt_hex: ColorFormat::Hex,
            fmt_hsb_color: hex(0x1677FF),
            fmt_hsb: ColorFormat::Hsb,
            fmt_rgb_color: hex(0x1677FF),
            fmt_rgb: ColorFormat::Rgb,
            preset_color: hex(0x1677FF),
            ctrl_live: hex(0x1677FF),
            ctrl_complete: hex(0x1677FF),
            grad_both: g.clone(),
            grad_only: g,
            trigger_btn_color: hex(0x1677FF),
            pure_color: hex(0x1677FF),
        }
    }
}

fn sync_picked_color(st: &mut GalleryState, c: Color) {
    st.picked_color = c;
    let next_hex = if c.a <= 0.001 { String::new() } else { antd_rune::to_hex(c) };
    let typed_matches = antd_rune::parse_hex(st.color_hex_edit.text.trim())
        .map(antd_rune::to_hex)
        .as_deref()
        == Some(next_hex.as_str());
    if !typed_matches {
        st.color_hex_edit = rune::TextEdit::new(next_hex);
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: PickerDemoState = read_doc(cx, "cp");
    let (c_hex, f_hex, c_hsb, f_hsb, c_rgb, f_rgb, c_pre) = (
        local.fmt_hex_color, local.fmt_hex, local.fmt_hsb_color, local.fmt_hsb,
        local.fmt_rgb_color, local.fmt_rgb, local.preset_color,
    );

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
                .open(s.color_open).show_text(true).allow_clear(true)
                .hex_input(&s.color_hex_edit, |st: &mut GalleryState| &mut st.color_hex_edit)
                .on_toggle(|st: &mut GalleryState| st.color_open = !st.color_open)
                .on_close(|st: &mut GalleryState, _| st.color_open = false)
                .on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c))
                .build(cx),
        )
        .child(Tag::new(hex_badge).color(if s.picked_color.a <= 0.001 { TagColor::Default } else { TagColor::Custom(s.picked_color) }).build(cx));

    let d_size = row()
        .flex_wrap().gap(12.0).center_y()
        .child(ColorPicker::new("cp-doc-sm", s.picked_color).size(ComponentSize::Small).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx))
        .child(ColorPicker::new("cp-doc-md", s.picked_color).size(ComponentSize::Middle).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx))
        .child(ColorPicker::new("cp-doc-lg", s.picked_color).size(ComponentSize::Large).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx))
        .child(ColorPicker::new("cp-doc-dis", s.picked_color).show_text(true).disabled(true).build(cx));

    let d_controlled = row()
        .flex_wrap().gap(16.0).center_y()
        .child(
            row().gap(8.0).center_y()
                .child(ColorPicker::new("cp-doc-ctrl-live", local.ctrl_live).on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.ctrl_live = c)).build(cx))
                .child(text(format!("onChange: {}", antd_rune::to_hex(local.ctrl_live))).font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            row().gap(8.0).center_y()
                .child(ColorPicker::new("cp-doc-ctrl-done", local.ctrl_complete).on_change_complete(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.ctrl_complete = c)).build(cx))
                .child(text(format!("onChangeComplete: {}", antd_rune::to_hex(local.ctrl_complete))).font(theme.font_sm()).color(theme.color_text_secondary)),
        );

    let d_gradient = col()
        .gap(12.0)
        .child(
            ColorPicker::new_gradient("cp-doc-grad-both", local.grad_both.clone())
                .mode(ColorPickerMode::Both)
                .allow_clear(true)
                .show_text(true)
                .on_gradient_change(|st: &mut GalleryState, g, _| {
                    mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.grad_both = g);
                })
                .build(cx),
        )
        .child(
            ColorPicker::new_gradient("cp-doc-grad-only", local.grad_only.clone())
                .mode(ColorPickerMode::Gradient)
                .allow_clear(true)
                .show_text(true)
                .on_gradient_change_complete(|st: &mut GalleryState, g, _| {
                    mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.grad_only = g);
                })
                .build(cx),
        )
        .child(text(format_gradient_css(&local.grad_both)).font(theme.font_code()).color(theme.color_text_secondary).wrap());

    let d_trigger_hover = ColorPicker::new("cp-doc-hover", hex(0x1677FF))
        .trigger(ColorPickerTrigger::Hover)
        .build(cx);

    let d_trigger_custom = ColorPicker::new("cp-doc-custom-trig", local.trigger_btn_color)
        .on_change(|st: &mut GalleryState, c, _| {
            mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.trigger_btn_color = c);
        })
        .trigger_render(|c, _, ui_cx| {
            Button::new("open")
                .key("cp-doc-custom-btn")
                .primary()
                .map_root(move |btn_el, _| btn_el.fill(c))
                .build(ui_cx)
        })
        .build(cx);

    let d_format = col()
        .w_full().gap(10.0)
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(ColorPicker::new("cp-doc-fmt-hex", c_hex).format(f_hex).on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.fmt_hex_color = c)).on_format_change(|st: &mut GalleryState, f, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.fmt_hex = f)).build(cx))
                .child(text(format!("{}: {}", f_hex.label(), format_color_text(c_hex, f_hex, true))).grow(1.0).min_w(0.0).wrap().font(theme.font_code()).color(theme.color_text_secondary)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(ColorPicker::new("cp-doc-fmt-hsb", c_hsb).format(f_hsb).on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.fmt_hsb_color = c)).on_format_change(|st: &mut GalleryState, f, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.fmt_hsb = f)).build(cx))
                .child(text(format!("{}: {}", f_hsb.label(), format_color_text(c_hsb, f_hsb, true))).grow(1.0).min_w(0.0).wrap().font(theme.font_code()).color(theme.color_text_secondary)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(ColorPicker::new("cp-doc-fmt-rgb", c_rgb).format(f_rgb).on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.fmt_rgb_color = c)).on_format_change(|st: &mut GalleryState, f, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.fmt_rgb = f)).build(cx))
                .child(text(format!("{}: {}", f_rgb.label(), format_color_text(c_rgb, f_rgb, true))).grow(1.0).min_w(0.0).wrap().font(theme.font_code()).color(theme.color_text_secondary)),
        );

    let preset_groups = vec![
        ColorPresetGroup::new("Primary", generate_palette(theme.primary.base, theme.dark, None).into_iter().map(ColorPresetItem::Solid).collect()),
        ColorPresetGroup::new("Red", generate_palette(PresetColor::Red.seed(), theme.dark, None).into_iter().map(ColorPresetItem::Solid).collect()),
        ColorPresetGroup::new("Liner", vec![
            ColorPresetItem::Gradient(vec![GradientStop::new(hex(0x2ABCBF), 0.0), GradientStop::new(hex(0x3836DD), 100.0)]),
            ColorPresetItem::Gradient(vec![GradientStop::new(hex(0xFF6F04), 0.0), GradientStop::new(hex(0xF330AB), 100.0)]),
        ]),
    ];
    let d_presets = ColorPicker::new("cp-doc-presets", c_pre)
        .show_text(true)
        .mode(ColorPickerMode::Both)
        .preset_groups(preset_groups.clone())
        .on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.preset_color = c))
        .build(cx);

    let d_alpha_clear = row()
        .flex_wrap().gap(16.0).center_y()
        .child(ColorPicker::new("cp-doc-no-alpha", s.picked_color).show_text(true).disabled_alpha(true).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx))
        .child(ColorPicker::new("cp-doc-clear", s.picked_color).show_text(true).allow_clear(true).on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx))
        .child(ColorPicker::new("cp-doc-custom-txt", s.picked_color).custom_text("Custom Text").on_change(|st: &mut GalleryState, c, _| sync_picked_color(st, c)).build(cx));

    let d_panel_render = row()
        .flex_wrap().gap(20.0).center_y()
        .child(
            row().gap(8.0).center_y()
                .child(text("Add title:").font(theme.font_base()).color(theme.color_text_secondary))
                .child(
                    ColorPicker::new("cp-doc-pr-title", hex(0x1677FF))
                        .panel_render(|panel, _, ui_cx| {
                            let t = ui_cx.theme();
                            col().gap(8.0)
                                .child(text("Color Picker").font(t.font_sm()).color(t.color_text))
                                .child(panel)
                        })
                        .build(cx),
                ),
        )
        .child(
            row().gap(8.0).center_y()
                .child(text("Horizontal layout:").font(theme.font_base()).color(theme.color_text_secondary))
                .child(
                    ColorPicker::new("cp-doc-pr-horiz", hex(0x1677FF))
                        .popup_width(490.0)
                        .preset_groups(preset_groups)
                        .panel_render(|_, ColorPanelComponents { picker, presets }, ui_cx| {
                            let t = ui_cx.theme();
                            row().gap(12.0).items_start()
                                .child(el().w(210.0).child(presets))
                                .child(el().w(1.0).h(260.0).fill(t.color_split))
                                .child(picker)
                        })
                        .build(cx),
                ),
        );

    let d_pure = ColorPicker::new("cp-doc-pure", local.pure_color)
        .on_change(|st: &mut GalleryState, c, _| mutate_doc::<PickerDemoState>(st, "color-picker", "cp", |l| l.pure_color = c))
        .map_part(ColorPickerPart::Popup, |el_n, _| el_n)
        .build_panel(cx);

    render_doc_page(
        meta, s, cx, true,
        vec![
            CodeBoxSpec::new("cp-basic", "基本使用（2D 调色板 · 色相 · 透明度 · HEX 输入）", "支持 2D 饱和度/明度画板 1:1 拖拽与 Esc 取消不关闭浮层、彩虹色相与透明度滑块。", "ColorPicker::new(\"cp\", s.picked_color).show_text(true).allow_clear(true).build(cx)", d_basic),
            CodeBoxSpec::new("cp-size", "触发器尺寸大小与禁用态", "Small (24px) / Middle (32px) / Large (40px) 三档可交互触发器及禁用态。", "ColorPicker::new(\"cp\", color).size(ComponentSize::Large).build(cx)", d_size),
            CodeBoxSpec::new("cp-controlled", "受控与完成回调 (onChange vs onChangeComplete)", "区分拖拽过程实时触发的 on_change 与释放提交时触发的 on_change_complete。", "ColorPicker::new(\"cp\", c).on_change_complete(|st, c, _| ...).build(cx)", d_controlled),
            CodeBoxSpec::new("cp-line-gradient", "渐变颜色选择器 (line-gradient)", "支持 Single/Gradient 切换、多色标添加/拖拽/Delete 删除、Esc 拖拽撤销与 CSS 线性渐变输出。", "ColorPicker::new_gradient(\"cp\", stops).mode(ColorPickerMode::Both).build(cx)", d_gradient).ribbon("5.20.0"),
            CodeBoxSpec::new("cp-trigger", "悬浮触发 (trigger = Hover)", "配置 ColorPickerTrigger::Hover 并通过 gap-bridge 保持指针移入浮层不断连。", "ColorPicker::new(\"cp\", c).trigger(ColorPickerTrigger::Hover).build(cx)", d_trigger_hover),
            CodeBoxSpec::new("cp-trigger-event", "自定义触发节点 (trigger_render)", "通过 trigger_render / trigger_el 自定义触发按钮及动态背景色。", "ColorPicker::new(\"cp\", c).trigger_render(|c, _, cx| ...).build(cx)", d_trigger_custom),
            CodeBoxSpec::new("cp-format", "颜色编码 (HEX / HSB / RGB)", "通过 format 与 on_format_change 控制并切换 HEX / HSB / RGB 字符串格式。", "ColorPicker::new(\"cp\", color).format(ColorFormat::Hsb).build(cx)", d_format),
            CodeBoxSpec::new("cp-presets", "预设颜色与渐变预设分组", "通过 preset_groups 支持纯色色阶与线性渐变色块预设。", "ColorPicker::new(\"cp\", c).preset_groups(groups).build(cx)", d_presets),
            CodeBoxSpec::new("cp-alpha-clear", "禁用透明度、清除颜色与自定义文本", "disabled_alpha 隐藏透明度滑块，allow_clear 允许清除，custom_text 自定义文案。", "ColorPicker::new(\"cp\", c).disabled_alpha(true).allow_clear(true).build(cx)", d_alpha_clear),
            CodeBoxSpec::new("cp-panel-render", "自定义面板渲染 (panelRender)", "panel_render 可包覆标题或将 ColorPanelComponents { picker, presets } 重排为横向分栏。", "ColorPicker::new(\"cp\", c).popup_width(490.0).panel_render(|_, comps, cx| ...).build(cx)", d_panel_render),
            CodeBoxSpec::new("cp-pure-panel", "纯面板模式 (build_panel)", "直接渲染内嵌式颜色面板（无触发器与弹出蒙层）。", "ColorPicker::new(\"cp\", c).build_panel(cx)", d_pure),
        ],
        vec![
            ApiRow::new("mode / gradient / new_gradient", "单色、渐变或双模式切换及多色标配置", "ColorPickerMode / Vec<GradientStop>", "Single"),
            ApiRow::new("trigger / trigger_render / trigger_el", "点击/悬停触发及自定义触发控件", "ColorPickerTrigger / Fn", "Click"),
            ApiRow::new("panel_render / build_panel / pure_panel", "自定义面板布局或纯内嵌面板渲染", "Fn(El, ColorPanelComponents, &UiCtx) -> El", "-"),
            ApiRow::new("on_change_complete / on_gradient_change_complete", "拖拽/编辑完成时触发的最终提交回调", "Fn(&mut S, ..., &mut Tx)", "-"),
            ApiRow::new("parts / map_part / map_root", "ColorPickerPart 语义子节点定制钩子", "PartModifiers<ColorPickerPart>", "-"),
        ],
        vec![
            TokenRow::new("colorPickerWidth", "调色板主体内容宽度", "f32", "234.0"),
            TokenRow::new("colorPickerPaletteHeight", "2D 饱和度/明度画板高度", "f32", "160.0"),
            TokenRow::new("colorPickerHandlerSize", "2D 画板与渐变色标手柄尺寸", "f32", "16.0 / 14.0"),
        ],
    )
}
