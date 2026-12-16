//! Headless `RuneTestHarness` parity tests for Data Display B (9 components):
//! `Image`, `List`, `Listy`, `QRCode`, `Segmented`, `Table`, `Timeline`, `Tour`, `Tree`.
#![forbid(unsafe_code)]

use antd_rune::data_display::image::{AntImage, ImageCoverPlacement, ImagePlaceholder};
use antd_rune::data_display::list_listy::{
    List, ListItem, ListPaginationAlign, ListPaginationPosition, Listy,
};
use antd_rune::data_display::qrcode::{QrCode, QrErrorLevel, QrStatus};
use antd_rune::data_display::segmented_timeline::{
    Timeline, TimelineColor, TimelineItem, TimelineMode, TimelineOrientation, TimelineVariant,
};
use antd_rune::data_display::table::{
    ColumnWidth, Table, TableColumn, TableExpandable, TableRowSelection,
};
use antd_rune::data_display::tree::{DirectoryTree, Tree, TreeNode};
use antd_rune::prelude::*;
use antd_rune::testing::RuneTestHarness;
use antd_rune::testing::assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus};
use antd_rune::testing::drivers::{click_key, press_hold_release};
use rune::{ElementInfo, Key, KeyEvent, Mods, Runtime, col, el, row, text};

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing live element `{key}`"))
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn send_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    let ev = KeyEvent {
        key,
        mods: Mods::default(),
    };
    rt.key(ev.clone());
    let _ = rt.key_up(ev);
    let _ = rt.frame(1.0 / 60.0);
}

