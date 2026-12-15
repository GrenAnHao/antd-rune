//! High-density `ProToolbar` + `VirtualDataGrid` + `ContextMenuArea` route (`ProRoute::LiveGrid`)
//! for `antd-pro`.

use antd_rune::desktop::{
    ContextMenu, ContextMenuArea, ContextMenuItem, GridAlign, GridColumn, GridFilterOption,
    GridPin, GridRows, StandardEditAction, VirtualDataGrid,
};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, text};

use crate::locale::ProAppLocale;
use crate::{ProRoute, ProState};

/// Synthetic high-volume cluster event row generated lazily for `O(viewport)` scrolling.
#[derive(Clone, Debug)]
pub struct TelemetryEventRow {
    pub id: String,
    pub index: usize,
    pub service: &'static str,
    pub region: &'static str,
    pub tier: &'static str,
    pub latency_ms: u32,
    pub status: &'static str,
    pub disabled: bool,
}

const SERVICES: [&str; 5] = [
    "api-gateway",
    "gpu-scheduler",
    "auth-core",
    "edge-router",
    "metrics-ingest",
];
const REGIONS: [&str; 4] = ["cn-hangzhou-a", "cn-shanghai-b", "us-west-2", "eu-central-1"];
const TIERS: [&str; 3] = ["Standard", "Priority", "Critical"];
const STATUSES: [&str; 3] = ["Healthy", "Degraded", "Alert"];

impl TelemetryEventRow {
    pub fn synth(index: usize) -> Self {
        Self {
            id: format!("EVT-{:06}", index + 1),
            index,
            service: SERVICES[index % SERVICES.len()],
            region: REGIONS[(index / 3) % REGIONS.len()],
            tier: TIERS[(index / 5) % TIERS.len()],
            latency_ms: ((index * 19 + 7) % 140) as u32 + 3,
            status: STATUSES[(index / 13) % STATUSES.len()],
            disabled: index % 29 == 28,
        }
    }
}

fn status_tag(status: &str) -> TagColor {
    match status {
        "Healthy" => TagColor::Success,
        "Degraded" => TagColor::Warning,
        _ => TagColor::Error,
    }
}

