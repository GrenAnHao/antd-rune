//! Dedicated Ant Design v6.7.3 documentation page for `Cascader` & `CascaderPanel`.

use antd_rune::data_entry::cascader_tree::{
    CascaderCheckedStrategy, CascaderExpandTrigger, CascaderFieldNames, CascaderPanel,
};
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct CascaderLocal {
    basic_path: Vec<String>,
    cos_path: Vec<String>,
    multi_paths: Vec<Vec<String>>,
    strat_parent: Vec<Vec<String>>,
    strat_child: Vec<Vec<String>>,
    custom_city: Vec<String>,
    lazy_loaded: Vec<String>,
    size: ComponentSize,
    placement: Placement,
    panel_disabled: bool,
    panel_single: Vec<String>,
    panel_multi: Vec<Vec<String>>,
}

impl Default for CascaderLocal {
    fn default() -> Self {
        Self {
            basic_path: Vec::new(),
            cos_path: Vec::new(),
            multi_paths: Vec::new(),
            strat_parent: vec![vec!["light".into()]],
            strat_child: vec![vec!["bamboo".into(), "little".into(), "cards".into()]],
            custom_city: Vec::new(),
            lazy_loaded: Vec::new(),
            size: ComponentSize::Middle,
            placement: Placement::BottomLeft,
            panel_disabled: false,
            panel_single: Vec::new(),
            panel_multi: Vec::new(),
        }
    }
}

fn make_nodes() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("zhejiang", "Zhejiang").children(vec![
            CascaderNode::new("hangzhou", "Hangzhou").children(vec![
                CascaderNode::new("xihu", "West Lake").field("code", "752100"),
            ]),
        ]),
        CascaderNode::new("jiangsu", "Jiangsu").children(vec![
            CascaderNode::new("nanjing", "Nanjing").children(vec![
                CascaderNode::new("zhonghuamen", "Zhong Hua Men").field("code", "453400"),
            ]),
        ]),
    ]
}

fn make_search_nodes() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("zhejiang", "Zhejiang").children(vec![
            CascaderNode::new("hangzhou", "Hangzhou").children(vec![
                CascaderNode::new("xihu", "West Lake"),
                CascaderNode::new("xiasha", "Xia Sha").disabled(true),
            ]),
        ]),
        CascaderNode::new("jiangsu", "Jiangsu").children(vec![
            CascaderNode::new("nanjing", "Nanjing").children(vec![
                CascaderNode::new("zhonghuamen", "Zhong Hua Men"),
            ]),
        ]),
    ]
}

fn make_multi_nodes() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("light", "Light").children(vec![
            CascaderNode::new("n1", "Number 1"),
            CascaderNode::new("n2", "Number 2"),
        ]),
        CascaderNode::new("bamboo", "Bamboo").children(vec![
            CascaderNode::new("little", "Little").children(vec![
                CascaderNode::new("toy_fish", "Toy Fish"),
                CascaderNode::new("cards", "Toy Cards"),
                CascaderNode::new("bird", "Toy Bird").disabled(true),
            ]),
        ]),
    ]
}

