//! `Table 表格` Extended Demos (`table_doc_extra.rs`): `expand`, `expand-all`,
//! `nested-table`, `tree-data`, `order-column`, `hidden-columns`, `colspan-rowspan`,
//! `grouping-columns`, `ellipsis-custom-tooltip`, `fixed-header`, `fixed-columns`,
//! `fixed-columns-header`.

use antd_rune::data_display::table::{
    ColumnWidth, Table, TableCellSpan, TableColumn, TableExpandable, TableFixed,
    TableRowSelection,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Align, Color, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct ExtraRow {
    key: String,
    name: String,
    age: u32,
    tel: String,
    phone: String,
    address: String,
    desc: String,
    children: Vec<ExtraRow>,
}

fn sample_extra_rows() -> Vec<ExtraRow> {
    vec![
        ExtraRow {
            key: "1".into(),
            name: "John Brown".into(),
            age: 32,
            tel: "0571-22098909".into(),
            phone: "18889898989".into(),
            address: "New York No. 1 Lake Park".into(),
            desc: "My name is John Brown, I am 32 years old, living in New York No. 1 Lake Park.".into(),
            children: Vec::new(),
        },
        ExtraRow {
            key: "2".into(),
            name: "Jim Green".into(),
            age: 42,
            tel: "0571-22098333".into(),
            phone: "18889898888".into(),
            address: "London No. 1 Lake Park".into(),
            desc: "My name is Jim Green, I am 42 years old, living in London No. 1 Lake Park.".into(),
            children: Vec::new(),
        },
        ExtraRow {
            key: "3".into(),
            name: "Joe Black".into(),
            age: 32,
            tel: "0575-22098909".into(),
            phone: "18900010002".into(),
            address: "Sydney No. 1 Lake Park".into(),
            desc: "Not expandable".into(),
            children: Vec::new(),
        },
        ExtraRow {
            key: "4".into(),
            name: "Jim Red".into(),
            age: 18,
            tel: "0575-22098909".into(),
            phone: "18900010002".into(),
            address: "London No. 2 Lake Park".into(),
            desc: "My name is Jim Red, I am 18 years old, living in London No. 2 Lake Park.".into(),
            children: Vec::new(),
        },
        ExtraRow {
            key: "5".into(),
            name: "Jake White".into(),
            age: 18,
            tel: "0575-22098909".into(),
            phone: "18900010002".into(),
            address: "Dublin No. 2 Lake Park".into(),
            desc: "My name is Jake White, I am 18 years old, living in Dublin No. 2 Lake Park.".into(),
            children: Vec::new(),
        },
    ]
}

fn sample_tree_rows() -> Vec<ExtraRow> {
    vec![
        ExtraRow {
            key: "1".into(),
            name: "John Brown sr.".into(),
            age: 60,
            tel: "0571-1".into(),
            phone: "188".into(),
            address: "New York No. 1 Lake Park".into(),
            desc: String::new(),
            children: vec![
                ExtraRow {
                    key: "11".into(),
                    name: "John Brown".into(),
                    age: 42,
                    tel: "0571-11".into(),
                    phone: "188".into(),
                    address: "New York No. 2 Lake Park".into(),
                    desc: String::new(),
                    children: Vec::new(),
                },
                ExtraRow {
                    key: "12".into(),
                    name: "John Brown jr.".into(),
                    age: 30,
                    tel: "0571-12".into(),
                    phone: "188".into(),
                    address: "New York No. 3 Lake Park".into(),
                    desc: String::new(),
                    children: vec![ExtraRow {
                        key: "121".into(),
                        name: "Jimmy Brown".into(),
                        age: 16,
                        tel: "0571-121".into(),
                        phone: "188".into(),
                        address: "New York No. 4 Lake Park".into(),
                        desc: String::new(),
                        children: Vec::new(),
                    }],
                },
            ],
        },
        ExtraRow {
            key: "2".into(),
            name: "Joe Black".into(),
            age: 32,
            tel: "0571-2".into(),
            phone: "189".into(),
            address: "Sydney No. 1 Lake Park".into(),
            desc: String::new(),
            children: Vec::new(),
        },
    ]
}

#[derive(Clone)]
struct TableExtraLocal {
    tree_check_strictly: bool,
    hide_age: bool,
    hide_addr: bool,
}

impl Default for TableExtraLocal {
    fn default() -> Self {
        Self {
            tree_check_strictly: false,
            hide_age: false,
            hide_addr: false,
        }
    }
}

/// Standalone route wrapper if inspected independently.
pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let boxes = extra_code_boxes(s, cx);
    render_doc_page(
        meta,
        s,
        cx,
        false,
        boxes,
        vec![ApiRow::new("expandable / children_column", "详情展开与树形表格数据", "TableExpandable / Fn", "-")],
        vec![TokenRow::new("borderColor", "分组与跨行边框", "Color", "colorBorderSecondary")],
    )
}

