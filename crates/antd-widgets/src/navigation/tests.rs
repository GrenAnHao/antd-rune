//! Unit and headless runtime tests for Wave 3B `navigation/` components.

use std::sync::Arc;

use rune::{Icon, col, text};

use super::{
    Anchor, AnchorLink, Breadcrumb, BreadcrumbItem, Dropdown, DropdownButton, DropdownItem,
    DropdownTrigger, Menu, MenuItem, MenuMode, Pagination, StepItem, Steps, StepsStyle, TabPane,
    Tabs, TabsType, compute_page_tokens,
};
use crate::context::UiCtx;
use crate::locale::AntLocale;
use crate::primitives::IconSource;
use crate::testing::RuneTestHarness;
use crate::theme::{AntTheme, ThemeConfig};

fn has_live_text<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> bool {
    h.elements()
        .into_iter()
        .any(|e| !e.exiting && e.text.as_deref() == Some(needle))
}

fn has_live_label<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> bool {
    h.elements()
        .into_iter()
        .any(|e| !e.exiting && e.label.as_deref() == Some(needle))
}

#[test]
fn anchor_store_isolation_and_interaction() {
    let theme = AntTheme::default();
    let cx1 = UiCtx::standalone(&theme);
    let cx2 = UiCtx::standalone(&theme);
    let links = vec![
        AnchorLink::new("s1", "Section One", "sec-1"),
        AnchorLink::new("s2", "Section Two", "sec-2"),
    ];

    let _ = Anchor::new("toc", "s1", links.clone()).build(&cx1);
    let _ = Anchor::sync_links(&cx2, "toc", "s2", &links, 0.0, 5.0);
    assert_eq!(Anchor::active_key(&cx1, "toc").as_deref(), Some("s1"));
    assert_eq!(Anchor::active_key(&cx2, "toc").as_deref(), Some("s2"));

    let mut h = RuneTestHarness::new(
        true,
        |mounted, ui| {
            if !*mounted {
                return col().key("empty");
            }
            let nav = Anchor::new(
                "toc",
                "s1",
                vec![
                    AnchorLink::new("s1", "Section One", "sec-1"),
                    AnchorLink::new("s2", "Section Two", "sec-2"),
                ],
            )
            .affix(false)
            .show_ink_in_fixed(true)
            .build(ui);
            let body = Anchor::bind_viewport(
                ui,
                "toc",
                col()
                    .key("vp")
                    .child(Anchor::bind_target(ui, "toc", "sec-1", text("One").key("sec-1")))
                    .child(Anchor::bind_target(ui, "toc", "sec-2", text("Two").key("sec-2"))),
            );
            col().key("root").child(nav).child(body)
        },
        (640.0, 360.0),
    );
    h.assert_no_duplicate_keys();

    h.click_key("toc/s2");
    h.assert_no_duplicate_keys();
    assert_eq!(
        h.store().active_entry_count() > 0,
        true,
        "Anchor stores spy state inside WidgetStore"
    );

    *h.state_mut() = false;
    h.pump_grace_epochs(1.0 / 60.0);
    h.assert_store_gc_clean(0);
}

#[test]
fn breadcrumb_icon_source_and_dropdown_popup() {
    let theme = AntTheme::default();
    let cx = UiCtx::standalone(&theme);
    let _el = Breadcrumb::new()
        .key("bc")
        .item(
            BreadcrumbItem::new("Home")
                .icon(&crate::icons::FOLDER_OPEN)
                .menu(vec![DropdownItem::new("opt-1", "Option One")]),
        )
        .item(BreadcrumbItem::new("Detail").icon(IconSource::custom(|_, _, color| {
            text("★").color(color)
        })))
        .build(&cx);
    assert!(
        cx.drain_overlay_elements().is_empty(),
        "closed breadcrumb dropdown should not emit popups initially"
    );

    let mut h = RuneTestHarness::new(
        (),
        |_, ui| {
            Breadcrumb::new()
                .key("bc")
                .item(
                    BreadcrumbItem::new("MenuSeg")
                        .key("seg-menu")
                        .icon(&crate::icons::FOLDER_OPEN)
                        .menu(vec![DropdownItem::new("opt-1", "Option One")]),
                )
                .build(ui)
        },
        (480.0, 240.0),
    );
    h.click_key("seg-menu");
    assert!(
        has_live_text(&h, "Option One"),
        "clicking breadcrumb dropdown trigger emits popup via UiCtx::push_popup"
    );
}

