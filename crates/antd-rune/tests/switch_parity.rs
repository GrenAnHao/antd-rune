//! Headless interaction, motion, sizing, and real DX12 GPU pixel parity tests for `Switch`.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune::{Color, Cx, El, Env, Key, KeyEvent, Runtime, col, row};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element with key `{key}`"))
        .rect
}

fn has_shadow<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.presented_pose(key).is_some_and(|p| !p.shadows().is_empty())
}

fn center_x(r: [f32; 4]) -> f32 { r[0] + r[2] * 0.5 }
fn center_y(r: [f32; 4]) -> f32 { r[1] + r[3] * 0.5 }

/// 1. Controlled + uncontrolled Switch click `<Wave />` lifecycle:
/// - Mounts `{key}/wave-1` flush with the outer pill rect, animates mid-pulse, replays `{key}/wave-2`,
///   and settles cleanly (`!rt.animating()`) after 0.75s
/// - `disabled(true)`, `loading(true)`, and `wave(false)` never emit waves; disabled/loading never toggle
///   and suppress handle box-shadow (`.ant-switch-disabled *, .ant-switch-loading * { box-shadow: none }`)
/// - Zero sticky mouse focus ring under `configure_cx`, while keyboard `Tab` + `Space` toggles with wave
#[test]
fn switch_wave_lifecycle_controlled_uncontrolled_and_skip_disabled_loading_nowave() {
    #[derive(Default)]
    struct State {
        ctrl: bool,
        clicked: usize,
        store: WidgetStore,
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
        let out = row()
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                Switch::new("sw-ctrl", s.ctrl)
                    .on_change(|st: &mut State| st.ctrl = !st.ctrl)
                    .build(&ui_cx),
            )
            .child(
                Switch::new("sw-unctrl", false)
                    .on_click(|st: &mut State| st.clicked += 1)
                    .build(&ui_cx),
            )
            .child(Switch::new("sw-dis", true).disabled(true).build(&ui_cx))
            .child(Switch::new("sw-load", true).loading(true).build(&ui_cx))
            .child(Switch::new("sw-off", false).wave(false).build(&ui_cx));
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(State::default(), view, (720.0, 120.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Before clicking, zero wave overlays exist and disabled/loading handles suppress shadow
    assert!(rt.find("sw-ctrl/wave-1").is_none());
    assert!(rt.find("sw-unctrl/wave-1").is_none());
    assert!(has_shadow(&rt, "sw-ctrl/knob"));
    assert!(!has_shadow(&rt, "sw-dis/knob"), "disabled Switch knob must suppress box-shadow");
    assert!(!has_shadow(&rt, "sw-load/knob"), "loading Switch knob must suppress box-shadow");

    // Click controlled Switch -> toggles ON, spawns flush wave-1, zero sticky focus
    let ctrl_r = rect_of(&rt, "sw-ctrl");
    rt.pointer_down(center_x(ctrl_r), center_y(ctrl_r));
    rt.pointer_up(center_x(ctrl_r), center_y(ctrl_r));
    rt.frame(0.016);
    assert!(rt.state.ctrl);
    assert!(!rt.has_focus(), "mouse click on Switch must not leave sticky focus");
    let wave1 = rect_of(&rt, "sw-ctrl/wave-1");
    assert!(
        (wave1[0] - ctrl_r[0]).abs() <= 0.5
            && (wave1[1] - ctrl_r[1]).abs() <= 0.5
            && (wave1[2] - ctrl_r[2]).abs() <= 0.5
            && (wave1[3] - ctrl_r[3]).abs() <= 0.5,
        "Switch wave overlay must align flush with pill outer rect: sw={ctrl_r:?}, wave={wave1:?}"
    );
    rt.frame(0.18);
    assert!(rt.animating(), "Switch wave must actively animate at t=0.18s");

    // Second click toggles OFF and replays wave-2
    rt.pointer_down(center_x(ctrl_r), center_y(ctrl_r));
    rt.pointer_up(center_x(ctrl_r), center_y(ctrl_r));
    rt.frame(0.016);
    assert!(!rt.state.ctrl);
    assert!(rt.find("sw-ctrl/wave-2").is_some(), "Second Switch toggle must replay wave-2");

    // Click uncontrolled Switch with `on_click` -> toggles internal cache, fires `on_click`, spawns wave-1
    let un_r = rect_of(&rt, "sw-unctrl");
    rt.pointer_down(center_x(un_r), center_y(un_r));
    rt.pointer_up(center_x(un_r), center_y(un_r));
    rt.frame(0.016);
    assert_eq!(rt.state.clicked, 1);
    assert!(rt.find("sw-unctrl/wave-1").is_some());
    // Knob moved to right side inside 44x22 track (x = 44 - 18 - 2 = 24 relative to track)
    rt.frame(0.25);
    let knob_r = rect_of(&rt, "sw-unctrl/knob");
    assert!(
        (knob_r[0] - (un_r[0] + 24.0)).abs() <= 0.5,
        "Uncontrolled Switch must still toggle knob right when on_click is used: knob={knob_r:?} track={un_r:?}"
    );

    // Disabled, loading, and wave(false) must NEVER emit a wave
    for key in ["sw-dis", "sw-load", "sw-off"] {
        let r = rect_of(&rt, key);
        rt.pointer_down(center_x(r), center_y(r));
        rt.pointer_up(center_x(r), center_y(r));
        rt.frame(0.016);
        assert!(
            rt.find(&format!("{key}/wave-1")).is_none(),
            "Switch '{key}' must not emit Ant Design wave halo"
        );
    }

    // Dedicated settle + keyboard Tab + Space verification (no infinite loading spinner in scene)
    let mut rt_key = Runtime::new(
        State::default(),
        |s: &State, cx: &mut Cx<State>| {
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
                .child(
                    Switch::new("sw-kbd", s.ctrl)
                        .on_change(|st: &mut State| st.ctrl = !st.ctrl)
                        .build(&ui_cx),
                );
            let _ = ui_cx.finish_frame();
            out
        },
        (240.0, 100.0),
        Env::new(true, 1.0),
    );
    rt_key.frame(0.0);
    assert!(!rt_key.animating());
    rt_key.key(KeyEvent::from(Key::Tab));
    rt_key.frame(0.016);
    assert!(rt_key.has_focus(), "keyboard Tab must focus Switch");
    rt_key.key(KeyEvent::from(Key::Text(" ".into())));
    rt_key.frame(0.016);
    assert!(rt_key.state.ctrl, "Space must toggle focused Switch");
    assert!(rt_key.find("sw-kbd/wave-1").is_some(), "Keyboard toggle must emit wave-1");
    rt_key.frame(0.80);
    assert!(!rt_key.animating(), "Switch wave & 0.2s handle glide must settle completely by 0.80s");
}

/// 2. Official geometry (`44x22` / `28x16`), intrinsic dual-slot width stability across toggles,
/// and strictly monotonic `0.2s ease-in-out` handle glide with zero overshoot.
#[test]
fn switch_knob_glides_monotonically_and_sizes_match_official_specs() {
    #[derive(Default)]
    struct State {
        on: bool,
        store: WidgetStore,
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
        let out = col()
            .w_full()
            .padding(24.0)
            .gap(12.0)
            .child(
                Switch::new("sz-std", s.on)
                    .on_change(|st: &mut State| st.on = !st.on)
                    .build(&ui_cx),
            )
            .child(Switch::new("sz-sm", s.on).small(true).build(&ui_cx))
            .child(
                Switch::new("sz-txt", s.on)
                    .checked_children("On")
                    .unchecked_children("Off")
                    .build(&ui_cx),
            )
            .child(
                Switch::new("sz-ic", s.on)
                    .checked_icon(&icons::CHECK)
                    .unchecked_icon(&icons::CLOSE)
                    .build(&ui_cx),
            )
            .child(
                Switch::new("sz-mix", s.on)
                    .checked_icon(&icons::SMILE)
                    .checked_children("Happy")
                    .unchecked_icon(&icons::FROWN)
                    .unchecked_children("Sad")
                    .build(&ui_cx),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(State::default(), view, (420.0, 260.0), Env::new(true, 1.0));
    rt.frame(0.0);

    let std_r = rect_of(&rt, "sz-std");
    let sm_r = rect_of(&rt, "sz-sm");
    let txt_r = rect_of(&rt, "sz-txt");
    let ic_r = rect_of(&rt, "sz-ic");
    let mix_r = rect_of(&rt, "sz-mix");

    assert!((std_r[2] - 44.0).abs() <= 0.5 && (std_r[3] - 22.0).abs() <= 0.5, "std size {std_r:?}");
    assert!((sm_r[2] - 28.0).abs() <= 0.5 && (sm_r[3] - 16.0).abs() <= 0.5, "small size {sm_r:?}");
    assert!((txt_r[3] - 22.0).abs() <= 0.5 && txt_r[2] > 45.0, "On/Off text Switch width {txt_r:?}");
    assert!((ic_r[3] - 22.0).abs() <= 0.5 && ic_r[2] >= 44.0 && ic_r[2] <= 47.0, "icon Switch {ic_r:?}");
    assert!((mix_r[3] - 22.0).abs() <= 0.5 && mix_r[2] > 76.0, "Happy/Sad icon+text Switch {mix_r:?}");

    // Sample knob x monotonically across 0.2s glide on std Switch
    let k_start = rect_of(&rt, "sz-std/knob")[0];
    assert!((k_start - (std_r[0] + 2.0)).abs() <= 0.5, "unchecked knob at x+2: {k_start}");

    rt.pointer_down(center_x(std_r), center_y(std_r));
    rt.pointer_up(center_x(std_r), center_y(std_r));
    let mut xs = Vec::new();
    for _ in 0..16 {
        rt.frame(0.016);
        xs.push(rect_of(&rt, "sz-std/knob")[0]);
    }
    let k_end = *xs.last().unwrap();
    let expected_end = std_r[0] + 24.0;
    assert!((k_end - expected_end).abs() <= 0.5, "checked knob at x+24: got {k_end}, exp {expected_end}");
    for win in xs.windows(2) {
        assert!(
            win[1] + 0.01 >= win[0] && win[1] <= expected_end + 0.05,
            "Switch handle must glide monotonically with zero overshoot: xs={xs:?}"
        );
    }

    // Text/mix pill width stays constant across checked/unchecked toggle
    let txt_after = rect_of(&rt, "sz-txt")[2];
    let mix_after = rect_of(&rt, "sz-mix")[2];
    assert!((txt_after - txt_r[2]).abs() <= 0.5, "On/Off width jumped: {} -> {}", txt_r[2], txt_after);
    assert!((mix_after - mix_r[2]).abs() <= 0.5, "Happy/Sad width jumped: {} -> {}", mix_r[2], mix_after);
}

/// 3. Real DX12 GPU pixel readback verifying `Switch` emits a softly diffusing `<Wave />` halo
/// strictly outside the pill on both check (blue `#1677FF`) and uncheck (neutral gray), and
/// dissolves back to clean white without residual halos.
#[test]
fn switch_diffused_wave_halo_verified_on_gpu_pixels() {
    let Some(gpu) = Gpu::test_headless() else {
        return;
    };

    let (w, h) = (260u32, 110u32);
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
            .size(260.0, 110.0)
            .fill(Color::WHITE)
            .padding(36.0)
            .child(Switch::new("gpu-sw", false).build(&ui_cx));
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

    // 1. Rest frame: pure white outside pill
    rt.frame(0.0);
    let sw = rect_of(&rt, "gpu-sw");
    let px_rest = render(&mut rt, &mut renderer);
    let out1 = (center_x(sw), sw[1] - 1.0);
    let out4 = (center_x(sw), sw[1] - 4.0);
    let out8 = (center_x(sw), sw[1] - 8.0);
    let out18 = (center_x(sw), sw[1] - 18.0);
    assert_eq!(sample(&px_rest, out1.0, out1.1), [255, 255, 255]);

    // 2. Click unchecked -> checked: soft diffusing `#1677FF` wave halo strictly outside pill
    rt.pointer_down(center_x(sw), center_y(sw));
    rt.pointer_up(center_x(sw), center_y(sw));
    rt.frame(0.016);
    rt.frame(0.14);
    let px_on = render(&mut rt, &mut renderer);
    let on_1 = sample(&px_on, out1.0, out1.1);
    let on_4 = sample(&px_on, out4.0, out4.1);
    let on_8 = sample(&px_on, out8.0, out8.1);
    let on_18 = sample(&px_on, out18.0, out18.1);
    assert!(
        on_1[0] < 235 && on_1[2] > on_1[0] + 15,
        "Checking Switch must paint visible #1677FF wave halo 1px outside pill: {on_1:?}"
    );
    assert!(
        on_1[0] < on_4[0] && on_4[0] < on_8[0],
        "Checked Switch wave must diffuse smoothly outward: out1={on_1:?} out4={on_4:?} out8={on_8:?}"
    );
    assert_eq!(on_18, [255, 255, 255]);

    // 3. Settle past 0.68s -> returns to pure white
    rt.pointer_move(4.0, 4.0);
    rt.frame(0.75);
    let px_settle = render(&mut rt, &mut renderer);
    assert_eq!(sample(&px_settle, out1.0, out1.1), [255, 255, 255]);

    // 4. Click checked -> unchecked: soft diffusing neutral wave halo outside pill, then settles
    rt.pointer_down(center_x(sw), center_y(sw));
    rt.pointer_up(center_x(sw), center_y(sw));
    rt.frame(0.016);
    rt.frame(0.14);
    let px_off = render(&mut rt, &mut renderer);
    let off_1 = sample(&px_off, out1.0, out1.1);
    let off_4 = sample(&px_off, out4.0, out4.1);
    let off_8 = sample(&px_off, out8.0, out8.1);
    assert!(
        off_1[0] < 245 && off_1[0] < off_4[0] && off_4[0] <= off_8[0],
        "Unchecking Switch must also paint smoothly diffusing wave halo: out1={off_1:?} out4={off_4:?} out8={off_8:?}"
    );
    rt.frame(0.75);
    let px_done = render(&mut rt, &mut renderer);
    assert_eq!(sample(&px_done, out1.0, out1.1), [255, 255, 255]);
}