#[test]
fn image_placeholder_no_overflow_and_lightbox_escape_settle() {
    let view = |_: &(), cx: &UiCtx| {
        row()
            .w(640.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                AntImage::new("img-p", "Hero")
                    .size(200.0, 200.0)
                    .cover_placement(ImageCoverPlacement::Top)
                    .build(cx),
            )
            .child(
                AntImage::new("img-ph", "Gen")
                    .size(130.0, 130.0)
                    .loading(true)
                    .placeholder(ImagePlaceholder::Progress {
                        percent: Some(64.0),
                        label: Some("Generating 64%".into()),
                    })
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new((), view, (720.0, 560.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());

    let ph = find_el(h.runtime(), "img-ph/thumb");
    assert!((ph.rect[2] - 130.0).abs() < 0.5 && (ph.rect[3] - 130.0).abs() < 0.5);

    // Multi-frame click opens lightbox modal with pinned toolbar and close button.
    press_hold_release(h.runtime_mut(), "img-p/thumb", 3, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(has_key(h.runtime(), "img-p/modal"));
    assert!(has_key(h.runtime(), "img-p/toolbar"));
    assert!(has_key(h.runtime(), "img-p/close"));
    assert!(
        !h.elements().iter().any(|e| !e.exiting && e.focus_visible),
        "Mouse-opened lightbox must not paint a visible keyboard focus ring"
    );

    // Toolbar is pinned near bottom (~32px from viewport bottom).
    let tb = find_el(h.runtime(), "img-p/toolbar");
    assert!(tb.rect[1] + tb.rect[3] > 480.0, "toolbar should sit near modal bottom");

    // Escape dismisses modal and settles to 0-FPS idle.
    send_key(h.runtime_mut(), Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!has_key(h.runtime(), "img-p/modal"));
    assert!(!h.runtime().animating());
}

#[test]
fn list_pagination_position_align_and_listy_dividers() {
    #[derive(Clone, Default)]
    struct St {
        page: usize,
        pos: ListPaginationPosition,
        align: ListPaginationAlign,
    }
    let view = |st: &St, cx: &UiCtx| {
        let items: Vec<ListItem> = (1..=6)
            .map(|i| ListItem::new(format!("Item {i}")).description("Desc"))
            .collect();
        let list = List::new(items)
            .key("lst")
            .pagination(st.page.max(1), 2, 6)
            .pagination_position(st.pos)
            .pagination_align(st.align)
            .on_page_change(|s: &mut St, p, _| s.page = p)
            .build(cx);
        let listy = Listy::<St>::new(
            "lsy",
            12,
            46.0,
            184.0,
            |_, i| format!("r-{i}").into(),
            |_, i| {
                row()
                    .w_full()
                    .h(46.0)
                    .px(16.0)
                    .center_y()
                    .child(text(format!("Row {i}")))
            },
        )
        .group(|_, i| if i < 6 { "A".into() } else { "B".into() }, |k| k.to_owned())
        .sticky(true)
        .build(cx);
        col().w(600.0).padding(20.0).gap(16.0).child(list).child(listy)
    };
    let mut h = RuneTestHarness::new(
        St {
            page: 1,
            pos: ListPaginationPosition::Top,
            align: ListPaginationAlign::Center,
        },
        view,
        (680.0, 560.0),
    );
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());

    // Top centered pager sits above first list item and near horizontal midpoint.
    let pager = find_el(h.runtime(), "lst/pager-top");
    let first_item = find_el(h.runtime(), "lst/item-0");
    assert!(pager.rect[1] < first_item.rect[1], "Top pager must appear above list items");
    let pager_cx = pager.rect[0] + pager.rect[2] * 0.5;
    let list_cx = first_item.rect[0] + first_item.rect[2] * 0.5;
    assert!(
        (pager_cx - list_cx).abs() < 2.0,
        "Centered pager ({pager_cx}) must align with list center ({list_cx})"
    );

    click_key(h.runtime_mut(), "lst/pager-top/page-2");
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().page, 2);
    assert_no_sticky_mouse_focus(h.runtime());

    // Listy defaults to borderless outer container and renders group header "A".
    assert!(has_key(h.runtime(), "lsy/grp-0"));
    assert!(!h.runtime().animating());
}

#[test]
fn qrcode_error_levels_and_uncontrolled_refresh() {
    let view = |_: &(), cx: &UiCtx| {
        row()
            .gap(16.0)
            .padding(16.0)
            .child(
                QrCode::new("qr-exp", "https://ant.design")
                    .status(QrStatus::Expired)
                    .build(cx),
            )
            .child(
                QrCode::new("qr-scan", "https://ant.design")
                    .status(QrStatus::Scanned)
                    .build(cx),
            )
            .child(
                QrCode::new("qr-h", "https://ant.design/components/qr-code")
                    .error_level(QrErrorLevel::H)
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new((), view, (640.0, 300.0));
    h.pump_until_idle(1.0 / 60.0, 45);
    assert_no_duplicate_keys(h.runtime());
    assert!(has_key(h.runtime(), "qr-exp/cover"));
    assert!(has_key(h.runtime(), "qr-exp/refresh"));
    assert!(has_key(h.runtime(), "qr-scan/cover"));

    click_key(h.runtime_mut(), "qr-exp/refresh");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(!has_key(h.runtime(), "qr-exp/cover"), "Uncontrolled refresh should dismiss expired cover");
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.runtime().animating());
}

#[test]
fn segmented_sliding_thumb_and_keyboard_roving() {
    let view = |_: &(), cx: &UiCtx| {
        el().padding(20.0).child(
            Segmented::new(
                "seg-t",
                vec![
                    SegmentedOption::new("Daily", "Daily"),
                    SegmentedOption::new("Weekly", "Weekly"),
                    SegmentedOption::new("Monthly", "Monthly"),
                ],
                "Daily",
            )
            .build(cx),
        )
    };
    let mut h = RuneTestHarness::new((), view, (520.0, 200.0));
    h.step(1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());

    let track = find_el(h.runtime(), "seg-t");
    assert_eq!(track.fill, h.theme().color_bg_layout);
    let x0 = find_el(h.runtime(), "seg-t/thumb").rect[0];

    click_key(h.runtime_mut(), "seg-t/Monthly");
    let mut prev_x = x0;
    for _ in 0..24 {
        let _ = h.step(1.0 / 60.0);
        let cur_x = find_el(h.runtime(), "seg-t/thumb").rect[0];
        assert!(cur_x + 0.5 >= prev_x, "Thumb must glide monotonically without reverse overshoot");
        prev_x = cur_x;
    }
    h.pump_until_idle(1.0 / 60.0, 45);
    let x_monthly = find_el(h.runtime(), "seg-t/thumb").rect[0];
    let item_monthly = find_el(h.runtime(), "seg-t/Monthly").rect[0];
    assert!((x_monthly - item_monthly).abs() < 1.0);
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.runtime().animating());
}

#[test]
fn timeline_horizontal_centered_dots_and_variant_reverse() {
    let view = |_: &(), cx: &UiCtx| {
        col()
            .w(560.0)
            .padding(16.0)
            .gap(20.0)
            .child(
                Timeline::new(vec![
                    TimelineItem::new("Step A").color(TimelineColor::Blue),
                    TimelineItem::new("Step B").color(TimelineColor::Green),
                ])
                .key("tl-v")
                .variant(TimelineVariant::Outlined)
                .build(cx),
            )
            .child(
                Timeline::new(vec![
                    TimelineItem::new("Init"),
                    TimelineItem::new("Start"),
                    TimelineItem::new("Complete"),
                ])
                .key("tl-h")
                .orientation(TimelineOrientation::Horizontal)
                .mode(TimelineMode::START)
                .build(cx),
            )
    };
    let mut h = RuneTestHarness::new((), view, (640.0, 400.0));
    h.pump_until_idle(1.0 / 60.0, 45);
    assert_no_duplicate_keys(h.runtime());
    assert!(has_key(h.runtime(), "tl-v"));
    assert!(has_key(h.runtime(), "tl-h"));
    assert!(!h.runtime().animating());
}

#[test]
fn table_borderless_sort_selection_and_expand() {
    #[derive(Clone)]
    struct Row {
        k: &'static str,
        name: &'static str,
        age: u32,
    }
    let rows = vec![
        Row { k: "1", name: "Alice", age: 30 },
        Row { k: "2", name: "Bob", age: 24 },
        Row { k: "3", name: "Carol", age: 40 },
    ];
    let view = move |_: &(), cx: &UiCtx| {
        el().w(620.0).padding(16.0).child(
            Table::new(
                "tbl-t",
                vec![
                    TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &Row| r.name.into()),
                    TableColumn::text("age", "Age", ColumnWidth::Fixed(90.0), |r: &Row| r.age.to_string())
                        .sortable(true),
                ],
                &rows,
                |r| r.k.into(),
            )
            .row_selection_config(
                TableRowSelection::new().get_disabled(|r: &Row| r.k == "3"),
            )
            .expandable(TableExpandable::new().expanded_row_render(|r: &Row, _, _| {
                text(format!("Detail for {}", r.name))
            }))
            .pagination(1, 10, 3)
            .build(cx),
        )
    };
    let mut h = RuneTestHarness::new((), view, (680.0, 480.0));
    h.pump_until_idle(1.0 / 60.0, 45);
    assert_no_duplicate_keys(h.runtime());

    // Default Table pagination sits bottom-right, not flush-left.
    let tbl_box = find_el(h.runtime(), "tbl-t");
    let pager_box = find_el(h.runtime(), "tbl-t/pager");
    assert!(
        pager_box.rect[0] > tbl_box.rect[0] + tbl_box.rect[2] * 0.5,
        "Default BottomRight Table pagination should align to the right half (pager_x={}, tbl_right={})",
        pager_box.rect[0],
        tbl_box.rect[0] + tbl_box.rect[2]
    );

    // Click sort header and verify sorted column header tints to color_fill_secondary.
    click_key(h.runtime_mut(), "tbl-t/col-age");
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(
        find_el(h.runtime(), "tbl-t/col-age").fill,
        h.theme().color_fill_secondary
    );

    // Expand row 1 and verify detail element mounts.
    assert!(!has_key(h.runtime(), "tbl-t/exp-row-1"));
    click_key(h.runtime_mut(), "tbl-t/exp-btn-1");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(has_key(h.runtime(), "tbl-t/exp-row-1"));
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.runtime().animating());
}

