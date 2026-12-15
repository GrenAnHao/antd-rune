#![forbid(unsafe_code)]

//! Integration & parity test suite for Wave C2-1 Pickers & Selectors:
//! `Select`, `AutoComplete`, `Mentions`, `Cascader` (+ `CascaderPanel`), and `TreeSelect`.

use antd_rune::data_entry::auto_complete::AutoCompletePart;
use antd_rune::data_entry::cascader_tree::{
    CascaderCheckedStrategy, CascaderExpandTrigger, CascaderFieldNames, CascaderPanel,
    CascaderPart,
};
use antd_rune::data_entry::color_mentions::{MentionOption, MentionsPart};
use antd_rune::data_entry::select::{
    MaxTagCount, SelectLabeledValue, SelectPart,
};
use antd_rune::data_entry::tree_select::{
    TreeSelectCheckedStrategy, TreeSelectPart, TreeSelectSimpleNode,
};
use antd_rune::prelude::*;
use antd_rune::testing::{MotionCurveSpec, RuneTestHarness};
use rune::{Key, TextEdit, col, el, row, text};

fn has_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
    h.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn all_text<S: 'static>(h: &RuneTestHarness<S>) -> String {
    h.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.text)
        .collect::<Vec<_>>()
        .join(" | ")
}

fn tab_focus_to<S: 'static>(h: &mut RuneTestHarness<S>, key: &str) {
    for _ in 0..32 {
        if h.runtime().presented_focus_key() == Some(key) {
            return;
        }
        h.press_key(Key::Tab);
    }
    panic!(
        "Tab did not reach `{key}` (at {:?})",
        h.runtime().presented_focus_key()
    );
}

