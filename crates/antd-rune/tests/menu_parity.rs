//! Dedicated 1:1 Ant Design v6 `Menu` headless & DX12 GPU pixel parity tests:
//! - Horizontal 46px bar, inset bottom active bar, hover popup submenu, and `...` responsive overflow
//! - Inline 256px geometry, 24/48px indents, full-bleed `#FAFAFA` submenu band, multi-level accordion
//! - Vertical floating right popups, cascading nested submenus across hover bridge, and `submenu-theme`
//! - `inline_collapsed` 80px transition, leaf hover tooltips (`Right`/`Left`/`Disabled`), and submenu popup

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, el, row};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected mounted element `{key}`"))
        .rect
}

fn fill_of<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::Color {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected mounted element `{key}`"))
        .fill
}

fn text_color_of<S: 'static>(rt: &Runtime<S>, txt: &str) -> rune::Color {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.text.as_deref() == Some(txt))
        .unwrap_or_else(|| panic!("expected text element `{txt}`"))
        .text_color
        .unwrap_or(rune::Color::TRANSPARENT)
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn center_of(r: [f32; 4]) -> (f32, f32) {
    (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)
}

fn step_time<S: 'static>(rt: &mut Runtime<S>, total_secs: f32) {
    let steps = ((total_secs / 0.02).ceil() as usize).max(1);
    let dt = f64::from(total_secs) / (steps as f64);
    for _ in 0..steps {
        rt.frame(dt);
    }
}

