#![forbid(unsafe_code)]

//! Gate 2 (Part 2/3) — Headless Interaction Suite for All 18 Data Entry Components.

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{App, AppSpec, Color, Cx, El, Env, Key, KeyEvent, TextEdit, col, row};
use serde_json::Value;

fn find_a11y<'a>(node: &'a Value, pred: &impl Fn(&Value) -> bool) -> Option<&'a Value> {
    if pred(node) {
        return Some(node);
    }
    node.get("children")?.as_array()?.iter().find_map(|c| find_a11y(c, pred))
}

struct EntryState {
    inp: TextEdit, search: TextEdit, searches: usize, pwd: TextEdit, pwd_vis: bool,
    area: TextEdit, otp: TextEdit, num: f64, chk: bool, chk_grp: Vec<String>,
    radio_btn: String, sw: bool, sw_loading_hits: usize, rate: f32, slider: f32,
    sel_single_open: bool, sel_single: Option<String>, sel_search: TextEdit,
    sel_multi_open: bool, sel_multi: Vec<String>, ac_edit: TextEdit, ac_open: bool,
    ac_picked: Option<String>, cas_open: bool, cas_path: Vec<String>, ts_open: bool,
    ts_exp: Vec<String>, ts_val: Option<String>, dp_open: bool, dp_val: Option<CalendarDate>,
    dp_view: CalendarDate, rp_open: bool, rp_start: Option<CalendarDate>,
    rp_end: Option<CalendarDate>, tp_open: bool, tp_val: Option<TimeValue>,
    cp_open: bool, cp_color: Color, mentions: TextEdit, mentioned: Option<String>,
    transfer: TransferState, files: Vec<UploadFile>, uploads_triggered: usize,
    form_err: Option<String>, store: WidgetStore,
}

fn init_entry() -> EntryState {
    EntryState {
        inp: TextEdit::new("hello"),
        search: TextEdit::default(),
        searches: 0,
        pwd: TextEdit::new("secret"),
        pwd_vis: false,
        area: TextEdit::default(),
        otp: TextEdit::default(),
        num: 0.0,
        chk: false,
        chk_grp: vec!["rust".into()],
        radio_btn: "mid".into(),
        sw: false,
        sw_loading_hits: 0,
        rate: 2.0,
        slider: 20.0,
        sel_single_open: false,
        sel_single: Some("ap".into()),
        sel_search: TextEdit::default(),
        sel_multi_open: false,
        sel_multi: vec!["r".into(), "w".into()],
        ac_edit: TextEdit::default(),
        ac_open: false,
        ac_picked: None,
        cas_open: false,
        cas_path: Vec::new(),
        ts_open: false,
        ts_exp: Vec::new(),
        ts_val: None,
        dp_open: false,
        dp_val: None,
        dp_view: CalendarDate::new(2026, 5, 1),
        rp_open: false,
        rp_start: None,
        rp_end: None,
        tp_open: false,
        tp_val: None,
        cp_open: false,
        cp_color: hex(0x1677FF),
        mentions: TextEdit::default(),
        mentioned: None,
        transfer: TransferState::default(),
        files: vec![UploadFile { uid: "f1".into(), name: "spec.pdf".into(), status: UploadStatus::Done }],
        uploads_triggered: 0, form_err: Some("Email is required".into()),
        store: WidgetStore::new(),
    }
}

