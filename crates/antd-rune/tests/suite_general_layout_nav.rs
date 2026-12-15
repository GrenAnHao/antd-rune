#![forbid(unsafe_code)]

//! Gate 2 (Part 1/3) — Headless Interaction Suite for General, Layout, and Navigation Components.

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{App, AppSpec, Cx, El, Env, col, el, row, text};

struct GenNavState {
    btn_presses: usize,
    loading_presses: usize,
    disabled_presses: usize,
    matrix_hits: usize,
    float_hits: usize,
    fb_group_open: bool,
    copied_count: usize,
    link_hits: usize,
    sider_collapsed: bool,
    split_ratio: f32,
    anchor_active: String,
    crumb_hits: usize,
    dd_open: bool,
    dd_selected: Option<String>,
    ddb_open: bool,
    ddb_action_hits: usize,
    ddb_selected: Option<String>,
    menu_selected: String,
    menu_open: Vec<String>,
    page: usize,
    step: usize,
    active_tab: String,
    tabs: Vec<String>,
    tab_seq: usize,
    store: WidgetStore,
}

fn init_state() -> GenNavState {
    GenNavState {
        btn_presses: 0,
        loading_presses: 0,
        disabled_presses: 0,
        matrix_hits: 0,
        float_hits: 0,
        fb_group_open: false,
        copied_count: 0,
        link_hits: 0,
        sider_collapsed: false,
        split_ratio: 0.5,
        anchor_active: "sec-1".into(),
        crumb_hits: 0,
        dd_open: false,
        dd_selected: None,
        ddb_open: false,
        ddb_action_hits: 0,
        ddb_selected: None,
        menu_selected: "overview".into(),
        menu_open: vec!["sub1".into()],
        page: 1,
        step: 0,
        active_tab: "t1".into(),
        tabs: vec!["t1".into(), "t2".into()],
        tab_seq: 2,
        store: WidgetStore::new(),
    }
}