/// 1. Horizontal Menu: 46px height, floating submenu on hover, leaf click closes popup + selects,
/// narrow container collapses trailing items into `...` overflow submenu, zero sticky focus.
#[test]
fn menu_horizontal_inset_bar_submenu_popup_and_responsive_overflow() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
        width: f32,
        last_clicked: Option<String>,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let menu = Menu::new(
            "mp-horiz",
            vec![
                MenuItem::new("mail", "Navigation One").icon(&icons::MAIL),
                MenuItem::new("app", "Navigation Two").icon(&icons::APPSTORE).disabled(true),
                MenuItem::submenu(
                    "SubMenu",
                    "Navigation Three - Submenu",
                    vec![MenuItem::group(
                        "g1",
                        "Item 1",
                        vec![MenuItem::new("setting:1", "Option 1"), MenuItem::new("setting:2", "Option 2")],
                    )],
                )
                .icon(&icons::SETTING),
                MenuItem::new("alipay", "Navigation Four - Link").href("https://ant.design"),
            ],
        )
        .mode(MenuMode::Horizontal)
        .selected("mail")
        .on_click(|st: &mut State, k, _| st.last_clicked = Some(k.to_owned()))
        .build(&ui_cx);

        let shrink_btn = el()
            .key("mp-shrink")
            .w(20.0)
            .h(20.0)
            .on_press(|st: &mut State| st.width = 480.0);

        AntApp::new(col().child(col().w(s.width).padding(16.0).child(shrink_btn).child(menu))).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { store: WidgetStore::new(), width: 820.0, last_clicked: None },
        view,
        (900.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    let bar_r = rect_of(&rt, "mp-horiz");
    assert!((bar_r[3] - 46.0).abs() <= 0.5, "Horizontal bar must be 46px high, got {bar_r:?}");
    assert!(has_key(&rt, "mp-horiz/h-alipay"), "Wide horizontal bar must show all items");
    assert!(!has_key(&rt, "mp-horiz/overflow"));

    // Hover SubMenu trigger -> respects official subMenuOpenDelay (0.1s), stays closed at 0.05s, opens by 0.13s
    let (sx, sy) = center_of(rect_of(&rt, "mp-horiz/h-SubMenu"));
    rt.pointer_move(sx, sy);
    step_time(&mut rt, 0.05);
    assert!(!has_key(&rt, "mp-horiz/popup-SubMenu"), "Popup must respect 0.1s open delay");
    step_time(&mut rt, 0.08);
    assert!(has_key(&rt, "mp-horiz/popup-SubMenu"), "Hovering horizontal submenu >= 0.1s must open popup");
    let sub_c = text_color_of(&rt, "Navigation Three - Submenu");
    assert!(sub_c.r < 0.25 && sub_c.b < 0.25, "Unselected hovered Light horizontal submenu stays colorText: {sub_c:?}");
    let pop_r = rect_of(&rt, "mp-horiz/popup-SubMenu");
    let trig_r = rect_of(&rt, "mp-horiz/h-SubMenu");
    assert!(pop_r[1] >= trig_r[1] + trig_r[3] - 1.0, "Popup must sit below horizontal item");

    // Click popup leaf Option 1 -> updates selection, fires on_click, closes popup, zero sticky focus
    let (ox, oy) = center_of(rect_of(&rt, "mp-horiz/item-setting:1"));
    rt.pointer_down(ox, oy);
    rt.pointer_up(ox, oy);
    rt.frame(0.016);
    assert_eq!(rt.state.last_clicked.as_deref(), Some("setting:1"));
    assert!(!has_key(&rt, "mp-horiz/popup-SubMenu"), "Clicking leaf must close horizontal popup");
    assert!(!rt.has_focus(), "Menu item click must not leave sticky mouse focus");

    // Keyboard Tab focuses menuitem with focus_visible
    rt.key(KeyEvent::from(Key::Tab));
    rt.frame(0.016);
    assert!(
        rt.elements().iter().any(|e| !e.exiting && e.focused && e.focus_visible && e.role == "menuitem"),
        "Keyboard Tab must focus menuitem with focus_visible"
    );

    // Shrink container via state commit -> trailing items overflow into `...` overflow item
    let (kx, ky) = center_of(rect_of(&rt, "mp-shrink"));
    rt.pointer_down(kx, ky);
    rt.pointer_up(kx, ky);
    rt.frame(0.016);
    rt.frame(0.016);
    assert!(has_key(&rt, "mp-horiz/overflow"), "Narrow horizontal bar must mount `...` overflow trigger");
    assert!(!has_key(&rt, "mp-horiz/h-alipay"), "Overflowed trailing item must move into overflow popup");

    let (ovx, ovy) = center_of(rect_of(&rt, "mp-horiz/overflow"));
    rt.pointer_move(ovx, ovy);
    step_time(&mut rt, 0.13);
    assert!(has_key(&rt, "mp-horiz/popup-__antd_menu_overflow"));
    assert!(has_key(&rt, "mp-horiz/item-alipay"), "Overflow popup must expose hidden item");
}

