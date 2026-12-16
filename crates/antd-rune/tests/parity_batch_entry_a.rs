//! Headless `RuneTestHarness` parity integration tests for Data Entry A (6 components):
//! `cascader`, `form`, `input-number`, `mentions`, `rate`, and `slider`.
#![forbid(unsafe_code)]

use antd_rune::data_entry::cascader_tree::{CascaderCheckedStrategy, CascaderPanel};
use antd_rune::data_entry::input_number::InputNumberMode;
use antd_rune::prelude::*;
use antd_rune::testing::RuneTestHarness;
use antd_rune::testing::assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus};
use antd_rune::testing::drivers::{click_key, drag_and_cancel_with_escape, key_center, press_hold_release};
use antd_rune::testing::matrix::{MatrixVariant, run_matrix};
use rune::{ElementInfo, Key, KeyEvent, Mods, Runtime, TextEdit, col, el};

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing live element `{key}`"))
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn all_text<S: 'static>(rt: &Runtime<S>) -> String {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.text)
        .collect::<Vec<_>>()
        .join(" | ")
}

fn send_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    let ev = KeyEvent { key, mods: Mods::default() };
    rt.key(ev.clone());
    let _ = rt.key_up(ev);
    let _ = rt.frame(1.0 / 60.0);
}

fn type_str<S: 'static>(rt: &mut Runtime<S>, s: &str) {
    for ch in s.chars() {
        send_key(rt, Key::Text(ch.to_string()));
    }
}

fn star_has_color<S: 'static>(rt: &Runtime<S>, star_key: &str, col: rune::Color) -> bool {
    let sr = find_el(rt, star_key).rect;
    rt.elements().into_iter().any(|e| {
        !e.exiting
            && e.text_color == Some(col)
            && e.rect[2] > 0.0
            && e.rect[0] >= sr[0] - 2.0
            && e.rect[1] >= sr[1] - 2.0
            && e.rect[0] + e.rect[2] <= sr[0] + sr[2] + 2.0
            && e.rect[1] + e.rect[3] <= sr[1] + sr[3] + 2.0
    })
}

