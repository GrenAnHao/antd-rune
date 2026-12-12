//! Dashboard KPIs, telemetry metrics, incident timeline, and calendar for `antd-pro`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::ProState;

pub fn view(s: &ProState, theme: &AntTheme) -> El {
    let banner = Alert::new("Cluster v6.12 Canary Healthy — Zero P1 Incidents in Last 24 Hours")
        .key("pro-dash-banner")
        .alert_type(AlertType::Info)
        .show_icon(true)
        .action(
            Button::new("Inspect Release")
                .key("pro-dash-wiz-btn")
                .size(ComponentSize::Small)
                .primary()
                .on_press(|st: &mut ProState| st.route = crate::ProRoute::ReleaseWizard)
                .build(theme),
        )
        .build(theme);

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
                        .child(Statistic::new("Active Work Orders", format!("{open_count}")).prefix(&icons::FORM_ICON).build(theme))
                        .child(row().child(Tag::new("+12% WoW").color(TagColor::Processing).build(theme)))
                        .child(Progress::new(68.0).show_info(false).build(theme)),
                )
                .build(theme),
        ).xs(24).sm(12).xl(6))
        .col(Col::new(
            6,
            Card::new()
                .key("kpi-uptime")
                .child(
                    col()
                        .gap(8.0)
                        .child(Statistic::new("Cluster Availability", "99.98").suffix("%").value_color(theme.success.base).build(theme))
                        .child(row().child(Tag::new("SLA Met").color(TagColor::Success).build(theme)))
                        .child(Progress::new(99.0).stroke_color(theme.success.base).show_info(false).build(theme)),
                )
                .build(theme),
        ).xs(24).sm(12).xl(6))
        .col(Col::new(
            6,
            Card::new()
                .key("kpi-p99")
                .child(
                    col()
                        .gap(8.0)
                        .child(Statistic::new("Gateway P99", "14.2").suffix("ms").build(theme))
                        .child(row().child(Tag::new("-2.1 ms").color(TagColor::Success).build(theme)))
                        .child(Progress::new(82.0).steps(6).stroke_color(theme.primary.base).build(theme)),
                )
                .build(theme),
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
                                .child(Statistic::new("GPU Capacity", "74%").build(theme))
                                .child(Tag::new("Nominal").preset(PresetColor::Blue).build(theme)),
                        )
                        .child(Progress::new(74.0).progress_type(ProgressType::Circle).size(64.0).build(theme)),
                )
                .build(theme),
        ).xs(24).sm(12).xl(6))
        .build(theme);

    let telemetry_card = Card::new()
        .key("pro-dash-telemetry")
        .title("Region Telemetry & Quota Breakdown")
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
            .build(theme),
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
                                    .child(Progress::new(62.0).build(theme)),
                            )
                            .child(
                                col()
                                    .gap(4.0)
                                    .child(text("Worker Memory (78%)").font(theme.font_sm()).color(theme.color_text_secondary))
                                    .child(Progress::new(78.0).stroke_color(theme.warning.base).build(theme)),
                            )
                            .child(
                                col()
                                    .gap(4.0)
                                    .child(text("Cache Hit Rate (96%)").font(theme.font_sm()).color(theme.color_text_secondary))
                                    .child(Progress::new(96.0).stroke_color(theme.success.base).build(theme)),
                            ),
                        col()
                            .w_full()
                            .padding(10.0)
                            .gap(8.0)
                            .child(text("Production SLA Summary").font(theme.font_strong()).color(theme.color_text))
                            .child(
                                Descriptions::new(vec![
                                    DescriptionItem::text("Primary Region", "cn-hangzhou-a", theme),
                                    DescriptionItem::text("Active Pods", "148 / 160", theme),
                                    DescriptionItem::custom("Ingress", Badge::status(BadgeStatus::Success, "TLS 1.3").build(theme)),
                                ])
                                .column(1)
                                .bordered(true)
                                .build(theme),
                            ),
                    )
                    .bind(|st: &mut ProState| &mut st.split_ratio)
                    .build(s.split_ratio, theme),
                ),
        )
        .build(theme);

    let activity_col = col()
        .gap(14.0)
        .child(
            Card::new()
                .key("pro-dash-timeline")
                .title("Recent Operations")
                .child(
                    Timeline::new(vec![
                        TimelineItem::new("Canary v6.12.0 promoted to 100%").label("14:22 UTC").color(TimelineColor::Green),
                        TimelineItem::new("Ingress TLS rotation completed").label("11:05 UTC").color(TimelineColor::Blue),
                        TimelineItem::new("WO-1042 worker pool scaled to 16 replicas").label("08:40 UTC").color(TimelineColor::Blue),
                        TimelineItem::new("Scheduled backup verification awaiting window").label("Tonight").color(TimelineColor::Gray),
                    ])
                    .key("pro-dash-tl")
                    .build(theme),
                )
                .build(theme),
        )
        .child(
            Card::new()
                .key("pro-dash-cal-card")
                .title("Maintenance Calendar")
                .child(
                    Calendar::new("pro-dash-cal", s.selected_day)
                        .fullscreen(false)
                        .on_select(|st: &mut ProState, d, _| st.selected_day = d)
                        .on_month_step(|st: &mut ProState, d, _| st.selected_day = d)
                        .build(theme),
                )
                .build(theme),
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
                .build(theme),
        )
}
