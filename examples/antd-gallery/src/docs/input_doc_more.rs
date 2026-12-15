//! Demos 10-18 for the dedicated Ant Design v6 `Input` documentation page:
//! `tooltip`, `presuffix`, `password-input`, `allowClear`, `show-count`,
//! `advance-count`, `status`, `focus`, and `style-class`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, TextEdit, TextStyle, col, el, row, text};

use crate::code_box::CodeBoxSpec;
use crate::state::GalleryState;

fn title_l5(label: &str, theme: &AntTheme) -> El {
    text(label)
        .font(TextStyle::new(16.0, 600.0).lh(24.0))
        .color(theme.color_text)
}

fn sanitize_numeric_str(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut has_dot = false;
    for (i, ch) in raw.chars().enumerate() {
        if ch == '-' && i == 0 {
            out.push(ch);
        } else if ch.is_ascii_digit() {
            out.push(ch);
        } else if ch == '.' && !has_dot {
            has_dot = true;
            out.push(ch);
        }
    }
    out
}

fn format_numeric_tooltip(raw: &str) -> String {
    if raw.is_empty() {
        return "Input a number".into();
    }
    if raw == "-" {
        return "-".into();
    }
    let (neg, rest) = match raw.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, raw),
    };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };
    let int_digits = if int_part.is_empty() { "0" } else { int_part };
    let mut grouped_rev = String::with_capacity(int_digits.len() + 6);
    for (idx, ch) in int_digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped_rev.push(',');
        }
        grouped_rev.push(ch);
    }
    let grouped: String = grouped_rev.chars().rev().collect();
    let mut res = if neg { format!("-{grouped}") } else { grouped };
    if let Some(frac) = frac_part && !frac.is_empty() {
        res.push('.');
        res.push_str(frac);
    }
    res
}

fn normalize_numeric_blur(raw: &str) -> String {
    let trimmed = raw.trim_end_matches('.');
    if trimmed == "-" || trimmed.is_empty() {
        return String::new();
    }
    let (neg, body) = match trimmed.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, trimmed),
    };
    let clean_body = match body.split_once('.') {
        Some((i, f)) => {
            let i_clean = i.trim_start_matches('0');
            let i_norm = if i_clean.is_empty() { "0" } else { i_clean };
            if f.is_empty() { i_norm.to_owned() } else { format!("{i_norm}.{f}") }
        }
        None => {
            let clean = body.trim_start_matches('0');
            if clean.is_empty() { "0".to_owned() } else { clean.to_owned() }
        }
    };
    if neg && clean_body != "0" { format!("-{clean_body}") } else { clean_body }
}

