#![forbid(unsafe_code)]

//! Split portion of headless `Runtime` real-pointer & keyboard parity suite for Data Display
//! components (`Popover`, `Tooltip`, `Tour`, `QRCode`, `Segmented`, `Tag`, `Timeline`, `Tree`,
//! and responsive `Table` columns / `scroll_x`).

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, row, text};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element with key `{key}`"))
        .rect
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let r = rect_of(rt, key);
    let x = r[0] + r[2] * 0.5;
    let y = r[1] + r[3] * 0.5;
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn parity_popover_tooltip_tour_qrcode_segmented_tag_timeline_tree() {
    struct State {
        tour_open: bool,
        tour_step: usize,
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );

        let body = col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(14.0)
            .child(
                row()
                    .gap(16.0)
                    .center_y()
                    .child(
                        Popover::new(
                            "u-pop",
                            Button::new("Auto Popover").key("u-pop-btn").build(&ui_cx),
                            text("Uncontrolled Popover Body"),
                        )
                        .title("Auto Pop")
                        .placement(Placement::BottomLeft)
                        .build(&ui_cx),
                    )
                    .child(
                        Tooltip::new(
                            "u-tip",
                            "Colorful Tooltip",
                            Button::new("Color Tip").key("u-tip-btn").build(&ui_cx),
                        )
                        .color(PresetColor::Cyan.seed())
                        .placement(Placement::Bottom)
                        .click_toggle(true)
                        .build(&ui_cx),
                    )
                    .child(
                        Button::new("Open Non-Modal Tour")
                            .key("u-tour-btn")
                            .on_press(|st: &mut State| {
                                st.tour_open = true;
                                st.tour_step = 0;
                            })
                            .build(&ui_cx),
                    ),
            )
            .child(
                row()
                    .gap(16.0)
                    .center_y()
                    .child(
                        QrCode::new("u-qr-ic", "https://ant.design")
                            .size(120.0)
                            .icon(&icons::ANT_DESIGN)
                            .error_level(QrErrorLevel::H)
                            .build(&ui_cx),
                    )
                    .child(
                        QrCode::new("u-qr-exp", "https://ant.design")
                            .size(120.0)
                            .status(QrStatus::Expired)
                            .build(&ui_cx),
                    )
                    .child(
                        Segmented::new(
                            "u-seg-v",
                            vec![
                                SegmentedOption::icon_only("list", &icons::UNORDERED_LIST),
                                SegmentedOption::icon_only("grid", &icons::APPSTORE),
                            ],
                            "list",
                        )
                        .vertical(true)
                        .build(&ui_cx),
                    )
                    .child(
                        Segmented::new(
                            "u-seg-round",
                            vec![
                                SegmentedOption::new("a", "Round A"),
                                SegmentedOption::new("b", "Round B"),
                            ],
                            "a",
                        )
                        .shape(SegmentedShape::Round)
                        .build(&ui_cx),
                    ),
            )
            .child(
                row()
                    .gap(10.0)
                    .center_y()
                    .child(Tag::new("Auto Close").key("u-tag-c").closable(true).variant(TagVariant::Solid).build(&ui_cx))
                    .child(Tag::new("Disabled Close").key("u-tag-d").closable(true).disabled(true).build(&ui_cx))
                    .child(CheckableTag::new("u-ctag", "Filter", false).build(&ui_cx)),
            )
            .child(
                row()
                    .w_full()
                    .gap(16.0)
                    .items_start()
                    .child(
                        Timeline::new(vec![
                            TimelineItem::new("First").label("09:00").color(TimelineColor::Green),
                            TimelineItem::new("Second").label("12:00").color(TimelineColor::Custom(hex(0x722ED1))),
                        ])
                        .key("u-tl-alt")
                        .mode(TimelineMode::Alternate)
                        .reverse(true)
                        .build(&ui_cx)
                        .w(320.0),
                    )
                    .child(
                        Tree::new(
                            "u-tree-line",
                            vec![TreeNode::new("r", "Root").children(vec![
                                TreeNode::new("c1", "Child 1"),
                                TreeNode::new("c2", "Child 2").disable_checkbox(true),
                            ])],
                        )
                        .checkable(true)
                        .show_line(true)
                        .directory(true)
                        .expanded(vec!["r".into()])
                        .build(&ui_cx)
                        .w(320.0),
                    ),
            )
            .child(
                Tour::new(
                    "u-tour",
                    s.tour_open,
                    s.tour_step,
                    vec![
                        TourStep::new("Non-Modal Step 1", "No dark mask.")
                            .target("u-tour-btn")
                            .placement(Placement::Bottom)
                            .step_type(TourType::Primary),
                        TourStep::new("Step 2", "Second step."),
                    ],
                )
                .mask(false)
                .focus_return("u-tour-btn")
                .on_step(|st: &mut State, idx, _| st.tour_step = idx)
                .on_close(|st: &mut State, _| st.tour_open = false)
                .build(&ui_cx),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { tour_open: false, tour_step: 0, store: WidgetStore::new() },
        view,
        (960.0, 960.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty());

    // 1. Uncontrolled Popover opens via click, fits below trigger, closes via Escape
    click_key(&mut rt, "u-pop/trigger");
    assert!(has_key(&rt, "u-pop/card"), "Uncontrolled Popover must open on click");
    let pop_t = rect_of(&rt, "u-pop/trigger");
    let pop_c = rect_of(&rt, "u-pop/card");
    assert!(pop_c[1] >= pop_t[1] + pop_t[3] - 1.0, "BottomLeft popover must sit below trigger");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-pop/card"), "Escape must close uncontrolled Popover");

    // 2. Click-toggle colorful Tooltip opens & closes on Escape
    click_key(&mut rt, "u-tip/trigger");
    assert!(has_key(&rt, "u-tip/tip"), "click_toggle Tooltip must open");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-tip/tip"), "Escape must dismiss Tooltip");

    // 3. Non-modal Tour has NO mask, advances step, closes on Escape
    click_key(&mut rt, "u-tour-btn");
    assert!(has_key(&rt, "u-tour/card") && !has_key(&rt, "u-tour/mask"), "mask(false) tour must omit backdrop mask");
    click_key(&mut rt, "u-tour/next");
    assert_eq!(rt.state.tour_step, 1);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!rt.state.tour_open);

    // 4. QrCode icon badge + uncontrolled Expired -> Refresh
    assert!(has_key(&rt, "u-qr-ic/icon"));
    assert!(has_key(&rt, "u-qr-exp/refresh"));
    click_key(&mut rt, "u-qr-exp/refresh");
    assert!(!has_key(&rt, "u-qr-exp/refresh"), "Uncontrolled QrCode refresh must transition Expired -> Active");

    // 5. Vertical Segmented stacks items vertically (y1 > y0) & uncontrolled switch works without sticky focus
    let sv0 = rect_of(&rt, "u-seg-v/list");
    let sv1 = rect_of(&rt, "u-seg-v/grid");
    assert!(sv1[1] > sv0[1] + 15.0 && (sv1[0] - sv0[0]).abs() < 2.0, "Vertical Segmented must stack vertically: {sv0:?} vs {sv1:?}");
    click_key(&mut rt, "u-seg-round/b");
    assert!(!rt.has_focus(), "Segmented click must not sticky focus");

    // 6. Uncontrolled Tag close vs disabled Tag close + CheckableTag uncontrolled toggle
    click_key(&mut rt, "u-tag-c-close");
    assert!(!has_key(&rt, "u-tag-c"), "Uncontrolled closable Tag must self-hide on close");
    click_key(&mut rt, "u-tag-d-close");
    assert!(has_key(&rt, "u-tag-d"), "Disabled Tag must ignore close clicks");
    click_key(&mut rt, "u-ctag");
    assert!(!rt.has_focus());

    // 7. Uncontrolled Tree with show_line: collapse hides children, expand shows them, click selects without sticky focus
    assert!(has_key(&rt, "u-tree-line/node-c1"));
    click_key(&mut rt, "u-tree-line/exp-r");
    assert!(!has_key(&rt, "u-tree-line/node-c1"), "Uncontrolled Tree collapse must hide children");
    click_key(&mut rt, "u-tree-line/exp-r");
    assert!(has_key(&rt, "u-tree-line/node-c1"), "Uncontrolled Tree expand must show children");
    click_key(&mut rt, "u-tree-line/title-c2");
    assert!(!rt.has_focus(), "Tree node selection must not leave sticky focus");
}

