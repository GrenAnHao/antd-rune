//! Standalone Ant Design v6.7.3 documentation page for `Transfer`
//! (existing demos + all 6 official mapped demos: advanced, custom-item, actions, large-data,
//! table-transfer, tree-transfer).

use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TransferDocLocal {
    basic_dis: bool,
    adv_state: TransferState,
    custom_state: TransferState,
    actions_state: TransferState,
    actions_loading_r: bool,
    large_one_way: bool,
    large_state: TransferState,
    table_state: TransferState,
    table_disabled: bool,
    table_search: bool,
    tree_state: TransferState,
}

impl Default for TransferDocLocal {
    fn default() -> Self {
        let even_targets = |n: usize| -> Vec<String> {
            (0..n).filter(|i| i % 2 == 0).map(|i| i.to_string()).collect()
        };
        Self {
            basic_dis: false,
            adv_state: TransferState {
                target_keys: even_targets(12),
                ..Default::default()
            },
            custom_state: TransferState {
                target_keys: even_targets(10),
                ..Default::default()
            },
            actions_state: TransferState {
                target_keys: vec!["11".into(), "12".into(), "13".into()],
                ..Default::default()
            },
            actions_loading_r: false,
            large_one_way: false,
            large_state: TransferState {
                target_keys: (0..2000).filter(|i| i % 2 == 0).map(|i| i.to_string()).collect(),
                ..Default::default()
            },
            table_state: TransferState {
                target_keys: vec!["0".into(), "3".into(), "6".into()],
                ..Default::default()
            },
            table_disabled: false,
            table_search: true,
            tree_state: TransferState::default(),
        }
    }
}

