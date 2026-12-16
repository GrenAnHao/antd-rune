//! Integration-style unit tests inside `data_display` validating `&UiCtx` migration,
//! nested cell overlays, `Table` filter dropdowns, lazy `cx.locale()` resolution,
//! `WidgetStore` isolation + GC reclamation, and polymorphic `IconSource` wiring.

use std::sync::Arc;

use rune::{El, col, el, text};

use super::{
    AntImage, Avatar, Badge, BadgeRibbon, Calendar, Card, CardTab, Carousel, CheckableTag,
    Collapse, CollapsePanel, ColumnWidth, Countdown, Empty, Popover, QrCode, QrStatus,
    RibbonPlacement, Segmented, SegmentedOption, Statistic, Table, TableColumn, TableFilterOption,
    Tag, Tooltip, Tour, TourStep, Tree, TreeNode,
};
use antd_tokens::CalendarDate;
use antd_tokens::types::PresetColor;
use crate::context::UiCtx;
use crate::locale::AntLocale;
use crate::primitives::IconSource;
use crate::testing::RuneTestHarness;

#[derive(Clone, Default)]
struct TestState {
    mounted: bool,
}

#[derive(Clone)]
struct DemoRow {
    id: &'static str,
    name: &'static str,
    status: &'static str,
}

fn demo_rows() -> Vec<DemoRow> {
    vec![
        DemoRow {
            id: "r1",
            name: "Alpha",
            status: "done",
        },
        DemoRow {
            id: "r2",
            name: "Beta",
            status: "open",
        },
    ]
}

#[test]
fn table_custom_cell_embeds_popover_and_filter_dropdown_routes_via_cx_popup() {
    let mut h = RuneTestHarness::new(
        TestState { mounted: true },
        |_state, cx| {
            let rows = demo_rows();
            Table::new(
                "tbl",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &DemoRow| {
                        r.name.into()
                    }),
                    TableColumn::text("status", "Status", ColumnWidth::Fixed(140.0), |r: &DemoRow| {
                        r.status.into()
                    })
                    .filters(vec![
                        TableFilterOption::new("Done", "done"),
                        TableFilterOption::new("Open", "open"),
                    ])
                    .filter_multiple(false)
                    .on_filter_match(|r, val| r.status == val),
                    TableColumn::custom(
                        "action",
                        "Action",
                        ColumnWidth::Fixed(120.0),
                        |r: &DemoRow, _, cx| {
                        Popover::new(
                            format!("row-pop-{}", r.id),
                            text(format!("Inspect {}", r.name)),
                            text(format!("Cell overlay for {}", r.id)),
                        )
                        .title("Row Details")
                        .build(cx)
                    }),
                ],
                &rows,
                |r| r.id.into(),
            )
            .build(cx)
        },
        (960.0, 540.0),
    );

    h.assert_no_duplicate_keys();

    // Custom cell renders Popover trigger and opens via cx.push_popup(...) on click.
    assert!(h.find("row-pop-r1/hit").is_some());
    assert!(h.find("row-pop-r1/card").is_none());
    h.click_key("row-pop-r1/hit");
    assert!(h.find("row-pop-r1/card").is_some());
    h.assert_no_sticky_mouse_focus();
    h.assert_no_duplicate_keys();

    // Dismiss row popover via scrim click.
    h.click_key("row-pop-r1/scrim");
    assert!(h.find("row-pop-r1/card").is_none());

    // Open column filter dropdown routed via cx.push_popup(...).
    h.click_key("tbl/filter-trig-status");
    assert!(h.find("tbl/filter-popup-status").is_some());
    let has_text = |harness: &RuneTestHarness<TestState>, needle: &str| {
        harness
            .elements()
            .into_iter()
            .any(|e| e.text.as_deref() == Some(needle))
    };
    let en = AntLocale::en_us();
    assert!(has_text(&h, &en.table.filter_confirm));
    assert!(has_text(&h, &en.table.filter_reset));

    // Lazy locale switch updates filter dropdown action labels immediately.
    // `Button` applies Ant Design's 2-Han-char `autoInsertSpace` rule ("确定" -> "确 定", "重置" -> "重 置").
    h.set_locale(AntLocale::zh_cn());
    assert!(has_text(&h, "确 定"));
    assert!(has_text(&h, "重 置"));

    // Pick single-select filter "done" and confirm: row r2 disappears, popup closes.
    h.click_key("tbl/filter-opt-status-done");
    h.click_key("tbl/filter-confirm-status");
    assert!(h.find("tbl/filter-popup-status").is_none());
    assert!(h.find("row-pop-r1/hit").is_some());
    assert!(h.find("row-pop-r2/hit").is_none());
    h.assert_no_sticky_mouse_focus();
    h.assert_no_duplicate_keys();
}