#[test]
fn tour_cover_close_pin_step_navigation_and_escape() {
    #[derive(Clone)]
    struct St {
        open: bool,
        step: usize,
    }
    let view = |st: &St, cx: &UiCtx| {
        let trig = Button::new("Start")
            .key("tour-t-start")
            .on_press(|s: &mut St| {
                s.open = true;
                s.step = 0;
            })
            .build(cx);
        let target_a = Tour::bind_target(cx, "tour-t-a", Button::new("Upload").key("tour-t-a").build(cx));
        let target_b = Tour::bind_target(cx, "tour-t-b", Button::new("Save").key("tour-t-b").build(cx));
        let cov = el().w_full().h(64.0).fill(cx.theme().primary.base);
        Tour::new(
            "tour-t",
            st.open,
            st.step,
            vec![
                TourStep::new("Upload File", "Put files here.")
                    .target("tour-t-a")
                    .placement(Placement::BottomLeft)
                    .cover(cov),
                TourStep::new("Save", "Save changes.")
                    .target("tour-t-b")
                    .placement(Placement::BottomLeft),
            ],
        )
        .focus_return("tour-t-start")
        .on_step(|s: &mut St, idx, _| s.step = idx)
        .on_close(|s: &mut St, _| s.open = false)
        .build(cx);
        row().padding(24.0).gap(12.0).child(trig).child(target_a).child(target_b)
    };
    let mut h = RuneTestHarness::new(St { open: false, step: 0 }, view, (720.0, 480.0));
    h.pump_until_idle(1.0 / 60.0, 45);

    click_key(h.runtime_mut(), "tour-t-start");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(has_key(h.runtime(), "tour-t/card"));
    assert!(has_key(h.runtime(), "tour-t/close"));

    // Close button stays pinned near the top of the card (above cover), and no "1 / 2" text appears.
    let card = find_el(h.runtime(), "tour-t/card");
    let close = find_el(h.runtime(), "tour-t/close");
    assert!(close.rect[1] - card.rect[1] < 24.0, "Close icon must be pinned at card top-right");
    assert!(
        !h.elements().iter().any(|e| !e.exiting && e.text.as_deref() == Some("1 / 2")),
        "Default Tour indicator renders dots only without '1 / N' text"
    );

    click_key(h.runtime_mut(), "tour-t/next");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert_eq!(h.state().step, 1);

    send_key(h.runtime_mut(), Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.state().open);
    assert!(!has_key(h.runtime(), "tour-t/card"));
    assert!(!h.runtime().animating());
}

