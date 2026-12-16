//! Dedicated Official Ant Design v6.7.3 `Tree 树形控件` documentation page
//! covering all 12 official demos (`basic`, `basic-controlled`, `draggable`, `dynamic`,
//! `search`, `line`, `customized-icon`, `directory`, `switcher-icon`, `virtual-scroll`,
//! `scroll-to`, `block-node`).

use antd_rune::data_display::tree::{
    DirectoryTree, Tree, TreeDropInfo, TreeExpandAction, TreeNode, TreeScrollAlign,
    insert_tree_node_children, toggle_tree_node_checked,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, Key, KeyHandler, TxHandler, col, icon, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TreeDocLocal {
    ctrl_expanded: Vec<String>,
    ctrl_checked: Vec<String>,
    ctrl_selected: Vec<String>,
    drag_nodes: Vec<TreeNode>,
    drag_expanded: Vec<String>,
    dynamic_nodes: Vec<TreeNode>,
    dynamic_expanded: Vec<String>,
    search_query: String,
    search_expanded: Vec<String>,
    show_line: bool,
    show_leaf_icon: bool,
    show_icon: bool,
    block_node: bool,
    scroll_target: (String, u64),
}

impl Default for TreeDocLocal {
    fn default() -> Self {
        let drag_nodes = vec![
            TreeNode::new("0-0", "0-0").children(vec![
                TreeNode::new("0-0-0", "0-0-0").children(vec![
                    TreeNode::new("0-0-0-0", "0-0-0-0"),
                    TreeNode::new("0-0-0-1", "0-0-0-1"),
                ]),
                TreeNode::new("0-0-1", "0-0-1").children(vec![
                    TreeNode::new("0-0-1-0", "0-0-1-0"),
                ]),
            ]),
            TreeNode::new("0-1", "0-1").children(vec![
                TreeNode::new("0-1-0", "0-1-0"),
                TreeNode::new("0-1-1", "0-1-1"),
            ]),
        ];
        let dynamic_nodes = vec![
            TreeNode::new("dyn-0", "Expand to load").is_leaf(false),
            TreeNode::new("dyn-1", "Expand to load 2").is_leaf(false),
            TreeNode::new("dyn-2", "Tree Node (leaf)").is_leaf(true),
        ];
        Self {
            ctrl_expanded: vec!["0-0".into(), "0-0-0".into(), "0-0-1".into()],
            ctrl_checked: vec!["0-0-0".into()],
            ctrl_selected: Vec::new(),
            drag_nodes,
            drag_expanded: vec!["0-0".into(), "0-1".into()],
            dynamic_nodes,
            dynamic_expanded: Vec::new(),
            search_query: String::new(),
            search_expanded: vec!["0-0".into()],
            show_line: true,
            show_leaf_icon: true,
            show_icon: false,
            block_node: true,
            scroll_target: ("v-0".into(), 0),
        }
    }
}

fn base_sample_nodes() -> Vec<TreeNode> {
    vec![TreeNode::new("0-0", "parent 1").children(vec![
        TreeNode::new("0-0-0", "parent 1-0")
            .disabled(true)
            .children(vec![
                TreeNode::new("0-0-0-0", "leaf").disable_checkbox(true),
                TreeNode::new("0-0-0-1", "leaf 2"),
            ]),
        TreeNode::new("0-0-1", "parent 1-1").children(vec![TreeNode::new("0-0-1-0", "sss")]),
    ])]
}

fn labeled_sw(sw: El, label: &str, theme: &AntTheme) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(sw)
        .child(text(label).font(theme.font_sm()).color(theme.color_text_secondary))
}

/// Entrypoint routed from `docs/mod.rs`.
pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_tree(meta, s, cx)
}

