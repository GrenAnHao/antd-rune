//! `Table 表格` Advanced Interactive Demos (`table_doc_more.rs`): `sticky`, `summary`,
//! `drag-sorting`, `drag-sorting-handler`, `drag-column-sorting`, `virtual-list`,
//! `auto-height`, `ajax`.

use antd_rune::data_display::table::{
    ColumnWidth, Table, TableColumn, TableFixed, TableSticky, TableSummaryCell,
    TableSummaryFixed, TableSummaryRow,
};
use antd_rune::prelude::*;
use rune::{Align, El, ScrollSpec, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct AdvRow {
    key: String,
    name: String,
    borrow: u32,
    repayment: u32,
    department: String,
}

fn adv_sample_rows(count: usize) -> Vec<AdvRow> {
    (0..count)
        .map(|i| AdvRow {
            key: format!("row-{i}"),
            name: format!("Member #{}", i + 1),
            borrow: 10 + (i as u32 * 7) % 90,
            repayment: 5 + (i as u32 * 5) % 60,
            department: if i % 2 == 0 {
                "Engineering".into()
            } else {
                "Design Systems".into()
            },
        })
        .collect()
}

#[derive(Clone)]
struct TableMoreLocal {
    drag_rows: Vec<AdvRow>,
    handle_rows: Vec<AdvRow>,
    col_order: Vec<String>,
    auto_dense_count: usize,
    virtual_scroll_seq: (String, u64),
    ajax_loading: bool,
    ajax_page: usize,
}

impl Default for TableMoreLocal {
    fn default() -> Self {
        Self {
            drag_rows: adv_sample_rows(4),
            handle_rows: adv_sample_rows(4),
            col_order: vec!["name".into(), "borrow".into(), "repayment".into(), "dept".into()],
            auto_dense_count: 2,
            virtual_scroll_seq: ("row-0".into(), 0),
            ajax_loading: false,
            ajax_page: 1,
        }
    }
}

/// Standalone route wrapper if inspected independently.
pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let boxes = more_code_boxes(s, cx);
    render_doc_page(
        meta,
        s,
        cx,
        false,
        boxes,
        vec![ApiRow::new("draggable_rows / draggable_columns / virtual_scroll", "行/列拖拽与虚拟滚动", "bool / Option<f32>", "-")],
        vec![TokenRow::new("stickyBg", "粘性表头与汇总背景", "Color", "colorFillAlter")],
    )
}

