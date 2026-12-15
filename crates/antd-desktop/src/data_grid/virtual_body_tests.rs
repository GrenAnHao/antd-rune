use std::cell::RefCell;
use std::rc::Rc;

use rune::{Cursor, El, Key, Mods, PhysicalInput, TxHandler, row, text};

use antd_primitives::context::UiCtx;
use antd_primitives::primitives::{PopupFrame, PopupWidthMode, SelectionMode};
use antd_primitives::testing::RuneTestHarness;
use antd_tokens::locale::AntLocale;
use antd_tokens::theme::ThemeConfig;
use antd_tokens::types::Placement;

use super::GridRows;
use crate::data_grid::{GridColumn, GridPin, VirtualDataGrid};

#[derive(Clone)]
struct RowData {
    id: String,
    name: String,
    amount: f64,
    tier: String,
}

fn make_cols() -> Vec<GridColumn<RowData>> {
    vec![
        GridColumn::text("id", "ID", |r: &RowData| r.id.clone()).fixed(GridPin::Left).width(90.0),
        GridColumn::text("name", "Name", |r: &RowData| r.name.clone()).width(180.0),
        GridColumn::text("tier", "Tier", |r: &RowData| r.tier.clone()).width(180.0),
        GridColumn::text("amt", "Amount", |r: &RowData| format!("{:.2}", r.amount)).numeric(true).width(140.0),
        GridColumn::text("act", "Action", |r: &RowData| format!("Act-{}", r.id)).fixed(GridPin::Right).width(90.0),
    ]
}

#[test]
fn virtual_100k_rows_bounded_mount_and_pinned_sync() {
    let rows = GridRows::lazy(100_000, |i| RowData {
        id: format!("r{i}"),
        name: format!("Service {i}"),
        amount: (i as f64) * 1.25,
        tier: "pro".into(),
    });
    let mut h = RuneTestHarness::with_config(
        (),
        move |_, cx| {
            VirtualDataGrid::new("g100k", make_cols(), rows.clone(), |r| r.id.clone())
                .height(320.0)
                .row_height(28.0)
                .build(cx)
        },
        (500.0, 360.0),
        ThemeConfig::default(),
        AntLocale::en_us(),
    );
    h.pump_frames(2, 0.016);

    let count_mounted = |h: &RuneTestHarness<()>| -> usize {
        h.runtime()
            .elements()
            .into_iter()
            .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("g100k-row-")))
            .count()
    };
    let initial_rows = count_mounted(&h);
    assert!(initial_rows > 0 && initial_rows < 100, "mounted={initial_rows}");

    h.update_state(|_, tx| tx.scroll_to_instant_f64("g100k-viewport", 0.0, 1_400_000.0));
    h.pump_frames(3, 0.016);
    let mid_rows = count_mounted(&h);
    assert!(mid_rows > 0 && mid_rows < 100, "mid mounted={mid_rows}");
    assert!(h.runtime().elements().iter().any(|e| e.key.as_deref() == Some("g100k-row-r50000")));

    h.update_state(|_, tx| tx.scroll_to_x("g100k-viewport", 180.0));
    h.pump_frames(3, 0.016);
    let elems = h.runtime().elements();
    let vp = elems.iter().find(|e| e.key.as_deref() == Some("g100k-viewport")).unwrap().rect;
    let hdr_left = elems.iter().find(|e| e.key.as_deref() == Some("g100k-hdr-left")).unwrap().rect;
    let row_left = elems.iter().find(|e| e.key.as_deref() == Some("g100k-r-r50000-left")).unwrap().rect;
    let row_center = elems.iter().find(|e| e.key.as_deref() == Some("g100k-r-r50000-center")).unwrap().rect;
    let row_right = elems.iter().find(|e| e.key.as_deref() == Some("g100k-r-r50000-right")).unwrap().rect;
    assert!((hdr_left[0] - vp[0]).abs() < 1.5 && (row_left[0] - vp[0]).abs() < 1.5);
    assert!((row_left[1] - row_center[1]).abs() < 0.5 && (row_right[1] - row_center[1]).abs() < 0.5);
    assert!((row_right[0] + row_right[2] - (vp[0] + vp[2])).abs() < 1.5);
}