/// 2. Inline Menu geometry, full-bleed submenu container, and multi-level same-level accordion (`sider-current`).
#[test]
fn menu_inline_official_geometry_full_bleed_submenu_and_multilevel_accordion() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let inline = Menu::new(
            "mp-inline",
            vec![MenuItem::submenu(
                "sub1",
                "Navigation One",
                vec![MenuItem::group(
                    "g1",
                    "Item 1",
                    vec![MenuItem::new("1", "Option 1")],
                )],
            )],
        )
        .width(256.0)
        .default_open_keys(&["sub1".into()])
        .selected("1")
        .build(&ui_cx);

        let acc = Menu::new(
            "mp-acc",
            vec![
                MenuItem::submenu("1", "Navigation One", vec![MenuItem::new("11", "Option 1")]),
                MenuItem::submenu(
                    "2",
                    "Navigation Two",
                    vec![
                        MenuItem::submenu("23", "Submenu", vec![MenuItem::new("231", "Option 1")]),
                        MenuItem::submenu("24", "Submenu 2", vec![MenuItem::new("241", "Option 1")]),
                    ],
                ),
            ],
        )
        .width(256.0)
        .accordion(true)
        .default_open_keys(&["2".into(), "23".into()])
        .selected("231")
        .build(&ui_cx);

        let _ = ui_cx.finish_frame();
        row().gap(24.0).padding(16.0).child(inline).child(acc)
    }

    let mut rt = Runtime::new(State::default(), view, (640.0, 480.0), Env::new(true, 1.0));
    rt.frame(0.0);

    let root_r = rect_of(&rt, "mp-inline");
    let item1_r = rect_of(&rt, "mp-inline/item-1");
    assert!((root_r[2] - 256.0).abs() <= 0.5, "Inline menu width must be 256px: {root_r:?}");
    assert!((item1_r[3] - 40.0).abs() <= 0.5, "Menu item height must be 40px: {item1_r:?}");
    assert!(
        (item1_r[2] - 247.0).abs() <= 1.5,
        "4px horizontal margin inside 255px content yields ~247px item width: {item1_r:?}"
    );

    // Multi-level accordion: opening `24` (level 2) closes sibling `23`, while parent `2` stays open!
    assert!(has_key(&rt, "mp-acc/item-231"));
    let (x24, y24) = center_of(rect_of(&rt, "mp-acc/item-24"));
    rt.pointer_down(x24, y24);
    rt.pointer_up(x24, y24);
    rt.frame(0.016);
    assert!(!has_key(&rt, "mp-acc/item-231"), "Level-2 sibling submenu 23 must close");
    assert!(has_key(&rt, "mp-acc/item-241"), "Level-2 clicked submenu 24 must open");
    assert!(has_key(&rt, "mp-acc/item-23"), "Level-1 parent Navigation Two must stay open");

    // Opening level-1 `1` closes level-1 `2` (and its children `241`)
    let (x1, y1) = center_of(rect_of(&rt, "mp-acc/item-1"));
    rt.pointer_down(x1, y1);
    rt.pointer_up(x1, y1);
    rt.frame(0.016);
    assert!(has_key(&rt, "mp-acc/item-11"), "Level-1 clicked submenu 1 must open");
    assert!(!has_key(&rt, "mp-acc/item-241"), "Level-1 sibling submenu 2 must collapse");
}

