//! Dedicated Ant Design v6 documentation page for `InputNumber` (covering all 14 official
//! non-debug demos: basic, size, disabled, allow-clear, digit, formatter, keyboard,
//! change-on-wheel, variant, spinner, out-of-range, presuffix, status, focus).

use antd_rune::data_entry::input_number::{
    InputNumberMode, InputNumberPart, InputNumberStepDirection,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct InputsDemoState {
    num_basic_val: f64,
    num_kb_enabled: bool,
    num_kb_val: f64,
    num_disabled: bool,
    num_dis_val: f64,
    num_fmt_usd: f64,
    num_fmt_pct: f64,
    num_digit_val: f64,
    num_oor_val: f64,
    num_wheel_val: f64,
    num_wheel_dir: &'static str,
    num_clear_a: Option<f64>,
    num_clear_b: Option<f64>,
    num_clear_c: Option<f64>,
    num_spin_a: f64,
    num_spin_b: f64,
}

impl Default for InputsDemoState {
    fn default() -> Self {
        Self {
            num_basic_val: 3.0,
            num_kb_enabled: true,
            num_kb_val: 3.0,
            num_disabled: true,
            num_dis_val: 3.0,
            num_fmt_usd: 1000.0,
            num_fmt_pct: 100.0,
            num_digit_val: 1.25,
            num_oor_val: 99.0,
            num_wheel_val: 3.0,
            num_wheel_dir: "idle",
            num_clear_a: Some(100.0),
            num_clear_b: Some(0.0),
            num_clear_c: Some(0.0),
            num_spin_a: 3.0,
            num_spin_b: 3.0,
        }
    }
}

fn format_thousands(v: f64) -> String {
    let neg = v < 0.0;
    let abs = v.abs().round() as i64;
    let s = abs.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { out.push(','); }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if neg { format!("$ -{formatted}") } else { format!("$ {formatted}") }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: InputsDemoState = read_doc(cx, "innum");

    let d_basic = InputNumber::new("num-doc-main", local.num_basic_val)
        .min(1.0).max(10.0)
        .on_change(|st: &mut GalleryState, v, _| {
            st.number_val = v;
            mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_basic_val = v);
        })
        .build(cx);

    let d_size = row()
        .flex_wrap().gap(12.0).center_y()
        .child(InputNumber::new("num-doc-lg", 3.0).min(1.0).max(100000.0).size(ComponentSize::Large).build(cx))
        .child(InputNumber::new("num-doc-md", 3.0).min(1.0).max(100000.0).build(cx))
        .child(InputNumber::new("num-doc-sm", 3.0).min(1.0).max(100000.0).size(ComponentSize::Small).build(cx));

    let d_disabled = col()
        .gap(16.0)
        .items_start()
        .child(
            InputNumber::new("num-doc-dis", local.num_dis_val)
                .min(1.0).max(10.0).disabled(local.num_disabled)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_dis_val = v))
                .build(cx),
        )
        .child(
            Button::new("Toggle disabled").key("num-doc-dis-btn").primary()
                .on_press(|st: &mut GalleryState| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_disabled = !l.num_disabled))
                .build(cx),
        );

    let d_allow_clear = col()
        .gap(12.0)
        .items_start()
        .child(
            InputNumber::new_opt("num-doc-clr-1", local.num_clear_a).width(120.0).allow_clear(true).placeholder("input with clear icon")
                .on_change_opt(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_clear_a = v))
                .build(cx),
        )
        .child(
            InputNumber::new_opt("num-doc-clr-2", local.num_clear_b).width(120.0).suffix("kg").allow_clear(true).placeholder("0 kg")
                .on_change_opt(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_clear_b = v))
                .build(cx),
        )
        .child(
            InputNumber::new_opt("num-doc-clr-3", local.num_clear_c).width(150.0).mode(InputNumberMode::Spinner).allow_clear(true).placeholder("0")
                .on_change_opt(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_clear_c = v))
                .build(cx),
        );

    let d_digit = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-digit", local.num_digit_val)
                .min(0.0).max(10.0).step(0.1).precision(2)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_digit_val = v))
                .build(cx),
        )
        .child(text(format!("精确值: {:.2} (step = 0.1)", local.num_digit_val)).font(theme.font_base()).color(theme.color_text_secondary));

    let d_formatter = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-fmt-usd", local.num_fmt_usd).step(100.0).formatter(format_thousands)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_fmt_usd = v))
                .build(cx),
        )
        .child(
            InputNumber::new("num-doc-fmt-pct", local.num_fmt_pct).min(0.0).max(100.0).step(5.0).formatter(|v| format!("{v:.0}%"))
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_fmt_pct = v))
                .build(cx),
        );

    let d_keyboard = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-kb", local.num_kb_val).min(1.0).max(10.0).keyboard(local.num_kb_enabled)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_kb_val = v))
                .build(cx),
        )
        .child(
            Checkbox::new("num-doc-kb-chk", local.num_kb_enabled).label("Toggle keyboard")
                .on_change(|st: &mut GalleryState| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_kb_enabled = !l.num_kb_enabled))
                .build(cx),
        );

    let d_wheel = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-wheel", local.num_wheel_val)
                .min(1.0).max(10.0).change_on_wheel(true)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_wheel_val = v))
                .on_step(|st: &mut GalleryState, _, info, _| {
                    let dir = if info.direction == InputNumberStepDirection::Up { "up" } else { "down" };
                    mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_wheel_dir = dir);
                })
                .build(cx),
        )
        .child(text(format!("聚焦后滚轮调节 (last step: {})", local.num_wheel_dir)).font(theme.font_sm()).color(theme.color_text_secondary));

    let d_variants = col()
        .gap(12.0)
        .items_start()
        .child(InputNumber::new_opt("num-doc-v-out", None).width(200.0).placeholder("Outlined").variant(Variant::Outlined).build(cx))
        .child(InputNumber::new_opt("num-doc-filled", None).width(200.0).placeholder("Filled").variant(Variant::Filled).build(cx))
        .child(InputNumber::new_opt("num-doc-v-none", None).width(200.0).placeholder("Borderless").variant(Variant::Borderless).build(cx))
        .child(InputNumber::new_opt("num-doc-v-under", None).width(200.0).placeholder("Underlined").variant(Variant::Underlined).build(cx));

    let d_spinner = col()
        .gap(16.0)
        .items_start()
        .child(
            InputNumber::new("num-doc-spin-out", local.num_spin_a).width(150.0).min(1.0).max(10.0).mode(InputNumberMode::Spinner)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_spin_a = v))
                .build(cx),
        )
        .child(
            InputNumber::new("num-doc-spin-fill", local.num_spin_b).width(150.0).min(1.0).max(10.0).mode(InputNumberMode::Spinner).variant(Variant::Filled)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_spin_b = v))
                .build(cx),
        );

    let d_oor = row()
        .flex_wrap().gap(8.0).center_y()
        .child(
            InputNumber::new("num-doc-oor", local.num_oor_val).min(1.0).max(10.0)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_oor_val = v))
                .build(cx),
        )
        .child(
            Button::new("Reset").key("num-doc-oor-rst").primary()
                .on_press(|st: &mut GalleryState| mutate_doc::<InputsDemoState>(st, "input-number", "innum", |l| l.num_oor_val = 99.0))
                .build(cx),
        );

    let user_addon = rune::el()
        .h(theme.control_height)
        .px(theme.padding_sm)
        .center()
        .fill(theme.color_fill_alter)
        .border_sides([1.0, 0.0, 1.0, 1.0], theme.color_border)
        .border_layout()
        .corners([theme.border_radius, 0.0, 0.0, theme.border_radius])
        .child(AntIcon::new(&icons::USER).size(14.0).color(theme.color_text).build(cx));
    let d_presuffix = col()
        .w_full().gap(12.0)
        .child(InputNumber::new_opt("num-doc-pre-rmb", None).prefix("￥").block(true).build(cx))
        .child(
            row().w_full().gap(0.0).center_y()
                .child(user_addon)
                .child(
                    InputNumber::new_opt("num-doc-addon", None)
                        .prefix("￥")
                        .block(true)
                        .map_root(|n, t| n.grow(1.0).min_w(0.0).corners([0.0, t.border_radius, t.border_radius, 0.0]))
                        .build(cx),
                ),
        )
        .child(InputNumber::new_opt("num-doc-pre-dis", None).prefix("￥").disabled(true).block(true).build(cx))
        .child(InputNumber::new_opt("num-doc-suf-rmb", None).suffix("RMB").block(true).build(cx));

    let d_status = row()
        .flex_wrap().gap(12.0).center_y()
        .child(InputNumber::new("num-doc-err", 42.0).status(ValidateStatus::Error).build(cx))
        .child(InputNumber::new("num-doc-warn", 42.0).status(ValidateStatus::Warning).build(cx));

    let d_focus = col()
        .w_full().gap(12.0)
        .child(
            row().flex_wrap().gap(8.0)
                .child(Button::new("Focus number").key("num-doc-focus-btn").size(ComponentSize::Small).on_press_tx(|_: &mut GalleryState, tx| tx.focus("num-doc-focus-target", true)).build(cx)),
        )
        .child(
            InputNumber::new("num-doc-focus-target", 999.0)
                .block(true)
                .map_part(InputNumberPart::Input, |el_n, _| el_n)
                .build(cx),
        );

    render_doc_page(
        meta, s, cx, true,
        vec![
            CodeBoxSpec::new("num-basic", "基本用法", "点击聚焦后可键入数字 0-9、Backspace 删除、↑/↓ 或右侧步进器调整数值。", "InputNumber::new(\"num\", val).min(1.0).max(10.0).build(cx)", d_basic),
            CodeBoxSpec::new("num-size", "三种大小", "Large (40px) / Middle (32px) / Small (24px) 三种尺寸的数字输入框。", "InputNumber::new(\"num\", 3.0).size(ComponentSize::Large).build(cx)", d_size),
            CodeBoxSpec::new("num-disabled", "不可用", "点击按钮切换禁用态，禁用时文本及步进按钮不可交互。", "InputNumber::new(\"num\", val).disabled(true).build(cx)", d_disabled),
            CodeBoxSpec::new("num-allow-clear", "带清除按钮 (allowClear)", "通过 new_opt + allow_clear 支持一键清空为 None 并展示占位符。", "InputNumber::new_opt(\"num\", Some(0.0)).allow_clear(true).build(cx)", d_allow_clear),
            CodeBoxSpec::new("num-digit", "高精度小数", "配置 step(0.1) 与 precision(2) 精确步进小数。", "InputNumber::new(\"dig\", val).step(0.1).precision(2).build(cx)", d_digit),
            CodeBoxSpec::new("num-formatter", "格式化展示 (formatter)", "通过 formatter 自定义千分位货币或百分比展示。", "InputNumber::new(\"pct\", val).formatter(|v| format!(\"{v:.0}%\")).build(cx)", d_formatter),
            CodeBoxSpec::new("num-keyboard", "键盘行为 (keyboard)", "控制是否开启键盘上下箭头快捷步进。", "InputNumber::new(\"kb\", val).keyboard(true).build(cx)", d_keyboard),
            CodeBoxSpec::new("num-wheel", "鼠标滚轮调节 (changeOnWheel)", "聚焦后在输入框内滚动鼠标滚轮增减数值，失焦时不劫持外层滚动。", "InputNumber::new(\"w\", val).change_on_wheel(true).on_step(...).build(cx)", d_wheel),
            CodeBoxSpec::new("num-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "InputNumber::new(\"num\", 3.0).variant(Variant::Filled).build(cx)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("num-spinner", "拨轮样式 (mode = Spinner)", "两侧水平放置 - / + 拨轮按钮的 Spinner 模式，支持 Outlined / Filled。", "InputNumber::new(\"sp\", 3.0).mode(InputNumberMode::Spinner).build(cx)", d_spinner).ribbon("6.0+"),
            CodeBoxSpec::new("num-out-of-range", "超出边界标红 (out-of-range)", "当数值超出 [min, max] 范围时自动应用主题 Error 颜色高亮文本与边框。", "InputNumber::new(\"oor\", 99.0).min(1.0).max(10.0).build(cx)", d_oor),
            CodeBoxSpec::new("num-presuffix", "前缀/后缀与前后置标签", "支持 prefix / prefix_icon / suffix / addon_before / addon_after 及 controls(false)。", "InputNumber::new(\"m\", 100.0).prefix(\"￥\").suffix(\"RMB\").build(cx)", d_presuffix),
            CodeBoxSpec::new("num-status", "自定义状态", "支持 Error / Warning 校验状态边框与图标高亮。", "InputNumber::new(\"err\", 42.0).status(ValidateStatus::Error).build(cx)", d_status),
            CodeBoxSpec::new("num-focus", "聚焦控制", "通过 tx.focus(key, false) 编程式聚焦数字输入框。", "tx.focus(\"num-doc-focus-target\", false)", d_focus),
        ],
        vec![
            ApiRow::new("mode / change_on_wheel", "Input 常规态或 Spinner 水平加减形态 / 聚焦滚轮步进", "InputNumberMode / bool", "Input / true"),
            ApiRow::new("min / max / step / precision", "数值上下限、步长及小数位精度", "f64 / usize", "-INF..INF / 1.0 / 0"),
            ApiRow::new("allow_clear / new_opt", "允许清除为 0 或 None 占位符", "bool", "false"),
            ApiRow::new("formatter / parser / on_step", "显示格式化、解析回调及步进方向信息回调", "Fn", "None"),
            ApiRow::new("parts / map_part / map_root", "InputNumberPart 语义子节点定制钩子", "PartModifiers<InputNumberPart>", "-"),
        ],
        vec![
            TokenRow::new("controlWidth", "默认最小输入宽度", "f32", "90.0"),
            TokenRow::new("handleWidth", "右侧上下步进器宽度", "f32", "22.0"),
            TokenRow::new("colorError", "out-of-range 超界字体色", "Color", "#FF4D4F"),
        ],
    )
}
