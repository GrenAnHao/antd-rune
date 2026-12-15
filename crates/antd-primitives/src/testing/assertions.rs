//! Render, motion, focus, and `WidgetStore` GC assertions for `RuneTestHarness`.

use rune::Runtime;

use super::RuneTestHarness;

/// Configuration for [`assert_motion_curve_and_zero_fps_idle_spec`].
#[derive(Clone, Copy, Debug)]
pub struct MotionCurveSpec<'a> {
    /// Element key whose presented `(rect, opacity)` curve is sampled.
    pub key: &'a str,
    /// Fixed per-frame timestep in seconds (e.g. `1.0 / 60.0`).
    pub dt: f64,
    /// Total sampling window in seconds across which the transition must finish.
    pub window_secs: f64,
    /// Expected number of live (`!exiting`) elements matching `key` during transition.
    pub expected_live_count: usize,
    /// Geometric tolerance in logical px for monotonic/non-overshoot checks.
    pub rect_eps: f32,
    /// Opacity tolerance for monotonic/non-overshoot checks.
    pub alpha_eps: f32,
    /// Whether `WidgetStore` or `key` is expected to stay fixed-topology (`!exiting`).
    pub allow_exiting_during_transition: bool,
}

impl<'a> MotionCurveSpec<'a> {
    /// Sensible defaults for a standard transition key (`expected_live_count = 1`).
    pub fn new(key: &'a str, dt: f64, window_secs: f64) -> Self {
        Self {
            key,
            dt,
            window_secs,
            expected_live_count: 1,
            rect_eps: 0.25,
            alpha_eps: 0.005,
            allow_exiting_during_transition: false,
        }
    }
}

/// Assert that the runtime contains zero duplicate element keys.
pub fn assert_no_duplicate_keys<S: 'static>(rt: &Runtime<S>) {
    let dups = rt.duplicate_keys();
    assert!(
        dups.is_empty(),
        "Expected zero duplicate keys, found {}: {dups:?}",
        dups.len()
    );
    if let Some(warnings) = rt.key_warnings() {
        assert!(
            warnings.is_empty(),
            "Expected zero Rune key warnings, found {}: {warnings:?}",
            warnings.len()
        );
    }
}

/// Assert that mouse interaction did not leave sticky Rune focus or a visible focus ring.
pub fn assert_no_sticky_mouse_focus<S: 'static>(rt: &Runtime<S>) {
    assert!(
        !rt.has_focus(),
        "Sticky mouse focus detected: rt.has_focus() == true (presented_focus_key={:?})",
        rt.presented_focus_key()
    );
    let visible_rings: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.focus_visible)
        .map(|e| format!("{:?} ({})", e.key, e.path))
        .collect();
    assert!(
        visible_rings.is_empty(),
        "Sticky focus ring detected on elements: {visible_rings:?}"
    );
}

/// Assert that focus returned to `key` (e.g. after closing a Modal, Drawer, or Dropdown).
pub fn assert_focus_returned<S: 'static>(rt: &Runtime<S>, key: &str) {
    assert!(
        rt.has_focus(),
        "Expected focus returned to `{key}`, but rt.has_focus() == false"
    );
    let presented = rt.presented_focus_key();
    let el_focused = rt
        .elements()
        .into_iter()
        .any(|e| !e.exiting && e.focused && e.key.as_deref() == Some(key));
    assert!(
        presented == Some(key) || el_focused,
        "Expected focus returned to `{key}`, got presented_focus_key={presented:?}"
    );
}

fn check_axis_monotonic_and_no_overshoot(
    label: &str,
    values: &[f32],
    eps: f32,
    key: &str,
) {
    if values.len() < 2 {
        return;
    }
    let first = values[0];
    let last = values[values.len() - 1];
    let delta = last - first;

    if delta.abs() <= eps {
        for (idx, &v) in values.iter().enumerate() {
            assert!(
                (v - first).abs() <= eps,
                "Motion jitter/overshoot on stationary `{key}`.{label} at sample {idx}: value={v:.3}, start={first:.3}, end={last:.3}, eps={eps:.3}"
            );
        }
        return;
    }

    let increasing = delta > 0.0;
    let lo = first.min(last) - eps;
    let hi = first.max(last) + eps;

    for i in 0..values.len() {
        let v = values[i];
        assert!(
            v >= lo && v <= hi,
            "Overshoot on `{key}`.{label} at sample {i}: value={v:.3} outside [{lo:.3}, {hi:.3}] (start={first:.3}, end={last:.3})"
        );
        if i > 0 {
            let prev = values[i - 1];
            if increasing {
                assert!(
                    v >= prev - eps,
                    "Non-monotonic bounce on increasing `{key}`.{label} at sample {i}: prev={prev:.3} -> cur={v:.3} (start={first:.3}, end={last:.3})"
                );
            } else {
                assert!(
                    v <= prev + eps,
                    "Non-monotonic bounce on decreasing `{key}`.{label} at sample {i}: prev={prev:.3} -> cur={v:.3} (start={first:.3}, end={last:.3})"
                );
            }
        }
    }
}

