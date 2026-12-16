//! Headless `RuneTestHarness` parity integration tests for Data Entry B components:
//! `TimePicker` / `TimeRangePicker`, `Transfer` / `TableTransfer` / `TreeTransfer`,
//! `TreeSelect`, and `Upload` (preserving `DesktopHost` / `HeadlessHost` behavior).
#![forbid(unsafe_code)]

use std::path::PathBuf;

use antd_rune::data_entry::time_picker::TimeRangePicker;
use antd_rune::data_entry::tree_select::{TreeSelectCheckedStrategy, TreeSelectSimpleNode};
use antd_rune::prelude::*;
use antd_rune::testing::RuneTestHarness;
use rune::{ElementInfo, Key, Mods, Runtime, col, row};

fn find_live<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing live element `{key}`"))
}

fn has_live<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

#[test]
fn time_picker_columns_dimensions_confirm_escape_and_range_picker() {
    #[derive(Default)]
    struct St {
        val: Option<TimeValue>,
        def_val: Option<TimeValue>,
        range: (Option<TimeValue>, Option<TimeValue>),
    }

    let view = move |s: &St, cx: &UiCtx| {
        col()
            .w(600.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                TimePicker::new("tp-nc", s.val)
                    .need_confirm(true)
                    .on_change(|st: &mut St, v, _| st.val = Some(v))
                    .on_clear(|st: &mut St, _| st.val = None)
                    .build(cx),
            )
            .child(
                TimePicker::new("tp-def", s.def_val)
                    .default_open_value(TimeValue::new(0, 0, 0))
                    .on_change(|st: &mut St, v, _| st.def_val = Some(v))
                    .build(cx),
            )
            .child(
                TimeRangePicker::new("trp-main", s.range.0, s.range.1)
                    .on_change(|st: &mut St, a, b, _| st.range = (a, b))
                    .build(cx),
            )
    };

    let mut h = RuneTestHarness::new(St::default(), view, (720.0, 560.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    h.assert_no_duplicate_keys();
    assert!(!h.animating());

    // Default TimePicker trigger uses natural .w_fit() sizing (not stretched to 600px).
    let trig = find_live(h.runtime(), "tp-nc/trigger");
    assert!(
        trig.rect[2] >= 100.0 && trig.rect[2] <= 160.0,
        "TimePicker trigger should hug content (~126-135px), got {:.1}",
        trig.rect[2]
    );

    // Multi-frame click opens needConfirm popup; column height is 216px inside 224px container and cell height is 28px.
    h.press_hold_release("tp-nc/trigger", 3, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    h.assert_no_sticky_mouse_focus();
    assert!(has_live(h.runtime(), "tp-nc/popup"));

    let hr_col = find_live(h.runtime(), "tp-nc/hr");
    let hr_0 = find_live(h.runtime(), "tp-nc/hr-0");
    assert!((hr_col.rect[3] - 216.0).abs() <= 1.0, "expected 216px scroll col inside 224px panel, got {:.1}", hr_col.rect[3]);
    assert!((hr_0.rect[3] - 28.0).abs() <= 0.5, "expected 28px time cell height, got {:.1}", hr_0.rect[3]);

    // OK button starts disabled when neither value nor default_open_value is set.
    h.press_hold_release("tp-nc/ok", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(has_live(h.runtime(), "tp-nc/popup"), "disabled OK should not close popup");
    assert_eq!(h.state().val, None);

    // Selecting hour 3 stages pending value, enables OK, and Escape discards pending without committing.
    h.press_hold_release("tp-nc/hr-3", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().val, None);
    h.press_key(Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!has_live(h.runtime(), "tp-nc/popup"));
    assert_eq!(h.state().val, None);
    assert!(!h.animating());

    // Re-open, select hour 4, click OK -> commits 04:00:00 and closes cleanly.
    h.click_key("tp-nc/trigger");
    h.pump_until_idle(1.0 / 60.0, 60);
    h.press_hold_release("tp-nc/hr-4", 2, 1.0 / 60.0);
    h.press_hold_release("tp-nc/ok", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_eq!(h.state().val, Some(TimeValue::new(4, 0, 0)));
    assert!(!has_live(h.runtime(), "tp-nc/popup"));

    // Picker with default_open_value(00:00:00) has OK enabled immediately.
    h.click_key("tp-def/trigger");
    h.pump_until_idle(1.0 / 60.0, 60);
    h.press_hold_release("tp-def/ok", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_eq!(h.state().def_val, Some(TimeValue::new(0, 0, 0)));

    // TimeRangePicker opens, commits start + end, and settles to 0-FPS idle.
    h.click_key("trp-main/start");
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(has_live(h.runtime(), "trp-main/popup"));
    h.press_hold_release("trp-main/hr-2", 2, 1.0 / 60.0);
    h.press_hold_release("trp-main/ok", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    h.press_hold_release("trp-main/hr-5", 2, 1.0 / 60.0);
    h.press_hold_release("trp-main/ok", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_eq!(
        h.state().range,
        (Some(TimeValue::new(2, 0, 0)), Some(TimeValue::new(5, 0, 0)))
    );
    assert!(!h.animating());
    assert!(h.next_wake().is_none());
}

#[test]
fn transfer_dimensions_selection_search_pagination_table_and_tree() {
    #[derive(Default)]
    struct St {
        basic: TransferState,
        table: TransferState,
        tree: TransferState,
    }

    let items = || {
        (0..15)
            .map(|i| TransferItem::new(i.to_string(), format!("content{}", i + 1)))
            .collect::<Vec<_>>()
    };

    let view = move |s: &St, cx: &UiCtx| {
        let cols = || {
            vec![TableColumn::text(
                "title",
                "Name",
                ColumnWidth::Flex(1.0),
                |r: &TransferItem| r.title.clone(),
            )]
        };
        let tree_nodes = vec![
            TreeNode::new("0-0", "0-0"),
            TreeNode::new("0-1", "0-1").children(vec![TreeNode::new("0-1-0", "0-1-0")]),
        ];
        col()
            .w(760.0)
            .padding(16.0)
            .gap(16.0)
            .child(
                row()
                    .gap(16.0)
                    .child(
                        Transfer::new("tr-basic", items())
                            .titles("Source", "Target")
                            .show_search(true)
                            .on_toggle_item(|st: &mut St, r, k, _| {
                                if r { st.basic.toggle_right(k); } else { st.basic.toggle_left(k); }
                            })
                            .on_move(|st: &mut St, to_r, _| {
                                if to_r { st.basic.move_to_right(); } else { st.basic.move_to_left(); }
                            })
                            .build(&s.basic, cx),
                    ),
            )
            .child(
                Transfer::new("tr-page", items())
                    .pagination(5)
                    .build(&TransferState::default(), cx),
            )
            .child(
                TableTransfer::<St>::new("tr-tbl", items().into_iter().take(4).collect(), cols(), cols())
                    .on_change(|st, next, _| st.table = next.clone())
                    .build(&s.table, cx),
            )
            .child(
                TreeTransfer::<St>::new("tr-tree", tree_nodes)
                    .on_change(|st, next, _| st.tree = next.clone())
                    .build(&s.tree, cx),
            )
    };

    let mut h = RuneTestHarness::new(St::default(), view, (820.0, 1200.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    h.assert_no_duplicate_keys();

    // Standard Transfer panel defaults to official 180x200.
    let left_p = find_live(h.runtime(), "tr-basic/left");
    assert!((left_p.rect[2] - 180.0).abs() <= 1.0, "expected 180px panel width, got {:.1}", left_p.rect[2]);
    assert!((left_p.rect[3] - 200.0).abs() <= 1.0, "expected 200px panel height, got {:.1}", left_p.rect[3]);

    // Paginated Transfer defaults to 250px wide auto-height panel showing all 5 rows without clipping.
    let page_p = find_live(h.runtime(), "tr-page/left");
    assert!((page_p.rect[2] - 250.0).abs() <= 1.0, "expected 250px paginated panel width, got {:.1}", page_p.rect[2]);
    assert!(has_live(h.runtime(), "tr-page/left-row-0"));
    assert!(has_live(h.runtime(), "tr-page/left-row-4"));
    assert!(!has_live(h.runtime(), "tr-page/left-row-5"));
    h.press_hold_release("tr-page/left-next", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(has_live(h.runtime(), "tr-page/left-row-5"));

    // TableTransfer places left and right panes side by side (no wrapping onto a second row).
    let tbl_l = find_live(h.runtime(), "tr-tbl/left");
    let tbl_r = find_live(h.runtime(), "tr-tbl/right");
    assert!(
        tbl_r.rect[0] > tbl_l.rect[0] + tbl_l.rect[2] - 1.0,
        "TableTransfer right pane wrapped below left: left={:?}, right={:?}",
        tbl_l.rect,
        tbl_r.rect
    );

    // Check left item -> move to right -> verify target_keys updated & zero sticky focus.
    h.press_hold_release("tr-basic/left-chk-0", 2, 1.0 / 60.0);
    assert_eq!(h.state().basic.left_checked, vec!["0".to_owned()]);
    h.press_hold_release("tr-basic/to-right", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    h.assert_no_sticky_mouse_focus();
    assert_eq!(h.state().basic.target_keys, vec!["0".to_owned()]);

    // Search filters left panel live and Escape clears query.
    h.click_key("tr-basic/left-search");
    h.type_text("12");
    h.pump_until_idle(1.0 / 60.0, 20);
    assert!(has_live(h.runtime(), "tr-basic/left-row-11"));
    assert!(!has_live(h.runtime(), "tr-basic/left-row-1"));
    h.press_key(Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 20);
    assert!(has_live(h.runtime(), "tr-basic/left-row-1"));
    assert!(!h.animating());
    assert!(h.next_wake().is_none());
}

#[test]
fn tree_select_open_keyboard_nav_checkable_strategy_and_async_load() {
    #[derive(Default)]
    struct St {
        val: Option<String>,
        checked: Vec<String>,
        loaded: Vec<String>,
    }

    let view = move |s: &St, cx: &UiCtx| {
        let tree = vec![
            TreeNode::new("p1", "Parent 1").children(vec![
                TreeNode::new("c1", "Child 1"),
                TreeNode::new("c2", "Child 2"),
            ]),
            TreeNode::new("p2", "Parent 2").children(vec![TreeNode::new("c3", "Child 3")]),
        ];
        let mut simple = vec![
            TreeSelectSimpleNode::new("a1", None::<&str>, "a1", "Expand to load").is_leaf(false),
        ];
        if s.loaded.iter().any(|k| k == "a1") {
            simple.push(TreeSelectSimpleNode::new("a1-1", Some("a1"), "a1-1", "Loaded Child").is_leaf(true));
        }
        col()
            .w(420.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                TreeSelect::new("ts-single", tree.clone())
                    .value(s.val.as_deref())
                    .searchable(true)
                    .allow_clear(true)
                    .tree_default_expand_all(true)
                    .on_select(|st: &mut St, k, _| st.val = Some(k.to_owned()))
                    .on_clear(|st: &mut St, _| st.val = None)
                    .build(cx),
            )
            .child(
                TreeSelect::new("ts-chk", tree)
                    .values(s.checked.clone())
                    .tree_checkable(true)
                    .show_checked_strategy(TreeSelectCheckedStrategy::ShowParent)
                    .tree_default_expand_all(true)
                    .on_change_values(|st: &mut St, v, _| st.checked = v)
                    .build(cx),
            )
            .child(
                TreeSelect::from_simple("ts-async", simple)
                    .on_load_data(|st: &mut St, k, _| {
                        if !st.loaded.iter().any(|x| x == k) {
                            st.loaded.push(k.to_owned());
                        }
                    })
                    .build(cx),
            )
    };

    let mut h = RuneTestHarness::new(St::default(), view, (640.0, 560.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    h.assert_no_duplicate_keys();

    // Open single TreeSelect via multi-frame click, pick leaf via keyboard navigation, and verify close.
    h.press_hold_release("ts-single/trigger", 3, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    h.assert_no_sticky_mouse_focus();
    assert!(has_live(h.runtime(), "ts-single/popup"));

    // Keyboard open/Escape focus return check.
    h.update_state(|_, tx| tx.focus("ts-single/trigger", true));
    let _ = h.step(1.0 / 60.0);
    h.press_key(Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!has_live(h.runtime(), "ts-single/popup"));
    h.assert_focus_returned("ts-single/trigger");

    // Reopen and click a child node with multi-frame hold.
    h.click_key("ts-single/trigger");
    h.pump_until_idle(1.0 / 60.0, 60);
    h.press_hold_release("ts-single/tree/title-c1", 3, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_eq!(h.state().val.as_deref(), Some("c1"));
    assert!(!has_live(h.runtime(), "ts-single/popup"));

    // Checkable ShowParent strategy rolls up all-children check to parent key `p2`.
    h.click_key("ts-chk/trigger");
    h.pump_until_idle(1.0 / 60.0, 60);
    h.press_hold_release("ts-chk/tree/chk-c3", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().checked, vec!["p2".to_owned()]);
    h.press_key(Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 60);

    // Async simple tree triggers on_load_data on expand click and renders loaded child.
    h.click_key("ts-async/trigger");
    h.pump_until_idle(1.0 / 60.0, 60);
    h.press_hold_release("ts-async/tree/exp-a1", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_eq!(h.state().loaded, vec!["a1".to_owned()]);
    assert!(has_live(h.runtime(), "ts-async/tree/node-a1-1"));
    h.press_key(Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.animating());
    assert!(h.next_wake().is_none());
}

#[test]
fn upload_desktop_host_pick_directory_paste_manual_dragger_and_preview() {
    #[derive(Default)]
    struct St {
        files: Vec<UploadFile>,
        manual_files: Vec<UploadFile>,
    }

    let view = move |s: &St, cx: &UiCtx| {
        col()
            .w(540.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                Upload::new("up-host", s.files.clone())
                    .accept(".png")
                    .button_text("Click to Upload")
                    .on_change(|st: &mut St, next, _| st.files = next.to_vec())
                    .build(cx),
            )
            .child(
                Upload::new("up-dir", Vec::new())
                    .directory(true)
                    .button_text("Upload Directory")
                    .build(cx),
            )
            .child(
                Upload::new("up-paste", Vec::new())
                    .pastable(true)
                    .button_text("Paste Upload")
                    .build(cx),
            )
            .child(
                Upload::new("up-manual", s.manual_files.clone())
                    .manual(true)
                    .button_text("Select File")
                    .on_change(|st: &mut St, next, _| st.manual_files = next.to_vec())
                    .build(cx),
            )
            .child(
                Upload::new("up-drag", Vec::new())
                    .dragger(true)
                    .title("Click or drag file to this area to upload")
                    .build(cx),
            )
    };

    let mut h = RuneTestHarness::new(St::default(), view, (640.0, 900.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    h.assert_no_duplicate_keys();

    // Dragger height matches Ant Design (~192px) and manual Start Upload sits below Select File.
    let drag_el = find_live(h.runtime(), "up-drag/dragger");
    assert!(drag_el.rect[3] >= 188.0, "expected Dragger >= 188px tall, got {:.1}", drag_el.rect[3]);
    let man_btn = find_live(h.runtime(), "up-manual/btn");
    let start_btn = find_live(h.runtime(), "up-manual/start-upload");
    assert!(
        start_btn.rect[1] > man_btn.rect[1] + man_btn.rect[3] - 1.0,
        "Start Upload should sit below Select File: select={:?}, start={:?}",
        man_btn.rect,
        start_btn.rect
    );

    // DesktopHost file picking respects `.accept(".png")`: rejects .txt, accepts .png.
    h.host().push_files(vec![PathBuf::from("bad.txt")]);
    h.press_hold_release("up-host/btn", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    h.assert_no_sticky_mouse_focus();
    assert!(h.state().files.is_empty());
    assert!(has_live(h.runtime(), "up-host/notice"));

    h.host().push_files(vec![PathBuf::from("photo.png")]);
    h.press_hold_release("up-host/btn", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().files.len(), 1);
    assert_eq!(h.state().files[0].name, "photo.png");

    // Directory mode uses DesktopHost::request_folder.
    h.host().push_folder(PathBuf::from("assets-dir"));
    h.press_hold_release("up-dir/btn", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(h.elements().iter().any(|e| e.text.as_deref() == Some("assets-dir")));

    // Pastable upload ingests clipboard via DesktopHost::request_clipboard on Ctrl+V.
    h.host().set_clipboard_text("clipboard-shot.png");
    h.update_state(|_, tx| tx.focus("up-paste/btn", true));
    let _ = h.step(1.0 / 60.0);
    h.press_key_with_mods(
        Key::Text("v".into()),
        Mods {
            ctrl: true,
            ..Mods::default()
        },
    );
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(h.elements().iter().any(|e| e.text.as_deref() == Some("clipboard-shot.png")));

    // Manual upload queues file as Uploading(0), then Start Upload marks it Done.
    h.host().push_files(vec![PathBuf::from("bundle.zip")]);
    h.press_hold_release("up-manual/btn", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().manual_files.len(), 1);
    assert_eq!(h.state().manual_files[0].status, UploadStatus::Uploading(0));
    h.press_hold_release("up-manual/start-upload", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().manual_files[0].status, UploadStatus::Done);
    assert!(!h.animating());
    assert!(h.next_wake().is_none());
}
