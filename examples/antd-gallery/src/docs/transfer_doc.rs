//! Standalone Ant Design v6.7.3 documentation page for `Transfer`
//! (covering all 10 official mapped demos: basic, oneWay, search, advanced, custom-item,
//! actions, large-data, table-transfer, tree-transfer, status).

use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct TransferDocLocal {
    basic_state: TransferState,
    oneway_state: TransferState,
    oneway_dis: bool,
    search_state: TransferState,
    adv_state: TransferState,
    custom_state: TransferState,
    actions_state: TransferState,
    large_one_way: bool,
    large_state: TransferState,
    table_state: TransferState,
    table_disabled: bool,
    tree_state: TransferState,
}

impl Default for TransferDocLocal {
    fn default() -> Self {
        let even_targets = |n: usize| -> Vec<String> {
            (0..n).filter(|i| i % 2 == 0).map(|i| i.to_string()).collect()
        };
        let gt_ten = |n: usize| -> Vec<String> {
            (0..n).filter(|i| *i > 10).map(|i| i.to_string()).collect()
        };
        Self {
            basic_state: TransferState {
                target_keys: gt_ten(20),
                ..Default::default()
            },
            oneway_state: TransferState {
                target_keys: (0..20).filter(|i| i % 3 > 1).map(|i| i.to_string()).collect(),
                ..Default::default()
            },
            oneway_dis: false,
            search_state: TransferState {
                target_keys: even_targets(20),
                ..Default::default()
            },
            adv_state: TransferState {
                target_keys: even_targets(20),
                ..Default::default()
            },
            custom_state: TransferState {
                target_keys: even_targets(20),
                ..Default::default()
            },
            actions_state: TransferState {
                target_keys: gt_ten(20),
                ..Default::default()
            },
            large_one_way: false,
            large_state: TransferState {
                target_keys: even_targets(2000),
                ..Default::default()
            },
            table_state: TransferState::default(),
            table_disabled: false,
            tree_state: TransferState::default(),
        }
    }
}

fn mock_items(n: usize, cap: bool, with_desc: bool) -> Vec<TransferItem> {
    (0..n)
        .map(|i| {
            let title = if cap {
                format!("Content {}", i + 1)
            } else {
                format!("content{}", i + 1)
            };
            let item = TransferItem::new(i.to_string(), title);
            if with_desc {
                item.description(format!("description of content{}", i + 1))
            } else {
                item
            }
        })
        .collect()
}