#[test]
fn dropdown_popups_icon_source_and_store_isolation() {
    let theme = AntTheme::default();
    let cx = UiCtx::standalone(&theme);
    let dyn_dot = Arc::new(Icon {
        name: "custom-dot",
        view: 16.0,
        body: r#"<circle cx="8" cy="8" r="5" fill="currentColor"/>"#,
    });
    let _dd = Dropdown::new(
        "dd",
        text("Open").key("dd-trg"),
        vec![
            DropdownItem::new("a", "Alpha").icon(dyn_dot),
            DropdownItem::submenu("sub", "Nested", vec![DropdownItem::new("b", "Beta")]),
        ],
    )
    .open(true)
    .on_close(|_: &mut (), _| {})
    .build(&cx);
    assert!(
        cx.drain_overlay_elements().len() >= 2,
        "open Dropdown should emit scrim + popup via cx.push_popup"
    );

    let _ddb = DropdownButton::new("ddb", "Actions", vec![DropdownItem::new("x", "Run")])
        .icon(&crate::icons::ELLIPSIS)
        .open(true)
        .build(&cx);
    assert!(
        !cx.drain_overlay_elements().is_empty(),
        "open DropdownButton should emit popup via cx.push_popup"
    );

    let make_harness = || {
        RuneTestHarness::new(
            (),
            |_, ui| {
                Dropdown::new(
                    "dd-click",
                    text("ClickMenu").key("dd-click-trg"),
                    vec![DropdownItem::new("item-1", "First Action")],
                )
                .trigger(DropdownTrigger::Click)
                .build(ui)
            },
            (480.0, 320.0),
        )
    };
    let mut h1 = make_harness();
    let h2 = make_harness();
    h1.click_key("dd-click-trg");
    assert!(has_live_text(&h1, "First Action"));
    assert!(!has_live_text(&h2, "First Action"));
}

#[test]
fn menu_modes_popups_and_store_isolation() {
    let theme = AntTheme::default();
    let cx = UiCtx::standalone(&theme);
    let _vert = Menu::new(
        "m-vert",
        vec![
            MenuItem::submenu(
                "grp",
                "Submenu",
                vec![MenuItem::new("c1", "Child One").icon(IconSource::custom(|_, _, c| {
                    text("*").color(c)
                }))],
            )
            .icon(&crate::icons::FILE_TEXT),
        ],
    )
    .mode(MenuMode::Vertical)
    .open_keys(&["grp".into()])
    .on_open_change(|_: &mut (), _, _| {})
    .build(&cx);
    assert!(
        !cx.drain_overlay_elements().is_empty(),
        "open vertical Menu submenu should emit popup via cx.push_popup"
    );

    let _collapsed = Menu::new(
        "m-col",
        vec![MenuItem::new("k1", "Overview").icon(&crate::icons::FOLDER_OPEN)],
    )
    .mode(MenuMode::Inline)
    .inline_collapsed(true)
    .build(&cx);

    let make_inline = || {
        RuneTestHarness::new(
            (),
            |_, ui| {
                Menu::new(
                    "m-inl",
                    vec![
                        MenuItem::new("k1", "Alpha"),
                        MenuItem::new("k2", "Beta"),
                    ],
                )
                .mode(MenuMode::Inline)
                .selected("k1")
                .build(ui)
            },
            (400.0, 320.0),
        )
    };
    let mut h1 = make_inline();
    let h2 = make_inline();
    h1.click_key("m-inl/item-k2");
    h1.assert_no_duplicate_keys();
    assert_ne!(h1.store().active_entry_count(), 0);
    assert_eq!(h2.store().active_entry_count(), 0);
}

