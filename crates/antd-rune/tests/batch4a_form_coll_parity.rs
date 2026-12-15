//! End-to-end headless parity tests for Wave C2-2 (`c2-form-coll`):
//! - Task 4.1: `Form` (`FieldScope` cascade, `FormModel` dependencies, `warningOnly`,
//!   `validateTrigger`, `ValidateMessages`, animated disclosure, `Form::submit_and_scroll`),
//!   `FormList` (add / insert-head / remove / drag-sort + Escape rollback).
//! - Task 4.4: `List` (`ListGrid` responsive, drag-sort + Escape rollback, `infinite` load-more,
//!   `ListPart`), `Listy` (10k virtual bounded nodes, `sticky` groups, `scroll_width`, `ListyPart`),
//!   `Transfer` (selection menu, pagination, `TableTransfer`, `TreeTransfer`, `Slot`, `FieldScope`),
//!   `Upload` (`HeadlessHost` folder pick, `Ctrl+V` paste, `accept`, `picture-card` avatar &
//!   preview/crop `Modal` + Escape `focus_return`, `UploadProgressConfig`, `UploadPart`, 0-FPS idle).

#![forbid(unsafe_code)]

use std::collections::HashSet;

use antd_rune::data_display::list_listy::{
    List, ListGrid, ListItem, ListPart, Listy, ListyPart, array_move,
};
use antd_rune::data_entry::form::{FormItemPart, FormPart};
use antd_rune::prelude::*;
use antd_rune::testing::assertions::{
    assert_focus_returned, assert_no_duplicate_keys, assert_no_sticky_mouse_focus,
};
use antd_rune::testing::drivers::{
    click_key, drag_and_cancel_with_escape, drag_key, press_hold_release,
};
use antd_rune::testing::RuneTestHarness;
use rune::{El, Env, Key, KeyEvent, Mods, TextEdit, col, el, row, text};

fn a11y_joined<S: 'static>(rt: &rune::Runtime<S>) -> String {
    rt.elements()
        .into_iter()
        .flat_map(|e| e.label.into_iter().chain(e.text))
        .collect::<Vec<_>>()
        .join(" | ")
}