pub fn doc_transfer(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = read_doc::<TransferDocLocal>(cx, "transfer");

    // 1. Existing tr-basic
    let basic_items: Vec<TransferItem> = (1..=6)
        .map(|i| {
            TransferItem::new(i.to_string(), format!("Content {i}"))
                .disabled(i % 3 == 0)
        })
        .collect();
    let d_basic = col()
        .w_full()
        .gap(12.0)
        .child(
            Transfer::new("tr-doc-main", basic_items.clone())
                .titles("Source", "Target")
                .disabled(loc.basic_dis)
                .on_toggle_item(|st: &mut GalleryState, right, k, _| {
                    if right {
                        st.transfer.toggle_right(k);
                    } else {
                        st.transfer.toggle_left(k);
                    }
                })
                .on_toggle_all(|st: &mut GalleryState, right, _| {
                    if right {
                        let rk = st.transfer.target_keys.clone();
                        st.transfer.toggle_all_right(&rk);
                    } else {
                        let lk: Vec<String> = (1..=6)
                            .filter(|i| i % 3 != 0)
                            .map(|i| i.to_string())
                            .filter(|k| !st.transfer.target_keys.contains(k))
                            .collect();
                        st.transfer.toggle_all_left(&lk);
                    }
                })
                .on_move(|st: &mut GalleryState, to_right, _| {
                    if to_right {
                        st.transfer.move_to_right();
                    } else {
                        st.transfer.move_to_left();
                    }
                })
                .build(&s.transfer, cx),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("tr-dis-sw", loc.basic_dis)
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                                l.basic_dis = !l.basic_dis;
                            });
                        })
                        .build(cx),
                )
                .child(
                    text("disabled")
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary),
                ),
        );

    // 2. Existing tr-search
    let search_items: Vec<TransferItem> = vec![
        TransferItem::new("s1", "Button"),
        TransferItem::new("s2", "Select"),
        TransferItem::new("s3", "Table"),
        TransferItem::new("s4", "Transfer"),
        TransferItem::new("s5", "DatePicker"),
    ];
    let d_search = Transfer::new("tr-doc-search", search_items)
        .titles("Available", "Selected")
        .operations("to right", "to left")
        .show_search(true)
        .build(&TransferState::default(), cx);

    // 3. Existing tr-oneway
    let oneway_items: Vec<TransferItem> = vec![
        TransferItem::new("ow1", "Alert"),
        TransferItem::new("ow2", "Drawer"),
        TransferItem::new("ow3", "Modal"),
        TransferItem::new("ow4", "Notification"),
        TransferItem::new("ow5", "Popconfirm").disabled(true),
    ];
    let d_oneway = Transfer::new("tr-doc-oneway", oneway_items)
        .titles("Components", "Pinned")
        .one_way(true)
        .build(
            &TransferState {
                target_keys: vec!["ow1".into(), "ow3".into()],
                ..Default::default()
            },
            cx,
        );

    // 4. Existing tr-status
    let d_status = row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .child(
            Transfer::new("tr-doc-err", basic_items.clone())
                .list_size(176.0, 170.0)
                .status(ValidateStatus::Error)
                .build(&TransferState::default(), cx),
        )
        .child(
            Transfer::new("tr-doc-warn", basic_items)
                .list_size(176.0, 170.0)
                .status(ValidateStatus::Warning)
                .show_search(true)
                .build(&TransferState::default(), cx),
        );

    // 5. tr-advanced (showSearch + custom operations + footer_render)
    let adv_items: Vec<TransferItem> = (0..12)
        .map(|i| {
            TransferItem::new(i.to_string(), format!("content{}", i + 1))
                .description(format!("description of content{}", i + 1))
        })
        .collect();
    let d_advanced = Transfer::new("tr-doc-adv", adv_items)
        .show_search(true)
        .list_size(240.0, 260.0)
        .operations("to right", "to left")
        .item_render(|item, cx| {
            text(format!(
                "{} - {}",
                item.title,
                item.description.as_deref().unwrap_or("")
            ))
            .font(cx.theme().font_sm())
            .color(cx.theme().color_text)
            .truncate()
        })
        .footer_render(|is_right, cx| {
            let lbl = if is_right {
                "Right button reload"
            } else {
                "Left button reload"
            };
            row()
                .w_full()
                .padding(8.0)
                .children(is_right.then(|| rune::el().grow(1.0)))
                .child(
                    Button::new(lbl)
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| {
                            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                                l.adv_state = TransferDocLocal::default().adv_state;
                            });
                        })
                        .build(cx),
                )
        })
        .on_toggle_item(|st: &mut GalleryState, r, k, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if r {
                    l.adv_state.toggle_right(k);
                } else {
                    l.adv_state.toggle_left(k);
                }
            });
        })
        .on_move(|st: &mut GalleryState, to_r, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if to_r {
                    l.adv_state.move_to_right();
                } else {
                    l.adv_state.move_to_left();
                }
            });
        })
        .build(&loc.adv_state, cx);

    // 6. tr-custom-item
    let custom_items: Vec<TransferItem> = (0..10)
        .map(|i| {
            TransferItem::new(i.to_string(), format!("content{}", i + 1))
                .description(format!("desc {}", i + 1))
        })
        .collect();
    let d_custom = Transfer::new("tr-doc-custom", custom_items)
        .list_size(250.0, 230.0)
        .item_render(|item, cx| {
            row()
                .gap(6.0)
                .center_y()
                .child(
                    text(item.title.clone())
                        .font(cx.theme().font_strong())
                        .color(cx.theme().primary.base),
                )
                .child(
                    text(format!("- {}", item.description.as_deref().unwrap_or("")))
                        .font(cx.theme().font_sm())
                        .color(cx.theme().color_text_tertiary)
                        .truncate(),
                )
        })
        .build(&loc.custom_state, cx);

    // 7. tr-actions (custom action icons + loading)
    let act_items: Vec<TransferItem> = (0..16)
        .map(|i| TransferItem::new(i.to_string(), format!("Content {}", i + 1)))
        .collect();
    let d_actions = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("tr-act-load", loc.actions_loading_r)
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                                l.actions_loading_r = !l.actions_loading_r;
                            });
                        })
                        .build(cx),
                )
                .child(text("Simulate Loading").font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            Transfer::new("tr-doc-actions", act_items)
                .operations("Move To Right", "Move To Left")
                .operation_icons(&icons::DOUBLE_RIGHT, &icons::DOUBLE_LEFT)
                .operation_loading(loc.actions_loading_r, false)
                .on_toggle_item(|st: &mut GalleryState, r, k, _| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        if r {
                            l.actions_state.toggle_right(k);
                        } else {
                            l.actions_state.toggle_left(k);
                        }
                    });
                })
                .on_move(|st: &mut GalleryState, to_r, _| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        if to_r {
                            l.actions_state.move_to_right();
                        } else {
                            l.actions_state.move_to_left();
                        }
                    });
                })
                .build(&loc.actions_state, cx),
        );

    // 8. tr-large-data (2000 items with pagination & oneWay toggle)
    let large_items: Vec<TransferItem> = (0..2000)
        .map(|i| TransferItem::new(i.to_string(), format!("content{}", i + 1)))
        .collect();
    let d_large = col()
        .w_full()
        .gap(10.0)
        .child(
            Transfer::new("tr-doc-large", large_items)
                .one_way(loc.large_one_way)
                .pagination(10)
                .list_size(230.0, 260.0)
                .on_toggle_item(|st: &mut GalleryState, r, k, _| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        if r {
                            l.large_state.toggle_right(k);
                        } else {
                            l.large_state.toggle_left(k);
                        }
                    });
                })
                .on_move(|st: &mut GalleryState, to_r, _| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        if to_r {
                            l.large_state.move_to_right();
                        } else {
                            l.large_state.move_to_left();
                        }
                    });
                })
                .on_remove_target(|st: &mut GalleryState, k, _| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        l.large_state.remove_from_right(k);
                    });
                })
                .build(&loc.large_state, cx),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("tr-large-ow", loc.large_one_way)
                        .on_change(|st: &mut GalleryState| {
                            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                                l.large_one_way = !l.large_one_way;
                            });
                        })
                        .build(cx),
                )
                .child(text("one way").font(theme.font_sm()).color(theme.color_text_secondary)),
        );

    // 9. tr-table-transfer
    let tags = ["cat", "dog", "bird"];
    let table_items: Vec<TransferItem> = (0..8)
        .map(|i| {
            TransferItem::new(i.to_string(), format!("content{}", i + 1))
                .description(format!("desc #{}", i + 1))
                .tag(tags[i % 3])
        })
        .collect();
    let left_cols = vec![
        TableColumn::text("title", "Name", ColumnWidth::Fixed(92.0), |r: &TransferItem| {
            r.title.clone()
        }),
        TableColumn::custom("tag", "Tag", ColumnWidth::Fixed(72.0), |r: &TransferItem, _, cx| {
            let tg = r.tag.as_deref().unwrap_or("-");
            Tag::new(tg.to_ascii_uppercase())
                .preset(PresetColor::Cyan)
                .build(cx)
        }),
        TableColumn::text("desc", "Description", ColumnWidth::Flex(1.0), |r: &TransferItem| {
            r.description.clone().unwrap_or_default()
        }),
    ];
    let right_cols = vec![TableColumn::text(
        "title",
        "Name",
        ColumnWidth::Flex(1.0),
        |r: &TransferItem| r.title.clone(),
    )];
    let d_table = col()
        .w_full()
        .gap(10.0)
        .child(
            TableTransfer::<GalleryState>::new(
                "tr-doc-table",
                table_items,
                left_cols,
                right_cols,
            )
            .list_width(330.0)
            .disabled(loc.table_disabled)
            .show_search(loc.table_search)
            .on_change(|st, next, _| {
                mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                    l.table_state = next.clone();
                });
            })
            .build(&loc.table_state, cx),
        )
        .child(
            row()
                .gap(16.0)
                .center_y()
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(
                            Switch::new("tr-tbl-dis", loc.table_disabled)
                                .label("disabled")
                                .on_change(|st: &mut GalleryState| {
                                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                                        l.table_disabled = !l.table_disabled;
                                    });
                                })
                                .build(cx),
                        )
                        .child(text("disabled").font(theme.font_sm()).color(theme.color_text_secondary)),
                )
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(
                            Switch::new("tr-tbl-srch", loc.table_search)
                                .label("showSearch")
                                .on_change(|st: &mut GalleryState| {
                                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                                        l.table_search = !l.table_search;
                                    });
                                })
                                .build(cx),
                        )
                        .child(text("showSearch").font(theme.font_sm()).color(theme.color_text_secondary)),
                ),
        );

    // 10. tr-tree-transfer
    let tree_nodes = vec![
        TreeNode::new("0-0", "0-0"),
        TreeNode::new("0-1", "0-1").children(vec![
            TreeNode::new("0-1-0", "0-1-0"),
            TreeNode::new("0-1-1", "0-1-1"),
        ]),
        TreeNode::new("0-2", "0-2"),
        TreeNode::new("0-3", "0-3"),
    ];
    let d_tree = TreeTransfer::<GalleryState>::new("tr-doc-tree", tree_nodes)
        .titles("Source Tree", "Target List")
        .on_change(|st, next, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                l.tree_state = next.clone();
            });
        })
        .build(&loc.tree_state, cx);

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("tr-basic", "基本用法与禁用切换", "40px 头部含三态全选、下拉选框与条目计数。", "Transfer::new(\"tr\", items).titles(\"Source\", \"Target\").build(&state, cx)", d_basic),
            CodeBoxSpec::new("tr-oneway", "单向样式 (oneWay)", "仅保留向右穿梭按钮，目标栏每行直接提供删除图标。", "Transfer::new(\"tr-ow\", items).one_way(true).build(&state, cx)", d_oneway),
            CodeBoxSpec::new("tr-search", "带搜索框", "开启 show_search(true) 过滤左右双栏条目。", "Transfer::new(\"tr-s\", items).show_search(true).build(&state, cx)", d_search).ribbon("6.0+"),
            CodeBoxSpec::new("tr-advanced", "高级用法 (自定义列表尺寸、按钮与底部操作栏)", "结合 item_render 与 footer_render 打造自定义双栏面板。", "Transfer::new(...).show_search(true).item_render(...).footer_render(...).build(&state, cx)", d_advanced),
            CodeBoxSpec::new("tr-custom-item", "自定义渲染行数据 (Custom Item)", "按自定义格式高亮显示每行标题与描述。", "Transfer::new(...).item_render(|item, cx| ...).build(&state, cx)", d_custom),
            CodeBoxSpec::new("tr-actions", "自定义操作按钮 (Actions)", "自定义左右穿梭按钮文案、DoubleRight/DoubleLeft 图标与加载状态。", "Transfer::new(...).operation_icons(...).operation_loading(...).build(&state, cx)", d_actions),
            CodeBoxSpec::new("tr-large-data", "大数据分页 (Large Data 2000)", "2,000 条数据自动分页切片渲染，保证零节点膨胀。", "Transfer::new(...).pagination(10).build(&state, cx)", d_large),
            CodeBoxSpec::new("tr-table-transfer", "表格穿梭框 (TableTransfer)", "左右面板内嵌可多选小型 Table<TransferItem> 表格。", "TableTransfer::<S>::new(\"tr-tbl\", items, left_cols, right_cols).build(&state, cx)", d_table),
            CodeBoxSpec::new("tr-tree-transfer", "树穿梭框 (TreeTransfer)", "左侧面板内嵌可勾选树结构 Tree 并同步穿梭状态。", "TreeTransfer::<S>::new(\"tr-tree\", nodes).build(&state, cx)", d_tree),
            CodeBoxSpec::new("tr-status", "自定义状态", "支持 Error / Warning 校验状态边框。", "Transfer::new(\"tr-err\", items).status(ValidateStatus::Error).build(&state, cx)", d_status),
        ],
        vec![
            ApiRow::new("pagination", "启用分页及其每页条数", "Option<usize>", "None"),
            ApiRow::new("virtual_scroll", "在未分页模式启用可视窗口裁剪", "bool", "false"),
            ApiRow::new("item_render / footer_render", "自定义条目与面板底部渲染回调", "Fn", "None"),
            ApiRow::new("TableTransfer / TreeTransfer", "分别以 Table / Tree 渲染穿梭面板", "组件类型", "-"),
            ApiRow::new("parts", "子部件扩展插槽 (TransferPart)", "PartModifiers<TransferPart>", "默认空"),
        ],
        vec![
            TokenRow::new("colorPrimaryBg", "选中行背景色", "Color", "#e6f4ff"),
            TokenRow::new("colorBorder", "双栏容器与搜索框边框色", "Color", "#d9d9d9"),
        ],
    )
}