#[allow(clippy::too_many_lines)]
pub fn extra_code_boxes(_s: &GalleryState, cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st: TableExtraLocal = read_doc(cx, "extra_state");
    let rows = sample_extra_rows();
    let tree_rows = sample_tree_rows();

    // 1. expand + expand-all
    let d_expand = Table::new(
        "tbl-doc-expand",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &ExtraRow| r.name.clone()),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &ExtraRow| r.age.to_string()),
            TableColumn::text("address", "Address", ColumnWidth::Flex(1.4), |r: &ExtraRow| r.address.clone()),
        ],
        &rows,
        |r| r.key.clone(),
    )
    .expandable(
        TableExpandable::new()
            .show_expand_all(true)
            .row_expandable(|r: &ExtraRow| r.name != "Joe Black")
            .expanded_row_render(|r: &ExtraRow, _, c| {
                text(r.desc.clone())
                    .font(c.theme().font_base())
                    .color(c.theme().color_text_secondary)
                    .wrap()
            }),
    )
    .build(cx);

    // 2. nested-table
    #[derive(Clone)]
    struct SubItem {
        key: &'static str,
        date: &'static str,
        name: &'static str,
        status: &'static str,
    }
    let d_nested = Table::new(
        "tbl-doc-nested",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &ExtraRow| r.name.clone()),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &ExtraRow| r.age.to_string()),
        ],
        &rows[..2],
        |r| r.key.clone(),
    )
    .expandable(
        TableExpandable::new()
            .default_expanded_row_keys(vec!["1".into()])
            .expanded_row_render(|r: &ExtraRow, _, sub_cx| {
                let sub_rows = vec![
                    SubItem { key: "s1", date: "2026-12-01", name: "Production Node A", status: "Finished" },
                    SubItem { key: "s2", date: "2026-12-05", name: "Canary Check B", status: "Running" },
                ];
                Table::new(
                    format!("tbl-sub-{}", r.key),
                    vec![
                        TableColumn::text("date", "Date", ColumnWidth::Fixed(120.0), |sr: &SubItem| sr.date.into()),
                        TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |sr: &SubItem| sr.name.into()),
                        TableColumn::custom("st", "Status", ColumnWidth::Fixed(100.0), |sr: &SubItem, _, c| {
                            Badge::status(BadgeStatus::Success, sr.status).build(c)
                        }),
                    ],
                    &sub_rows,
                    |sr| sr.key.into(),
                )
                .size(ComponentSize::Small)
                .build(sub_cx)
            }),
    )
    .build(cx);

    // 3. tree-data
    let d_tree = col()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("tbl-doc-tree-strict", st.tree_check_strictly)
                        .label("checkStrictly")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TableExtraLocal>(g, "table", "extra_state", |d| {
                                d.tree_check_strictly = !d.tree_check_strictly;
                            });
                        })
                        .build(cx),
                )
                .child(
                    text("checkStrictly")
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary),
                ),
        )
        .child(
            Table::new(
                "tbl-doc-tree",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.2), |r: &ExtraRow| r.name.clone()),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &ExtraRow| r.age.to_string()),
                    TableColumn::text("address", "Address", ColumnWidth::Flex(1.4), |r: &ExtraRow| r.address.clone()),
                ],
                &tree_rows,
                |r| r.key.clone(),
            )
            .children_column(|r: &ExtraRow| r.children.as_slice())
            .indent_size(16.0)
            .row_selection_config(
                TableRowSelection::new()
                    .check_strictly(st.tree_check_strictly)
                    .default_selected_row_keys(vec!["11".into()]),
            )
            .expandable(TableExpandable::new().default_expanded_row_keys(vec!["1".into()]))
            .build(cx),
        );

    // 4. order-column + hidden-columns
    let d_order_hidden = col()
        .gap(8.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(
                    Checkbox::new("tbl-hide-age", st.hide_age)
                        .label("Hide Age")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TableExtraLocal>(g, "table", "extra_state", |d| {
                                d.hide_age = !d.hide_age;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Checkbox::new("tbl-hide-addr", st.hide_addr)
                        .label("Hide Address")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<TableExtraLocal>(g, "table", "extra_state", |d| {
                                d.hide_addr = !d.hide_addr;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            Table::new(
                "tbl-doc-order",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &ExtraRow| r.name.clone()),
                    TableColumn::selection_column(),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &ExtraRow| r.age.to_string())
                        .hidden(st.hide_age),
                    TableColumn::expand_column(),
                    TableColumn::text("address", "Address", ColumnWidth::Flex(1.4), |r: &ExtraRow| r.address.clone())
                        .hidden(st.hide_addr),
                ],
                &rows[..3],
                |r| r.key.clone(),
            )
            .row_selection_config(TableRowSelection::new())
            .expandable(TableExpandable::new().expanded_row_render(|r: &ExtraRow, _, c| {
                text(r.desc.clone()).font(c.theme().font_sm()).color(c.theme().color_text)
            }))
            .build(cx),
        );

    // 5. colspan-rowspan
    let d_spans = Table::new(
        "tbl-doc-spans",
        vec![
            TableColumn::text("key", "Row", ColumnWidth::Fixed(64.0), |r: &ExtraRow| r.key.clone())
                .on_cell(|_, idx| {
                    if idx == 4 { TableCellSpan::hidden() } else { TableCellSpan::default() }
                }),
            TableColumn::text("name", "Name", ColumnWidth::Fixed(130.0), |r: &ExtraRow| r.name.clone())
                .on_cell(|_, idx| {
                    if idx == 4 { TableCellSpan::new(5, 1) } else { TableCellSpan::default() }
                }),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(70.0), |r: &ExtraRow| r.age.to_string())
                .on_cell(|_, idx| {
                    if idx == 4 { TableCellSpan::hidden() } else { TableCellSpan::default() }
                }),
            TableColumn::text("tel", "Home phone", ColumnWidth::Fixed(130.0), |r: &ExtraRow| r.tel.clone())
                .header_col_span(2)
                .on_cell(|_, idx| match idx {
                    2 => TableCellSpan::new(1, 2),
                    3 | 4 => TableCellSpan::hidden(),
                    _ => TableCellSpan::default(),
                }),
            TableColumn::text("phone", "Phone", ColumnWidth::Fixed(120.0), |r: &ExtraRow| r.phone.clone())
                .header_col_span(0)
                .on_cell(|_, idx| {
                    if idx == 4 { TableCellSpan::hidden() } else { TableCellSpan::default() }
                }),
            TableColumn::text("address", "Address", ColumnWidth::Flex(1.0), |r: &ExtraRow| r.address.clone())
                .on_cell(|_, idx| {
                    if idx == 4 { TableCellSpan::hidden() } else { TableCellSpan::default() }
                }),
        ],
        &rows,
        |r| r.key.clone(),
    )
    .bordered(true)
    .build(cx);

    // 6. grouping-columns
    let d_group = Table::new(
        "tbl-doc-group",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Fixed(120.0), |r: &ExtraRow| r.name.clone()),
            TableColumn::group(
                "other",
                "Other",
                vec![
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &ExtraRow| r.age.to_string())
                        .align(Align::Center),
                    TableColumn::group(
                        "addr_grp",
                        "Address",
                        vec![
                            TableColumn::text("street", "Street", ColumnWidth::Fixed(150.0), |r: &ExtraRow| r.address.clone()),
                            TableColumn::text("tel", "Tel", ColumnWidth::Fixed(130.0), |r: &ExtraRow| r.tel.clone()),
                        ],
                    ),
                ],
            ),
        ],
        &rows[..3],
        |r| r.key.clone(),
    )
    .bordered(true)
    .size(ComponentSize::Small)
    .build(cx);

    // 7. ellipsis-custom-tooltip
    let d_ellipsis = Table::new(
        "tbl-doc-ellipsis",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Fixed(120.0), |r: &ExtraRow| r.name.clone()),
            TableColumn::ellipsis_text("address", "Long Address", ColumnWidth::Flex(1.0), |r: &ExtraRow| r.desc.clone())
                .ellipsis_tooltip(|r: &ExtraRow, _, c| {
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(el().child(AntIcon::new(&icons::INFO_CIRCLE).size(12.0).color(Color::WHITE).build(c)))
                        .child(text(r.desc.clone()).font(c.theme().font_sm()).color(Color::WHITE))
                }),
        ],
        &rows[..3],
        |r| r.key.clone(),
    )
    .build(cx);

    // 8. fixed-header + fixed-columns + fixed-columns-header
    let d_fixed_both = Table::new(
        "tbl-doc-fixed",
        vec![
            TableColumn::text("name", "Full Name", ColumnWidth::Fixed(120.0), |r: &ExtraRow| r.name.clone())
                .fixed(TableFixed::Left),
            TableColumn::text("age", "Age", ColumnWidth::Fixed(80.0), |r: &ExtraRow| r.age.to_string())
                .fixed(TableFixed::Left),
            TableColumn::text("tel", "Telephone", ColumnWidth::Fixed(150.0), |r: &ExtraRow| r.tel.clone()),
            TableColumn::text("phone", "Mobile", ColumnWidth::Fixed(150.0), |r: &ExtraRow| r.phone.clone()),
            TableColumn::text("address", "Address", ColumnWidth::Fixed(240.0), |r: &ExtraRow| r.address.clone()),
            TableColumn::custom("act", "Action", ColumnWidth::Fixed(100.0), |_, _, c| {
                Button::new("action").link_btn().size(ComponentSize::Small).build(c)
            })
            .fixed(TableFixed::Right),
        ],
        &rows,
        |r| r.key.clone(),
    )
    .scroll_x(760.0)
    .scroll_y(180.0)
    .build(cx);

    vec![
        CodeBoxSpec::new("tbl-expand", "可展开 (expand / expand-all)", "支持单行折叠、全局全部展开按钮及不可展开行拦截。", "Table::new(...).expandable(TableExpandable::new().show_expand_all(true)...)", d_expand),
        CodeBoxSpec::new("tbl-nested-table", "嵌套子表格 (nested-table)", "展开详情内嵌独立子表格。", "expanded_row_render(|r, _, c| Table::new(...).build(c))", d_nested),
        CodeBoxSpec::new("tbl-tree-data", "树形数据展示 (tree-data)", "通过 children_column 自动缩进层级节点并支持严格/级联勾选。", "Table::new(...).children_column(|r| r.children.as_slice()).indent_size(16.0)", d_tree),
        CodeBoxSpec::new("tbl-order-hidden", "特殊列排序与隐藏列 (order-column / hidden-columns)", "使用 SELECTION_COLUMN / EXPAND_COLUMN 自定义放置位置，支持动态 hidden 列。", "TableColumn::selection_column() / TableColumn::expand_column()", d_order_hidden),
        CodeBoxSpec::new("tbl-colspan-rowspan", "表格行/列合并 (colspan-rowspan)", "header_col_span 与 on_cell 返回 TableCellSpan 实现任意行列合并。", "TableColumn::text(...).on_cell(|r, i| TableCellSpan::new(c, r))", d_spans),
        CodeBoxSpec::new("tbl-grouping-columns", "表头分组 (grouping-columns)", "TableColumn::group 嵌套构造多级合并表头。", "TableColumn::group(\"other\", \"Other\", vec![...])", d_group),
        CodeBoxSpec::new("tbl-ellipsis", "自定义提示省略号 (ellipsis-custom-tooltip)", "超长文本省略并支持自定义悬浮提示内容。", "TableColumn::ellipsis_text(...).ellipsis_tooltip(...)", d_ellipsis),
        CodeBoxSpec::new("tbl-fixed-columns-header", "固定表头与固定列 (fixed-header / fixed-columns)", "scroll_x + scroll_y 与 TableFixed::Left/Right 协同锁定表头与首尾列。", "Table::new(...).scroll_x(760.0).scroll_y(180.0)", d_fixed_both),
    ]
}
