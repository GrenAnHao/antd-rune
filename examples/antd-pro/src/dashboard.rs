//! Dashboard KPIs, telemetry metrics, incident timeline, and calendar for `antd-pro`.

use antd_rune::desktop::{ContextMenu, ContextMenuArea, ContextMenuItem, StandardEditAction};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::locale::ProAppLocale;
use crate::{ProRoute, ProState};

pub fn view(s: &ProState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = cx.locale_ext::<ProAppLocale>();
    let banner = Alert::new(loc.dash_banner)
        .key("pro-dash-banner")
        .alert_type(AlertType::Info)
        .show_icon(true)
        .action(
            Button::new(loc.dash_inspect_release)
                .key("pro-dash-wiz-btn")
                .size(ComponentSize::Small)
                .primary()
                .on_press(|st: &mut ProState| st.route = ProRoute::ReleaseWizard)
                .build(cx),
        )
        .build(cx);

    let open_count = s.orders.iter().filter(|w| w.status != BadgeStatus::Success).count();
    let kpi_row = Row::new()
        .key("pro-dash-kpis")
        .gutter(14.0, 14.0)
        .col(Col::new(
            6,
            Card::new()
                .key("kpi-orders")
                .child(
                    col()
                        .gap(8.0)
                        .child(Statistic::new(loc.kpi_orders, format!("{open_count}")).prefix(&icons::FORM_ICON).build(cx))
                        .child(row().child(Tag::new("+12% WoW").color(TagColor::Processing).build(cx)))
                        .child(Progress::new(68.0).show_info(false).build(cx)),
                )
                .build(cx),
        ).xs(24).sm(12).xl(6))
        .col(Col::new(
            6,
            Card::new()
                .key("kpi-uptime")
                .child(
                    col()
                        .gap(8.0)
                        .child(Statistic::new(loc.kpi_uptime, "99.98").suffix("%").value_color(theme.success.base).build(cx))
                        .child(row().child(Tag::new("SLA Met").color(TagColor::Success).build(cx)))
                        .child(Progress::new(99.0).stroke_color(theme.success.base).show_info(false).build(cx)),
                )
                .build(cx),
        ).xs(24).sm(12).xl(6))
        .col(Col::new(
            6,
            Card::new()
                .key("kpi-p99")
                .child(
                    col()
                        .gap(8.0)
                        .child(Statistic::new(loc.kpi_p99, "14.2").suffix("ms").build(cx))
                        .child(row().child(Tag::new("-2.1 ms").color(TagColor::Success).build(cx)))
                        .child(Progress::new(82.0).steps(6).stroke_color(theme.primary.base).build(cx)),
                )
                .build(cx),
        ).xs(24).sm(12).xl(6))
        .col(Col::new(
            6,
            Card::new()
                .key("kpi-quota")
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(
                            col()
                                .gap(6.0)
                                .items_start()
                                .child(Statistic::new(loc.kpi_quota, "74%").build(cx))
                                .child(Tag::new("Nominal").preset(PresetColor::Blue).build(cx)),
                        )
                        .child(Progress::new(74.0).progress_type(ProgressType::Circle).size(64.0).build(cx)),
                )
                .build(cx),
        ).xs(24).sm(12).xl(6))
        .build(cx);

    let telemetry_card = ContextMenuArea::new(
        "pro-dash-cm-area",
        Card::new()
            .key("pro-dash-telemetry")
            .title(loc.dash_telemetry_title)
        .extra(
            Segmented::new(
                "pro-dash-tf",
                vec![
                    SegmentedOption::new("24h", "24h"),
                    SegmentedOption::new("7d", "7d"),
                    SegmentedOption::new("30d", "30d"),
                ],
                s.timeframe.clone(),
            )
            .size(ComponentSize::Small)
            .on_change(|st: &mut ProState, v, _| st.timeframe = v.to_owned())
            .build(cx),
        )
        .child(
            col()
                .gap(14.0)
                .child(
                    Splitter::new(
                        "pro-dash-split",
                        col()
                            .w_full()
                            .padding(10.0)
                            .gap(10.0)
                            .child(text(format!("Window: {}", s.timeframe)).font(theme.font_strong()).color(theme.color_text))
                            .child(
                                col()
                                    .gap(4.0)
                                    .child(text("API Gateway CPU (62%)").font(theme.font_sm()).color(theme.color_text_secondary))
                                    .child(Progress::new(62.0).build(cx)),
                            )
                            .child(
                                col()
                                    .gap(4.0)
                                    .child(text("Worker Memory (78%)").font(theme.font_sm()).color(theme.color_text_secondary))
                                    .child(Progress::new(78.0).stroke_color(theme.warning.base).build(cx)),
                            )
                            .child(
                                col()
                                    .gap(4.0)
                                    .child(text("Cache Hit Rate (96%)").font(theme.font_sm()).color(theme.color_text_secondary))
                                    .child(Progress::new(96.0).stroke_color(theme.success.base).build(cx)),
                            ),
                        col()
                            .w_full()
                            .padding(10.0)
                            .gap(8.0)
                            .child(text("Production SLA Summary").font(theme.font_strong()).color(theme.color_text))
                            .child(
                                Descriptions::new(vec![
                                    DescriptionItem::text_ctx("Primary Region", "cn-hangzhou-a", cx),
                                    DescriptionItem::text_ctx("Active Pods", "148 / 160", cx),
                                    DescriptionItem::custom("Ingress", Badge::status(BadgeStatus::Success, "TLS 1.3").build(cx)),
                                ])
                                .column(1)
                                .bordered(true)
                                .build(cx),
                            ),
                    )
                    .bind(|st: &mut ProState| &mut st.split_ratio)
                    .ratio(s.split_ratio)
                    .build(cx),
                ),
        )
        .build(cx),
    )
    .menu(
        ContextMenu::new("pro-dash-cm")
            .item(ContextMenuItem::new("refresh", loc.cm_refresh_metrics).icon(&icons::RELOAD))
            .item(ContextMenuItem::new("open-grid", loc.cm_open_grid).icon(&icons::TABLE_ICON))
            .item(ContextMenuItem::edit(StandardEditAction::Copy))
            .item(ContextMenuItem::divider())
            .item(ContextMenuItem::new("toggle-dark", loc.cm_toggle_dark).icon(&icons::MOON))
            .on_select::<ProState>(|st, id, _| {
                st.cm_last_action = id.to_owned();
                match id {
                    "refresh" => {
                        st.dash_live_mode = !st.dash_live_mode;
                        st.messages.info("Telemetry snapshot refreshed");
                    }
                    "open-grid" => st.route = ProRoute::LiveGrid,
                    "toggle-dark" => st.dark = !st.dark,
                    "copy" => {
                        let summary = format!("Cluster=99.98%\tP99=14.2ms\tWindow={}", st.timeframe);
                        let _ = st.host.write_clipboard_text(&summary);
                        st.grid_last_tsv = summary;
                    }
                    _ => {}
                }
            }),
    )
    .build(cx);

    let activity_col = col()
        .gap(14.0)
        .child(
            Card::new()
                .key("pro-dash-timeline")
                .title(loc.dash_timeline_title)
                .child(
                    Timeline::new(vec![
                        TimelineItem::new("Canary v6.12.0 promoted to 100%").label("14:22 UTC").color(TimelineColor::Green),
                        TimelineItem::new("Ingress TLS rotation completed").label("11:05 UTC").color(TimelineColor::Blue),
                        TimelineItem::new("WO-1042 worker pool scaled to 16 replicas").label("08:40 UTC").color(TimelineColor::Blue),
                        TimelineItem::new("Scheduled backup verification awaiting window").label("Tonight").color(TimelineColor::Gray),
                    ])
                    .key("pro-dash-tl")
                    .build(cx),
                )
                .build(cx),
        )
        .child(
            Card::new()
                .key("pro-dash-cal-card")
                .title(loc.dash_calendar_title)
                .child(
                    Calendar::new("pro-dash-cal", s.selected_day)
                        .fullscreen(false)
                        .on_select(|st: &mut ProState, d, _| st.selected_day = d)
                        .on_month_step(|st: &mut ProState, d, _| st.selected_day = d)
                        .build(cx),
                )
                .build(cx),
        );

    col()
        .w_full()
        .gap(16.0)
        .child(banner)
        .child(kpi_row)
        .child(
            Row::new()
                .gutter(14.0, 14.0)
                .col(Col::new(15, telemetry_card).xs(24).lg(15))
                .col(Col::new(9, activity_col).xs(24).lg(9))
                .build(cx),
        )
}
