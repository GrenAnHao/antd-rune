//! End-to-end headless interaction tests for `ColorPicker`:
//! 2D SV canvas drag & Escape cancel, hue preservation across black/white,
//! rainbow Hue slider, Alpha slider & steppers, HEX/RGB/HSB format switcher,
//! live editable HEX input, Clear button, preset swatches keeping popup open,
//! and uncontrolled mode + `disabled_alpha`.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use antd_rune::theme::palette::rgb_to_hsv;
use antd_rune::{parse_hex, to_hex};
use rune::{Color, Cx, El, Env, Key, KeyEvent, Runtime, TextEdit, col};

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

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn color_picker_sv_hue_alpha_hex_clear_and_presets() {
    struct State {
        color: Color,
        open: bool,
        hex_edit: TextEdit,
        store: WidgetStore,
    }

    fn sync_color(st: &mut State, c: Color) {
        st.color = c;
        let next_hex = if c.a <= 0.001 { String::new() } else { to_hex(c) };
        let matches = parse_hex(st.hex_edit.text.trim())
            .map(to_hex)
            .as_deref()
            == Some(next_hex.as_str());
        if !matches {
            st.hex_edit = TextEdit::new(next_hex);
        }
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col().w_full().h_full().padding(32.0).child(
            ColorPicker::new("cp-it", s.color)
                .open(s.open)
                .show_text(true)
                .allow_clear(true)
                .hex_input(&s.hex_edit, |st: &mut State| &mut st.hex_edit)
                .on_toggle(|st: &mut State| st.open = !st.open)
                .on_close(|st: &mut State, _| st.open = false)
                .on_change(|st: &mut State, c, _| sync_color(st, c))
                .build(&ui_cx),
        );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            color: hex(0x1677FF),
            open: false,
            hex_edit: TextEdit::new("#1677FF"),
            store: WidgetStore::new(),
        },
        view,
        (900.0, 720.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // 1. Open popup via trigger
    click_key(&mut rt, "cp-it/trigger");
    rt.frame(0.35);
    assert!(rt.state.open, "trigger click must open ColorPicker");
    let pal = rect_of(&rt, "cp-it/palette");
    let hue = rect_of(&rt, "cp-it/hue");
    let alp = rect_of(&rt, "cp-it/alpha");
    assert!((pal[2] - 234.0).abs() <= 1.0 && (pal[3] - 160.0).abs() <= 1.0, "unexpected palette rect: {pal:?}");
    assert!((hue[2] - 194.0).abs() <= 1.0 && (alp[2] - 194.0).abs() <= 1.0);
    assert!(has_key(&rt, "cp-it/hex-input"));
    assert!(has_key(&rt, "cp-it/clear"));
    assert!(has_key(&rt, "cp-it/sw-white"));

    // 2. 2D SV canvas drag -> mid saturation/value -> pure black -> top-right (hue preserved!)
    rt.pointer_down(pal[0] + pal[2] * 0.5, pal[1] + pal[3] * 0.5);
    rt.frame(0.016);
    let (_, s_mid, v_mid) = rgb_to_hsv(rt.state.color);
    assert!((s_mid - 0.5).abs() < 0.08 && (v_mid - 0.5).abs() < 0.08, "mid SV mismatch: s={s_mid}, v={v_mid}");
    // Drag to bottom-left (pure black)
    rt.pointer_move(pal[0] + 1.0, pal[1] + pal[3] - 1.0);
    rt.frame(0.016);
    rt.pointer_up(pal[0] + 1.0, pal[1] + pal[3] - 1.0);
    rt.frame(0.016);
    let (_, _, v_blk) = rgb_to_hsv(rt.state.color);
    assert!(v_blk < 0.05, "bottom-left must be black: v={v_blk}");

    // Drag back to top-right -> hue must still be ~215 deg (blue), not 0 deg (red)!
    rt.pointer_down(pal[0] + pal[2] * 0.92, pal[1] + pal[3] * 0.08);
    rt.pointer_up(pal[0] + pal[2] * 0.92, pal[1] + pal[3] * 0.08);
    rt.frame(0.016);
    let (h_after_blk, s_hi, v_hi) = rgb_to_hsv(rt.state.color);
    assert!((h_after_blk - 215.0).abs() < 8.0, "hue lost across black: {h_after_blk}");
    assert!(s_hi > 0.85 && v_hi > 0.85, "top-right SV mismatch: s={s_hi}, v={v_hi}");

    // 3. Escape mid-drag cancels SV drag and reverts color without closing popup
    let before_cancel = rt.state.color;
    rt.pointer_down(pal[0] + pal[2] * 0.2, pal[1] + pal[3] * 0.8);
    rt.frame(0.016);
    assert_ne!(to_hex(rt.state.color), to_hex(before_cancel));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert_eq!(to_hex(rt.state.color), to_hex(before_cancel), "Escape mid-drag must revert color");
    assert!(rt.state.open, "Escape mid-drag must keep popup open");

    // 4. Rainbow Hue slider drag to green (~120 deg = 1/3 along usable range)
    let usable = hue[2] - 12.0;
    let hx_green = hue[0] + 6.0 + usable * (120.0 / 359.5);
    let hy = hue[1] + hue[3] * 0.5;
    rt.pointer_down(hx_green, hy);
    rt.pointer_up(hx_green, hy);
    rt.frame(0.016);
    let (h_green, s_after_hue, v_after_hue) = rgb_to_hsv(rt.state.color);
    assert!((h_green - 120.0).abs() < 10.0, "hue drag expected ~120 deg, got {h_green}");
    assert!(s_after_hue > 0.85 && v_after_hue > 0.85, "hue drag must preserve S/V: s={s_after_hue}, v={v_after_hue}");

    // 5. Alpha slider drag to ~50% + `-` / `+` 10% steppers
    let ax_mid = alp[0] + 6.0 + usable * 0.5;
    let ay = alp[1] + alp[3] * 0.5;
    rt.pointer_down(ax_mid, ay);
    rt.pointer_up(ax_mid, ay);
    rt.frame(0.016);
    assert!((rt.state.color.a - 0.50).abs() < 0.04, "alpha drag expected ~0.50, got {}", rt.state.color.a);

    click_key(&mut rt, "cp-it/alpha-dec");
    assert!((rt.state.color.a - 0.40).abs() < 0.03, "alpha-dec expected ~0.40, got {}", rt.state.color.a);
    click_key(&mut rt, "cp-it/alpha-inc");
    assert!((rt.state.color.a - 0.50).abs() < 0.03, "alpha-inc expected ~0.50, got {}", rt.state.color.a);

    // 6. Preset swatch updates color AND keeps popup open
    click_key(&mut rt, "cp-it/sw-red");
    assert_eq!(to_hex(rt.state.color), "#F5222D");
    assert!((rt.state.color.a - 1.0).abs() < 0.01);
    assert!(rt.state.open, "preset pick must keep ColorPicker open");

    // 7. Clear button clears to transparent; hue drag lifts back to opaque color
    click_key(&mut rt, "cp-it/clear");
    assert!(rt.state.color.a <= 0.001, "clear must set transparent alpha");
    assert!(rt.state.open, "clear must keep ColorPicker open");
    rt.pointer_down(hx_green, hy);
    rt.pointer_up(hx_green, hy);
    rt.frame(0.016);
    assert!((rt.state.color.a - 1.0).abs() < 0.01, "hue pick after clear must lift alpha to 1.0");

    // 8. Format switcher cycles HEX -> RGB -> HSB -> HEX
    assert!(has_key(&rt, "cp-it/hex-input"));
    click_key(&mut rt, "cp-it/fmt");
    assert!(has_key(&rt, "cp-it/value-readout"), "RGB mode must show value readout");
    click_key(&mut rt, "cp-it/fmt");
    assert!(has_key(&rt, "cp-it/value-readout"), "HSB mode must show value readout");
    click_key(&mut rt, "cp-it/fmt");
    assert!(has_key(&rt, "cp-it/hex-input"), "cycling back to HEX restores editable hex input");

    // 9. Editable HEX input typing updates color live
    rt.state.hex_edit = TextEdit::new("");
    rt.frame(0.016);
    click_key(&mut rt, "cp-it/hex-input");
    for ch in "#722ED1".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string().into())));
    }
    rt.frame(0.016);
    assert_eq!(to_hex(rt.state.color), "#722ED1", "typing HEX must update color live");

    // 10. Outside scrim click dismisses popup; reopen and Escape dismisses popup
    rt.pointer_down(4.0, 4.0);
    rt.pointer_up(4.0, 4.0);
    rt.frame(0.016);
    assert!(!rt.state.open, "clicking scrim must close ColorPicker");

    click_key(&mut rt, "cp-it/trigger");
    rt.frame(0.35);
    assert!(rt.state.open);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.open, "Escape must close ColorPicker");
}