#[test]
fn lazy_locale_resolution_and_explicit_override_precedence() {
    let mut h = RuneTestHarness::new(
        (),
        |_state, cx| {
            let cal = Calendar::new("cal-def", CalendarDate::new(2026, 12, 12));
            let cal_ovr = Calendar::new("cal-ovr", CalendarDate::new(2026, 12, 12))
                .today_label("CustomToday");
            let emp_def = Empty::new().key("emp-def");
            let emp_ovr = Empty::new().key("emp-ovr").description("CustomEmpty");
            let img_def = AntImage::new("img-def", "Hero");
            let img_ovr = AntImage::new("img-ovr", "Hero").preview_text("Inspect");
            let qr_def = QrCode::new("qr-def", "https://ant.design").status(QrStatus::Expired);
            let qr_ovr = QrCode::new("qr-ovr", "https://ant.design")
                .status(QrStatus::Expired)
                .expired_text("CustomExpired");
            let tour_def = Tour::new(
                "tour-def",
                true,
                1,
                vec![
                    TourStep::new("Step 1", "First"),
                    TourStep::new("Step 2", "Second"),
                ],
            );
            let tour_ovr = Tour::new(
                "tour-ovr",
                true,
                1,
                vec![
                    TourStep::new("Step 1", "First"),
                    TourStep::new("Step 2", "Second"),
                ],
            )
            .prev_text("Back");
            let tree = Tree::new(
                "tree-loc",
                vec![TreeNode::new("p1", "Parent").children(vec![TreeNode::new("c1", "Child")])],
            );

            el()
                .child(cal.build(cx))
                .child(cal_ovr.build(cx))
                .child(emp_def.build(cx))
                .child(emp_ovr.build(cx))
                .child(img_def.build(cx))
                .child(img_ovr.build(cx))
                .child(qr_def.build(cx))
                .child(qr_ovr.build(cx))
                .child(tour_def.build(cx))
                .child(tour_ovr.build(cx))
                .child(tree.build(cx))
        },
        (1200.0, 900.0),
    );

    let has_text = |harness: &RuneTestHarness<()>, needle: &str| {
        harness
            .elements()
            .into_iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some(needle))
    };
    let has_label = |harness: &RuneTestHarness<()>, key: &str, expected: &str| {
        harness
            .elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key) && e.label.as_deref() == Some(expected))
    };

    let en = AntLocale::en_us();
    assert!(has_text(&h, &en.empty.description));
    assert!(has_text(&h, "CustomEmpty"));
    assert!(has_text(&h, &en.qrcode.expired));
    assert!(has_text(&h, &en.qrcode.refresh));
    assert!(has_text(&h, "CustomExpired"));
    assert!(has_text(&h, &en.calendar.today));
    assert!(has_text(&h, "CustomToday"));
    assert!(has_label(&h, "img-def/thumb", &format!("{} Hero", en.image.preview)));
    assert!(has_label(&h, "img-ovr/thumb", "Inspect Hero"));
    assert!(has_label(&h, "tree-loc/exp-p1", &en.typography.expand));
    assert!(h.find("tour-def/prev").is_some());
    assert!(has_text(&h, &en.tour.previous));
    assert!(has_text(&h, &en.tour.finish));
    assert!(has_text(&h, "Back"));

    // Switch locale dynamically without recreating any component builders.
    h.set_locale(AntLocale::zh_cn());
    let zh = AntLocale::zh_cn();
    assert!(has_text(&h, &zh.empty.description));
    assert!(has_text(&h, "CustomEmpty"));
    assert!(has_text(&h, &zh.qrcode.expired));
    assert!(has_text(&h, &zh.qrcode.refresh));
    assert!(has_text(&h, "CustomExpired"));
    assert!(has_text(&h, &zh.calendar.today));
    assert!(has_text(&h, "CustomToday"));
    assert!(has_label(&h, "img-def/thumb", &format!("{} Hero", zh.image.preview)));
    assert!(has_label(&h, "img-ovr/thumb", "Inspect Hero"));
    assert!(has_label(&h, "tree-loc/exp-p1", &zh.typography.expand));
    assert!(has_text(&h, &zh.tour.previous));
    assert!(has_text(&h, &zh.tour.finish));
    assert!(has_text(&h, "Back"));
}

