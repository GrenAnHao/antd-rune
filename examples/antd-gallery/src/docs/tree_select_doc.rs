//! Dedicated Ant Design v6.7.3 documentation page for `TreeSelect`.

use antd_rune::data_entry::tree_select::{TreeSelectCheckedStrategy, TreeSelectSimpleNode};
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TreeSelectLocal {
    tree_data_val: Option<String>,
    async_val: Option<String>,
    async_children_loaded: Vec<String>,
    placement: Placement,
    strat_parent: Vec<String>,
    strat_all: Vec<String>,
}

impl Default for TreeSelectLocal {
    fn default() -> Self {
        Self {
            tree_data_val: Some("leaf1".into()),
            async_val: None,
            async_children_loaded: Vec::new(),
            placement: Placement::TopLeft,
            strat_parent: vec!["p-design".into()],
            strat_all: vec!["p-design".into(), "leaf-tokens".into(), "leaf-grid".into()],
        }
    }
}

fn el_w(w: f32, child: El) -> El {
    el().w(w).child(child)
}

fn sample_tree() -> Vec<TreeNode> {
    vec![
        TreeNode::new("p-design", "Design System").children(vec![
            TreeNode::new("leaf-tokens", "Design Tokens v6"),
            TreeNode::new("leaf-grid", "Responsive Grid"),
        ]),
        TreeNode::new("p-runtime", "Rune Engine").children(vec![
            TreeNode::new("leaf-overlay", "Anchored Overlays"),
            TreeNode::new("leaf-a11y", "AccessKit Integration"),
        ]),
    ]
}