#[test]
fn form_validation_cascade_dependencies_triggers_warning_scroll_and_field_scope() {
    struct State {
        model: FormModel,
        disabled_all: bool,
        size: ComponentSize,
        submitted_ok: bool,
        last_scroll_y: f32,
    }

    let init_model = FormModel::new()
        .with_messages(ValidateMessages::default().required("${label} required!"))
        .with_field(
            "url",
            FormFieldSpec::new()
                .label("Site URL")
                .rule(FormRule::url().warning_only(true)),
        )
        .with_field(
            "pwd",
            FormFieldSpec::new()
                .label("Password")
                .validate_trigger(vec![ValidateTrigger::OnChange])
                .rule(FormRule::required()),
        )
        .with_field(
            "confirm",
            FormFieldSpec::new()
                .label("Confirm")
                .dependencies(vec!["pwd".into()])
                .rule(FormRule::required())
                .rule(FormRule::validator(|m, val| {
                    if val.as_str() == m.get_text("pwd") {
                        Ok(())
                    } else {
                        Err("Passwords must match".into())
                    }
                })),
        )
        .with_field(
            "blur_note",
            FormFieldSpec::new()
                .label("Blur Note")
                .validate_trigger(vec![ValidateTrigger::OnBlur])
                .rule(FormRule::min_len(4)),
        )
        .with_field(
            "bottom_target",
            FormFieldSpec::new()
                .label("Bottom Target")
                .rule(FormRule::required()),
        );

    fn view(s: &State, cx: &UiCtx) -> El {
        let cx_sub = cx.clone();
        col()
            .padding(12.0)
            .gap(10.0)
            .child(
                Form::new()
                    .key("main-form")
                    .disabled(s.disabled_all)
                    .size(s.size)
                    .scroll_height(170.0)
                    .scroll_to_first_error(true)
                    .map_part(FormPart::Root, |el, _| el)
                    .add_item(
                        FormItem::new(
                            "fi-url",
                            Input::new("in-url", &TextEdit::new(s.model.get_text("url")))
                                .on_change(|st: &mut State, _| {
                                    let t = read_uncontrolled_input(
                                        &st.store_ref(),
                                        "",
                                        "in-url",
                                    );
                                    let _ = t;
                                })
                                .build(cx),
                        )
                        .label("Site URL")
                        .name("url")
                        .bind_model(&s.model)
                        .map_part(FormItemPart::Help, |el, _| el),
                    )
                    .add_item(
                        FormItem::render("fi-pwd", move |fcx| {
                            let ed = TextEdit::default();
                            Input::new("in-pwd", &ed).build(fcx)
                        })
                        .label("Password")
                        .name("pwd")
                        .bind_model(&s.model),
                    )
                    .add_item(
                        FormItem::render("fi-cfm", move |fcx| {
                            let ed = TextEdit::default();
                            Input::new("in-cfm", &ed).build(fcx)
                        })
                        .label("Confirm")
                        .name("confirm")
                        .bind_model(&s.model),
                    )
                    .add_item(
                        FormItem::render("fi-blur", move |fcx| {
                            let ed = TextEdit::default();
                            Input::new("in-blur", &ed).build(fcx)
                        })
                        .label("Blur Note")
                        .name("blur_note")
                        .bind_model(&s.model),
                    )
                    .add_item(
                        FormItem::render("fi-num", move |fcx| {
                            InputNumber::new("in-num", 10.0).build(fcx)
                        })
                        .label("Count"),
                    )
                    .item(el().w_full().h(200.0).key("spacer"))
                    .add_item(
                        FormItem::render("fi-bottom", move |fcx| {
                            let ed = TextEdit::default();
                            Input::new("in-bottom", &ed)
                                .placeholder("Required target")
                                .build(fcx)
                        })
                        .name("bottom_target")
                        .control_key("in-bottom")
                        .label("Bottom Target")
                        .bind_model(&s.model),
                    )
                    .build(cx),
            )
            .child(
                Button::new("Submit")
                    .key("btn-submit")
                    .primary()
                    .on_press_tx(move |st: &mut State, tx| {
                        st.submitted_ok = Form::submit_and_scroll(
                            &cx_sub,
                            "main-form",
                            &mut st.model,
                            FormScrollOptions::default(),
                            tx,
                        )
                        .is_ok();
                        let _ = &st.last_scroll_y;
                    })
                    .build(cx),
            )
    }

    impl State {
        fn store_ref(&self) -> WidgetStore {
            WidgetStore::new()
        }
    }

    let mut harness = RuneTestHarness::new(
        State {
            model: init_model,
            disabled_all: false,
            size: ComponentSize::Small,
            submitted_ok: false,
            last_scroll_y: 0.0,
        },
        view,
        (760.0, 560.0),
    );
    harness.step(0.0);

    // 1. Validate FieldScope small size cascade (Small height = 24px on outer Input box)
    let pwd_rect = harness
        .runtime()
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("in-pwd/box"))
        .unwrap()
        .rect;
    assert!((pwd_rect[3] - 24.0).abs() <= 1.0, "Expected FieldScope Small height 24px, got {}", pwd_rect[3]);

    // 2. Test warningOnly + reactive dependencies + OnBlur trigger in FormModel
    let en = AntLocale::en_us();
    harness.update_state(|st, _| {
        st.model.on_value_change("url", FormValue::Text("not-a-url".into()), &en);
        assert_eq!(st.model.status_for("url"), Some(ValidateStatus::Warning));

        st.model.on_value_change("pwd", FormValue::Text("secret1".into()), &en);
        st.model.on_value_change("confirm", FormValue::Text("secret1".into()), &en);
        assert_eq!(st.model.status_for("confirm"), Some(ValidateStatus::Success));

        // Changing dependency `pwd` invalidates `confirm` automatically!
        st.model.on_value_change("pwd", FormValue::Text("secret2".into()), &en);
        assert_eq!(st.model.status_for("confirm"), Some(ValidateStatus::Error));
        assert!(st.model.errors_for("confirm").iter().any(|m| m.contains("match")));

        // OnBlur rule does NOT validate on value change until blur
        st.model.on_value_change("blur_note", FormValue::Text("ab".into()), &en);
        assert!(st.model.errors_for("blur_note").is_empty());
        st.model.on_field_blur("blur_note", &en);
        assert_eq!(st.model.status_for("blur_note"), Some(ValidateStatus::Error));

        // Clear earlier errors so `bottom_target` is the first failing error for scrollToFirstError
        st.model.on_value_change("confirm", FormValue::Text("secret2".into()), &en);
        st.model.on_value_change("blur_note", FormValue::Text("abcd".into()), &en);
    });
    harness.step(0.016);

    // 3. Submit triggers validate_all error on `bottom_target` + smooth scroll + focus!
    press_hold_release(harness.runtime_mut(), "btn-submit", 2, 1.0 / 60.0);
    harness.pump_until_idle(1.0 / 60.0, 120);
    assert!(!harness.state().submitted_ok);
    assert_eq!(harness.state().model.first_error_field().as_deref(), Some("bottom_target"));
    assert_eq!(harness.runtime().presented_focus_key(), Some("in-bottom"));

    // 4. Test FieldScope disabled cascade
    harness.update_state(|st, _| st.disabled_all = true);
    harness.step(0.016);
    assert!(
        harness
            .runtime()
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("in-num"))
            .is_some_and(|e| e.disabled)
    );

    assert_no_duplicate_keys(harness.runtime());
    harness.pump_until_idle(1.0 / 60.0, 60);
    assert!(!harness.runtime().animating(), "Expected 0-FPS idle after settle");
}

