//! Headless `Runtime` and layout tree unit tests for `SplitWorkspace`, `DockPanel`, and `WorkspaceNode`.

use rune::text;

use super::*;
use antd_primitives::primitives::Slot;
use antd_primitives::testing::RuneTestHarness;
use antd_primitives::testing::drivers::key_center;
use antd_tokens::locale::AntLocale;
use antd_tokens::theme::{DensityProfile, ThemeAlgorithm, ThemeConfig};

fn sample_workspace() -> WorkspaceNode {
    WorkspaceNode::split(
        "root-split",
        SplitAxis::Horizontal,
        vec![
            WorkspaceNode::dock(
                "left-dock",
                vec![
                    DockTabState::new("files", "Explorer"),
                    DockTabState::new("search", "Search").closable(false),
                ],
            ),
            WorkspaceNode::split(
                "right-split",
                SplitAxis::Vertical,
                vec![
                    WorkspaceNode::dock("editor-dock", vec![DockTabState::new("main", "main.rs")]),
                    WorkspaceNode::dock(
                        "bottom-dock",
                        vec![
                            DockTabState::new("term", "Terminal"),
                            DockTabState::new("problems", "Problems"),
                        ],
                    )
                    .with_active_tab("problems"),
                ],
            )
            .with_ratios(vec![0.7, 0.3]),
        ],
    )
    .with_ratios(vec![0.3, 0.7])
    .with_min_sizes(vec![120.0, 200.0])
    .with_collapsible(vec![true, false])
}

#[test]
fn json_snapshot_round_trip_preserves_nested_tree_ratios_collapse_and_active_tabs() {
    let mut tree = sample_workspace();
    assert!(tree.set_split_ratios("root-split", vec![0.48, 0.52]));
    assert!(tree.toggle_collapse("root-split", 0));
    assert!(tree.toggle_maximize("bottom-dock"));

    let json = tree.to_json().expect("serialize workspace");
    let restored = WorkspaceNode::from_json(&json).expect("deserialize workspace");
    assert_eq!(restored, tree);
    assert_eq!(restored.find_maximized_dock().map(WorkspaceNode::id), Some("bottom-dock"));
}

#[test]
fn double_click_reset_and_three_pane_effective_ratios_work() {
    let mut tree = WorkspaceNode::split(
        "tri",
        SplitAxis::Horizontal,
        vec![
            WorkspaceNode::dock("a", vec![DockTabState::new("t1", "A")]),
            WorkspaceNode::dock("b", vec![DockTabState::new("t2", "B")]),
            WorkspaceNode::dock("c", vec![DockTabState::new("t3", "C")]),
        ],
    )
    .with_ratios(vec![0.2, 0.5, 0.3])
    .with_collapsible(vec![true, false, true]);

    assert!(tree.set_split_ratios("tri", vec![0.35, 0.35, 0.30]));
    assert!(tree.toggle_collapse("tri", 0));
    let eff = tree.find("tri").unwrap().effective_ratios().unwrap();
    assert!((eff[0] - 0.0).abs() < 1e-5);
    assert!((eff[1] - (0.35 / 0.65)).abs() < 1e-5);
    assert!((eff[2] - (0.30 / 0.65)).abs() < 1e-5);

    // Resetting sash 0 restores [0.2, 0.5] ratio pair while leaving pane C at 0.30.
    assert!(tree.reset_split("tri", 0));
    let eff_after = tree.find("tri").unwrap().effective_ratios().unwrap();
    assert!((eff_after[0] - 0.2).abs() < 1e-5);
    assert!((eff_after[1] - 0.5).abs() < 1e-5);
    assert!((eff_after[2] - 0.3).abs() < 1e-5);
}