#[test]
fn rate_hover_preview_clear_half_keyboard_and_zero_sticky_focus() {
    struct St {
        basic_val: f32,
        clear_val: f32,
        half_val: f32,
    }
    let view = |st: &St, cx: &UiCtx| {
        col()
            .w(360.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                Rate::new("r-basic", st.basic_val)
                    .character("A")
                    .on_change(|s: &mut St, v, _| s.basic_val = v)
                    .build(cx),
            )
            .child(
                Rate::new("r-clear", st.clear_val)
                    .character("A")
                    .allow_clear(true)
                    .on_change(|s: &mut St, v, _| s.clear_val = v)
                    .build(cx),
            )
            .child(
                Rate::new("r-half", st.half_val)
                    .allow_half(true)
                    .on_change(|s: &mut St, v, _| s.half_val = v)
                    .build(cx),
            )
            .child(Rate::new("r-tips", 3.0).tooltips(["terrible", "bad", "normal", "good", "wonderful"]).build(cx))
    };

    let mut h = RuneTestHarness::new(St { basic_val: 0.0, clear_val: 3.0, half_val: 2.5 }, view, (480.0, 360.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());
    let gold = hex(0xFADB14);

    // Hovering star 3 updates live hover preview even without on_hover_change.
    let (sx, sy) = key_center(h.runtime(), "r-basic/star-3");
    h.runtime_mut().pointer_move(sx, sy);
    let _ = h.step(1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(star_has_color(h.runtime(), "r-basic/star-3", gold), "hover preview must tint star 3 gold");
    assert!(!star_has_color(h.runtime(), "r-basic/star-4", gold), "star 4 must stay inactive");

    // Clicking star 3 selects it with zero sticky mouse focus.
    press_hold_release(h.runtime_mut(), "r-basic/star-3", 2, 1.0 / 60.0);
    assert_no_sticky_mouse_focus(h.runtime());
    assert!((h.state().basic_val - 3.0).abs() < 0.01);
    h.runtime_mut().pointer_move(2.0, 2.0);
    let _ = h.step(1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(star_has_color(h.runtime(), "r-basic/star-3", gold));

    // allow_clear clears star 3 to 0 immediately even while pointer stays over star 3.
    press_hold_release(h.runtime_mut(), "r-clear/star-3", 2, 1.0 / 60.0);
    let _ = h.step(1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!((h.state().clear_val - 0.0).abs() < 0.01, "allow_clear must reset value to 0");
    assert!(!star_has_color(h.runtime(), "r-clear/star-1", gold), "allow_clear must clear visuals even under cursor");
    assert!(!star_has_color(h.runtime(), "r-clear/star-3", gold));

    // Half-star click and keyboard 0.5 step.
    click_key(h.runtime_mut(), "r-half/star-4-half");
    assert!((h.state().half_val - 3.5).abs() < 0.01);
    h.update_state(|_, tx| tx.focus("r-half/star-4", true));
    let _ = h.step(0.016);
    send_key(h.runtime_mut(), Key::Right);
    assert!((h.state().half_val - 4.0).abs() < 0.01);
    send_key(h.runtime_mut(), Key::Home);
    assert!((h.state().half_val - 0.0).abs() < 0.01);

    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.runtime().animating(), "Rate must settle to 0-FPS idle");
}

#[test]
fn slider_handle_tokens_1to1_drag_escape_rollback_and_editable() {
    struct St {
        val: f32,
        multi: Vec<f32>,
    }
    let view = |st: &St, cx: &UiCtx| {
        col()
            .w(460.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                Slider::new("sl-main", st.val)
                    .step(1.0)
                    .on_change(|s: &mut St, v, _| s.val = v)
                    .build(cx),
            )
            .child(Slider::new("sl-dis", 30.0).disabled(true).build(cx))
            .child(
                Slider::new_multi("sl-edit", st.multi.clone())
                    .editable(true)
                    .min_count(1)
                    .max_count(5)
                    .on_multi_change(|s: &mut St, vs, _| s.multi = vs)
                    .build(cx),
            )
    };

    let mut h = RuneTestHarness::new(St { val: 30.0, multi: vec![20.0, 80.0] }, view, (540.0, 320.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());

    let theme = h.theme();
    assert_eq!(find_el(h.runtime(), "sl-main/handle").fill, theme.primary.border);
    let expected_dis_ring = antd_rune::types::alpha_over(theme.color_text_disabled, theme.color_bg_container);
    assert_eq!(find_el(h.runtime(), "sl-dis/handle").fill, expected_dis_ring);

    // 1:1 mouse drag on handle moves handle accurately.
    let (hx0, hy0) = key_center(h.runtime(), "sl-main/handle");
    h.runtime_mut().pointer_down(hx0, hy0);
    let _ = h.step(0.016);
    h.runtime_mut().pointer_move(hx0 + 80.0, hy0);
    let _ = h.step(0.016);
    h.runtime_mut().pointer_up(hx0 + 80.0, hy0);
    h.pump_until_idle(1.0 / 60.0, 60);
    let (hx1, _) = key_center(h.runtime(), "sl-main/handle");
    assert!((hx1 - (hx0 + 80.0)).abs() <= 4.0, "handle must track drag 1:1: {hx0} -> {hx1}");
    let settled_val = h.state().val;
    assert!(settled_val > 45.0 && settled_val < 56.0, "unexpected dragged value {settled_val}");

    // Escape mid-drag cancels and rolls back to settled_val.
    drag_and_cancel_with_escape(h.runtime_mut(), "sl-main/handle", (100.0, 0.0), 6);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!((h.state().val - settled_val).abs() < 0.01, "Escape must restore {settled_val}, got {}", h.state().val);

    // Editable slider adds handle on empty rail click.
    press_hold_release(h.runtime_mut(), "sl-edit", 2, 1.0 / 60.0);
    assert_eq!(h.state().multi.len(), 3, "clicking empty rail on editable slider must add handle");

    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.runtime().animating());
}

#[test]
fn input_number_four_variants_out_of_range_stepper_and_spinner() {
    struct St {
        oor: f64,
        spin: f64,
        clearable: Option<f64>,
    }
    let view = |st: &St, cx: &UiCtx| {
        col()
            .w(300.0)
            .padding(20.0)
            .gap(12.0)
            .child(InputNumber::new("in-out", 3.0).variant(Variant::Outlined).build(cx))
            .child(InputNumber::new("in-fill", 3.0).variant(Variant::Filled).build(cx))
            .child(InputNumber::new("in-under", 3.0).variant(Variant::Underlined).build(cx))
            .child(InputNumber::new("in-dis", 3.0).disabled(true).build(cx))
            .child(
                InputNumber::new("in-oor", st.oor)
                    .min(1.0)
                    .max(10.0)
                    .on_change(|s: &mut St, v, _| s.oor = v)
                    .build(cx),
            )
            .child(
                InputNumber::new("in-spin", st.spin)
                    .min(1.0)
                    .max(10.0)
                    .mode(InputNumberMode::Spinner)
                    .variant(Variant::Filled)
                    .on_change(|s: &mut St, v, _| s.spin = v)
                    .build(cx),
            )
            .child(
                InputNumber::new_opt("in-clr", st.clearable)
                    .allow_clear(true)
                    .on_change_opt(|s: &mut St, v, _| s.clearable = v)
                    .build(cx),
            )
            .child(el().key("in-blur").size(40.0, 20.0).focusable(true))
    };

    let mut h = RuneTestHarness::new(St { oor: 99.0, spin: 3.0, clearable: Some(42.0) }, view, (420.0, 460.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());

    let theme = h.theme();
    // Default width is 90px; disabled Input mode hides stepper actions.
    assert!((find_el(h.runtime(), "in-out").rect[2] - 90.0).abs() <= 1.0);
    assert!(!has_key(h.runtime(), "in-dis/up"), "disabled InputNumber must hide Input-mode steppers");

    // Out-of-range keeps normal resting border color (only text turns error red).
    assert_eq!(find_el(h.runtime(), "in-oor").border_color, Some(theme.color_border));

    // Filled variant flips bg to color_bg_container + primary border on focus, zero outer halo.
    assert_eq!(find_el(h.runtime(), "in-fill").fill, theme.color_fill_tertiary);
    click_key(h.runtime_mut(), "in-fill");
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_eq!(find_el(h.runtime(), "in-fill").fill, theme.color_bg_container);
    assert_eq!(find_el(h.runtime(), "in-fill").border_color, Some(theme.primary.base));

    // Underlined keeps zero radius.
    assert!((find_el(h.runtime(), "in-under").radius).abs() < 0.01);

    // Spinner +/- buttons step without sticky focus.
    click_key(h.runtime_mut(), "in-blur");
    click_key(h.runtime_mut(), "in-spin/up");
    assert_eq!(h.state().spin, 4.0);
    click_key(h.runtime_mut(), "in-spin/down");
    assert_eq!(h.state().spin, 3.0);

    // Nullable allow_clear resets to None.
    click_key(h.runtime_mut(), "in-clr/clear");
    assert_eq!(h.state().clearable, None);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.runtime().animating());
}

#[test]
fn mentions_active_default_enter_commit_and_escape() {
    let view = |_: &(), cx: &UiCtx| {
        let seed = TextEdit::new("@afc163");
        col()
            .w(420.0)
            .padding(24.0)
            .child(
                Mentions::new("m-test", &seed, vec!["afc163".into(), "zombieJ".into(), "yesmeck".into()])
                    .allow_clear(true)
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new((), view, (520.0, 380.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());

    click_key(h.runtime_mut(), "m-test");
    type_str(h.runtime_mut(), " @");
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(has_key(h.runtime(), "m-test/popup"), "typing ` @` must open Mentions popup");
    // Option displays plain label (not `@afc163`) and first item is highlighted by default.
    let first_opt = find_el(h.runtime(), "m-test/m-0");
    assert_eq!(first_opt.fill, h.theme().color_fill_tertiary);

    // Pressing Enter immediately inserts first highlighted option without needing Down.
    send_key(h.runtime_mut(), Key::Enter);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(!has_key(h.runtime(), "m-test/popup"));
    assert!(all_text(h.runtime()).contains("@afc163 @afc163"));

    // Escape closes popup when reopened.
    type_str(h.runtime_mut(), "@zo");
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(has_key(h.runtime(), "m-test/popup"));
    send_key(h.runtime_mut(), Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(!has_key(h.runtime(), "m-test/popup"));
    assert!(!h.runtime().animating());
}

#[test]
fn cascader_search_auto_focus_change_on_select_and_panel() {
    struct St {
        cos: Vec<String>,
        panel_multi: Vec<Vec<String>>,
    }
    let view = |st: &St, cx: &UiCtx| {
        let nodes = vec![
            CascaderNode::new("zhejiang", "Zhejiang").children(vec![
                CascaderNode::new("hangzhou", "Hangzhou").children(vec![
                    CascaderNode::new("xihu", "West Lake"),
                    CascaderNode::new("xiasha", "Xia Sha").disabled(true),
                ]),
            ]),
            CascaderNode::new("jiangsu", "Jiangsu").children(vec![
                CascaderNode::new("nanjing", "Nanjing").children(vec![
                    CascaderNode::new("zhm", "Zhong Hua Men"),
                ]),
            ]),
        ];
        col()
            .w(360.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                Cascader::new("c-srch", nodes.clone(), Vec::new())
                    .width(184.0)
                    .show_search(true)
                    .build(cx),
            )
            .child(
                Cascader::new("c-cos", nodes.clone(), st.cos.clone())
                    .width(184.0)
                    .change_on_select(true)
                    .on_change(|s: &mut St, p, _| s.cos = p)
                    .build(cx),
            )
            .child(
                CascaderPanel::new("c-pnl", nodes)
                    .values(st.panel_multi.clone())
                    .show_checked_strategy(CascaderCheckedStrategy::ShowParent)
                    .on_change_multiple(|s: &mut St, ps, _| s.panel_multi = ps)
                    .build(cx),
            )
    };

    let mut h = RuneTestHarness::new(St { cos: Vec::new(), panel_multi: Vec::new() }, view, (640.0, 520.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());

    // Clicking searchable Cascader opens AND accepts typed filter text immediately.
    click_key(h.runtime_mut(), "c-srch/trigger");
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(has_key(h.runtime(), "c-srch/popup"));
    type_str(h.runtime_mut(), "west");
    let _ = h.step(0.016);
    assert!(has_key(h.runtime(), "c-srch/search-list"), "typing into open searchable Cascader must show search list");
    assert!(all_text(h.runtime()).contains("West Lake"));
    send_key(h.runtime_mut(), Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(!has_key(h.runtime(), "c-srch/popup"));

    // change_on_select updates value immediately on intermediate click and expands column 1.
    click_key(h.runtime_mut(), "c-cos/trigger");
    h.pump_until_idle(1.0 / 60.0, 30);
    click_key(h.runtime_mut(), "c-cos/col-0-item-0");
    assert_eq!(h.state().cos, vec!["zhejiang".to_owned()]);
    assert!(has_key(h.runtime(), "c-cos/col-1"));
    send_key(h.runtime_mut(), Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 30);

    // Inline CascaderPanel multiple checkbox updates parent strategy cleanly.
    click_key(h.runtime_mut(), "c-pnl/col-0-chk-1");
    assert_eq!(h.state().panel_multi, vec![vec!["jiangsu".to_owned()]]);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.runtime().animating());
}

#[test]
fn form_validation_cascade_disabled_scope_and_no_control_stretch() {
    struct St {
        model: FormModel,
        disabled: bool,
    }
    let init = || St {
        model: FormModel::new()
            .with_field(
                "username",
                FormFieldSpec::new()
                    .label("Username")
                    .rule(FormRule::required().message("Please input your username!")),
            )
            .with_field(
                "password",
                FormFieldSpec::new()
                    .label("Password")
                    .rule(FormRule::required().message("Please input your password!")),
            ),
        disabled: true,
    };
    let view = |st: &St, cx: &UiCtx| {
        let u_seed = st.model.get_text("username").to_owned();
        let p_seed = st.model.get_text("password").to_owned();
        col()
            .w(600.0)
            .padding(20.0)
            .gap(16.0)
            .child(
                Form::new()
                    .key("fm-basic")
                    .layout(FormLayout::Horizontal)
                    .label_width(140.0)
                    .add_item(
                        FormItem::render("fm-u", move |fcx| {
                            let ed = TextEdit::new(u_seed);
                            Input::new("fm-u-in", &ed).build(fcx)
                        })
                        .label("Username")
                        .name("username")
                        .required(true)
                        .bind_model(&st.model),
                    )
                    .add_item(
                        FormItem::render("fm-p", move |fcx| {
                            let ed = TextEdit::new(p_seed);
                            PasswordInput::new("fm-p-in", &ed, false).build(fcx)
                        })
                        .label("Password")
                        .name("password")
                        .required(true)
                        .bind_model(&st.model),
                    )
                    .add_item(
                        FormItem::render("fm-btn-item", |fcx| {
                            Button::new("Submit")
                                .key("fm-submit")
                                .primary()
                                .on_press(|s: &mut St| {
                                    let _ = s.model.validate_all(&AntLocale::en_us());
                                })
                                .build(fcx)
                        })
                        .label("Action"),
                    )
                    .build(cx),
            )
            .child(
                Form::new()
                    .key("fm-dis")
                    .layout(FormLayout::Horizontal)
                    .label_width(140.0)
                    .disabled(st.disabled)
                    .add_item(FormItem::render("fm-dis-num", |fcx| InputNumber::new("fm-dis-n", 3.0).build(fcx)).label("Number"))
                    .build(cx),
            )
    };

    let mut h = RuneTestHarness::new(init(), view, (680.0, 520.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());

    // Intrinsic controls inside FormItem must not stretch across full column width.
    assert!(find_el(h.runtime(), "fm-submit").rect[2] < 140.0, "Submit button must not stretch");
    assert!((find_el(h.runtime(), "fm-dis-n").rect[2] - 90.0).abs() <= 2.0, "InputNumber must keep 90px default width");
    assert!(find_el(h.runtime(), "fm-dis-n").disabled, "Form.disabled must cascade to InputNumber");

    // Clicking Submit validates and cascades Error border to Input & PasswordInput + displays alerts.
    click_key(h.runtime_mut(), "fm-submit");
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_sticky_mouse_focus(h.runtime());
    let theme = h.theme();
    assert_eq!(find_el(h.runtime(), "fm-u-in/box").border_color, Some(theme.error.base));
    let txt = all_text(h.runtime());
    assert!(txt.contains("Please input your username!") && txt.contains("Please input your password!"));
    assert!(!h.runtime().animating());
}

#[test]
fn data_entry_a_eight_way_matrix_smoke() {
    run_matrix(
        (520.0, 480.0),
        || (),
        |_: &(), cx: &UiCtx| {
            let ed = TextEdit::new("@afc163");
            col()
                .w(420.0)
                .padding(16.0)
                .gap(12.0)
                .child(Rate::new("mx-rate", 2.5).allow_half(true).build(cx))
                .child(Slider::new_range("mx-slider", 20.0, 60.0).build(cx))
                .child(InputNumber::new("mx-num", 42.0).variant(Variant::Filled).build(cx))
                .child(Mentions::new("mx-men", &ed, vec!["afc163".into()]).build(cx))
                .child(
                    Cascader::new("mx-cas", vec![CascaderNode::new("zj", "Zhejiang")], Vec::new())
                        .width(184.0)
                        .build(cx),
                )
                .child(
                    Form::new()
                        .key("mx-form")
                        .layout(FormLayout::Horizontal)
                        .add_item(FormItem::render("mx-fi", |fcx| {
                            let e = TextEdit::default();
                            Input::new("mx-fi-in", &e).build(fcx)
                        }).label("Name").required(true))
                        .build(cx),
                )
        },
        |h, _variant: MatrixVariant| {
            h.pump_until_idle(1.0 / 60.0, 60);
            assert_no_duplicate_keys(h.runtime());
            assert!(!h.runtime().animating());
        },
    );
}