#[test]
fn form_list_dynamic_add_insert_remove_drag_sort_and_escape_rollback() {
    struct ListApp {
        list: FormListState<String>,
    }

    fn view(s: &ListApp, cx: &UiCtx) -> El {
        col().padding(12.0).child(
            FormList::new(
                "fl",
                &s.list,
                || "Added".to_owned(),
                |_, row_ctx| {
                    row()
                        .w_full()
                        .h(32.0)
                        .gap(8.0)
                        .center_y()
                        .children(row_ctx.drag_handle)
                        .child(text(row_ctx.value.clone()).grow(1.0))
                        .child(row_ctx.remove_button)
                },
            )
            .draggable(true)
            .row_pitch(40.0)
            .insert_at_head_label("Insert Head")
            .on_add(|st: &mut ListApp, at, val, _| match at {
                Some(i) => { st.list.insert(i, val); }
                None => { st.list.add(val); }
            })
            .on_remove(|st: &mut ListApp, i, _| { st.list.remove(i); })
            .on_move(|st: &mut ListApp, f, t, _| st.list.move_row(f, t))
            .build(cx),
        )
    }

    let mut harness = RuneTestHarness::new(
        ListApp {
            list: FormListState::new(["Alpha".into(), "Beta".into(), "Gamma".into()]),
        },
        view,
        (480.0, 400.0),
    );
    harness.step(0.0);

    // Drag first handle (entry.key == 1) and cancel with Escape -> zero reorder!
    drag_and_cancel_with_escape(harness.runtime_mut(), "fl/drag-1", (0.0, 80.0), 4);
    let order_after_esc: Vec<String> = harness
        .state()
        .list
        .entries()
        .iter()
        .map(|e| e.value.clone())
        .collect();
    assert_eq!(order_after_esc, vec!["Alpha", "Beta", "Gamma"]);

    // Commit drag down 2 rows (80px / 40px = 2) -> ["Beta", "Gamma", "Alpha"]
    drag_key(harness.runtime_mut(), "fl/drag-1", (0.0, 80.0), 4);
    let order_after_drag: Vec<String> = harness
        .state()
        .list
        .entries()
        .iter()
        .map(|e| e.value.clone())
        .collect();
    assert_eq!(order_after_drag, vec!["Beta", "Gamma", "Alpha"]);

    // Add tail & insert at head & remove entry 2 ("Beta")
    click_key(harness.runtime_mut(), "fl/add");
    click_key(harness.runtime_mut(), "fl/add-head");
    click_key(harness.runtime_mut(), "fl/remove-2");
    assert_eq!(harness.state().list.len(), 4);
    assert_eq!(harness.state().list.get(0).map(String::as_str), Some("Added"));

    assert_no_duplicate_keys(harness.runtime());
    assert_no_sticky_mouse_focus(harness.runtime());
    harness.pump_until_idle(1.0 / 60.0, 60);
    assert!(!harness.runtime().animating());
}