fn view_entry(s: &EntryState, _cx: &mut Cx<EntryState>) -> El {
    let theme = AntTheme::light();
    let ui_cx = UiCtx::new(
        theme,
        AntLocale::en_us(),
        s.store.clone(),
        Rc::new(antd_rune::HeadlessHost::new()),
    );

    let inputs = col()
        .w_full()
        .gap(6.0)
        .child(
            Input::new("e-inp", &s.inp)
                .placeholder("Username")
                .allow_clear(true)
                .show_count(true)
                .addon_before("https://")
                .addon_after(".dev")
                .on_edit(|st: &mut EntryState| &mut st.inp)
                .on_clear(|st: &mut EntryState, _| st.inp = TextEdit::default())
                .build(&ui_cx),
        )
        .child(
            SearchInput::new("e-search", &s.search)
                .enter_button("Search")
                .on_edit(|st: &mut EntryState| &mut st.search)
                .on_search(|st: &mut EntryState, _| st.searches += 1)
                .build(&ui_cx),
        )
        .child(
            PasswordInput::new("e-pwd", &s.pwd, s.pwd_vis)
                .placeholder("Password")
                .on_edit(|st: &mut EntryState| &mut st.pwd)
                .on_toggle_visible(|st: &mut EntryState| st.pwd_vis = !st.pwd_vis)
                .build(&ui_cx),
        )
        .child(
            TextArea::new("e-area", &s.area)
                .placeholder("Notes")
                .auto_size(2, 4)
                .show_count(true)
                .on_edit(|st: &mut EntryState| &mut st.area)
                .build(&ui_cx),
        )
        .child(OtpInput::new("e-otp", &s.otp).length(6).on_edit(|st: &mut EntryState| &mut st.otp).build(&ui_cx))
        .child(
            InputNumber::new("e-num", s.num)
                .min(-20.0)
                .max(50.0)
                .step(5.0)
                .on_change(|st: &mut EntryState, v, _| st.num = v)
                .build(&ui_cx),
        );

    let choices = col()
        .w_full()
        .gap(6.0)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Checkbox::new("e-chk", s.chk).label("Accept").on_change(|st: &mut EntryState| st.chk = !st.chk).build(&ui_cx))
                .child(
                    CheckboxGroup::new(
                        "e-chk-grp",
                        vec![ChoiceOption::new("rust", "Rust"), ChoiceOption::new("gpu", "GPU")],
                        s.chk_grp.clone(),
                    )
                    .on_toggle(|st: &mut EntryState, v, _| {
                        if let Some(p) = st.chk_grp.iter().position(|x| x == v) { st.chk_grp.remove(p); } else { st.chk_grp.push(v.to_owned()); }
                    })
                    .build(&ui_cx),
                )
                .child(
                    RadioGroup::new(
                        "e-rg-btn",
                        vec![ChoiceOption::new("sm", "Small"), ChoiceOption::new("mid", "Middle"), ChoiceOption::new("lg", "Large")],
                        s.radio_btn.clone(),
                    )
                    .option_type(RadioOptionType::Button)
                    .button_style(RadioButtonStyle::Solid)
                    .on_change(|st: &mut EntryState, v, _| st.radio_btn = v.to_owned())
                    .build(&ui_cx),
                ),
        )
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Switch::new("e-sw", s.sw).checked_children("ON").unchecked_children("OFF").on_change(|st: &mut EntryState| st.sw = !st.sw).build(&ui_cx))
                .child(Switch::new("e-sw-load", true).loading(true).on_change(|st: &mut EntryState| st.sw_loading_hits += 1).build(&ui_cx))
                .child(Rate::new("e-rate", s.rate).allow_half(true).on_change(|st: &mut EntryState, v, _| st.rate = v).build(&ui_cx))
                .child(
                    Slider::new("e-slider", s.slider)
                        .width(200.0)
                        .step(10.0)
                        .marks(vec![(0.0, "0%"), (50.0, "50%"), (100.0, "100%")])
                        .on_change(|st: &mut EntryState, v, _| st.slider = v)
                        .build(&ui_cx),
                ),
        );

    let dropdown_pickers = col()
        .w_full()
        .gap(6.0)
        .child(
            Select::new(
                "e-sel-1",
                vec![
                    SelectOption::new("us", "US East"),
                    SelectOption::new("eu", "EU Central"),
                    SelectOption::new("ap", "Asia Pacific"),
                ],
            )
            .value(s.sel_single.as_deref())
            .open(s.sel_single_open)
            .allow_clear(true)
            .show_search(&s.sel_search, |st: &mut EntryState| &mut st.sel_search)
            .on_toggle(|st: &mut EntryState| st.sel_single_open = !st.sel_single_open)
            .on_close(|st: &mut EntryState, _| st.sel_single_open = false)
            .on_clear(|st: &mut EntryState, _| st.sel_single = None)
            .on_choose(|st: &mut EntryState, v, _| st.sel_single = Some(v.to_owned()))
            .build(&ui_cx),
        )
        .child(
            Select::new(
                "e-sel-m",
                vec![SelectOption::new("r", "Read"), SelectOption::new("w", "Write"), SelectOption::new("a", "Admin")],
            )
            .mode(SelectMode::Multiple)
            .values(s.sel_multi.clone())
            .open(s.sel_multi_open)
            .on_toggle(|st: &mut EntryState| st.sel_multi_open = !st.sel_multi_open)
            .on_close(|st: &mut EntryState, _| st.sel_multi_open = false)
            .on_choose(|st: &mut EntryState, v, _| {
                if let Some(p) = st.sel_multi.iter().position(|x| x == v) { st.sel_multi.remove(p); } else { st.sel_multi.push(v.to_owned()); }
            })
            .build(&ui_cx),
        )
        .child(
            AutoComplete::new("e-ac", &s.ac_edit, vec!["ant@design.io".into(), "rune@gpu.dev".into()])
                .open(s.ac_open)
                .on_edit(|st: &mut EntryState| &mut st.ac_edit)
                .on_change(|st: &mut EntryState, _| st.ac_open = true)
                .on_close(|st: &mut EntryState, _| st.ac_open = false)
                .on_select(|st: &mut EntryState, v, _| {
                    st.ac_picked = Some(v.to_owned());
                    st.ac_edit = TextEdit::new(v);
                })
                .build(&ui_cx),
        )
        .child(
            Cascader::new(
                "e-cas",
                vec![CascaderNode::new("zj", "Zhejiang").children(vec![
                    CascaderNode::new("hz", "Hangzhou"),
                    CascaderNode::new("nb", "Ningbo"),
                ])],
                s.cas_path.clone(),
            )
            .open(s.cas_open)
            .on_toggle(|st: &mut EntryState| st.cas_open = !st.cas_open)
            .on_close(|st: &mut EntryState, _| st.cas_open = false)
            .on_change(|st: &mut EntryState, p, _| st.cas_path = p)
            .build(&ui_cx),
        )
        .child(
            TreeSelect::new(
                "e-ts",
                vec![TreeNode::new("eng", "Engineering").children(vec![TreeNode::new("fe", "Frontend")])],
            )
            .value(s.ts_val.as_deref())
            .expanded(s.ts_exp.clone())
            .open(s.ts_open)
            .on_toggle(|st: &mut EntryState| st.ts_open = !st.ts_open)
            .on_close(|st: &mut EntryState, _| st.ts_open = false)
            .on_expand(|st: &mut EntryState, k, _| st.ts_exp.push(k.to_owned()))
            .on_select(|st: &mut EntryState, k, _| st.ts_val = Some(k.to_owned()))
            .build(&ui_cx),
        );

    let temporal_and_rich = col()
        .w_full()
        .gap(6.0)
        .child(
            row()
                .gap(8.0)
                .child(
                    DatePicker::new("e-dp", s.dp_val, s.dp_view)
                        .open(s.dp_open)
                        .on_toggle(|st: &mut EntryState| st.dp_open = !st.dp_open)
                        .on_close(|st: &mut EntryState, _| st.dp_open = false)
                        .on_change(|st: &mut EntryState, d, _| st.dp_val = d)
                        .on_view_change(|st: &mut EntryState, v, _| st.dp_view = v)
                        .build(&ui_cx),
                )
                .child(
                    RangePicker::new("e-rp", s.rp_start, s.rp_end, CalendarDate::new(2026, 12, 1))
                        .open(s.rp_open)
                        .on_toggle(|st: &mut EntryState| st.rp_open = !st.rp_open)
                        .on_close(|st: &mut EntryState, _| st.rp_open = false)
                        .on_pick(|st: &mut EntryState, d, _| {
                            if st.rp_start.is_none() || st.rp_end.is_some() {
                                (st.rp_start, st.rp_end) = (Some(d), None);
                            } else {
                                st.rp_end = Some(d);
                            }
                        })
                        .build(&ui_cx),
                )
                .child(
                    TimePicker::new("e-tp", s.tp_val)
                        .open(s.tp_open)
                        .on_toggle(|st: &mut EntryState| st.tp_open = !st.tp_open)
                        .on_close(|st: &mut EntryState, _| st.tp_open = false)
                        .on_change(|st: &mut EntryState, t, _| st.tp_val = Some(t))
                        .build(&ui_cx),
                )
                .child(
                    ColorPicker::new("e-cp", s.cp_color)
                        .open(s.cp_open)
                        .show_text(true)
                        .on_toggle(|st: &mut EntryState| st.cp_open = !st.cp_open)
                        .on_close(|st: &mut EntryState, _| st.cp_open = false)
                        .on_change(|st: &mut EntryState, c, _| st.cp_color = c)
                        .build(&ui_cx),
                ),
        )
        .child(
            Mentions::new("e-men", &s.mentions, vec!["alice".into(), "bob".into()])
                .on_edit(|st: &mut EntryState| &mut st.mentions)
                .on_pick(|st: &mut EntryState, u, _| {
                    st.mentioned = Some(u.to_owned());
                    st.mentions = TextEdit::new(format!("@{u} "));
                })
                .build(&ui_cx),
        )
        .child(
            Transfer::new(
                "e-tr",
                vec![
                    TransferItem::new("i1", "Auth"),
                    TransferItem::new("i2", "Billing"),
                    TransferItem::new("i3", "Metrics"),
                ],
            )
            .on_toggle_item(|st: &mut EntryState, r, k, _| if r { st.transfer.toggle_right(k) } else { st.transfer.toggle_left(k) })
            .on_move(|st: &mut EntryState, to_r, _| if to_r { st.transfer.move_to_right() } else { st.transfer.move_to_left() })
            .build(&s.transfer, &ui_cx),
        )
        .child(
            Upload::new("e-up", s.files.clone())
                .on_trigger(|st: &mut EntryState, _| st.uploads_triggered += 1)
                .on_remove(|st: &mut EntryState, uid, _| st.files.retain(|f| f.uid != uid))
                .build(&ui_cx),
        )
        .child(
            Form::new()
                .key("e-form")
                .layout(FormLayout::Horizontal)
                .item(
                    FormItem::new("e-fi-email", rune::text("input"))
                        .label("Email")
                        .required(true)
                        .error(s.form_err.as_deref())
                        .build(&ui_cx),
                )
                .build(&ui_cx),
        );

    let page = col()
        .w(960.0)
        .padding(12.0)
        .gap(8.0)
        .child(inputs)
        .child(choices)
        .child(dropdown_pickers)
        .child(temporal_and_rich);

    AntApp::new(page).build(&ui_cx)
}