pub fn view(s: &ProState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = cx.locale_ext::<ProAppLocale>();

    let rows = GridRows::lazy(s.grid_row_count, TelemetryEventRow::synth);
    let overrides = s.grid_tier_overrides.clone();
    let cols = vec![
        GridColumn::text("id", loc.grid_col_id, |r: &TelemetryEventRow| r.id.clone())
            .width(118.0)
            .min_width(96.0)
            .fixed(GridPin::Left)
            .sorter(|a, b| a.index.cmp(&b.index)),
        GridColumn::text("service", loc.grid_col_service, |r: &TelemetryEventRow| {
            r.service.to_owned()
        })
        .width(152.0)
        .sorter(|a, b| a.service.cmp(b.service))
        .filters([
            GridFilterOption::new("api-gateway", "api-gateway"),
            GridFilterOption::new("gpu-scheduler", "gpu-scheduler"),
            GridFilterOption::new("auth-core", "auth-core"),
        ])
        .on_filter(|r, val| r.service == val),
        GridColumn::text("region", loc.grid_col_region, |r: &TelemetryEventRow| {
            r.region.to_owned()
        })
        .width(136.0)
        .filters([
            GridFilterOption::new("cn-hangzhou-a", "cn-hangzhou-a"),
            GridFilterOption::new("cn-shanghai-b", "cn-shanghai-b"),
            GridFilterOption::new("us-west-2", "us-west-2"),
        ])
        .on_filter(|r, val| r.region == val),
        GridColumn::new("tier", loc.grid_col_tier)
            .width(154.0)
            .cell_text(move |r: &TelemetryEventRow, _| {
                overrides
                    .get(&r.index)
                    .map_or(r.tier, String::as_str)
                    .to_owned()
            })
            .render({
                let ov = s.grid_tier_overrides.clone();
                move |r: &TelemetryEventRow, _, cell_cx| {
                    let cur = ov
                        .get(&r.index)
                        .map_or(r.tier, String::as_str)
                        .to_owned();
                    let row_idx = r.index;
                    Select::new(
                        format!("pro-grid-tier-{}", r.id),
                        vec![
                            SelectOption::new("Standard", "Standard"),
                            SelectOption::new("Priority", "Priority"),
                            SelectOption::new("Critical", "Critical"),
                        ],
                    )
                    .value(Some(cur.as_str()))
                    .size(ComponentSize::Small)
                    .width(126.0)
                    .on_choose::<ProState>(move |st, val, _| {
                        st.grid_tier_overrides.insert(row_idx, val.to_owned());
                    })
                    .build(cell_cx)
                }
            }),
        GridColumn::text("latency", loc.grid_col_latency, |r: &TelemetryEventRow| {
            format!("{} ms", r.latency_ms)
        })
        .width(96.0)
        .numeric(true)
        .align(GridAlign::Right)
        .sorter(|a, b| a.latency_ms.cmp(&b.latency_ms)),
        GridColumn::new("status", loc.grid_col_status)
            .width(114.0)
            .fixed(GridPin::Right)
            .cell_text(|r: &TelemetryEventRow, _| r.status.to_owned())
            .render(|r: &TelemetryEventRow, _, cell_cx| {
                Tag::new(r.status).color(status_tag(r.status)).build(cell_cx)
            }),
    ];

    let grid = VirtualDataGrid::new("pro-live-grid", cols, rows, |r| r.id.clone())
        .selection_mode(SelectionMode::Multiple)
        .selected_indices(s.grid_selected.iter().copied())
        .sort_state(s.grid_sort.clone())
        .column_widths(s.grid_widths.clone())
        .pinned_columns(s.grid_pins.clone())
        .filters(s.grid_filters.clone())
        .is_row_disabled(|r, _| r.disabled)
        .height(420.0)
        .row_height(38.0)
        .striped(true)
        .copy_enabled(true)
        .on_selection_change::<ProState>(|st, sel, _| {
            st.grid_selected = sel.to_vec();
        })
        .on_sort::<ProState>(|st, sort, _| {
            st.grid_sort = sort.cloned();
        })
        .on_column_resize::<ProState>(|st, col_id, w, _| {
            st.grid_widths.insert(col_id.to_owned(), w);
        })
        .on_pin_change::<ProState>(|st, col_id, pin, _| {
            st.grid_pins.insert(col_id.to_owned(), pin);
        })
        .on_filter_change::<ProState>(|st, col_id, vals, _| {
            if vals.is_empty() {
                st.grid_filters.remove(col_id);
            } else {
                st.grid_filters.insert(col_id.to_owned(), vals.to_vec());
            }
        })
        .on_copy::<ProState>(|st, tsv, _| {
            st.grid_last_tsv = tsv.to_owned();
            st.messages.success("Copied grid rows TSV to clipboard");
        })
        .build(cx);

    let grid_area = ContextMenuArea::new("pro-grid-cm-area", grid)
        .menu(
            ContextMenu::new("pro-grid-cm")
                .item(ContextMenuItem::edit(StandardEditAction::Copy))
                .item(ContextMenuItem::new("new-wo", loc.cm_new_order).icon(&icons::PLUS))
                .item(ContextMenuItem::divider())
                .item(ContextMenuItem::new("reset-filters", loc.cm_reset_filters).icon(&icons::RELOAD))
                .on_select::<ProState>(|st, id, _| {
                    st.cm_last_action = id.to_owned();
                    match id {
                        "new-wo" => {
                            st.route = ProRoute::WorkOrders;
                            st.modal_open = true;
                        }
                        "reset-filters" => {
                            st.grid_filters.clear();
                            st.grid_sort = None;
                            st.grid_widths.clear();
                        }
                        "copy" => {
                            let msg = format!("EVT-SUMMARY\tselected={}", st.grid_selected.len());
                            let _ = st.host.write_clipboard_text(&msg);
                            st.grid_last_tsv = msg;
                            st.messages.info("Copied event selection summary");
                        }
                        _ => {}
                    }
                }),
        )
        .build(cx);

    let toolbar = ProToolbar::new("pro-grid-toolbar")
        .title(loc.grid_title)
        .total_count(s.grid_row_count)
        .bordered(true)
        .show_search(false)
        .view_options(vec![
            ProToolbarViewOption::new("20k", loc.grid_rows_btn_20k),
            ProToolbarViewOption::new("1k", loc.grid_rows_btn_1k),
        ])
        .active_view(if s.grid_row_count >= 20_000 { "20k" } else { "1k" })
        .on_view_change(|st: &mut ProState, val, _| {
            st.grid_row_count = if val == "20k" { 20_000 } else { 1_000 };
        })
        .show_density(true)
        .density(s.density)
        .on_density_change(|st: &mut ProState, d, _| {
            st.density = d;
            st.compact = d.is_compact();
        })
        .show_reset(true)
        .on_reset(|st: &mut ProState, _| {
            st.grid_filters.clear();
            st.grid_sort = None;
            st.grid_widths.clear();
        })
        .selected_count(s.grid_selected.len())
        .on_clear_selection(|st: &mut ProState, _| st.grid_selected.clear())
        .bulk_action(
            ProBulkAction::new("copy-tsv", loc.cm_copy_summary)
                .icon(&icons::COPY)
                .on_press::<ProState>(|st, _| {
                    let tsv = st
                        .grid_selected
                        .iter()
                        .map(|idx| {
                            let r = TelemetryEventRow::synth(*idx);
                            format!("{}\t{}\t{}\t{}ms", r.id, r.service, r.region, r.latency_ms)
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    let _ = st.host.write_clipboard_text(&tsv);
                    st.grid_last_tsv = tsv;
                    st.messages.success("Copied selected grid summary TSV");
                }),
        )
        .build(cx);

    let grid_card = Card::new()
        .key("pro-live-grid-card")
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(10.0)
                .child(grid_area)
                .child(
                    text(loc.grid_hint)
                        .font(theme.font_sm())
                        .color(theme.color_text_secondary)
                        .wrap(),
                ),
        )
        .build(cx);

    col().w_full().gap(16.0).child(toolbar).child(grid_card)
}