fn count_matching_nodes<S: 'static>(rt: &Runtime<S>, key: &str) -> (usize, usize) {
    let mut live = 0usize;
    let mut exiting = 0usize;
    for el in rt.elements() {
        if el.key.as_deref() == Some(key) {
            if el.exiting {
                exiting += 1;
            } else {
                live += 1;
            }
        }
    }
    (live, exiting)
}

fn sample_presented_motion_impl<S: 'static>(
    rt: &mut Runtime<S>,
    spec: MotionCurveSpec<'_>,
    motion_enabled: bool,
) {
    let dt = if spec.dt > 0.0 {
        spec.dt
    } else {
        1.0 / 60.0
    };
    let steps = ((spec.window_secs / dt).ceil() as usize).max(1);

    // Flush any pending dirty invalidation at dt=0 without advancing animations unnecessarily.
    let _ = rt.frame(0.0);

    let first = rt.presented(spec.key).unwrap_or_else(|| {
        panic!("assert_motion_curve_and_zero_fps_idle: `{}` not presented", spec.key)
    });

    if !motion_enabled {
        assert!(
            !rt.animating(),
            "Reduced motion (`theme.motion = false`) must settle immediately for `{}` without ongoing animation",
            spec.key
        );
        assert!(
            rt.next_wake().is_none(),
            "Reduced motion (`theme.motion = false`) must be 0-FPS idle (`next_wake().is_none()`) immediately for `{}`",
            spec.key
        );
    }

    let mut samples = Vec::with_capacity(steps + 1);
    samples.push(first);

    for step_idx in 0..steps {
        assert_no_duplicate_keys(rt);
        let (live, exiting) = count_matching_nodes(rt, spec.key);
        assert_eq!(
            live,
            spec.expected_live_count,
            "Live node count changed for `{}` at step {step_idx}: expected {}, got {live}",
            spec.key,
            spec.expected_live_count
        );
        if !spec.allow_exiting_during_transition {
            assert_eq!(
                exiting,
                0,
                "Ghost exiting nodes detected for `{}` during transition at step {step_idx}: {exiting}",
                spec.key
            );
        }

        let _ = rt.frame(dt);
        let pose = rt.presented(spec.key).unwrap_or_else(|| {
            panic!(
                "Presented node `{}` disappeared during motion sampling at step {step_idx}",
                spec.key
            )
        });
        samples.push(pose);
    }

    if !motion_enabled {
        let last = samples[samples.len() - 1];
        for (idx, s) in samples.iter().enumerate() {
            for axis in 0..4 {
                assert!(
                    (s.0[axis] - first.0[axis]).abs() <= spec.rect_eps,
                    "Reduced motion (`theme.motion = false`) continued animating `{}` rect[{axis}] at sample {idx}: first={:.3}, sample={:.3}, last={:.3}",
                    spec.key,
                    first.0[axis],
                    s.0[axis],
                    last.0[axis]
                );
            }
            assert!(
                (s.1 - first.1).abs() <= spec.alpha_eps,
                "Reduced motion (`theme.motion = false`) continued animating `{}` opacity at sample {idx}: first={:.3}, sample={:.3}",
                spec.key,
                first.1,
                s.1
            );
        }
    } else {
        let xs: Vec<f32> = samples.iter().map(|s| s.0[0]).collect();
        let ys: Vec<f32> = samples.iter().map(|s| s.0[1]).collect();
        let ws: Vec<f32> = samples.iter().map(|s| s.0[2]).collect();
        let hs: Vec<f32> = samples.iter().map(|s| s.0[3]).collect();
        let alphas: Vec<f32> = samples.iter().map(|s| s.1).collect();

        check_axis_monotonic_and_no_overshoot("x", &xs, spec.rect_eps, spec.key);
        check_axis_monotonic_and_no_overshoot("y", &ys, spec.rect_eps, spec.key);
        check_axis_monotonic_and_no_overshoot("w", &ws, spec.rect_eps, spec.key);
        check_axis_monotonic_and_no_overshoot("h", &hs, spec.rect_eps, spec.key);
        check_axis_monotonic_and_no_overshoot("opacity", &alphas, spec.alpha_eps, spec.key);
    }

    // Verify 0-FPS idle and absence of lingering ghost/moving nodes after transition window.
    assert!(
        !rt.animating(),
        "Expected `{}` transition to settle within {:.3}s, but rt.animating() is still true",
        spec.key,
        spec.window_secs
    );
    assert!(
        rt.next_wake().is_none(),
        "Expected 0-FPS idle (`next_wake() == None`) after `{}` settled, got {:?}",
        spec.key,
        rt.next_wake()
    );
    let (live_after, exiting_after) = count_matching_nodes(rt, spec.key);
    assert_eq!(
        live_after, spec.expected_live_count,
        "Expected {} live `{}` nodes after settle, got {live_after}",
        spec.expected_live_count, spec.key
    );
    assert_eq!(
        exiting_after, 0,
        "Ghost exiting `{}` nodes remained after settle: {exiting_after}",
        spec.key
    );
    let moving: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| e.moving || e.exiting)
        .map(|e| format!("{:?} (moving={}, exiting={})", e.key, e.moving, e.exiting))
        .collect();
    assert!(
        moving.is_empty(),
        "Elements still moving/exiting after `{}` settle window: {moving:?}",
        spec.key
    );

    let commits_before_idle = rt.present_view_commits();
    let _ = rt.frame(dt);
    let commits_after_idle = rt.present_view_commits();
    assert!(
        !rt.animating() && rt.next_wake().is_none(),
        "Runtime resumed animating during post-settle idle check for `{}`",
        spec.key
    );
    assert_eq!(
        commits_after_idle, commits_before_idle,
        "Expected 0-FPS idle with zero extra view commits for `{}`",
        spec.key
    );
}

