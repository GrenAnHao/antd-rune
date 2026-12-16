//! Dedicated Ant Design v6.7.3 documentation page for `TreeSelect`.

use antd_rune::data_entry::auto_complete_parts::PopupMatchWidth;
use antd_rune::data_entry::tree_select::{TreeSelectCheckedStrategy, TreeSelectSimpleNode};
use antd_rune::prelude::*;
use rune::{El, col};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TreeSelectLocal {
    basic_val: Option<String>,
    multi_vals: Vec<String>,
    tree_data_val: Option<String>,
    check_vals: Vec<String>,
    async_val: Option<String>,
    async_children_loaded: Vec<String>,
    placement: Placement,
    suffix_val: Option<String>,
    strat_parent: Vec<String>,
    strat_all: Vec<String>,
}

impl Default for TreeSelectLocal {
    fn default() -> Self {
        Self {
            basic_val: None,
            multi_vals: Vec::new(),
            tree_data_val: None,
            check_vals: vec!["0-0".into()],
            async_val: None,
            async_children_loaded: Vec::new(),
            placement: Placement::TopLeft,
            suffix_val: None,
            strat_parent: vec!["0-0".into()],
            strat_all: vec!["0-0".into(), "0-0-0".into()],
        }
    }
}

fn basic_tree() -> Vec<TreeNode> {
    vec![TreeNode::new("parent 1", "parent 1").children(vec![
        TreeNode::new("parent 1-0", "parent 1-0").children(vec![
            TreeNode::new("leaf1", "leaf1"),
            TreeNode::new("leaf2", "leaf2"),
            TreeNode::new("leaf3", "leaf3"),
            TreeNode::new("leaf4", "leaf4"),
            TreeNode::new("leaf5", "leaf5"),
            TreeNode::new("leaf6", "leaf6"),
        ]),
        TreeNode::new("parent 1-1", "parent 1-1").children(vec![TreeNode::new("leaf11", "leaf11")]),
    ])]
}

fn checkable_tree() -> Vec<TreeNode> {
    vec![
        TreeNode::new("0-0", "Node1").children(vec![TreeNode::new("0-0-0", "Child Node1")]),
        TreeNode::new("0-1", "Node2").children(vec![
            TreeNode::new("0-1-0", "Child Node3"),
            TreeNode::new("0-1-1", "Child Node4"),
            TreeNode::new("0-1-2", "Child Node5"),
        ]),
    ]
}

fn placement_tree() -> Vec<TreeNode> {
    vec![TreeNode::new("parent 1", "parent 1").children(vec![
        TreeNode::new("parent 1-0", "parent 1-0").children(vec![
            TreeNode::new("leaf1", "leaf1"),
            TreeNode::new("leaf2", "leaf2"),
        ]),
        TreeNode::new("parent 1-1", "parent 1-1").children(vec![TreeNode::new("leaf3", "leaf3")]),
    ])]
}