pub fn doc_transfer(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let loc = read_doc::<TransferDocLocal>(cx, "transfer");

    // 1. basic.tsx
    let d_basic = Transfer::new("tr-doc-main", mock_items(20, false, false))
        .titles("Source", "Target")
        .on_toggle_item(|st: &mut GalleryState, right, k, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if right {
                    l.basic_state.toggle_right(k);
                } else {
                    l.basic_state.toggle_left(k);
                }
            });
        })
        .on_toggle_all(|st: &mut GalleryState, right, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if right {
                    let rk = l.basic_state.target_keys.clone();
                    l.basic_state.toggle_all_right(&rk);
                } else {
                    let lk: Vec<String> = (0..20)
                        .map(|i| i.to_string())
                        .filter(|k| !l.basic_state.target_keys.contains(k))
                        .collect();
                    l.basic_state.toggle_all_left(&lk);
                }
            });
        })
        .on_move(|st: &mut GalleryState, to_right, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if to_right {
                    l.basic_state.move_to_right();
                } else {
                    l.basic_state.move_to_left();
                }
            });
        })
        .build(&loc.basic_state, cx);

    // 2. oneWay.tsx
    let oneway_items: Vec<TransferItem> = (0..20)
        .map(|i| {
            TransferItem::new(i.to_string(), format!("content{}", i + 1))
                .disabled(i % 3 < 1)
        })
        .collect();
    let d_oneway = col()
        .w_full()
        .gap(16.0)
        .child(
            Transfer::new("tr-doc-oneway", oneway_items)
                .titles("Source", "Target")
                .disabled(loc.oneway_dis)
                .one_way(true)
                .on_toggle_item(|st: &mut GalleryState, r, k, _| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        if r {
                            l.oneway_state.toggle_right(k);
                        } else {
                            l.oneway_state.toggle_left(k);
                        }
                    });
                })
                .on_move(|st: &mut GalleryState, to_r, _| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        if to_r {
                            l.oneway_state.move_to_right();
                        } else {
                            l.oneway_state.move_to_left();
                        }
                    });
                })
                .on_remove_target(|st: &mut GalleryState, k, _| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        l.oneway_state.remove_from_right(k);
                    });
                })
                .build(&loc.oneway_state, cx),
        )
        .child(
            Switch::new("tr-dis-sw", loc.oneway_dis)
                .checked_children("disabled")
                .unchecked_children("disabled")
                .on_change(|st: &mut GalleryState| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        l.oneway_dis = !l.oneway_dis;
                    });
                })
                .build(cx),
        );

    // 3. search.tsx
    let d_search = Transfer::new("tr-doc-search", mock_items(20, false, true))
        .titles("", "")
        .show_search(true)
        .item_render(|item, cx| {
            text(item.title.clone())
                .font(cx.theme().font_base())
                .color(cx.theme().color_text)
                .truncate()
        })
        .on_toggle_item(|st: &mut GalleryState, r, k, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if r {
                    l.search_state.toggle_right(k);
                } else {
                    l.search_state.toggle_left(k);
                }
            });
        })
        .on_move(|st: &mut GalleryState, to_r, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if to_r {
                    l.search_state.move_to_right();
                } else {
                    l.search_state.move_to_left();
                }
            });
        })
        .build(&loc.search_state, cx);

    // 4. advanced.tsx
    let d_advanced = Transfer::new("tr-doc-adv", mock_items(20, false, true))
        .titles("", "")
        .show_search(true)
        .list_size(250.0, 300.0)
        .operations("to right", "to left")
        .item_render(|item, cx| {
            text(format!(
                "{}-{}",
                item.title,
                item.description.as_deref().unwrap_or("")
            ))
            .font(cx.theme().font_base())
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

    // 5. custom-item.tsx
    let d_custom = Transfer::new("tr-doc-custom", mock_items(20, false, true))
        .titles("", "")
        .list_size(300.0, 300.0)
        .item_render(|item, cx| {
            text(format!(
                "{} - {}",
                item.title,
                item.description.as_deref().unwrap_or("")
            ))
            .font(cx.theme().font_base())
            .color(cx.theme().color_text)
            .truncate()
        })
        .on_toggle_item(|st: &mut GalleryState, r, k, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if r {
                    l.custom_state.toggle_right(k);
                } else {
                    l.custom_state.toggle_left(k);
                }
            });
        })
        .on_move(|st: &mut GalleryState, to_r, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                if to_r {
                    l.custom_state.move_to_right();
                } else {
                    l.custom_state.move_to_left();
                }
            });
        })
        .build(&loc.custom_state, cx);

    // 6. actions.tsx
    let d_actions = Transfer::new("tr-doc-actions", mock_items(20, true, false))
        .titles("", "")
        .operations("Move To Right", "Move To Left")
        .operation_icons(&icons::DOUBLE_RIGHT, &icons::DOUBLE_LEFT)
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
        .build(&loc.actions_state, cx);

    // 7. large-data.tsx (2000 items with pagination & oneWay toggle)
    let large_items: Vec<TransferItem> = (0..2000)
        .map(|i| TransferItem::new(i.to_string(), format!("content{}", i + 1)))
        .collect();
    let d_large = col()
        .w_full()
        .gap(16.0)
        .child(
            Transfer::new("tr-doc-large", large_items)
                .titles("", "")
                .one_way(loc.large_one_way)
                .pagination(10)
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
            Switch::new("tr-large-ow", loc.large_one_way)
                .checked_children("one way")
                .unchecked_children("one way")
                .on_change(|st: &mut GalleryState| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        l.large_one_way = !l.large_one_way;
                    });
                })
                .build(cx),
        );

    // 8. table-transfer.tsx
    let tags = ["cat", "dog", "bird"];
    let table_items: Vec<TransferItem> = (0..20)
        .map(|i| {
            TransferItem::new(i.to_string(), format!("content{}", i + 1))
                .description(format!("description of content{}", i + 1))
                .tag(tags[i % 3])
        })
        .collect();
    let make_cols = || {
        vec![
            TableColumn::text("title", "Name", ColumnWidth::Fixed(86.0), |r: &TransferItem| {
                r.title.clone()
            }),
            TableColumn::custom("tag", "Tag", ColumnWidth::Fixed(64.0), |r: &TransferItem, _, cx| {
                let tg = r.tag.as_deref().unwrap_or("-");
                Tag::new(tg.to_ascii_uppercase())
                    .preset(PresetColor::Cyan)
                    .build(cx)
            }),
            TableColumn::text("desc", "Description", ColumnWidth::Flex(1.0), |r: &TransferItem| {
                r.description.clone().unwrap_or_default()
            }),
        ]
    };
    let d_table = col()
        .w_full()
        .gap(16.0)
        .child(
            TableTransfer::<GalleryState>::new(
                "tr-doc-table",
                table_items,
                make_cols(),
                make_cols(),
            )
            .titles("", "")
            .disabled(loc.table_disabled)
            .show_search(true)
            .on_change(|st, next, _| {
                mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                    l.table_state = next.clone();
                });
            })
            .build(&loc.table_state, cx),
        )
        .child(
            Switch::new("tr-tbl-dis", loc.table_disabled)
                .checked_children("disabled")
                .unchecked_children("disabled")
                .on_change(|st: &mut GalleryState| {
                    mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                        l.table_disabled = !l.table_disabled;
                    });
                })
                .build(cx),
        );

    // 9. tree-transfer.tsx
    let tree_nodes = vec![
        TreeNode::new("0-0", "0-0"),
        TreeNode::new("0-1", "0-1").children(vec![
            TreeNode::new("0-1-0", "0-1-0"),
            TreeNode::new("0-1-1", "0-1-1"),
        ]),
        TreeNode::new("0-2", "0-2"),
        TreeNode::new("0-3", "0-3"),
        TreeNode::new("0-4", "0-4"),
    ];
    let d_tree = TreeTransfer::<GalleryState>::new("tr-doc-tree", tree_nodes)
        .titles("", "")
        .on_change(|st, next, _| {
            mutate_doc::<TransferDocLocal>(st, "transfer", "transfer", |l| {
                l.tree_state = next.clone();
            });
        })
        .build(&loc.tree_state, cx);

    // 10. status.tsx
    let d_status = col()
        .w_full()
        .gap(16.0)
        .child(
            Transfer::new("tr-doc-err", Vec::new())
                .titles("", "")
                .status(ValidateStatus::Error)
                .build(&TransferState::default(), cx),
        )
        .child(
            Transfer::new("tr-doc-warn", Vec::new())
                .titles("", "")
                .status(ValidateStatus::Warning)
                .show_search(true)
                .build(&TransferState::default(), cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("tr-basic", "基本用法", "40px 头部含三态全选、下拉选框与条目计数。", "Transfer::new(\"tr\", items).titles(\"Source\", \"Target\").build(&state, cx)", d_basic),
            CodeBoxSpec::new("tr-oneway", "单向样式 (oneWay)", "仅保留向右穿梭按钮，目标栏每行直接提供删除图标，支持禁用切换。", "Transfer::new(\"tr-ow\", items).one_way(true).build(&state, cx)", d_oneway),
            CodeBoxSpec::new("tr-search", "带搜索框", "开启 show_search(true) 过滤左右双栏条目。", "Transfer::new(\"tr-s\", items).show_search(true).build(&state, cx)", d_search).ribbon("6.0+"),
            CodeBoxSpec::new("tr-advanced", "高级用法 (自定义列表尺寸、按钮与底部操作栏)", "结合 item_render 与 footer_render 打造自定义双栏面板。", "Transfer::new(...).show_search(true).item_render(...).footer_render(...).build(&state, cx)", d_advanced),
            CodeBoxSpec::new("tr-custom-item", "自定义渲染行数据 (Custom Item)", "按自定义格式显示每行标题与描述。", "Transfer::new(...).item_render(|item, cx| ...).build(&state, cx)", d_custom),
            CodeBoxSpec::new("tr-actions", "自定义操作按钮 (Actions)", "自定义左右穿梭按钮文案与 DoubleRight/DoubleLeft 图标。", "Transfer::new(...).operation_icons(...).build(&state, cx)", d_actions),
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