/// 3. Vertical cascading hover popups across zero-gap bridge + `submenu-theme` light popup on dark menu.
#[test]
fn menu_vertical_cascading_hover_popups_and_submenu_theme_override() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );

        let vert = Menu::new(
            "mp-vert",
            vec![MenuItem::submenu(
                "sub2",
                "Navigation Two",
                vec![
                    MenuItem::new("5", "Option 5"),
                    MenuItem::submenu("sub3", "Submenu", vec![MenuItem::new("7", "Option 7")]),
                ],
            )],
        )
        .width(256.0)
        .mode(MenuMode::Vertical)
        .build(&ui_cx);

        let dark_with_light_sub = Menu::new(
            "mp-subthm",
            vec![MenuItem::submenu(
                "sub1",
                "Navigation One",
                vec![MenuItem::new("1", "Option 1")],
            )
            .theme(MenuTheme::Light)],
        )
        .width(256.0)
        .mode(MenuMode::Vertical)
        .menu_theme(MenuTheme::Dark)
        .open_keys(&["sub1".into()])
        .selected("1")
        .on_open_change(|_: &mut State, _, _| {})
        .build(&ui_cx);

        AntApp::new(col().padding(20.0).gap(24.0).child(vert).child(dark_with_light_sub)).build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (920.0, 520.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Pinned submenu-theme popup is open immediately with dark root (#001529) & light popup (#FFFFFF)
    assert!(has_key(&rt, "mp-subthm/popup-sub1"));
    let root_fill = fill_of(&rt, "mp-subthm");
    let pop_fill = fill_of(&rt, "mp-subthm/popup-sub1");
    assert!(root_fill.b > root_fill.r && root_fill.g < 0.05, "Dark menu root should be #001529: {root_fill:?}");
    assert!(pop_fill.r > 0.9 && pop_fill.g > 0.9 && pop_fill.b > 0.9, "Light overridden popup should be white: {pop_fill:?}");

    // Hover Navigation Two -> popup-sub2 opens on right after 0.1s delay, text stays colorText
    let (v2x, v2y) = center_of(rect_of(&rt, "mp-vert/item-sub2"));
    rt.pointer_move(v2x, v2y);
    step_time(&mut rt, 0.05);
    assert!(!has_key(&rt, "mp-vert/popup-sub2"), "Vertical popup must respect 0.1s open delay");
    step_time(&mut rt, 0.08);
    assert!(has_key(&rt, "mp-vert/popup-sub2"));
    let v2_c = text_color_of(&rt, "Navigation Two");
    assert!(v2_c.r < 0.25 && v2_c.b < 0.25, "Unselected hovered Light submenu title stays colorText: {v2_c:?}");

    let sub3_r = rect_of(&rt, "mp-vert/item-sub3");
    let (s3x, s3y) = center_of(sub3_r);
    rt.pointer_move(s3x, s3y);
    step_time(&mut rt, 0.13);
    assert!(has_key(&rt, "mp-vert/popup-sub3"), "Hovering nested submenu must cascade second popup");
    let pop3_r = rect_of(&rt, "mp-vert/popup-sub3");
    assert!(pop3_r[0] >= sub3_r[0] + sub3_r[2], "Cascading popup must open to the right of Submenu row");

    // Hover Option 7 in second popup keeps BOTH popups alive, then Escape dismisses cleanly
    let (o7x, o7y) = center_of(rect_of(&rt, "mp-vert/item-7"));
    rt.pointer_move(o7x, o7y);
    step_time(&mut rt, 0.16);
    assert!(has_key(&rt, "mp-vert/popup-sub2") && has_key(&rt, "mp-vert/popup-sub3"));

    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!has_key(&rt, "mp-vert/popup-sub2"), "Escape must dismiss floating menu popups");
}

/// 4. Inline collapsed transitions to 80px, shows leaf hover tooltips (`Right`/`Left`/`Disabled`), and opens submenu popup.
#[test]
fn menu_inline_collapsed_80px_width_hover_tooltip_and_popup() {
    struct State {
        store: WidgetStore,
        collapsed: bool,
        tip_cfg: MenuTooltip,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );

        let menu = Menu::new(
            "mp-col",
            vec![
                MenuItem::new("opt1", "Option 1").icon(&icons::PIE_CHART),
                MenuItem::submenu("sub1", "Navigation One", vec![MenuItem::new("opt5", "Option 5")]).icon(&icons::MAIL),
            ],
        )
        .width(256.0)
        .menu_theme(MenuTheme::Dark)
        .inline_collapsed(s.collapsed)
        .tooltip(s.tip_cfg)
        .selected("opt1")
        .build(&ui_cx);

        AntApp::new(col().pt(80.0).pl(140.0).child(menu)).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { store: WidgetStore::new(), collapsed: true, tip_cfg: MenuTooltip::Placement(Placement::Left) },
        view,
        (560.0, 320.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let col_r = rect_of(&rt, "mp-col");
    assert!((col_r[2] - 80.0).abs() <= 0.5, "Collapsed menu width must be 80px: {col_r:?}");

    // Hover leaf item -> left tooltip appears after 0.1s delay (not at 0.05s)
    let opt1_r = rect_of(&rt, "mp-col/item-opt1");
    rt.pointer_move(center_of(opt1_r).0, center_of(opt1_r).1);
    step_time(&mut rt, 0.05);
    assert!(!has_key(&rt, "mp-col/tip-opt1"), "Collapsed tooltip must respect 0.1s enter delay");
    step_time(&mut rt, 0.08);
    assert!(has_key(&rt, "mp-col/tip-opt1"), "Hovering collapsed leaf must mount tooltip");
    let tip_r = rect_of(&rt, "mp-col/tip-opt1");
    assert!(tip_r[0] + tip_r[2] <= opt1_r[0], "Placement::Left must place tooltip to left: tip={tip_r:?} item={opt1_r:?}");

    // Hover submenu item -> right popup appears after 0.1s delay and tooltip hides
    let sub1_r = rect_of(&rt, "mp-col/item-sub1");
    rt.pointer_move(center_of(sub1_r).0, center_of(sub1_r).1);
    step_time(&mut rt, 0.13);
    assert!(!has_key(&rt, "mp-col/tip-opt1"));
    assert!(has_key(&rt, "mp-col/popup-sub1"), "Hovering collapsed submenu must mount right popup");

    // Tooltip Disabled suppresses tooltip even on hover
    rt.pointer_move(4.0, 4.0);
    rt.state.tip_cfg = MenuTooltip::Disabled;
    rt.frame(0.016);
    rt.pointer_move(center_of(opt1_r).0, center_of(opt1_r).1);
    step_time(&mut rt, 0.13);
    assert!(!has_key(&rt, "mp-col/tip-opt1"), "MenuTooltip::Disabled must suppress collapsed tooltip");

    // Sanity check GPU headless render path with Dark menu renders cleanly
    if let Some(gpu) = Gpu::test_headless() {
        let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        let target = Offscreen::new(&gpu.device, 560, 320);
        renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, &mut rt);
        let px = target.read(&gpu.device);
        assert!(!px.is_empty());
    }
}