#[test]
fn table_responsive_columns_and_scroll_x_prevent_narrow_crushing() {
    #[derive(Clone)]
    struct RowData {
        id: &'static str,
        name: &'static str,
        age: u32,
        address: &'static str,
        tag: &'static str,
    }
    struct S {
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = AntTheme::light().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let scr = theme.screens();
        let rows = vec![
            RowData { id: "r1", name: "John Brown", age: 32, address: "New York No. 1 Lake Park", tag: "DEVELOPER" },
            RowData { id: "r2", name: "Alice Zhang", age: 30, address: "Hangzhou West Lake Campus", tag: "MAINTAINER" },
        ];
        let sel = vec!["r1".to_owned()];

        let t_resp = Table::new(
            "resp-tbl",
            vec![
                TableColumn::text(
                    "name",
                    "Name",
                    if scr.xs { ColumnWidth::Flex(1.2) } else { ColumnWidth::Fixed(140.0) },
                    |r: &RowData| r.name.into(),
                )
                .sortable(true),
                TableColumn::text("age", "Age", ColumnWidth::Fixed(if scr.xs { 82.0 } else { 90.0 }), |r: &RowData| {
                    r.age.to_string()
                })
                .sortable(true),
                TableColumn::ellipsis_text("address", "Address (Ellipsis)", ColumnWidth::Flex(1.5), |r: &RowData| {
                    r.address.into()
                })
                .sortable(true)
                .responsive([Breakpoint::Sm]),
                TableColumn::text("tag", "Tags", ColumnWidth::Fixed(if scr.xs { 126.0 } else { 130.0 }), |r: &RowData| {
                    r.tag.into()
                }),
            ],
            &rows,
            |r| r.id.into(),
        )
        .row_selection(&sel)
        .build(&ui_cx);

        let t_scroll = Table::new(
            "scroll-tbl",
            vec![
                TableColumn::text("name", "Name", ColumnWidth::Fixed(140.0), |r: &RowData| r.name.into()).sortable(true),
                TableColumn::text("age", "Age", ColumnWidth::Fixed(90.0), |r: &RowData| r.age.to_string()).sortable(true),
                TableColumn::ellipsis_text("address", "Address (Ellipsis)", ColumnWidth::Flex(1.5), |r: &RowData| {
                    r.address.into()
                })
                .sortable(true),
                TableColumn::text("tag", "Tags", ColumnWidth::Fixed(130.0), |r: &RowData| r.tag.into()),
            ],
            &rows,
            |r| r.id.into(),
        )
        .row_selection(&sel)
        .scroll_x(600.0)
        .build(&ui_cx);

        let out = col().w_full().padding(32.0).gap(16.0).child(t_resp).child(t_scroll);
        let _ = ui_cx.finish_frame();
        out
    }

    // 1. Narrow 480px viewport (416px inner): responsive column hides cleanly; scroll_x preserves full 600px inner table
    let mut rt_narrow = Runtime::new(S { store: WidgetStore::new() }, view, (480.0, 720.0), Env::new(true, 1.0));
    rt_narrow.frame(0.0);
    assert!(rt_narrow.duplicate_keys().is_empty());
    assert!(!has_key(&rt_narrow, "resp-tbl/col-address"), "responsive([Sm]) column must hide at 480px");
    let r_name = rect_of(&rt_narrow, "resp-tbl/col-name");
    let r_age = rect_of(&rt_narrow, "resp-tbl/col-age");
    let r_tag = rect_of(&rt_narrow, "resp-tbl/col-tag");
    assert!(r_name[2] >= 120.0, "Name col must stay spacious at 480px: {r_name:?}");
    assert!(r_age[2] >= 78.0, "Age col must not crush at 480px: {r_age:?}");
    assert!(r_tag[2] >= 120.0, "Tags col must not crush at 480px: {r_tag:?}");

    let s_vp = rect_of(&rt_narrow, "scroll-tbl/scroll-x");
    let s_inner = rect_of(&rt_narrow, "scroll-tbl/scroll-inner");
    let s_addr = rect_of(&rt_narrow, "scroll-tbl/col-address");
    assert!(s_vp[2] <= 420.0, "scroll_x viewport must fit narrow container: {s_vp:?}");
    assert!(s_inner[2] >= 598.0, "scroll_x inner must honor min_w(600): {s_inner:?}");
    assert!(s_addr[2] >= 160.0, "Address col inside scroll_x(600) must never crush: {s_addr:?}");

    // 2. Medium 720px viewport (656px inner): responsive([Sm]) column reappears spaciously and scroll_x fills full width
    let mut rt_mid = Runtime::new(S { store: WidgetStore::new() }, view, (720.0, 720.0), Env::new(true, 1.0));
    rt_mid.frame(0.0);
    assert!(rt_mid.duplicate_keys().is_empty());
    assert!(has_key(&rt_mid, "resp-tbl/col-address"), "responsive([Sm]) column must appear at 720px");
    let mid_addr = rect_of(&rt_mid, "resp-tbl/col-address");
    assert!(mid_addr[2] >= 200.0, "Address col at 720px must be wide and readable: {mid_addr:?}");
    let mid_inner = rect_of(&rt_mid, "scroll-tbl/scroll-inner");
    assert!(mid_inner[2] >= 650.0, "scroll_x inner must expand to fill wider 720px viewport: {mid_inner:?}");
}