#[test]
fn drag_step_snaps_below_min_threshold_and_restores_pre_collapse_ratio() {
    let mut tree = sample_workspace();
    let snap = SashDragStep {
        start_ratios: vec![0.3, 0.7],
        start_collapsed: vec![false, false],
        start_eff_i: 0.3,
        available_px: 1000.0,
    };

    // Drag to 80px (above 60px snap threshold, below 120px min_size) -> clamps at 120px (0.12).
    assert!(tree.apply_sash_drag("root-split", 0, &snap, 0.08));
    if let Some(WorkspaceNode::Split { ratios, collapsed, .. }) = tree.find("root-split") {
        assert!(!collapsed[0]);
        assert!((ratios[0] - 0.12).abs() < 1e-4);
    }

    // Drag to 40px (below 60px snap threshold) -> snaps collapsed and preserves pre-drag 0.30.
    assert!(tree.apply_sash_drag("root-split", 0, &snap, 0.04));
    if let Some(WorkspaceNode::Split { ratios, collapsed, .. }) = tree.find("root-split") {
        assert!(collapsed[0]);
        assert!((ratios[0] - 0.30).abs() < 1e-4);
    }

    // Expanding restores exact 0.30 : 0.70.
    assert!(tree.toggle_collapse("root-split", 0));
    let eff = tree.find("root-split").unwrap().effective_ratios().unwrap();
    assert!((eff[0] - 0.30).abs() < 1e-4);
    assert!((eff[1] - 0.70).abs() < 1e-4);
}

#[test]
fn tab_close_and_maximize_preserve_invariants() {
    let mut tree = sample_workspace();
    assert!(!tree.close_tab("left-dock", "search")); // non-closable
    assert!(tree.close_tab("left-dock", "files"));
    if let Some(WorkspaceNode::Dock { tabs, active_tab, .. }) = tree.find("left-dock") {
        assert_eq!(tabs.len(), 1);
        assert_eq!(active_tab, "search");
    }

    // Only one dock can be maximized at a time.
    assert!(tree.toggle_maximize("left-dock"));
    assert!(tree.toggle_maximize("bottom-dock"));
    assert_eq!(tree.find_maximized_dock().map(WorkspaceNode::id), Some("bottom-dock"));
    assert!(tree.toggle_maximize("bottom-dock"));
    assert!(tree.find_maximized_dock().is_none());
}

fn demo_layout() -> WorkspaceNode {
    WorkspaceNode::split(
        "root",
        SplitAxis::Horizontal,
        vec![
            WorkspaceNode::dock("sidebar", vec![DockTabState::new("explorer", "Explorer"), DockTabState::new("outline", "Outline")]),
            WorkspaceNode::split(
                "right",
                SplitAxis::Vertical,
                vec![
                    WorkspaceNode::dock("editor", vec![DockTabState::new("main_rs", "main.rs").closable(false), DockTabState::new("lib_rs", "lib.rs")]),
                    WorkspaceNode::dock("bottom", vec![DockTabState::new("terminal", "Terminal"), DockTabState::new("output", "Output")]),
                ],
            ).with_ratios(vec![0.65, 0.35]),
        ],
    ).with_ratios(vec![0.30, 0.70]).with_min_sizes(vec![120.0, 240.0]).with_collapsible(vec![true, false])
}

fn build_demo_ws(ws: SplitWorkspace) -> SplitWorkspace {
    ws.tab_content("explorer", "Files tree")
        .tab_content("outline", "Symbols outline")
        .tab_content("main_rs", Slot::render(|cx| text("fn main() {}").color(cx.theme().color_text).key("main-code")))
        .tab_content("lib_rs", "pub mod desktop;")
        .tab_content("terminal", "$ cargo test")
        .tab_content("output", "Build succeeded")
}

fn double_click_key<S: 'static>(h: &mut RuneTestHarness<S>, key: &str) {
    let (x, y) = key_center(h.runtime(), key);
    let rt = h.runtime_mut();
    rt.pointer_move(x, y); let _ = rt.frame(0.016);
    rt.pointer_down(x, y); let _ = rt.frame(0.016);
    rt.pointer_up(x, y); let _ = rt.frame(0.05);
    rt.pointer_down(x, y); let _ = rt.frame(0.016);
    rt.pointer_up(x, y); let _ = rt.frame(0.016);
}

