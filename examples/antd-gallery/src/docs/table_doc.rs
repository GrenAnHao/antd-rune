//! Dedicated Official Ant Design v6.7.3 `Table 表格` Core Documentation (`table_doc.rs`)
//! covering core selection, multi-column sorting, tree/search/custom filter panels, reset,
//! column defaults, pagination placement, and loading/empty/size states.

use std::collections::HashMap;

use antd_rune::data_display::table::{
    ColumnWidth, SortOrder, Table, TableColumn, TableColumnDefaults, TableFilterDropdownCtx,
    TableFilterMode, TableFilterOption, TablePaginationConfig, TablePaginationPosition,
    TableRowSelection, TableSelectionItem, TableSelectionType,
    reset_table_filters_in_store,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Align, El, Key, KeyHandler, TxHandler, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct PersonRow {
    key: &'static str,
    name: &'static str,
    age: u32,
    chinese: u32,
    math: u32,
    english: u32,
    address: &'static str,
}

fn sample_rows() -> Vec<PersonRow> {
    vec![
        PersonRow { key: "1", name: "John Brown", age: 32, chinese: 98, math: 60, english: 70, address: "New York No. 1 Lake Park" },
        PersonRow { key: "2", name: "Jim Green", age: 42, chinese: 98, math: 66, english: 89, address: "London No. 1 Lake Park" },
        PersonRow { key: "3", name: "Joe Black", age: 32, chinese: 98, math: 90, english: 70, address: "Sydney No. 1 Lake Park" },
        PersonRow { key: "4", name: "Jim Red", age: 32, chinese: 88, math: 99, english: 89, address: "London No. 2 Lake Park" },
    ]
}

#[derive(Clone)]
struct TableCoreLocal {
    sel_type: TableSelectionType,
    sel_keys: Vec<String>,
    op_sel_keys: Vec<String>,
    custom_sel_keys: Vec<String>,
    loading: bool,
    size: ComponentSize,
    bordered: bool,
    reset_filters: HashMap<String, Vec<String>>,
    reset_sort: Option<(&'static str, SortOrder)>,
    custom_filter_text: String,
    custom_filter_applied: String,
    page_pos: TablePaginationPosition,
    pager_page: usize,
}

impl Default for TableCoreLocal {
    fn default() -> Self {
        Self {
            sel_type: TableSelectionType::Checkbox,
            sel_keys: Vec::new(),
            op_sel_keys: Vec::new(),
            custom_sel_keys: Vec::new(),
            loading: false,
            size: ComponentSize::Large,
            bordered: false,
            reset_filters: HashMap::new(),
            reset_sort: None,
            custom_filter_text: String::new(),
            custom_filter_applied: String::new(),
            page_pos: TablePaginationPosition::BottomRight,
            pager_page: 1,
        }
    }
}

/// Entrypoint routed from `docs/mod.rs`.
pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_table(meta, s, cx)
}

#[allow(clippy::too_many_lines)]
pub fn doc_table(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: TableCoreLocal = read_doc(cx, "state");
    let rows = sample_rows();

    // 1. row-selection (Checkbox / Radio + disabled row)
    let d_sel = col()
        .gap(10.0)
        .child(
            RadioGroup::new(
                "tbl-doc-sel-ty",
                vec![
                    ChoiceOption::new("checkbox", "Checkbox"),
                    ChoiceOption::new("radio", "radio"),
                ],
                if st.sel_type == TableSelectionType::Checkbox {
                    "checkbox"
                } else {
                    "radio"
                },
            )
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                    d.sel_type = if v == "radio" {
                        TableSelectionType::Radio
                    } else {
                        TableSelectionType::Checkbox
                    };
                });
            })
            .build(cx),
        )
        .child(
            Table::new(
                "tbl-doc-sel",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into()),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &PersonRow| r.age.to_string()),
                    TableColumn::text("address", "Address", ColumnWidth::Flex(1.5), |r: &PersonRow| r.address.into()),
                ],
                &rows,
                |r| r.key.into(),
            )
            .row_selection_config(
                TableRowSelection::new()
                    .selection_type(st.sel_type)
                    .selected_row_keys(st.sel_keys.clone())
                    .get_disabled(|r: &PersonRow| r.name == "Disabled User" || r.key == "4")
                    .on_change(|g: &mut GalleryState, keys, _| {
                        mutate_doc::<TableCoreLocal>(g, "table", "state", |d| d.sel_keys = keys.to_vec());
                    }),
            )
            .build(cx),
        );

    // 2. row-selection-and-operation
    let has_sel = !st.op_sel_keys.is_empty();
    let d_sel_op = col()
        .gap(10.0)
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new("Reload")
                        .primary()
                        .size(ComponentSize::Small)
                        .disabled(!has_sel)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| d.op_sel_keys.clear());
                        })
                        .build(cx),
                )
                .child(
                    text(if has_sel {
                        format!("Selected {} items", st.op_sel_keys.len())
                    } else {
                        "Select rows to operate".to_owned()
                    })
                    .font(theme.font_sm())
                    .color(theme.color_text_secondary),
                ),
        )
        .child(
            Table::new(
                "tbl-doc-sel-op",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into()),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &PersonRow| r.age.to_string()),
                    TableColumn::text("address", "Address", ColumnWidth::Flex(1.4), |r: &PersonRow| r.address.into()),
                ],
                &rows,
                |r| r.key.into(),
            )
            .row_selection_config(
                TableRowSelection::new()
                    .selected_row_keys(st.op_sel_keys.clone())
                    .on_change(|g: &mut GalleryState, keys, _| {
                        mutate_doc::<TableCoreLocal>(g, "table", "state", |d| d.op_sel_keys = keys.to_vec());
                    }),
            )
            .build(cx),
        );

    // 3. row-selection-custom
    let d_sel_custom = Table::new(
        "tbl-doc-sel-custom",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into()),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &PersonRow| r.age.to_string()),
            TableColumn::text("address", "Address", ColumnWidth::Flex(1.4), |r: &PersonRow| r.address.into()),
        ],
        &rows,
        |r| r.key.into(),
    )
    .row_selection_config(
        TableRowSelection::new()
            .selected_row_keys(st.custom_sel_keys.clone())
            .selections(vec![
                TableSelectionItem::select_all("Select All Data"),
                TableSelectionItem::select_invert("Invert Current Page"),
                TableSelectionItem::select_none("Clear All Data"),
                TableSelectionItem::select_odd("Select Odd Row"),
                TableSelectionItem::select_even("Select Even Row"),
            ])
            .on_change(|g: &mut GalleryState, keys, _| {
                mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                    d.custom_sel_keys = keys.to_vec();
                });
            }),
    )
    .build(cx);

    // 4. multiple-sorter
    let d_multi_sort = Table::new(
        "tbl-doc-msort",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into()),
            TableColumn::text("chinese", "Chinese Score", ColumnWidth::Fixed(130.0), |r: &PersonRow| r.chinese.to_string())
                .sorter_multiple(3)
                .comparator(|a, b| a.chinese.cmp(&b.chinese)),
            TableColumn::text("math", "Math Score", ColumnWidth::Fixed(120.0), |r: &PersonRow| r.math.to_string())
                .sorter_multiple(2)
                .comparator(|a, b| a.math.cmp(&b.math)),
            TableColumn::text("english", "English Score", ColumnWidth::Fixed(130.0), |r: &PersonRow| r.english.to_string())
                .sorter_multiple(1)
                .comparator(|a, b| a.english.cmp(&b.english)),
        ],
        &rows,
        |r| r.key.into(),
    )
    .build(cx);

    // 5. head + filter-in-tree + filter-search
    let d_filter_tree_search = Table::new(
        "tbl-doc-fts",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into())
                .filter_mode(TableFilterMode::Tree)
                .filter_search(true)
                .filters(vec![
                    TableFilterOption::new("Joe", "Joe"),
                    TableFilterOption::new("Submenu", "Submenu").children(vec![
                        TableFilterOption::new("Jim Green", "Jim Green"),
                        TableFilterOption::new("Jim Red", "Jim Red"),
                    ]),
                ])
                .on_filter_match(|r, v| r.name.contains(v)),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(90.0), |r: &PersonRow| r.age.to_string())
                .sortable(true),
            TableColumn::text("address", "Address", ColumnWidth::Flex(1.5), |r: &PersonRow| r.address.into())
                .filter_search(true)
                .filters(vec![
                    TableFilterOption::new("London", "London"),
                    TableFilterOption::new("New York", "New York"),
                ])
                .on_filter_match(|r, v| r.address.contains(v)),
        ],
        &rows,
        |r| r.key.into(),
    )
    .build(cx);

    // 6. reset-filter
    let mut reset_rows = rows.clone();
    if let Some((sk, ord)) = st.reset_sort {
        reset_rows.sort_by(|a, b| {
            let c = match sk {
                "name" => a.name.cmp(b.name),
                "age" => a.age.cmp(&b.age),
                _ => a.address.cmp(b.address),
            };
            if ord == SortOrder::Descend { c.reverse() } else { c }
        });
    }
    let rf_ref = &st.reset_filters;
    reset_rows.retain(|r| {
        let ok_name = rf_ref.get("name").is_none_or(|v| v.is_empty() || v.iter().any(|x| r.name.contains(x)));
        let ok_addr = rf_ref.get("address").is_none_or(|v| v.is_empty() || v.iter().any(|x| r.address.contains(x)));
        ok_name && ok_addr
    });
    let d_reset = col()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Sort age")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                                d.reset_sort = Some(("age", SortOrder::Descend));
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Clear filters")
                        .size(ComponentSize::Small)
                        .on_press_tx(|g: &mut GalleryState, tx| {
                            let _ = tx;
                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                                d.reset_filters.clear();
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Clear filters & sorters")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                                d.reset_filters.clear();
                                d.reset_sort = None;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            Table::new(
                "tbl-doc-reset",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into())
                        .sortable(true)
                        .filters(vec![TableFilterOption::new("Joe", "Joe"), TableFilterOption::new("Jim", "Jim")]),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &PersonRow| r.age.to_string())
                        .sortable(true),
                    TableColumn::text("address", "Address", ColumnWidth::Flex(1.4), |r: &PersonRow| r.address.into())
                        .filters(vec![TableFilterOption::new("London", "London"), TableFilterOption::new("New York", "New York")]),
                ],
                &reset_rows,
                |r| r.key.into(),
            )
            .sort_opt(st.reset_sort)
            .filtered_values(&st.reset_filters)
            .on_sort(|g: &mut GalleryState, col_k, _| {
                let ck = match col_k { "name" => "name", "age" => "age", _ => "address" };
                mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                    d.reset_sort = match d.reset_sort {
                        Some((k, SortOrder::Ascend)) if k == ck => Some((ck, SortOrder::Descend)),
                        Some((k, SortOrder::Descend)) if k == ck => None,
                        _ => Some((ck, SortOrder::Ascend)),
                    };
                });
            })
            .on_filter(|g: &mut GalleryState, ck, vals, _| {
                let key = ck.to_owned();
                let v = vals.to_vec();
                mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                    if v.is_empty() { d.reset_filters.remove(&key); } else { d.reset_filters.insert(key, v); }
                });
            })
            .build(cx),
        );
    let _ = (reset_table_filters_in_store, &icons::SEARCH);

    // 7. custom-filter-panel
    let cfp_q = st.custom_filter_applied.trim().to_lowercase();
    let cfp_rows: Vec<PersonRow> = rows
        .iter()
        .filter(|r| cfp_q.is_empty() || r.name.to_lowercase().contains(&cfp_q))
        .cloned()
        .collect();
    let draft_q = st.custom_filter_text.clone();
    let d_custom_filter = Table::new(
        "tbl-doc-cfp",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into())
                .filter_dropdown(move |f_cx, f_ctx: &TableFilterDropdownCtx| {
                    let t = f_cx.theme();
                    let ctx_ok = f_ctx.clone();
                    let ctx_rst = f_ctx.clone();
                    let q_txt = draft_q.clone();
                    col()
                        .w(210.0)
                        .gap(8.0)
                        .padding(6.0)
                        .child(
                            el().key("tbl-doc-cfp-input")
                                .w_full()
                                .h(28.0)
                                .px(8.0)
                                .border(1.0, t.color_border)
                                .radius(t.border_radius_sm)
                                .focusable(true)
                                .child(text(if q_txt.is_empty() { "Search name".to_owned() } else { q_txt }).font(t.font_sm()).color(t.color_text))
                                .on_press(TxHandler::from_erased(|_, tx| tx.focus("tbl-doc-cfp-input", true)))
                                .on_key_handler(KeyHandler::from_erased(|s, ev, _| {
                                    let g = s.downcast::<GalleryState>();
                                    match &ev.key {
                                        Key::Text(ch) => {
                                            let c = ch.clone();
                                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| d.custom_filter_text.push_str(&c));
                                            true
                                        }
                                        Key::Backspace => {
                                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| { d.custom_filter_text.pop(); });
                                            true
                                        }
                                        _ => false,
                                    }
                                })),
                        )
                        .child(
                            row()
                                .gap(6.0)
                                .child(
                                    Button::new("Search")
                                        .primary()
                                        .size(ComponentSize::Small)
                                        .on_press_handler(TxHandler::from_erased(move |s, tx| {
                                            let g = s.downcast::<GalleryState>();
                                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                                                d.custom_filter_applied = d.custom_filter_text.clone();
                                            });
                                            ctx_ok.close();
                                            let _ = tx;
                                        }))
                                        .build(f_cx),
                                )
                                .child(
                                    Button::new("Reset")
                                        .size(ComponentSize::Small)
                                        .on_press_handler(TxHandler::from_erased(move |mut s, tx| {
                                            {
                                                let g = s.reborrow().downcast::<GalleryState>();
                                                mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                                                    d.custom_filter_text.clear();
                                                    d.custom_filter_applied.clear();
                                                });
                                            }
                                            ctx_rst.clear_filters(s, tx);
                                        }))
                                        .build(f_cx),
                                ),
                        )
                }),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &PersonRow| r.age.to_string()),
            TableColumn::text("address", "Address", ColumnWidth::Flex(1.5), |r: &PersonRow| r.address.into()),
        ],
        &cfp_rows,
        |r| r.key.into(),
    )
    .build(cx);

    // 8. basic (`demo/basic.tsx`) + size-empty (size / bordered / loading / empty slot)
    let empty_rows: Vec<PersonRow> = Vec::new();
    let d_basic = Table::new(
        "tbl-doc-basic",
        vec![
            TableColumn::custom("name", "Name", ColumnWidth::Flex(0.9), |r: &PersonRow, _, c| {
                text(r.name).wrap().font(c.theme().font_base()).color(c.theme().primary.base)
            }),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(64.0), |r: &PersonRow| r.age.to_string()),
            TableColumn::text("address", "Address", ColumnWidth::Flex(1.3), |r: &PersonRow| r.address.into()),
            TableColumn::custom("tag", "Tags", ColumnWidth::Flex(1.05), |r: &PersonRow, _, c| {
                let mut tags = row().w_full().min_w(0.0).gap(6.0).flex_wrap().center_y();
                match r.key {
                    "1" => {
                        tags = tags
                            .child(Tag::new("NICE").preset(PresetColor::Green).build(c))
                            .child(Tag::new("DEVELOPER").preset(PresetColor::Geekblue).build(c));
                    }
                    "2" => {
                        tags = tags.child(Tag::new("KAWAII").preset(PresetColor::Volcano).build(c));
                    }
                    _ => {
                        tags = tags
                            .child(Tag::new("COOL").preset(PresetColor::Green).build(c))
                            .child(Tag::new("TEACHER").preset(PresetColor::Geekblue).build(c));
                    }
                }
                tags
            }),
            TableColumn::custom("action", "Action", ColumnWidth::Flex(1.25), |r: &PersonRow, _, c| {
                row()
                    .w_full()
                    .min_w(0.0)
                    .gap(12.0)
                    .flex_wrap()
                    .center_y()
                    .child(text(format!("Invite {}", r.name)).wrap().font(c.theme().font_base()).color(c.theme().primary.base))
                    .child(text("Delete").font(c.theme().font_base()).color(c.theme().primary.base))
            }),
        ],
        &rows[..3],
        |r| r.key.into(),
    )
    .pagination(1, 10, 3)
    .build(cx);

    let d_size_empty = col()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    RadioGroup::new(
                        "tbl-doc-sz-rg",
                        vec![
                            ChoiceOption::new("sm", "Small"),
                            ChoiceOption::new("md", "Middle"),
                            ChoiceOption::new("lg", "Large"),
                        ],
                        match st.size {
                            ComponentSize::Small => "sm",
                            ComponentSize::Middle => "md",
                            ComponentSize::Large => "lg",
                        },
                    )
                    .option_type(RadioOptionType::Button)
                    .on_change(|g: &mut GalleryState, v, _| {
                        mutate_doc::<TableCoreLocal>(g, "table", "state", |d| {
                            d.size = match v {
                                "sm" => ComponentSize::Small,
                                "lg" => ComponentSize::Large,
                                _ => ComponentSize::Middle,
                            };
                        });
                    })
                    .build(cx),
                )
                .child(
                    Switch::new("tbl-doc-bdr-sw", st.bordered)
                        .label("bordered")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| d.bordered = !d.bordered);
                        })
                        .build(cx),
                )
                .child(
                    Switch::new("tbl-doc-ld-sw", st.loading)
                        .label("loading")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TableCoreLocal>(g, "table", "state", |d| d.loading = !d.loading);
                        })
                        .build(cx),
                ),
        )
        .child(
            Table::new(
                "tbl-doc-size-empty",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into()),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &PersonRow| r.age.to_string()),
                ],
                &empty_rows,
                |r| r.key.into(),
            )
            .size(st.size)
            .bordered(st.bordered)
            .loading(st.loading)
            .empty_text("暂无匹配数据 (No matching rows)")
            .build(cx),
        );

    // 9. column-defaults + pagination
    let d_col_defaults = Table::new(
        "tbl-doc-defaults",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &PersonRow| r.name.into()),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &PersonRow| r.age.to_string()),
            TableColumn::text("address", "Address", ColumnWidth::Flex(1.2), |r: &PersonRow| r.address.into()),
        ],
        &rows,
        |r| r.key.into(),
    )
    .column_defaults(TableColumnDefaults {
        align: Some(Align::Center),
        ellipsis: Some(true),
        sort_directions: Some(vec![SortOrder::Descend, SortOrder::Ascend]),
        filter_multiple: Some(true),
        sorter_tooltip: None,
    })
    .pagination_config(
        TablePaginationConfig::new(st.pager_page, 2, rows.len())
            .position(vec![st.page_pos])
            .show_quick_jumper(true),
    )
    .build(cx);

    let mut all_demos = vec![
        CodeBoxSpec::new("tbl-basic", "基本用法 (basic)", "基础表格与列标签展示。", "Table::new(...).build(cx)", d_basic),
        CodeBoxSpec::new("tbl-row-selection", "可选择 (row-selection)", "Checkbox / Radio 单多选与禁选行控制。", "Table::new(...).row_selection_config(...).build(cx)", d_sel),
        CodeBoxSpec::new("tbl-row-selection-op", "选择和操作 (row-selection-and-operation)", "勾选行后触发批量操作与重置。", "TableRowSelection::new().on_change(...)", d_sel_op),
        CodeBoxSpec::new("tbl-row-selection-custom", "自定义选择项 (row-selection-custom)", "内置全选/反选/清空/奇偶行快捷菜单。", "TableRowSelection::new().selections(vec![...])", d_sel_custom),
        CodeBoxSpec::new("tbl-multiple-sorter", "多列排序 (multiple-sorter)", "sorter_multiple(rank) 支持多列优先级组合排序。", "TableColumn::text(...).sorter_multiple(3).comparator(...)", d_multi_sort),
        CodeBoxSpec::new("tbl-filter-tree-search", "树形/搜索筛选 (filter-in-tree / filter-search)", "支持树型级联筛选与弹层内关键字过滤。", "TableColumn::text(...).filter_mode(TableFilterMode::Tree).filter_search(true)", d_filter_tree_search),
        CodeBoxSpec::new("tbl-reset-filter", "可控筛选和排序 (reset-filter)", "通过按钮受控重置排序与列筛选条件。", "Table::new(...).sort_opt(...).filtered_values(...)", d_reset),
        CodeBoxSpec::new("tbl-custom-filter-panel", "自定义筛选菜单 (custom-filter-panel)", "filter_dropdown 通过 &UiCtx + PopupFrame 自定义任意搜索表单。", "TableColumn::text(...).filter_dropdown(...)", d_custom_filter),
        CodeBoxSpec::new("tbl-size-empty", "尺寸、边框、加载态与空状态 (size / custom-empty)", "动态切换 Small / Middle / Large、边框、loading 遮罩与自定义空文案。", "Table::new(...).size(sz).bordered(true).empty_text(...)", d_size_empty),
        CodeBoxSpec::new("tbl-column-defaults", "默认列配置与分页定位 (column-defaults / pagination)", "TableColumnDefaults 统一下发默认对齐/省略，配合 TablePaginationConfig 定位分页栏。", "Table::new(...).column_defaults(...).pagination_config(...)", d_col_defaults),
    ];
    all_demos.extend(super::table_doc_extra::extra_code_boxes(s, cx));
    all_demos.extend(super::table_doc_more::more_code_boxes(s, cx));

    render_doc_page(
        meta,
        s,
        cx,
        false,
        all_demos,
        vec![
            ApiRow::new("row_selection_config", "单/多选、禁用判断、自定义菜单与父子联动配置", "TableRowSelection<T>", "-"),
            ApiRow::new("expandable / children_column", "详情展开行、嵌套表格或树形子数据提取", "TableExpandable / Fn", "-"),
            ApiRow::new("sticky / fixed", "吸顶表头/汇总与左右固定列", "TableSticky / TableFixed", "-"),
            ApiRow::new("on_cell / header_col_span", "跨行/跨列单元格与表头合并", "Fn(&T, usize) -> TableCellSpan", "-"),
            ApiRow::new("draggable_rows / draggable_columns", "行与列 1:1 拖拽重排（支持 Escape 回滚）", "bool", "false"),
            ApiRow::new("virtual_scroll / scroll_to", "虚拟滚动视口高度与指定行跳转", "Option<f32>", "None"),
        ],
        vec![
            TokenRow::new("headerBg / headerColor", "表头底色与文字颜色", "Color", "colorFillAlter / colorText"),
            TokenRow::new("rowHoverBg / rowSelectedBg", "行悬停与选中高亮底色", "Color", "colorFillAlter / primary.bg"),
            TokenRow::new("borderColor", "表格边框与单元格分割线", "Color", "colorBorderSecondary"),
        ],
    )
}
