#![forbid(unsafe_code)]

//! Comprehensive headless `Runtime` real-pointer & keyboard parity suite for all 21 Ant Design v6.7.3
//! Data Display components (`Avatar`, `Badge`, `Calendar`, `Card`, `Carousel`, `Collapse`,
//! `Descriptions`, `Empty`, `Image`, `List`, `Listy`, `Popover`, `QRCode`, `Segmented`,
//! `Statistic`, `Table`, `Tag`, `Timeline`, `Tooltip`, `Tour`, `Tree`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, el, row, text};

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
fn parity_avatar_badge_calendar_carousel() {
    clear_calendar_carousel_cache();

    struct State {
        cal_date: CalendarDate,
        cal_mode: CalendarMode,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);

        col()
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(12.0)
            .child(
                row()
                    .gap(16.0)
                    .center_y()
                    .child(Avatar::text("Lucy").key("av-custom").size(AvatarSize::Custom(64.0)).gap(2.0).build(&theme))
                    .child(
                        AvatarGroup::new(vec![
                            Avatar::text("A"),
                            Avatar::text("B"),
                            Avatar::text("C"),
                            Avatar::text("D"),
                        ])
                        .key("av-grp")
                        .shape(AvatarShape::Square)
                        .max_count(2)
                        .build(&theme),
                    )
                    .child(Badge::standalone(120).key("bdg-std-md").overflow_count(99).build(&theme))
                    .child(Badge::standalone(5).key("bdg-std-sm").size(BadgeSize::Small).build(&theme))
                    .child(Badge::preset_status(PresetColor::Cyan, "cyan").key("bdg-cyan").build(&theme)),
            )
            .child(
                BadgeRibbon::new(
                    "Start Ribbon",
                    Card::new().key("bdg-rib-start").size(ComponentSize::Small).child(text("Body")).build(&theme),
                )
                .preset(PresetColor::Pink)
                .placement(RibbonPlacement::Start)
                .build(&theme),
            )
            .child(
                row()
                    .w_full()
                    .gap(16.0)
                    .items_start()
                    .child(
                        el().w(340.0).child(
                            Calendar::new("cal-ctrl", s.cal_date)
                                .fullscreen(false)
                                .mode(s.cal_mode)
                                .on_select(|st: &mut State, d, _| st.cal_date = d)
                                .on_month_step(|st: &mut State, d, _| st.cal_date = d)
                                .on_mode_change(|st: &mut State, m, _| st.cal_mode = m)
                                .build(&theme),
                        ),
                    )
                    .child(
                        el().w(340.0).child(
                            Calendar::new("cal-auto", CalendarDate::new(2026, 12, 12))
                                .fullscreen(false)
                                .build(&theme),
                        ),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .gap(16.0)
                    .child(
                        Carousel::new("car-top", 0, vec![text("S1").key("c-s1"), text("S2").key("c-s2"), text("S3").key("c-s3")])
                            .height(120.0)
                            .dot_position(DotPosition::Top)
                            .autoplay(true)
                            .fade(true)
                            .build(&theme)
                            .w(280.0),
                    )
                    .child(
                        Carousel::new("car-left", 0, vec![text("L1"), text("L2")])
                            .height(120.0)
                            .arrows(false)
                            .dot_position(DotPosition::Left)
                            .build(&theme)
                            .w(280.0),
                    ),
            )
    }

    let mut rt = Runtime::new(
        State { cal_date: CalendarDate::new(2026, 12, 12), cal_mode: CalendarMode::Month },
        view,
        (960.0, 960.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty(), "dups: {:?}", rt.duplicate_keys());

    // Avatar custom 64px & Badge Small (14px) vs Default (20px)
    let av = rect_of(&rt, "av-custom");
    assert!((av[2] - 64.0).abs() <= 0.5 && (av[3] - 64.0).abs() <= 0.5, "avatar 64px: {av:?}");
    let bm = rect_of(&rt, "bdg-std-md");
    let bs = rect_of(&rt, "bdg-std-sm");
    assert!((bm[3] - 20.0).abs() <= 0.5 && (bs[3] - 14.0).abs() <= 0.5, "badge heights: md={bm:?} sm={bs:?}");

    // Controlled Calendar: Month -> Year -> pick March -> Month -> pick 15th
    click_key(&mut rt, "cal-ctrl/mode-year");
    assert_eq!(rt.state.cal_mode, CalendarMode::Year);
    assert!(has_key(&rt, "cal-ctrl/m-3"), "Year grid must render month cells");
    click_key(&mut rt, "cal-ctrl/m-3");
    assert_eq!(rt.state.cal_date.month, 3);
    click_key(&mut rt, "cal-ctrl/mode-month");
    assert_eq!(rt.state.cal_mode, CalendarMode::Month);
    click_key(&mut rt, "cal-ctrl/d-15");
    assert_eq!(rt.state.cal_date, CalendarDate::new(2026, 3, 15));
    assert!(!rt.has_focus(), "Calendar mouse click must not leave sticky focus");

    // Uncontrolled Calendar switches to Year view on its own
    click_key(&mut rt, "cal-auto/mode-year");
    assert!(has_key(&rt, "cal-auto/m-1"), "Uncontrolled Calendar must switch to Year view");

    // Carousel dot positions: Top dots near top edge, Left dots stacked vertically near left edge
    let car_top = rect_of(&rt, "car-top");
    let dot_top = rect_of(&rt, "car-top/dot-0");
    assert!(dot_top[1] - car_top[1] < 24.0, "Top dot must sit near top edge: car={car_top:?} dot={dot_top:?}");
    assert!(has_key(&rt, "car-top/autoplay-badge"));
    click_key(&mut rt, "car-top/dot-2");
    assert!(has_key(&rt, "c-s3"), "Uncontrolled Carousel dot click must switch slide");

    let car_left = rect_of(&rt, "car-left");
    let ld0 = rect_of(&rt, "car-left/dot-0");
    let ld1 = rect_of(&rt, "car-left/dot-1");
    assert!(!has_key(&rt, "car-left/prev"), "arrows(false) hides nav arrows");
    assert!(ld0[0] - car_left[0] < 24.0 && ld1[1] > ld0[1], "Left dots must stack vertically on left");
}

#[test]
fn parity_card_collapse_descriptions_empty_statistic() {
    clear_card_cache();
    clear_collapse_cache();

    fn view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);

        col()
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(12.0)
            .child(
                Card::new()
                    .key("card-tabs")
                    .title("Tabbed Card")
                    .card_type(CardType::Inner)
                    .tab_list(vec![
                        CardTab::new("t1", "Tab 1"),
                        CardTab::new("t2", "Tab 2"),
                        CardTab::new("t3", "Disabled").disabled(true),
                    ])
                    .child(text("Body"))
                    .build(&theme),
            )
            .child(
                Collapse::new(
                    "col-acc",
                    vec!["p1".into()],
                    vec![
                        CollapsePanel::new("p1", "Panel 1", text("Body 1").key("acc-b1")),
                        CollapsePanel::new("p2", "Panel 2", text("Body 2").key("acc-b2")),
                        CollapsePanel::new("p3", "Disabled", text("Body 3").key("acc-b3")).disabled(true),
                    ],
                )
                .accordion(true)
                .size(ComponentSize::Small)
                .expand_icon_end(true)
                .build(&theme),
            )
            .child(
                Collapse::new(
                    "col-lg",
                    vec![],
                    vec![CollapsePanel::new("l1", "Large Panel", text("Large Body"))],
                )
                .size(ComponentSize::Large)
                .bordered(false)
                .build(&theme),
            )
            .child(
                Descriptions::new(vec![
                    DescriptionItem::text("A", "Val A", &theme),
                    DescriptionItem::text("B", "Val B", &theme).span(2),
                ])
                .key("desc-vert")
                .layout(DescriptionsLayout::Vertical)
                .bordered(true)
                .size(ComponentSize::Small)
                .column(3)
                .build(&theme),
            )
            .child(
                row()
                    .gap(16.0)
                    .child(Empty::new().key("emp-nodesc").no_description().build(&theme).w(200.0))
                    .child(Statistic::number("Revenue", 123456.78, 2).key("stat-num").prefix_text("$").build(&theme))
                    .child(Countdown::new("SLA", 93_845).key("stat-cd").day_format(true).build(&theme)),
            )
    }

    let mut rt = Runtime::new((), view, (920.0, 960.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty());

    // Card uncontrolled tab click & zero sticky focus
    click_key(&mut rt, "card-tabs/tab-t2");
    assert!(!rt.has_focus(), "Card tab click must not leave sticky focus");

    // Collapse accordion: initially p1 open; clicking p2 closes p1 and opens p2; disabled p3 stays closed
    assert!(has_key(&rt, "acc-b1") && !has_key(&rt, "acc-b2"));
    click_key(&mut rt, "col-acc/hdr-p2");
    assert!(!has_key(&rt, "acc-b1") && has_key(&rt, "acc-b2"), "Accordion must close p1 when opening p2");
    click_key(&mut rt, "col-acc/hdr-p3");
    assert!(!has_key(&rt, "acc-b3"), "Disabled CollapsePanel must not open");

    // Collapse Small vs Large header height
    let sm_h = rect_of(&rt, "col-acc/hdr-p1")[3];
    let lg_h = rect_of(&rt, "col-lg/hdr-l1")[3];
    assert!(lg_h > sm_h + 8.0, "Large Collapse header ({lg_h}) must be taller than Small ({sm_h})");

    // Statistic number formatting helper
    assert_eq!(format_statistic_number(112_893.56, 2), "112,893.56");
    assert_eq!(format_statistic_number(1000.0, 0), "1,000");
    assert_eq!(format_statistic_number(-42_500.5, 1), "-42,500.5");
}

