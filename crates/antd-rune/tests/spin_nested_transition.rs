#![forbid(unsafe_code)]

//! Headless `Runtime` regression tests for `Spin`:
//! 1. Keyed `wrap_content` toggle OFF/ON: zero ghosting, zero layout shift, restores interactivity.
//! 2. Unkeyed `wrap_content` toggle OFF/ON: zero ghosting and zero layout shift mid-transition.
//! 3. Standalone `spinning(false)` collapses cleanly and `wrap_content` respects row vs col sizing.

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Cx, El, Env, Runtime, col, el, row, text};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element with key `{key}`"))
        .rect
}

fn count_text<S: 'static>(rt: &Runtime<S>, needle: &str) -> usize {
    rt.elements()
        .into_iter()
        .filter(|e| e.text.as_deref() == Some(needle))
        .count()
}

fn text_rects<S: 'static>(rt: &Runtime<S>, needle: &str) -> Vec<[f32; 4]> {
    rt.elements()
        .into_iter()
        .filter(|e| e.text.as_deref() == Some(needle))
        .map(|e| e.rect)
        .collect()
}

fn all_text<S: 'static>(rt: &Runtime<S>) -> String {
    rt.elements()
        .into_iter()
        .filter_map(|e| e.text)
        .collect::<Vec<_>>()
        .join(" | ")
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

fn assert_rect_close(a: [f32; 4], b: [f32; 4], context: &str) {
    for (idx, axis) in ["x", "y", "w", "h"].iter().enumerate() {
        assert!(
            (a[idx] - b[idx]).abs() < 0.5,
            "{context}: {axis} shifted from {} to {} (a={a:?}, b={b:?})",
            a[idx],
            b[idx]
        );
    }
}