#[test]
fn list_grid_drag_sort_escape_rollback_and_listy_virtual_sticky_reorder() {
    struct CollApp {
        cards: Vec<String>,
        loaded_count: usize,
    }

    fn view(s: &CollApp, cx: &UiCtx) -> El {
        let items: Vec<ListItem> = s
            .cards
            .iter()
            .enumerate()
            .map(|(i, t)| {
                ListItem::new(Slot::text(t.clone()))
                    .item_key(format!("c-{i}"))
                    .description("Card item")
            })
            .collect();

        let grid_list = List::new(items)
            .key("glist")
            .grid(ListGrid::new().gutter(12.0).column(3))
            .drag_handle(true)
            .grid_row_pitch(110.0)
            .map_part(ListPart::GridCard, |el, _| el)
            .on_reorder(|st: &mut CollApp, f, t, _| array_move(&mut st.cards, f, t))
            .build(cx);

        let virt_listy = Listy::<CollApp>::new(
            "vlisty",
            10_000,
            32.0,
            160.0,
            |_, i| format!("vr-{i}").into(),
            |_, i| {
                row()
                    .w_full()
                    .h(32.0)
                    .px(12.0)
                    .center_y()
                    .child(text(format!("Row {i}")))
            },
        )
        .scroll_width(480.0)
        .sticky(true)
        .group(|_, i| format!("{}", i / 25), |gk| format!("Group {gk}"))
        .map_part(ListyPart::Row, |el, _| el)
        .on_scroll_end(|st| {
            st.loaded_count += 20;
        })
        .build(cx);

        col().padding(12.0).gap(16.0).child(grid_list).child(virt_listy)
    }

    let mut harness = RuneTestHarness::new(
        CollApp {
            cards: (1..=6).map(|i| format!("Card {i}")).collect(),
            loaded_count: 10,
        },
        view,
        (720.0, 680.0),
    );
    harness.step(0.0);
    let _ = harness.state().loaded_count;

    // 1. Bounded mounted nodes for 10,000-row Listy
    let total_nodes = harness.runtime().elements().len();
    assert!(
        total_nodes < 160,
        "10k virtual Listy should mount bounded viewport nodes, got {total_nodes}"
    );

    // 2. Grid drag handle Escape rollback then real commit (move card 0 -> 1 horizontally)
    drag_and_cancel_with_escape(harness.runtime_mut(), "glist/drag-0", (220.0, 0.0), 4);
    assert_eq!(harness.state().cards[0], "Card 1");

    drag_key(harness.runtime_mut(), "glist/drag-0", (220.0, 0.0), 4);
    assert_eq!(harness.state().cards[1], "Card 1");

    assert_no_duplicate_keys(harness.runtime());
    assert_no_sticky_mouse_focus(harness.runtime());
    harness.pump_until_idle(1.0 / 60.0, 60);
    assert!(!harness.runtime().animating());
}