#[test]
fn widget_store_isolation_and_unmount_gc_across_display_components() {
    let build_view = |state: &TestState, cx: &UiCtx| -> El {
        if !state.mounted {
            return el().key("unmounted-root");
        }
        let card = Card::new()
            .key("card-iso")
            .tab_list(vec![
                CardTab::new("t1", "Tab 1"),
                CardTab::new("t2", "Tab 2"),
            ])
            .child(text("Card body"))
            .build(cx);
        let collapse = Collapse::new(
            "col-iso",
            vec![],
            vec![CollapsePanel::new("p1", "Panel 1", text("Body 1"))],
        )
        .build(cx);
        let carousel = Carousel::new(
            "car-iso",
            0,
            vec![text("Slide 0"), text("Slide 1")],
        )
        .build(cx);
        let seg = Segmented::new(
            "seg-iso",
            vec![
                SegmentedOption::new("a", "A"),
                SegmentedOption::new("b", "B"),
            ],
            "a",
        )
        .build(cx);
        let tag = CheckableTag::new("ctag-iso", "Pick", false).build(cx);
        let tooltip = Tooltip::new("tip-iso", "Hint", text("Hover target"))
            .click_toggle(true)
            .build(cx);

        rune::col()
            .key("mounted-root")
            .padding(64.0)
            .gap(12.0)
            .child(card)
            .child(collapse)
            .child(carousel)
            .child(seg)
            .child(tag)
            .child(tooltip)
    };

    let mut h1 = RuneTestHarness::new(TestState { mounted: true }, build_view, (800.0, 600.0));
    let h2 = RuneTestHarness::new(TestState { mounted: true }, build_view, (800.0, 600.0));

    h1.click_key("card-iso/tab-t2");
    h1.click_key("col-iso/hdr-p1");
    h1.click_key("car-iso/next");
    h1.click_key("seg-iso/b");
    h1.click_key("ctag-iso");
    h1.click_key("tip-iso/hit");

    assert!(h1.store().active_entry_count() > 0);
    // Second independent harness must never see h1's WidgetStore entries or tooltip overlay.
    assert_eq!(h2.store().active_entry_count(), 0);
    assert!(h1.find("tip-iso/tip").is_some());
    assert!(h2.find("tip-iso/tip").is_none());

    h1.assert_no_duplicate_keys();
    h1.assert_no_sticky_mouse_focus();

    // Unmount all display widgets and advance past WidgetStore grace epochs -> zero leaks.
    h1.state_mut().mounted = false;
    h1.pump_grace_epochs(1.0 / 60.0);
    h1.assert_store_gc_clean(0);
}

#[test]
fn icon_source_static_dynamic_and_custom_render_across_display_widgets() {
    let h = RuneTestHarness::new(
        (),
        |_state, cx| {
            let static_ic: IconSource = (&crate::icons::EYE).into();
            let dyn_ic: IconSource = Arc::new(rune::Icon {
                name: "dyn-dot",
                view: 16.0,
                body: r#"<circle cx="8" cy="8" r="5" fill="currentColor"/>"#,
            })
            .into();
            let custom_ic = IconSource::custom(|_cx, size, color| {
                el().w(size).h(size).radius(size * 0.5).fill(color)
            });

            el()
                .key("icons-root")
                .child(Avatar::icon(static_ic.clone()).key("av-static").build(cx))
                .child(Avatar::icon(dyn_ic.clone()).key("av-dyn").build(cx))
                .child(Avatar::icon(custom_ic.clone()).key("av-custom").build(cx))
                .child(
                    Badge::standalone(1)
                        .key("bdg-ic")
                        .count_icon(dyn_ic.clone())
                        .build(cx),
                )
                .child(
                    Card::new()
                        .key("card-ic")
                        .tab_list(vec![CardTab::new("k1", "One").icon(custom_ic.clone())])
                        .build(cx),
                )
                .child(
                    Collapse::new(
                        "col-ic",
                        vec![],
                        vec![CollapsePanel::new("p1", "P1", text("Body"))],
                    )
                    .expand_icon(dyn_ic.clone())
                    .build(cx),
                )
                .child(Empty::new().key("emp-ic").icon(custom_ic.clone()).build(cx))
                .child(Statistic::new("Stat", "99").key("stat-ic").prefix(static_ic.clone()).build(cx))
                .child(
                    Countdown::new("Timer", 90)
                        .key("cd-ic")
                        .prefix(dyn_ic.clone())
                        .build(cx),
                )
                .child(QrCode::new("qr-ic", "https://ant.design").icon(custom_ic.clone()).build(cx))
                .child(
                    Segmented::new(
                        "seg-ic",
                        vec![SegmentedOption::icon_only("o1", dyn_ic)],
                        "o1",
                    )
                    .build(cx),
                )
                .child(
                    Tag::new("Tagged")
                        .key("tag-ic")
                        .icon(static_ic)
                        .close_icon(custom_ic.clone())
                        .build(cx),
                )
                .child(
                    Tree::new(
                        "tree-ic",
                        vec![TreeNode::new("n1", "Node").icon(custom_ic)],
                    )
                    .switcher_icon(&crate::icons::RIGHT)
                    .show_icon(true)
                    .build(cx),
                )
        },
        (960.0, 720.0),
    );

    h.assert_no_duplicate_keys();
    assert!(h.find("av-static").is_some());
    assert!(h.find("av-dyn").is_some());
    assert!(h.find("av-custom").is_some());
    assert!(h.find("emp-ic").is_some());
    assert!(h.find("qr-ic").is_some());
    assert!(h.find("tag-ic").is_some());
}