#[test]
fn color_picker_uncontrolled_and_disabled_alpha_modes() {
    struct Empty {
        store: WidgetStore,
    }

    fn view(s: &Empty, cx: &mut Cx<Empty>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(16.0)
            .child(ColorPicker::new("uc-cp", hex(0x1677FF)).show_text(true).build(&ui_cx))
            .child(
                ColorPicker::new("noa-cp", hex(0x1677FF))
                    .disabled_alpha(true)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(Empty { store: WidgetStore::new() }, view, (900.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Uncontrolled ColorPicker opens, updates color on swatch click, stays open, and closes on Escape
    assert!(!has_key(&rt, "uc-cp/popup"));
    click_key(&mut rt, "uc-cp/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "uc-cp/popup"), "uncontrolled trigger click must open popup");
    click_key(&mut rt, "uc-cp/sw-green");
    assert!(has_key(&rt, "uc-cp/popup"), "uncontrolled swatch pick must keep popup open");
    let trig_label = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("uc-cp/trigger"))
        .and_then(|e| e.label)
        .unwrap_or_default();
    assert!(trig_label.contains("#52C41A"), "uncontrolled swatch pick must update trigger text: {trig_label}");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "uc-cp/popup"), "Escape must dismiss uncontrolled ColorPicker");

    // disabled_alpha hides alpha slider and steppers while keeping hue & palette
    click_key(&mut rt, "noa-cp/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "noa-cp/palette"));
    assert!(has_key(&rt, "noa-cp/hue"));
    assert!(!has_key(&rt, "noa-cp/alpha"));
    assert!(!has_key(&rt, "noa-cp/alpha-dec"));
    assert!(!has_key(&rt, "noa-cp/alpha-inc"));
}
