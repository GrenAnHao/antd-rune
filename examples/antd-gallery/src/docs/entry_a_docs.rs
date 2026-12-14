//! Dedicated doc pages for Data Entry Part A (`auto-complete`, `cascader`, `checkbox`,
//! `color-picker`, `date-picker`, `form`, `input`, `input-number`, `mentions`).
//! Split cleanly into focused submodules so every `.rs` file stays strictly `< 800` lines.

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, TextEdit, col, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

#[path = "entry_a_pickers.rs"]
mod entry_a_pickers;
#[path = "entry_a_form.rs"]
mod entry_a_form;
#[path = "entry_a_inputs.rs"]
mod entry_a_inputs;

struct EntryADemoState {
    cas_cos_path: Vec<String>,
    cas_multi_paths: Vec<Vec<String>>,
    cb_ctrl_checked: bool,
    cb_ctrl_disabled: bool,
    cb_grp_plain: Vec<String>,
    cb_grp_mixed: Vec<String>,
    cb_grp_vert: Vec<String>,
    cb_grid_vals: Vec<String>,
}

impl Default for EntryADemoState {
    fn default() -> Self {
        Self {
            cas_cos_path: vec!["zhejiang".into()],
            cas_multi_paths: vec![
                vec!["bamboo".into(), "little".into(), "cards".into()],
                vec!["light".into(), "n1".into()],
            ],
            cb_ctrl_checked: true,
            cb_ctrl_disabled: false,
            cb_grp_plain: vec!["Apple".into()],
            cb_grp_mixed: vec!["Pear".into()],
            cb_grp_vert: vec!["Orange".into()],
            cb_grid_vals: vec!["A".into(), "C".into()],
        }
    }
}

thread_local! {
    static DEMO_A: RefCell<EntryADemoState> = RefCell::new(EntryADemoState::default());
}

fn toggle_vec_item(list: &mut Vec<String>, val: &str) {
    if let Some(pos) = list.iter().position(|x| x == val) {
        list.remove(pos);
    } else {
        list.push(val.to_owned());
    }
}

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    match meta.slug {
        "auto-complete" => doc_auto_complete(meta, s, theme, layer),
        "cascader" => doc_cascader(meta, s, theme, layer),
        "checkbox" => doc_checkbox(meta, s, theme),
        "color-picker" => entry_a_pickers::doc_color_picker(meta, s, theme, layer),
        "date-picker" => entry_a_pickers::doc_date_picker(meta, s, theme, layer),
        "form" => entry_a_form::doc_form(meta, s, theme, layer),
        "input" => entry_a_inputs::doc_input(meta, s, theme),
        "input-number" => entry_a_inputs::doc_input_number(meta, s, theme),
        _ => entry_a_form::doc_mentions(meta, s, theme, layer),
    }
}

