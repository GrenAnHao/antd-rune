//! Interactive Desktop Showcase for `VirtualDataGrid` (`desktop-data-grid`).

use antd_rune::desktop::{
    GridAlign, GridColumn, GridFilterOption, GridPin, GridRows, VirtualDataGrid,
};
use antd_rune::icons;
use antd_rune::locale::is_zh_cn_tag;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::desktop_docs::state::GridServiceRow;
use crate::state::GalleryState;

fn status_tag_color(status: &str) -> TagColor {
    match status {
        "Healthy" => TagColor::Success,
        "Degraded" => TagColor::Warning,
        _ => TagColor::Error,
    }
}

pub fn doc_data_grid(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = is_zh_cn_tag(cx.locale().lang_tag());
    let ds = &s.desktop;

    // 1. 100k Lazy VirtualDataGrid with pinned columns, sticky header, resize, sort, filter & TSV copy (`ddg-virtual-100k`)
    let rows_100k = GridRows::lazy(ds.grid_row_count, GridServiceRow::synth);
    let columns_100k = vec![
        GridColumn::text("id", if is_zh { "节点 ID" } else { "Node ID" }, |r: &GridServiceRow| r.id.clone())
            .width(112.0)
            .min_width(92.0)
            .fixed(GridPin::Left)
            .sorter(|a, b| a.index.cmp(&b.index)),
        GridColumn::text("service", if is_zh { "微服务" } else { "Service" }, |r: &GridServiceRow| r.service.to_owned())
            .width(148.0)
            .min_width(104.0)
            .sorter(|a, b| a.service.cmp(b.service))
            .filters([
                GridFilterOption::new("gpu-compositor", "gpu-compositor"),
                GridFilterOption::new("rune-text-shaper", "rune-text-shaper"),
                GridFilterOption::new("layout-solver", "layout-solver"),
                GridFilterOption::new("dx12-swapchain", "dx12-swapchain"),
            ])
            .on_filter(|r, v| r.service == v),
        GridColumn::text("region", if is_zh { "区域" } else { "Region" }, |r: &GridServiceRow| r.region.to_owned())
            .width(96.0)
            .filters([
                GridFilterOption::new("hz-1", "hz-1"),
                GridFilterOption::new("sh-2", "sh-2"),
                GridFilterOption::new("us-west", "us-west"),
                GridFilterOption::new("eu-central", "eu-central"),
            ])
            .on_filter(|r, v| r.region == v),
        GridColumn::text("latency", if is_zh { "延迟 (ms)" } else { "Latency" }, |r: &GridServiceRow| {
            format!("{} ms", r.latency_ms)
        })
        .width(98.0)
        .numeric(true)
        .align(GridAlign::Right)
        .sorter(|a, b| a.latency_ms.cmp(&b.latency_ms)),
        GridColumn::text("qps", "QPS", |r: &GridServiceRow| r.qps.to_string())
            .width(86.0)
            .numeric(true)
            .align(GridAlign::Right)
            .sorter(|a, b| a.qps.cmp(&b.qps)),
        GridColumn::new("status", if is_zh { "健康度" } else { "Health" })
            .width(108.0)
            .fixed(GridPin::Right)
            .cell_text(|r: &GridServiceRow, _| r.status.to_owned())
            .render(|r: &GridServiceRow, _, cell_cx| {
                Tag::new(r.status).color(status_tag_color(r.status)).build(cell_cx)
            }),
    ];

    let grid_main = VirtualDataGrid::new("ddg-main-grid", columns_100k, rows_100k, |r| r.id.clone())
        .selection_mode(SelectionMode::Multiple)
        .selected_indices(ds.grid_selected.iter().copied())
        .sort_state(ds.grid_sort.clone())
        .column_widths(ds.grid_widths.clone())
        .pinned_columns(ds.grid_pins.clone())
        .filters(ds.grid_filters.clone())
        .is_row_disabled(|r, _| r.disabled)
        .height(340.0)
        .striped(true)
        .copy_enabled(true)
        .on_selection_change::<GalleryState>(|st, sel, _| {
            st.desktop.grid_selected = sel.to_vec();
        })
        .on_sort::<GalleryState>(|st, sort, _| {
            st.desktop.grid_sort = sort.cloned();
        })
        .on_column_resize::<GalleryState>(|st, col_id, w, _| {
            st.desktop.grid_widths.insert(col_id.to_owned(), w);
        })
        .on_pin_change::<GalleryState>(|st, col_id, pin, _| {
            st.desktop.grid_pins.insert(col_id.to_owned(), pin);
        })
        .on_filter_change::<GalleryState>(|st, col_id, vals, _| {
            if vals.is_empty() {
                st.desktop.grid_filters.remove(col_id);
            } else {
                st.desktop.grid_filters.insert(col_id.to_owned(), vals.to_vec());
            }
        })
        .on_copy::<GalleryState>(|st, tsv, _| {
            st.desktop.grid_last_tsv = tsv.to_owned();
        })
        .build(cx);

    let toolbar = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Segmented::new(
                "ddg-count-seg",
                vec![
                    SegmentedOption::new("100k", if is_zh { "100,000 行 · 虚拟滚动" } else { "100,000 Rows" }),
                    SegmentedOption::new("1k", if is_zh { "1,000 行" } else { "1,000 Rows" }),
                ],
                if ds.grid_row_count >= 100_000 { "100k" } else { "1k" },
            )
            .on_change(|st: &mut GalleryState, val, _| {
                st.desktop.grid_row_count = if val == "100k" { 100_000 } else { 1_000 };
            })
            .build(cx),
        )
        .child(Tag::new(format!(
            "{}: {}",
            if is_zh { "已选行数" } else { "Selected" },
            ds.grid_selected.len()
        )).color(TagColor::Processing).build(cx))
        .child(
            Button::new(if is_zh { "重置列宽与固定列" } else { "Reset Columns" })
                .key("ddg-reset-cols-btn")
                .size(ComponentSize::Small)
                .icon(&icons::RELOAD)
                .on_press(|st: &mut GalleryState| {
                    st.desktop.grid_widths.clear();
                    st.desktop.grid_sort = None;
                    st.desktop.grid_filters.clear();
                    st.desktop.grid_pins.clear();
                    st.desktop.grid_pins.insert("id".into(), GridPin::Left);
                    st.desktop.grid_pins.insert("status".into(), GridPin::Right);
                })
                .build(cx),
        );

    let d_virtual = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(toolbar)
        .child(grid_main)
        .child(
            text(if ds.grid_last_tsv.is_empty() {
                if is_zh {
                    "提示：按住表头右边缘拖动列宽，按 Escape 可立即回滚；双击分隔线自动适配内容宽度；选中行后按 Ctrl+C / Copy 导出 TSV。"
                } else {
                    "Tip: Drag column dividers to resize (Escape cancels & rolls back), double-click to auto-fit, or copy selected rows as TSV."
                }.to_owned()
            } else {
                format!(
                    "{}: {}",
                    if is_zh { "最近 TSV 复制" } else { "Last Copied TSV" },
                    ds.grid_last_tsv.replace('\t', " | ").replace('\n', " / ")
                )
            })
            .key("ddg-tsv-preview")
            .font(theme.font_sm())
            .color(theme.color_text_secondary)
            .wrap(),
        );

    // 2. Interactive Nested `Select` Cell Demo (`ddg-interactive-cells`)
    let cell_rows: Vec<GridServiceRow> = (0..12).map(GridServiceRow::synth).collect();
    let tier_overrides = ds.grid_tier_overrides.clone();
    let cell_cols = vec![
        GridColumn::text("id", "ID", |r: &GridServiceRow| r.id.clone()).width(118.0),
        GridColumn::text("service", if is_zh { "组件服务" } else { "Service" }, |r: &GridServiceRow| r.service.to_owned()).width(156.0),
        GridColumn::new("tier", if is_zh { "调度等级 (嵌套 Select)" } else { "Tier (Nested Select)" })
            .width(172.0)
            .cell_text(move |r: &GridServiceRow, _| {
                tier_overrides.get(&r.index).map_or(r.tier, String::as_str).to_owned()
            })
            .render({
                let overrides = ds.grid_tier_overrides.clone();
                move |r: &GridServiceRow, _, cell_cx| {
                    let cur = overrides.get(&r.index).map_or(r.tier, String::as_str).to_owned();
                    let row_idx = r.index;
                    Select::new(
                        format!("ddg-cell-tier-{}", r.id),
                        vec![
                            SelectOption::new("Standard", "Standard"),
                            SelectOption::new("Priority", "Priority"),
                            SelectOption::new("Dedicated", "Dedicated"),
                        ],
                    )
                    .value(Some(cur.as_str()))
                    .size(ComponentSize::Small)
                    .width(142.0)
                    .on_choose::<GalleryState>(move |st, val, _| {
                        st.desktop.grid_tier_overrides.insert(row_idx, val.to_owned());
                    })
                    .build(cell_cx)
                }
            }),
        GridColumn::new("status", if is_zh { "状态" } else { "Status" })
            .width(116.0)
            .cell_text(|r: &GridServiceRow, _| r.status.to_owned())
            .render(|r: &GridServiceRow, _, cell_cx| {
                Tag::new(r.status).color(status_tag_color(r.status)).build(cell_cx)
            }),
    ];

    let d_cells = VirtualDataGrid::new("ddg-cells-grid", cell_cols, cell_rows, |r| r.id.clone())
        .selection_mode(SelectionMode::Single)
        .cell_selection(true)
        .height(260.0)
        .row_height(38.0)
        .build(cx);

    let demos = vec![
        CodeBoxSpec::new(
            "ddg-virtual-100k",
            if is_zh { "十万行 O(viewport) 虚拟数据网格" } else { "100,000-Row O(viewport) VirtualDataGrid" },
            if is_zh {
                "使用 GridRows::lazy 惰性生成 10 万行数据，仅挂载可视窗口及缓冲区行节点；支持左/右固定列、拖拽调宽与 Escape 回滚、排序筛选与 TSV 复制。"
            } else {
                "Renders 100,000 lazy rows with O(viewport) element count, pinned left/right columns, Escape-rollback resizing, sorting/filtering, and TSV copy."
            },
            r#"let rows = GridRows::lazy(100_000, GridServiceRow::synth);
VirtualDataGrid::new("grid", cols, rows, |r| r.id.clone())
    .height(340.0)
    .copy_enabled(true)
    .on_copy::<AppState>(|s, tsv, _| s.last_tsv = tsv.to_owned())
    .build(cx)"#,
            d_virtual,
        ),
        CodeBoxSpec::new(
            "ddg-interactive-cells",
            if is_zh { "单元格嵌套 Select 与单元格焦点选择" } else { "Nested Select Cells & Cell Selection" },
            if is_zh {
                "自定义单元格渲染函数直接接收 &UiCtx，可无痛嵌套完整交互型 Select、Tag 等 Ant Design 组件，且保持虚拟滚动销毁恢复零泄漏。"
            } else {
                "Custom cell renderers receive &UiCtx so interactive Ant Design widgets like Select embed cleanly with WidgetStore isolation."
            },
            r#"GridColumn::new("tier", "Tier")
    .render(|row, _, cell_cx| Select::new(row.id, opts).value(Some(tier)).build(cell_cx))"#,
            d_cells,
        ),
    ];

    let api_rows = vec![
        ApiRow::new("GridRows::lazy", if is_zh { "O(1) 惰性十万行数据源" } else { "O(1) lazy row generator" }, "GridRows<T>", "-"),
        ApiRow::new("fixed(GridPin)", if is_zh { "左/右固定列锁死区域" } else { "Left/Right column pinning" }, "GridPin", "None"),
        ApiRow::new("on_column_resize::<S>", if is_zh { "1:1 列宽调整（Esc回滚 / 双击自适应）" } else { "Resize callback with Escape rollback" }, "Fn(&mut S, &str, f32, &mut Tx)", "-"),
        ApiRow::new("on_copy::<S>", if is_zh { "Mod+C / 按钮复制选区 TSV" } else { "TSV selection copy callback" }, "Fn(&mut S, &str, &mut Tx)", "-"),
    ];

    let token_rows = vec![
        TokenRow::new("font_tabular", if is_zh { "数值列等宽数字字体 (tnum)" } else { "Tabular numeric font" }, "TextStyle", "tnum 1"),
        TokenRow::new("primary.bg", if is_zh { "选区行高亮背景" } else { "Selected row tint" }, "Color", "primary.bg"),
    ];

    render_doc_page(meta, s, cx, false, demos, api_rows, token_rows)
}