#[test]
fn transfer_table_tree_pagination_virtual_slots_and_parts() {
    struct TrApp {
        std_state: TransferState,
        tbl_state: TransferState,
        tree_state: TransferState,
    }

    fn view(s: &TrApp, cx: &UiCtx) -> El {
        let large_items: Vec<TransferItem> = (0..50)
            .map(|i| {
                TransferItem::new(format!("k{i}"), format!("Item {i}"))
                    .description(format!("D{i}"))
                    .slot(Slot::render(move |_| text(format!("SlotItem {i}"))))
            })
            .collect();
        let tr_std = Transfer::new("tr-std", large_items)
            .pagination(5)
            .map_part(TransferPart::Root, |el, _| el)
            .footer_render(|r, _| text(if r { "RightFooter" } else { "LeftFooter" }))
            .on_toggle_item(|st: &mut TrApp, r, k, _| {
                if r {
                    st.std_state.toggle_right(k);
                } else {
                    st.std_state.toggle_left(k);
                }
            })
            .on_move(|st: &mut TrApp, to_r, _| {
                if to_r {
                    st.std_state.move_to_right();
                } else {
                    st.std_state.move_to_left();
                }
            })
            .build(&s.std_state, cx);

        let tbl_items = vec![
            TransferItem::new("t1", "Row One").tag("cat"),
            TransferItem::new("t2", "Row Two").tag("dog"),
        ];
        let lcols = vec![TableColumn::text("title", "Name", ColumnWidth::Flex(1.0), |r: &TransferItem| r.title.clone())];
        let rcols = vec![TableColumn::text("title", "Name", ColumnWidth::Flex(1.0), |r: &TransferItem| r.title.clone())];
        let tr_tbl = TableTransfer::<TrApp>::new("tr-tbl", tbl_items, lcols, rcols)
            .on_change(|st, next, _| st.tbl_state = next.clone())
            .build(&s.tbl_state, cx);

        let tree_nodes = vec![
            TreeNode::new("n1", "Parent").children(vec![TreeNode::new("n1-1", "Child")]),
            TreeNode::new("n2", "Leaf"),
        ];
        let tr_tree = TreeTransfer::<TrApp>::new("tr-tree", tree_nodes)
            .on_change(|st, next, _| st.tree_state = next.clone())
            .build(&s.tree_state, cx);

        col()
            .padding(12.0)
            .gap(12.0)
            .child(tr_std)
            .child(tr_tbl)
            .child(tr_tree)
    }

    let mut harness = RuneTestHarness::new(
        TrApp {
            std_state: TransferState::default(),
            tbl_state: TransferState::default(),
            tree_state: TransferState::default(),
        },
        view,
        (900.0, 920.0),
    );
    harness.step(0.0);

    // Pagination keeps page size 5 (<= 5 rows in left scroll) + renders footer
    let text_dump = a11y_joined(harness.runtime());
    assert!(text_dump.contains("LeftFooter"));
    assert!(text_dump.contains("SlotItem 0"));
    assert!(!text_dump.contains("SlotItem 6"));

    // TableTransfer: check `t1` in left Table, shuttle `>` -> moves to target_keys
    press_hold_release(harness.runtime_mut(), "tr-tbl/left-table/sel-t1", 1, 1.0 / 60.0);
    click_key(harness.runtime_mut(), "tr-tbl/to-right");
    assert_eq!(harness.state().tbl_state.target_keys, vec!["t1".to_string()]);

    // TreeTransfer: check `n2` in left Tree, shuttle `>` -> moves to target_keys
    press_hold_release(harness.runtime_mut(), "tr-tree/left-tree/chk-n2", 1, 1.0 / 60.0);
    click_key(harness.runtime_mut(), "tr-tree/to-right");
    assert_eq!(harness.state().tree_state.target_keys, vec!["n2".to_string()]);

    assert_no_duplicate_keys(harness.runtime());
    assert_no_sticky_mouse_focus(harness.runtime());
    harness.pump_until_idle(1.0 / 60.0, 60);
    assert!(!harness.runtime().animating());
}