pub(super) fn demos_part_b(
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> Vec<CodeBoxSpec> {
    let empty_ed = TextEdit::default();
    let exceed_seed = TextEdit::new("Hello, antd!");
    let emoji_seed = TextEdit::new("🔥🔥🔥");
    let capped_emoji_seed = TextEdit::new("🔥 antd");
    let ta_style_seed = TextEdit::new("TextArea");
    let pwd_style_seed = TextEdit::new("Password");

    // 10. tooltip.tsx
    let num_tip_title = format_numeric_tooltip(&s.inp_tooltip_edit.text);
    let num_inp = Input::new("inp-doc-tooltip-num", &s.inp_tooltip_edit)
        .width(120.0)
        .placeholder("Input a number")
        .max_length(16)
        .on_edit(|st: &mut GalleryState| &mut st.inp_tooltip_edit)
        .on_focus_change(|st: &mut GalleryState, foc, _| st.inp_tooltip_focused = foc)
        .on_change(|st: &mut GalleryState, _| {
            let clean = sanitize_numeric_str(&st.inp_tooltip_edit.text);
            if clean != st.inp_tooltip_edit.text {
                st.inp_tooltip_edit = TextEdit::new(clean);
            }
        })
        .on_blur(|st: &mut GalleryState, _| {
            let normalized = normalize_numeric_blur(&st.inp_tooltip_edit.text);
            if normalized != st.inp_tooltip_edit.text {
                st.inp_tooltip_edit = TextEdit::new(normalized);
            }
        })
        .build(theme);
    let d_tooltip = Tooltip::new("inp-doc-num-tip", num_tip_title, num_inp)
        .placement(Placement::TopLeft)
        .open(s.inp_tooltip_focused)
        .build(theme, layer);

    // 11. presuffix.tsx
    let info_tip = Tooltip::new(
        "inp-doc-pre-info-tip",
        "Extra information",
        AntIcon::new(&icons::INFO_CIRCLE)
            .size(14.0)
            .color(theme.color_text_tertiary)
            .build(theme),
    )
    .build(theme, layer);
    let d_presuffix = col()
        .gap(16.0)
        .child(
            Input::new("inp-doc-pre-user", &empty_ed)
                .placeholder("Enter your username")
                .prefix(AntIcon::new(&icons::USER).size(14.0).color(theme.color_text_quaternary).build(theme))
                .suffix(info_tip)
                .build(theme),
        )
        .child(
            Input::new("inp-doc-pre-rmb", &empty_ed)
                .prefix(text("￥").font(theme.font_base()).color(theme.color_text))
                .suffix(text("RMB").font(theme.font_base()).color(theme.color_text))
                .build(theme),
        )
        .child(
            Input::new("inp-doc-pre-rmb-dis", &empty_ed)
                .prefix(text("￥").font(theme.font_base()))
                .suffix(text("RMB").font(theme.font_base()))
                .disabled(true)
                .build(theme),
        )
        .child(
            PasswordInput::new("inp-doc-pre-pwd", &empty_ed, false)
                .placeholder("input password support suffix")
                .suffix(AntIcon::new(&icons::LOCK).size(14.0).color(theme.color_text_tertiary).build(theme))
                .build(theme),
        );

    // 12. password-input.tsx
    let pwd_eye_c = theme.color_text_tertiary;
    let d_password = col()
        .gap(8.0)
        .child(PasswordInput::new("inp-doc-pwd-1", &empty_ed, false).placeholder("input password").build(theme))
        .child(
            PasswordInput::new("inp-doc-pwd-icon", &empty_ed, false)
                .placeholder("input password")
                .icon_render(move |visible| {
                    if visible {
                        rune::icon(&icons::EYE_TWO_TONE, 14.0)
                    } else {
                        rune::icon(&icons::EYE_INVISIBLE, 14.0).color(pwd_eye_c)
                    }
                })
                .build(theme),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    PasswordInput::new("inp-doc-pwd-ctrl", &empty_ed, s.inp_pwd_visible)
                        .placeholder("input password")
                        .on_toggle_visible(|st: &mut GalleryState| st.inp_pwd_visible = !st.inp_pwd_visible)
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    el().w(80.0).child(
                        Button::new(if s.inp_pwd_visible { "Hide" } else { "Show" })
                            .key("inp-doc-pwd-btn")
                            .block(true)
                            .on_press(|st: &mut GalleryState| st.inp_pwd_visible = !st.inp_pwd_visible)
                            .build(theme),
                    ),
                ),
        )
        .child(
            PasswordInput::new("inp-doc-pwd-dis", &empty_ed, false)
                .disabled(true)
                .placeholder("disabled input password")
                .build(theme),
        );

    // 13. allowClear.tsx
    let d_allow_clear = col()
        .gap(16.0)
        .child(
            Input::new("inp-doc-clr-in", &empty_ed)
                .placeholder("input with clear icon")
                .allow_clear(true)
                .build(theme),
        )
        .child(
            TextArea::new("inp-doc-clr-ta", &empty_ed)
                .placeholder("textarea with clear icon")
                .rows(2)
                .allow_clear(true)
                .build(theme),
        );

    // 14. show-count.tsx
    let d_show_count = col()
        .gap(24.0)
        .child(Input::new("inp-doc-cnt-in", &empty_ed).show_count(true).max_length(20).build(theme))
        .child(
            TextArea::new("inp-doc-cnt-ta", &empty_ed)
                .show_count(true)
                .max_length(100)
                .rows(2)
                .resizable(true)
                .placeholder("can resize")
                .build(theme),
        )
        .child(
            TextArea::new("inp-doc-cnt-ta-fixed", &empty_ed)
                .show_count(true)
                .max_length(100)
                .height(120.0)
                .resizable(false)
                .placeholder("disable resize")
                .build(theme),
        );

    // 15. advance-count.tsx
    let d_advance_count = col()
        .gap(16.0)
        .child(
            col().gap(6.0).child(title_l5("Exceed Max", theme)).child(
                Input::new("inp-doc-adv-exceed", &exceed_seed)
                    .count(CountConfig::new().show(true).max(10))
                    .build(theme),
            ),
        )
        .child(
            col().gap(6.0).child(title_l5("Emoji count as length 1", theme)).child(
                Input::new("inp-doc-adv-emoji", &emoji_seed)
                    .count(CountConfig::new().show(true).strategy(count_graphemes))
                    .build(theme),
            ),
        )
        .child(
            col().gap(6.0).child(title_l5("Not exceed max", theme)).child(
                Input::new("inp-doc-adv-cap", &capped_emoji_seed)
                    .count(
                        CountConfig::new()
                            .show(true)
                            .max(6)
                            .strategy(count_graphemes)
                            .exceed_formatter(truncate_graphemes),
                    )
                    .build(theme),
            ),
        );

    // 16. status.tsx
    let d_status = col()
        .gap(8.0)
        .child(Input::new("inp-doc-err", &empty_ed).status(ValidateStatus::Error).placeholder("Error").build(theme))
        .child(Input::new("inp-doc-warn", &empty_ed).status(ValidateStatus::Warning).placeholder("Warning").build(theme))
        .child(Input::new("inp-doc-err-pre", &empty_ed).status(ValidateStatus::Error).prefix_icon(&icons::CLOCK_CIRCLE).placeholder("Error with prefix").build(theme))
        .child(Input::new("inp-doc-warn-pre", &empty_ed).status(ValidateStatus::Warning).prefix_icon(&icons::CLOCK_CIRCLE).placeholder("Warning with prefix").build(theme));

    // 17. focus.tsx
    let d_focus = col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Focus at first")
                        .key("inp-doc-focus-first")
                        .on_press_tx(|st: &mut GalleryState, tx| {
                            focus_edit(&mut st.inp_focus_edit, "inp-doc-focus-target", FocusCursor::Start, tx);
                        })
                        .build(theme),
                )
                .child(
                    Button::new("Focus at last")
                        .key("inp-doc-focus-last")
                        .on_press_tx(|st: &mut GalleryState, tx| {
                            focus_edit(&mut st.inp_focus_edit, "inp-doc-focus-target", FocusCursor::End, tx);
                        })
                        .build(theme),
                )
                .child(
                    Button::new("Focus to select all")
                        .key("inp-doc-focus-all")
                        .on_press_tx(|st: &mut GalleryState, tx| {
                            focus_edit(&mut st.inp_focus_edit, "inp-doc-focus-target", FocusCursor::All, tx);
                        })
                        .build(theme),
                )
                .child(
                    Button::new("Focus prevent scroll")
                        .key("inp-doc-focus-ps")
                        .on_press_tx(|_: &mut GalleryState, tx| {
                            tx.focus("inp-doc-focus-target", false);
                        })
                        .build(theme),
                )
                .child(
                    Switch::new("inp-doc-focus-sw", s.inp_focus_is_input)
                        .checked_children("Input")
                        .unchecked_children("TextArea")
                        .on_change(|st: &mut GalleryState| st.inp_focus_is_input = !st.inp_focus_is_input)
                        .build(theme),
                ),
        )
        .child(if s.inp_focus_is_input {
            Input::new("inp-doc-focus-target", &s.inp_focus_edit)
                .on_edit(|st: &mut GalleryState| &mut st.inp_focus_edit)
                .build(theme)
        } else {
            TextArea::new("inp-doc-focus-target", &s.inp_focus_edit)
                .rows(2)
                .on_edit(|st: &mut GalleryState| &mut st.inp_focus_edit)
                .build(theme)
        });

    // 18. style-class.tsx
    let d_style_class = col()
        .gap(20.0)
        .child(Input::new("inp-doc-sc-obj", &empty_ed).placeholder("Object").build(theme))
        .child(
            Input::new("inp-doc-sc-fn", &empty_ed)
                .placeholder("Function")
                .size(ComponentSize::Middle)
                .styles_fn(|info| {
                    if info.size == ComponentSize::Middle {
                        InputStyles::default().root_border_color(hex(0x696FC7))
                    } else {
                        InputStyles::default()
                    }
                })
                .build(theme),
        )
        .child(
            TextArea::new("inp-doc-sc-ta", &ta_style_seed)
                .show_count(true)
                .rows(2)
                .styles_fn(|info| {
                    if info.show_count {
                        TextAreaStyles::default()
                            .root_border_color(hex(0xBDE3C3))
                            .resizable(false)
                            .count_color(hex(0xBDE3C3))
                    } else {
                        TextAreaStyles::default()
                    }
                })
                .build(theme),
        )
        .child(
            PasswordInput::new("inp-doc-sc-pwd", &pwd_style_seed, false)
                .size(ComponentSize::Middle)
                .styles_fn(|info| {
                    if info.size == ComponentSize::Middle {
                        InputStyles::default().root_border_color(hex(0xF5D3C4))
                    } else {
                        InputStyles::default()
                    }
                })
                .build(theme),
        )
        .child(
            OtpInput::new("inp-doc-sc-otp", &empty_ed)
                .size(ComponentSize::Middle)
                .length(6)
                .separator("*")
                .styles_fn(|info| {
                    if info.size == ComponentSize::Middle {
                        OtpStyles::default()
                            .root_border_width(1.0)
                            .input_border_color(hex(0x6E8CFB))
                            .input_width(32.0)
                    } else {
                        OtpStyles::default()
                    }
                })
                .build(theme),
        )
        .child(
            SearchInput::new("inp-doc-sc-search", &empty_ed)
                .size(ComponentSize::Large)
                .placeholder("Search")
                .styles_fn(|info| {
                    if info.size == ComponentSize::Large {
                        let c = hex(0x4DA8DA);
                        SearchStyles::default()
                            .input_color(c)
                            .input_border_color(c)
                            .prefix_color(c)
                            .suffix_color(c)
                            .count_color(c)
                            .button_color(c)
                            .button_border_color(c)
                            .button_icon_color(c)
                    } else {
                        SearchStyles::default()
                    }
                })
                .build(theme),
        );

    vec![
        CodeBoxSpec::new(
            "inp-tooltip",
            "输入时格式化展示",
            "结合 Tooltip 组件，实现一个数值输入框，方便内容超长时的全量展现。",
            "Tooltip::new(\"tip\", fmt(&s.val), Input::new(\"num\", &s.val).width(120.0).on_focus_change(...).build(theme)).open(s.focused).placement(Placement::TopLeft).build(theme, layer)",
            d_tooltip,
        ),
        CodeBoxSpec::new(
            "inp-presuffix",
            "前缀和后缀",
            "在输入框上添加前缀或后缀图标。注意：Input.Password 的 suffix 属性在 >=5.27.0 版本支持。",
            "Input::new(\"in\", &ed).prefix_icon(&icons::USER).suffix(tip).build(theme)",
            d_presuffix,
        ),
        CodeBoxSpec::new(
            "inp-password",
            "密码框",
            "密码框，支持自定义切换图标 iconRender 与受控 visibilityToggle。",
            "PasswordInput::new(\"pwd\", &s.pwd, s.vis).on_toggle_visible(...).build(theme)",
            d_password,
        ),
        CodeBoxSpec::new(
            "inp-allow-clear",
            "带移除图标",
            "带移除图标的输入框，点击图标删除所有内容。Input 和 TextArea 均支持通过 allowClear 配置清除按钮。",
            "Input::new(\"in\", &ed).allow_clear(true).build(theme)",
            d_allow_clear,
        ),
        CodeBoxSpec::new(
            "inp-show-count",
            "带字数提示",
            "展示字数提示，支持 TextArea 拖拽调高与禁用拖拽。",
            "TextArea::new(\"ta\", &ed).show_count(true).max_length(100).rows(2).resizable(true).build(theme)",
            d_show_count,
        ),
        CodeBoxSpec::new(
            "inp-advance-count",
            "定制计数能力",
            "通过 CountConfig 定制字数统计策略（如 emoji 以 1 计算）、超过 max 标红提示及 exceedFormatter 截断。",
            "Input::new(\"in\", &ed).count(CountConfig::new().show(true).max(6).strategy(count_graphemes).exceed_formatter(truncate_graphemes)).build(theme)",
            d_advance_count,
        )
        .ribbon(">= 5.10.0"),
        CodeBoxSpec::new(
            "inp-status",
            "自定义状态",
            "使用 status 为 Input 添加状态，可选 error 或者 warning。",
            "Input::new(\"err\", &ed).status(ValidateStatus::Error).prefix_icon(&icons::CLOCK_CIRCLE).build(theme)",
            d_status,
        ),
        CodeBoxSpec::new(
            "inp-focus",
            "聚焦",
            "通过 focus_edit(..., FocusCursor::Start | End | All) 控制输入框聚焦位置与全选，支持切换 Input / TextArea。",
            "focus_edit(&mut s.edit, \"target\", FocusCursor::All, tx)",
            d_focus,
        ),
        CodeBoxSpec::new(
            "inp-style-class",
            "自定义语义结构的样式和类",
            "通过 styles / styles_fn 传入对象或函数，自定义 Input、TextArea、PasswordInput、OtpInput 与 SearchInput 的各语义化结构样式。",
            "Input::new(\"in\", &ed).styles_fn(|info| InputStyles::default().root_border_color(hex(0x696FC7))).build(theme)",
            d_style_class,
        )
        .ribbon("6.0.0"),
    ]
}