#[test]
fn badge_ribbon_folded_corner_geometry_dark_preset_and_zero_fps_idle() {
    let mut h = RuneTestHarness::new(
        (),
        |_, cx| {
            col()
                .w(300.0)
                .padding(24.0)
                .gap(20.0)
                .child(
                    BadgeRibbon::new("Hippies", el().key("card-end").w_full().h(64.0))
                        .key("rib-end")
                        .preset(PresetColor::Cyan)
                        .build(cx),
                )
                .child(
                    BadgeRibbon::new("Start", el().key("card-start").w_full().h(64.0))
                        .key("rib-start")
                        .placement(RibbonPlacement::Start)
                        .preset(PresetColor::Pink)
                        .build(cx),
                )
        },
        (480.0, 320.0),
    );
    h.pump_until_idle(1.0 / 60.0, 120);
    h.assert_no_duplicate_keys();
    assert!(!h.runtime().animating());

    let el_rect = |harness: &RuneTestHarness<()>, key: &str| {
        harness
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing element `{key}`"))
    };

    let end_card = el_rect(&h, "card-end");
    let end_ind = el_rect(&h, "rib-end/indicator");
    let end_corner = el_rect(&h, "rib-end/corner");
    assert!((end_ind.rect[3] - 22.0).abs() < 0.1);
    assert!((end_ind.rect[1] - (end_card.rect[1] + 8.0)).abs() < 0.1);
    assert!(((end_ind.rect[0] + end_ind.rect[2]) - (end_card.rect[0] + end_card.rect[2] + 8.0)).abs() < 0.1);
    assert!((end_corner.rect[2] - 8.0).abs() < 0.1);
    assert!((end_corner.rect[3] - 6.0).abs() < 0.1);
    assert!(((end_corner.rect[0] + end_corner.rect[2]) - (end_ind.rect[0] + end_ind.rect[2])).abs() < 0.1);
    assert!((end_corner.rect[1] - (end_ind.rect[1] + end_ind.rect[3])).abs() < 0.1);

    let start_card = el_rect(&h, "card-start");
    let start_ind = el_rect(&h, "rib-start/indicator");
    let start_corner = el_rect(&h, "rib-start/corner");
    assert!((start_ind.rect[0] - (start_card.rect[0] - 8.0)).abs() < 0.1);
    assert!((start_corner.rect[2] - 8.0).abs() < 0.1);
    assert!((start_corner.rect[3] - 6.0).abs() < 0.1);
    assert!((start_corner.rect[0] - start_ind.rect[0]).abs() < 0.1);
    assert!((start_corner.rect[1] - (start_ind.rect[1] + start_ind.rect[3])).abs() < 0.1);

    let cyan_light = h.theme().preset(PresetColor::Cyan).base;
    assert_eq!(end_ind.fill, cyan_light);
    h.set_dark(true);
    h.pump_until_idle(1.0 / 60.0, 120);
    assert!(!h.runtime().animating());
    let cyan_dark = h.theme().preset(PresetColor::Cyan).base;
    assert_eq!(el_rect(&h, "rib-end/indicator").fill, cyan_dark);
    assert_ne!(cyan_light, cyan_dark);
}