#[test]
fn pagination_lazy_locale_overrides_and_windowing() {
    let tokens = compute_page_tokens(6, 50);
    assert_eq!(tokens.len(), 7);

    let en_pg = AntLocale::en_us().pagination;
    let zh_pg = AntLocale::zh_cn().pagination;

    let mut h = RuneTestHarness::with_config(
        false,
        |override_copy, ui| {
            let mut pg = Pagination::new("pg", 6, 500)
                .show_total_range(true)
                .show_quick_jumper(true)
                .show_quick_jumper_go_button(true)
                .show_size_changer(true);
            if *override_copy {
                pg = pg
                    .show_total("Custom {start}-{end} / {total}")
                    .items_per_page_text(" rows")
                    .quick_jumper_label("Skip ", " pg")
                    .quick_jumper_go_button("GO")
                    .prev_next_text("Prev", "Next")
                    .jump_prev_next_label("Back5", "Fwd5");
            }
            pg.build(ui)
        },
        (1024.0, 320.0),
        ThemeConfig::default(),
        AntLocale::en_us(),
    );

    assert!(has_live_text(
        &h,
        &en_pg.format_total_range_pair(500, (51, 60))
    ));
    assert!(has_live_text(&h, &en_pg.format_items_per_page(10)));
    assert!(has_live_text(&h, &en_pg.jump_to));
    assert!(has_live_text(&h, &en_pg.jump_to_confirm));
    assert!(has_live_text(&h, &en_pg.page));
    assert!(has_live_label(&h, &en_pg.prev_page));
    assert!(has_live_label(&h, &en_pg.next_page));
    assert!(has_live_label(&h, &en_pg.prev_5));
    assert!(has_live_label(&h, &en_pg.next_5));

    h.set_locale(AntLocale::zh_cn());
    assert!(has_live_text(
        &h,
        &zh_pg.format_total_range_pair(500, (51, 60))
    ));
    assert!(has_live_text(&h, &zh_pg.format_items_per_page(10)));
    assert!(has_live_text(&h, &zh_pg.jump_to));
    // `Button` applies Ant Design's 2-Han-char `autoInsertSpace` rule ("确定" -> "确 定").
    assert!(has_live_text(&h, "确 定"));
    assert!(has_live_text(&h, &zh_pg.page));
    assert!(has_live_label(&h, &zh_pg.prev_page));
    assert!(has_live_label(&h, &zh_pg.next_page));
    assert!(has_live_label(&h, &zh_pg.prev_5));
    assert!(has_live_label(&h, &zh_pg.next_5));

    *h.state_mut() = true;
    h.step(0.0);
    assert!(has_live_text(&h, "Custom 51-60 / 500"));
    assert!(has_live_text(&h, "10 rows"));
    assert!(has_live_text(&h, "Skip "));
    assert!(has_live_text(&h, "GO"));
    assert!(has_live_text(&h, "Prev"));
    assert!(has_live_text(&h, "Next"));
    assert!(has_live_label(&h, "Back5"));
    assert!(has_live_label(&h, "Fwd5"));

    h.click_key("pg/page-5");
    assert!(has_live_text(&h, "Custom 41-50 / 500"));
}

#[test]
fn steps_inline_tooltip_icon_source_and_store() {
    let mut h = RuneTestHarness::new(
        (),
        |_, ui| {
            let inline_steps = Steps::new(
                "st-inline",
                0,
                vec![
                    StepItem::new("First")
                        .description("Desc 1")
                        .icon(&crate::icons::EDIT),
                    StepItem::new("Second")
                        .description("Desc 2")
                        .icon(IconSource::custom(|_, _, c| text("2").color(c))),
                ],
            )
            .steps_style(StepsStyle::Inline)
            .clickable(true)
            .build(ui);
            let panel_steps = Steps::new(
                "st-panel",
                0,
                vec![StepItem::new("Plan"), StepItem::new("Build")],
            )
            .steps_style(StepsStyle::Panel)
            .clickable(true)
            .build(ui);
            col().key("root").gap(12.0).child(inline_steps).child(panel_steps)
        },
        (800.0, 320.0),
    );
    h.assert_no_duplicate_keys();
    h.click_key("st-inline/step-1");
    h.click_key("st-panel/step-1");
    assert!(h.store().active_entry_count() >= 2);
}

#[test]
fn tabs_store_isolation_locale_close_label_and_icon_source() {
    let en_close = AntLocale::en_us().common.close;
    let zh_close = AntLocale::zh_cn().common.close;

    let mut h = RuneTestHarness::with_config(
        true,
        |mounted, ui| {
            if !*mounted {
                return col().key("empty");
            }
            Tabs::new(
                "tabs",
                "a",
                vec![
                    TabPane::new("a", "One", text("Pane A").key("pane-a"))
                        .icon(&crate::icons::FOLDER_OPEN),
                    TabPane::new("b", "Two", text("Pane B").key("pane-b"))
                        .icon(IconSource::custom(|_, _, c| text("*").color(c))),
                ],
            )
            .tabs_type(TabsType::EditableCard)
            .add_icon(&crate::icons::PLUS)
            .remove_icon(&crate::icons::CLOSE)
            .build(ui)
        },
        (640.0, 320.0),
        ThemeConfig::default(),
        AntLocale::en_us(),
    );

    assert!(has_live_label(&h, &format!("{en_close} One")));
    assert!(has_live_text(&h, "Pane A"));
    assert!(!has_live_text(&h, "Pane B"));

    h.set_locale(AntLocale::zh_cn());
    assert!(has_live_label(&h, &format!("{zh_close} One")));

    h.click_key("tabs/tab-b");
    assert!(has_live_text(&h, "Pane B"));
    assert!(!has_live_text(&h, "Pane A"));

    *h.state_mut() = false;
    h.pump_grace_epochs(1.0 / 60.0);
    h.assert_store_gc_clean(0);
}
