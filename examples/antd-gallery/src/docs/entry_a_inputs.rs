//! Submodule for `Input` (+Search/Password/TextArea/OTP) and `InputNumber` documentation pages.

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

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

thread_local! {
    static INPUTS_DEMO: RefCell<InputsDemoState> = RefCell::new(InputsDemoState::default());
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

pub(super) fn doc_input(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let empty_ed = TextEdit::default();
    let count_seed = TextEdit::new("Ant Design v6");
    let soft_seed = TextEdit::new("Exceeds 10 chars!");
    let pwd_seed = TextEdit::new("secret-token");
    let otp_seed = TextEdit::new("ab39");

    let d_basic = col()
        .gap(10.0)
        .child(
            Input::new("inp-doc-basic", &s.text_input)
                .placeholder("Outlined 默认描边输入框")
                .prefix_icon(&icons::USER)
                .suffix_icon(&icons::INFO_CIRCLE)
                .allow_clear(true)
                .on_edit(|st: &mut GalleryState| &mut st.text_input)
                .on_clear(|st: &mut GalleryState, _| st.text_input = TextEdit::default())
                .build(theme),
        )
        .child(
            Input::new("inp-doc-presuf-money", &empty_ed)
                .prefix(text("￥").font(theme.font_base()))
                .suffix(text("RMB").font(theme.font_base()))
                .placeholder("前后缀货币符号")
                .allow_clear(true)
                .build(theme),
        )
        .child(
            Input::new("inp-doc-addon", &s.text_input)
                .addon_before("https://")
                .addon_after(".ant.design")
                .on_edit(|st: &mut GalleryState| &mut st.text_input)
                .build(theme),
        );

    let d_variants = col()
        .gap(10.0)
        .child(Input::new("inp-doc-v-out", &empty_ed).variant(Variant::Outlined).placeholder("Outlined 默认描边").allow_clear(true).build(theme))
        .child(Input::new("inp-doc-filled", &s.variant_input).variant(Variant::Filled).placeholder("Filled 填充变体").on_edit(|st: &mut GalleryState| &mut st.variant_input).build(theme))
        .child(Input::new("inp-doc-borderless", &empty_ed).variant(Variant::Borderless).placeholder("Borderless 无边框变体").build(theme))
        .child(Input::new("inp-doc-under", &empty_ed).variant(Variant::Underlined).placeholder("Underlined 下划线变体").build(theme));

    let d_size = col()
        .gap(10.0)
        .child(Input::new("inp-doc-lg", &empty_ed).size(ComponentSize::Large).prefix_icon(&icons::USER).placeholder("Large size (40px)").build(theme))
        .child(Input::new("inp-doc-md", &empty_ed).size(ComponentSize::Middle).prefix_icon(&icons::USER).placeholder("Default size (32px)").build(theme))
        .child(Input::new("inp-doc-sm", &empty_ed).size(ComponentSize::Small).prefix_icon(&icons::USER).placeholder("Small size (24px)").build(theme));

    let d_search = col()
        .gap(10.0)
        .child(
            SearchInput::new("inp-doc-srch-icon", &empty_ed)
                .placeholder("input search text")
                .allow_clear(true)
                .on_search(|st: &mut GalleryState, _| {
                    st.search_query_count += 1;
                    st.messages.info(format!("图标搜索 #{}", st.search_query_count));
                })
                .build(theme),
        )
        .child(
            SearchInput::new("inp-doc-srch", &s.search_input)
                .placeholder("input search text")
                .enter_button("Search")
                .allow_clear(true)
                .on_edit(|st: &mut GalleryState| &mut st.search_input)
                .on_clear(|st: &mut GalleryState, _| st.search_input = TextEdit::default())
                .on_search(|st: &mut GalleryState, _| {
                    st.search_query_count += 1;
                    st.messages.info(format!("触发搜索 #{}", st.search_query_count));
                })
                .build(theme),
        )
        .child(
            SearchInput::new("inp-doc-srch-load", &empty_ed)
                .placeholder("input search loading with enterButton")
                .enter_button("Search")
                .loading(true)
                .build(theme),
        );

    let d_password = col()
        .gap(10.0)
        .child(
            PasswordInput::new("inp-doc-pwd", &s.password_input, s.password_visible)
                .placeholder("input password")
                .prefix_icon(&icons::LOCK)
                .on_edit(|st: &mut GalleryState| &mut st.password_input)
                .on_toggle_visible(|st: &mut GalleryState| st.password_visible = !st.password_visible)
                .build(theme),
        )
        .child(
            PasswordInput::new("inp-doc-pwd-uc", &pwd_seed, false)
                .placeholder("非受控密码切换")
                .variant(Variant::Filled)
                .build(theme),
        )
        .child(
            PasswordInput::new("inp-doc-pwd-dis", &pwd_seed, false)
                .disabled(true)
                .build(theme),
        );

    let d_ta_count = col()
        .gap(10.0)
        .child(
            Input::new("inp-doc-cnt", &count_seed)
                .show_count(true)
                .max_length(20)
                .allow_clear(true)
                .placeholder("硬截断 20 字计数")
                .build(theme),
        )
        .child(
            Input::new("inp-doc-soft-cnt", &soft_seed)
                .count_max(10)
                .placeholder("软限制 count_max(10) 超出标红")
                .build(theme),
        )
        .child(
            TextArea::new("inp-doc-ta", &s.textarea)
                .auto_size(2, 5)
                .allow_clear(true)
                .show_count(true)
                .max_length(120)
                .on_edit(|st: &mut GalleryState| &mut st.textarea)
                .on_clear(|st: &mut GalleryState, _| st.textarea = TextEdit::default())
                .build(theme),
        );

    let d_otp = col()
        .gap(10.0)
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(text("Default (6):").w(86.0).font(theme.font_sm()).color(theme.color_text_secondary))
                .child(OtpInput::new("inp-doc-otp", &s.otp).length(6).on_edit(|st: &mut GalleryState| &mut st.otp).build(theme)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(text("Uppercase:").w(86.0).font(theme.font_sm()).color(theme.color_text_secondary))
                .child(OtpInput::new("inp-doc-otp-up", &otp_seed).length(4).uppercase(true).separator("-").build(theme)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(text("Filled/Mask:").w(86.0).font(theme.font_sm()).color(theme.color_text_secondary))
                .child(OtpInput::new("inp-doc-otp-mask", &otp_seed).length(4).variant(Variant::Filled).mask_char("*").build(theme)),
        )
        .child(
            row().w_full().flex_wrap().gap(10.0).center_y()
                .child(text("Disabled:").w(86.0).font(theme.font_sm()).color(theme.color_text_secondary))
                .child(OtpInput::new("inp-doc-otp-dis", &otp_seed).length(4).disabled(true).build(theme)),
        );

    let d_status = col()
        .gap(10.0)
        .child(Input::new("inp-doc-err", &empty_ed).status(ValidateStatus::Error).placeholder("Error").build(theme))
        .child(Input::new("inp-doc-warn", &empty_ed).status(ValidateStatus::Warning).placeholder("Warning").build(theme))
        .child(Input::new("inp-doc-err-pre", &empty_ed).status(ValidateStatus::Error).prefix_icon(&icons::CLOCK_CIRCLE).placeholder("Error with prefix").build(theme))
        .child(Input::new("inp-doc-warn-pre", &empty_ed).status(ValidateStatus::Warning).prefix_icon(&icons::CLOCK_CIRCLE).placeholder("Warning with prefix").build(theme))
        .child(Input::new("inp-doc-dis", &s.text_input).disabled(true).placeholder("Disabled").build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("inp-basic", "基本使用、前缀/后缀与前后置标签", "支持前缀图标、后缀节点、一键清除按钮与无缝前后置 addon 拼接。", "Input::new(\"in\", &s.text).prefix_icon(&icons::USER).suffix_icon(&icons::INFO_CIRCLE).allow_clear(true).build(&theme)", d_basic),
            CodeBoxSpec::new("inp-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态，Underlined 仅渲染底边。", "Input::new(\"in\", &s.text).variant(Variant::Filled).build(&theme)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("inp-size", "三种大小", "我们为 Input 输入框定义了三种尺寸：Large (40px)、Middle (32px)、Small (24px)。", "Input::new(\"lg\", &edit).size(ComponentSize::Large).prefix_icon(&icons::USER).build(&theme)", d_size),
            CodeBoxSpec::new("inp-search", "搜索框与加载态", "支持图标按钮、主按钮文案 enterButton、一键清除与 loading 旋转加载状态。", "SearchInput::new(\"s\", &s.q).enter_button(\"Search\").allow_clear(true).loading(false).build(&theme)", d_search),
            CodeBoxSpec::new("inp-password", "密码框", "内置 Rune 安全掩码与官方眼睛 SVG 显隐切换（支持受控与非受控模式）。", "PasswordInput::new(\"p\", &s.pwd, s.vis).prefix_icon(&icons::LOCK).on_toggle_visible(...).build(&theme)", d_password),
            CodeBoxSpec::new("inp-ta-count", "字数统计与自适应文本域", "支持硬限制 max_length、软上限 count_max（超限标红不截断）及 TextArea 多行 auto_size + allow_clear。", "TextArea::new(\"ta\", &s.textarea).auto_size(2, 5).allow_clear(true).show_count(true).max_length(120).build(&theme)", d_ta_count),
            CodeBoxSpec::new("inp-otp", "一次性密码框 (Input.OTP)", "支持自定义位数 length、大写格式化 uppercase、分隔符 separator、掩码 mask_char 与 Filled 变体。", "OtpInput::new(\"otp\", &s.otp).length(6).separator(\"-\").variant(Variant::Filled).build(&theme)", d_otp).ribbon("5.16+"),
            CodeBoxSpec::new("inp-status", "自定义状态与禁用态", "使用 status 为 Input 添加 Error / Warning 校验状态（含前缀图标联动着色）及 disabled 状态。", "Input::new(\"err\", &edit).status(ValidateStatus::Error).prefix_icon(&icons::CLOCK_CIRCLE).build(&theme)", d_status),
        ],
        vec![
            ApiRow::new("variant / size / status", "形态变体 / 三档尺寸 / 校验状态", "Variant / ComponentSize / ValidateStatus", "Outlined / Middle / None"),
            ApiRow::new("prefix / suffix / addon_before / addon_after", "前缀后缀图标或节点 / 前后置拼接标签", "Option<El> / Option<String>", "None"),
            ApiRow::new("allow_clear / show_count / max_length / count_max", "一键清除 / 字数显示 / 硬截断 / 软标红上限", "bool / Option<usize>", "false / None"),
            ApiRow::new("SearchInput::enter_button / loading", "主按钮确认文案 / 搜索加载态", "Option<String> / bool", "None / false"),
            ApiRow::new("PasswordInput::visibility_toggle", "是否显示密码显隐切换眼睛图标", "bool", "true"),
            ApiRow::new("TextArea::auto_size / allow_clear", "自适应行高区间 (min, max) / 一键清除", "(usize, usize) / bool", "(3, 6) / false"),
            ApiRow::new("OtpInput::length / mask_char / separator / uppercase", "验证码长度 / 自定义掩码 / 分隔符 / 自动大写", "usize / Option<String> / bool", "6 / None / false"),
        ],
        vec![
            TokenRow::new("paddingInline / paddingInlineSM", "输入框水平内边距", "f32", "11.0 / 7.0"),
            TokenRow::new("paddingBlock / paddingBlockLG", "输入框垂直内边距", "f32", "4.0 / 7.0"),
            TokenRow::new("addonBg", "前后置拼接标签底色", "Color", "rgba(0,0,0,0.02)"),
            TokenRow::new("hoverBorderColor / activeBorderColor", "悬浮态与激活态边框色", "Color", "#4096FF / #1677FF"),
            TokenRow::new("activeShadow / errorActiveShadow", "激活态与错误态焦点光晕", "Shadow", "0 0 0 2px rgba(5,145,255,0.1)"),
        ],
    )
}

pub(super) fn doc_input_number(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let (kb_on, kb_val, dis_on, dis_val, usd_val, pct_val, dig_val, oor_val) = INPUTS_DEMO.with(|d| {
        let st = d.borrow();
        (st.num_kb_enabled, st.num_kb_val, st.num_disabled, st.num_dis_val, st.num_fmt_usd, st.num_fmt_pct, st.num_digit_val, st.num_oor_val)
    });

    let d_basic = row()
        .flex_wrap().gap(12.0).center_y()
        .child(InputNumber::new("num-doc-sm", s.number_val).min(0.0).max(1000.0).step(1.0).size(ComponentSize::Small).on_change(|st: &mut GalleryState, v, _| st.number_val = v).build(theme))
        .child(InputNumber::new("num-doc-1", s.number_val).min(0.0).max(1000.0).step(1.0).on_change(|st: &mut GalleryState, v, _| st.number_val = v).build(theme))
        .child(InputNumber::new("num-doc-2", s.number_val).min(0.0).max(1000.0).step(5.0).size(ComponentSize::Large).on_change(|st: &mut GalleryState, v, _| st.number_val = v).build(theme));

    let d_formatter = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-fmt-usd", usd_val)
                .step(100.0)
                .formatter(format_thousands)
                .on_change(|_: &mut GalleryState, v, _| INPUTS_DEMO.with(|d| d.borrow_mut().num_fmt_usd = v))
                .build(theme),
        )
        .child(
            InputNumber::new("num-doc-fmt-pct", pct_val)
                .min(0.0).max(100.0).step(5.0)
                .formatter(|v| format!("{v:.0}%"))
                .on_change(|_: &mut GalleryState, v, _| INPUTS_DEMO.with(|d| d.borrow_mut().num_fmt_pct = v))
                .build(theme),
        );

    let d_digit = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-digit", dig_val)
                .min(0.0).max(10.0).step(0.1).precision(2)
                .on_change(|_: &mut GalleryState, v, _| INPUTS_DEMO.with(|d| d.borrow_mut().num_digit_val = v))
                .build(theme),
        )
        .child(text(format!("精确值: {dig_val:.2} (step = 0.1)")).font(theme.font_base()).color(theme.color_text_secondary).grow(1.0).min_w(0.0).wrap());

    let d_keyboard = row()
        .flex_wrap().gap(12.0).center_y()
        .child(
            InputNumber::new("num-doc-kb", kb_val)
                .min(1.0).max(10.0).keyboard(kb_on)
                .on_change(|_: &mut GalleryState, v, _| INPUTS_DEMO.with(|d| d.borrow_mut().num_kb_val = v))
                .build(theme),
        )
        .child(
            Checkbox::new("num-doc-kb-chk", kb_on)
                .label("Toggle keyboard (启用 ↑/↓ 键盘步进)")
                .on_change(|_: &mut GalleryState| INPUTS_DEMO.with(|d| { let mut st = d.borrow_mut(); st.num_kb_enabled = !st.num_kb_enabled; }))
                .build(theme),
        );

    let d_presuffix = col()
        .gap(10.0)
        .child(
            row().flex_wrap().gap(12.0).center_y()
                .child(InputNumber::new("num-doc-pre-rmb", 100.0).prefix("￥").suffix("RMB").allow_clear(true).build(theme))
                .child(InputNumber::new("num-doc-pre-usr", 50.0).prefix_icon(&icons::USER).controls(false).build(theme)),
        )
        .child(
            InputNumber::new("num-doc-addon", 100.0)
                .addon_before("+")
                .addon_after("$")
                .build(theme),
        );

    let d_variants = row()
        .flex_wrap().gap(12.0).center_y()
        .child(InputNumber::new("num-doc-v-out", 3.0).variant(Variant::Outlined).build(theme))
        .child(InputNumber::new("num-doc-filled", 3.0).variant(Variant::Filled).build(theme))
        .child(InputNumber::new("num-doc-v-none", 3.0).variant(Variant::Borderless).build(theme))
        .child(InputNumber::new("num-doc-v-under", 3.0).variant(Variant::Underlined).build(theme));

    let d_status = col()
        .gap(12.0)
        .child(
            row().flex_wrap().gap(12.0).center_y()
                .child(InputNumber::new("num-doc-err", 42.0).status(ValidateStatus::Error).build(theme))
                .child(InputNumber::new("num-doc-warn", 42.0).status(ValidateStatus::Warning).build(theme))
                .child(
                    InputNumber::new("num-doc-oor", oor_val)
                        .min(1.0).max(10.0)
                        .on_change(|_: &mut GalleryState, v, _| INPUTS_DEMO.with(|d| d.borrow_mut().num_oor_val = v))
                        .build(theme),
                )
                .child(
                    Button::new("Reset (5)")
                        .key("num-doc-oor-rst")
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| INPUTS_DEMO.with(|d| d.borrow_mut().num_oor_val = 5.0))
                        .build(theme),
                ),
        )
        .child(
            row().flex_wrap().gap(12.0).center_y()
                .child(
                    InputNumber::new("num-doc-dis", dis_val)
                        .min(1.0).max(10.0).disabled(dis_on)
                        .on_change(|_: &mut GalleryState, v, _| INPUTS_DEMO.with(|d| d.borrow_mut().num_dis_val = v))
                        .build(theme),
                )
                .child(
                    Button::new("Toggle disabled")
                        .key("num-doc-dis-btn")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| INPUTS_DEMO.with(|d| { let mut st = d.borrow_mut(); st.num_disabled = !st.num_disabled; }))
                        .build(theme),
                ),
        );

    render_doc_page(
        meta,
        s,
        theme,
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