#[test]
fn double_click_sash_resets_ratios_to_default_and_escape_cancels_drag() {
    let mut h = RuneTestHarness::new(
        demo_layout(),
        |layout, ui| {
            build_demo_ws(SplitWorkspace::controlled("ide", layout.clone()).on_change(|s: &mut WorkspaceNode, next, _| *s = next)).build(ui)
        },
        (1005.0, 600.0),
    );
    h.enable_key_warnings();
    h.assert_no_duplicate_keys();
    assert!(!h.animating());
    assert!(h.next_wake().is_none());

    let p0_init = h.presented("ws-ide/split/root/pane/0").unwrap().0[2];
    let p1_init = h.presented("ws-ide/split/root/pane/1").unwrap().0[2];
    assert!((p0_init / (p0_init + p1_init) - 0.30).abs() < 0.01);

    // Drag sash right by ~180px (~48% : 52%)
    h.drag_key("ws-ide/split/root/sash/0", (180.0, 0.0), 6);
    let p0_drag = h.presented("ws-ide/split/root/pane/0").unwrap().0[2];
    let p1_drag = h.presented("ws-ide/split/root/pane/1").unwrap().0[2];
    assert!((p0_drag / (p0_drag + p1_drag) - 0.48).abs() < 0.015);

    // Escape mid-drag cancels cleanly back to 48% : 52%.
    h.drag_and_cancel_with_escape("ws-ide/split/root/sash/0", (-150.0, 0.0), 4);
    let p0_after_esc = h.presented("ws-ide/split/root/pane/0").unwrap().0[2];
    assert!((p0_after_esc - p0_drag).abs() < 1.0);

    // Double-click sash resets back to exact 30% : 70%, then returns to 0-FPS idle.
    double_click_key(&mut h, "ws-ide/split/root/sash/0");
    let p0_reset = h.presented("ws-ide/split/root/pane/0").unwrap().0[2];
    let p1_reset = h.presented("ws-ide/split/root/pane/1").unwrap().0[2];
    assert!((p0_reset / (p0_reset + p1_reset) - 0.30).abs() < 0.005);

    h.runtime_mut().pointer_leave();
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.animating());
    assert!(h.next_wake().is_none());
}

#[test]
fn snap_collapse_clips_both_axes_and_restore_recovers_width() {
    let mut h = RuneTestHarness::new(
        demo_layout(),
        |layout, ui| {
            build_demo_ws(SplitWorkspace::controlled("snap", layout.clone()).on_change(|s: &mut WorkspaceNode, next, _| *s = next)).build(ui)
        },
        (1006.0, 600.0),
    );

    let p0_before = h.presented("ws-snap/split/root/pane/0").unwrap().0[2];
    assert!(p0_before > 280.0);

    // Drag left below snap threshold (< 60px from 300px => -260px) -> snaps collapsed to 0px.
    h.drag_key("ws-snap/split/root/sash/0", (-260.0, 0.0), 6);
    let pane0 = h.presented("ws-snap/split/root/pane/0").unwrap();
    assert!(pane0.0[2] <= 0.5, "expected collapsed width 0, got {}", pane0.0[2]);
    assert_eq!(pane0.1, 0.0);

    // Inner content must be strictly clipped on both axes (visible area = 0).
    let inner_vis = h.elements().into_iter().find(|e| e.key.as_deref() == Some("dock-panel-snap/sidebar/body")).map(|e| e.visible).unwrap();
    assert!(inner_vis[2] <= 0.5 || inner_vis[3] <= 0.5);

    // Click expand toggle button on sash -> restores exact pre-collapse width!
    h.click_key("ws-snap/split/root/sash/0/toggle-0");
    h.assert_no_sticky_mouse_focus();
    let p0_restored = h.presented("ws-snap/split/root/pane/0").unwrap().0[2];
    assert!((p0_restored - p0_before).abs() < 1.0);

    // Collapse again via drag, then drag collapsed sash outward to restore.
    h.drag_key("ws-snap/split/root/sash/0", (-260.0, 0.0), 6);
    assert!(h.presented("ws-snap/split/root/pane/0").unwrap().0[2] <= 0.5);
    h.drag_key("ws-snap/split/root/sash/0", (180.0, 0.0), 5);
    assert!(h.presented("ws-snap/split/root/pane/0").unwrap().0[2] >= 120.0);
}

