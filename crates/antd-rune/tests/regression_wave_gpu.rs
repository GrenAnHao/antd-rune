#![forbid(unsafe_code)]

//! Regression test suite for Ant Design `<Wave />` click pulse halos and real DX12 GPU
//! pixel verification of button hover, active, wave, and gradient states.

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune::{Color, Cx, El, Env, Runtime, row};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element with key `{key}`"))
        .rect
}

fn right(r: [f32; 4]) -> f32 { r[0] + r[2] }
fn bottom(r: [f32; 4]) -> f32 { r[1] + r[3] }
fn center_x(r: [f32; 4]) -> f32 { r[0] + r[2] * 0.5 }
fn center_y(r: [f32; 4]) -> f32 { r[1] + r[3] * 0.5 }

/// 8. Ant Design React `<Wave />` click pulse halo + `:active` press handling on `Button`:
/// - Primary / Default / Dashed / Danger / Filled buttons trigger an exact-rect expanding wave
///   halo even when no user `.on_press(...)` is attached, and replay on consecutive clicks.
/// - Text, Link, Disabled, Loading, and `.wave(false)` buttons never emit a wave halo.
#[test]
fn button_click_triggers_ant_wave_halo_and_skips_text_link_disabled() {
    struct WState {
        store: WidgetStore,
    }

    fn view(s: &WState, cx: &mut Cx<WState>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let out = row()
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .child(Button::new("Primary").key("wv-pri").primary().build(&ui_cx))
            .child(Button::new("Default").key("wv-def").build(&ui_cx))
            .child(Button::new("Text").key("wv-txt").text_btn().build(&ui_cx))
            .child(Button::new("Link").key("wv-lnk").link_btn().build(&ui_cx))
            .child(Button::new("Disabled").key("wv-dis").primary().disabled(true).build(&ui_cx))
            .child(Button::new("Loading").key("wv-lod").primary().loading(true).build(&ui_cx))
            .child(Button::new("NoWave").key("wv-off").primary().wave(false).build(&ui_cx));
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(WState { store: WidgetStore::new() }, view, (920.0, 140.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Before clicking, zero wave elements exist
    assert!(rt.find("wv-pri/wave-1").is_none());
    assert!(rt.find("wv-def/wave-1").is_none());

    // Click Primary Button -> mounts wv-pri/wave-1 flush with outer border rect
    let pri_rect = rect_of(&rt, "wv-pri");
    rt.pointer_down(center_x(pri_rect), center_y(pri_rect));
    rt.pointer_up(center_x(pri_rect), center_y(pri_rect));
    rt.frame(0.016);
    let wave1 = rect_of(&rt, "wv-pri/wave-1");
    assert!(
        (wave1[0] - pri_rect[0]).abs() <= 0.5
            && (wave1[1] - pri_rect[1]).abs() <= 0.5
            && (wave1[2] - pri_rect[2]).abs() <= 0.5
            && (wave1[3] - pri_rect[3]).abs() <= 0.5,
        "Primary wave overlay must align flush with button outer rect: btn={pri_rect:?}, wave={wave1:?}"
    );
    // Advance mid-wave -> shadow sequence must keep animating on GPU clock
    rt.frame(0.18);
    assert!(rt.animating(), "Ant Wave ShadowSequence must actively animate at t=0.18s");

    // Second click replays with incremented generation key `wave-2`
    rt.pointer_down(center_x(pri_rect), center_y(pri_rect));
    rt.pointer_up(center_x(pri_rect), center_y(pri_rect));
    rt.frame(0.016);
    assert!(rt.find("wv-pri/wave-2").is_some(), "Second click must replay wave with fresh key");

    // Click bordered Default Button (no user on_press!) -> aligns flush with outer border (-1px inset)
    let def_rect = rect_of(&rt, "wv-def");
    rt.pointer_down(center_x(def_rect), center_y(def_rect));
    rt.pointer_up(center_x(def_rect), center_y(def_rect));
    rt.frame(0.016);
    let def_wave = rect_of(&rt, "wv-def/wave-1");
    assert!(
        (def_wave[0] - def_rect[0]).abs() <= 0.5
            && (def_wave[1] - def_rect[1]).abs() <= 0.5
            && (def_wave[2] - def_rect[2]).abs() <= 0.5
            && (def_wave[3] - def_rect[3]).abs() <= 0.5,
        "Bordered Default Button wave overlay must align flush with outer border: btn={def_rect:?}, wave={def_wave:?}"
    );

    // Clicking Text, Link, Disabled, Loading, and wave(false) buttons must NEVER emit a wave
    for key in ["wv-txt", "wv-lnk", "wv-dis", "wv-lod", "wv-off"] {
        let r = rect_of(&rt, key);
        rt.pointer_down(center_x(r), center_y(r));
        rt.pointer_up(center_x(r), center_y(r));
        rt.frame(0.016);
        assert!(
            rt.find(&format!("{key}/wave-1")).is_none(),
            "Button '{key}' must not emit Ant Design wave halo"
        );
    }

    // Advance past 0.85s sequence duration in a runtime without an infinite loading spinner
    // and verify the wave settles completely (`!rt.animating()`).
    let mut rt_settle = Runtime::new(
        WState { store: WidgetStore::new() },
        |s, cx: &mut Cx<WState>| {
            let theme = ConfigProvider::new().resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                AntLocale::en_us(),
                s.store.clone(),
                Rc::new(antd_rune::HeadlessHost::new()),
            );
            let out = row()
                .w_full()
                .padding(24.0)
                .child(Button::new("Primary").key("wv-settle").primary().build(&ui_cx));
            let _ = ui_cx.finish_frame();
            out
        },
        (320.0, 120.0),
        Env::new(true, 1.0),
    );
    rt_settle.frame(0.0);
    assert!(!rt_settle.animating());
    let sr = rect_of(&rt_settle, "wv-settle");
    rt_settle.pointer_down(center_x(sr), center_y(sr));
    rt_settle.pointer_up(center_x(sr), center_y(sr));
    rt_settle.frame(0.016);
    assert!(rt_settle.find("wv-settle/wave-1").is_some());
    rt_settle.frame(0.18);
    assert!(rt_settle.animating(), "Wave must animate mid-pulse at t=0.18s");
    // Advance past 0.68s end beat -> wave holds final alpha=0.0 pose and stops animating
    rt_settle.frame(0.75);
    assert!(
        !rt_settle.animating(),
        "Ant Wave ShadowSequence must settle cleanly after 0.68s"
    );
}

/// 9. Real DX12 GPU pixel readback verifying the full Ant Design React Button interaction
/// lifecycle on both Primary (solid) and Default (outlined) buttons:
/// rest -> hover (`#4096FF`) -> pointer-down `:active` (`#0958D9`) -> click release `<Wave />`
/// expanding `#1677FF` hollow outer ring -> clean settle back to pure white (no stuck ring).
#[test]
fn button_hover_press_and_wave_halo_verified_on_gpu_pixels() {
    let Some(gpu) = Gpu::test_headless() else {
        return;
    };
    let (w, h) = (560u32, 120u32);
    struct GState {
        store: WidgetStore,
    }
    fn view(s: &GState, cx: &mut Cx<GState>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let out = row()
            .size(560.0, 120.0)
            .fill(Color::WHITE)
            .padding(32.0)
            .gap(24.0)
            .child(Button::new("Primary").key("gpu-pri").primary().build(&ui_cx))
            .child(Button::new("Default").key("gpu-def").build(&ui_cx))
            .child(
                Button::new("Gradient")
                    .key("gpu-grad")
                    .primary()
                    .size(ComponentSize::Large)
                    .gradient(135.0, hex(0x6253E1), hex(0x04BEFE))
                    .build(&ui_cx),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(GState { store: WidgetStore::new() }, view, (w as f32, h as f32), Env::new(false, 1.0));
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let target = Offscreen::new(&gpu.device, w, h);

    let sample = |rgba: &[u8], x: f32, y: f32| -> [u8; 3] {
        let idx = (((y.round() as u32) * w + (x.round() as u32)) * 4) as usize;
        [rgba[idx], rgba[idx + 1], rgba[idx + 2]]
    };
    let render = |rt: &mut Runtime<GState>, renderer: &mut Renderer| -> Vec<u8> {
        renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, rt);
        target.read(&gpu.device)
    };

    // 1. Rest frame
    rt.frame(0.0);
    let pri = rect_of(&rt, "gpu-pri");
    let def = rect_of(&rt, "gpu-def");
    let px_rest = render(&mut rt, &mut renderer);
    let pri_in = (pri[0] + 6.0, center_y(pri));
    let pri_out1 = (center_x(pri), pri[1] - 1.0);
    let pri_out4 = (center_x(pri), pri[1] - 4.0);
    let pri_out8 = (center_x(pri), pri[1] - 8.0);
    let pri_out18 = (center_x(pri), pri[1] - 18.0);
    let def_in = (def[0] + 6.0, center_y(def));
    let def_bdr = (center_x(def), def[1]);
    let def_out2 = (center_x(def), def[1] - 2.0);
    let def_out6 = (center_x(def), def[1] - 6.0);

    let c_rest = sample(&px_rest, pri_in.0, pri_in.1);
    let c_out_rest = sample(&px_rest, pri_out1.0, pri_out1.1);
    assert!((c_rest[0] as i32 - 22).abs() <= 3 && (c_rest[1] as i32 - 119).abs() <= 3 && c_rest[2] >= 252, "Primary rest #1677FF: {c_rest:?}");
    assert_eq!(c_out_rest, [255, 255, 255], "No wave halo before click");

    // 2. Hover Primary -> #4096FF
    rt.pointer_move(center_x(pri), center_y(pri));
    rt.frame(0.25);
    let px_hov = render(&mut rt, &mut renderer);
    let c_hov = sample(&px_hov, pri_in.0, pri_in.1);
    assert!(c_hov[0] > c_rest[0] + 25 && c_hov[1] > c_rest[1] + 20, "Primary hover lightens to #4096FF: rest={c_rest:?} hov={c_hov:?}");

    // 3. Pointer down (:active) on Primary -> #0958D9
    rt.pointer_down(center_x(pri), center_y(pri));
    rt.frame(0.15);
    let px_prs = render(&mut rt, &mut renderer);
    let c_prs = sample(&px_prs, pri_in.0, pri_in.1);
    let c_out_prs = sample(&px_prs, pri_out1.0, pri_out1.1);
    assert!(c_prs[0] < c_rest[0] && c_prs[1] < c_rest[1] - 20 && c_prs[2] < 235, "Primary :active darkens to #0958D9: {c_prs:?}");
    assert_eq!(c_out_prs, [255, 255, 255], "Wave waits until click release");

    // 4. Release click on Primary -> soft Gaussian-diffused `<Wave />` radiates monotonically outward
    rt.pointer_up(center_x(pri), center_y(pri));
    rt.frame(0.016);
    rt.frame(0.14);
    let px_w1 = render(&mut rt, &mut renderer);
    let c_out1 = sample(&px_w1, pri_out1.0, pri_out1.1);
    let c_out4 = sample(&px_w1, pri_out4.0, pri_out4.1);
    let c_out8 = sample(&px_w1, pri_out8.0, pri_out8.1);
    let c_out18 = sample(&px_w1, pri_out18.0, pri_out18.1);
    assert!(
        c_out1[0] < 235 && c_out1[2] > c_out1[0] + 15,
        "Primary click must paint visible #1677FF wave halo 1px outside border, got {c_out1:?}"
    );
    assert!(
        c_out1[0] < c_out4[0] && c_out4[0] < c_out8[0],
        "Wave halo must softly diffuse outward (no hard flat edge): out1={c_out1:?} out4={c_out4:?} out8={c_out8:?}"
    );
    assert_eq!(c_out18, [255, 255, 255], "Diffused halo stays bounded within 18px");

    // 5. Click Default Button -> verify blue :active border, diffused wave outside, white inside
    rt.pointer_move(center_x(def), center_y(def));
    rt.frame(0.25);
    let px_dh = render(&mut rt, &mut renderer);
    let def_bdr_hov = sample(&px_dh, def_bdr.0, def_bdr.1);
    rt.pointer_down(center_x(def), center_y(def));
    rt.frame(0.15);
    let px_dp = render(&mut rt, &mut renderer);
    let def_bdr_prs = sample(&px_dp, def_bdr.0, def_bdr.1);
    assert!(def_bdr_hov[2] > def_bdr_hov[0] + 80, "Default hover border turns blue: {def_bdr_hov:?}");
    assert!(def_bdr_prs[1] < def_bdr_hov[1] - 20, "Default :active border darkens vs hover: hov={def_bdr_hov:?} prs={def_bdr_prs:?}");

    rt.pointer_up(center_x(def), center_y(def));
    rt.frame(0.016);
    rt.frame(0.14);
    let px_dw = render(&mut rt, &mut renderer);
    let def_out2_w = sample(&px_dw, def_out2.0, def_out2.1);
    let def_out6_w = sample(&px_dw, def_out6.0, def_out6.1);
    let def_in_w = sample(&px_dw, def_in.0, def_in.1);
    assert!(
        def_out2_w[0] < 240 && def_out2_w[2] > def_out2_w[0] + 15 && def_out2_w[0] < def_out6_w[0],
        "Default click must paint softly diffusing #1677FF wave halo: out2={def_out2_w:?} out6={def_out6_w:?}"
    );
    assert_eq!(def_in_w, [255, 255, 255], "Diffused wave halo must stay strictly outside Default button interior");

    // 6. Settle past 0.68s -> both wave halos dissolve to 0 and no stuck mouse focus ring remains
    rt.pointer_move(4.0, 4.0);
    rt.frame(0.75);
    let px_done = render(&mut rt, &mut renderer);
    let pri_out_done = sample(&px_done, pri_out1.0, pri_out1.1);
    let def_out_done = sample(&px_done, def_out2.0, def_out2.1);
    assert_eq!(pri_out_done, [255, 255, 255], "Primary outer pixels must return to white after wave");
    assert_eq!(def_out_done, [255, 255, 255], "Default outer pixels must return to white after wave");

    // 7. Gradient Button: 135deg `#6253E1` (top-left) -> `#04BEFE` (bottom-right), cross-fades to `#4096FF` on hover
    let grd = rect_of(&rt, "gpu-grad");
    let grd_tl = sample(&px_rest, grd[0] + 6.0, grd[1] + 5.0);
    let grd_br = sample(&px_rest, right(grd) - 6.0, bottom(grd) - 5.0);
    assert!(
        grd_tl[0] > 70 && grd_tl[1] < 125 && grd_tl[2] > 200,
        "Gradient top-left must render violet-indigo #6253E1, got {grd_tl:?}"
    );
    assert!(
        grd_br[0] < 45 && grd_br[1] > 165 && grd_br[2] > 235,
        "Gradient bottom-right must render cyan #04BEFE, got {grd_br:?}"
    );
    rt.pointer_move(center_x(grd), center_y(grd));
    rt.frame(0.36);
    let px_gh = render(&mut rt, &mut renderer);
    let gh_tl = sample(&px_gh, grd[0] + 6.0, grd[1] + 5.0);
    let gh_br = sample(&px_gh, right(grd) - 6.0, bottom(grd) - 5.0);
    assert!(
        (gh_tl[0] as i32 - 64).abs() <= 6 && (gh_tl[1] as i32 - 150).abs() <= 6 && (gh_br[0] as i32 - 64).abs() <= 6,
        "Hovering Gradient Button must smoothly fade gradient to #4096FF: tl={gh_tl:?} br={gh_br:?}"
    );
}