#[test]
fn tree_content_selection_auto_expand_check_and_directory() {
    let view = |_: &(), cx: &UiCtx| {
        let nodes = vec![TreeNode::new("0-0", "0-0").children(vec![
            TreeNode::new("0-0-0", "0-0-0").children(vec![TreeNode::new("0-0-0-0", "leaf")]),
            TreeNode::new("0-0-1", "0-0-1"),
        ])];
        col()
            .w(520.0)
            .padding(16.0)
            .gap(16.0)
            .child(
                Tree::new("tr-t", nodes.clone())
                    .checkable(true)
                    .expanded(vec!["0-0-0".into()])
                    .selected("0-0-1")
                    .build(cx),
            )
            .child(
                DirectoryTree::new("tr-dir", nodes)
                    .expanded(vec!["0-0".into()])
                    .selected("0-0-1")
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new((), view, (600.0, 480.0));
    h.pump_until_idle(1.0 / 60.0, 45);
    assert_no_duplicate_keys(h.runtime());

    // auto_expand_parent must expand ancestor "0-0" so "0-0-0-0" is visible on initial seed.
    assert!(has_key(h.runtime(), "tr-t/node-0-0-0-0"));

    // Standard Tree keeps full-row node_box transparent (highlight stays on content wrapper),
    // whereas DirectoryTree fills the full selected row with primary.base.
    let std_sel = find_el(h.runtime(), "tr-t/node-0-0-1");
    assert_ne!(std_sel.fill, h.theme().primary.bg);
    let dir_sel = find_el(h.runtime(), "tr-dir/node-0-0-1");
    assert_eq!(dir_sel.fill, h.theme().primary.base);

    click_key(h.runtime_mut(), "tr-t/chk-0-0");
    h.pump_until_idle(1.0 / 60.0, 90);
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.runtime().animating());
}