pub fn doc_tree_select(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let loc = read_doc::<TreeSelectLocal>(cx, "tree-select");

    let d_basic = el_w(
        300.0,
        TreeSelect::new("ts-doc-main", sample_tree())
            .value(s.tree_sel_val.as_deref())
            .expanded(s.tree_sel_expanded.clone())
            .open(s.tree_sel_open)
            .allow_clear(true)
            .searchable(true)
            .on_toggle(|st: &mut GalleryState| st.tree_sel_open = !st.tree_sel_open)
            .on_close(|st: &mut GalleryState, _| st.tree_sel_open = false)
            .on_clear(|st: &mut GalleryState, _| st.tree_sel_val = None)
            .on_select(|st: &mut GalleryState, k, _| st.tree_sel_val = Some(k.to_owned()))
            .on_expand(|st: &mut GalleryState, k, _| {
                if let Some(p) = st.tree_sel_expanded.iter().position(|x| x == k) {
                    st.tree_sel_expanded.remove(p);
                } else {
                    st.tree_sel_expanded.push(k.to_owned());
                }
            })
            .build(cx),
    );

    let d_multi = col().w_full().gap(10.0)
        .child(
            TreeSelect::new("ts-doc-multi", sample_tree())
                .values(vec!["leaf-tokens".into(), "leaf-overlay".into()])
                .tree_default_expand_all(true)
                .searchable(true)
                .allow_clear(true)
                .placeholder("多选树节点")
                .build(cx),
        )
        .child(
            TreeSelect::new("ts-doc-max", sample_tree())
                .values(vec!["leaf-tokens".into()])
                .tree_default_expand_all(true)
                .max_count(3)
                .allow_clear(true)
                .placeholder("最多选择 3 项 (maxCount=3)")
                .build(cx),
        );

    let rich_tree = vec![TreeNode::new("parent1", "parent 1").children(vec![
        TreeNode::new("parent1-0", "parent 1-0").children(vec![
            TreeNode::new("leaf1", "my leaf").icon(&icons::SMILE),
            TreeNode::new("leaf2", "your leaf"),
        ]),
        TreeNode::new("parent1-1", "parent 1-1").children(vec![
            TreeNode::new("leaf3", "disabled leaf").disabled(true),
        ]),
    ])];
    let d_treedata = el_w(
        300.0,
        TreeSelect::new("ts-doc-treedata", rich_tree)
            .value(loc.tree_data_val.as_deref())
            .tree_default_expand_all(true)
            .on_select(|st: &mut GalleryState, k, _| {
                mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                    l.tree_data_val = Some(k.to_owned());
                });
            })
            .build(cx),
    );

    let d_check = col().w_full().gap(10.0)
        .child(
            TreeSelect::new("ts-doc-checkable", sample_tree())
                .values(vec!["leaf-tokens".into(), "leaf-grid".into()])
                .tree_checkable(true)
                .tree_default_expand_all(true)
                .allow_clear(true)
                .placeholder("可勾选父子联动")
                .build(cx),
        )
        .child(
            TreeSelect::new("ts-doc-line", sample_tree())
                .value(Some("leaf-a11y"))
                .tree_line(true)
                .tree_default_expand_all(true)
                .allow_clear(true)
                .build(cx),
        );

    let mut simple_nodes = vec![
        TreeSelectSimpleNode::new("1", None::<&str>, "1", "Expand to load").is_leaf(false),
        TreeSelectSimpleNode::new("2", None::<&str>, "2", "Expand to load (branch 2)").is_leaf(false),
        TreeSelectSimpleNode::new("3", Some("2"), "2-leaf", "Tree Node").is_leaf(true),
    ];
    if loc.async_children_loaded.contains(&"1".into()) {
        simple_nodes.push(TreeSelectSimpleNode::new("1-1", Some("1"), "1-1", "Child Node 1-1").is_leaf(true));
        simple_nodes.push(TreeSelectSimpleNode::new("1-2", Some("1"), "1-2", "Child Node 1-2").is_leaf(true));
    }
    let d_async = el_w(
        300.0,
        TreeSelect::from_simple("ts-doc-async", simple_nodes)
            .value(loc.async_val.as_deref())
            .on_select(|st: &mut GalleryState, k, _| {
                mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                    l.async_val = Some(k.to_owned());
                });
            })
            .on_load_data(|st: &mut GalleryState, k, _| {
                mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                    if !l.async_children_loaded.contains(&k.to_owned()) {
                        l.async_children_loaded.push(k.to_owned());
                    }
                });
            })
            .placeholder("Please select (async load)")
            .build(cx),
    );

    let plc_k = match loc.placement { Placement::TopRight => "TopRight", Placement::BottomLeft => "BottomLeft", Placement::BottomRight => "BottomRight", _ => "TopLeft" };
    let d_placement = col().gap(10.0)
        .child(RadioGroup::new("ts-doc-plc-rg", vec![ChoiceOption::new("TopLeft", "topLeft"), ChoiceOption::new("TopRight", "topRight"), ChoiceOption::new("BottomLeft", "bottomLeft"), ChoiceOption::new("BottomRight", "bottomRight")], plc_k).option_type(RadioOptionType::Button).size(ComponentSize::Small).on_change(|st: &mut GalleryState, v, _| { mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| l.placement = match v { "TopRight" => Placement::TopRight, "BottomLeft" => Placement::BottomLeft, "BottomRight" => Placement::BottomRight, _ => Placement::TopLeft }); }).build(cx))
        .child(el_w(240.0, TreeSelect::new("ts-doc-plc-main", sample_tree()).placement(loc.placement).tree_default_expand_all(true).build(cx)));

    let d_variants = col().w_full().gap(10.0)
        .child(row().flex_wrap().gap(10.0)
            .child(el_w(200.0, TreeSelect::new("ts-doc-v-out", sample_tree()).value(Some("leaf-tokens")).tree_default_expand_all(true).variant(Variant::Outlined).build(cx)))
            .child(el_w(200.0, TreeSelect::new("ts-doc-v-fill", sample_tree()).value(Some("leaf-grid")).tree_default_expand_all(true).variant(Variant::Filled).build(cx))))
        .child(row().flex_wrap().gap(10.0)
            .child(el_w(200.0, TreeSelect::new("ts-doc-v-borderless", sample_tree()).value(Some("leaf-overlay")).tree_default_expand_all(true).variant(Variant::Borderless).build(cx)))
            .child(el_w(200.0, TreeSelect::new("ts-doc-v-under", sample_tree()).value(Some("leaf-a11y")).tree_default_expand_all(true).variant(Variant::Underlined).build(cx))));

    let d_status = col().w_full().gap(10.0)
        .child(el_w(240.0, TreeSelect::new("ts-doc-err", sample_tree()).status(ValidateStatus::Error).placeholder("Error").tree_default_expand_all(true).build(cx)))
        .child(el_w(240.0, TreeSelect::new("ts-doc-warn", sample_tree()).status(ValidateStatus::Warning).placeholder("Warning").tree_default_expand_all(true).build(cx)));

    let d_suffix = row().flex_wrap().gap(10.0)
        .child(el_w(200.0, TreeSelect::new("ts-doc-suf-1", sample_tree()).suffix_icon(&icons::SMILE).tree_default_expand_all(true).build(cx)))
        .child(el_w(220.0, TreeSelect::new("ts-doc-suf-2", sample_tree()).prefix("Prefix").suffix(Slot::render(|ctx| text("Tree").color(ctx.theme().primary.base)).with_search_text("Tree")).tree_default_expand_all(true).build(cx)));

    let d_strategy = col().w_full().gap(10.0)
        .child(
            TreeSelect::new("ts-doc-strat-p", sample_tree())
                .values(loc.strat_parent.clone())
                .tree_checkable(true)
                .show_checked_strategy(TreeSelectCheckedStrategy::ShowParent)
                .max_count(1)
                .tree_default_expand_all(true)
                .on_change_values(|st: &mut GalleryState, v, _| { mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| l.strat_parent = v); })
                .build(cx),
        )
        .child(
            TreeSelect::new("ts-doc-strat-a", sample_tree())
                .values(loc.strat_all.clone())
                .tree_checkable(true)
                .show_checked_strategy(TreeSelectCheckedStrategy::ShowAll)
                .max_count(1)
                .tree_default_expand_all(true)
                .on_change_values(|st: &mut GalleryState, v, _| { mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| l.strat_all = v); })
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("ts-basic", "基本用法与搜索", "在下拉浮层中内嵌可展开/折叠的树结构，支持搜索过滤、键盘方向键展开与 Escape 关闭。", "TreeSelect::new(\"ts\", tree).allow_clear(true).searchable(true).build(cx)", d_basic),
            CodeBoxSpec::new("ts-multi", "多选与最大选中数量", "支持多选标签胶囊、内置树过滤以及 `max_count(3)` 数量上限。", "TreeSelect::new(\"ts-m\", tree).values(vals).max_count(3).build(cx)", d_multi).ribbon("5.23+"),
            CodeBoxSpec::new("ts-treedata", "从数据直接生成 (treeData)", "通过多层 `TreeNode` 数据源及自定义图标/禁用属性生成树选择器。", "TreeSelect::new(\"ts-td\", tree).tree_default_expand_all(true).build(cx)", d_treedata),
            CodeBoxSpec::new("ts-checkable", "可勾选与线性样式", "`tree_checkable(true)` 启用父子级联复选框；`tree_line(true)` 展示连接引导线。", "TreeSelect::new(\"ts-chk\", tree).tree_checkable(true).build(cx)", d_check),
            CodeBoxSpec::new("ts-async", "异步加载与简化模式 (from_simple / on_load_data)", "使用 `TreeSelect::from_simple` 平铺树数据与 `on_load_data` 展开节点按需异步加载子级。", "TreeSelect::from_simple(\"ts-async\", simple).on_load_data(...).build(cx)", d_async),
            CodeBoxSpec::new("ts-placement", "弹出位置 (placement)", "通过 `placement` 切换 TopLeft / TopRight / BottomLeft / BottomRight 弹出方向与滑入动效。", "TreeSelect::new(\"ts-plc\", tree).placement(Placement::TopLeft).build(cx)", d_placement),
            CodeBoxSpec::new("ts-variants", "形态变体", "支持 Outlined / Filled / Borderless / Underlined 四种 Ant Design v6 形态。", "TreeSelect::new(\"ts-v\", tree).variant(Variant::Filled).build(cx)", d_variants).ribbon("5.13+"),
            CodeBoxSpec::new("ts-status", "自定义状态 (status)", "支持 Error / Warning 校验态边框与焦点光晕。", "TreeSelect::new(\"ts-st\", tree).status(ValidateStatus::Error).build(cx)", d_status),
            CodeBoxSpec::new("ts-suffix", "前后缀自定义图标 (suffix / prefix)", "通过 `suffix` / `suffix_icon` 与 `prefix` 自定义树选择器前后缀。", "TreeSelect::new(\"ts-suf\", tree).suffix_icon(&icons::SMILE).build(cx)", d_suffix),
            CodeBoxSpec::new("ts-strategy", "回填策略与 maxCount 规则 (ShowCheckedStrategy)", "演示 `ShowParent` / `ShowAll` 在非严格勾选模式下与 `max_count` 的官方兼容策略。", "TreeSelect::new(\"ts\", tree).tree_checkable(true).show_checked_strategy(TreeSelectCheckedStrategy::ShowParent).build(cx)", d_strategy),
        ],
        vec![
            ApiRow::new("value / values / from_simple", "当前选中键、多选键与平铺简单数据源", "Option<&str> / Vec<String> / Vec<TreeSelectSimpleNode>", "None / []"),
            ApiRow::new("multiple / tree_checkable / tree_check_strictly", "多选模式、父子联动复选框与父子不关联模式", "bool", "false"),
            ApiRow::new("show_checked_strategy / max_count", "选中回填策略 (ShowAll|ShowParent|ShowChild) 与最大数目", "TreeSelectCheckedStrategy / Option<usize>", "ShowChild / None"),
            ApiRow::new("on_load_data / loading_keys / non_leaf_keys", "异步展开子节点回调与加载态键集合", "Fn / Vec<String>", "-"),
            ApiRow::new("placement / variant / size / status", "弹出方位、形态变体、尺寸与校验状态", "...", "BottomLeft / Outlined"),
            ApiRow::new("prefix / suffix / suffix_icon", "自定义前后缀 Slot / 图标", "Slot / IconSource", "-"),
            ApiRow::new("parts / node_render / popup_render", "TreeSelectPart 部位钩子与节点/浮层定制插槽", "PartModifiers / Fn", "-"),
        ],
        vec![
            TokenRow::new("nodeSelectedBg", "树节点选中背景色", "Color", "#E6F4FF"),
            TokenRow::new("nodeHoverBg", "树节点悬停背景色", "Color", "rgba(0,0,0,0.04)"),
            TokenRow::new("titleHeight", "树节点行高", "f32", "28.0"),
            TokenRow::new("indentSize", "子节点每级缩进宽度", "f32", "20.0"),
            TokenRow::new("multipleItemBg", "多选标签胶囊背景色", "Color", "rgba(0,0,0,0.06)"),
        ],
    )
}