#[test]
fn gate2_all_18_data_entry_components_headless_interactions() {
    let app = App::new(AppSpec::new("gate2-entry", (1280.0, 1800.0), init_entry, view_entry));
    let mut rt = app.headless_runtime((1280.0, 1800.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty(), "dups: {:?}", rt.duplicate_keys());

    // 1. Input clear & typing, SearchInput button, PasswordInput eye, TextArea, OtpInput, InputNumber
    rt.click("e-inp/clear");
    rt.frame(0.016);
    assert!(rt.state.inp.text.is_empty());
    rt.click("e-inp");
    rt.frame(0.016);
    for ch in "antd".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    assert_eq!(rt.state.inp.text, "antd");

    rt.click("e-search/btn");
    rt.click("e-pwd/eye");
    rt.frame(0.016);
    assert_eq!(rt.state.searches, 1);
    assert!(rt.state.pwd_vis);

    rt.click("e-area");
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Text("line1".into())));
    rt.key(KeyEvent::from(Key::Enter));
    rt.key(KeyEvent::from(Key::Text("line2".into())));
    rt.frame(0.016);
    assert_eq!(rt.state.area.text, "line1\nline2");

    rt.click("e-otp/cell-0");
    rt.frame(0.016);
    for ch in "123456".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    assert_eq!(rt.state.otp.text, "123456");

    rt.click("e-num");
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Text("9".into())));
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Text("9".into())));
    rt.frame(0.016);
    assert_eq!(rt.state.num, 50.0, "InputNumber must clamp typed 99 to max=50");
    rt.key(KeyEvent::from(Key::Backspace));
    rt.frame(0.016);
    assert_eq!(rt.state.num, 5.0);
    rt.key(KeyEvent::from(Key::Text("-".into())));
    rt.frame(0.016);
    assert_eq!(rt.state.num, -5.0);
    rt.key(KeyEvent::from(Key::Up));
    rt.frame(0.016);
    assert_eq!(rt.state.num, 0.0);
    rt.click("e-num/down");
    rt.frame(0.016);
    assert_eq!(rt.state.num, -5.0);

    // 2. Checkbox, CheckboxGroup, RadioGroup(Button), Switch(loading blocked), Rate(allow_half), Slider
    rt.click("e-chk");
    rt.click("e-chk-grp/gpu");
    rt.click("e-rg-btn/lg");
    rt.click("e-sw");
    rt.click("e-sw-load");
    rt.frame(0.016);
    assert!(rt.state.chk);
    assert_eq!(rt.state.chk_grp, vec!["rust".to_owned(), "gpu".to_owned()]);
    assert_eq!(rt.state.radio_btn, "lg");
    assert!(rt.state.sw);
    assert_eq!(rt.state.sw_loading_hits, 0, "loading Switch must block press");

    rt.click("e-rate/star-3-half");
    rt.frame(0.016);
    assert!((rt.state.rate - 2.5).abs() < 0.01);
    rt.click("e-rate/star-5-full");
    rt.frame(0.016);
    assert!((rt.state.rate - 5.0).abs() < 0.01);

    let sl = rt.presented("e-slider").unwrap().0;
    rt.pointer_down(sl[0] + sl[2] * 0.5, sl[1] + sl[3] * 0.5);
    rt.frame(0.016);
    rt.pointer_up(sl[0] + sl[2] * 0.5, sl[1] + sl[3] * 0.5);
    rt.frame(0.016);
    assert!((rt.state.slider - 50.0).abs() <= 10.0);
    let before_key = rt.state.slider;
    rt.key(KeyEvent::from(Key::Right));
    rt.frame(0.016);
    assert!((rt.state.slider - (before_key + 10.0)).abs() < 0.01);

    // 3. Select (allow_clear, show_search filter, Multiple tag chip remove ×), AutoComplete, Cascader, TreeSelect
    rt.click("e-sel-1/clear");
    rt.frame(0.016);
    assert!(rt.state.sel_single.is_none());
    rt.click("e-sel-1/trigger");
    rt.frame(0.016);
    rt.click("e-sel-1/search");
    rt.frame(0.016);
    for ch in "EU".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    rt.click("e-sel-1/opt-0");
    rt.frame(0.016);
    assert_eq!(rt.state.sel_single.as_deref(), Some("eu"));
    assert!(!rt.state.sel_single_open);

    rt.click("e-sel-m/tag-x-0");
    rt.frame(0.016);
    assert_eq!(rt.state.sel_multi, vec!["w".to_owned()]);

    rt.click("e-ac");
    rt.frame(0.016);
    for ch in "rune".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    assert!(rt.state.ac_open);
    rt.click("e-ac/opt-0");
    rt.frame(0.016);
    assert_eq!(rt.state.ac_picked.as_deref(), Some("rune@gpu.dev"));

    rt.click("e-cas/trigger");
    rt.frame(0.016);
    rt.click("e-cas/col-0-item-0");
    rt.frame(0.016);
    assert!(rt.state.cas_open);
    rt.click("e-cas/col-1-item-1");
    rt.frame(0.016);
    assert_eq!(rt.state.cas_path, vec!["zj".to_owned(), "nb".to_owned()]);
    assert!(!rt.state.cas_open);

    rt.click("e-ts/trigger");
    rt.frame(0.016);
    rt.click("e-ts/tree/exp-eng");
    rt.frame(0.016);
    assert!(rt.state.ts_exp.contains(&"eng".to_owned()));
    rt.click("e-ts/tree/title-fe");
    rt.frame(0.016);
    assert_eq!(rt.state.ts_val.as_deref(), Some("fe"));
    assert!(!rt.state.ts_open);

    // 4. DatePicker, RangePicker, TimePicker, ColorPicker, Mentions, Transfer, Upload, FormItem alert
    rt.click("e-dp/trigger");
    rt.frame(0.016);
    rt.click("e-dp/nm");
    rt.frame(0.016);
    assert_eq!(rt.state.dp_view.month, 6);
    rt.click("e-dp/d-10");
    rt.frame(0.016);
    assert_eq!(rt.state.dp_val, Some(CalendarDate::new(2026, 6, 10)));
    rt.click("e-dp/trigger");
    rt.frame(0.016);
    rt.click("e-dp/today");
    rt.frame(0.016);
    assert_eq!(rt.state.dp_val, Some(CalendarDate::new(2026, 12, 12)));

    rt.click("e-rp/trigger");
    rt.frame(0.016);
    rt.click("e-rp-l/d-4");
    rt.frame(0.016);
    rt.click("e-rp-r/d-8");
    rt.frame(0.016);
    assert_eq!(rt.state.rp_start, Some(CalendarDate::new(2026, 12, 4)));
    assert_eq!(rt.state.rp_end, Some(CalendarDate::new(2027, 1, 8)));
    assert!(!rt.state.rp_open);

    rt.click("e-tp/trigger");
    rt.frame(0.016);
    rt.click("e-tp/hr-9");
    rt.frame(0.016);
    rt.click("e-tp/min-15");
    rt.frame(0.016);
    rt.click("e-tp/ok");
    rt.frame(0.016);
    assert_eq!(rt.state.tp_val, Some(TimeValue::new(9, 15, 0)));
    assert!(!rt.state.tp_open);

    rt.click("e-cp/trigger");
    rt.frame(0.016);
    rt.click("e-cp/sw-purple");
    rt.frame(0.016);
    assert_eq!(rt.state.cp_color, PresetColor::Purple.seed());
    assert!(rt.state.cp_open, "picking a preset swatch keeps ColorPicker open");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.cp_open);

    rt.click("e-men");
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Text("@".into())));
    rt.key(KeyEvent::from(Key::Text("a".into())));
    rt.frame(0.016);
    rt.click("e-men/m-0");
    rt.frame(0.016);
    assert_eq!(rt.state.mentioned.as_deref(), Some("alice"));

    rt.click("e-tr/left-all");
    rt.frame(0.016);
    assert_eq!(rt.state.transfer.left_checked.len(), 3);
    rt.click("e-tr/to-right");
    rt.frame(0.016);
    assert_eq!(rt.state.transfer.target_keys.len(), 3);
    rt.click("e-tr/right-all");
    rt.frame(0.016);
    rt.click("e-tr/to-left");
    rt.frame(0.016);
    assert!(rt.state.transfer.target_keys.is_empty());

    rt.click("e-up/btn");
    rt.click("e-up/del-f1");
    rt.frame(0.016);
    assert_eq!(rt.state.uploads_triggered, 1);
    assert!(rt.state.files.is_empty());

    let a11y = rt.accessibility_json();
    assert!(
        find_a11y(&a11y, &|n| {
            n.get("role").and_then(Value::as_str) == Some("alert")
                && n.get("name").and_then(Value::as_str) == Some("Email is required")
        })
        .is_some(),
        "FormItem must expose assertive alert role in AccessKit JSON"
    );
    assert!(rt.duplicate_keys().is_empty());
}