#[test]
fn selection_shift_range_ctrl_toggle_disabled_and_keyboard() {
    #[derive(Default)]
    struct State {
        sel: Rc<RefCell<Vec<usize>>>,
    }
    let sel = Rc::new(RefCell::new(Vec::new()));
    let rows = GridRows::from(
        (0..8)
            .map(|i| RowData {
                id: format!("r{i}"),
                name: format!("Row {i}"),
                amount: i as f64,
                tier: "free".into(),
            })
            .collect::<Vec<_>>(),
    );
    let mut h = RuneTestHarness::with_config(
        State { sel: Rc::clone(&sel) },
        move |_, cx| {
            let cols = vec![
                GridColumn::text("id", "ID", |r: &RowData| r.id.clone()).width(80.0),
                GridColumn::text("name", "Name", |r: &RowData| r.name.clone()).width(180.0),
            ];
            VirtualDataGrid::new("gsel", cols, rows.clone(), |r| r.id.clone())
                .selection_mode(SelectionMode::Multiple)
                .is_row_disabled(|_, orig| orig == 2)
                .on_selection_change::<State>(|s, v, _| *s.sel.borrow_mut() = v.to_vec())
                .build(cx)
        },
        (460.0, 360.0),
        ThemeConfig::default(),
        AntLocale::en_us(),
    );
    h.pump_frames(2, 0.016);

    h.click_key("gsel-c-r1-name");
    h.pump_frames(2, 0.016);
    assert_eq!(sel.borrow().as_slice(), &[1]);
    let frame = h
        .runtime()
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("gsel-frame"))
        .unwrap();
    assert!(frame.focused && !frame.focus_visible, "click must focus without sticky ring");

    h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::SHIFT));
    h.click_key("gsel-c-r4-name");
    h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::NONE));
    h.pump_frames(2, 0.016);
    assert_eq!(sel.borrow().as_slice(), &[1, 3, 4], "disabled row 2 must be skipped");

    h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::CTRL));
    h.click_key("gsel-c-r6-name");
    h.click_key("gsel-c-r3-name");
    h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::NONE));
    h.pump_frames(2, 0.016);
    assert_eq!(sel.borrow().as_slice(), &[1, 4, 6]);

    h.press_key(Key::End);
    h.pump_frames(2, 0.016);
    assert_eq!(sel.borrow().as_slice(), &[7]);
}

fn build_cell_tier_picker<S: 'static>(
    cx: &UiCtx,
    key: String,
    cur: &str,
    on_pick: impl Fn(&mut S, &str) + 'static,
) -> El {
    let (store, scope, theme) = (cx.store().clone(), cx.scope().to_owned(), cx.theme());
    let open = store.get_or_insert_with(&scope, &key, || false);
    let trig_key = format!("{key}/trigger");
    if open {
        let mut popup = PopupFrame::new(format!("{key}/popup"), trig_key.clone())
            .placement(Placement::BottomLeft)
            .width_mode(PopupWidthMode::MinTrigger);
        let on_pick = Rc::new(on_pick);
        for (val, txt) in [("free", "Free"), ("pro", "Pro")] {
            let (s, sc, k, cb) = (store.clone(), scope.clone(), key.clone(), Rc::clone(&on_pick));
            popup = popup.child(
                row()
                    .key(format!("{key}/opt-{val}"))
                    .w_full()
                    .px(8.0)
                    .py(4.0)
                    .hover_fill(theme.color_fill_tertiary)
                    .cursor(Cursor::Pointer)
                    .on_press(TxHandler::new(move |st: &mut S, _| {
                        cb(st, val);
                        s.set(&sc, &k, false);
                    }))
                    .child(text(txt).font(theme.font_base()).color(theme.color_text)),
            );
        }
        cx.push_popup(popup.build(cx));
    }
    let (s, sc, k) = (store, scope, key);
    row()
        .key(trig_key)
        .w(130.0)
        .h(26.0)
        .px(8.0)
        .items_center()
        .radius(theme.border_radius_sm)
        .border(1.0, theme.color_border)
        .border_layout()
        .cursor(Cursor::Pointer)
        .keyboard_focus_only()
        .on_press(TxHandler::any(move |_| {
            s.update(&sc, &k, || false, |o| *o = !*o);
        }))
        .child(text(if cur == "pro" { "Pro" } else { "Free" }).font(theme.font_base()).color(theme.color_text))
}

#[test]
fn nested_uictx_select_popup_inside_virtual_cell() {
    #[derive(Default)]
    struct State {
        picked: Rc<RefCell<String>>,
    }
    let picked = Rc::new(RefCell::new(String::from("free")));
    let p_cb = Rc::clone(&picked);
    let mut h = RuneTestHarness::with_config(
        State { picked },
        move |s, cx| {
            let rows = GridRows::from(vec![
                RowData { id: "r0".into(), name: "Zero".into(), amount: 1.0, tier: "free".into() },
                RowData { id: "r1".into(), name: "One".into(), amount: 2.0, tier: s.picked.borrow().clone() },
            ]);
            let cols = vec![
                GridColumn::text("name", "Name", |r: &RowData| r.name.clone()).width(120.0),
                GridColumn::new("tier", "Tier").width(180.0).render(move |r: &RowData, i, cell_cx| {
                    build_cell_tier_picker(cell_cx, format!("cell-sel-{i}"), &r.tier, move |st: &mut State, v| {
                        if i == 1 {
                            *st.picked.borrow_mut() = v.to_owned();
                        }
                    })
                }),
            ];
            VirtualDataGrid::new("gpop", cols, rows, |r| r.id.clone()).row_height(36.0).build(cx)
        },
        (460.0, 320.0),
        ThemeConfig::default(),
        AntLocale::en_us(),
    );
    h.pump_frames(2, 0.016);
    h.click_key("cell-sel-1/trigger");
    h.pump_frames(3, 0.016);

    let opt_pos = h
        .runtime()
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some("Pro"))
        .map(|e| (e.rect[0] + e.rect[2] * 0.5, e.rect[1] + e.rect[3] * 0.5))
        .expect("Popup option `Pro` should mount via grid overlay portal");
    h.click_at(opt_pos.0, opt_pos.1);
    h.pump_frames(3, 0.016);
    assert_eq!(p_cb.borrow().as_str(), "pro");
    h.assert_no_duplicate_keys();
}
