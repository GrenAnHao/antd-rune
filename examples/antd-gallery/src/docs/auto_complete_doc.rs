//! Dedicated Ant Design v6 documentation page for `AutoComplete` (all 10 official visible demos).

use antd_rune::prelude::*;
use rune::{El, TextEdit, col};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

fn repeat_1_3(query: &str) -> Vec<AutoCompleteOption> {
    if query.is_empty() {
        return Vec::new();
    }
    vec![
        AutoCompleteOption::new(query),
        AutoCompleteOption::new(format!("{query}{query}")),
        AutoCompleteOption::new(format!("{query}{query}{query}")),
    ]
}

fn email_domains(query: &str) -> Vec<AutoCompleteOption> {
    if query.is_empty() || query.contains('@') {
        return Vec::new();
    }
    ["gmail.com", "163.com", "qq.com"]
        .into_iter()
        .map(|domain| {
            let v = format!("{query}@{domain}");
            AutoCompleteOption::new(v.clone()).label(v)
        })
        .collect()
}

fn uncertain_hits(query: &str) -> Vec<AutoCompleteOption> {
    if query.is_empty() {
        return Vec::new();
    }
    let hash: usize = query.bytes().fold(17usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
    let len = (hash % 4) + 1;
    (0..len)
        .map(|idx| {
            let category = format!("{query}{idx}");
            let count = 100 + ((hash.wrapping_add(idx * 37)) % 101);
            AutoCompleteOption::new(category.clone())
                .link_label(format!("Found {query} on "), category)
                .right_text(format!("{count} results"))
        })
        .collect()
}

fn certain_groups() -> Vec<AutoCompleteGroup> {
    let item = |title: &str, count: usize| {
        AutoCompleteOption::new(title)
            .right_icon(&icons::USER)
            .right_text(count.to_string())
    };
    vec![
        AutoCompleteGroup::new(
            "Libraries",
            vec![item("AntDesign", 10000), item("AntDesign UI", 10600)],
        )
        .extra_link("more"),
        AutoCompleteGroup::new(
            "Solutions",
            vec![item("AntDesign UI FAQ", 60100), item("AntDesign FAQ", 30010)],
        )
        .extra_link("more"),
        AutoCompleteGroup::new(
            "Articles",
            vec![item("AntDesign design language", 100000)],
        )
        .extra_link("more"),
    ]
}

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let empty_edit = TextEdit::default();

    // 1. basic.tsx
    let d_basic = col()
        .gap(21.0)
        .child(
            AutoComplete::new("ac-basic-unc", &empty_edit, Vec::new())
                .width(200.0)
                .placeholder("input here")
                .options_fn(repeat_1_3)
                .build(theme, layer),
        )
        .child(
            AutoComplete::new("ac-basic-ctrl", &s.auto_edit, Vec::new())
                .width(200.0)
                .placeholder("control mode")
                .options_fn(repeat_1_3)
                .on_edit(|st: &mut GalleryState| &mut st.auto_edit)
                .build(theme, layer),
        );

    // 2. options.tsx
    let d_options = AutoComplete::new("ac-opt-email", &empty_edit, Vec::new())
        .width(200.0)
        .placeholder("input here")
        .options_fn(email_domains)
        .build(theme, layer);

    // 3. custom.tsx
    let d_custom = AutoComplete::new("ac-custom-ta", &empty_edit, Vec::new())
        .width(200.0)
        .textarea(50.0)
        .placeholder("input here")
        .options_fn(repeat_1_3)
        .build(theme, layer);

    // 4. non-case-sensitive.tsx
    let d_non_case = AutoComplete::new(
        "ac-nocase",
        &empty_edit,
        vec![
            "Burns Bay Road".into(),
            "Downing Street".into(),
            "Wall Street".into(),
        ],
    )
    .width(200.0)
    .placeholder("try to type `b`")
    .case_sensitive(false)
    .build(theme, layer);

    // 5. certain-category.tsx
    let d_certain = AutoComplete::new("ac-certain", &empty_edit, Vec::new())
        .width(250.0)
        .size(ComponentSize::Large)
        .search_input_default()
        .placeholder("input here")
        .popup_match_select_width(PopupMatchWidth::Fixed(500.0))
        .groups_rich(certain_groups())
        .styles(
            AutoCompleteStyles::default()
                .group_title_color(theme.color_text_secondary)
                .group_title_bold(true)
                .option_indent_left(16.0),
        )
        .build(theme, layer);

    // 6. uncertain-category.tsx
    let d_uncertain = AutoComplete::new("ac-uncertain", &empty_edit, Vec::new())
        .width(300.0)
        .size(ComponentSize::Large)
        .search_input_enter_button(None)
        .placeholder("input here")
        .popup_match_select_width(PopupMatchWidth::Fixed(252.0))
        .options_fn(uncertain_hits)
        .build(theme, layer);

    // 7. status.tsx
    let d_status = col()
        .gap(8.0)
        .child(
            AutoComplete::new("ac-doc-err", &empty_edit, Vec::new())
                .width(200.0)
                .status(ValidateStatus::Error)
                .options_fn(repeat_1_3)
                .build(theme, layer),
        )
        .child(
            AutoComplete::new("ac-doc-warn", &empty_edit, Vec::new())
                .width(200.0)
                .status(ValidateStatus::Warning)
                .options_fn(repeat_1_3)
                .build(theme, layer),
        );

    // 8. variant.tsx (5.13.0)
    let d_variants = col()
        .gap(12.0)
        .child(
            AutoComplete::new("ac-doc-v-out", &empty_edit, Vec::new())
                .width(200.0)
                .placeholder("Outlined")
                .variant(Variant::Outlined)
                .options_fn(repeat_1_3)
                .build(theme, layer),
        )
        .child(
            AutoComplete::new("ac-doc-v-fill", &empty_edit, Vec::new())
                .width(200.0)
                .placeholder("Filled")
                .variant(Variant::Filled)
                .options_fn(repeat_1_3)
                .build(theme, layer),
        )
        .child(
            AutoComplete::new("ac-doc-v-none", &empty_edit, Vec::new())
                .width(200.0)
                .placeholder("Borderless")
                .variant(Variant::Borderless)
                .options_fn(repeat_1_3)
                .build(theme, layer),
        )
        .child(
            AutoComplete::new("ac-doc-v-under", &empty_edit, Vec::new())
                .width(200.0)
                .placeholder("Underlined")
                .variant(Variant::Underlined)
                .options_fn(repeat_1_3)
                .build(theme, layer),
        );

    // 9. allowClear.tsx
    let d_allow_clear = col()
        .gap(21.0)
        .child(
            AutoComplete::new("ac-unclearable", &empty_edit, Vec::new())
                .width(200.0)
                .placeholder("UnClearable")
                .allow_clear(false)
                .options_fn(repeat_1_3)
                .build(theme, layer),
        )
        .child(
            AutoComplete::new("ac-custom-clear", &empty_edit, Vec::new())
                .width(200.0)
                .placeholder("Customized clear icon")
                .allow_clear(true)
                .clear_icon(&icons::CLOSE_SQUARE_FILLED)
                .options_fn(repeat_1_3)
                .build(theme, layer),
        );

    // 10. style-class.tsx (6.0.0)
    let sc_opts: Vec<String> = vec![
        "Burnaby".into(),
        "Seattle".into(),
        "Los Angeles".into(),
        "San Francisco".into(),
        "Meet student".into(),
    ];
    let list_bg = rgba(240, 240, 240, 0.85);
    let item_fg = hex(0x272727);
    let d_style_class = col()
        .gap(16.0)
        .child(
            AutoComplete::new("ac-sc-obj", &empty_edit, sc_opts.clone())
                .width(200.0)
                .placeholder("object styles")
                .styles(
                    AutoCompleteStyles::default()
                        .root_radius(4.0)
                        .popup_border(1.0, hex(0x1890FF))
                        .popup_list_bg(list_bg)
                        .popup_item_color(item_fg),
                )
                .build(theme, layer),
        )
        .child(
            AutoComplete::new("ac-sc-fn", &empty_edit, sc_opts)
                .width(200.0)
                .variant(Variant::Filled)
                .placeholder("function styles")
                .styles_fn(move |info| {
                    if info.variant == Variant::Filled {
                        AutoCompleteStyles::default()
                            .root_radius(4.0)
                            .popup_border(1.0, hex(0xCCCCCC))
                            .popup_list_bg(list_bg)
                            .popup_item_color(item_fg)
                    } else {
                        AutoCompleteStyles::default()
                    }
                })
                .build(theme, layer),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("ac-basic", "基本使用", "基本使用，通过 `options` 设置自动完成的数据源。", "AutoComplete::new(\"ac\", &s.auto_edit, vec![]).width(200.0).options_fn(repeat_1_3).on_edit(...).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("ac-options", "自定义选项", "可以返回自定义的 `Option` label。", "AutoComplete::new(\"ac\", &edit, vec![]).width(200.0).options_fn(email_domains).build(&theme, &mut layer)", d_options),
            CodeBoxSpec::new("ac-custom", "自定义输入组件", "自定义输入组件（多行 `TextArea` 支持滚动与拖拽调整高度）。", "AutoComplete::new(\"ac\", &edit, vec![]).width(200.0).textarea(50.0).options_fn(repeat_1_3).build(&theme, &mut layer)", d_custom),
            CodeBoxSpec::new("ac-non-case-sensitive", "不区分大小写", "不区分大小写的 AutoComplete。", "AutoComplete::new(\"ac\", &edit, streets).width(200.0).case_sensitive(false).build(&theme, &mut layer)", d_non_case),
            CodeBoxSpec::new("ac-certain-category", "查询模式 - 确定类目", "查询模式：确定类目 示例。", "AutoComplete::new(\"ac\", &edit, vec![]).width(250.0).size(ComponentSize::Large).search_input_default().popup_match_select_width(PopupMatchWidth::Fixed(500.0)).groups_rich(...).build(&theme, &mut layer)", d_certain),
            CodeBoxSpec::new("ac-uncertain-category", "查询模式 - 不确定类目", "查询模式：不确定类目 示例。", "AutoComplete::new(\"ac\", &edit, vec![]).width(300.0).size(ComponentSize::Large).search_input_enter_button(None).popup_match_select_width(PopupMatchWidth::Fixed(252.0)).options_fn(...).build(&theme, &mut layer)", d_uncertain),
            CodeBoxSpec::new("ac-status", "自定义状态", "使用 `status` 为 AutoComplete 添加状态，可选 `error` 或者 `warning`。", "AutoComplete::new(\"ac\", &edit, vec![]).width(200.0).status(ValidateStatus::Error).options_fn(repeat_1_3).build(&theme, &mut layer)", d_status),
            CodeBoxSpec::new("ac-variants", "多种形态", "可选 `outlined` `filled` `borderless` `underlined` 四种形态。", "AutoComplete::new(\"ac\", &edit, vec![]).width(200.0).variant(Variant::Filled).options_fn(repeat_1_3).build(&theme, &mut layer)", d_variants).ribbon("5.13.0"),
            CodeBoxSpec::new("ac-allow-clear", "自定义清除按钮", "自定义清除按钮。", "AutoComplete::new(\"ac\", &edit, vec![]).width(200.0).allow_clear(true).clear_icon(&icons::CLOSE_SQUARE_FILLED).build(&theme, &mut layer)", d_allow_clear),
            CodeBoxSpec::new("ac-style-class", "自定义语义结构的样式和类", "通过 `styles` / `styles_fn` 传入对象/函数来自定义 AutoComplete 的语义化结构样式。", "AutoComplete::new(\"ac\", &edit, opts).width(200.0).styles(AutoCompleteStyles::default()...).build(&theme, &mut layer)", d_style_class).ribbon("6.0.0"),
        ],
        vec![
            ApiRow::new("allow_clear / clear_icon", "是否显示清除按钮及自定义清除图标", "bool / Option<&'static Icon>", "false / None"),
            ApiRow::new("backfill", "使用键盘选择选项时是否回填选中项到输入框", "bool", "false"),
            ApiRow::new("default_active_first_option", "是否默认高亮第一个选项", "bool", "false"),
            ApiRow::new("default_open / open", "默认是否展开 / 受控展开下拉菜单", "bool / Option<bool>", "false / None"),
            ApiRow::new("disabled / placeholder / size / variant / status", "禁用态 / 提示 / 尺寸 / 形态 / 校验状态", "...", "-"),
            ApiRow::new("options / groups / options_fn / groups_fn", "静态或动态扁平/分组补全数据源", "Vec<...> / Fn(&str)", "[]"),
            ApiRow::new("filter_option / case_sensitive", "是否筛选与大小写敏感开关", "Option<bool> / bool", "None / false"),
            ApiRow::new("popup_match_select_width", "下拉菜单与输入框同宽策略 (MatchTrigger / MinTrigger / Fixed(w))", "PopupMatchWidth", "MatchTrigger"),
            ApiRow::new("textarea / search_input_*", "自定义多行 TextArea 或 SearchInput 子输入形态", "f32 / Option<String>", "-"),
            ApiRow::new("styles / styles_fn", "语义化结构样式覆盖（支持对象与函数）", "AutoCompleteStyles / Fn(AutoCompleteStyleInfo)", "-"),
            ApiRow::new("on_change / on_search / on_select / on_open_change", "输入变化、搜索、选中与浮层显隐回调", "Fn(&mut S, ..., &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("controlHeight", "输入框标准高度", "f32", "32.0 (SM: 24.0 / LG: 40.0)"),
            TokenRow::new("optionSelectedBg", "选中候选项背景色", "Color", "#E6F4FF"),
            TokenRow::new("optionActiveBg", "悬浮 / 键盘高亮选项背景色", "Color", "rgba(0,0,0,0.04)"),
            TokenRow::new("zIndexPopup", "下拉浮层层级", "i32", "1050"),
        ],
    )
}