#[test]
fn parity_image_list_listy_table() {
    clear_image_cache();
    clear_list_cache();

    #[derive(Clone)]
    struct RowData {
        id: &'static str,
        name: &'static str,
        desc: &'static str,
    }
    static ROWS: [RowData; 2] = [
        RowData { id: "1", name: "Alpha", desc: "Very long description string that truncates with ellipsis tooltip" },
        RowData { id: "2", name: "Beta", desc: "Second item description text" },
    ];

    fn view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();

        let body = col()
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(12.0)
            .child(
                row()
                    .gap(12.0)
                    .child(AntImage::new("img-auto", "Auto Lightbox").size(120.0, 80.0).build(&theme, &mut layer))
                    .child(AntImage::new("img-fb", "Broken").size(120.0, 80.0).fallback(true).build(&theme, &mut layer))
                    .child(AntImage::new("img-noprev", "Static").size(120.0, 80.0).preview(false).build(&theme, &mut layer)),
            )
            .child(
                List::new(vec![
                    ListItem::new("Item 1").content(text("Page 1 Content").key("l-p1")),
                    ListItem::new("Item 2").content(text("Page 2 Content").key("l-p2")),
                ])
                .key("list-vert")
                .item_layout(ListLayout::Vertical)
                .bordered(true)
                .pagination(1, 1, 2)
                .build(&theme),
            )
            .child(
                Listy::<()>::new(
                    "listy-virt",
                    5_000,
                    32.0,
                    96.0,
                    |_, i| format!("lv-{i}").into(),
                    |_, i| text(format!("Row {i}")),
                )
                .row_hoverable(true)
                .header(text("Virtual Header").key("listy-hdr"))
                .footer(text("Virtual Footer").key("listy-ftr"))
                .build(&theme),
            )
            .child(
                Table::new(
                    "tbl-adv",
                    vec![
                        TableColumn::text("name", "Name", ColumnWidth::Fixed(100.0), |r: &RowData| r.name.into()),
                        TableColumn::ellipsis_text("desc", "Description", ColumnWidth::Flex(1.0), |r: &RowData| r.desc.into()),
                    ],
                    &ROWS,
                    |r| r.id.into(),
                )
                .bordered(true)
                .size(ComponentSize::Small)
                .title(text("Table Title").key("tbl-t"))
                .summary(text("Summary Row").key("tbl-s"))
                .footer(text("Table Footer").key("tbl-f"))
                .build(&theme),
            );

        AntApp::new(body, layer).build(&theme)
    }

    let mut rt = Runtime::new((), view, (960.0, 960.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty());

    // Uncontrolled AntImage opens, zooms, rotates, and closes on Escape
    click_key(&mut rt, "img-auto/thumb");
    assert!(has_key(&rt, "img-auto/modal"), "Uncontrolled AntImage must open lightbox");
    click_key(&mut rt, "img-auto/zin");
    click_key(&mut rt, "img-auto/rotr");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "img-auto/modal"), "Escape must dismiss uncontrolled AntImage lightbox");

    // Fallback and preview(false) must NOT open lightbox on click
    click_key(&mut rt, "img-fb/thumb");
    assert!(!has_key(&rt, "img-fb/modal"));
    click_key(&mut rt, "img-noprev/thumb");
    assert!(!has_key(&rt, "img-noprev/modal"));

    // List vertical uncontrolled pagination page 1 -> page 2
    assert!(has_key(&rt, "l-p1") && !has_key(&rt, "l-p2"));
    click_key(&mut rt, "list-vert/pager/page-2");
    assert!(!has_key(&rt, "l-p1") && has_key(&rt, "l-p2"), "List pagination must slice to page 2");

    // Listy header/footer + Table title/summary/footer present
    assert!(has_key(&rt, "listy-hdr") && has_key(&rt, "listy-ftr"));
    assert!(has_key(&rt, "tbl-t") && has_key(&rt, "tbl-s") && has_key(&rt, "tbl-f"));
}