fn tokenize_csv_quotes(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in raw.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                let t = cur.trim();
                if !t.is_empty() {
                    out.push(t.to_owned());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    let tail = cur.trim();
    if !tail.is_empty() {
        out.push(tail.to_owned());
    }
    out
}

#[test]
fn select_virtual_scroll_tokenization_filters_hide_selected_and_slots() {
    #[derive(Clone, Default)]
    struct State {
        virt_open: bool,
        virt_val: Option<String>,
        tok_vals: Vec<String>,
        custom_tok_vals: Vec<String>,
        hide_vals: Vec<String>,
        labeled: Option<SelectLabeledValue>,
        popup_btn_clicks: usize,
        search_edit: TextEdit,
        hold_sel_open: bool,
        hold_val: Option<String>,
        resp_width: f32,
    }

    let big_opts: Vec<SelectOption> = (0..10_000)
        .map(|i| SelectOption::new(format!("b-{i}"), format!("Item {i:05}")))
        .collect();
    let field_opts = vec![
        SelectOption::new("cn", "China").field("desc", "Zhongguo").field("emoji", "CN"),
        SelectOption::new("us", "USA").field("desc", "America").field("emoji", "US"),
        SelectOption::new("jp", "Japan").field("desc", "Nihon").field("emoji", "JP"),
    ];
    let resp_opts = vec![
        SelectOption::new("r1", "Tag A"),
        SelectOption::new("r2", "Tag B"),
        SelectOption::new("r3", "Tag C"),
        SelectOption::new("r4", "Tag D"),
    ];

    let mut h = RuneTestHarness::new(
        State {
            resp_width: 600.0,
            hide_vals: vec!["a".into()],
            ..State::default()
        },
        move |st, ui| {
            col()
                .w(680.0)
                .padding(16.0)
                .gap(10.0)
                .child(
                    Select::new("vsel", big_opts.clone())
                        .value(st.virt_val.as_deref())
                        .open(st.virt_open)
                        .virtual_scroll(true)
                        .on_toggle(|s: &mut State| s.virt_open = !s.virt_open)
                        .on_close(|s: &mut State, _| s.virt_open = false)
                        .on_choose(|s: &mut State, v, _| s.virt_val = Some(v.to_owned()))
                        .build(ui),
                )
                .child(
                    Select::new("atok", vec![SelectOption::new("seed", "Seed")])
                        .mode(SelectMode::Tags)
                        .values(st.tok_vals.clone())
                        .token_separators(vec![",".into()])
                        .on_change_values(|s: &mut State, vals, _| s.tok_vals = vals)
                        .build(ui),
                )
                .child(
                    Select::new("ctok", Vec::new())
                        .mode(SelectMode::Tags)
                        .values(st.custom_tok_vals.clone())
                        .tokenizer(tokenize_csv_quotes)
                        .on_change_values(|s: &mut State, vals, _| s.custom_tok_vals = vals)
                        .build(ui),
                )
                .child(
                    Select::new("hsel", vec![SelectOption::new("a", "Apples"), SelectOption::new("b", "Bananas"), SelectOption::new("c", "Cherries")])
                        .mode(SelectMode::Multiple).hide_selected(true).values(st.hide_vals.clone())
                        .on_change_values(|s: &mut State, vals, _| s.hide_vals = vals).build(ui),
                )
                .child(
                    Select::new("mfsel", field_opts.clone())
                        .searchable(true).option_filter_props(vec!["label".into(), "desc".into()]).filter_sort(|a, b| a.label.cmp(&b.label))
                        .option_render(|cx, opt| row().key(format!("opt-slot-{}", opt.value)).gap(6.0).child(text(opt.get_field("emoji").unwrap_or(""))).child(text(opt.get_field("desc").unwrap_or(&opt.label)).color(cx.theme().color_text)))
                        .label_render(|cx, opt, val| match opt {
                            Some(o) => text(format!("Picked: {}", o.label)).color(cx.theme().primary.base),
                            None => text(format!("No match {val}")).color(cx.theme().warning.base),
                        })
                        .value(Some("missing")).placement(Placement::TopLeft).suffix_icon(&icons::SMILE)
                        .popup_render(|cx, menu| col().child(menu).child(el().key("custom-pop-footer").on_press(|s: &mut State| s.popup_btn_clicks += 1).child(text("Footer").font(cx.theme().font_sm()))))
                        .map_part(SelectPart::Trigger, |el_in, _| el_in.key("mfsel/trigger"))
                        .build(ui),
                )
                .child(
                    Select::new("livsel", vec![SelectOption::new("g", "Green (30)"), SelectOption::new("r", "Red (10)")])
                        .labeled_value(st.labeled.clone()).on_choose_labeled(|s: &mut State, lv, _| s.labeled = Some(lv)).build(ui),
                )
                .child(
                    Select::new("holds", vec![SelectOption::new("x", "X-Ray"), SelectOption::new("y", "Yankee")])
                        .value(st.hold_val.as_deref()).open(st.hold_sel_open).allow_clear(true)
                        .show_search(&st.search_edit, |s: &mut State| &mut s.search_edit)
                        .on_toggle(|s: &mut State| s.hold_sel_open = !s.hold_sel_open)
                        .on_close(|s: &mut State, _| s.hold_sel_open = false)
                        .on_choose(|s: &mut State, v, _| s.hold_val = Some(v.to_owned()))
                        .on_clear(|s: &mut State, _| s.hold_val = None).build(ui),
                )
                .child(
                    Select::new("respsel", resp_opts.clone()).mode(SelectMode::Multiple).width(st.resp_width)
                        .values(vec!["r1".into(), "r2".into(), "r3".into(), "r4".into()])
                        .max_tag_count(MaxTagCount::Responsive)
                        .max_tag_placeholder(|_, omitted| text(format!("+{} hid", omitted.len()))).build(ui),
                )
        },
        (960.0, 960.0),
    );

    // 1. Virtual scroll bounds node count & keyboard Down -> End -> Enter selects last item (b-9999)
    tab_focus_to(&mut h, "vsel/trigger");
    h.press_key(Key::Down);
    h.pump_secs(0.30, 1.0 / 60.0);
    assert!(has_key(&h, "vsel/popup"));
    let mounted_rows = h
        .elements()
        .into_iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("vsel/opt-")))
        .count();
    assert!(
        mounted_rows > 0 && mounted_rows < 80,
        "virtual scroll must keep mounted rows bounded (got {mounted_rows} vs 10,000)"
    );
    h.press_key(Key::End);
    h.press_key(Key::Enter);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert_eq!(h.state().virt_val.as_deref(), Some("b-9999"));
    assert!(!has_key(&h, "vsel/popup"));

    // 2. Automatic tokenization with comma separator
    h.click_key("atok/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("atok/search");
    h.type_text("alpha,beta,");
    assert_eq!(h.state().tok_vals, vec!["alpha".to_owned(), "beta".to_owned()]);
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 3. Custom tokenizer with quoted CSV
    h.click_key("ctok/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("ctok/search");
    h.type_text("\"San Francisco, CA\", Austin");
    h.press_key(Key::Enter);
    assert_eq!(
        h.state().custom_tok_vals,
        vec!["San Francisco, CA".to_owned(), "Austin".to_owned()]
    );
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 4. hide_selected hides already-picked option "Apples" from popup
    h.click_key("hsel/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    let hsel_opts_text: String = h
        .elements()
        .into_iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("hsel/opt-")))
        .filter_map(|e| e.label)
        .collect::<Vec<_>>()
        .join(",");
    assert!(!hsel_opts_text.contains("Apples") && hsel_opts_text.contains("Bananas"));
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 5. label_render fallback & multi-field search + filter_sort + option_render + popup_render
    assert!(all_text(&h).contains("No match missing"));
    h.click_key("mfsel/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    assert!(has_key(&h, "custom-pop-footer"));
    assert!(has_key(&h, "opt-slot-cn"));
    h.click_key("mfsel/search");
    h.type_text("Nihon");
    h.step(1.0 / 60.0);
    assert!(has_key(&h, "opt-slot-jp") && !has_key(&h, "opt-slot-us"));
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 6. label_in_value emits SelectLabeledValue
    h.click_key("livsel/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("livsel/opt-0");
    h.pump_secs(0.25, 1.0 / 60.0);
    assert_eq!(
        h.state().labeled,
        Some(SelectLabeledValue::new("g", "Green (30)"))
    );

    // 7. Multi-frame press_hold_release on searchable Select option & clear button
    h.click_key("holds/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("holds/search");
    h.type_text("X-Ray");
    h.step(1.0 / 60.0);
    h.press_hold_release("holds/opt-0", 4, 1.0 / 60.0);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert_eq!(h.state().hold_val.as_deref(), Some("x"));
    h.press_hold_release("holds/clear", 4, 1.0 / 60.0);
    assert!(h.state().hold_val.is_none());

    // 8. Responsive max_tag_count collapses tags when trigger narrows
    assert!(!has_key(&h, "respsel/tag-rest"));
    h.state_mut().resp_width = 160.0;
    h.pump_rendered_frames(2, 1.0 / 60.0);
    assert!(has_key(&h, "respsel/tag-rest") && all_text(&h).contains("hid"));

    h.assert_no_duplicate_keys();
    h.assert_no_sticky_mouse_focus();
}

#[test]
fn auto_complete_and_mentions_parity() {
    #[derive(Clone, Default)]
    struct State {
        ac_edit: TextEdit,
        ac_picked: Option<String>,
        men_async_q: String,
        men_loading: bool,
        men_picked: Option<String>,
    }

    let mut h = RuneTestHarness::new(
        State::default(),
        |st, ui| {
            let empty = TextEdit::default();
            let ro_seed = TextEdit::new("Read only @alice");
            let clr_seed = TextEdit::new("Clear me @bob");
            let async_opts = if st.men_loading {
                Vec::new()
            } else {
                vec![MentionOption::new("rune-dev").label(
                    Slot::render(|cx| {
                        text("Rune Maintainer").font(cx.theme().font_base()).color(cx.theme().primary.base)
                    })
                    .with_search_text("rune-dev"),
                )]
            };

            col()
                .w(500.0)
                .padding(80.0)
                .gap(10.0)
                .child(
                    AutoComplete::new("ac", &st.ac_edit, Vec::new())
                        .allow_clear(true)
                        .placement(Placement::TopLeft)
                        .options_rich(vec![
                            AutoCompleteOption::new("antd@dev.io").label_slot(
                                Slot::render(|cx| text("Ant Design Slot").color(cx.theme().primary.base))
                                    .with_search_text("antd@dev.io"),
                            ),
                        ])
                        .on_edit(|s: &mut State| &mut s.ac_edit)
                        .on_select(|s: &mut State, v, _| s.ac_picked = Some(v.to_owned()))
                        .map_part(AutoCompletePart::Box, |el_in, _| el_in)
                        .build(ui),
                )
                .child(
                    Mentions::new("men-async", &empty, Vec::new())
                        .options(async_opts)
                        .loading(st.men_loading)
                        .on_search(|s: &mut State, q, _, _| s.men_async_q = q.to_owned())
                        .on_pick(|s: &mut State, v, _| s.men_picked = Some(v.to_owned()))
                        .popup_render(|cx, menu| {
                            col().child(menu).child(text("Footer hint").key("men-pop-ftr").font(cx.theme().font_sm()))
                        })
                        .map_part(MentionsPart::Box, |el_in, _| el_in)
                        .build(ui),
                )
                .child(Mentions::new("men-ro", &ro_seed, vec!["alice".into()]).read_only(true).build(ui))
                .child(
                    Mentions::new("men-clr", &clr_seed, vec!["bob".into()])
                        .allow_clear(true)
                        .clear_icon(&icons::CLOSE_SQUARE_FILLED)
                        .auto_size(2, 4)
                        .build(ui),
                )
        },
        (720.0, 640.0),
    );

    // AutoComplete multi-frame hold click & clear
    h.click_key("ac");
    h.type_text("antd");
    h.pump_secs(0.25, 1.0 / 60.0);
    assert!(has_key(&h, "ac/popup") && all_text(&h).contains("Ant Design Slot"));
    h.press_hold_release("ac/opt-0", 4, 1.0 / 60.0);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert_eq!(h.state().ac_picked.as_deref(), Some("antd@dev.io"));
    h.press_hold_release("ac/clear", 4, 1.0 / 60.0);
    assert!(h.state().ac_edit.text.is_empty());

    // Mentions read_only does not open popup or accept edits
    h.click_key("men-ro");
    h.type_text("@");
    h.step(1.0 / 60.0);
    assert!(!has_key(&h, "men-ro/popup"));

    // Mentions async loading -> populated Slot + popup_render + press_hold_release
    h.click_key("men-async");
    h.type_text("@rune");
    h.pump_secs(0.25, 1.0 / 60.0);
    assert_eq!(h.state().men_async_q, "rune");
    assert!(has_key(&h, "men-async/popup") && has_key(&h, "men-pop-ftr"));
    h.press_hold_release("men-async/m-0", 4, 1.0 / 60.0);
    assert_eq!(h.state().men_picked.as_deref(), Some("rune-dev"));

    // Mentions multiline allow_clear removes text
    assert!(has_key(&h, "men-clr/clear"));
    h.press_hold_release("men-clr/clear", 4, 1.0 / 60.0);
    assert!(!has_key(&h, "men-clr/clear"));

    // Mentions::get_mentions helper parses prefixed tokens accurately
    let parsed = Mentions::get_mentions("cc @alice and #design-token please", &["@", "#"], " ");
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].value, "alice");
    assert_eq!(parsed[1].prefix, "#");
    assert_eq!(parsed[1].value, "design-token");

    h.assert_no_duplicate_keys();
}

#[test]
fn cascader_strategies_hover_search_lazy_kb_and_panel() {
    #[derive(Clone, Default)]
    struct State {
        strat_parent: Vec<Vec<String>>,
        strat_child: Vec<Vec<String>>,
        cos_path: Vec<String>,
        lazy_loaded: bool,
        kb_path: Vec<String>,
        panel_path: Vec<String>,
        cust_open: bool,
    }

    let make_tree = || {
        vec![
            CascaderNode::new("zj", "Zhejiang").children(vec![
                CascaderNode::new("hz", "Hangzhou").children(vec![
                    CascaderNode::new("xh", "West Lake"),
                    CascaderNode::new("bj", "Binjiang"),
                ]),
                CascaderNode::new("nb", "Ningbo"),
            ]),
            CascaderNode::new("js", "Jiangsu").disabled(true).children(vec![
                CascaderNode::new("nj", "Nanjing"),
            ]),
        ]
    };

    let mut h = RuneTestHarness::new(
        State::default(),
        move |st, ui| {
            let lazy_nodes = vec![CascaderNode::new("l-zj", "Zhejiang Lazy").is_leaf(false).children(
                if st.lazy_loaded {
                    vec![CascaderNode::new("l-hz", "Hangzhou Dynamic")]
                } else {
                    Vec::new()
                },
            )];
            let custom_field_nodes = vec![
                CascaderNode::empty().field("code", "c_zj").field("name", "Custom ZJ").children(vec![
                    CascaderNode::empty().field("code", "c_hz").field("name", "Custom HZ"),
                ]),
            ];

            col()
                .w(680.0)
                .padding(16.0)
                .gap(10.0)
                .child(
                    Cascader::new("c-sp", make_tree(), Vec::new())
                        .values(st.strat_parent.clone())
                        .show_checked_strategy(CascaderCheckedStrategy::ShowParent)
                        .on_change_multiple(|s: &mut State, ps, _| s.strat_parent = ps)
                        .build(ui),
                )
                .child(
                    Cascader::new("c-sc", make_tree(), Vec::new())
                        .values(st.strat_child.clone())
                        .show_checked_strategy(CascaderCheckedStrategy::ShowChild)
                        .on_change_multiple(|s: &mut State, ps, _| s.strat_child = ps)
                        .build(ui),
                )
                .child(
                    Cascader::new("c-hov", make_tree(), Vec::new())
                        .expand_trigger(CascaderExpandTrigger::Hover)
                        .change_on_select(true)
                        .on_change(|s: &mut State, p, _| s.cos_path = p)
                        .build(ui),
                )
                .child(
                    Cascader::new("c-srch", make_tree(), Vec::new())
                        .show_search(true)
                        .popup_render(|_, body| col().child(body).child(el().key("cas-pop-ftr").child(text("F"))))
                        .build(ui),
                )
                .child(
                    Cascader::new("c-lazy", lazy_nodes, Vec::new())
                        .change_on_select(true)
                        .on_load_data(|s: &mut State, _, _| s.lazy_loaded = true)
                        .build(ui),
                )
                .child(
                    Cascader::new("c-fn", custom_field_nodes, Vec::new())
                        .field_names(CascaderFieldNames::new().label("name").value("code"))
                        .custom_trigger(Slot::render(|_| text("Pick Field").key("custom-trig-lbl")))
                        .open(st.cust_open)
                        .on_toggle(|s: &mut State| s.cust_open = !s.cust_open)
                        .on_close(|s: &mut State, _| s.cust_open = false)
                        .map_part(CascaderPart::Trigger, |el_in, _| el_in)
                        .build(ui),
                )
                .child(
                    Cascader::new("c-kb", make_tree(), st.kb_path.clone())
                        .on_change(|s: &mut State, p, _| s.kb_path = p)
                        .build(ui),
                )
                .child(
                    CascaderPanel::new("c-pnl", make_tree())
                        .path(st.panel_path.clone())
                        .on_change(|s: &mut State, p, _| s.panel_path = p)
                        .build(ui),
                )
                .child(CascaderPanel::new("c-pnl-emp", Vec::new()).build(ui))
        },
        (900.0, 900.0),
    );

    // 1. ShowParent collapses all leaves under zj into single ["zj"] tag vs ShowChild lists leaves
    h.click_key("c-sp/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("c-sp/col-0-chk-0");
    assert_eq!(h.state().strat_parent, vec![vec!["zj".to_owned()]]);
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    h.click_key("c-sc/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("c-sc/col-0-chk-0");
    assert_eq!(h.state().strat_child.len(), 3);
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 2. Hover expand reveals col-1 without pressing, and change_on_select commits on click
    h.click_key("c-hov/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    let (hx, hy) = antd_rune::testing::drivers::key_center(h.runtime(), "c-hov/col-0-item-0");
    h.runtime_mut().pointer_move(hx, hy);
    h.step(1.0 / 60.0);
    assert!(has_key(&h, "c-hov/col-1"));
    h.click_key("c-hov/col-0-item-0");
    assert_eq!(h.state().cos_path, vec!["zj".to_owned()]);
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 3. Keyword search filters path and selects highlighted result via Enter
    h.click_key("c-srch/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    assert!(has_key(&h, "cas-pop-ftr"));
    h.click_key("c-srch/search");
    h.type_text("Binjiang");
    h.step(1.0 / 60.0);
    assert!(has_key(&h, "c-srch/search-item-0"));
    h.press_key(Key::Enter);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert!(!has_key(&h, "c-srch/popup") && all_text(&h).contains("Binjiang"));

    // 4. Lazy load_data loads children dynamically into col-1
    h.click_key("c-lazy/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("c-lazy/col-0-item-0");
    h.step(1.0 / 60.0);
    assert!(h.state().lazy_loaded && has_key(&h, "c-lazy/col-1"));
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 5. Custom trigger hugs content (.w_fit) and field_names remaps custom labels
    let ctrig_rect = h.presented("c-fn/trigger").unwrap().0;
    assert!(ctrig_rect[2] < 200.0, "custom_trigger should hug content width");
    h.click_key("c-fn/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    assert!(all_text(&h).contains("Custom ZJ"));
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 6. Full multi-column keyboard drill-down loop & Escape focus return
    tab_focus_to(&mut h, "c-kb/trigger");
    h.step(1.0 / 60.0);
    h.press_key(Key::Down); // opens at (0, 0) = Zhejiang
    h.pump_secs(0.25, 1.0 / 60.0);
    assert!(has_key(&h, "c-kb/popup"));
    h.press_key(Key::Right); // drills into col-1 at Hangzhou
    h.step(1.0 / 60.0);
    assert!(has_key(&h, "c-kb/col-1"));
    h.press_key(Key::Left); // pops back to col-0
    h.step(1.0 / 60.0);
    assert!(!has_key(&h, "c-kb/col-1"));
    h.press_key(Key::Right);
    h.press_key(Key::Down); // Ningbo (leaf in col-1)
    h.press_key(Key::Enter);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert_eq!(h.state().kb_path, vec!["zj".to_owned(), "nb".to_owned()]);
    assert!(!has_key(&h, "c-kb/popup"));
    h.assert_focus_returned("c-kb/trigger");

    // 7. Inline CascaderPanel works without popup
    assert!(has_key(&h, "c-pnl/panel") && has_key(&h, "c-pnl-emp/panel"));
    h.click_key("c-pnl/col-0-item-0");
    h.click_key("c-pnl/col-1-item-1");
    assert_eq!(h.state().panel_path, vec!["zj".to_owned(), "nb".to_owned()]);

    h.assert_no_duplicate_keys();
}

#[test]
fn tree_select_async_strategy_maxcount_and_keyboard_loop() {
    #[derive(Clone, Default)]
    struct State {
        loaded: bool,
        async_val: Option<String>,
        sp_vals: Vec<String>,
        sc_vals: Vec<String>,
        kb_val: Option<String>,
        search_edit: TextEdit,
    }

    let strategy_tree = || {
        vec![TreeNode::new("p1", "Parent 1").children(vec![
            TreeNode::new("l1", "Leaf 1"),
            TreeNode::new("l2", "Leaf 2"),
        ])]
    };

    let mut h = RuneTestHarness::new(
        State::default(),
        move |st, ui| {
            let mut simple = vec![
                TreeSelectSimpleNode::new("1", None::<&str>, "1", "Async Branch").is_leaf(false),
            ];
            if st.loaded {
                simple.push(TreeSelectSimpleNode::new("1-1", Some("1"), "1-1", "Loaded Leaf").is_leaf(true));
            }
            col()
                .w(500.0)
                .padding(80.0)
                .gap(10.0)
                .child(
                    TreeSelect::from_simple("ts-async", simple)
                        .value(st.async_val.as_deref())
                        .on_select(|s: &mut State, k, _| s.async_val = Some(k.to_owned()))
                        .on_load_data(|s: &mut State, _, _| s.loaded = true)
                        .suffix_icon(&icons::SMILE)
                        .status(ValidateStatus::Warning)
                        .placement(Placement::TopLeft)
                        .build(ui),
                )
                .child(
                    TreeSelect::new("ts-sp", strategy_tree())
                        .values(st.sp_vals.clone())
                        .tree_checkable(true)
                        .show_checked_strategy(TreeSelectCheckedStrategy::ShowParent)
                        .max_count(1)
                        .tree_default_expand_all(true)
                        .on_change_values(|s: &mut State, vs, _| s.sp_vals = vs)
                        .build(ui),
                )
                .child(
                    TreeSelect::new("ts-sc", strategy_tree())
                        .values(st.sc_vals.clone())
                        .tree_checkable(true)
                        .show_checked_strategy(TreeSelectCheckedStrategy::ShowChild)
                        .max_count(1)
                        .tree_default_expand_all(true)
                        .on_change_values(|s: &mut State, vs, _| s.sc_vals = vs)
                        .build(ui),
                )
                .child(
                    TreeSelect::new("ts-kb", strategy_tree())
                        .value(st.kb_val.as_deref())
                        .show_search(&st.search_edit, |s: &mut State| &mut s.search_edit)
                        .allow_clear(true)
                        .on_select(|s: &mut State, k, _| s.kb_val = Some(k.to_owned()))
                        .map_part(TreeSelectPart::Trigger, |el_in, _| el_in)
                        .build(ui),
                )
        },
        (800.0, 720.0),
    );

    // 1. Async treeDataSimpleMode loads children on expand and allows selection
    h.click_key("ts-async/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("ts-async/tree/exp-1");
    h.step(1.0 / 60.0);
    assert!(h.state().loaded && has_key(&h, "ts-async/tree/node-1-1"));
    h.press_hold_release("ts-async/tree/title-1-1", 4, 1.0 / 60.0);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert_eq!(h.state().async_val.as_deref(), Some("1-1"));

    // 2. ShowParent ignores max_count (maxCountNoEffect) vs ShowChild enforces max_count(1)
    h.click_key("ts-sp/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("ts-sp/tree/chk-p1");
    assert_eq!(h.state().sp_vals, vec!["p1".to_owned()]);
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    h.click_key("ts-sc/trigger");
    h.pump_secs(0.25, 1.0 / 60.0);
    h.click_key("ts-sc/tree/chk-p1");
    assert!(h.state().sc_vals.is_empty(), "ShowChild with max_count=1 rejects checking 2 leaves");
    h.click_key("ts-sc/tree/chk-l1");
    assert_eq!(h.state().sc_vals, vec!["l1".to_owned()]);
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);

    // 3. Keyboard loop: Down opens -> Right expands -> Down -> Enter -> Escape returns focus
    tab_focus_to(&mut h, "ts-kb/trigger");
    h.step(1.0 / 60.0);
    h.press_key(Key::Down); // opens at p1
    h.pump_secs(0.25, 1.0 / 60.0);
    h.press_key(Key::Right); // expands p1
    h.step(1.0 / 60.0);
    h.press_key(Key::Down); // l1
    h.press_key(Key::Enter);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert_eq!(h.state().kb_val.as_deref(), Some("l1"));
    h.assert_focus_returned("ts-kb/trigger");

    // Re-open with Down and press Escape -> returns focus cleanly
    h.press_key(Key::Down);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert!(has_key(&h, "ts-kb/popup"));
    h.press_key(Key::Escape);
    h.pump_secs(0.25, 1.0 / 60.0);
    assert!(!has_key(&h, "ts-kb/popup"));
    h.assert_focus_returned("ts-kb/trigger");
    h.assert_no_duplicate_keys();
}

#[test]
fn pickers_motion_zero_fps_idle_locales_and_store_gc() {
    #[derive(Clone, Default)]
    struct State {
        open: bool,
        mounted: bool,
    }

    let mut h = RuneTestHarness::new(
        State { open: false, mounted: true },
        |st, ui| {
            if !st.mounted {
                return col().key("empty-root").w(200.0).h(200.0);
            }
            col()
                .w(400.0)
                .padding(20.0)
                .gap(10.0)
                .child(
                    Select::new("msel", vec![SelectOption::new("a", "Alpha")])
                        .open(st.open)
                        .on_toggle(|s: &mut State| s.open = !s.open)
                        .on_close(|s: &mut State, _| s.open = false)
                        .build(ui),
                )
        },
        (600.0, 480.0),
    );

    // 1. Directional popup motion + 0-FPS idle + reduced motion
    h.assert_motion_and_reduced_motion(
        MotionCurveSpec::new("msel/popup", 1.0 / 60.0, 0.35),
        |harness| {
            harness.state_mut().open = false;
            harness.settle_all();
        },
        |harness| {
            harness.state_mut().open = true;
        },
    );

    // 2. en-US vs zh-CN localization copy
    h.state_mut().open = false;
    h.settle_all();
    assert!(all_text(&h).contains(&AntLocale::en_us().select.placeholder));
    h.set_locale(AntLocale::zh_cn());
    assert!(all_text(&h).contains(&AntLocale::zh_cn().select.placeholder));

    // 3. WidgetStore GC clean after unmounting picker
    h.state_mut().mounted = false;
    h.pump_grace_epochs(1.0 / 60.0);
    h.assert_store_gc_clean(0);
    h.assert_no_duplicate_keys();
}