fn view_app(s: &GenNavState, cx: &mut Cx<GenNavState>) -> El {
    let theme = AntTheme::light();
    configure_cx(cx, &theme);
    let ui_cx = UiCtx::new(
        theme.clone(),
        AntLocale::en_us(),
        s.store.clone(),
        Rc::new(antd_rune::HeadlessHost::new()),
    );

    // 1. General: Button 2D matrix (Color x Variant), loading, disabled, shapes, ButtonGroup
    let colors = [
        ("def", ButtonColor::Default),
        ("pri", ButtonColor::Primary),
        ("dng", ButtonColor::Danger),
        ("pnk", ButtonColor::Preset(PresetColor::Pink)),
        ("pur", ButtonColor::Preset(PresetColor::Purple)),
        ("cyn", ButtonColor::Preset(PresetColor::Cyan)),
    ];
    let variants = [
        ("sol", ButtonVariant::Solid),
        ("out", ButtonVariant::Outlined),
        ("dsh", ButtonVariant::Dashed),
        ("fil", ButtonVariant::Filled),
        ("txt", ButtonVariant::Text),
        ("lnk", ButtonVariant::Link),
    ];
    let mut matrix = row().flex_wrap().gap(4.0);
    for (ck, col_kind) in colors {
        for (vk, var_kind) in variants {
            matrix = matrix.child(
                Button::new(format!("{ck}-{vk}"))
                    .key(format!("btn-{ck}-{vk}"))
                    .color(col_kind)
                    .variant(var_kind)
                    .size(ComponentSize::Small)
                    .on_press(|st: &mut GenNavState| st.matrix_hits += 1)
                    .build(&ui_cx),
            );
        }
    }

    let btn_controls = ButtonGroup::new()
        .key("btn-grp")
        .child(
            Button::new("Primary")
                .key("btn-active")
                .primary()
                .icon(&icons::SEARCH)
                .on_press(|st: &mut GenNavState| st.btn_presses += 1)
                .build(&ui_cx),
        )
        .child(
            Button::new("Loading")
                .key("btn-loading")
                .primary()
                .loading(true)
                .on_press(|st: &mut GenNavState| st.loading_presses += 1)
                .build(&ui_cx),
        )
        .child(
            Button::new("Disabled")
                .key("btn-disabled")
                .disabled(true)
                .on_press(|st: &mut GenNavState| st.disabled_presses += 1)
                .build(&ui_cx),
        )
        .child(
            Button::icon_only(&icons::ANT_LOGO)
                .key("btn-circle")
                .shape(ButtonShape::Circle)
                .ghost(true)
                .build(&ui_cx),
        )
        .build(&ui_cx);

    // FloatButton, FloatButtonGroup, Icons, Typography
    let fb_row = row()
        .gap(8.0)
        .child(
            FloatButton::back_top()
                .key("fb-top")
                .badge(3)
                .on_press(|st: &mut GenNavState| st.float_hits += 1)
                .build(&ui_cx),
        )
        .child(
            FloatButtonGroup::new("fb-grp")
                .open(s.fb_group_open)
                .shape(FloatButtonShape::Square)
                .on_toggle(|st: &mut GenNavState| st.fb_group_open = !st.fb_group_open)
                .item(
                    FloatButton::new()
                        .key("fb-item-1")
                        .icon(&icons::CODE)
                        .on_press(|st: &mut GenNavState| st.float_hits += 10)
                        .build(&ui_cx),
                )
                .build(&ui_cx),
        );

    let icon_strip = row().gap(4.0).children(
        icons::all_icons()
            .iter()
            .take(16)
            .enumerate()
            .map(|(i, (_, ic))| AntIcon::new(ic).size(14.0).build(&ui_cx).key(format!("ic-{i}"))),
    );

    let typo = col()
        .gap(4.0)
        .child(Title::new("Ant Design v6", 1).key("ty-h1").build(&ui_cx))
        .child(Title::new("Section", 3).underline(true).build(&ui_cx))
        .child(
            row()
                .gap(8.0)
                .child(Text::new("cargo test").key("ty-copy").code(true).copyable(|st: &mut GenNavState, _| st.copied_count += 1).build(&ui_cx))
                .child(Text::new("Ctrl+K").keyboard(true).build(&ui_cx))
                .child(Text::new("Highlight").mark(true).strong(true).build(&ui_cx))
                .child(Link::new("Docs").key("ty-link").on_press(|st: &mut GenNavState| st.link_hits += 1).build(&ui_cx))
                .child(Link::new("Dead").key("ty-link-dis").disabled(true).on_press(|st: &mut GenNavState| st.link_hits += 100).build(&ui_cx)),
        )
        .child(Paragraph::new("Enterprise-class UI design language.").ellipsis_lines(2).build(&ui_cx));

    // 2. Layout: Divider, Flex, Grid (Row/Col), Space, SpaceCompact, Masonry, Splitter, Layout/Sider
    let layout_widgets = col()
        .w_full()
        .gap(6.0)
        .child(Divider::new().key("div-h").text("Layout").dashed(true).build(&ui_cx))
        .child(
            Flex::new()
                .key("flex-box")
                .gap(FlexGap::Small)
                .wrap(true)
                .child(Space::new().split(true).child(text("A")).child(Divider::vertical().build(&ui_cx)).child(text("B")).build(&ui_cx))
                .child(SpaceCompact::new().key("sp-compact").child(Button::new("L").build(&ui_cx)).child(Button::new("R").build(&ui_cx)).build(&ui_cx))
                .build(&ui_cx),
        )
        .child(
            Row::new()
                .key("grid-24")
                .gutter(8.0, 8.0)
                .col(Col::new(12, el().h(16.0).fill(theme.primary.bg)).key("col-a"))
                .col(Col::new(8, el().h(16.0).fill(theme.info.bg)).offset(4).key("col-b"))
                .build(&ui_cx),
        )
        .child(
            Masonry::new(3)
                .key("masonry-3")
                .items((0..4).map(|i| el().h(18.0 + i as f32 * 4.0).fill(theme.color_fill_tertiary)))
                .build(&ui_cx),
        )
        .child(
            el().w(400.0).h(48.0).child(
                Splitter::new("split-main", text("Left"), text("Right"))
                    .bounds(0.2, 0.8)
                    .ratio(s.split_ratio)
                    .bind(|st: &mut GenNavState| &mut st.split_ratio)
                    .build(&ui_cx),
            ),
        );

    // 3. Navigation: Anchor, Breadcrumb, Dropdown, DropdownButton, Menu, Pagination, Steps, Tabs
    let anchor = Anchor::new(
        "doc-anchor",
        s.anchor_active.clone(),
        vec![
            AnchorLink::new("sec-1", "When To Use", "ty-h1"),
            AnchorLink::new("sec-2", "Examples", "grid-24"),
        ],
    )
    .direction(AnchorDirection::Horizontal)
    .on_click(|st: &mut GenNavState, k, _| st.anchor_active = k.to_owned())
    .build(&ui_cx);

    let crumb = Breadcrumb::new()
        .key("nav-crumb")
        .item(BreadcrumbItem::new("Home").icon(&icons::HOME).on_press(|st: &mut GenNavState| st.crumb_hits += 1))
        .item(BreadcrumbItem::new("Components"))
        .build(&ui_cx);

    let dd = Dropdown::new(
        "nav-dd",
        Button::new("Menu").key("nav-dd-btn").on_press(|st: &mut GenNavState| st.dd_open = !st.dd_open).build(&ui_cx),
        vec![
            DropdownItem::new("profile", "Profile").icon(&icons::USER),
            DropdownItem::new("logout", "Logout").danger(true).divider_before(),
        ],
    )
    .open(s.dd_open)
    .on_close(|st: &mut GenNavState, _| st.dd_open = false)
    .on_select(|st: &mut GenNavState, k, _| st.dd_selected = Some(k.to_owned()))
    .build(&ui_cx);

    let ddb = DropdownButton::new(
        "nav-ddb",
        "Deploy",
        vec![DropdownItem::new("canary", "Canary"), DropdownItem::new("prod", "Prod")],
    )
    .primary()
    .open(s.ddb_open)
    .on_press(|st: &mut GenNavState| st.ddb_action_hits += 1)
    .on_toggle(|st: &mut GenNavState| st.ddb_open = !st.ddb_open)
    .on_close(|st: &mut GenNavState, _| st.ddb_open = false)
    .on_select(|st: &mut GenNavState, k, _| st.ddb_selected = Some(k.to_owned()))
    .build(&ui_cx);

    let pager = Pagination::new("nav-pager", s.page, 120)
        .page_size(10)
        .show_total("Total 120 items")
        .on_change(|st: &mut GenNavState, p, _| st.page = p)
        .build(&ui_cx);

    let steps = Steps::new(
        "nav-steps",
        s.step,
        vec![StepItem::new("Draft"), StepItem::new("Review"), StepItem::new("Ship")],
    )
    .steps_style(StepsStyle::Navigation)
    .on_change(|st: &mut GenNavState, idx, _| st.step = idx)
    .build(&ui_cx);

    let tab_panes: Vec<TabPane> = s
        .tabs
        .iter()
        .map(|k| TabPane::new(k.clone(), format!("Tab {k}"), text(format!("Pane {k}"))))
        .collect();
    let tabs = Tabs::new("nav-tabs", s.active_tab.clone(), tab_panes)
        .tabs_type(TabsType::EditableCard)
        .on_change(|st: &mut GenNavState, k, _| st.active_tab = k.to_owned())
        .on_add(|st: &mut GenNavState, _| {
            st.tab_seq += 1;
            let k = format!("t{}", st.tab_seq);
            st.tabs.push(k.clone());
            st.active_tab = k;
        })
        .on_close(|st: &mut GenNavState, k, _| {
            st.tabs.retain(|x| x != k);
            if st.active_tab == k {
                st.active_tab = st.tabs.first().cloned().unwrap_or_default();
            }
        })
        .build(&ui_cx);

    let sider = Sider::new("app-sider")
        .sider_theme(SiderTheme::Light)
        .collapsible(true)
        .collapsed(s.sider_collapsed)
        .on_collapse(|st: &mut GenNavState| st.sider_collapsed = !st.sider_collapsed)
        .child(
            Menu::new(
                "app-menu",
                vec![
                    MenuItem::new("overview", "组件总览").badge("v6.7.0"),
                    MenuItem::group(
                        "grp-gen",
                        "通用",
                        vec![MenuItem::new("button", "Button").sub_label("按钮").tag("6.0")],
                    ),
                    MenuItem::submenu("sub1", "Navigation", vec![MenuItem::new("tabs", "Tabs")]),
                ],
            )
            .selected(s.menu_selected.clone())
            .open_keys(&s.menu_open)
            .inline_collapsed(s.sider_collapsed)
            .on_select(|st: &mut GenNavState, k, _| st.menu_selected = k.to_owned())
            .on_open_change(|st: &mut GenNavState, k, _| {
                if let Some(p) = st.menu_open.iter().position(|x| x == k) {
                    st.menu_open.remove(p);
                } else {
                    st.menu_open.push(k.to_owned());
                }
            })
            .build(&ui_cx),
        )
        .build(&ui_cx);

    let scroll_col = col()
        .key("app-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(12.0)
        .gap(6.0)
        .scroll(rune::ScrollSpec { stick_bottom: false })
        .child(matrix)
        .child(btn_controls)
        .child(fb_row)
        .child(icon_strip)
        .child(typo)
        .child(layout_widgets)
        .child(anchor)
        .child(row().gap(12.0).center_y().child(crumb).child(dd).child(ddb))
        .child(pager)
        .child(steps)
        .child(tabs);

    let main_body = Content::new()
        .key("app-content")
        .padding(0.0)
        .child(scroll_col)
        .build(&ui_cx);

    let shell = Layout::new()
        .key("app-layout")
        .child(Header::new().key("app-hdr").height(48.0).child(text("Header")).build(&ui_cx))
        .child(Layout::new().has_sider(true).child(sider).child(main_body).build(&ui_cx))
        .child(Footer::new().key("app-ftr").child(text("Footer")).build(&ui_cx))
        .build(&ui_cx);

    AntApp::new(shell).build(&ui_cx)
}

#[test]
fn gate2_general_layout_and_navigation_real_headless_interactions() {
    let app = App::new(AppSpec::new("gate2-gen-nav", (1440.0, 1600.0), init_state, view_app));
    let mut rt = app.headless_runtime((1440.0, 1600.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty(), "dups: {:?}", rt.duplicate_keys());

    // 1. Button 6x6 Color x Variant matrix + loading/disabled press blocking
    rt.click("btn-def-sol");
    rt.click("btn-pri-fil");
    rt.click("btn-dng-dsh");
    rt.click("btn-pnk-out");
    rt.click("btn-pur-txt");
    rt.click("btn-cyn-lnk");
    rt.frame(0.016);
    assert_eq!(rt.state.matrix_hits, 6);

    rt.click("btn-active");
    rt.click("btn-loading");
    rt.click("btn-disabled");
    rt.frame(0.016);
    assert_eq!(rt.state.btn_presses, 1);
    assert_eq!(rt.state.loading_presses, 0, "loading button must block press");
    assert_eq!(rt.state.disabled_presses, 0, "disabled button must block press");

    // 2. FloatButton & FloatButtonGroup + Typography copyable & Link
    rt.click("fb-top");
    rt.click("fb-grp/trigger");
    rt.frame(0.016);
    assert!(rt.state.fb_group_open);
    rt.click("fb-item-1");
    rt.click("ty-copy-copy");
    rt.click("ty-link");
    rt.click("ty-link-dis");
    rt.frame(0.016);
    assert_eq!(rt.state.float_hits, 11);
    assert_eq!(rt.state.copied_count, 1);
    assert_eq!(rt.state.link_hits, 1, "disabled Link must block press");

    // 3. Layout: Sider collapse trigger & Splitter drag resize
    let sider_w_open = rt.presented("app-sider").unwrap().0[2];
    assert!((sider_w_open - 200.0).abs() < 1.0);
    rt.click("app-sider/trigger");
    for _ in 0..30 {
        rt.frame(0.016);
    }
    assert!(rt.state.sider_collapsed);
    let sider_w_closed = rt.presented("app-sider").unwrap().0[2];
    assert!((sider_w_closed - 64.0).abs() < 2.0);
    rt.click("app-sider/trigger");
    for _ in 0..20 {
        rt.frame(0.016);
    }

    let bar = rt.presented("split-main/bar").unwrap().0;
    let bx = bar[0] + bar[2] * 0.5;
    let by = bar[1] + bar[3] * 0.5;
    rt.pointer_down(bx, by);
    rt.frame(0.016);
    rt.pointer_move(bx + 90.0, by);
    rt.frame(0.016);
    rt.pointer_up(bx + 90.0, by);
    rt.frame(0.016);
    assert!(rt.state.split_ratio > 0.55, "expected splitter ratio > 0.55, got {}", rt.state.split_ratio);

    // 4. Navigation: Anchor, Breadcrumb, Menu, Dropdown, DropdownButton, Pagination (±5 jump), Steps, EditableCard Tabs
    rt.click("doc-anchor/sec-2");
    rt.click("app-menu/item-button");
    rt.frame(0.016);
    assert_eq!(rt.state.anchor_active, "sec-2");
    assert_eq!(rt.state.menu_selected, "button");

    rt.click("nav-dd-btn");
    rt.frame(0.016);
    assert!(rt.state.dd_open);
    rt.click("nav-dd/item-1");
    rt.frame(0.016);
    assert_eq!(rt.state.dd_selected.as_deref(), Some("logout"));
    assert!(!rt.state.dd_open);

    rt.click("nav-ddb/action");
    rt.click("nav-ddb/more");
    rt.frame(0.016);
    assert_eq!(rt.state.ddb_action_hits, 1);
    assert!(rt.state.ddb_open);
    rt.click("nav-ddb/item-0");
    rt.frame(0.016);
    assert_eq!(rt.state.ddb_selected.as_deref(), Some("canary"));
    assert!(!rt.state.ddb_open);

    rt.click("nav-pager/jump-next");
    rt.frame(0.016);
    assert_eq!(rt.state.page, 6, "jump-next must advance +5 pages");
    rt.click("nav-pager/page-7");
    rt.frame(0.016);
    assert_eq!(rt.state.page, 7);
    rt.click("nav-pager/jump-prev");
    rt.frame(0.016);
    assert_eq!(rt.state.page, 2, "jump-prev must step back -5 pages");

    rt.click("nav-steps/step-2");
    rt.frame(0.016);
    assert_eq!(rt.state.step, 2);

    rt.click("nav-tabs/add");
    rt.frame(0.016);
    assert_eq!(rt.state.tabs.len(), 3);
    assert_eq!(rt.state.active_tab, "t3");
    rt.click("nav-tabs/close-t3");
    rt.frame(0.016);
    assert_eq!(rt.state.tabs.len(), 2);
    assert_eq!(rt.state.active_tab, "t1");
    assert!(rt.duplicate_keys().is_empty());
}