pub fn doc_cascader(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let loc = read_doc::<CascaderLocal>(cx, "cascader");

    let d_basic = Cascader::new("cas-doc-main", make_nodes(), loc.basic_path.clone())
        .width(184.0)
        .placeholder("Please select")
        .open(s.cascader_open)
        .allow_clear(true)
        .on_toggle(|st: &mut GalleryState| st.cascader_open = !st.cascader_open)
        .on_close(|st: &mut GalleryState, _| st.cascader_open = false)
        .on_change(|st: &mut GalleryState, path, _| {
            st.cascader_path = path.clone();
            mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.basic_path = path);
        })
        .build(cx);

    let d_def_val = Cascader::new("cas-doc-defval", make_nodes(), vec!["zhejiang".into(), "hangzhou".into(), "xihu".into()])
        .width(184.0)
        .allow_clear(true)
        .build(cx);

    let custom_txt = if loc.custom_city.is_empty() {
        "Unselect".to_owned()
    } else {
        loc.custom_city.join(", ")
    };
    let d_custom_trig = row().gap(8.0).center_y()
        .child(Text::new(custom_txt).build(cx))
        .child(
            Cascader::new("cas-doc-custtrig", make_nodes(), loc.custom_city.clone())
                .custom_trigger(Slot::render(|cx| {
                    text("Change city").font(cx.theme().font_base()).color(cx.theme().primary.base)
                }))
                .on_change(|st: &mut GalleryState, path, _| {
                    mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.custom_city = path);
                })
                .build(cx),
        );

    let d_hover = el().w_full().max_w(300.0).child(
        Cascader::new("cas-doc-hover", make_nodes(), Vec::new())
            .expand_trigger(CascaderExpandTrigger::Hover)
            .display_render(|cx, labels, _| {
                text(labels.last().copied().unwrap_or("")).font(cx.theme().font_base()).color(cx.theme().color_text)
            })
            .placeholder("Hover to expand sub-menus")
            .build(cx),
    );

    let mut dis_nodes = make_nodes();
    dis_nodes[1].disabled = true;
    let d_dis_opt = Cascader::new("cas-doc-dis-opt", dis_nodes, vec![])
        .width(184.0)
        .placeholder("Please select")
        .allow_clear(true)
        .build(cx);

    let d_cos = Cascader::new("cas-doc-cos", make_nodes(), loc.cos_path.clone())
        .width(184.0)
        .placeholder("Please select")
        .change_on_select(true)
        .allow_clear(true)
        .on_change(|st: &mut GalleryState, path, _| {
            mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.cos_path = path);
        })
        .build(cx);

    let d_multi = Cascader::new("cas-doc-multi", make_multi_nodes(), Vec::new())
        .values(loc.multi_paths.clone())
        .placeholder("")
        .allow_clear(true)
        .on_change_multiple(|st: &mut GalleryState, paths, _| {
            mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.multi_paths = paths);
        })
        .build(cx);

    let d_strategy = col().w_full().max_w(360.0).gap(10.0)
        .child(
            Cascader::new("cas-doc-strat-parent", make_multi_nodes(), Vec::new())
                .values(loc.strat_parent.clone())
                .show_checked_strategy(CascaderCheckedStrategy::ShowParent)
                .allow_clear(true)
                .on_change_multiple(|st: &mut GalleryState, paths, _| {
                    mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.strat_parent = paths);
                })
                .build(cx),
        )
        .child(
            Cascader::new("cas-doc-strat-child", make_multi_nodes(), Vec::new())
                .values(loc.strat_child.clone())
                .show_checked_strategy(CascaderCheckedStrategy::ShowChild)
                .allow_clear(true)
                .on_change_multiple(|st: &mut GalleryState, paths, _| {
                    mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.strat_child = paths);
                })
                .build(cx),
        );

    let cur_sz_k = match loc.size { ComponentSize::Large => "Large", ComponentSize::Small => "Small", _ => "Middle" };
    let d_size = col().w_full().max_w(300.0).gap(10.0)
        .child(RadioGroup::new("cas-doc-sz-rg", vec![ChoiceOption::new("Large", "Large"), ChoiceOption::new("Middle", "Middle"), ChoiceOption::new("Small", "Small")], cur_sz_k).option_type(RadioOptionType::Button).size(ComponentSize::Small).on_change(|st: &mut GalleryState, v, _| { mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.size = match v { "Large" => ComponentSize::Large, "Small" => ComponentSize::Small, _ => ComponentSize::Middle }); }).build(cx))
        .child(Cascader::new("cas-doc-sz-main", make_nodes(), vec![]).size(loc.size).placeholder("Size preview").build(cx));

    let d_custom_render = Cascader::new("cas-doc-cust-ren", make_nodes(), vec!["zhejiang".into(), "hangzhou".into(), "xihu".into()])
        .display_render(|cx, labels, nodes| {
            let code = nodes.last().and_then(|n| n.fields.iter().find(|(k, _)| k == "code").map(|(_, v)| v.as_str())).unwrap_or("");
            let base = labels.join(" / ");
            if code.is_empty() {
                text(base).truncate().font(cx.theme().font_base()).color(cx.theme().color_text)
            } else {
                row().gap(4.0).center_y()
                    .child(text(base).truncate().font(cx.theme().font_base()).color(cx.theme().color_text))
                    .child(text(format!("({code})")).font(cx.theme().font_base()).color(cx.theme().primary.base))
            }
        })
        .build(cx);

    let d_search = Cascader::new("cas-doc-search", make_search_nodes(), Vec::new())
        .width(184.0)
        .show_search(true)
        .allow_clear(true)
        .placeholder("Please select")
        .build(cx);

    let lazy_nodes = vec![
        CascaderNode::new("zhejiang", "Zhejiang").is_leaf(false).children(
            if loc.lazy_loaded.contains(&"zhejiang".into()) {
                vec![CascaderNode::new("hangzhou", "Zhejiang Dynamic 1"), CascaderNode::new("ningbo", "Zhejiang Dynamic 2")]
            } else {
                Vec::new()
            },
        ),
        CascaderNode::new("jiangsu", "Jiangsu").is_leaf(false).children(
            if loc.lazy_loaded.contains(&"jiangsu".into()) {
                vec![CascaderNode::new("nanjing", "Jiangsu Dynamic 1")]
            } else {
                Vec::new()
            },
        ),
    ];
    let d_lazy = el().w_full().max_w(300.0).child(
        Cascader::new("cas-doc-lazy", lazy_nodes, Vec::new())
            .change_on_select(true)
            .on_load_data(|st: &mut GalleryState, path, _| {
                if let Some(root) = path.first().cloned() {
                    mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| {
                        if !l.lazy_loaded.contains(&root) {
                            l.lazy_loaded.push(root);
                        }
                    });
                }
            })
            .placeholder("Click to lazy-load options")
            .build(cx),
    );

    let custom_field_nodes = vec![
        CascaderNode::empty().field("code", "zj").field("name", "Zhejiang").children(vec![
            CascaderNode::empty().field("code", "hz").field("name", "Hangzhou"),
        ]),
    ];
    let d_fields_name = el().w_full().max_w(300.0).child(
        Cascader::new("cas-doc-fields", custom_field_nodes, Vec::new())
            .field_names(CascaderFieldNames::new().label("name").value("code").children("items"))
            .placeholder("Custom fieldNames (name/code)")
            .build(cx),
    );

    let d_suffix = col().w_full().max_w(300.0).gap(10.0)
        .child(Cascader::new("cas-doc-suf-1", make_nodes(), Vec::new()).suffix_icon(&icons::SMILE).expand_icon(&icons::PLUS).placeholder("Custom suffix & expandIcon").build(cx))
        .child(Cascader::new("cas-doc-suf-2", make_nodes(), Vec::new()).prefix(text("Zone").color(cx.theme().primary.base)).suffix(Slot::render(|ctx| text("Go").color(ctx.theme().color_text_tertiary)).with_search_text("Go")).build(cx));

    let d_custom_drop = el().w_full().max_w(300.0).child(
        Cascader::new("cas-doc-custdrop", make_nodes(), Vec::new())
            .popup_render(|cx, menu| {
                col().w_full().child(menu)
                    .child(Divider::new().margin(4.0).build(cx))
                    .child(el().px(10.0).pb(6.0).child(Text::new("The footer is not very short.").secondary().build(cx)))
            })
            .build(cx),
    );

    let plc_k = match loc.placement { Placement::TopRight => "TopRight", Placement::BottomLeft => "BottomLeft", Placement::BottomRight => "BottomRight", _ => "TopLeft" };
    let d_placement = col().gap(10.0)
        .child(RadioGroup::new("cas-doc-plc-rg", vec![ChoiceOption::new("TopLeft", "TopLeft"), ChoiceOption::new("TopRight", "TopRight"), ChoiceOption::new("BottomLeft", "BottomLeft"), ChoiceOption::new("BottomRight", "BottomRight")], plc_k).option_type(RadioOptionType::Button).size(ComponentSize::Small).on_change(|st: &mut GalleryState, v, _| { mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.placement = match v { "TopRight" => Placement::TopRight, "BottomLeft" => Placement::BottomLeft, "BottomRight" => Placement::BottomRight, _ => Placement::TopLeft }); }).build(cx))
        .child(el().w(240.0).child(Cascader::new("cas-doc-plc-main", make_nodes(), Vec::new()).popup_placement(loc.placement).build(cx)));

    let d_variants = col().gap(12.0).items_start()
        .child(Cascader::new("cas-doc-none", make_nodes(), vec![]).width(184.0).placeholder("Please select").variant(Variant::Borderless).allow_clear(true).build(cx))
        .child(Cascader::new("cas-doc-filled", make_nodes(), vec![]).width(184.0).placeholder("Please select").variant(Variant::Filled).allow_clear(true).build(cx))
        .child(Cascader::new("cas-doc-v-out", make_nodes(), vec![]).width(184.0).placeholder("Please select").variant(Variant::Outlined).allow_clear(true).build(cx))
        .child(Cascader::new("cas-doc-under", make_nodes(), vec![]).width(184.0).placeholder("Please select").variant(Variant::Underlined).allow_clear(true).build(cx));

    let d_status = col().w_full().max_w(300.0).gap(10.0)
        .child(Cascader::new("cas-doc-err", make_nodes(), vec![]).status(ValidateStatus::Error).placeholder("Error status").build(cx))
        .child(Cascader::new("cas-doc-warn", make_nodes(), vec![]).status(ValidateStatus::Warning).placeholder("Warning status").build(cx));

    let d_panel = col().gap(12.0).items_start()
        .child(
            Switch::new("cas-doc-pnl-sw", loc.panel_disabled)
                .checked_children("Disabled")
                .unchecked_children("Enabled")
                .on_change(|st: &mut GalleryState| {
                    mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.panel_disabled = !l.panel_disabled);
                })
                .build(cx),
        )
        .child(CascaderPanel::new("cas-doc-pnl-s", make_nodes()).disabled(loc.panel_disabled).path(loc.panel_single.clone()).on_change(|st: &mut GalleryState, p, _| { mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.panel_single = p); }).build(cx))
        .child(CascaderPanel::new("cas-doc-pnl-m", make_nodes()).disabled(loc.panel_disabled).values(loc.panel_multi.clone()).show_checked_strategy(CascaderCheckedStrategy::ShowParent).on_change_multiple(|st: &mut GalleryState, ps, _| { mutate_doc::<CascaderLocal>(st, "cascader", "cascader", |l| l.panel_multi = ps); }).build(cx))
        .child(CascaderPanel::new("cas-doc-pnl-empty", Vec::new()).disabled(loc.panel_disabled).build(cx));

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("cas-basic", "省市区多级级联钻取", "点击输入框展开多栏级联菜单，选中叶子节点提交并关闭（支持方向键钻取与 Esc 关闭）。", "Cascader::new(\"cas\", nodes, s.path.clone()).allow_clear(true).build(cx)", d_basic),
            CodeBoxSpec::new("cas-default-value", "默认值", "默认值通过数组指定预设路径回填显示。", "Cascader::new(\"cas\", nodes, vec![\"zhejiang\", \"hangzhou\", \"xihu\"]).build(cx)", d_def_val),
            CodeBoxSpec::new("cas-custom-trigger", "可以自定义显示 (custom_trigger)", "通过 `custom_trigger` 替换为链接、按钮等任意触发器。", "Cascader::new(\"cas\", nodes, path).custom_trigger(Slot::render(...)).build(cx)", d_custom_trig),
            CodeBoxSpec::new("cas-hover", "移入展开 (expand_trigger = Hover)", "通过 `expand_trigger(CascaderExpandTrigger::Hover)` 悬停展开子菜单。", "Cascader::new(\"cas\", nodes, vec![]).expand_trigger(CascaderExpandTrigger::Hover).build(cx)", d_hover),
            CodeBoxSpec::new("cas-disabled", "禁用选项与整体禁用", "通过 `CascaderNode::disabled(true)` 禁用特定节点或禁用整个控件。", "CascaderNode::new(\"jiangsu\", \"Jiangsu\").disabled(true)", d_dis_opt),
            CodeBoxSpec::new("cas-cos", "选择即改变 (changeOnSelect)", "开启 `change_on_select(true)` 后，点选任意中间层级即立即更新已选路径。", "Cascader::new(\"cas\", nodes, path).change_on_select(true).build(cx)", d_cos),
            CodeBoxSpec::new("cas-multiple", "多选级联 (multiple)", "勾选复选框一次性选择多条路径，支持父节点全选/半选与 Tag 回填。", "Cascader::new(\"cas\", nodes, vec![]).values(paths).build(cx)", d_multi),
            CodeBoxSpec::new("cas-show-checked-strategy", "自定义已选项回填方式 (ShowCheckedStrategy)", "对比 `ShowParent`（父级折叠汇总标签）与 `ShowChild`（叶节点标签）策略。", "Cascader::new(\"cas\", nodes, vec![]).show_checked_strategy(CascaderCheckedStrategy::ShowParent).build(cx)", d_strategy),
            CodeBoxSpec::new("cas-size", "三种尺寸", "支持 Large / Middle / Small 三档高度切换。", "Cascader::new(\"cas\", nodes, vec![]).size(ComponentSize::Large).build(cx)", d_size),
            CodeBoxSpec::new("cas-custom-render", "自定义已选项 (display_render)", "通过 `display_render` 定制路径标签和邮编格式化渲染。", "Cascader::new(\"cas\", nodes, path).display_render(|cx, labels, nodes| ...).build(cx)", d_custom_render),
            CodeBoxSpec::new("cas-search", "搜索与关键字高亮 (show_search)", "开启 `show_search(true)` 后在浮层内按路径关键字搜索并高亮匹配片断。", "Cascader::new(\"cas\", nodes, vec![]).show_search(true).build(cx)", d_search),
            CodeBoxSpec::new("cas-lazy", "动态加载选项 (on_load_data)", "标记非叶节点 `is_leaf(false)` 后在 `on_load_data` 中按需异步追加子选项。", "Cascader::new(\"cas\", nodes, vec![]).on_load_data(|st, path, _| ...).build(cx)", d_lazy),
            CodeBoxSpec::new("cas-fields-name", "自定义字段名 (field_names)", "通过 `CascaderFieldNames` 映射自定义 `label` / `value` / `children` 字段名。", "Cascader::new(\"cas\", nodes, vec![]).field_names(...).build(cx)", d_fields_name),
            CodeBoxSpec::new("cas-suffix", "前后缀与展开图标 (suffix / expand_icon)", "通过 `suffix` / `suffix_icon`、`expand_icon` 与 `prefix` 替换图标。", "Cascader::new(\"cas\", nodes, vec![]).suffix_icon(&icons::SMILE).build(cx)", d_suffix),
            CodeBoxSpec::new("cas-custom-dropdown", "扩展菜单 (popup_render)", "使用 `popup_render` 对多栏级联弹层扩展自定义页脚区域。", "Cascader::new(\"cas\", nodes, vec![]).popup_render(|cx, menu| ...).build(cx)", d_custom_drop),
            CodeBoxSpec::new("cas-placement", "弹出位置 (popup_placement)", "支持 TopLeft / TopRight / BottomLeft / BottomRight 方向切换。", "Cascader::new(\"cas\", nodes, vec![]).popup_placement(Placement::TopLeft).build(cx)", d_placement),
            CodeBoxSpec::new("cas-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "Cascader::new(\"cas\", nodes, path).variant(Variant::Filled).build(cx)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("cas-status", "自定义状态", "支持 Error / Warning 校验态边框与焦点光晕。", "Cascader::new(\"cas\", nodes, path).status(ValidateStatus::Error).build(cx)", d_status),
            CodeBoxSpec::new("cas-panel", "内联面板模式 (CascaderPanel)", "脱离弹出层直接在页面内嵌多栏级联面板，支持单选、多选与空态。", "CascaderPanel::new(\"panel\", nodes).multiple(true).build(cx)", d_panel),
        ],
        vec![
            ApiRow::new("expand_trigger / change_on_select", "次级菜单展开触发方式 (Click|Hover) 与选择即改变", "CascaderExpandTrigger / bool", "Click / false"),
            ApiRow::new("multiple / show_checked_strategy", "多选复选框与父/子回填策略 (ShowParent|ShowChild)", "bool / CascaderCheckedStrategy", "false / ShowChild"),
            ApiRow::new("show_search / search_filter / search_render", "路径搜索框、自定义过滤与高亮渲染", "bool / Fn", "false"),
            ApiRow::new("on_load_data / field_names", "动态加载子节点回调与自定义字段映射", "Fn(&mut S, Vec<String>, &mut Tx) / CascaderFieldNames", "-"),
            ApiRow::new("custom_trigger / display_render / option_render / popup_render", "触发器、展示标签、菜单行与弹层 Slot", "Slot / Fn", "-"),
            ApiRow::new("prefix / suffix / expand_icon / popup_placement", "前缀、后缀、展开图标及弹出位置", "Slot / IconSource / Placement", "BottomLeft"),
            ApiRow::new("CascaderPanel / parts", "独立内联级联面板组件与 CascaderPart 钩子", "CascaderPanel / PartModifiers", "-"),
        ],
        vec![
            TokenRow::new("controlItemWidth", "级联单列最小宽度", "f32", "136.0"),
            TokenRow::new("dropdownHeight", "级联下拉菜单最大高度", "f32", "220.0"),
            TokenRow::new("optionSelectedBg", "级联选中项高亮背景色", "Color", "#E6F4FF"),
            TokenRow::new("optionSelectedFontWeight", "级联选中项字重", "f32", "600.0"),
        ],
    )
}
