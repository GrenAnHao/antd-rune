#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use antd_rune::{
    compute_node_check_state, encode_qr_matrix, hex, relative_luminance,
    toggle_tree_node_checked,
};
use rune::{AppSpec, Cx, El, Env, Key, KeyEvent, col, text};
use serde_json::Value;

fn find_node<'a>(node: &'a Value, pred: &impl Fn(&Value) -> bool) -> Option<&'a Value> {
    if pred(node) {
        return Some(node);
    }
    node.get("children")?
        .as_array()?
        .iter()
        .find_map(|c| find_node(c, pred))
}

#[test]
fn tokens_dark_compact_qr_and_tree_algorithms() {
    let light = AntTheme::light();
    assert_eq!(light.primary.base, hex(0x1677FF));
    assert!((light.control_height - 32.0).abs() < 0.01);
    assert!((light.border_radius - 6.0).abs() < 0.01);
    assert!(!light.dark);

    let dark = AntTheme::dark();
    assert!(dark.dark);
    assert!(relative_luminance(dark.color_bg_base) < relative_luminance(light.color_bg_base));

    let compact = AntTheme::compact();
    assert!(compact.control_height < light.control_height);

    let purple = AntTheme::from_config(&ThemeConfig {
        seed: SeedToken {
            color_primary: PresetColor::Purple.seed(),
            ..SeedToken::default()
        },
        ..ThemeConfig::default()
    });
    assert_eq!(purple.primary.base, PresetColor::Purple.seed());

    let matrix = encode_qr_matrix("https://ant.design");
    assert_eq!(matrix.len(), 25);
    assert_eq!(matrix[0].len(), 25);

    let tree = vec![TreeNode::new("root", "Root").children(vec![
        TreeNode::new("a", "Child A"),
        TreeNode::new("b", "Child B"),
    ])];
    let mut checked = vec!["a".to_owned()];
    assert_eq!(compute_node_check_state(&tree[0], &checked), (false, true));
    toggle_tree_node_checked(&tree, "root", &mut checked);
    assert_eq!(compute_node_check_state(&tree[0], &checked), (true, false));
    toggle_tree_node_checked(&tree, "root", &mut checked);
    assert_eq!(compute_node_check_state(&tree[0], &checked), (false, false));
}

#[derive(Default)]
struct ShowcaseTestState {
    clicks: usize,
    active_tab: String,
    select_open: bool,
    selected: Option<String>,
    modal_open: bool,
    name_err: Option<String>,
    store: WidgetStore,
}

fn init_test_state() -> ShowcaseTestState {
    ShowcaseTestState {
        clicks: 0,
        active_tab: "overview".into(),
        select_open: false,
        selected: None,
        modal_open: false,
        name_err: Some("Required field".into()),
        store: WidgetStore::new(),
    }
}

fn view_test_app(s: &ShowcaseTestState, cx: &mut Cx<ShowcaseTestState>) -> El {
    let theme = AntTheme::light();
    configure_cx(cx, &theme);
    let ui_cx = UiCtx::new(
        theme,
        AntLocale::en_us(),
        s.store.clone(),
        Rc::new(antd_rune::HeadlessHost::new()),
    );

    let btn = Button::new("Increment")
        .key("inc-btn")
        .primary()
        .on_press(|st: &mut ShowcaseTestState| st.clicks += 1)
        .build(&ui_cx);

    let tabs = Tabs::new(
        "main-tabs",
        s.active_tab.clone(),
        vec![
            TabPane::new("overview", "Overview", text("Tab 1 content")),
            TabPane::new("metrics", "Metrics", text("Tab 2 content")),
        ],
    )
    .on_change(|st: &mut ShowcaseTestState, k, _| st.active_tab = k.to_owned())
    .build(&ui_cx);

    let sel = Select::new(
        "region-sel",
        vec![
            SelectOption::new("us-east", "US East"),
            SelectOption::new("eu-west", "EU West"),
        ],
    )
    .value(s.selected.as_deref())
    .open(s.select_open)
    .on_toggle(|st: &mut ShowcaseTestState| st.select_open = !st.select_open)
    .on_close(|st: &mut ShowcaseTestState, _| st.select_open = false)
    .on_choose(|st: &mut ShowcaseTestState, v, _| st.selected = Some(v.to_owned()))
    .build(&ui_cx);

    let form_item = FormItem::new("username", text("Field"))
        .label("Username")
        .required(true)
        .error(s.name_err.as_deref())
        .build(&ui_cx);

    let open_modal_btn = Button::new("Open Modal")
        .key("open-modal-btn")
        .on_press(|st: &mut ShowcaseTestState| st.modal_open = true)
        .build(&ui_cx);

    let modal = Modal::new("test-modal", s.modal_open, "Confirm Action", text("Proceed?"))
        .focus_return("open-modal-btn")
        .on_cancel(|st: &mut ShowcaseTestState, _| st.modal_open = false)
        .on_ok(|st: &mut ShowcaseTestState, _| st.modal_open = false)
        .build(&ui_cx);

    let page = col()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .child(btn)
        .child(tabs)
        .child(sel)
        .child(form_item)
        .child(open_modal_btn)
        .child(modal);

    AntApp::new(page).build(&ui_cx)
}

#[test]
fn headless_interactions_a11y_and_duplicate_key_audit() {
    let app = rune::App::new(AppSpec::new(
        "antd-rune-test",
        (1024.0, 768.0),
        init_test_state,
        view_test_app,
    ));
    let mut rt = app.headless_runtime((1024.0, 768.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty(), "duplicate keys on initial frame");

    // 1. Button press
    rt.click("inc-btn");
    rt.frame(0.016);
    assert_eq!(rt.state.clicks, 1);

    // 2. Tabs switching
    rt.click("main-tabs/tab-metrics");
    rt.frame(0.016);
    assert_eq!(rt.state.active_tab, "metrics");

    // 3. Select open -> choose -> auto-close
    rt.click("region-sel/trigger");
    rt.frame(0.016);
    assert!(rt.state.select_open);
    assert!(rt.duplicate_keys().is_empty(), "duplicate keys with select open");
    rt.click("region-sel/opt-1");
    rt.frame(0.016);
    assert_eq!(rt.state.selected.as_deref(), Some("eu-west"));
    assert!(!rt.state.select_open);

    // 4. FormItem error alert role in AccessKit JSON
    let tree = rt.accessibility_json();
    let alert_node = find_node(&tree, &|n| {
        n.get("role").and_then(Value::as_str) == Some("alert")
            && n.get("name").and_then(Value::as_str) == Some("Required field")
    });
    assert!(alert_node.is_some(), "expected assertive error alert node");

    // 5. Modal open -> Escape dismiss
    rt.click("open-modal-btn");
    rt.frame(0.016);
    assert!(rt.state.modal_open);
    assert!(rt.duplicate_keys().is_empty(), "duplicate keys with modal open");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.modal_open);
    assert!(rt.duplicate_keys().is_empty());
}
