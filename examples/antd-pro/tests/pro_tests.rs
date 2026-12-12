#![forbid(unsafe_code)]

use antd_pro::{ProRoute, SCENES, build_app};
use rune::{Env, Key, KeyEvent};

#[test]
fn all_pro_scenes_render_cleanly() {
    for &(scene, setup) in SCENES {
        let mut rt = build_app().headless_runtime((1280.0, 820.0), Env::new(false, 1.0));
        setup(&mut rt.state);
        rt.frame(0.0);
        assert!(
            rt.duplicate_keys().is_empty(),
            "duplicate keys in pro scene `{scene}`: {:?}",
            rt.duplicate_keys()
        );
        assert!(!rt.elements().is_empty());
    }
}

#[test]
fn work_order_select_all_popconfirm_delete_and_drawer_escape() {
    let mut rt = build_app().headless_runtime((1280.0, 820.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert_eq!(rt.state.route, ProRoute::Dashboard);

    // Navigate to Work Orders via Sider Menu.
    rt.click("pro-nav-menu/item-orders");
    rt.frame(0.016);
    assert_eq!(rt.state.route, ProRoute::WorkOrders);
    let initial_len = rt.state.orders.len();
    assert_eq!(initial_len, 4);
    assert!(rt.state.selected_rows.is_empty());

    // Header select-all checkbox selects all visible work orders, then deselects all.
    rt.click("pro-wo-table/sel-all");
    rt.frame(0.016);
    assert_eq!(rt.state.selected_rows.len(), initial_len);

    rt.click("pro-wo-table/sel-all");
    rt.frame(0.016);
    assert!(rt.state.selected_rows.is_empty());

    // Inspect a row via Drawer, then dismiss with Escape.
    rt.click("pro-inspect-WO-1042");
    rt.frame(0.016);
    assert_eq!(rt.state.drawer_order_id.as_deref(), Some("WO-1042"));
    assert!(rt.duplicate_keys().is_empty());

    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(rt.state.drawer_order_id.is_none());

    // Row Popconfirm delete: open -> No (cancel) -> open -> Yes (confirm delete).
    rt.click("pro-del-btn-WO-1039");
    rt.frame(0.016);
    assert_eq!(rt.state.delete_confirm_id.as_deref(), Some("WO-1039"));
    assert!(rt.duplicate_keys().is_empty());

    rt.click("pro-del-pop-WO-1039/no");
    rt.frame(0.016);
    assert!(rt.state.delete_confirm_id.is_none());
    assert_eq!(rt.state.orders.len(), initial_len);

    rt.click("pro-del-btn-WO-1039");
    rt.frame(0.016);
    rt.click("pro-del-pop-WO-1039/yes");
    rt.frame(0.016);
    assert!(rt.state.delete_confirm_id.is_none());
    assert_eq!(rt.state.orders.len(), initial_len - 1);
    assert!(!rt.state.orders.iter().any(|o| o.id == "WO-1039"));
    assert!(rt.duplicate_keys().is_empty());
}

#[test]
fn work_order_modal_validation_creation_and_wizard_flow() {
    let mut rt = build_app().headless_runtime((1280.0, 820.0), Env::new(false, 1.0));
    rt.frame(0.0);

    rt.click("pro-nav-menu/item-orders");
    rt.frame(0.016);
    let initial_len = rt.state.orders.len();

    // Open New Work Order modal.
    rt.click("pro-new-wo-btn");
    rt.frame(0.016);
    assert!(rt.state.modal_open);
    assert!(rt.duplicate_keys().is_empty());

    // Submit empty title -> stays open and sets validation error.
    rt.click("pro-wo-modal/ok");
    rt.frame(0.016);
    assert!(rt.state.modal_open);
    assert!(rt.state.title_error.is_some());

    // Enter title and submit -> adds WorkOrder and closes modal.
    rt.click("pro-wo-title-input");
    rt.frame(0.016);
    for ch in "Enable Edge HTTP/3".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    rt.click("pro-wo-modal/ok");
    rt.frame(0.016);
    assert!(!rt.state.modal_open);
    assert_eq!(rt.state.orders.len(), initial_len + 1);
    assert_eq!(rt.state.orders[0].title, "Enable Edge HTTP/3");

    // Navigate to Release Wizard and advance through all 3 steps.
    rt.click("pro-nav-menu/item-wizard");
    rt.frame(0.016);
    assert_eq!(rt.state.route, ProRoute::ReleaseWizard);
    assert_eq!(rt.state.wizard_step, 0);

    rt.click("pro-wiz-next0");
    rt.frame(0.016);
    assert_eq!(rt.state.wizard_step, 1);

    rt.click("pro-wiz-publish");
    rt.frame(0.016);
    assert_eq!(rt.state.wizard_step, 2);
    assert!(rt.duplicate_keys().is_empty());
}