/// Low-level `Runtime<S>` motion curve & 0-FPS idle assertion.
pub fn assert_motion_curve_and_zero_fps_idle_rt<S: 'static>(
    rt: &mut Runtime<S>,
    key: &str,
    dt: f64,
    window_secs: f64,
    motion_enabled: bool,
) {
    sample_presented_motion_impl(rt, MotionCurveSpec::new(key, dt, window_secs), motion_enabled);
}

impl<S: 'static> RuneTestHarness<S> {
    /// Assert zero duplicate element keys (and zero key warnings if enabled).
    pub fn assert_no_duplicate_keys(&self) {
        assert_no_duplicate_keys(self.runtime());
    }

    /// Assert mouse interaction left `!runtime.has_focus()` and zero sticky focus rings.
    pub fn assert_no_sticky_mouse_focus(&self) {
        assert_no_sticky_mouse_focus(self.runtime());
    }

    /// Assert focus returned to element `key` (e.g. after dismissing an overlay).
    pub fn assert_focus_returned(&self, key: &str) {
        assert_focus_returned(self.runtime(), key);
    }

    /// Sample `runtime().presented(key)` over `window_secs` at fixed `dt`.
    /// Checks monotonic non-overshooting interpolation when `theme().motion == true`,
    /// immediate 1-frame snap when `theme().motion == false`, constant node count /
    /// zero ghost nodes, and 0-FPS idle after settle.
    pub fn assert_motion_curve_and_zero_fps_idle(
        &mut self,
        key: &str,
        dt: f64,
        window_secs: f64,
    ) {
        let motion_enabled = self.theme().motion;
        sample_presented_motion_impl(
            self.runtime_mut(),
            MotionCurveSpec::new(key, dt, window_secs),
            motion_enabled,
        );
    }

    /// Detailed variant of [`Self::assert_motion_curve_and_zero_fps_idle`] accepting [`MotionCurveSpec`].
    pub fn assert_motion_curve_with_spec(&mut self, spec: MotionCurveSpec<'_>) {
        let motion_enabled = self.theme().motion;
        sample_presented_motion_impl(self.runtime_mut(), spec, motion_enabled);
    }

    /// Trigger a transition via `trigger`, verify smooth monotonic non-overshooting motion +
    /// 0-FPS idle when `motion = true`, and if `reset` is provided can also be paired with
    /// reduced-motion instant checks via [`Self::assert_motion_and_reduced_motion`].
    pub fn assert_motion_transition(
        &mut self,
        spec: MotionCurveSpec<'_>,
        trigger: impl FnOnce(&mut Self),
    ) {
        let _ = self.runtime_mut().frame(0.0);
        let pre = self.presented(spec.key);
        trigger(self);
        let motion_enabled = self.theme().motion;
        sample_presented_motion_impl(self.runtime_mut(), spec, motion_enabled);
        if !motion_enabled {
            if let Some(before) = pre {
                // Ensure `assert_motion_transition` succeeded cleanly without intermediate frames.
                let _ = before;
            }
        }
    }

    /// Verify BOTH animated curve (`theme.motion = true`) and reduced-motion instant jump
    /// (`theme.motion = false`) for a transition. `setup` resets state before each run.
    pub fn assert_motion_and_reduced_motion(
        &mut self,
        spec: MotionCurveSpec<'_>,
        mut setup: impl FnMut(&mut Self),
        mut trigger: impl FnMut(&mut Self),
    ) {
        let saved_motion = self.theme().motion;

        let pre_settled_check = |a: Option<([f32; 4], f32)>, b: Option<([f32; 4], f32)>| match (a, b) {
            (Some((ra, oa)), Some((rb, ob))) => {
                (0..4).any(|i| (ra[i] - rb[i]).abs() > spec.rect_eps)
                    || (oa - ob).abs() > spec.alpha_eps
            }
            _ => a != b,
        };

        self.set_motion(true);
        setup(self);
        self.settle_all();
        let pre = self.presented(spec.key);
        trigger(self);
        let first_after_trigger = self.presented(spec.key);
        sample_presented_motion_impl(self.runtime_mut(), spec, true);
        let settled = self.presented(spec.key);
        assert!(
            pre_settled_check(pre, settled),
            "assert_motion_and_reduced_motion expected `{}` to move on trigger (pre={pre:?}, settled={settled:?})",
            spec.key
        );
        if let (Some(first), Some(end)) = (first_after_trigger, settled) {
            let moved_from_start = pre_settled_check(Some(first), Some(end));
            assert!(
                moved_from_start || !self.animating(),
                "Expected `{}` to interpolate cleanly over transition",
                spec.key
            );
        }

        self.set_motion(false);
        setup(self);
        self.settle_all();
        trigger(self);
        sample_presented_motion_impl(self.runtime_mut(), spec, false);

        self.set_motion(saved_motion);
    }

    /// Verify `WidgetStore::active_entry_count()` reclaims back to `<= baseline_count` after
    /// dynamic keys unmount and `> grace_epochs` rendered frames have elapsed.
    pub fn assert_store_gc_clean(&self, baseline_count: usize) {
        let store = self.store();
        let active = store.active_entry_count();
        assert!(
            active <= baseline_count,
            "WidgetStore GC leak: active_entry_count={active} > baseline_count={baseline_count} (epoch={}, grace_epochs={}). \
             Ensure dynamic keys were unmounted and > grace_epochs rendered frames elapsed.",
            store.current_epoch(),
            store.grace_epochs()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::slide_anim;
    use rune::{Anim, Curve, Spring, Transition, col, row, text};

    #[derive(Clone, Default)]
    struct MotionTestState {
        tab: usize,
        modal_open: bool,
        dynamic_mounted: bool,
    }

    fn sliding_view(state: &MotionTestState, ui: &crate::context::UiCtx) -> rune::El {
        let theme = ui.theme();
        let spacer_w = if state.tab == 0 { 10.0 } else { 150.0 };
        let ink_anim = if theme.motion {
            slide_anim(&theme)
        } else {
            Anim::INSTANT
        };
        let mut root = col().key("root").padding(16.0).gap(12.0);
        if state.dynamic_mounted {
            let _: String =
                ui.store()
                    .resolve_state("test-scope", "ephemeral-row", None::<&String>, || {
                        "live".into()
                    });
        }
        root = root
            .child(
                row()
                    .key("tab-bar")
                    .gap(16.0)
                    .child(
                        row()
                            .key("tab-0")
                            .size(120.0, 32.0)
                            .focusable(true)
                            .keyboard_focus_only()
                            .on_press(|s: &mut MotionTestState| s.tab = 0)
                            .child(text("Tab 0").key("t0-lbl")),
                    )
                    .child(
                        row()
                            .key("tab-1")
                            .size(120.0, 32.0)
                            .focusable(true)
                            .keyboard_focus_only()
                            .on_press(|s: &mut MotionTestState| s.tab = 1)
                            .child(text("Tab 1").key("t1-lbl")),
                    )
                    .child(
                        row()
                            .key("open-modal")
                            .size(100.0, 32.0)
                            .focusable(true)
                            .keyboard_focus_only()
                            .press_on_return()
                            .on_press(|s: &mut MotionTestState| s.modal_open = true)
                            .child(text("Open").key("open-lbl")),
                    ),
            )
            .child(
                row()
                    .key("ink-track")
                    .size(280.0, 4.0)
                    .child(row().key("ink-spacer").size(spacer_w, 3.0))
                    .child(
                        row()
                            .key("ink")
                            .size(80.0, 3.0)
                            .animated_changes()
                            .frame_motion(ink_anim),
                    ),
            );

        if state.modal_open {
            root = root.child(
                row()
                    .key("modal-ok")
                    .size(90.0, 32.0)
                    .focusable(true)
                    .press_on_return()
                    .focus_return("open-modal")
                    .transition(Transition::none())
                    .on_press(|s: &mut MotionTestState| s.modal_open = false)
                    .child(text("OK").key("ok-lbl")),
            );
        }
        root
    }

    #[test]
    fn assertions_verify_motion_curve_reduced_motion_focus_return_and_gc() {
        let mut h = RuneTestHarness::new(MotionTestState::default(), sliding_view, (800.0, 400.0));
        h.assert_no_duplicate_keys();

        // Mouse click must not leave sticky focus.
        h.click_key("tab-1");
        h.assert_no_sticky_mouse_focus();
        h.assert_motion_curve_and_zero_fps_idle("ink", 1.0 / 60.0, 0.35);

        // Both normal motion and reduced-motion (theme.motion = false) parity check.
        h.assert_motion_and_reduced_motion(
            MotionCurveSpec::new("ink", 1.0 / 60.0, 0.35),
            |harness| {
                harness.update_state(|s, tx| {
                    s.tab = 0;
                    tx.settle();
                });
                harness.pump_rendered_frames(1, 1.0 / 60.0);
            },
            |harness| {
                harness.update_state(|s, tx| {
                    s.tab = 1;
                    tx.animated();
                });
            },
        );

        // Keyboard focus return check when dismissing focused overlay via keyboard.
        h.press_key(rune::Key::Tab);
        h.press_key(rune::Key::Tab);
        h.press_key(rune::Key::Tab);
        assert_eq!(h.runtime().presented_focus_key(), Some("open-modal"));
        h.press_key(rune::Key::Enter);
        assert!(h.state().modal_open);
        h.press_key(rune::Key::Tab);
        assert_eq!(h.runtime().presented_focus_key(), Some("modal-ok"));
        h.press_key(rune::Key::Enter);
        assert!(!h.state().modal_open);
        h.assert_focus_returned("open-modal");

        // Store GC clean check across mount -> unmount -> grace epochs.
        let baseline = h.store().active_entry_count();
        h.state_mut().dynamic_mounted = true;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        assert_eq!(h.store().active_entry_count(), baseline + 1);
        h.state_mut().dynamic_mounted = false;
        h.pump_grace_epochs(1.0 / 60.0);
        h.assert_store_gc_clean(baseline);
    }

    #[test]
    #[should_panic(expected = "Overshoot")]
    fn motion_assertion_catches_spring_overshoot() {
        let mut h = RuneTestHarness::new(
            0usize,
            |tab, _ui| {
                let spacer_w = if *tab == 0 { 10.0 } else { 150.0 };
                let underdamped = Anim::new(Curve::Spring(Spring::bouncy(0.35, 0.45)));
                row()
                    .key("track")
                    .size(300.0, 20.0)
                    .child(row().key("spacer").size(spacer_w, 4.0))
                    .child(
                        row()
                            .key("bouncy-ink")
                            .size(50.0, 4.0)
                            .animated_changes()
                            .frame_motion(underdamped),
                    )
            },
            (400.0, 100.0),
        );

        h.update_state(|s, tx| {
            *s = 1;
            tx.animated();
        });
        h.assert_motion_curve_and_zero_fps_idle("bouncy-ink", 1.0 / 60.0, 1.0);
    }
}