#[allow(clippy::too_many_lines)]
pub fn doc_tree(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: TreeDocLocal = read_doc(cx, "state");

    // 1. basic
    let d_basic = Tree::new("tree-doc-basic", base_sample_nodes())
        .checkable(true)
        .expanded(vec!["0-0".into(), "0-0-0".into(), "0-0-1".into()])
        .selected("0-0-0-1")
        .checked(vec!["0-0-1-0".into()])
        .build(cx);

    // 2. basic-controlled
    let ctrl_nodes = vec![
        TreeNode::new("0-0", "0-0").children(vec![
            TreeNode::new("0-0-0", "0-0-0").children(vec![
                TreeNode::new("0-0-0-0", "0-0-0-0"),
                TreeNode::new("0-0-0-1", "0-0-0-1"),
            ]),
            TreeNode::new("0-0-1", "0-0-1").children(vec![
                TreeNode::new("0-0-1-0", "0-0-1-0"),
                TreeNode::new("0-0-1-1", "0-0-1-1"),
            ]),
        ]),
        TreeNode::new("0-1", "0-1").children(vec![TreeNode::new("0-1-0-0", "0-1-0-0")]),
    ];
    let ctrl_nodes_chk = ctrl_nodes.clone();
    let d_controlled = Tree::new("tree-doc-ctrl", ctrl_nodes)
        .checkable(true)
        .expanded(st.ctrl_expanded.clone())
        .checked(st.ctrl_checked.clone())
        .selected_keys(st.ctrl_selected.clone())
        .on_expand(|g: &mut GalleryState, k, _| {
            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                if let Some(p) = d.ctrl_expanded.iter().position(|x| x == k) {
                    d.ctrl_expanded.remove(p);
                } else {
                    d.ctrl_expanded.push(k.to_owned());
                }
            });
        })
        .on_check(move |g: &mut GalleryState, k, _| {
            let ns = ctrl_nodes_chk.clone();
            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                toggle_tree_node_checked(&ns, k, &mut d.ctrl_checked);
            });
        })
        .on_select(|g: &mut GalleryState, k, _| {
            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                d.ctrl_selected = vec![k.to_owned()];
            });
        })
        .build(cx);

    // 3. draggable
    let d_draggable = Tree::new("tree-doc-drag", st.drag_nodes.clone())
        .draggable(true)
        .block_node(true)
        .expanded(st.drag_expanded.clone())
        .on_expand(|g: &mut GalleryState, k, _| {
            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                if let Some(p) = d.drag_expanded.iter().position(|x| x == k) {
                    d.drag_expanded.remove(p);
                } else {
                    d.drag_expanded.push(k.to_owned());
                }
            });
        })
        .on_drop(|g: &mut GalleryState, info: &TreeDropInfo| {
            let next = info.nodes.clone();
            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                d.drag_nodes = next;
            });
        })
        .build(cx);

    // 4. dynamic (loadData)
    let d_dynamic = Tree::new("tree-doc-dyn", st.dynamic_nodes.clone())
        .expanded(st.dynamic_expanded.clone())
        .on_expand(|g: &mut GalleryState, k, _| {
            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                if let Some(p) = d.dynamic_expanded.iter().position(|x| x == k) {
                    d.dynamic_expanded.remove(p);
                } else {
                    d.dynamic_expanded.push(k.to_owned());
                }
            });
        })
        .on_load_data(|g: &mut GalleryState, k| {
            let pk = k.to_owned();
            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                let kids = vec![
                    TreeNode::new(format!("{pk}-0"), format!("{pk} Child A")).is_leaf(false),
                    TreeNode::new(format!("{pk}-1"), format!("{pk} Child B")).is_leaf(true),
                ];
                insert_tree_node_children(&mut d.dynamic_nodes, &pk, kids);
            });
        })
        .build(cx);

    // 5. search
    let search_nodes = vec![
        TreeNode::new("0-0", "0-0").children(vec![
            TreeNode::new("0-0-0", "0-0-0").children(vec![
                TreeNode::new("0-0-0-0", "0-0-0-0"),
                TreeNode::new("0-0-0-1", "0-0-0-1"),
                TreeNode::new("0-0-0-2", "0-0-0-2"),
            ]),
            TreeNode::new("0-0-1", "0-0-1").children(vec![
                TreeNode::new("0-0-1-0", "0-0-1-0"),
                TreeNode::new("0-0-1-1", "0-0-1-1"),
                TreeNode::new("0-0-1-2", "0-0-1-2"),
            ]),
            TreeNode::new("0-0-2", "0-0-2"),
        ]),
        TreeNode::new("0-1", "0-1").children(vec![
            TreeNode::new("0-1-0", "0-1-0").children(vec![
                TreeNode::new("0-1-0-0", "0-1-0-0"),
                TreeNode::new("0-1-0-1", "0-1-0-1"),
            ]),
            TreeNode::new("0-1-1", "0-1-1"),
        ]),
        TreeNode::new("0-2", "0-2"),
    ];
    let q_now = st.search_query.clone();
    let d_search = col()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    row()
                        .key("tree-doc-search-in")
                        .w(220.0)
                        .h(30.0)
                        .px(8.0)
                        .gap(6.0)
                        .center_y()
                        .radius(theme.border_radius_sm)
                        .fill(theme.color_bg_container)
                        .border(1.0, theme.color_border)
                        .focusable(true)
                        .keyboard_focus_only()
                        .cursor(Cursor::Text)
                        .child(icon(&icons::SEARCH, 12.0).color(theme.color_text_tertiary))
                        .child(
                            text(if q_now.is_empty() {
                                "Search tree...".to_owned()
                            } else {
                                q_now.clone()
                            })
                            .font(theme.font_sm())
                            .color(if q_now.is_empty() {
                                theme.color_text_placeholder
                            } else {
                                theme.color_text
                            })
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate(),
                        )
                        .on_press(TxHandler::from_erased(|_, tx| {
                            tx.focus("tree-doc-search-in", true);
                        }))
                        .on_key_handler(KeyHandler::from_erased(|s, ev, _| {
                            let g = s.downcast::<GalleryState>();
                            match &ev.key {
                                Key::Text(t) => {
                                    let add = t.clone();
                                    mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                                        d.search_query.push_str(&add);
                                    });
                                    true
                                }
                                Key::Backspace => {
                                    mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                                        d.search_query.pop();
                                    });
                                    true
                                }
                                _ => false,
                            }
                        })),
                )
                .child(
                    Button::new("0-0")
                        .key("tree-doc-search-preset")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                                d.search_query = "0-0".into();
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            Tree::new("tree-doc-search", search_nodes)
                .expanded(st.search_expanded.clone())
                .search_value(st.search_query.clone())
                .auto_expand_parent(true)
                .build(cx),
        );

    // 6. line
    let line_nodes = vec![TreeNode::new("ln-0", "parent 1").icon(&icons::SMILE).children(vec![
        TreeNode::new("ln-0-0", "parent 1-0").icon(&icons::CROWN).children(vec![
            TreeNode::new("ln-0-0-0", "leaf 1-0-0").icon(&icons::FILE_TEXT),
            TreeNode::new("ln-0-0-1", "leaf 1-0-1").icon(&icons::FILE_TEXT),
        ]),
        TreeNode::new("ln-0-1", "parent 1-1").icon(&icons::FOLDER).children(vec![
            TreeNode::new("ln-0-1-0", "leaf 1-1-0").icon(&icons::FILE_TEXT),
        ]),
    ])];
    let d_line = col()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(labeled_sw(
                    Switch::new("td-line-sw", st.show_line)
                        .label("showLine")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| d.show_line = !d.show_line);
                        })
                        .build(cx),
                    "showLine",
                    theme,
                ))
                .child(labeled_sw(
                    Switch::new("td-leaf-sw", st.show_leaf_icon)
                        .label("showLeafIcon")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| d.show_leaf_icon = !d.show_leaf_icon);
                        })
                        .build(cx),
                    "showLeafIcon",
                    theme,
                ))
                .child(labeled_sw(
                    Switch::new("td-icon-sw", st.show_icon)
                        .label("showIcon")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| d.show_icon = !d.show_icon);
                        })
                        .build(cx),
                    "showIcon",
                    theme,
                )),
        )
        .child(
            Tree::new("tree-doc-line", line_nodes)
                .show_line(st.show_line)
                .show_leaf_icon(st.show_leaf_icon)
                .show_icon(st.show_icon)
                .block_node(false)
                .expanded(vec!["ln-0".into(), "ln-0-0".into(), "ln-0-1".into()])
                .build(cx),
        );

    // 7. customized-icon
    let custom_nodes = vec![TreeNode::new("ci-0", "parent 1").children(vec![
        TreeNode::new("ci-0-0", "leaf (Smile)").icon(&icons::SMILE),
        TreeNode::new("ci-0-1", "leaf (Heart)").icon(&icons::HEART),
    ])];
    let d_custom_icon = Tree::new("tree-doc-custom-ic", custom_nodes)
        .show_icon(true)
        .expanded(vec!["ci-0".into()])
        .selected("ci-0-0")
        .node_icon_fn(|selected, _expanded, cx| {
            let c = if selected {
                cx.theme().primary.base
            } else {
                cx.theme().color_text_secondary
            };
            icon(&icons::FROWN, 14.0).color(c)
        })
        .build(cx);

    // 8. directory
    let dir_nodes = vec![TreeNode::new("dir-0", "crates").children(vec![
        TreeNode::new("dir-0-0", "antd-rune").children(vec![
            TreeNode::new("dir-0-0-0", "tree.rs"),
            TreeNode::new("dir-0-0-1", "table.rs"),
        ]),
        TreeNode::new("dir-0-1", "antd-gallery").children(vec![TreeNode::new("dir-0-1-0", "main.rs")]),
    ])];
    let d_directory = DirectoryTree::new("tree-doc-dir", dir_nodes)
        .multiple(true)
        .expand_action(TreeExpandAction::Click)
        .expanded(vec!["dir-0".into(), "dir-0-0".into()])
        .selected("dir-0-0-0")
        .build(cx);

    // 9. switcher-icon
    let sw_nodes = vec![TreeNode::new("sw-0", "parent 1").children(vec![
        TreeNode::new("sw-0-0", "parent 1-0")
            .switcher_icon(&icons::DOWN)
            .children(vec![TreeNode::new("sw-0-0-0", "leaf")]),
    ])];
    let d_switcher = Tree::new("tree-doc-switcher", sw_nodes)
        .switcher_icon(&icons::DOWN)
        .expanded(vec!["sw-0".into(), "sw-0-0".into()])
        .build(cx);

    // 10 & 11. virtual-scroll + scroll-to
    let big_nodes: Vec<TreeNode> = (0..120)
        .map(|i| {
            TreeNode::new(format!("v-{i}"), format!("Virtual Node {i}"))
                .children(vec![TreeNode::new(format!("v-{i}-0"), format!("Leaf {i}.0"))])
        })
        .collect();
    let d_virtual = Tree::new("tree-doc-virtual", big_nodes.clone())
        .virtual_scroll(200.0)
        .item_height(26.0)
        .build(cx);

    let d_scroll_to = col()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Scroll Top (v-0)")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                                let next = d.scroll_target.1 + 1;
                                d.scroll_target = ("v-0".into(), next);
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Scroll Mid (v-60)")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                                let next = d.scroll_target.1 + 1;
                                d.scroll_target = ("v-60".into(), next);
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Scroll End (v-119)")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| {
                                let next = d.scroll_target.1 + 1;
                                d.scroll_target = ("v-119".into(), next);
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            Tree::new("tree-doc-scroll-to", big_nodes)
                .virtual_scroll(180.0)
                .item_height(26.0)
                .scroll_to_req(st.scroll_target.0.clone(), TreeScrollAlign::Top, st.scroll_target.1)
                .build(cx),
        );

    // 12. block-node
    let d_block = col()
        .gap(8.0)
        .child(labeled_sw(
            Switch::new("td-blk-sw", st.block_node)
                .label("blockNode")
                .on_change(|g: &mut GalleryState| {
                    mutate_doc::<TreeDocLocal>(g, "tree", "state", |d| d.block_node = !d.block_node);
                })
                .build(cx),
            "blockNode",
            theme,
        ))
        .child(
            Tree::new("tree-doc-block", base_sample_nodes())
                .block_node(st.block_node)
                .expanded(vec!["0-0".into(), "0-0-0".into()])
                .selected("0-0-0-1")
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tree-basic", "基本用法 (basic)", "最简单的树形控件，支持禁用节点、默认展开与三态勾选。", "Tree::new(\"t\", nodes).checkable(true).build(cx)", d_basic),
            CodeBoxSpec::new("tree-basic-controlled", "受控操作示例 (basic-controlled)", "受控展开、勾选、选中同步。", "Tree::new(\"t\", nodes).expanded(exp).checked(chk).on_check(...).build(cx)", d_controlled),
            CodeBoxSpec::new("tree-draggable", "拖动示例 (draggable)", "支持前/内/后放置指示器、子孙环检测与 Escape 回滚。", "Tree::new(\"t\", nodes).draggable(true).on_drop(...).build(cx)", d_draggable),
            CodeBoxSpec::new("tree-dynamic", "异步数据加载 (dynamic)", "点击未加载分支节点触发 on_load_data 懒加载子节点。", "Tree::new(\"t\", nodes).on_load_data(...).build(cx)", d_dynamic),
            CodeBoxSpec::new("tree-search", "可搜索 (search)", "关键字高亮匹配子串并自动展开匹配祖先路径。", "Tree::new(\"t\", nodes).search_value(q).auto_expand_parent(true).build(cx)", d_search),
            CodeBoxSpec::new("tree-line", "连接线 (line)", "切换 showLine / showLeafIcon / showIcon 显示层级连接线。", "Tree::new(\"t\", nodes).show_line(true).build(cx)", d_line),
            CodeBoxSpec::new("tree-customized-icon", "自定义图标 (customized-icon)", "按节点展开/选中状态动态定制图标。", "Tree::new(\"t\", nodes).node_icon_fn(...).build(cx)", d_custom_icon),
            CodeBoxSpec::new("tree-directory", "目录树 (directory)", "DirectoryTree 自带文件夹/文件图标与整行高亮选中。", "DirectoryTree::new(\"t\", nodes).build(cx)", d_directory),
            CodeBoxSpec::new("tree-switcher-icon", "自定义展开/折叠图标 (switcher-icon)", "自定义树级与节点级切换图标。", "Tree::new(\"t\", nodes).switcher_icon(&icons::DOWN).build(cx)", d_switcher),
            CodeBoxSpec::new("tree-virtual-scroll", "虚拟滚动 (virtual-scroll)", "基于 virtual_rows_erased 渲染百级以上节点，保持受控挂载预算。", "Tree::new(\"t\", nodes).virtual_scroll(200.0).build(cx)", d_virtual),
            CodeBoxSpec::new("tree-scroll-to", "滚动到指定节点 (scroll-to)", "通过 scroll_to_req / Tree::scroll_to_tx 精准定位任意节点。", "Tree::new(\"t\", nodes).virtual_scroll(180.0).scroll_to(\"v-60\").build(cx)", d_scroll_to),
            CodeBoxSpec::new("tree-block-node", "占据一行 (block-node)", "控制节点是否占满整行宽度。", "Tree::new(\"t\", nodes).block_node(true).build(cx)", d_block),
        ],
        vec![
            ApiRow::new("checkable / check_strictly", "启用复选框 / 父子完全独立勾选", "bool", "false / false"),
            ApiRow::new("draggable / on_drop", "开启节点拖拽重排与放置回调（支持 Escape 回滚）", "bool / Fn", "false / None"),
            ApiRow::new("search_value / auto_expand_parent", "关键字子串高亮与自动展开父节点", "String / bool", "\"\" / true"),
            ApiRow::new("virtual_scroll / scroll_to_req", "虚拟滚动视口高度与编程跳转目标", "Option<f32> / (String, Align, u64)", "None"),
            ApiRow::new("on_load_data", "异步懒加载子节点回调", "Fn(&mut S, &str)", "None"),
        ],
        vec![
            TokenRow::new("indentSize", "节点缩进步进", "f32", "24.0"),
            TokenRow::new("nodeHoverBg / nodeSelectedBg", "节点悬停与选中底色", "Color", "colorFillTertiary / primary.bg"),
            TokenRow::new("directoryNodeSelectedBg", "目录树选中整行背景色", "Color", "colorPrimary"),
        ],
    )
}
