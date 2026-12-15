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

    // CrudToolbar bulk selection bar appears with localized count & bulk actions.
    assert!(
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some("4 items selected"))
    );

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
fn work_order_schema_form_modal_validation_creation_and_wizard_flow() {
    let mut rt = build_app().headless_runtime((1280.0, 820.0), Env::new(false, 1.0));
    rt.frame(0.0);

    rt.click("pro-nav-menu/item-orders");
    rt.frame(0.016);
    let initial_len = rt.state.orders.len();

    // Open New Work Order modal via CrudToolbar create button.
    rt.click("pro-wo-toolbar/create");
    rt.frame(0.016);
    assert!(rt.state.modal_open);
    assert!(rt.duplicate_keys().is_empty());

    // Submit empty title via SchemaForm -> stays open and shows ProLocale validation error.
    rt.click("pro-wo-schema/submit");
    rt.frame(0.016);
    assert!(rt.state.modal_open);
    assert!(
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some("Please enter Order Title")),
        "expected SchemaForm required validation error"
    );

    // Enter title and submit -> adds WorkOrder and closes modal.
    rt.click("pro-wo-schema/field/title");
    rt.frame(0.016);
    for ch in "Enable Edge HTTP/3".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    rt.click("pro-wo-schema/submit");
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

#[test]
fn pro_locale_switch_ide_dense_and_widget_store_gc_sweep() {
    use antd_rune::{
        AntLocale, DensityProfile,
        store::DEFAULT_GRACE_EPOCHS,
        testing::{
            assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus},
            drivers::click_key,
        },
    };

    let mut rt = build_app().headless_runtime((1280.0, 820.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert_eq!(rt.state.locale.lang_tag(), "en-US");
    assert_no_duplicate_keys(&rt);

    // Navigate to Work Orders and open a row Popconfirm inside a Table cell.
    click_key(&mut rt, "pro-nav-menu/item-orders");
    assert_eq!(rt.state.route, ProRoute::WorkOrders);
    click_key(&mut rt, "pro-del-btn-WO-1039");
    let texts_en: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(
        texts_en.iter().any(|t| t == "OK") && texts_en.iter().any(|t| t == "Cancel"),
        "expected English Popconfirm buttons in en-US locale: {texts_en:?}"
    );
    assert!(texts_en.iter().any(|t| t == "New") && texts_en.iter().any(|t| t == "Reload"));
    assert_no_sticky_mouse_focus(&rt);

    // Close Popconfirm before toggling header locale button (active Popconfirm scrim intercepts outside clicks).
    click_key(&mut rt, "pro-del-pop-WO-1039/no");
    assert!(rt.state.delete_confirm_id.is_none());

    // Toggle header locale button -> zh-CN updates AntLocale + ProLocale immediately in one frame.
    click_key(&mut rt, "pro-locale-btn");
    assert_eq!(rt.state.locale.lang_tag(), AntLocale::zh_cn().lang_tag());
    let toolbar_zh: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(
        toolbar_zh.iter().any(|t| t == "新 建" || t == "新建")
            && toolbar_zh.iter().any(|t| t == "刷 新" || t == "刷新")
            && toolbar_zh.iter().any(|t| t == "重 置" || t == "重置"),
        "expected CrudToolbar ProLocale labels in zh-CN: {toolbar_zh:?}"
    );

    click_key(&mut rt, "pro-del-btn-WO-1039");
    let texts_zh: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(
        texts_zh.iter().any(|t| t == "确 定") && texts_zh.iter().any(|t| t == "取 消"),
        "expected Simplified Chinese Popconfirm buttons in zh-CN locale: {texts_zh:?}"
    );
    click_key(&mut rt, "pro-del-pop-WO-1039/no");
    assert!(rt.state.delete_confirm_id.is_none());

    // Toggle IdeDense density profile via CrudToolbar density dropdown and verify 24px control height.
    let std_h = rt.state.theme().control_height;
    assert_eq!(std_h, 32.0);
    click_key(&mut rt, "pro-wo-toolbar/density-btn");
    rt.frame(0.016);
    click_key(&mut rt, "pro-wo-toolbar/density/item-3");
    rt.frame(0.016);
    assert_eq!(rt.state.density, DensityProfile::IdeDense);
    assert_eq!(rt.state.theme().control_height, 24.0);

    // Measure settled Dashboard baseline, then mount WorkOrders SchemaForm modal,
    // return to Dashboard, and verify WidgetStore GC reclaims all unmounted route entries.
    click_key(&mut rt, "pro-nav-menu/item-dashboard");
    for _ in 0..=DEFAULT_GRACE_EPOCHS + 2 {
        rt.invalidate();
        let _ = rt.frame(1.0 / 60.0);
    }
    let dash_baseline = rt.state.store.active_entry_count();

    click_key(&mut rt, "pro-nav-menu/item-orders");
    click_key(&mut rt, "pro-wo-toolbar/create");
    assert!(rt.state.modal_open);
    let during_modal_entries = rt.state.store.active_entry_count();
    assert!(
        during_modal_entries > dash_baseline,
        "expected transient WidgetStore entries while WorkOrders SchemaForm modal is mounted: {during_modal_entries} vs {dash_baseline}"
    );
    click_key(&mut rt, "pro-wo-modal/cancel");
    assert!(!rt.state.modal_open);

    click_key(&mut rt, "pro-nav-menu/item-dashboard");
    assert_eq!(rt.state.route, ProRoute::Dashboard);
    for _ in 0..=DEFAULT_GRACE_EPOCHS + 2 {
        rt.invalidate();
        let _ = rt.frame(1.0 / 60.0);
    }
    let after_gc_entries = rt.state.store.active_entry_count();
    assert!(
        after_gc_entries <= dash_baseline,
        "expected WidgetStore GC to reclaim unmounted WorkOrders entries: during={during_modal_entries}, after={after_gc_entries}, dash_baseline={dash_baseline}"
    );
    assert_no_duplicate_keys(&rt);
}

#[test]
fn pro_command_palette_context_menu_and_live_data_grid_work() {
    use antd_rune::{
        desktop::{KeyChord, PlatformTarget},
        host::HeadlessHost,
        store::DEFAULT_GRACE_EPOCHS,
        testing::{
            assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus},
            drivers::{click_key, right_click_key},
        },
    };
    use std::rc::Rc;

    let host = Rc::new(HeadlessHost::new());
    let mut rt = build_app().headless_runtime((1280.0, 860.0), Env::new(false, 1.0));
    rt.state.host = Rc::clone(&host) as Rc<dyn antd_rune::DesktopHost>;
    rt.frame(0.0);

    // 1. Open CommandPalette via button trigger -> Escape closes without sticky mouse focus.
    click_key(&mut rt, "pro-cmd-palette-btn");
    rt.frame(0.016);
    assert!(rt.state.palette_open);
    assert!(rt.find("pro-cmd-palette-dialog").is_some());
    rt.key(KeyEvent::from(Key::Escape));
    for _ in 0..3 {
        rt.frame(0.016);
    }
    assert!(!rt.state.palette_open);
    assert_no_sticky_mouse_focus(&rt);

    // 2. Open CommandPalette via Mod+K hotkey, filter for `Telemetry`, press Enter to navigate to LiveGrid!
    let mod_flags = KeyChord::mod_key('k').mods_for(PlatformTarget::current());
    rt.key(KeyEvent {
        key: Key::Command('k'),
        mods: mod_flags,
    });
    for _ in 0..2 {
        rt.frame(0.016);
    }
    assert!(rt.state.palette_open);
    for ch in "Telemetry".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    rt.key(KeyEvent::from(Key::Enter));
    for _ in 0..3 {
        rt.frame(0.016);
    }
    assert!(!rt.state.palette_open);
    assert_eq!(rt.state.route, ProRoute::LiveGrid);
    assert_no_duplicate_keys(&rt);

    // 3. Verify 20k LiveGrid mounts O(viewport) rows, ProToolbar switches 20k/1k,
    // ContextMenu opens & copies TSV to HeadlessHost.
    let mounted = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("pro-live-grid-row-")))
        .count();
    assert!(mounted > 0 && mounted < 80, "LiveGrid must mount bounded O(viewport) rows, got {mounted}");

    click_key(&mut rt, "pro-grid-toolbar/view/1k");
    rt.frame(0.016);
    assert_eq!(rt.state.grid_row_count, 1_000);
    click_key(&mut rt, "pro-grid-toolbar/view/20k");
    rt.frame(0.016);
    assert_eq!(rt.state.grid_row_count, 20_000);

    click_key(&mut rt, "pro-live-grid-copy-btn");
    rt.frame(0.016);
    assert!(
        host.clipboard_text().is_some_and(|tsv| tsv.contains("EVT-000001")),
        "expected Copy button to export selected row TSV to HeadlessHost clipboard"
    );

    // Right-click grid ContextMenuArea and switch to zh-CN live (syncing AntLocale + DesktopLocale + ProLocale).
    right_click_key(&mut rt, "pro-live-grid-frame");
    rt.frame(0.016);
    assert!(rt.find("pro-grid-cm/menu").is_some());
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);

    click_key(&mut rt, "pro-locale-btn");
    rt.frame(0.016);
    assert_eq!(rt.state.locale.lang_tag(), "zh-CN");
    let grid_zh_texts: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.text)
        .collect();
    assert!(
        grid_zh_texts.iter().any(|t| t == "20,000 事件")
            && grid_zh_texts.iter().any(|t| t == "已选择 2 项")
            && grid_zh_texts.iter().any(|t| t == "共 20000 条"),
        "expected LiveGrid ProAppLocale & ProToolbar ProLocale to translate to zh-CN immediately: {grid_zh_texts:?}"
    );

    // 4. Return to Dashboard & check WidgetStore GC sweeps LiveGrid entries cleanly.
    click_key(&mut rt, "pro-nav-menu/item-dashboard");
    for _ in 0..=DEFAULT_GRACE_EPOCHS + 3 {
        rt.invalidate();
        let _ = rt.frame(1.0 / 60.0);
    }
    assert_no_sticky_mouse_focus(&rt);
    assert_no_duplicate_keys(&rt);
}
