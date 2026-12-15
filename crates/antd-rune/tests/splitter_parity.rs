//! Dedicated 1:1 Ant Design v6 `Splitter` headless parity tests:
//! - Zero-gap layout & 6px centered dragger without outer border
//! - Hover-only (`Auto`) / `Always` / `Never` flanking collapse buttons (`12×24` & `24×12`)
//! - `resizable(false)` lock + hidden grip pill
//! - Multi-panel `Splitter::panels` bounds & per-bar collapse/expand
//! - `lazy(true)` preview bar during drag & commit/Escape cancel
//! - `on_dragger_double_click` reset callback
//! - `collapsible_motion(true)` 0.3s ease-in-out animation + zero sticky focus

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Runtime, el};

fn elem_of<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected mounted element `{key}`"))
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

#[test]
fn splitter_zero_gap_6px_dragger_and_hover_only_flanking_collapse_buttons() {
    #[derive(Default)]
    struct S {
        mode: ShowCollapsibleIcon,
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let out = el().w(600.0).h(200.0).child(
            Splitter::panels(
                "sp-auto",
                vec![
                    SplitterPanel::new(el().w_full().h_full())
                        .default_size(0.4)
                        .collapsible(true)
                        .min(0.2),
                    SplitterPanel::new(el().w_full().h_full()).collapsible(true),
                ],
            )
            .show_collapsible_icon(s.mode)
            .build(&ui_cx),
        );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(
        S { mode: ShowCollapsibleIcon::Auto, store: WidgetStore::new() },
        view,
        (600.0, 200.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    let p0 = elem_of(&rt, "sp-auto/panel-0").rect;
    let p1 = elem_of(&rt, "sp-auto/panel-1").rect;
    let bar = elem_of(&rt, "sp-auto/bar").rect;
    let c_start = elem_of(&rt, "sp-auto/collapse-start");
    let c_end = elem_of(&rt, "sp-auto/collapse-end");

    // Zero gap between panels and 6px centered dragger.
    assert!(
        (p1[0] - (p0[0] + p0[2])).abs() <= 0.5,
        "panels must sit flush with zero gutter gap: p0={p0:?}, p1={p1:?}"
    );
    assert!((bar[2] - 6.0).abs() <= 0.5, "dragger must be 6px wide, got {bar:?}");
    let seam_x = p0[0] + p0[2];
    assert!(
        ((bar[0] + bar[2] * 0.5) - seam_x).abs() <= 1.0,
        "dragger must center on seam x={seam_x}: bar={bar:?}"
    );

    // Horizontal collapse buttons are 12×24 flanking [-15..-3] and [+3..+15], hidden at rest under Auto.
    assert!((c_start.rect[2] - 12.0).abs() <= 0.5 && (c_start.rect[3] - 24.0).abs() <= 0.5);
    assert!((c_end.rect[2] - 12.0).abs() <= 0.5 && (c_end.rect[3] - 24.0).abs() <= 0.5);
    assert!(c_start.rect[0] + c_start.rect[2] <= seam_x - 2.5, "start button must sit left of seam: {:?}", c_start.rect);
    assert!(c_end.rect[0] >= seam_x + 2.5, "end button must sit right of seam: {:?}", c_end.rect);
    assert!(c_start.opacity <= 0.05 && c_end.opacity <= 0.05, "Auto buttons must hide at rest: {}, {}", c_start.opacity, c_end.opacity);

    // Hovering bar reveals Auto collapse buttons.
    rt.pointer_move(seam_x, 100.0);
    for _ in 0..20 {
        rt.frame(0.02);
    }
    let c_start_h = elem_of(&rt, "sp-auto/collapse-start");
    let c_end_h = elem_of(&rt, "sp-auto/collapse-end");
    assert!(c_start_h.opacity >= 0.9 && c_end_h.opacity >= 0.9, "hovering split bar must reveal Auto collapse buttons");

    // Clicking collapse button triggers collapse without sticky mouse focus ring.
    rt.click("sp-auto/collapse-start");
    rt.frame(0.016);
    assert!(elem_of(&rt, "sp-auto/panel-0").rect[2] < 2.0);
    assert!(!elem_of(&rt, "sp-auto/collapse-end").focus_visible);

    // Always vs Never visibility modes.
    rt.update(|s, _| s.mode = ShowCollapsibleIcon::Always);
    rt.click("sp-auto/collapse-end");
    rt.pointer_move(5.0, 5.0);
    for _ in 0..10 {
        rt.frame(0.02);
    }
    assert!(elem_of(&rt, "sp-auto/collapse-start").opacity >= 0.9, "Always mode must be visible at rest");

    rt.update(|s, _| s.mode = ShowCollapsibleIcon::Never);
    rt.frame(0.016);
    assert!(!has_key(&rt, "sp-auto/collapse-start") && !has_key(&rt, "sp-auto/collapse-end"));
}

#[test]
fn splitter_vertical_flanking_buttons_resizable_false_and_multi_panel() {
    struct S {
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let out = rune::col().gap(8.0).w(600.0).h(500.0)
            .child(
                el().w_full().h(200.0).child(
                    Splitter::panels(
                        "sp-vert",
                        vec![
                            SplitterPanel::new(el().w_full().h_full()).collapsible(true),
                            SplitterPanel::new(el().w_full().h_full()).collapsible(true),
                        ],
                    )
                    .vertical(true)
                    .show_collapsible_icon(ShowCollapsibleIcon::Always)
                    .build(&ui_cx),
                ),
            )
            .child(
                el().w_full().h(120.0).child(
                    Splitter::panels(
                        "sp-locked",
                        vec![
                            SplitterPanel::new(el().w_full().h_full()).resizable(false),
                            SplitterPanel::new(el().w_full().h_full()),
                        ],
                    )
                    .build(&ui_cx),
                ),
            )
            .child(
                el().w_full().h(120.0).child(
                    Splitter::panels(
                        "sp-multi",
                        vec![
                            SplitterPanel::new(el().w_full().h_full()).default_size(0.25).min(0.15).collapsible(true),
                            SplitterPanel::new(el().w_full().h_full()).default_size(0.50).collapsible_start(true),
                            SplitterPanel::new(el().w_full().h_full()).default_size(0.25),
                        ],
                    )
                    .build(&ui_cx),
                ),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(S { store: WidgetStore::new() }, view, (600.0, 500.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.frame(0.016);

    // Vertical collapse buttons are 24×12 above/below horizontal seam.
    let v_p0 = elem_of(&rt, "sp-vert/panel-0").rect;
    let v_seam_y = v_p0[1] + v_p0[3];
    let vs = elem_of(&rt, "sp-vert/collapse-start").rect;
    let ve = elem_of(&rt, "sp-vert/collapse-end").rect;
    assert!((vs[2] - 24.0).abs() <= 0.5 && (vs[3] - 12.0).abs() <= 0.5);
    assert!(vs[1] + vs[3] <= v_seam_y - 2.5 && ve[1] >= v_seam_y + 2.5);

    // Locked splitter ignores drag.
    let lock_w0 = elem_of(&rt, "sp-locked/panel-0").rect[2];
    let lock_bar = elem_of(&rt, "sp-locked/bar").rect;
    rt.pointer_down(lock_bar[0] + 3.0, lock_bar[1] + 20.0);
    rt.frame(0.016);
    rt.pointer_move(lock_bar[0] + 80.0, lock_bar[1] + 20.0);
    rt.frame(0.016);
    rt.pointer_up(lock_bar[0] + 80.0, lock_bar[1] + 20.0);
    rt.frame(0.016);
    assert!((elem_of(&rt, "sp-locked/panel-0").rect[2] - lock_w0).abs() < 0.5);

    // Multi-panel: dragging bar-1 moves panel-1 vs panel-2 without shifting panel-0.
    let mp0 = elem_of(&rt, "sp-multi/panel-0").rect[2];
    let mp1 = elem_of(&rt, "sp-multi/panel-1").rect[2];
    let b1 = elem_of(&rt, "sp-multi/bar-1").rect;
    let b1x = b1[0] + b1[2] * 0.5;
    let b1y = b1[1] + b1[3] * 0.5;
    rt.pointer_down(b1x, b1y);
    rt.frame(0.016);
    rt.pointer_move(b1x + 60.0, b1y);
    rt.frame(0.016);
    rt.pointer_up(b1x + 60.0, b1y);
    rt.frame(0.016);
    assert!((elem_of(&rt, "sp-multi/panel-0").rect[2] - mp0).abs() < 1.0);
    assert!((elem_of(&rt, "sp-multi/panel-1").rect[2] - (mp1 + 60.0)).abs() <= 2.5);
}

#[test]
fn splitter_lazy_preview_double_click_reset_and_collapsible_motion() {
    #[derive(Default)]
    struct S {
        sizes: Option<Vec<f32>>,
        dbl_bar: Option<usize>,
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let lazy_panels = vec![
            SplitterPanel::new(el().w_full().h_full()).default_size(0.4).min(0.2).max(0.7),
            SplitterPanel::new(el().w_full().h_full()),
        ];
        let reset_sizes = s.sizes.clone().unwrap_or_else(|| vec![0.3, 0.4, 0.3]);
        let out = rune::col().gap(8.0).w(600.0).h(400.0)
            .child(
                el().w_full().h(120.0).child(
                    Splitter::panels("sp-lazy", lazy_panels)
                        .lazy(true)
                        .build(&ui_cx),
                ),
            )
            .child(
                el().w_full().h(120.0).child(
                    Splitter::panels(
                        "sp-dbl",
                        vec![
                            SplitterPanel::new(el().w_full().h_full()).size(reset_sizes[0]),
                            SplitterPanel::new(el().w_full().h_full()).size(reset_sizes[1]),
                            SplitterPanel::new(el().w_full().h_full()).size(reset_sizes[2]),
                        ],
                    )
                    .on_resize(|st: &mut S, next, _| st.sizes = Some(next))
                    .on_dragger_double_click(|st: &mut S, idx, _| {
                        st.dbl_bar = Some(idx);
                        st.sizes = Some(vec![0.3, 0.4, 0.3]);
                    })
                    .build(&ui_cx),
                ),
            )
            .child(
                el().w_full().h(120.0).child(
                    Splitter::panels(
                        "sp-motion",
                        vec![
                            SplitterPanel::new(el().w_full().h_full()).default_size(0.5).collapsible(true),
                            SplitterPanel::new(el().w_full().h_full()).collapsible(true),
                        ],
                    )
                    .collapsible_motion(true)
                    .show_collapsible_icon(ShowCollapsibleIcon::Always)
                    .build(&ui_cx),
                ),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(S::default(), view, (600.0, 400.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.frame(0.016);

    // 1. Lazy preview holds panel width fixed during drag, commits on release, and Escape cancels.
    let w0 = elem_of(&rt, "sp-lazy/panel-0").rect[2];
    let lbar = elem_of(&rt, "sp-lazy/bar").rect;
    let lbx = lbar[0] + lbar[2] * 0.5;
    let lby = lbar[1] + lbar[3] * 0.5;
    rt.pointer_down(lbx, lby);
    rt.frame(0.016);
    rt.pointer_move(lbx + 90.0, lby);
    rt.frame(0.016);
    assert!((elem_of(&rt, "sp-lazy/panel-0").rect[2] - w0).abs() < 0.5, "lazy drag must defer resize until release");
    assert!(has_key(&rt, "sp-lazy/preview-0"), "lazy drag must render preview bar");
    rt.pointer_up(lbx + 90.0, lby);
    rt.frame(0.016);
    assert!((elem_of(&rt, "sp-lazy/panel-0").rect[2] - (w0 + 90.0)).abs() <= 2.5, "lazy release must commit target size");
    assert!(!has_key(&rt, "sp-lazy/preview-0"));

    // Escape mid-drag cancels lazy preview without changing committed width.
    let w1 = elem_of(&rt, "sp-lazy/panel-0").rect[2];
    let lbar2 = elem_of(&rt, "sp-lazy/bar").rect;
    rt.pointer_down(lbar2[0] + lbar2[2] * 0.5, lby);
    rt.frame(0.016);
    rt.pointer_move(lbar2[0] - 80.0, lby);
    rt.frame(0.016);
    assert!(has_key(&rt, "sp-lazy/preview-0"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!has_key(&rt, "sp-lazy/preview-0"));
    assert!((elem_of(&rt, "sp-lazy/panel-0").rect[2] - w1).abs() < 0.5);

    // 2. Dragging + Double-clicking reset bar restores [0.3, 0.4, 0.3].
    let dbar = elem_of(&rt, "sp-dbl/bar").rect;
    let dx0 = dbar[0] + dbar[2] * 0.5;
    let dy0 = dbar[1] + dbar[3] * 0.5;
    rt.pointer_down(dx0, dy0);
    rt.frame(0.016);
    rt.pointer_move(dx0 + 70.0, dy0);
    rt.frame(0.016);
    rt.pointer_up(dx0 + 70.0, dy0);
    rt.frame(0.016);
    assert!(elem_of(&rt, "sp-dbl/panel-0").rect[2] > 230.0);

    let dbar_after = elem_of(&rt, "sp-dbl/bar").rect;
    let dx1 = dbar_after[0] + dbar_after[2] * 0.5;
    let dy1 = dbar_after[1] + dbar_after[3] * 0.5;
    rt.pointer_down(dx1, dy1);
    rt.frame(0.016);
    rt.pointer_up(dx1, dy1);
    rt.frame(0.05);
    rt.pointer_down(dx1, dy1);
    rt.frame(0.016);
    rt.pointer_up(dx1, dy1);
    rt.frame(0.016);
    assert_eq!(rt.state.dbl_bar, Some(0), "double click on bar 0 must fire on_dragger_double_click");
    assert!((elem_of(&rt, "sp-dbl/panel-0").rect[2] - 180.0).abs() <= 2.5);

    // 3. Collapsible motion animates smoothly across 0.3s instead of snapping in 1 frame.
    let m0 = elem_of(&rt, "sp-motion/panel-0").rect[2];
    rt.click("sp-motion/collapse-start");
    rt.frame(0.10);
    let m_mid = elem_of(&rt, "sp-motion/panel-0").rect[2];
    assert!(m_mid > 10.0 && m_mid < m0 - 10.0, "collapsible_motion must interpolate smoothly: start={m0}, mid={m_mid}");
    for _ in 0..25 {
        rt.frame(0.02);
    }
    assert!(elem_of(&rt, "sp-motion/panel-0").rect[2] < 1.5);
}

#[test]
fn splitter_collapsed_panel_clips_text_on_both_axes_and_gpu_pixels() {
    use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
    use rune::{Color, col, text};

    struct ClipState {
        store: WidgetStore,
    }

    fn view(s: &ClipState, cx: &mut Cx<ClipState>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let centered_lbl = |k: &'static str, lbl: &'static str, c: Color| {
            col().w_full().h_full().center().child(
                text(lbl)
                    .key(k)
                    .font(theme.heading(5))
                    .color(c),
            )
        };
        let out = col().gap(8.0).w(600.0).h(320.0)
            .child(
                el().w_full().h(150.0).fill(Color::WHITE).child(
                    Splitter::panels(
                        "sp-clip-h",
                        vec![
                            SplitterPanel::new(centered_lbl("h-first", "First", theme.color_text_secondary))
                                .collapsible(true)
                                .show_collapsible_icon(ShowCollapsibleIcon::Always)
                                .min(0.2),
                            SplitterPanel::new(centered_lbl("h-second", "Second", theme.color_text_secondary))
                                .collapsible(true)
                                .show_collapsible_icon(ShowCollapsibleIcon::Always),
                            SplitterPanel::new(centered_lbl("h-third", "Third", theme.color_text_secondary))
                                .collapsible(true)
                                .show_collapsible_icon(ShowCollapsibleIcon::Always),
                        ],
                    )
                    .build(&ui_cx),
                ),
            )
            .child(
                el().w_full().h(150.0).fill(Color::WHITE).child(
                    Splitter::panels(
                        "sp-clip-v",
                        vec![
                            SplitterPanel::new(centered_lbl("v-top", "Top", theme.color_text_secondary))
                                .collapsible(true)
                                .show_collapsible_icon(ShowCollapsibleIcon::Always),
                            SplitterPanel::new(centered_lbl("v-bot", "Bottom", theme.color_text_secondary))
                                .collapsible(true)
                                .show_collapsible_icon(ShowCollapsibleIcon::Always),
                        ],
                    )
                    .vertical(true)
                    .build(&ui_cx),
                ),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(ClipState { store: WidgetStore::new() }, view, (600.0, 320.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.frame(0.016);

    // Collapse First horizontally: panel-0 shrinks to 0px and "h-first" clips to <= 0.5 visible width.
    rt.click("sp-clip-h/collapse-start");
    rt.frame(0.016);
    assert!(elem_of(&rt, "sp-clip-h/panel-0").rect[2] < 1.0);
    assert!(
        elem_of(&rt, "h-first").visible[2] <= 0.5,
        "collapsed horizontal panel text must clip to <= 0.5px width, got visible={:?}",
        elem_of(&rt, "h-first").visible
    );

    // Expand First, then collapse Second horizontally: "h-second" must not bleed onto Third.
    rt.click("sp-clip-h/collapse-end");
    rt.frame(0.016);
    assert!(elem_of(&rt, "sp-clip-h/panel-0").rect[2] > 100.0);

    rt.click("sp-clip-h/collapse-end");
    rt.frame(0.016);
    assert!(elem_of(&rt, "sp-clip-h/panel-1").rect[2] < 1.0);
    assert!(
        elem_of(&rt, "h-second").visible[2] <= 0.5,
        "collapsed Second panel text must clip horizontally, got visible={:?}",
        elem_of(&rt, "h-second").visible
    );

    // Collapse Top vertically: "v-top" must clip vertically to <= 0.5 visible height.
    rt.click("sp-clip-v/collapse-start");
    rt.frame(0.016);
    assert!(elem_of(&rt, "sp-clip-v/panel-0").rect[3] < 1.0);
    assert!(
        elem_of(&rt, "v-top").visible[3] <= 0.5,
        "collapsed vertical panel text must clip vertically, got visible={:?}",
        elem_of(&rt, "v-top").visible
    );

    // Real GPU pixel verification: bright red text inside a collapsed 0px panel must leak 0 red pixels.
    let Some(gpu) = Gpu::test_headless() else {
        return;
    };
    fn gpu_view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::standalone(&theme);
        el().w(300.0).h(100.0).fill(Color::WHITE).child(
            Splitter::panels(
                "sp-gpu-clip",
                vec![
                    SplitterPanel::new(
                        col()
                            .w_full()
                            .h_full()
                            .center()
                            .child(text("RED-TEXT").font(theme.heading(5)).color(antd_rune::hex(0xFF0000))),
                    )
                    .size(0.0)
                    .resizable(false),
                    SplitterPanel::new(el().w_full().h_full().fill(Color::WHITE))
                        .size(1.0)
                        .resizable(false),
                ],
            )
            .build(&ui_cx),
        )
    }
    let (w, h) = (300u32, 100u32);
    let mut gpu_rt = Runtime::new((), gpu_view, (w as f32, h as f32), Env::new(true, 1.0));
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let target = Offscreen::new(&gpu.device, w, h);
    gpu_rt.frame(0.0);
    renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, &mut gpu_rt);
    let rgba = target.read(&gpu.device);
    let red_leaks = rgba
        .chunks_exact(4)
        .filter(|px| px[0] > px[1].saturating_add(30) && px[0] > px[2].saturating_add(30))
        .count();
    assert_eq!(red_leaks, 0, "collapsed panel leaked {red_leaks} red pixels onto GPU canvas!");
}

#[test]
fn splitter_collapse_expand_and_drag_have_zero_text_overshoot_or_bounce() {
    use rune::{col, text};

    struct S {
        ratio: f32,
        store: WidgetStore,
    }

    fn center_x(rect: [f32; 4]) -> f32 {
        rect[0] + rect[2] * 0.5
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let lbl = |k: &'static str, txt: &'static str| {
            col().w_full().h_full().center().child(
                text(txt)
                    .key(k)
                    .font(theme.heading(5))
                    .color(theme.color_text_secondary),
            )
        };
        let out = col().w(600.0).h(520.0).gap(12.0)
            .child(
                el().w_full().h(160.0).child(
                    Splitter::panels(
                        "ab-instant",
                        vec![
                            SplitterPanel::new(lbl("inst-first", "First"))
                                .collapsible(true)
                                .show_collapsible_icon(ShowCollapsibleIcon::Always)
                                .min(0.2),
                            SplitterPanel::new(lbl("inst-second", "Second"))
                                .collapsible(true)
                                .show_collapsible_icon(ShowCollapsibleIcon::Always),
                            SplitterPanel::new(lbl("inst-third", "Third"))
                                .collapsible(true)
                                .show_collapsible_icon(ShowCollapsibleIcon::Always),
                        ],
                    )
                    .build(&ui_cx),
                ),
            )
            .child(
                el().w_full().h(160.0).child(
                    Splitter::panels(
                        "ab-motion",
                        vec![
                            SplitterPanel::new(lbl("mot-first", "First"))
                                .collapsible(true)
                                .min(0.2),
                            SplitterPanel::new(lbl("mot-second", "Second"))
                                .collapsible(true),
                        ],
                    )
                    .collapsible_motion(true)
                    .show_collapsible_icon(ShowCollapsibleIcon::Always)
                    .build(&ui_cx),
                ),
            )
            .child(
                el().w_full().h(160.0).child(
                    Splitter::new(
                        "ab-ctrl",
                        lbl("ctrl-first", "First"),
                        lbl("ctrl-second", "Second"),
                    )
                    .bounds(0.05, 0.95)
                    .ratio(s.ratio)
                    .bind(|st: &mut S| &mut st.ratio)
                    .build(&ui_cx),
                ),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    // Run under full motion enabled (`Env::new(false, 1.0)`), never reduced motion.
    let mut rt = Runtime::new(S { ratio: 0.5, store: WidgetStore::new() }, view, (600.0, 520.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.frame(0.016);

    // 1. collapsible_motion == false: instant collapse & expand with 0 text jump/bounce across 30 frames.
    rt.click("ab-instant/collapse-start");
    for f in 1..=30 {
        rt.frame(1.0 / 60.0);
        let p0 = elem_of(&rt, "ab-instant/panel-0").rect;
        let p1 = elem_of(&rt, "ab-instant/panel-1").rect;
        let t1 = center_x(elem_of(&rt, "inst-second").rect);
        assert!(p0[2] < 0.5, "instant collapse frame {f}: panel-0 width={}", p0[2]);
        assert!((p1[2] - 400.0).abs() <= 1.0, "instant collapse frame {f}: panel-1 width={}", p1[2]);
        assert!(
            (t1 - 200.0).abs() <= 1.5,
            "instant collapse frame {f}: Second center jumped/bounced to {t1} (expected 200.0)"
        );
    }

    rt.click("ab-instant/collapse-end");
    for f in 1..=30 {
        rt.frame(1.0 / 60.0);
        let t0 = center_x(elem_of(&rt, "inst-first").rect);
        let t1 = center_x(elem_of(&rt, "inst-second").rect);
        assert!(
            (t0 - 100.0).abs() <= 1.5 && (t1 - 300.0).abs() <= 1.5,
            "instant expand frame {f}: First={t0}, Second={t1} (expected 100.0, 300.0)"
        );
    }

    // 2. collapsible_motion == true: smooth 0.3s ease-in-out collapse & expand with strict monotonicity and centered labels.
    rt.click("ab-motion/collapse-start");
    let mut prev_t1 = 450.0f32;
    let mut saw_mid = false;
    for f in 1..=30 {
        rt.frame(1.0 / 60.0);
        let p0 = elem_of(&rt, "ab-motion/panel-0").rect;
        let p1 = elem_of(&rt, "ab-motion/panel-1").rect;
        let t0 = center_x(elem_of(&rt, "mot-first").rect);
        let t1 = center_x(elem_of(&rt, "mot-second").rect);
        if t1 > 320.0 && t1 < 430.0 {
            saw_mid = true;
        }
        assert!(
            t1 <= prev_t1 + 0.5 && (300.0 - 0.5..=450.0 + 0.5).contains(&t1),
            "motion collapse frame {f}: Second center {t1} non-monotonic/overshot (prev={prev_t1})"
        );
        assert!(
            (t0 - center_x(p0)).abs() <= 1.5 && (t1 - center_x(p1)).abs() <= 1.5,
            "motion collapse frame {f}: labels drifted from pane centers (t0={t0} vs {}, t1={t1} vs {})",
            center_x(p0),
            center_x(p1)
        );
        prev_t1 = t1;
    }
    assert!(saw_mid, "collapsible_motion(true) must animate through midpoints over 0.3s");
    assert!((prev_t1 - 300.0).abs() <= 1.5, "motion collapse settled at {prev_t1}");

    rt.click("ab-motion/collapse-end");
    let mut prev_exp_t1 = 300.0f32;
    for f in 1..=30 {
        rt.frame(1.0 / 60.0);
        let p0 = elem_of(&rt, "ab-motion/panel-0").rect;
        let p1 = elem_of(&rt, "ab-motion/panel-1").rect;
        let t0 = center_x(elem_of(&rt, "mot-first").rect);
        let t1 = center_x(elem_of(&rt, "mot-second").rect);
        assert!(
            t1 >= prev_exp_t1 - 0.5 && (300.0 - 0.5..=450.0 + 0.5).contains(&t1),
            "motion expand frame {f}: Second center {t1} non-monotonic/overshot (prev={prev_exp_t1})"
        );
        assert!(
            (t0 - center_x(p0)).abs() <= 1.5 && (t1 - center_x(p1)).abs() <= 1.5,
            "motion expand frame {f}: labels drifted from pane centers"
        );
        prev_exp_t1 = t1;
    }
    assert!((prev_exp_t1 - 450.0).abs() <= 1.5);

    // 3. Live drag (3 steps of +30px) tracks pane centers immediately with zero lag/bounce,
    // and controlled reset moves monotonically with dead-center alignment.
    let cbar = elem_of(&rt, "ab-ctrl/bar").rect;
    let cbx = center_x(cbar);
    let cby = cbar[1] + cbar[3] * 0.5;
    rt.pointer_down(cbx, cby);
    rt.frame(0.016);
    for step in 1..=3 {
        rt.pointer_move(cbx + (step as f32) * 30.0, cby);
        rt.frame(0.016);
        let p0 = elem_of(&rt, "ab-ctrl/a").rect;
        let p1 = elem_of(&rt, "ab-ctrl/b").rect;
        let t0 = center_x(elem_of(&rt, "ctrl-first").rect);
        let t1 = center_x(elem_of(&rt, "ctrl-second").rect);
        assert!(
            (t0 - center_x(p0)).abs() <= 1.5 && (t1 - center_x(p1)).abs() <= 1.5,
            "live drag step {step}: text drifted (t0={t0} vs {}, t1={t1} vs {})",
            center_x(p0),
            center_x(p1)
        );
    }
    rt.pointer_up(cbx + 90.0, cby);
    rt.frame(0.016);

    let mut prev_c0 = center_x(elem_of(&rt, "ctrl-first").rect);
    let start_c0 = prev_c0;
    rt.update(|s, _| s.ratio = 0.5);
    for f in 1..=35 {
        rt.frame(1.0 / 60.0);
        let p0 = elem_of(&rt, "ab-ctrl/a").rect;
        let p1 = elem_of(&rt, "ab-ctrl/b").rect;
        let t0 = center_x(elem_of(&rt, "ctrl-first").rect);
        let t1 = center_x(elem_of(&rt, "ctrl-second").rect);
        assert!(
            t0 <= prev_c0 + 0.5 && (150.0 - 0.5..=start_c0 + 0.5).contains(&t0),
            "controlled reset frame {f}: First center {t0} bounced/overshot (prev={prev_c0})"
        );
        assert!(
            (t0 - center_x(p0)).abs() <= 1.5 && (t1 - center_x(p1)).abs() <= 1.5,
            "controlled reset frame {f}: text drifted from pane center"
        );
        prev_c0 = t0;
    }
    assert!((prev_c0 - 150.0).abs() <= 1.5);
}