#[allow(clippy::too_many_lines)]
pub fn more_code_boxes(_s: &GalleryState, cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let st: TableMoreLocal = read_doc(cx, "more_state");
    let sticky_rows = adv_sample_rows(12);
    let total_borrow: u32 = sticky_rows.iter().map(|r| r.borrow).sum();
    let total_repay: u32 = sticky_rows.iter().map(|r| r.repayment).sum();

    // 1. sticky + summary
    let d_sticky_summary = el()
        .w_full()
        .h(250.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(
            Table::new(
                "tbl-doc-sticky",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Fixed(140.0), |r: &AdvRow| r.name.clone())
                        .fixed(TableFixed::Left),
                    TableColumn::text("borrow", "Borrow", ColumnWidth::Fixed(110.0), |r: &AdvRow| r.borrow.to_string()),
                    TableColumn::text("repay", "Repayment", ColumnWidth::Fixed(120.0), |r: &AdvRow| r.repayment.to_string()),
                    TableColumn::text("dept", "Department", ColumnWidth::Flex(1.0), |r: &AdvRow| r.department.clone()),
                ],
                &sticky_rows,
                |r| r.key.clone(),
            )
            .sticky_config(TableSticky::new().offset_header(0.0).offset_scroll(0.0))
            .summary_rows(vec![TableSummaryRow::new(vec![
                TableSummaryCell::new("Total"),
                TableSummaryCell::new(total_borrow.to_string()).align(Align::Start),
                TableSummaryCell::new(total_repay.to_string()).align(Align::Start),
                TableSummaryCell::new("Settled Summary"),
            ])
            .fixed(TableSummaryFixed::Bottom)])
            .build(cx),
        );

    // 2. drag-sorting (whole row)
    let d_drag_rows = Table::new(
        "tbl-doc-drag-rows",
        vec![
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &AdvRow| r.name.clone()),
            TableColumn::text("borrow", "Borrow", ColumnWidth::Fixed(100.0), |r: &AdvRow| r.borrow.to_string()),
            TableColumn::text("dept", "Department", ColumnWidth::Flex(1.0), |r: &AdvRow| r.department.clone()),
        ],
        &st.drag_rows,
        |r| r.key.clone(),
    )
    .draggable_rows(true)
    .on_row_reorder(|g: &mut GalleryState, order, _| {
        let ord = order.to_vec();
        mutate_doc::<TableMoreLocal>(g, "table", "more_state", |d| {
            d.drag_rows.sort_by_key(|r| ord.iter().position(|k| k == &r.key).unwrap_or(usize::MAX));
        });
    })
    .build(cx);

    // 3. drag-sorting-handler (grip handle column)
    let d_drag_handle = Table::new(
        "tbl-doc-drag-handle",
        vec![
            TableColumn::drag_handle_column("sort", "Drag"),
            TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &AdvRow| r.name.clone()),
            TableColumn::text("dept", "Department", ColumnWidth::Flex(1.0), |r: &AdvRow| r.department.clone()),
        ],
        &st.handle_rows,
        |r| r.key.clone(),
    )
    .draggable_rows(true)
    .on_row_reorder(|g: &mut GalleryState, order, _| {
        let ord = order.to_vec();
        mutate_doc::<TableMoreLocal>(g, "table", "more_state", |d| {
            d.handle_rows.sort_by_key(|r| ord.iter().position(|k| k == &r.key).unwrap_or(usize::MAX));
        });
    })
    .build(cx);

    // 4. drag-column-sorting
    let mut drag_cols = vec![
        TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &AdvRow| r.name.clone()),
        TableColumn::text("borrow", "Borrow", ColumnWidth::Fixed(100.0), |r: &AdvRow| r.borrow.to_string()),
        TableColumn::text("repayment", "Repay", ColumnWidth::Fixed(100.0), |r: &AdvRow| r.repayment.to_string()),
        TableColumn::text("dept", "Department", ColumnWidth::Flex(1.2), |r: &AdvRow| r.department.clone()),
    ];
    drag_cols.sort_by_key(|c| {
        st.col_order
            .iter()
            .position(|k| k == &c.key)
            .unwrap_or(usize::MAX)
    });
    let d_drag_cols = Table::new(
        "tbl-doc-drag-cols",
        drag_cols,
        &sticky_rows[..4],
        |r| r.key.clone(),
    )
    .draggable_columns(true)
    .on_col_reorder(|g: &mut GalleryState, order, _| {
        let ord = order.to_vec();
        mutate_doc::<TableMoreLocal>(g, "table", "more_state", |d| {
            d.col_order = ord;
        });
    })
    .build(cx);

    // 5. virtual-list + scroll_to
    let big_rows = adv_sample_rows(300);
    let d_virtual = col()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Scroll to #150")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TableMoreLocal>(g, "table", "more_state", |d| {
                                let seq = d.virtual_scroll_seq.1 + 1;
                                d.virtual_scroll_seq = ("row-149".into(), seq);
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Scroll Top")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TableMoreLocal>(g, "table", "more_state", |d| {
                                let seq = d.virtual_scroll_seq.1 + 1;
                                d.virtual_scroll_seq = ("row-0".into(), seq);
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            Table::new(
                "tbl-doc-virtual",
                vec![
                    TableColumn::text("name", "Member (300 rows)", ColumnWidth::Flex(1.0), |r: &AdvRow| r.name.clone()),
                    TableColumn::text("borrow", "Borrow", ColumnWidth::Fixed(100.0), |r: &AdvRow| r.borrow.to_string()),
                    TableColumn::text("dept", "Department", ColumnWidth::Flex(1.2), |r: &AdvRow| r.department.clone()),
                ],
                &big_rows,
                |r| r.key.clone(),
            )
            .virtual_scroll(220.0)
            .virtual_row_height(38.0)
            .scroll_to(st.virtual_scroll_seq.0.clone(), st.virtual_scroll_seq.1)
            .build(cx),
        );

    // 6. auto-height + ajax loading
    let ah_rows = adv_sample_rows(st.auto_dense_count);
    let d_auto_ajax = col()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Toggle 2 / 10 Rows (autoHeight)")
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TableMoreLocal>(g, "table", "more_state", |d| {
                                d.auto_dense_count = if d.auto_dense_count == 2 { 10 } else { 2 };
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new(if st.ajax_loading { "Finish Fetch" } else { "Simulate Ajax Fetch" })
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| {
                            mutate_doc::<TableMoreLocal>(g, "table", "more_state", |d| {
                                d.ajax_loading = !d.ajax_loading;
                                if !d.ajax_loading {
                                    d.ajax_page = (d.ajax_page % 3) + 1;
                                }
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            Table::new(
                "tbl-doc-auto-ajax",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &AdvRow| r.name.clone()),
                    TableColumn::text("borrow", "Borrow", ColumnWidth::Fixed(100.0), |r: &AdvRow| r.borrow.to_string()),
                    TableColumn::text("dept", "Department", ColumnWidth::Flex(1.0), |r: &AdvRow| r.department.clone()),
                ],
                &ah_rows,
                |r| r.key.clone(),
            )
            .scroll_y(200.0)
            .auto_height(true)
            .loading(st.ajax_loading)
            .pagination(st.ajax_page, 5, 15)
            .on_page_change(|g: &mut GalleryState, p, _| {
                mutate_doc::<TableMoreLocal>(g, "table", "more_state", |d| {
                    d.ajax_page = p;
                });
            })
            .build(cx),
        );

    vec![
        CodeBoxSpec::new("tbl-sticky", "吸顶表头与固定汇总栏 (sticky / summary)", "滚动容器内吸顶表头与底部汇总行对齐显示。", "Table::new(...).sticky_config(...).summary_rows(...)", d_sticky_summary),
        CodeBoxSpec::new("tbl-drag-sorting", "整行拖拽排序 (drag-sorting)", "拖拽任意行重新排序，按 Escape 取消回滚。", "Table::new(...).draggable_rows(true).on_row_reorder(...)", d_drag_rows),
        CodeBoxSpec::new("tbl-drag-sorting-handler", "拖拽手柄排序 (drag-sorting-handler)", "使用 TableColumn::drag_handle_column 指定手柄列拖动重排。", "TableColumn::drag_handle_column(\"sort\", \"Drag\")", d_drag_handle),
        CodeBoxSpec::new("tbl-drag-column-sorting", "列拖拽重排 (drag-column-sorting)", "横向拖拽表头列动态交换列顺序，按 Escape 取消回滚。", "Table::new(...).draggable_columns(true).on_col_reorder(...)", d_drag_cols),
        CodeBoxSpec::new("tbl-virtual-list", "虚拟列表 (virtual-list)", "virtual_rows_erased 驱动大数据集有界节点挂载并支持 scroll_to。", "Table::new(...).virtual_scroll(220.0).scroll_to(...)", d_virtual),
        CodeBoxSpec::new("tbl-auto-height-ajax", "自适应最大高度与异步分页 (auto-height / ajax)", "少量行自适应高度、超限垂直滚动，并支持 loading 遮罩切换。", "Table::new(...).scroll_y(200.0).auto_height(true).loading(...)", d_auto_ajax),
    ]
}