fn doc_auto_complete(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let emails: Vec<String> = vec![
        "ant-design@antgroup.com".into(),
        "antd-rune@anomaly.co".into(),
        "wgpu-native@rust-lang.org".into(),
        "design-tokens@ant.design".into(),
    ];
    let streets: Vec<String> = vec![
        "Burns Bay Road".into(),
        "Downing Street".into(),
        "Wall Street".into(),
    ];
    let empty_edit = TextEdit::default();
    let prefilled_clear = TextEdit::new("Downing Street");

    let d_basic = col()
        .w_full().max_w(280.0).gap(10.0)
        .child(
            AutoComplete::new("ac-doc-1", &s.auto_edit, emails.clone())
                .placeholder("输入关键字匹配邮箱后缀...")
                .allow_clear(true)
                .open(s.auto_open)
                .on_edit(|st: &mut GalleryState| &mut st.auto_edit)
                .on_change(|st: &mut GalleryState, _| st.auto_open = true)
                .on_select(|st: &mut GalleryState, val, _| {
                    st.auto_edit = TextEdit::new(val);
                })
                .on_clear(|st: &mut GalleryState, _| {
                    st.auto_edit = TextEdit::default();
                    st.auto_open = false;
                })
                .on_close(|st: &mut GalleryState, _| st.auto_open = false)
                .build(theme, layer),
        )
        .child(Text::new(format!("当前输入值: \"{}\"", s.auto_edit.text)).secondary().build(theme));

    let d_variants = col()
        .w_full().max_w(280.0).gap(10.0)
        .child(AutoComplete::new("ac-doc-v-out", &empty_edit, emails.clone()).placeholder("Outlined").variant(Variant::Outlined).allow_clear(true).build(theme, layer))
        .child(AutoComplete::new("ac-doc-v-fill", &empty_edit, emails.clone()).placeholder("Filled").variant(Variant::Filled).allow_clear(true).build(theme, layer))
        .child(AutoComplete::new("ac-doc-v-none", &empty_edit, emails.clone()).placeholder("Borderless").variant(Variant::Borderless).allow_clear(true).build(theme, layer))
        .child(AutoComplete::new("ac-doc-v-under", &empty_edit, emails.clone()).placeholder("Underlined").variant(Variant::Underlined).allow_clear(true).build(theme, layer));

    let d_status = col()
        .w_full().max_w(280.0).gap(10.0)
        .child(AutoComplete::new("ac-doc-err", &empty_edit, emails.clone()).status(ValidateStatus::Error).placeholder("Error status").build(theme, layer))
        .child(AutoComplete::new("ac-doc-warn", &empty_edit, emails.clone()).status(ValidateStatus::Warning).placeholder("Warning status").build(theme, layer));

    let d_clear_case = col()
        .w_full().max_w(280.0).gap(10.0)
        .child(
            AutoComplete::new("ac-doc-nocase", &prefilled_clear, streets.clone())
                .placeholder("try to type `b` (不区分大小写)")
                .case_sensitive(false)
                .allow_clear(true)
                .build(theme, layer),
        )
        .child(
            AutoComplete::new("ac-doc-case", &empty_edit, streets)
                .placeholder("区分大小写 (输入 `Wall`)")
                .case_sensitive(true)
                .not_found_content("无匹配项")
                .allow_clear(true)
                .build(theme, layer),
        );

    let d_category = col()
        .w_full().max_w(300.0).gap(10.0)
        .child(
            AutoComplete::new("ac-doc-cat", &empty_edit, Vec::new())
                .placeholder("input here (按类目分组补全)")
                .prefix_icon(&icons::SEARCH)
                .allow_clear(true)
                .groups(vec![
                    ("话题".into(), vec!["AntDesign".into(), "AntDesign UI".into()]),
                    ("问题".into(), vec!["AntDesign UI FAQ".into(), "AntDesign FAQ".into()]),
                    ("文章".into(), vec!["AntDesign design language".into()]),
                ])
                .build(theme, layer),
        );

    let d_size = col()
        .w_full().max_w(280.0).gap(10.0)
        .child(AutoComplete::new("ac-doc-lg", &empty_edit, emails.clone()).size(ComponentSize::Large).placeholder("Large (40px)").build(theme, layer))
        .child(AutoComplete::new("ac-doc-sm", &empty_edit, emails.clone()).size(ComponentSize::Small).placeholder("Small (24px)").build(theme, layer))
        .child(AutoComplete::new("ac-doc-dis", &prefilled_clear, emails).disabled(true).placeholder("Disabled").build(theme, layer));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("ac-basic", "基本使用", "为自由文本输入提供实时过滤补全建议，支持键盘上下键选择、回车确认与一键清除。", "AutoComplete::new(\"ac\", &s.auto_edit, options).allow_clear(true).open(s.auto_open).on_edit(...).on_select(...).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("ac-variants", "多种形态", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态变体。", "AutoComplete::new(\"ac\", &edit, options).variant(Variant::Filled).build(&theme, &mut layer)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("ac-status", "自定义状态", "使用 status 为 AutoComplete 添加 Error / Warning 校验状态边框与焦点光晕。", "AutoComplete::new(\"ac\", &edit, options).status(ValidateStatus::Error).build(&theme, &mut layer)", d_status),
            CodeBoxSpec::new("ac-clear", "清除按钮与大小写筛选", "内置 allow_clear 清除按钮，支持 case_sensitive 控制大小写敏感筛选及 not_found_content 空态提示。", "AutoComplete::new(\"ac\", &edit, streets).case_sensitive(false).allow_clear(true).build(&theme, &mut layer)", d_clear_case),
            CodeBoxSpec::new("ac-category", "查询模式 - 确定类目", "通过 groups(...) 将建议候选项按类目标题分组呈现，支持前缀图标与实时过滤。", "AutoComplete::new(\"ac\", &edit, vec![]).groups(vec![(\"话题\".into(), vec![...])]).build(&theme, &mut layer)", d_category),
            CodeBoxSpec::new("ac-size", "尺寸规格与禁用态", "支持 Large (40px) / Middle (32px) / Small (24px) 及 disabled 禁用态。", "AutoComplete::new(\"ac\", &edit, options).size(ComponentSize::Large).build(&theme, &mut layer)", d_size),
        ],
        vec![
            ApiRow::new("options / groups", "扁平或按类目分组的补全候选列表", "Vec<String> / Vec<(String, Vec<String>)>", "[]"),
            ApiRow::new("open", "受控下拉浮层显隐（省略时走非受控模式）", "Option<bool>", "None"),
            ApiRow::new("variant / size / status", "形态变体 / 控件尺寸 / 校验状态", "Variant / ComponentSize / ValidateStatus", "Outlined / Middle / None"),
            ApiRow::new("allow_clear / disabled", "一键清除按钮 / 禁用态", "bool", "false"),
            ApiRow::new("case_sensitive / not_found_content", "区分大小写匹配 / 无匹配提示", "bool / Option<String>", "false / None"),
            ApiRow::new("prefix / suffix", "自定义前缀与后缀节点或图标", "Option<El>", "None"),
            ApiRow::new("on_select / on_clear / on_close", "选中候选项 / 清除 / 关闭浮层回调", "Fn(&mut S, ..., &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("controlHeight", "输入框标准高度", "f32", "32.0 (SM: 24.0 / LG: 40.0)"),
            TokenRow::new("optionSelectedBg", "选中候选项背景色", "Color", "#E6F4FF"),
            TokenRow::new("optionActiveBg", "悬浮 / 键盘高亮选项背景色", "Color", "rgba(0,0,0,0.04)"),
            TokenRow::new("optionSelectedFontWeight", "选中项字重", "f32", "600.0"),
            TokenRow::new("zIndexPopup", "下拉浮层层级", "i32", "1050"),
        ],
    )
}

