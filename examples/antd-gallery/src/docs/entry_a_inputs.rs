//! Submodule for `Input` (+Search/Password/TextArea/OTP) and `InputNumber` documentation pages.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct InputsDemoState {
    num_kb_enabled: bool,
    num_kb_val: f64,
    num_disabled: bool,
    num_dis_val: f64,
    num_fmt_usd: f64,
    num_fmt_pct: f64,
    num_digit_val: f64,
    num_oor_val: f64,
}

impl Default for InputsDemoState {
    fn default() -> Self {
        Self {
            num_kb_enabled: true,
            num_kb_val: 3.0,
            num_disabled: true,
            num_dis_val: 3.0,
            num_fmt_usd: 1000.0,
            num_fmt_pct: 100.0,
            num_digit_val: 1.25,
            num_oor_val: 99.0,
        }
    }
}

fn format_thousands(v: f64) -> String {
    let neg = v < 0.0;
    let abs = v.abs().round() as i64;
    let s = abs.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if neg { format!("$ -{formatted}") } else { format!("$ {formatted}") }
}

pub(super) fn doc_input_number(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: InputsDemoState = read_doc(cx, "state");
    let (kb_on, kb_val, dis_on, dis_val, usd_val, pct_val, dig_val, oor_val) = (
        local.num_kb_enabled,
        local.num_kb_val,
        local.num_disabled,
        local.num_dis_val,
        local.num_fmt_usd,
        local.num_fmt_pct,
        local.num_digit_val,
        local.num_oor_val,
    );

    let d_basic = row()
        .flex_wrap().gap(12.0).center_y()
        .child(InputNumber::new("num-doc-sm", s.number_val).min(0.0).max(1000.0).step(1.0).size(ComponentSize::Small).on_change(|st: &mut GalleryState, v, _| st.number_val = v).build(cx))
        .child(InputNumber::new("num-doc-1", s.number_val).min(0.0).max(1000.0).step(1.0).on_change(|st: &mut GalleryState, v, _| st.number_val = v).build(cx))
        .child(InputNumber::new("num-doc-2", s.number_val).min(0.0).max(1000.0).step(5.0).size(ComponentSize::Large).on_change(|st: &mut GalleryState, v, _| st.number_val = v).build(cx));

    let d_formatter = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-fmt-usd", usd_val)
                .step(100.0)
                .formatter(format_thousands)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_fmt_usd = v))
                .build(cx),
        )
        .child(
            InputNumber::new("num-doc-fmt-pct", pct_val)
                .min(0.0).max(100.0).step(5.0)
                .formatter(|v| format!("{v:.0}%"))
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_fmt_pct = v))
                .build(cx),
        );

    let d_digit = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-digit", dig_val)
                .min(0.0).max(10.0).step(0.1).precision(2)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_digit_val = v))
                .build(cx),
        )
        .child(text(format!("精确值: {dig_val:.2} (step = 0.1)")).font(theme.font_base()).color(theme.color_text_secondary).grow(1.0).min_w(0.0).wrap());

    let d_keyboard = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-kb", kb_val)
                .min(1.0).max(10.0).keyboard(kb_on)
                .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_kb_val = v))
                .build(cx),
        )
        .child(
            Checkbox::new("num-doc-kb-chk", kb_on)
                .label("Toggle keyboard (启用 ↑/↓ 键盘步进)")
                .on_change(|st: &mut GalleryState| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_kb_enabled = !l.num_kb_enabled))
                .build(cx),
        );

    let d_presuffix = col()
        .gap(10.0)
        .child(
            row().flex_wrap().gap(12.0).center_y()
                .child(InputNumber::new("num-doc-pre-rmb", 100.0).prefix("￥").suffix("RMB").allow_clear(true).build(cx))
                .child(InputNumber::new("num-doc-pre-usr", 50.0).prefix_icon(&icons::USER).controls(false).build(cx)),
        )
        .child(
            InputNumber::new("num-doc-addon", 100.0)
                .addon_before("+")
                .addon_after("$")
                .build(cx),
        );

    let d_variants = row()
        .flex_wrap().gap(12.0).center_y()
        .child(InputNumber::new("num-doc-v-out", 3.0).variant(Variant::Outlined).build(cx))
        .child(InputNumber::new("num-doc-filled", 3.0).variant(Variant::Filled).build(cx))
        .child(InputNumber::new("num-doc-v-none", 3.0).variant(Variant::Borderless).build(cx))
        .child(InputNumber::new("num-doc-v-under", 3.0).variant(Variant::Underlined).build(cx));

    let d_status = col()
        .gap(12.0)
        .child(
            row().flex_wrap().gap(12.0).center_y()
                .child(InputNumber::new("num-doc-err", 42.0).status(ValidateStatus::Error).build(cx))
                .child(InputNumber::new("num-doc-warn", 42.0).status(ValidateStatus::Warning).build(cx))
                .child(
                    InputNumber::new("num-doc-oor", oor_val)
                        .min(1.0).max(10.0)
                        .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_oor_val = v))
                        .build(cx),
                )
                .child(
                    Button::new("Reset (5)")
                        .key("num-doc-oor-rst")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_oor_val = 5.0))
                        .build(cx),
                ),
        )
        .child(
            row().flex_wrap().gap(12.0).center_y()
                .child(
                    InputNumber::new("num-doc-dis", dis_val)
                        .min(1.0).max(10.0).disabled(dis_on)
                        .on_change(|st: &mut GalleryState, v, _| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_dis_val = v))
                        .build(cx),
                )
                .child(
                    Button::new("Toggle disabled")
                        .key("num-doc-dis-btn")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| mutate_doc::<InputsDemoState>(st, "input-number", "state", |l| l.num_disabled = !l.num_disabled))
                        .build(cx),
                ),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("num-basic", "基本用法与三种大小", "聚焦后可直接键入数字 0-9、Backspace 删除、Up/Down 或右侧步进器按 step 步进并钳制在 [min, max]。", "InputNumber::new(\"num\", s.val).min(0.0).max(1000.0).step(1.0).size(ComponentSize::Large).on_change(...).build(&theme)", d_basic),
            CodeBoxSpec::new("num-formatter", "格式化展示 (formatter)", "通过 formatter 格式化数值展示，例如千分位货币金额或百分比。", "InputNumber::new(\"pct\", val).min(0.0).max(100.0).formatter(|v| format!(\"{v:.0}%\")).build(&theme)", d_formatter),
            CodeBoxSpec::new("num-digit", "高精度小数", "配置 step(0.1) 与 precision(2) 实现固定小数位精度步进。", "InputNumber::new(\"dig\", val).min(0.0).max(10.0).step(0.1).precision(2).build(&theme)", d_digit),
            CodeBoxSpec::new("num-keyboard", "键盘行为 (keyboard)", "通过 keyboard(bool) 控制是否允许使用 ↑ / ↓ 方向键增减数值。", "InputNumber::new(\"kb\", val).min(1.0).max(10.0).keyboard(enabled).build(&theme)", d_keyboard),
            CodeBoxSpec::new("num-presuffix", "前缀/后缀、一键清除与无步进器", "支持 prefix / prefix_icon / suffix / addon_before / addon_after、allow_clear 与隐藏右侧步进器 controls(false)。", "InputNumber::new(\"m\", 100.0).prefix(\"￥\").suffix(\"RMB\").allow_clear(true).build(&theme)", d_presuffix),
            CodeBoxSpec::new("num-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态（未传 on_change 亦自动支持非受控交互）。", "InputNumber::new(\"num\", 3.0).variant(Variant::Filled).build(&theme)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("num-status", "自定义状态、超出边界与不可用", "支持 Error / Warning 校验态、数值超界 [min, max] 自动标红以及动态切换禁用状态。", "InputNumber::new(\"oor\", 99.0).min(1.0).max(10.0).build(&theme)", d_status),
        ],
        vec![
            ApiRow::new("min / max / step / precision", "上下限、单步增量与小数精度", "f64 / usize", "-INF / +INF / 1.0 / 0"),
            ApiRow::new("formatter", "自定义数值展示格式函数", "Option<Fn(f64) -> String>", "None"),
            ApiRow::new("keyboard / controls / allow_clear", "方向键步进 / 显示步进器 / 一键清除", "bool", "true / true / false"),
            ApiRow::new("prefix / prefix_icon / suffix / addon_*", "前缀文本/图标、后缀文本与前后置标签", "Option<String / Icon>", "None"),
            ApiRow::new("size / variant / status / disabled / read_only", "尺寸、形态、校验态、禁用与只读", "ComponentSize / Variant / bool", "Middle / Outlined / false"),
            ApiRow::new("on_change / on_clear", "数值变更与清除回调（省略时自动非受控）", "Fn(&mut S, f64, &mut Tx)", "Uncontrolled"),
        ],
        vec![
            TokenRow::new("controlWidth", "默认最小输入宽度", "f32", "90.0 (104.0)"),
            TokenRow::new("handleWidth", "右侧上下步进器宽度", "f32", "22.0 (Compact: 18.0)"),
            TokenRow::new("handleBg / filledHandleBg", "步进器常规与 Filled 变体背景色", "Color", "#FFFFFF / colorFillSecondary"),
            TokenRow::new("handleHoverColor", "步进器图标悬浮高亮色", "Color", "#1677FF"),
            TokenRow::new("handleBorderColor", "步进器分隔边框色", "Color", "#D9D9D9"),
        ],
    )
}
