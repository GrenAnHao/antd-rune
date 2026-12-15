//! Official Ant Design v6.7.3 parity headless `Runtime` tests for Data Entry Part 2:
//! Radio, Rate, Select, Slider (dual-thumb range / draggable track / vertical / reverse / marks_only),
//! Switch, TimePicker (12h / steps / 224px column), Transfer (search / one-way), TreeSelect
//! (checkable / search / max_count), and Upload (picture-card / max_count / preview).

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, el, row};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element with key `{key}`"))
        .rect
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key))
}

fn cx_of(r: [f32; 4]) -> f32 { r[0] + r[2] * 0.5 }
fn cy_of(r: [f32; 4]) -> f32 { r[1] + r[3] * 0.5 }

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn slider_dual_thumb_range_drag_vertical_reverse_marks_only_and_escape_cancel() {
    struct State {
        store: WidgetStore,
        rng: (f32, f32),
        drag_rng: (f32, f32),
        vert_rng: (f32, f32),
        rev_val: f32,
        marks_val: f32,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let out = col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(20.0)
            .child(
                el().w(414.0).child(
                    Slider::new_range("pb-rng", s.rng.0, s.rng.1)
                        .range(0.0, 100.0)
                        .step(1.0)
                        .on_range_change(|st: &mut State, lo, hi, _| st.rng = (lo, hi))
                        .build(&ui_cx),
                ),
            )
            .child(
                el().w(414.0).child(
                    Slider::new_range("pb-dt", s.drag_rng.0, s.drag_rng.1)
                        .range(0.0, 100.0)
                        .step(1.0)
                        .draggable_track(true)
                        .on_range_change(|st: &mut State, lo, hi, _| st.drag_rng = (lo, hi))
                        .build(&ui_cx),
                ),
            )
            .child(
                Slider::new("pb-rev", s.rev_val)
                    .width(314.0)
                    .reverse(true)
                    .on_change(|st: &mut State, v, _| st.rev_val = v)
                    .build(&ui_cx),
            )
            .child(
                Slider::new("pb-mo", s.marks_val)
                    .width(314.0)
                    .marks(vec![(0.0, "0"), (26.0, "26"), (37.0, "37"), (100.0, "100")])
                    .marks_only(true)
                    .on_change(|st: &mut State, v, _| st.marks_val = v)
                    .build(&ui_cx),
            )
            .child(
                Slider::new_range("pb-vert", s.vert_rng.0, s.vert_rng.1)
                    .vertical(true)
                    .height(214.0)
                    .step(1.0)
                    .on_range_change(|st: &mut State, lo, hi, _| st.vert_rng = (lo, hi))
                    .build(&ui_cx),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(
        State {
            store: WidgetStore::new(),
            rng: (20.0, 60.0),
            drag_rng: (20.0, 50.0),
            vert_rng: (20.0, 60.0),
            rev_val: 30.0,
            marks_val: 0.0,
        },
        view,
        (720.0, 680.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    // 1. Dual-thumb horizontal drag (414px bar => 400px usable rail => 4px per 1.0 unit)
    let h1_before = rect_of(&rt, "pb-rng/handle-1");
    let mid_y = cy_of(h1_before);
    let start_x = cx_of(h1_before);
    rt.pointer_down(start_x, mid_y);
    rt.frame(0.016);
    rt.pointer_move(start_x + 80.0, mid_y); // +20 units => 80.0
    rt.frame(0.016);
    rt.pointer_up(start_x + 80.0, mid_y);
    rt.frame(0.016);
    assert!((rt.state.rng.0 - 20.0).abs() <= 0.5 && (rt.state.rng.1 - 80.0).abs() <= 1.0, "got {:?}", rt.state.rng);

    // Drag low thumb across high thumb -> stays sorted!
    let h0 = rect_of(&rt, "pb-rng/handle-0");
    rt.pointer_down(cx_of(h0), mid_y);
    rt.frame(0.016);
    rt.pointer_move(cx_of(h0) + 280.0, mid_y); // +70 units -> 90 > 80 -> sorted (80, 90)
    rt.frame(0.016);
    rt.pointer_up(cx_of(h0) + 280.0, mid_y);
    rt.frame(0.016);
    assert!(rt.state.rng.0 <= rt.state.rng.1 && rt.state.rng.1 >= 88.0, "crossing failed: {:?}", rt.state.rng);

    // Escape mid-drag reverts BOTH thumbs cleanly
    let saved = rt.state.rng;
    let h1_cur = rect_of(&rt, "pb-rng/handle-1");
    rt.pointer_down(cx_of(h1_cur), mid_y);
    rt.frame(0.016);
    rt.pointer_move(cx_of(h1_cur) - 200.0, mid_y);
    rt.frame(0.016);
    assert_ne!(rt.state.rng, saved);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert_eq!(rt.state.rng, saved, "Escape must restore exact range tuple");

    // 2. Draggable track shifts both thumbs together keeping span = 30
    let dt_h0 = rect_of(&rt, "pb-dt/handle-0");
    let dt_h1 = rect_of(&rt, "pb-dt/handle-1");
    let track_mid_x = (cx_of(dt_h0) + cx_of(dt_h1)) * 0.5;
    let track_mid_y = cy_of(dt_h0);
    rt.pointer_down(track_mid_x, track_mid_y);
    rt.frame(0.016);
    rt.pointer_move(track_mid_x + 80.0, track_mid_y); // +20 units => (40, 70)
    rt.frame(0.016);
    rt.pointer_up(track_mid_x + 80.0, track_mid_y);
    rt.frame(0.016);
    assert!(
        (rt.state.drag_rng.0 - 40.0).abs() <= 1.5 && (rt.state.drag_rng.1 - 70.0).abs() <= 1.5,
        "draggable track expected (40, 70), got {:?}",
        rt.state.drag_rng
    );

    // 3. Reversed slider: clicking near left edge sets high value (~90+)
    let rev_bar = rect_of(&rt, "pb-rev");
    rt.pointer_down(rev_bar[0] + 15.0, cy_of(rev_bar));
    rt.pointer_up(rev_bar[0] + 15.0, cy_of(rev_bar));
    rt.frame(0.016);
    assert!(rt.state.rev_val >= 90.0, "reversed slider left-click expected >= 90, got {}", rt.state.rev_val);

    // 4. marks_only (step = null) snaps strictly to mark value (37.0)
    let mo_bar = rect_of(&rt, "pb-mo");
    let click_40pct = mo_bar[0] + 7.0 + (mo_bar[2] - 14.0) * 0.40;
    rt.pointer_down(click_40pct, cy_of(mo_bar));
    rt.pointer_up(click_40pct, cy_of(mo_bar));
    rt.frame(0.016);
    assert!((rt.state.marks_val - 37.0).abs() < 0.01, "marks_only expected 37.0, got {}", rt.state.marks_val);

    // 5. Vertical dual-thumb slider: dragging handle-1 UP (smaller y) increases high value
    let v_bar = rect_of(&rt, "pb-vert");
    assert!((v_bar[3] - 214.0).abs() <= 1.0, "vertical slider height mismatch: {v_bar:?}");
    let vh1 = rect_of(&rt, "pb-vert/handle-1");
    rt.pointer_down(cx_of(vh1), cy_of(vh1));
    rt.frame(0.016);
    rt.pointer_move(cx_of(vh1), cy_of(vh1) - 50.0); // 200px usable => +25 units => 85.0
    rt.frame(0.016);
    rt.pointer_up(cx_of(vh1), cy_of(vh1) - 50.0);
    rt.frame(0.016);
    assert!(rt.state.vert_rng.1 >= 82.0, "vertical slider expected high >= 82, got {:?}", rt.state.vert_rng);
}

#[test]
fn radio_block_disabled_switch_icons_and_rate_clear_custom_chars() {
    struct State {
        store: WidgetStore,
        rad: String,
        dis_rad: String,
        dis_chk: Vec<String>,
        sw: bool,
        rate_clr: f32,
        rate_noclr: f32,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let opts = || {
            vec![
                ChoiceOption::new("a", "Apple"),
                ChoiceOption::new("b", "Pear"),
                ChoiceOption::new("c", "Orange"),
            ]
        };
        let out = col()
            .w(420.0)
            .padding(20.0)
            .gap(14.0)
            .child(
                RadioGroup::new("pb-rad-blk", opts(), s.rad.clone())
                    .option_type(RadioOptionType::Button)
                    .button_style(RadioButtonStyle::Solid)
                    .block(true)
                    .on_change(|st: &mut State, v, _| st.rad = v.to_owned())
                    .build(&ui_cx),
            )
            .child(
                RadioGroup::new("pb-rad-dis", opts(), s.dis_rad.clone())
                    .disabled(true)
                    .on_change(|st: &mut State, v, _| st.dis_rad = v.to_owned())
                    .build(&ui_cx),
            )
            .child(
                CheckboxGroup::new("pb-chk-dis", opts(), s.dis_chk.clone())
                    .disabled(true)
                    .on_toggle(|st: &mut State, v, _| st.dis_chk.push(v.to_owned()))
                    .build(&ui_cx),
            )
            .child(
                Switch::new("pb-sw-ic", s.sw)
                    .checked_icon(&icons::SMILE)
                    .checked_children("Happy")
                    .unchecked_icon(&icons::DISLIKE)
                    .unchecked_children("Sad")
                    .on_change(|st: &mut State| st.sw = !st.sw)
                    .build(&ui_cx),
            )
            .child(
                row()
                    .gap(16.0)
                    .child(
                        Rate::new("pb-rate-clr", s.rate_clr)
                            .allow_half(true)
                            .allow_clear(true)
                            .tooltips(["terrible", "bad", "normal", "good", "wonderful"])
                            .character("好")
                            .on_change(|st: &mut State, v, _| st.rate_clr = v)
                            .build(&ui_cx),
                    )
                    .child(
                        Rate::new("pb-rate-noclr", s.rate_noclr)
                            .allow_clear(false)
                            .character_icon(&icons::HEART_FILLED)
                            .on_change(|st: &mut State, v, _| st.rate_noclr = v)
                            .build(&ui_cx),
                    ),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(
        State {
            store: WidgetStore::new(),
            rad: "a".into(),
            dis_rad: "a".into(),
            dis_chk: vec!["a".into()],
            sw: true,
            rate_clr: 0.0,
            rate_noclr: 3.0,
        },
        view,
        (560.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // RadioGroup block equal-width buttons
    let ra = rect_of(&rt, "pb-rad-blk/a");
    let rb = rect_of(&rt, "pb-rad-blk/b");
    let rc = rect_of(&rt, "pb-rad-blk/c");
    assert!((ra[2] - rb[2]).abs() <= 1.5 && (rb[2] - rc[2]).abs() <= 1.5, "block buttons unequal: {ra:?} {rb:?} {rc:?}");
    click_key(&mut rt, "pb-rad-blk/b");
    assert_eq!(rt.state.rad, "b");
    assert!(!rt.has_focus(), "Radio button click must not leave sticky focus");

    // Disabled RadioGroup & CheckboxGroup ignore clicks
    click_key(&mut rt, "pb-rad-dis/b");
    assert_eq!(rt.state.dis_rad, "a");
    click_key(&mut rt, "pb-chk-dis/b");
    assert_eq!(rt.state.dis_chk, vec!["a"]);

    // Switch icon + text auto-expands beyond 44px and toggles without sticky focus
    let sw_r = rect_of(&rt, "pb-sw-ic");
    assert!(sw_r[2] > 60.0, "icon+text Switch should expand width, got {sw_r:?}");
    click_key(&mut rt, "pb-sw-ic");
    assert!(!rt.state.sw);
    assert!(!rt.has_focus(), "Switch click must not leave sticky focus");

    // Rate allow_half + allow_clear + tooltips + custom character
    click_key(&mut rt, "pb-rate-clr/star-4-half");
    assert!((rt.state.rate_clr - 3.5).abs() < 0.01);
    click_key(&mut rt, "pb-rate-clr/star-4-half");
    assert!((rt.state.rate_clr - 0.0).abs() < 0.01, "allow_clear must clear to 0.0");

    // Rate allow_clear(false) keeps 3.0 on repeat click
    click_key(&mut rt, "pb-rate-noclr/star-3");
    assert!((rt.state.rate_noclr - 3.0).abs() < 0.01);
}

#[test]
fn select_tags_max_count_max_tag_count_groups_and_keyboard() {
    struct State {
        store: WidgetStore,
        multi: Vec<String>,
        multi_open: bool,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let opts = vec![
            SelectOption::new("a", "Alpha").group("Core"),
            SelectOption::new("b", "Beta").group("Core"),
            SelectOption::new("c", "Gamma").group("Extra"),
        ];

        let body = col()
            .w(320.0)
            .padding(20.0)
            .gap(14.0)
            .child(
                Select::new("pb-sel-tags", opts.clone())
                    .mode(SelectMode::Tags)
                    .allow_clear(true)
                    .build(&ui_cx),
            )
            .child(
                Select::new("pb-sel-max", opts)
                    .mode(SelectMode::Multiple)
                    .values(s.multi.clone())
                    .open(s.multi_open)
                    .max_count(2)
                    .max_tag_count(1)
                    .allow_clear(true)
                    .on_toggle(|st: &mut State| st.multi_open = !st.multi_open)
                    .on_close(|st: &mut State, _| st.multi_open = false)
                    .on_clear(|st: &mut State, _| st.multi.clear())
                    .on_choose(|st: &mut State, v, _| {
                        if let Some(p) = st.multi.iter().position(|x| x == v) {
                            st.multi.remove(p);
                        } else {
                            st.multi.push(v.to_owned());
                        }
                    })
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { store: WidgetStore::new(), multi: vec!["a".into()], multi_open: false },
        view,
        (600.0, 480.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    // Tags mode: open, focus built-in search, type custom tag + Enter -> creates chip!
    click_key(&mut rt, "pb-sel-tags/trigger");
    rt.frame(0.016);
    assert!(has_key(&rt, "pb-sel-tags/popup"));
    click_key(&mut rt, "pb-sel-tags/search");
    rt.key(KeyEvent::from(Key::Text("RuneTag".into())));
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert!(has_key(&rt, "pb-sel-tags/chip-RuneTag"), "Tags mode must create new chip on Enter");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "pb-sel-tags/popup"), "Escape must close Tags Select");

    // Multiple max_count(2) + max_tag_count(1)
    click_key(&mut rt, "pb-sel-max/trigger");
    rt.frame(0.016);
    click_key(&mut rt, "pb-sel-max/opt-1"); // pick Beta -> len = 2
    assert_eq!(rt.state.multi, vec!["a", "b"]);
    assert!(has_key(&rt, "pb-sel-max/tag-rest"), "max_tag_count(1) must render +1 ... badge");
    // 3rd option is now disabled by max_count(2)
    click_key(&mut rt, "pb-sel-max/opt-2");
    assert_eq!(rt.state.multi.len(), 2, "max_count(2) must block selecting a 3rd item");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.multi_open);
    click_key(&mut rt, "pb-sel-max/clear");
    assert!(rt.state.multi.is_empty(), "allow_clear must empty selection");
}

#[test]
fn time_picker_12h_steps_and_tree_select_checkable_search() {
    struct State {
        store: WidgetStore,
        t: Option<TimeValue>,
        t_open: bool,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let tree = vec![TreeNode::new("p1", "Parent 1").children(vec![
            TreeNode::new("l1", "Leaf Alpha"),
            TreeNode::new("l2", "Leaf Beta"),
        ])];

        let body = col()
            .w(300.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                TimePicker::new("pb-tp12", s.t)
                    .open(s.t_open)
                    .use_12_hours(true)
                    .minute_step(15)
                    .on_toggle(|st: &mut State| st.t_open = !st.t_open)
                    .on_close(|st: &mut State, _| st.t_open = false)
                    .on_change(|st: &mut State, v, _| st.t = Some(v))
                    .on_clear(|st: &mut State, _| st.t = None)
                    .build(&ui_cx),
            )
            .child(
                TreeSelect::new("pb-ts-chk", tree)
                    .tree_checkable(true)
                    .tree_default_expand_all(true)
                    .searchable(true)
                    .allow_clear(true)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { store: WidgetStore::new(), t: Some(TimeValue::new(9, 0, 0)), t_open: false },
        view,
        (640.0, 540.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // TimePicker 12h + minute_step(15) + 56px official column width
    click_key(&mut rt, "pb-tp12/trigger");
    rt.frame(0.4);
    let hr_col = rect_of(&rt, "pb-tp12/hr");
    assert!((hr_col[2] - 56.0).abs() <= 1.0, "TimePicker column width must match official 56px, got {hr_col:?}");
    assert!(!has_key(&rt, "pb-tp12/min-1"), "minute_step(15) must skip minute 1");
    click_key(&mut rt, "pb-tp12/min-30");
    click_key(&mut rt, "pb-tp12/mer-1"); // PM: 9 -> 21
    click_key(&mut rt, "pb-tp12/ok");
    rt.frame(0.4);
    assert!(!rt.state.t_open);
    assert_eq!(rt.state.t, Some(TimeValue::new(21, 30, 0)));

    // TreeSelect checkable cascading + clear + search + Escape
    click_key(&mut rt, "pb-ts-chk/trigger");
    rt.frame(0.4);
    assert!(has_key(&rt, "pb-ts-chk/popup"));
    click_key(&mut rt, "pb-ts-chk/tree/chk-p1");
    assert!(has_key(&rt, "pb-ts-chk/chip-l1") && has_key(&rt, "pb-ts-chk/chip-l2"), "checking parent must cascade to both leaves");
    click_key(&mut rt, "pb-ts-chk/search");
    rt.key(KeyEvent::from(Key::Text("Beta".into())));
    rt.frame(0.016);
    assert!(!has_key(&rt, "pb-ts-chk/tree/node-l1") && has_key(&rt, "pb-ts-chk/tree/node-l2"), "search must filter tree nodes");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "pb-ts-chk/popup"));
    click_key(&mut rt, "pb-ts-chk/clear");
    rt.frame(0.4);
    assert!(!has_key(&rt, "pb-ts-chk/chip-l1"));
}

#[test]
fn transfer_search_oneway_and_upload_picture_card_max_count() {
    struct State {
        store: WidgetStore,
        ow: TransferState,
        files: Vec<UploadFile>,
        previewed: Option<String>,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let items = vec![
            TransferItem::new("k1", "Button"),
            TransferItem::new("k2", "Select"),
            TransferItem::new("k3", "Table"),
        ];
        let out = col()
            .w_full()
            .padding(20.0)
            .gap(16.0)
            .child(
                Transfer::new("pb-tr-ow", items)
                    .show_search(true)
                    .one_way(true)
                    .on_toggle_item(|st: &mut State, r, k, _| if r { st.ow.toggle_right(k) } else { st.ow.toggle_left(k) })
                    .on_move(|st: &mut State, to_r, _| if to_r { st.ow.move_to_right() })
                    .on_remove_target(|st: &mut State, k, _| st.ow.remove_from_right(k))
                    .build(&s.ow, &ui_cx),
            )
            .child(
                Upload::new("pb-up-card", s.files.clone())
                    .picture_card()
                    .max_count(2)
                    .on_trigger(|st: &mut State, _| {
                        let n = st.files.len() + 1;
                        st.files.push(UploadFile { uid: format!("u{n}"), name: format!("img-{n}.png"), status: UploadStatus::Done });
                    })
                    .on_remove(|st: &mut State, uid, _| st.files.retain(|f| f.uid != uid))
                    .on_preview(|st: &mut State, uid, _| st.previewed = Some(uid.to_owned()))
                    .build(&ui_cx),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(
        State {
            store: WidgetStore::new(),
            ow: TransferState { target_keys: vec!["k3".into()], left_checked: Vec::new(), right_checked: Vec::new() },
            files: vec![UploadFile { uid: "u1".into(), name: "img-1.png".into(), status: UploadStatus::Done }],
            previewed: None,
        },
        view,
        (760.0, 620.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // Transfer one_way hides to-left button and supports per-item delete on target panel
    assert!(!has_key(&rt, "pb-tr-ow/to-left"), "one_way must hide to-left button");
    click_key(&mut rt, "pb-tr-ow/right-del-k3");
    assert!(rt.state.ow.target_keys.is_empty(), "one_way delete must return item to source");

    // Transfer live search filters source items
    click_key(&mut rt, "pb-tr-ow/left-search");
    rt.key(KeyEvent::from(Key::Text("Sel".into())));
    rt.frame(0.016);
    assert!(has_key(&rt, "pb-tr-ow/left-row-k2") && !has_key(&rt, "pb-tr-ow/left-row-k1"));
    click_key(&mut rt, "pb-tr-ow/left-search-clear");
    assert!(has_key(&rt, "pb-tr-ow/left-row-k1"));

    // Upload picture_card size = 102x102 + max_count(2) hides trigger + preview & remove work
    let tile = rect_of(&rt, "pb-up-card/file-u1");
    assert!((tile[2] - 102.0).abs() <= 1.0 && (tile[3] - 102.0).abs() <= 1.0, "picture_card must be 102x102, got {tile:?}");
    click_key(&mut rt, "pb-up-card/preview-u1");
    assert_eq!(rt.state.previewed.as_deref(), Some("u1"));
    click_key(&mut rt, "pb-up-card/card-trigger");
    rt.frame(0.4);
    assert_eq!(rt.state.files.len(), 2);
    assert!(!has_key(&rt, "pb-up-card/card-trigger"), "max_count(2) must hide upload tile once full");
    click_key(&mut rt, "pb-up-card/del-u1");
    assert_eq!(rt.state.files.len(), 1);
    assert!(has_key(&rt, "pb-up-card/card-trigger"), "removing file must restore upload tile");
}