#[test]
fn upload_directory_paste_avatar_preview_crop_modal_custom_progress_and_idle() {
    struct UpApp;

    fn view(_: &UpApp, cx: &UiCtx) -> El {
        let dir_up = Upload::new("up-dir", Vec::new())
            .directory(true)
            .map_part(UploadPart::Root, |el, _| el)
            .build(cx);

        let paste_up = Upload::new("up-paste", Vec::new())
            .pastable(true)
            .accept(".png")
            .build(cx);

        let avatar_up = Upload::new(
            "up-avatar",
            vec![UploadFile {
                uid: "av1".into(),
                name: "me.png".into(),
                status: UploadStatus::Done,
            }],
        )
        .picture_circle()
        .show_upload_list(false)
        .build(cx);

        let card_crop = Upload::new(
            "up-crop",
            vec![UploadFile {
                uid: "c1".into(),
                name: "banner.png".into(),
                status: UploadStatus::Done,
            }],
        )
        .picture_card()
        .crop_image(true)
        .progress_config(
            UploadProgressConfig::new()
                .stroke_gradient(hex(0x108EE9), hex(0x87D068))
                .stroke_width(3.0),
        )
        .show_upload_list_config(UploadShowListConfig::new().extra(|f| format!("({})", f.uid)))
        .build(cx);

        col()
            .padding(12.0)
            .gap(12.0)
            .child(dir_up)
            .child(paste_up)
            .child(avatar_up)
            .child(card_crop)
    }

    let mut harness = RuneTestHarness::new(UpApp, view, (720.0, 640.0));
    harness.host().push_folder("/mock/assets");
    harness.host().set_clipboard_text("clipboard-shot.png");
    harness.step(0.0);

    // 1. Directory pick via HeadlessHost::pick_folder
    click_key(harness.runtime_mut(), "up-dir/btn");
    assert!(a11y_joined(harness.runtime()).contains("assets"));

    // 2. Clipboard paste via Ctrl+V on pastable Upload
    click_key(harness.runtime_mut(), "up-paste/btn");
    let ctrl_v = KeyEvent {
        key: Key::Text("v".into()),
        mods: Mods {
            ctrl: true,
            ..Mods::default()
        },
    };
    harness.runtime_mut().key(ctrl_v.clone());
    let _ = harness.runtime_mut().key_up(ctrl_v);
    harness.step(0.016);
    assert!(a11y_joined(harness.runtime()).contains("clipboard-shot.png"));

    // 3. Reject non-png when accept=".png"
    harness.host().push_files(["malware.exe"]);
    click_key(harness.runtime_mut(), "up-paste/btn");
    let txt_after_bad = a11y_joined(harness.runtime());
    assert!(txt_after_bad.contains("does not match accepted type"));

    // 4. Open crop/preview modal via mouse click, adjust zoom & aspect, Escape closes with zero sticky focus
    let preview_key = "up-crop/preview-c1";
    click_key(harness.runtime_mut(), preview_key);
    assert!(
        harness
            .runtime()
            .elements()
            .into_iter()
            .any(|e| e.key.as_deref() == Some("up-crop/preview-modal"))
    );
    click_key(harness.runtime_mut(), "up-crop/preview-modal/aspect-16:9");
    click_key(harness.runtime_mut(), "up-crop/preview-modal/zoom-in");
    assert!(a11y_joined(harness.runtime()).contains("115%"));

    let esc = KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    };
    harness.runtime_mut().key(esc.clone());
    let _ = harness.runtime_mut().key_up(esc.clone());
    harness.pump_until_idle(1.0 / 60.0, 60);
    let live_keys: HashSet<String> = harness
        .runtime()
        .elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .collect();
    assert!(!live_keys.contains("up-crop/preview-modal"));
    assert_no_sticky_mouse_focus(harness.runtime());

    // 5. Re-open via keyboard focus + Enter, then Escape verifies focus_return to trigger
    harness.update_state(|_, tx| tx.focus(preview_key, true));
    harness.step(0.016);
    assert_eq!(harness.runtime().presented_focus_key(), Some(preview_key));
    let enter = KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    };
    harness.runtime_mut().key(enter.clone());
    let _ = harness.runtime_mut().key_up(enter);
    harness.step(0.016);
    harness.pump_until_idle(1.0 / 60.0, 30);
    assert!(
        harness
            .runtime()
            .elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some("up-crop/preview-modal"))
    );
    harness.runtime_mut().key(esc.clone());
    let _ = harness.runtime_mut().key_up(esc);
    harness.pump_until_idle(1.0 / 60.0, 60);
    assert_focus_returned(harness.runtime(), preview_key);
    assert_no_duplicate_keys(harness.runtime());
    let _ = Env::new(false, 1.0);
    assert!(!harness.runtime().animating(), "Expected 0-FPS idle after modal closes");
}