#[test]
fn tab_switch_close_maximize_json_roundtrip_and_locale_zero_fps_idle() {
    let mut h = RuneTestHarness::with_config(
        (),
        |_, ui| build_demo_ws(SplitWorkspace::new("uncontrolled", demo_layout())).build(ui),
        (1000.0, 620.0),
        ThemeConfig { algorithms: vec![ThemeAlgorithm::Dark], density: Some(DensityProfile::IdeDense), ..ThemeConfig::default() },
        AntLocale::zh_cn(),
    );
    h.enable_key_warnings();
    h.assert_no_duplicate_keys();
    assert!(!h.animating());
    assert!(h.next_wake().is_none());

    let tip_of = |harness: &RuneTestHarness<()>, key: &str| -> Option<String> {
        harness.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).and_then(|e| e.help)
    };
    assert_eq!(tip_of(&h, "ws-uncontrolled/split/root/sash/0").as_deref(), Some("重置拆分比例"));
    assert_eq!(tip_of(&h, "dock-panel-uncontrolled/bottom/maximize").as_deref(), Some("最大化面板"));
    assert_eq!(tip_of(&h, "dock-panel-uncontrolled/bottom/tab-close/terminal").as_deref(), Some("关闭"));

    // Switch tab and close a tab in bottom dock.
    h.click_key("dock-panel-uncontrolled/bottom/tab/output");
    assert!(h.find("dock-panel-uncontrolled/bottom/content/output").is_some());
    h.click_key("dock-panel-uncontrolled/bottom/tab-close/terminal");
    assert!(h.find("dock-panel-uncontrolled/bottom/tab/terminal").is_none());

    // Maximize bottom dock -> fills workspace; tooltip flips to "还原面板".
    h.click_key("dock-panel-uncontrolled/bottom/maximize");
    assert!(h.find("ws-uncontrolled/split/root").is_none());
    assert_eq!(tip_of(&h, "dock-panel-uncontrolled/bottom/maximize").as_deref(), Some("还原面板"));
    let max_rect = h.presented("dock-panel-uncontrolled/bottom").unwrap().0;
    assert!(max_rect[2] > 990.0 && max_rect[3] > 610.0);

    // Restore -> split layout returns; verify JSON snapshot export & re-import.
    h.click_key("dock-panel-uncontrolled/bottom/maximize");
    assert!(h.find("ws-uncontrolled/split/root").is_some());

    let exported_json = h.store().get::<WorkspaceNode>("", "ws:uncontrolled:layout").unwrap().to_json().unwrap();
    let imported = WorkspaceNode::from_json(&exported_json).unwrap();
    if let Some(WorkspaceNode::Dock { tabs, active_tab, .. }) = imported.find("bottom") {
        assert_eq!(tabs.len(), 1);
        assert_eq!(active_tab, "output");
    } else {
        panic!("expected bottom dock in snapshot");
    }

    // Switch to en-US and verify English tooltips + 0-FPS idle.
    h.set_locale(AntLocale::en_us());
    assert_eq!(tip_of(&h, "ws-uncontrolled/split/root/sash/0").as_deref(), Some("Reset Split Ratio"));
    assert_eq!(tip_of(&h, "dock-panel-uncontrolled/bottom/maximize").as_deref(), Some("Maximize Panel"));
    h.assert_no_sticky_mouse_focus();
    h.assert_no_duplicate_keys();

    h.runtime_mut().pointer_leave();
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.animating());
    assert!(h.next_wake().is_none());
}