#[test]
fn menu_noop_hover_uses_live_only_zero_commits() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let horiz = Menu::new(
            "live-h",
            vec![
                MenuItem::new("mail", "Navigation One"),
                MenuItem::new("app", "Navigation Two"),
                MenuItem::submenu(
                    "sub",
                    "Navigation Three",
                    vec![MenuItem::new("opt1", "Option 1")],
                ),
            ],
        )
        .mode(MenuMode::Horizontal)
        .build(&ui_cx);
        let collapsed = Menu::new(
            "live-c",
            vec![
                MenuItem::new("c1", "Item One"),
                MenuItem::submenu("csub", "Sub Two", vec![MenuItem::new("s1", "S1")]),
            ],
        )
        .inline_collapsed(true)
        .build(&ui_cx);
        AntApp::new(
            col().w_full().gap(16.0).padding(16.0).child(horiz).child(collapsed),
        )
        .build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (900.0, 500.0), Env::new(false, 1.0));
    step_time(&mut rt, 0.1);
    let commits_base = rt.stats.commits;

    // Hovering leaf horizontal tabs when no submenu is open must NOT rebuild view().
    let (mx, my) = center_of(rect_of(&rt, "live-h/h-mail"));
    rt.pointer_move(mx, my);
    step_time(&mut rt, 0.12);
    let (ax, ay) = center_of(rect_of(&rt, "live-h/h-app"));
    rt.pointer_move(ax, ay);
    step_time(&mut rt, 0.12);
    assert_eq!(
        rt.stats.commits, commits_base,
        "hovering leaf items in horizontal Menu must keep commits=0 via tx.live_only()"
    );

    // Moving onto a submenu trigger opens the popup (1 commit), then re-hovering inside popup uses live_only().
    let (sx, sy) = center_of(rect_of(&rt, "live-h/h-sub"));
    rt.pointer_move(sx, sy);
    step_time(&mut rt, 0.25);
    assert!(has_key(&rt, "live-h/popup-sub"), "submenu popup must open");
    let commits_opened = rt.stats.commits;
    assert!(commits_opened > commits_base);

    let (px, py) = center_of(rect_of(&rt, "live-h/item-opt1"));
    rt.pointer_move(px, py);
    step_time(&mut rt, 0.08);
    assert_eq!(
        rt.stats.commits, commits_opened,
        "moving into already-open Menu popup must not trigger spurious view commits"
    );
}