pub fn doc_tree_select(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let loc = read_doc::<TreeSelectLocal>(cx, "tree-select");

    // 1. basic.tsx
    let d_basic = TreeSelect::new("ts-doc-main", basic_tree())
        .value(loc.basic_val.as_deref())
        .open(s.tree_sel_open)
        .placeholder("Please select")
        .allow_clear(true)
        .tree_default_expand_all(true)
        .searchable(true)
        .on_toggle(|st: &mut GalleryState| st.tree_sel_open = !st.tree_sel_open)
        .on_close(|st: &mut GalleryState, _| st.tree_sel_open = false)
        .on_clear(|st: &mut GalleryState, _| {
            st.tree_sel_val = None;
            mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                l.basic_val = None;
            });
        })
        .on_select(|st: &mut GalleryState, k, _| {
            st.tree_sel_val = Some(k.to_owned());
            mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                l.basic_val = Some(k.to_owned());
            });
        })
        .build(cx);

    // 2. multiple.tsx (+ maxCount)
    let multi_tree = vec![TreeNode::new("parent 1", "parent 1").children(vec![
        TreeNode::new("parent 1-0", "parent 1-0").children(vec![
            TreeNode::new("leaf1", "my leaf"),
            TreeNode::new("leaf2", "your leaf"),
        ]),
        TreeNode::new("parent 1-1", "parent 1-1").children(vec![TreeNode::new("sss", "sss")]),
    ])];
    let d_multi = TreeSelect::new("ts-doc-multi", multi_tree)
        .values(loc.multi_vals.clone())
        .tree_default_expand_all(true)
        .searchable(true)
        .allow_clear(true)
        .placeholder("Please select")
        .on_change_values(|st: &mut GalleryState, v, _| {
            mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                l.multi_vals = v;
            });
        })
        .build(cx);

    // 3. treeData.tsx
    let data_tree = vec![
        TreeNode::new("0-0", "Node1").children(vec![
            TreeNode::new("0-0-1", "Child Node1"),
            TreeNode::new("0-0-2", "Child Node2"),
        ]),
        TreeNode::new("0-1", "Node2"),
    ];
    let d_treedata = TreeSelect::new("ts-doc-treedata", data_tree)
        .value(loc.tree_data_val.as_deref())
        .placeholder("Please select")
        .tree_default_expand_all(true)
        .on_select(|st: &mut GalleryState, k, _| {
            mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                l.tree_data_val = Some(k.to_owned());
            });
        })
        .build(cx);

    // 4. checkable.tsx (+ treeLine)
    let d_check = TreeSelect::new("ts-doc-checkable", checkable_tree())
        .values(loc.check_vals.clone())
        .tree_checkable(true)
        .tree_line(true)
        .show_checked_strategy(TreeSelectCheckedStrategy::ShowParent)
        .tree_default_expand_all(true)
        .placeholder("Please select")
        .on_change_values(|st: &mut GalleryState, v, _| {
            mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                l.check_vals = v;
            });
        })
        .build(cx);

    // 5. async.tsx
    let mut simple_nodes = vec![
        TreeSelectSimpleNode::new("1", None::<&str>, "1", "Expand to load").is_leaf(false),
        TreeSelectSimpleNode::new("2", None::<&str>, "2", "Expand to load").is_leaf(false),
        TreeSelectSimpleNode::new("3", None::<&str>, "3", "Tree Node").is_leaf(true),
    ];
    if loc.async_children_loaded.contains(&"1".into()) {
        simple_nodes.push(TreeSelectSimpleNode::new("1-1", Some("1"), "1-1", "Tree Node").is_leaf(true));
        simple_nodes.push(TreeSelectSimpleNode::new("1-2", Some("1"), "1-2", "Tree Node").is_leaf(true));
    }
    let d_async = TreeSelect::from_simple("ts-doc-async", simple_nodes)
        .value(loc.async_val.as_deref())
        .placeholder("Please select")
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
        .build(cx);

    // 6. placement.tsx
    let plc_k = match loc.placement {
        Placement::TopRight => "TopRight",
        Placement::BottomLeft => "BottomLeft",
        Placement::BottomRight => "BottomRight",
        _ => "TopLeft",
    };
    let d_placement = col()
        .gap(16.0)
        .child(
            RadioGroup::new(
                "ts-doc-plc-rg",
                vec![
                    ChoiceOption::new("TopLeft", "topLeft"),
                    ChoiceOption::new("TopRight", "topRight"),
                    ChoiceOption::new("BottomLeft", "bottomLeft"),
                    ChoiceOption::new("BottomRight", "bottomRight"),
                ],
                plc_k,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                    l.placement = match v {
                        "TopRight" => Placement::TopRight,
                        "BottomLeft" => Placement::BottomLeft,
                        "BottomRight" => Placement::BottomRight,
                        _ => Placement::TopLeft,
                    }
                });
            })
            .build(cx),
        )
        .child(
            TreeSelect::new("ts-doc-plc-main", placement_tree())
                .width(120.0)
                .placeholder("Please select")
                .placement(loc.placement)
                .popup_match_select_width(PopupMatchWidth::Fixed(300.0))
                .allow_clear(true)
                .tree_default_expand_all(true)
                .build(cx),
        );

    // 7. variant.tsx
    let d_variants = col()
        .w_full()
        .gap(16.0)
        .child(TreeSelect::new("ts-doc-v-borderless", basic_tree()).placeholder("Please select").tree_default_expand_all(true).variant(Variant::Borderless).build(cx))
        .child(TreeSelect::new("ts-doc-v-fill", basic_tree()).placeholder("Please select").tree_default_expand_all(true).variant(Variant::Filled).build(cx))
        .child(TreeSelect::new("ts-doc-v-out", basic_tree()).placeholder("Please select").tree_default_expand_all(true).variant(Variant::Outlined).build(cx))
        .child(TreeSelect::new("ts-doc-v-under", basic_tree()).placeholder("Please select").tree_default_expand_all(true).variant(Variant::Underlined).build(cx));

    // 8. status.tsx
    let d_status = col()
        .w_full()
        .gap(8.0)
        .child(TreeSelect::new("ts-doc-err", basic_tree()).status(ValidateStatus::Error).placeholder("Error").tree_default_expand_all(true).build(cx))
        .child(TreeSelect::new("ts-doc-warn", basic_tree()).status(ValidateStatus::Warning).multiple(true).placeholder("Warning multiple").tree_default_expand_all(true).build(cx));

    // 9. suffix.tsx
    let d_suffix = col()
        .w_full()
        .gap(16.0)
        .child(
            TreeSelect::new("ts-doc-suf-1", placement_tree())
                .value(loc.suffix_val.as_deref())
                .suffix_icon(&icons::SMILE)
                .placeholder("Please select")
                .allow_clear(true)
                .tree_default_expand_all(true)
                .on_select(|st: &mut GalleryState, k, _| {
                    mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                        l.suffix_val = Some(k.to_owned());
                    });
                })
                .build(cx),
        )
        .child(
            TreeSelect::new("ts-doc-suf-2", placement_tree())
                .value(loc.suffix_val.as_deref())
                .prefix("Prefix")
                .placeholder("Please select")
                .allow_clear(true)
                .tree_default_expand_all(true)
                .on_select(|st: &mut GalleryState, k, _| {
                    mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| {
                        l.suffix_val = Some(k.to_owned());
                    });
                })
                .build(cx),
        );

    // 10. strategy & maxCount rules
    let d_strategy = col()
        .w_full()
        .gap(10.0)
        .child(
            TreeSelect::new("ts-doc-strat-p", checkable_tree())
                .values(loc.strat_parent.clone())
                .tree_checkable(true)
                .show_checked_strategy(TreeSelectCheckedStrategy::ShowParent)
                .max_count(1)
                .tree_default_expand_all(true)
                .on_change_values(|st: &mut GalleryState, v, _| {
                    mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| l.strat_parent = v);
                })
                .build(cx),
        )
        .child(
            TreeSelect::new("ts-doc-strat-a", checkable_tree())
                .values(loc.strat_all.clone())
                .tree_checkable(true)
                .show_checked_strategy(TreeSelectCheckedStrategy::ShowAll)
                .max_count(1)
                .tree_default_expand_all(true)
                .on_change_values(|st: &mut GalleryState, v, _| {
                    mutate_doc::<TreeSelectLocal>(st, "tree-select", "tree-select", |l| l.strat_all = v);
                })
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("ts-basic", "基本用法与搜索", "在下拉浮层中内嵌可展开/折叠的树结构，支持搜索过滤、键盘方向键展开与 Escape 关闭。", "TreeSelect::new(\"ts\", tree).allow_clear(true).searchable(true).build(cx)", d_basic),
            CodeBoxSpec::new("ts-multi", "多选与最大选中数量", "支持多选标签胶囊、内置树过滤以及 `max_count` 数量上限。", "TreeSelect::new(\"ts-m\", tree).values(vals).allow_clear(true).build(cx)", d_multi).ribbon("5.23+"),
            CodeBoxSpec::new("ts-treedata", "从数据直接生成 (treeData)", "通过多层 `TreeNode` 数据源生成树选择器。", "TreeSelect::new(\"ts-td\", tree).tree_default_expand_all(true).build(cx)", d_treedata),
            CodeBoxSpec::new("ts-checkable", "可勾选与线性样式", "`tree_checkable(true)` 启用父子级联复选框；`tree_line(true)` 展示连接引导线。", "TreeSelect::new(\"ts-chk\", tree).tree_checkable(true).build(cx)", d_check),
            CodeBoxSpec::new("ts-async", "异步加载与简化模式 (from_simple / on_load_data)", "使用 `TreeSelect::from_simple` 平铺树数据与 `on_load_data` 展开节点按需异步加载子级。", "TreeSelect::from_simple(\"ts-async\", simple).on_load_data(...).build(cx)", d_async),
            CodeBoxSpec::new("ts-placement", "弹出位置 (placement)", "通过 `placement` 切换 TopLeft / TopRight / BottomLeft / BottomRight 弹出方向与滑入动效。", "TreeSelect::new(\"ts-plc\", tree).placement(Placement::TopLeft).build(cx)", d_placement),
            CodeBoxSpec::new("ts-variants", "形态变体", "支持 Borderless / Filled / Outlined / Underlined 四种 Ant Design v6 形态。", "TreeSelect::new(\"ts-v\", tree).variant(Variant::Filled).build(cx)", d_variants).ribbon("5.13+"),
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