#[test]
fn parity_popover_tooltip_tour_qrcode_segmented_tag_timeline_tree() {
    clear_popup_cache();
    clear_qrcode_cache();
    clear_segmented_cache();
    clear_tag_cache();
    clear_tree_cache();

    struct State {
        tour_open: bool,
        tour_step: usize,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();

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
                            Button::new("Auto Popover").key("u-pop-btn").build(&theme),
                            text("Uncontrolled Popover Body"),
                        )
                        .title("Auto Pop")
                        .placement(Placement::BottomLeft)
                        .build(&theme, &mut layer),
                    )
                    .child(
                        Tooltip::new(
                            "u-tip",
                            "Colorful Tooltip",
                            Button::new("Color Tip").key("u-tip-btn").build(&theme),
                        )
                        .color(PresetColor::Cyan.seed())
                        .placement(Placement::Bottom)
                        .click_toggle(true)
                        .build(&theme, &mut layer),
                    )
                    .child(
                        Button::new("Open Non-Modal Tour")
                            .key("u-tour-btn")
                            .on_press(|st: &mut State| {
                                st.tour_open = true;
                                st.tour_step = 0;
                            })
                            .build(&theme),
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
                            .build(&theme),
                    )
                    .child(
                        QrCode::new("u-qr-exp", "https://ant.design")
                            .size(120.0)
                            .status(QrStatus::Expired)
                            .build(&theme),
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
                        .build(&theme),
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
                        .build(&theme),
                    ),
            )
            .child(
                row()
                    .gap(10.0)
                    .center_y()
                    .child(Tag::new("Auto Close").key("u-tag-c").closable(true).variant(TagVariant::Solid).build(&theme))
                    .child(Tag::new("Disabled Close").key("u-tag-d").closable(true).disabled(true).build(&theme))
                    .child(CheckableTag::new("u-ctag", "Filter", false).build(&theme)),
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
                        .build(&theme)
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
                        .build(&theme)
                        .w(320.0),
                    ),
            );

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
        .build(&theme, &mut layer);

        AntApp::new(body, layer).build(&theme)
    }

    let mut rt = Runtime::new(
        State { tour_open: false, tour_step: 0 },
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

    fn view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = AntTheme::light().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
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
        .build(&theme);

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
        .build(&theme);

        col().w_full().padding(32.0).gap(16.0).child(t_resp).child(t_scroll)
    }

    // 1. Narrow 480px viewport (416px inner): responsive column hides cleanly; scroll_x preserves full 600px inner table
    let mut rt_narrow = Runtime::new((), view, (480.0, 720.0), Env::new(true, 1.0));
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
    let mut rt_mid = Runtime::new((), view, (720.0, 720.0), Env::new(true, 1.0));
    rt_mid.frame(0.0);
    assert!(rt_mid.duplicate_keys().is_empty());
    assert!(has_key(&rt_mid, "resp-tbl/col-address"), "responsive([Sm]) column must appear at 720px");
    let mid_addr = rect_of(&rt_mid, "resp-tbl/col-address");
    assert!(mid_addr[2] >= 200.0, "Address col at 720px must be wide and readable: {mid_addr:?}");
    let mid_inner = rect_of(&rt_mid, "scroll-tbl/scroll-inner");
    assert!(mid_inner[2] >= 650.0, "scroll_x inner must expand to fill wider 720px viewport: {mid_inner:?}");
}