#[test]
fn spin_wrap_content_toggle_off_no_ghost_no_shift_and_restores_interactivity() {
    struct S {
        loading: bool,
        clicks: usize,
        store: WidgetStore,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col()
            .w(560.0)
            .padding(20.0)
            .gap(12.0)
            .child(
                Spin::new()
                    .key("sp-keyed")
                    .spinning(s.loading)
                    .tip("Loading...")
                    .content(
                        Alert::new("Alert message title")
                            .key("sp-alert")
                            .info()
                            .description("Further details about the context of this alert.")
                            .action(
                                Button::new("Act")
                                    .key("sp-alert-act")
                                    .on_press(|st: &mut S| st.clicks += 1)
                                    .build(&ui_cx),
                            )
                            .build(&ui_cx),
                    )
                    .build(&ui_cx),
            )
            .child(
                Switch::new("sp-sw", s.loading)
                    .on_change(|st: &mut S| st.loading = !st.loading)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        S { loading: true, clicks: 0, store: WidgetStore::new() },
        view,
        (720.0, 480.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert!(all_text(&rt).contains("Loading..."));
    let r0 = rect_of(&rt, "sp-alert");

    // Inner action button must be blocked while spinning.
    click_key(&mut rt, "sp-alert-act");
    assert_eq!(rt.state.clicks, 0, "inner button must stay inert while spinning=true");

    // Toggle loading OFF and sample immediately, mid-transition, and after settle.
    click_key(&mut rt, "sp-sw");
    assert!(!rt.state.loading);
    for (label, dt) in [("t+16ms", 0.0), ("t+80ms", 0.064), ("t+350ms", 0.27)] {
        if dt > 0.0 {
            rt.frame(dt);
        }
        assert_eq!(
            count_text(&rt, "Alert message title"),
            1,
            "{label}: Alert title must appear exactly once (no ghosting)"
        );
        assert!(
            !all_text(&rt).contains("Loading..."),
            "{label}: Loading... must be immediately absent when spinning=false"
        );
        assert_rect_close(r0, rect_of(&rt, "sp-alert"), label);
    }

    // Interactivity inside content must be restored once loading ends.
    click_key(&mut rt, "sp-alert-act");
    assert_eq!(rt.state.clicks, 1, "inner button must become clickable once spinning=false");

    // Toggle loading ON again: Alert stays rock-solid and blocks clicks again.
    click_key(&mut rt, "sp-sw");
    rt.frame(0.15);
    assert!(rt.state.loading);
    assert!(all_text(&rt).contains("Loading..."));
    assert_rect_close(r0, rect_of(&rt, "sp-alert"), "toggle-on");
    click_key(&mut rt, "sp-alert-act");
    assert_eq!(rt.state.clicks, 1, "inner button must be blocked again when spinning=true");
}

#[test]
fn spin_wrap_content_unkeyed_toggle_off_zero_shift_and_zero_ghost() {
    struct S {
        loading: bool,
        store: WidgetStore,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col()
            .w(560.0)
            .padding(20.0)
            .gap(12.0)
            .child(
                Spin::new()
                    .spinning(s.loading)
                    .tip("Loading...")
                    .content(
                        Alert::new("Alert message title")
                            .info()
                            .description("Further details about the context of this alert.")
                            .build(&ui_cx),
                    )
                    .build(&ui_cx),
            )
            .child(
                Switch::new("sp-unkeyed-sw", s.loading)
                    .on_change(|st: &mut S| st.loading = !st.loading)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        S { loading: true, store: WidgetStore::new() },
        view,
        (720.0, 480.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let r0 = text_rects(&rt, "Alert message title");
    assert_eq!(r0.len(), 1);

    click_key(&mut rt, "sp-unkeyed-sw");
    assert!(!rt.state.loading);
    for (label, dt) in [("t+16ms", 0.0), ("t+80ms", 0.064), ("t+350ms", 0.27)] {
        if dt > 0.0 {
            rt.frame(dt);
        }
        let rects = text_rects(&rt, "Alert message title");
        assert_eq!(rects.len(), 1, "{label}: unkeyed Alert title must appear once");
        assert_eq!(
            count_text(&rt, "Further details about the context of this alert."),
            1,
            "{label}: unkeyed Alert description must appear once"
        );
        assert!(
            !all_text(&rt).contains("Loading..."),
            "{label}: Loading... must be absent after toggle OFF"
        );
        assert_rect_close(r0[0], rects[0], label);
    }

    // Toggle back ON cleanly.
    click_key(&mut rt, "sp-unkeyed-sw");
    rt.frame(0.15);
    assert!(rt.state.loading);
    assert!(all_text(&rt).contains("Loading..."));
    let rects_on = text_rects(&rt, "Alert message title");
    assert_eq!(rects_on.len(), 1);
    assert_rect_close(r0[0], rects_on[0], "unkeyed-toggle-on");
}

#[test]
fn spin_standalone_and_row_sizing() {
    struct S {
        solo_spinning: bool,
        store: WidgetStore,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col().child(
            col()
                .w(500.0)
                .gap(16.0)
                .child(
                    Spin::new()
                        .key("sp-solo")
                        .spinning(s.solo_spinning)
                        .tip("Wait")
                        .build(&ui_cx),
                )
                .child(
                    row().gap(16.0).child(
                        Spin::new()
                            .key("sp-row-box")
                            .description("Loading")
                            .content(el().w(100.0).h(100.0))
                            .build(&ui_cx),
                    ),
                )
                .child(
                    Spin::new()
                        .key("sp-col-alert")
                        .content(Alert::new("Column full width").info().build(&ui_cx))
                        .build(&ui_cx),
                )
                .child(text("end")),
        );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        S { solo_spinning: true, store: WidgetStore::new() },
        view,
        (600.0, 480.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert!(
        rt.overflow_warnings().is_empty(),
        "Spin indicators must produce zero overflow warnings: {:?}",
        rt.overflow_warnings()
    );
    let r_on = rect_of(&rt, "sp-solo");
    assert!(r_on[2] > 0.0 && r_on[3] > 0.0, "spinning=true must occupy positive bounds");
    assert!(all_text(&rt).contains("Wait"));

    let row_box_r = rect_of(&rt, "sp-row-box");
    assert!(
        (row_box_r[2] - 100.0).abs() < 1.0 && (row_box_r[3] - 100.0).abs() < 1.0,
        "Spin in row must hug 100x100 child, got {row_box_r:?}"
    );
    let col_alert_r = rect_of(&rt, "sp-col-alert");
    assert!(
        (col_alert_r[2] - 500.0).abs() < 1.0,
        "Spin in 500px col must stretch to 500px, got {col_alert_r:?}"
    );

    rt.state.solo_spinning = false;
    rt.invalidate();
    rt.frame(0.016);
    let r_off = rect_of(&rt, "sp-solo");
    assert!(
        r_off[2] == 0.0 && r_off[3] == 0.0,
        "standalone spinning=false must collapse to 0x0, got {r_off:?}"
    );
    assert!(!all_text(&rt).contains("Wait"), "standalone spinning=false must hide tip");
}

#[test]
fn spin_four_dot_rotates_clockwise_at_300_deg_per_sec_on_gpu() {
    use rune::Color;
    use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};

    let Some(gpu) = Gpu::test_headless() else {
        return;
    };
    let (w, h) = (120u32, 120u32);

    fn view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::standalone(&theme);
        el().w_full()
            .h_full()
            .fill(Color::WHITE)
            .center()
            .child(Spin::new().key("gpu-spin").size(ComponentSize::Large).build(&ui_cx))
    }

    let mut rt = Runtime::new((), view, (w as f32, h as f32), Env::new(false, 1.0));
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let target = Offscreen::new(&gpu.device, w, h);

    let sample = |rgba: &[u8], x: f32, y: f32| -> [u8; 3] {
        let px = (x.round() as i32).clamp(0, w as i32 - 1) as u32;
        let py = (y.round() as i32).clamp(0, h as i32 - 1) as u32;
        let idx = ((py * w + px) * 4) as usize;
        [rgba[idx], rgba[idx + 1], rgba[idx + 2]]
    };
    let is_blue = |rgb: [u8; 3]| rgb[2] > rgb[0].saturating_add(12) && rgb[0] < 235;
    let is_white = |rgb: [u8; 3]| rgb[0] >= 248 && rgb[1] >= 248 && rgb[2] >= 248;

    rt.frame(0.0);
    let r = rect_of(&rt, "gpu-spin");
    let cx = r[0] + r[2] * 0.5;
    let cy = r[1] + r[3] * 0.5;
    let rad = (32.0 - 15.0) * 0.5 * std::f32::consts::SQRT_2;
    let d45 = rad * std::f32::consts::FRAC_1_SQRT_2;

    let mut render_at = |rt: &mut Runtime<()>| -> Vec<u8> {
        renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, rt);
        target.read(&gpu.device)
    };

    // t = 0.00s: Top vertex occupied, 45deg top-right clear.
    let px0 = render_at(&mut rt);
    let top0 = sample(&px0, cx, cy - rad);
    let tr0 = sample(&px0, cx + d45, cy - d45);
    assert!(is_blue(top0) && is_white(tr0), "t=0.00s expected top dot & clear 45deg: top={top0:?} tr={tr0:?}");

    // t = 0.15s (+45deg CW at 300 deg/s): Top-right 45deg occupied, top clear.
    rt.frame(0.15);
    let px1 = render_at(&mut rt);
    let top1 = sample(&px1, cx, cy - rad);
    let tr1 = sample(&px1, cx + d45, cy - d45);
    assert!(is_blue(tr1) && is_white(top1), "t=0.15s expected +45deg CW rotation: top={top1:?} tr={tr1:?}");

    // t = 0.30s (+90deg CW): Top vertex re-occupied, top-right clear.
    rt.frame(0.15);
    let px2 = render_at(&mut rt);
    let top2 = sample(&px2, cx, cy - rad);
    let tr2 = sample(&px2, cx + d45, cy - d45);
    assert!(is_blue(top2) && is_white(tr2), "t=0.30s expected +90deg CW rotation: top={top2:?} tr={tr2:?}");

    // t = 1.35s (wrapped seamlessly past 1.20s -> +45deg CW): Top-right 45deg occupied again.
    rt.frame(1.05);
    let px3 = render_at(&mut rt);
    let top3 = sample(&px3, cx, cy - rad);
    let tr3 = sample(&px3, cx + d45, cy - d45);
    assert!(is_blue(tr3) && is_white(top3), "t=1.35s expected seamless wrap at +45deg: top={top3:?} tr={tr3:?}");
}
