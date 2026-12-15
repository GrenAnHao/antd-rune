//! Comprehensive headless `Runtime` parity test suite covering all 18 General, Layout,
//! and Navigation components aligned 1:1 with Ant Design v6.7.3.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, el, row, text};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected mounted element `{key}`"))
        .rect
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key))
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    rt.click(key);
    rt.settle_all();
    rt.frame(0.016);
}

#[test]
fn parity_general_button_float_icon_typography() {
    #[derive(Default)]
    struct GenState {
        ok_clicks: usize,
        blocked_clicks: usize,
        fb_clicks: usize,
        link_clicks: usize,
        store: WidgetStore,
    }

    fn view(s: &GenState, cx: &mut Cx<GenState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );

        let long_text = "Ant Design v6 enterprise typography paragraph that wraps cleanly across multiple lines when constrained inside a narrow width box so expanding reveals additional height.";

        let out = col()
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(12.0)
            .child(
                row()
                    .gap(8.0)
                    .child(
                        Button::new("确定")
                            .key("btn-cjk-spaced")
                            .primary()
                            .auto_insert_space(true)
                            .on_press(|st: &mut GenState| st.ok_clicks += 1)
                            .build(&ui_cx),
                    )
                    .child(
                        Button::new("确定")
                            .key("btn-cjk-tight")
                            .primary()
                            .auto_insert_space(false)
                            .build(&ui_cx),
                    )
                    .child(
                        Button::new("Sync")
                            .key("btn-sync-load")
                            .primary()
                            .loading(true)
                            .loading_icon(&icons::SYNC)
                            .on_press(|st: &mut GenState| st.blocked_clicks += 1)
                            .build(&ui_cx),
                    ),
            )
            .child(
                row()
                    .gap(16.0)
                    .center_y()
                    .child(
                        FloatButton::new()
                            .key("fb-over")
                            .badge(123)
                            .badge_overflow(99)
                            .on_press(|st: &mut GenState| st.fb_clicks += 1)
                            .build(&ui_cx),
                    )
                    .child(
                        FloatButton::new()
                            .key("fb-dot")
                            .badge_dot(true)
                            .badge_color(theme.primary.base)
                            .build(&ui_cx),
                    )
                    .child(
                        FloatButton::new()
                            .key("fb-dis")
                            .disabled(true)
                            .on_press(|st: &mut GenState| st.blocked_clicks += 1)
                            .build(&ui_cx),
                    )
                    .child(
                        FloatButton::back_top()
                            .key("fb-prog")
                            .progress(0.72)
                            .on_press(|st: &mut GenState| st.fb_clicks += 10)
                            .build(&ui_cx),
                    )
                    .child(
                        FloatButtonGroup::new("fb-uncontrolled-right")
                            .placement(FloatButtonPlacement::Right)
                            .trigger_icon(&icons::RIGHT)
                            .item(
                                FloatButton::new()
                                    .key("fb-ur-item")
                                    .icon(&icons::COMMENT)
                                    .on_press(|st: &mut GenState| st.fb_clicks += 100)
                                    .build(&ui_cx),
                            )
                            .build(&ui_cx),
                    )
                    .child(
                        FloatButtonGroup::new("fb-static")
                            .static_group(true)
                            .shape(FloatButtonShape::Square)
                            .item(FloatButton::new().key("fb-st-1").content("DOC").build(&ui_cx))
                            .build(&ui_cx),
                    ),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(AntIcon::new(&icons::SMILE).size(20.0).rotate(180.0).build(&ui_cx).key("ic-rot"))
                    .child(AntIcon::new(&icons::SYNC).size(20.0).spin(true).build(&ui_cx).key("ic-spin")),
            )
            .child(
                col()
                    .w(260.0)
                    .gap(8.0)
                    .child(Title::new("Heading", 2).mark(true).key("ty-title").build(&ui_cx))
                    .child(Text::new("Shimmering").shimmer(true).copyable_default().key("ty-shimmer").build(&ui_cx))
                    .child(
                        Paragraph::new(long_text)
                            .key("ty-para-exp")
                            .ellipsis_lines(1)
                            .expandable(true)
                            .suffix("— Ant UED")
                            .build(&ui_cx),
                    )
                    .child(
                        row()
                            .gap(10.0)
                            .child(Link::new("Danger").key("ty-lnk-dng").danger(true).on_press(|st: &mut GenState| st.link_clicks += 1).build(&ui_cx))
                            .child(Link::new("Disabled").key("ty-lnk-dis").disabled(true).on_press(|st: &mut GenState| st.blocked_clicks += 1).build(&ui_cx)),
                    ),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(GenState::default(), view, (960.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty(), "dups: {:?}", rt.duplicate_keys());

    // Button autoInsertSpace widens 2-CJK-char button & never leaves sticky focus
    let w_spaced = rect_of(&rt, "btn-cjk-spaced")[2];
    let w_tight = rect_of(&rt, "btn-cjk-tight")[2];
    assert!(w_spaced > w_tight + 1.0, "autoInsertSpace should widen 2-char CJK button: spaced={w_spaced}, tight={w_tight}");
    click_key(&mut rt, "btn-cjk-spaced");
    assert_eq!(rt.state.ok_clicks, 1);
    assert!(!rt.has_focus(), "mouse click on Button must not leave sticky focus");

    // Loading button & disabled FloatButton block presses
    click_key(&mut rt, "btn-sync-load");
    click_key(&mut rt, "fb-dis");
    click_key(&mut rt, "ty-lnk-dis");
    assert_eq!(rt.state.blocked_clicks, 0);

    // FloatButton badges, progress, static group, and uncontrolled Right placement menu
    assert!(has_key(&rt, "fb-over-badge"));
    assert!(has_key(&rt, "fb-dot-badge-dot"));
    assert!(has_key(&rt, "fb-st-1"));
    click_key(&mut rt, "fb-over");
    click_key(&mut rt, "fb-prog");
    assert!(!has_key(&rt, "fb-ur-item"));
    click_key(&mut rt, "fb-uncontrolled-right/trigger");
    assert!(has_key(&rt, "fb-ur-item"), "uncontrolled FloatButtonGroup must open on click");
    let trig_r = rect_of(&rt, "fb-uncontrolled-right/trigger");
    let item_r = rect_of(&rt, "fb-ur-item");
    assert!(item_r[0] > trig_r[0] + trig_r[2] - 1.0, "Right placement item must expand to right of trigger");
    click_key(&mut rt, "fb-ur-item");
    assert_eq!(rt.state.fb_clicks, 111);
    click_key(&mut rt, "fb-uncontrolled-right/trigger");
    assert!(!has_key(&rt, "fb-ur-item"), "second trigger click must close FloatButtonGroup");

    // Typography expandable paragraph grows in height when expanded, then collapses back
    let h_collapsed = rect_of(&rt, "ty-para-exp")[3];
    click_key(&mut rt, "ty-para-exp-expand");
    let h_expanded = rect_of(&rt, "ty-para-exp")[3];
    assert!(h_expanded > h_collapsed + 12.0, "expanding clamped paragraph must grow height: collapsed={h_collapsed}, expanded={h_expanded}");
    click_key(&mut rt, "ty-para-exp-expand");
    let h_recollapsed = rect_of(&rt, "ty-para-exp")[3];
    assert!((h_recollapsed - h_collapsed).abs() < 2.0, "collapsing paragraph must restore height");

    click_key(&mut rt, "ty-lnk-dng");
    assert_eq!(rt.state.link_clicks, 1);
    assert!(!rt.has_focus());
}

#[test]
fn parity_layout_divider_flex_grid_layout_masonry_space_splitter() {
    #[derive(Default)]
    struct LayState {
        store: WidgetStore,
    }

    fn view(s: &LayState, cx: &mut Cx<LayState>) -> El {
        let theme = AntTheme::light().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );

        let out = col()
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(10.0)
            .child(
                col()
                    .w_full()
                    .child(Divider::new().key("div-dot").variant(DividerVariant::Dotted).size(ComponentSize::Small).text("Dot").build(&ui_cx))
                    .child(Divider::new().key("div-m0").orientation(DividerOrientation::Left).orientation_margin(0.0).size(ComponentSize::Large).text("FlushLeft").build(&ui_cx)),
            )
            .child(
                Flex::new()
                    .key("flx-sb")
                    .full_width(true)
                    .justify(FlexJustify::SpaceBetween)
                    .child(el().key("flx-l").w(40.0).h(20.0).fill(theme.primary.base))
                    .child(el().key("flx-r").w(40.0).h(20.0).fill(theme.primary.hover))
                    .build(&ui_cx),
            )
            .child(
                Row::new()
                    .key("grid-sort")
                    .col(Col::new(18, el().h(20.0).fill(theme.primary.base)).push(6).key("col-push"))
                    .col(Col::new(6, el().h(20.0).fill(theme.primary.hover)).pull(18).key("col-pull"))
                    .build(&ui_cx),
            )
            .child(
                Row::new()
                    .key("grid-ord")
                    .col(Col::new(12, el().h(20.0)).order(2).key("ord-second"))
                    .col(Col::new(12, el().h(20.0)).order(1).key("ord-first"))
                    .build(&ui_cx),
            )
            .child(
                Masonry::new(3)
                    .key("mas-bal")
                    .gutter(10.0)
                    .item_with_height(el().key("m-0").w_full().h(200.0).fill(theme.primary.bg), 200.0)
                    .item_with_height(el().key("m-1").w_full().h(40.0).fill(theme.success.bg), 40.0)
                    .item_with_height(el().key("m-2").w_full().h(40.0).fill(theme.warning.bg), 40.0)
                    .item_with_height(el().key("m-3").w_full().h(50.0).fill(theme.info.bg), 50.0)
                    .build(&ui_cx),
            )
            .child(
                SpaceCompact::new()
                    .key("sp-cmp")
                    .child(SpaceAddon::new("https://").key("sp-addon").build(&ui_cx))
                    .child(Button::new("Go").key("sp-btn").primary().build(&ui_cx))
                    .build(&ui_cx),
            )
            .child(
                el().w(420.0).h(64.0).child(
                    Layout::new()
                        .has_sider(true)
                        .child(Sider::new("u-sider").collapsible(true).build(&ui_cx))
                        .child(Sider::new("h-sider").width(80.0).collapsible(true).hide_trigger(true).build(&ui_cx))
                        .child(Content::new().padding(4.0).child(text("Body")).build(&ui_cx))
                        .build(&ui_cx),
                ),
            )
            .child(
                row()
                    .gap(12.0)
                    .child(
                        el().w(400.0).h(64.0).child(
                            Splitter::new("u-split", el().w_full().h_full(), el().w_full().h_full())
                                .collapsible(true)
                                .ratio(0.5)
                                .build(&ui_cx),
                        ),
                    )
                    .child(
                        el().w(260.0).h(64.0).child(
                            Splitter::new("lock-split", el().w_full().h_full(), el().w_full().h_full())
                                .resizable(false)
                                .ratio(0.5)
                                .build(&ui_cx),
                        ),
                    ),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(LayState::default(), view, (1280.0, 960.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty(), "dups: {:?}", rt.duplicate_keys());

    // Flex SpaceBetween spreads children across full width
    let flx_l = rect_of(&rt, "flx-l");
    let flx_r = rect_of(&rt, "flx-r");
    assert!(flx_r[0] - flx_l[0] > 900.0, "SpaceBetween should spread children across viewport");

    // Grid push/pull & order visually swap columns
    assert!(rect_of(&rt, "col-pull")[0] < rect_of(&rt, "col-push")[0], "col-pull must appear left of col-push");
    assert!(rect_of(&rt, "ord-first")[0] < rect_of(&rt, "ord-second")[0], "order(1) must appear left of order(2)");

    // Masonry shortest-column greedy placement routes m-3 into col 1 (y ~ 50), not col 0 (y ~ 210)
    let m0 = rect_of(&rt, "m-0");
    let m1 = rect_of(&rt, "m-1");
    let m3 = rect_of(&rt, "m-3");
    assert!((m3[0] - m1[0]).abs() < 2.0, "m-3 should land in shortest column 1, not column 0: m0.x={}, m1.x={}, m3.x={}", m0[0], m1[0], m3[0]);
    assert!(m3[1] < m0[1] + 100.0, "m-3 must sit directly under m-1 (40px), got y={}", m3[1]);

    // Responsive Masonry column count calculation
    let m_resp = Masonry::new(3).responsive_columns(1, 2, 3, 4, 4);
    assert_eq!(m_resp.resolve_columns(&AntTheme::light().with_viewport(480.0)), 1);
    assert_eq!(m_resp.resolve_columns(&AntTheme::light().with_viewport(800.0)), 3);
    assert_eq!(m_resp.resolve_columns(&AntTheme::light().with_viewport(1280.0)), 4);

    // SpaceAddon sits flush against Button inside SpaceCompact
    let add_r = rect_of(&rt, "sp-addon");
    let btn_r = rect_of(&rt, "sp-btn");
    assert!(((add_r[0] + add_r[2]) - btn_r[0]).abs() < 1.5, "SpaceAddon and Button must sit flush");

    // Sider hide_trigger omits /trigger; uncontrolled Sider collapses on trigger click
    assert!(!has_key(&rt, "h-sider/trigger"));
    let sw_open = rect_of(&rt, "u-sider")[2];
    assert!((sw_open - 200.0).abs() < 1.0);
    click_key(&mut rt, "u-sider/trigger");
    for _ in 0..30 { rt.frame(0.016); }
    let sw_closed = rect_of(&rt, "u-sider")[2];
    assert!((sw_closed - 64.0).abs() < 2.0, "uncontrolled Sider must collapse to 64px, got {sw_closed}");

    // Uncontrolled Splitter drags 1:1, cancels on Escape, and collapses via button
    let a_start = rect_of(&rt, "u-split/a")[2];
    let bar = rect_of(&rt, "u-split/bar");
    let bx = bar[0] + bar[2] * 0.5;
    let by = bar[1] + bar[3] * 0.5;
    rt.pointer_down(bx, by);
    rt.frame(0.016);
    rt.pointer_move(bx + 60.0, by);
    rt.frame(0.016);
    rt.pointer_up(bx + 60.0, by);
    rt.frame(0.016);
    let a_dragged = rect_of(&rt, "u-split/a")[2];
    assert!(a_dragged > a_start + 45.0, "uncontrolled Splitter must widen pane A: start={a_start}, dragged={a_dragged}");

    // Escape mid-drag cancels back to `a_dragged`
    let bar2 = rect_of(&rt, "u-split/bar");
    let b2x = bar2[0] + bar2[2] * 0.5;
    let b2y = bar2[1] + bar2[3] * 0.5;
    rt.pointer_move(b2x, b2y);
    rt.pointer_down(b2x, b2y);
    rt.frame(0.016);
    rt.pointer_move(b2x - 80.0, b2y);
    rt.frame(0.016);
    let a_mid = rect_of(&rt, "u-split/a")[2];
    assert!(a_mid < a_dragged - 50.0, "mid-drag must shrink pane A before Escape");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    rt.settle_all();
    rt.frame(0.016);
    let a_escaped = rect_of(&rt, "u-split/a")[2];
    assert!((a_escaped - a_dragged).abs() < 3.0, "Escape mid-drag must restore start ratio: a_start={a_start}, a_dragged={a_dragged}, a_mid={a_mid}, a_escaped={a_escaped}");

    // Collapsible start button collapses pane A to ~0, hides collapse-start per official useResizable, and collapse-end restores pane A
    click_key(&mut rt, "u-split/collapse-start");
    assert!(rect_of(&rt, "u-split/a")[2] < 2.0, "collapse-start must collapse pane A to 0px");
    assert!(!has_key(&rt, "u-split/collapse-start"), "collapse-start must hide when pane A is collapsed");
    assert!(has_key(&rt, "u-split/collapse-end"), "collapse-end must remain available to expand pane A");
    click_key(&mut rt, "u-split/collapse-end");
    assert!(rect_of(&rt, "u-split/a")[2] > 100.0, "collapse-end must restore collapsed pane A");

    // Non-resizable Splitter ignores drag
    let lock_start = rect_of(&rt, "lock-split/a")[2];
    let lbar = rect_of(&rt, "lock-split/bar");
    rt.pointer_down(lbar[0] + 4.0, lbar[1] + 20.0);
    rt.pointer_move(lbar[0] + 64.0, lbar[1] + 20.0);
    rt.pointer_up(lbar[0] + 64.0, lbar[1] + 20.0);
    rt.frame(0.016);
    assert!((rect_of(&rt, "lock-split/a")[2] - lock_start).abs() < 1.0, "resizable(false) Splitter must not resize");
}

#[test]
fn parity_navigation_anchor_breadcrumb_dropdown_menu_pagination_steps_tabs() {
    #[derive(Default)]
    struct NavState {
        bc_menu_choice: Option<String>,
        dd_choice: Option<String>,
        dd_stay_hits: usize,
        ddb_action_hits: usize,
        ddb_choice: Option<String>,
        pg_last_size: usize,
        store: WidgetStore,
    }

    fn view(s: &NavState, cx: &mut Cx<NavState>) -> El {
        let theme = AntTheme::light();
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
            .padding(16.0)
            .gap(10.0)
            .child(
                Anchor::new(
                    "u-anc",
                    "a1",
                    vec![
                        AnchorLink::new("a1", "Part 1", "sec-1"),
                        AnchorLink::new("a2", "Part 2", "sec-2"),
                    ],
                )
                .affix(false)
                .show_ink_in_fixed(true)
                .build(&ui_cx),
            )
            .child(
                Breadcrumb::new()
                    .key("bc-ov")
                    .item(BreadcrumbItem::new("Location").separator(":"))
                    .item(
                        BreadcrumbItem::new("Component")
                            .menu(vec![
                                DropdownItem::new("general", "General"),
                                DropdownItem::new("layout", "Layout"),
                            ])
                            .on_menu_select(|st: &mut NavState, k, _| st.bc_menu_choice = Some(k.to_owned())),
                    )
                    .item(BreadcrumbItem::new("Button"))
                    .build(&ui_cx),
            )
            .child(
                row()
                    .gap(12.0)
                    .child(
                        Dropdown::new(
                            "u-dd",
                            Button::new("Uncontrolled DD").key("u-dd-btn").build(&ui_cx),
                            vec![
                                DropdownItem::new("prof", "Profile").extra("⌘P").selected(true),
                                DropdownItem::new("set", "Settings").extra("⌘S"),
                            ],
                        )
                        .arrow(true)
                        .trigger(DropdownTrigger::Click)
                        .popup_footer(el().key("u-dd-foot").child(text("Footer")))
                        .on_select(|st: &mut NavState, k, _| st.dd_choice = Some(k.to_owned()))
                        .build(&ui_cx),
                    )
                    .child(
                        Dropdown::new(
                            "stay-dd",
                            Button::new("Stay Open").key("stay-dd-btn").build(&ui_cx),
                            vec![DropdownItem::new("k1", "Keep open")],
                        )
                        .auto_close(false)
                        .trigger(DropdownTrigger::Click)
                        .on_select(|st: &mut NavState, _, _| st.dd_stay_hits += 1)
                        .build(&ui_cx),
                    )
                    .child(
                        DropdownButton::new(
                            "u-ddb",
                            "Deploy",
                            vec![DropdownItem::new("canary", "Canary")],
                        )
                        .primary()
                        .icon(&icons::USER)
                        .on_press(|st: &mut NavState| st.ddb_action_hits += 1)
                        .on_select(|st: &mut NavState, k, _| st.ddb_choice = Some(k.to_owned()))
                        .build(&ui_cx),
                    ),
            )
            .child(
                Menu::new(
                    "acc-menu",
                    vec![
                        MenuItem::submenu("sub-a", "Sub A", vec![MenuItem::new("a-1", "Item A1").extra("⌘1")]),
                        MenuItem::submenu("sub-b", "Sub B", vec![MenuItem::new("b-1", "Item B1")]),
                    ],
                )
                .accordion(true)
                .open_keys(&["sub-a".into()])
                .build(&ui_cx),
            )
            .child(
                col()
                    .w_full()
                    .gap(6.0)
                    .child(
                        Pagination::new("u-pg", 1, 100)
                            .align(PaginationAlign::End)
                            .show_size_changer(true)
                            .page_size_options(vec![10, 20, 50])
                            .prev_next_text("Prev", "Next")
                            .on_page_size_change(|st: &mut NavState, _, ps, _| st.pg_last_size = ps)
                            .build(&ui_cx),
                    )
                    .child(Pagination::new("hide-pg", 1, 5).page_size(10).hide_on_single_page(true).build(&ui_cx)),
            )
            .child(
                Steps::new(
                    "u-steps",
                    0,
                    vec![
                        StepItem::new("One").icon(&icons::USER),
                        StepItem::new("Two").icon(&icons::LOADING).icon_spin(true),
                        StepItem::new("Three").icon(&icons::SMILE),
                    ],
                )
                .steps_style(StepsStyle::Panel)
                .percent(60.0)
                .clickable(true)
                .build(&ui_cx),
            )
            .child(
                Tabs::new(
                    "u-tabs",
                    "t1",
                    vec![
                        TabPane::new("t1", "Tab 1", el().key("pane-1").child(text("Pane 1"))),
                        TabPane::new("t2", "Tab 2", el().key("pane-2").child(text("Pane 2"))),
                    ],
                )
                .centered(true)
                .indicator_size(20.0)
                .indicator_align(TabIndicatorAlign::End)
                .extra_left(el().key("tabs-ex-l").child(text("L")))
                .extra(el().key("tabs-ex-r").child(text("R")))
                .build(&ui_cx),
            )
            .child(
                Tabs::new(
                    "no-add-tabs",
                    "na1",
                    vec![TabPane::new("na1", "Card 1", text("C1"))],
                )
                .tabs_type(TabsType::EditableCard)
                .hide_add(true)
                .build(&ui_cx),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(NavState::default(), view, (1100.0, 960.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty(), "dups: {:?}", rt.duplicate_keys());

    // Anchor uncontrolled click without sticky focus
    click_key(&mut rt, "u-anc/a2");
    assert!(!rt.has_focus());

    // Breadcrumb dropdown overlay opens on click, selects item, and closes
    assert!(!has_key(&rt, "bc-ov/dd-1/menu"));
    click_key(&mut rt, "bc-ov/dd-1/trigger");
    rt.frame(0.4);
    assert!(has_key(&rt, "bc-ov/dd-1/menu"), "Breadcrumb dropdown must open on click");
    click_key(&mut rt, "bc-ov/dd-1/item-1");
    rt.frame(0.4);
    assert_eq!(rt.state.bc_menu_choice.as_deref(), Some("layout"));
    assert!(!has_key(&rt, "bc-ov/dd-1/menu"));

    // Uncontrolled Dropdown opens, mounts footer, closes on Escape
    click_key(&mut rt, "u-dd/trigger");
    rt.frame(0.4);
    assert!(has_key(&rt, "u-dd/menu"));
    assert!(has_key(&rt, "u-dd-foot"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-dd/menu"), "Escape must close uncontrolled Dropdown");

    // Reopen and select item
    click_key(&mut rt, "u-dd/trigger");
    rt.frame(0.4);
    click_key(&mut rt, "u-dd/item-1");
    rt.frame(0.4);
    assert_eq!(rt.state.dd_choice.as_deref(), Some("set"));
    assert!(!has_key(&rt, "u-dd/menu"));

    // auto_close(false) keeps menu open after item click, closes on Escape
    click_key(&mut rt, "stay-dd/trigger");
    rt.frame(0.4);
    click_key(&mut rt, "stay-dd/item-0");
    rt.frame(0.4);
    assert_eq!(rt.state.dd_stay_hits, 1);
    assert!(has_key(&rt, "stay-dd/menu"), "auto_close(false) must keep menu open after selection");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "stay-dd/menu"));

    // Uncontrolled DropdownButton: left click fires action without opening; right click opens menu
    click_key(&mut rt, "u-ddb/action");
    assert_eq!(rt.state.ddb_action_hits, 1);
    assert!(!has_key(&rt, "u-ddb/menu"));
    click_key(&mut rt, "u-ddb/more");
    rt.frame(0.4);
    assert!(has_key(&rt, "u-ddb/menu"));
    click_key(&mut rt, "u-ddb/item-0");
    rt.frame(0.4);
    assert_eq!(rt.state.ddb_choice.as_deref(), Some("canary"));
    assert!(!has_key(&rt, "u-ddb/menu"));

    // Accordion Menu closes sub-a when opening sub-b
    assert!(has_key(&rt, "acc-menu/item-a-1"));
    assert!(!has_key(&rt, "acc-menu/item-b-1"));
    click_key(&mut rt, "acc-menu/item-sub-b");
    assert!(!has_key(&rt, "acc-menu/item-a-1"), "accordion must collapse previous submenu");
    assert!(has_key(&rt, "acc-menu/item-b-1"), "accordion must expand clicked submenu");

    // Pagination: align End, hide_on_single_page, uncontrolled size changer
    assert!(!has_key(&rt, "hide-pg/page-1"), "hide_on_single_page must omit page buttons");
    assert!(rect_of(&rt, "u-pg/prev")[0] > 400.0, "PaginationAlign::End must push buttons to right");
    click_key(&mut rt, "u-pg/size-changer");
    rt.frame(0.4);
    assert!(has_key(&rt, "u-pg/size-changer/popup"), "clicking size-changer must open popup");
    click_key(&mut rt, "u-pg/size-changer/opt-1");
    rt.frame(0.4);
    assert_eq!(rt.state.pg_last_size, 20, "selecting size-changer option must advance pageSize from 10 to 20");

    // Uncontrolled Steps clickable + Tabs uncontrolled switch + hide_add
    click_key(&mut rt, "u-steps/step-2");
    assert!(!rt.has_focus());

    assert!(has_key(&rt, "pane-1"));
    assert!(!has_key(&rt, "pane-2"));
    assert!(has_key(&rt, "tabs-ex-l"));
    assert!(has_key(&rt, "tabs-ex-r"));
    assert!(!has_key(&rt, "no-add-tabs/add"), "hide_add(true) must omit EditableCard + button");
    click_key(&mut rt, "u-tabs/tab-t2");
    assert!(!has_key(&rt, "pane-1"));
    assert!(has_key(&rt, "pane-2"), "uncontrolled Tabs must switch to Tab 2");
    assert!(!rt.has_focus());
}