fn doc_cascader(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let make_nodes = || {
        vec![
            CascaderNode::new("zhejiang", "Zhejiang 浙江").children(vec![
                CascaderNode::new("hangzhou", "Hangzhou 杭州").children(vec![
                    CascaderNode::new("xihu", "West Lake 西湖"),
                    CascaderNode::new("binjiang", "Binjiang 滨江"),
                ]),
                CascaderNode::new("ningbo", "Ningbo 宁波"),
            ]),
            CascaderNode::new("jiangsu", "Jiangsu 江苏").children(vec![
                CascaderNode::new("nanjing", "Nanjing 南京").children(vec![
                    CascaderNode::new("zhonghuamen", "Zhong Hua Men 中华门"),
                ]),
            ]),
        ]
    };
    let make_disabled_nodes = || {
        vec![
            CascaderNode::new("zhejiang", "Zhejiang").children(vec![
                CascaderNode::new("hangzhou", "Hangzhou").children(vec![CascaderNode::new("xihu", "West Lake")]),
                CascaderNode::new("ningbo", "Ningbo (disabled)").disabled(true),
            ]),
            CascaderNode::new("jiangsu", "Jiangsu (disabled)").disabled(true).children(vec![
                CascaderNode::new("nanjing", "Nanjing"),
            ]),
        ]
    };
    let make_multi_nodes = || {
        vec![
            CascaderNode::new("light", "Light").children(vec![
                CascaderNode::new("n1", "Number 1"),
                CascaderNode::new("n2", "Number 2"),
                CascaderNode::new("n3", "Number 3"),
            ]),
            CascaderNode::new("bamboo", "Bamboo").children(vec![
                CascaderNode::new("little", "Little").children(vec![
                    CascaderNode::new("fish", "Toy Fish").disabled(true),
                    CascaderNode::new("cards", "Toy Cards"),
                    CascaderNode::new("bird", "Toy Bird"),
                ]),
            ]),
        ]
    };

    let (cos_path, multi_paths) = DEMO_A.with(|d| {
        let st = d.borrow();
        (st.cas_cos_path.clone(), st.cas_multi_paths.clone())
    });

    let d_basic = col()
        .w_full().max_w(300.0).gap(10.0)
        .child(
            Cascader::new("cas-doc-main", make_nodes(), s.cascader_path.clone())
                .open(s.cascader_open)
                .allow_clear(true)
                .on_toggle(|st: &mut GalleryState| st.cascader_open = !st.cascader_open)
                .on_close(|st: &mut GalleryState, _| st.cascader_open = false)
                .on_change(|st: &mut GalleryState, path, _| st.cascader_path = path)
                .build(theme, layer),
        )
        .child(Text::new(format!("已选路径: {}", s.cascader_path.join(" / "))).secondary().build(theme));

    let d_cos = col()
        .w_full().max_w(300.0).gap(10.0)
        .child(
            Cascader::new("cas-doc-cos", make_nodes(), cos_path.clone())
                .change_on_select(true)
                .allow_clear(true)
                .on_change(|_: &mut GalleryState, path, _| {
                    DEMO_A.with(|d| d.borrow_mut().cas_cos_path = path);
                })
                .build(theme, layer),
        )
        .child(Text::new(format!("即时路径: {}", cos_path.join(" / "))).secondary().build(theme));

    let d_multi = col()
        .w_full().max_w(320.0).gap(10.0)
        .child(
            Cascader::new("cas-doc-multi", make_multi_nodes(), Vec::new())
                .values(multi_paths.clone())
                .allow_clear(true)
                .on_change_multiple(|_: &mut GalleryState, paths, _| {
                    DEMO_A.with(|d| d.borrow_mut().cas_multi_paths = paths);
                })
                .build(theme, layer),
        )
        .child(Text::new(format!("已选 {} 项（支持父级半选/全选及标签删除）", multi_paths.len())).secondary().build(theme));

    let d_dis_opt = col()
        .w_full().max_w(300.0).gap(10.0)
        .child(
            Cascader::new("cas-doc-dis-opt", make_disabled_nodes(), vec![])
                .placeholder("Jiangsu / Ningbo 选项已禁用")
                .allow_clear(true)
                .build(theme, layer),
        )
        .child(
            Cascader::new("cas-doc-dis", make_nodes(), s.cascader_path.clone())
                .disabled(true)
                .build(theme, layer),
        );

    let d_variants = col()
        .w_full().max_w(300.0).gap(10.0)
        .child(Cascader::new("cas-doc-v-out", make_nodes(), vec![]).placeholder("Outlined").variant(Variant::Outlined).allow_clear(true).build(theme, layer))
        .child(Cascader::new("cas-doc-filled", make_nodes(), vec![]).placeholder("Filled").variant(Variant::Filled).allow_clear(true).build(theme, layer))
        .child(Cascader::new("cas-doc-none", make_nodes(), vec![]).placeholder("Borderless").variant(Variant::Borderless).allow_clear(true).build(theme, layer))
        .child(Cascader::new("cas-doc-under", make_nodes(), vec![]).placeholder("Underlined").variant(Variant::Underlined).allow_clear(true).build(theme, layer));

    let d_status_size = col()
        .w_full().max_w(300.0).gap(10.0)
        .child(Cascader::new("cas-doc-lg", make_nodes(), vec![]).size(ComponentSize::Large).placeholder("Large (40px)").build(theme, layer))
        .child(Cascader::new("cas-doc-sm", make_nodes(), vec![]).size(ComponentSize::Small).placeholder("Small (24px)").build(theme, layer))
        .child(Cascader::new("cas-doc-err", make_nodes(), vec![]).status(ValidateStatus::Error).placeholder("Error status").build(theme, layer))
        .child(Cascader::new("cas-doc-warn", make_nodes(), vec![]).status(ValidateStatus::Warning).placeholder("Warning status").build(theme, layer));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("cas-basic", "省市区多级级联钻取", "点击输入框展开多栏级联菜单，选中叶子节点提交并关闭（支持 Escape 关闭与一键清除）。", "Cascader::new(\"cas\", nodes, s.path.clone()).open(s.open).allow_clear(true).on_change(|st, p, _| st.path = p).build(&theme, &mut layer)", d_basic),
            CodeBoxSpec::new("cas-cos", "选择即改变 (changeOnSelect)", "开启 change_on_select(true) 后，点选任意中间层级即立即更新已选路径并保持浮层展开。", "Cascader::new(\"cas\", nodes, path).change_on_select(true).on_change(...).build(&theme, &mut layer)", d_cos),
            CodeBoxSpec::new("cas-multiple", "多选级联 (multiple)", "勾选复选框一次性选择多条路径，支持父节点全选/半选、可删除 Tag 回填与禁用叶节点。", "Cascader::new(\"cas\", nodes, vec![]).values(paths).allow_clear(true).on_change_multiple(...).build(&theme, &mut layer)", d_multi),
            CodeBoxSpec::new("cas-disabled", "禁用选项与整体禁用", "通过 CascaderNode::disabled(true) 禁用特定节点，或通过 Cascader::disabled(true) 禁用整个选择器。", "CascaderNode::new(\"jiangsu\", \"Jiangsu\").disabled(true)", d_dis_opt),
            CodeBoxSpec::new("cas-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "Cascader::new(\"cas\", nodes, path).variant(Variant::Filled).build(&theme, &mut layer)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("cas-status", "三种尺寸与自定义状态", "支持 Large / Middle / Small 三档高度以及 Error / Warning 校验状态。", "Cascader::new(\"cas\", nodes, path).status(ValidateStatus::Error).build(&theme, &mut layer)", d_status_size),
        ],
        vec![
            ApiRow::new("CascaderNode::children / disabled", "定义下级子节点列表 / 禁用单个节点", "Vec<CascaderNode> / bool", "[] / false"),
            ApiRow::new("change_on_select", "单选时点选每级父节点即刻触发 on_change", "bool", "false"),
            ApiRow::new("multiple / values / on_change_multiple", "开启多选复选框与 Tag 回填", "bool / Vec<Vec<String>>", "false / []"),
            ApiRow::new("allow_clear / variant / status / size", "清除 / 形态 / 校验状态 / 尺寸", "bool / Variant / ValidateStatus / ComponentSize", "false / Outlined / None / Middle"),
            ApiRow::new("placement / prefix / disabled", "浮层弹出方向 / 前缀节点 / 整体禁用", "Side / Option<El> / bool", "Bottom / None / false"),
            ApiRow::new("on_change", "选择路径后的回调", "Fn(&mut S, Vec<String>, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("controlWidth", "选择器默认宽度", "f32", "184.0"),
            TokenRow::new("controlItemWidth", "级联单列最小宽度", "f32", "111.0 (min 136.0)"),
            TokenRow::new("dropdownHeight", "级联下拉菜单最大高度", "f32", "180.0 (220.0)"),
            TokenRow::new("optionSelectedBg", "级联选中项高亮背景色", "Color", "#E6F4FF"),
            TokenRow::new("optionSelectedFontWeight", "级联选中项字重", "f32", "600.0"),
            TokenRow::new("menuPadding", "级联列内边距", "f32", "4.0"),
        ],
    )
}

fn doc_checkbox(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let (ctrl_chk, ctrl_dis, grp_plain, grp_mixed, grp_vert, grid_vals) = DEMO_A.with(|d| {
        let st = d.borrow();
        (
            st.cb_ctrl_checked,
            st.cb_ctrl_disabled,
            st.cb_grp_plain.clone(),
            st.cb_grp_mixed.clone(),
            st.cb_grp_vert.clone(),
            st.cb_grid_vals.clone(),
        )
    });

    let d_basic = Checkbox::new("cb-doc-single", s.single_checked)
        .label("Checkbox")
        .on_change(|st: &mut GalleryState| st.single_checked = !st.single_checked)
        .build(theme);

    let d_disabled = col()
        .gap(10.0)
        .child(Checkbox::new("cb-doc-dis1", false).label("Disabled").disabled(true).build(theme))
        .child(Checkbox::new("cb-doc-dis-ind", false).indeterminate(true).label("Indeterminate Disabled").disabled(true).build(theme))
        .child(Checkbox::new("cb-doc-dis2", true).label("Checked Disabled").disabled(true).build(theme));

    let ctrl_lbl = format!(
        "{}-{}",
        if ctrl_chk { "Checked" } else { "Unchecked" },
        if ctrl_dis { "Disabled" } else { "Enabled" }
    );
    let d_controller = col()
        .gap(12.0)
        .child(
            Checkbox::new("cb-doc-ctrl", ctrl_chk)
                .label(ctrl_lbl)
                .disabled(ctrl_dis)
                .on_change(|_: &mut GalleryState| DEMO_A.with(|d| { let mut st = d.borrow_mut(); st.cb_ctrl_checked = !st.cb_ctrl_checked; }))
                .build(theme),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new(if ctrl_chk { "Uncheck" } else { "Check" })
                        .key("cb-doc-ctrl-chk-btn")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| DEMO_A.with(|d| { let mut st = d.borrow_mut(); st.cb_ctrl_checked = !st.cb_ctrl_checked; }))
                        .build(theme),
                )
                .child(
                    Button::new(if ctrl_dis { "Enable" } else { "Disable" })
                        .key("cb-doc-ctrl-dis-btn")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press(|_: &mut GalleryState| DEMO_A.with(|d| { let mut st = d.borrow_mut(); st.cb_ctrl_disabled = !st.cb_ctrl_disabled; }))
                        .build(theme),
                ),
        );

    let d_group = col()
        .gap(12.0)
        .child(
            CheckboxGroup::new(
                "cb-doc-grp-1",
                vec![ChoiceOption::new("Apple", "Apple"), ChoiceOption::new("Pear", "Pear"), ChoiceOption::new("Orange", "Orange")],
                grp_plain,
            )
            .on_toggle(|_: &mut GalleryState, val, _| DEMO_A.with(|d| toggle_vec_item(&mut d.borrow_mut().cb_grp_plain, val)))
            .build(theme),
        )
        .child(
            CheckboxGroup::new(
                "cb-doc-grp-2",
                vec![
                    ChoiceOption::new("Apple", "Apple"),
                    ChoiceOption::new("Pear", "Pear"),
                    ChoiceOption::new("Orange", "Orange (Disabled)").disabled(true),
                ],
                grp_mixed,
            )
            .on_toggle(|_: &mut GalleryState, val, _| DEMO_A.with(|d| toggle_vec_item(&mut d.borrow_mut().cb_grp_mixed, val)))
            .build(theme),
        )
        .child(
            CheckboxGroup::new(
                "cb-doc-grp-vert",
                vec![ChoiceOption::new("Apple", "Apple"), ChoiceOption::new("Pear", "Pear"), ChoiceOption::new("Orange", "Orange")],
                grp_vert,
            )
            .vertical(true)
            .on_toggle(|_: &mut GalleryState, val, _| DEMO_A.with(|d| toggle_vec_item(&mut d.borrow_mut().cb_grp_vert, val)))
            .build(theme),
        );

    let all_opts = ["Apple", "Pear", "Orange"];
    let all_checked = s.checked_list.len() == all_opts.len();
    let indet = !s.checked_list.is_empty() && !all_checked;
    let d_all = col()
        .gap(12.0)
        .child(
            Checkbox::new("cb-doc-all", all_checked)
                .indeterminate(indet)
                .label("Check all (全选 / 半选)")
                .on_change(|st: &mut GalleryState| {
                    if st.checked_list.len() == 3 {
                        st.checked_list.clear();
                    } else {
                        st.checked_list = vec!["Apple".into(), "Pear".into(), "Orange".into()];
                    }
                })
                .build(theme),
        )
        .child(Divider::new().margin(4.0).build(theme))
        .child(
            CheckboxGroup::new(
                "cb-doc-grp",
                vec![ChoiceOption::new("Apple", "Apple"), ChoiceOption::new("Pear", "Pear"), ChoiceOption::new("Orange", "Orange")],
                s.checked_list.clone(),
            )
            .on_toggle(|st: &mut GalleryState, val, _| toggle_vec_item(&mut st.checked_list, val))
            .build(theme),
        );

    let grid_item = |v: &'static str| {
        let on = grid_vals.iter().any(|x| x == v);
        Col::new(
            8,
            Checkbox::new(format!("cb-doc-grid-{v}"), on)
                .label(v)
                .on_change(move |_: &mut GalleryState| DEMO_A.with(|d| toggle_vec_item(&mut d.borrow_mut().cb_grid_vals, v)))
                .build(theme),
        )
    };
    let d_layout = col()
        .gap(10.0)
        .child(
            Row::new()
                .gutter(8.0, 10.0)
                .col(grid_item("A")).col(grid_item("B")).col(grid_item("C"))
                .col(grid_item("D")).col(grid_item("E"))
                .build(theme),
        )
        .child(Text::new(format!("已勾选: [{}]", grid_vals.join(", "))).secondary().build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("chk-basic", "基本用法", "简单的 checkbox，支持点击及键盘空格切换。", "Checkbox::new(\"chk\", s.checked).label(\"Checkbox\").on_change(...).build(&theme)", d_basic),
            CodeBoxSpec::new("chk-disabled", "不可用", "checkbox 不可用状态（未选禁用、半选禁用、已选禁用）。", "Checkbox::new(\"d\", false).indeterminate(true).disabled(true).build(&theme)", d_disabled),
            CodeBoxSpec::new("chk-controller", "受控的 Checkbox", "联动外部按钮实时控制 Checkbox 的选中与禁用状态。", "Checkbox::new(\"c\", checked).disabled(disabled).on_change(...).build(&theme)", d_controller),
            CodeBoxSpec::new("chk-group", "Checkbox 组", "方便的从选项数组生成多选框组，支持单项禁用与纵向布局。", "CheckboxGroup::new(\"grp\", options, selected).vertical(false).on_toggle(...).build(&theme)", d_group),
            CodeBoxSpec::new("chk-all", "全选与半选 (indeterminate)", "在实现全选效果时，indeterminate 属性负责表现部分选中的方块态。", "Checkbox::new(\"all\", all_checked).indeterminate(indet).build(&theme)", d_all),
            CodeBoxSpec::new("chk-layout", "栅格布局", "Checkbox 与 Grid Row/Col 组合使用，可实现灵活的多列网格排布。", "Row::new().gutter(8.0, 10.0).col(Col::new(8, Checkbox::new(...).build(&theme))).build(&theme)", d_layout),
        ],
        vec![
            ApiRow::new("checked", "指定当前是否选中", "bool", "false"),
            ApiRow::new("indeterminate", "设置半选状态样式，只负责视觉呈现", "bool", "false"),
            ApiRow::new("disabled", "失效状态", "bool", "false"),
            ApiRow::new("label / aria_label", "文本标签 / 无障碍朗读名称", "Option<String>", "None"),
            ApiRow::new("on_change", "勾选变化时的回调函数", "Fn(&mut S)", "-"),
            ApiRow::new("CheckboxGroup::options", "指定可选项及单项 disabled 配置", "Vec<ChoiceOption>", "[]"),
            ApiRow::new("CheckboxGroup::vertical", "是否纵向排列多选组", "bool", "false"),
            ApiRow::new("CheckboxGroup::on_toggle", "切换某项选中状态回调", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("controlInteractiveSize", "复选方框尺寸", "f32", "16.0"),
            TokenRow::new("borderRadiusSM", "复选方框圆角", "f32", "4.0"),
            TokenRow::new("colorPrimary", "选中填充及悬浮边框色", "Color", "#1677FF"),
            TokenRow::new("colorBgContainerDisabled", "禁用态背景色", "Color", "rgba(0,0,0,0.04)"),
        ],
    )
}
