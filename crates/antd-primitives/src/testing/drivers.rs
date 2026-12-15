//! Multi-frame human interaction drivers for headless `RuneTestHarness` and `rune::Runtime`.

use rune::{Key, KeyEvent, Mods, Runtime};

use super::RuneTestHarness;

const DEFAULT_FRAME_DT: f64 = 1.0 / 60.0;

fn key_event(key: Key, mods: Mods) -> KeyEvent {
    KeyEvent { key, mods }
}

/// Resolve the clickable center coordinates for a keyed element, preferring its live
/// visible intersection rect and falling back to `Runtime::find`.
pub fn try_key_center<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<(f32, f32)> {
    let elements = rt.elements();
    if let Some(el) = elements
        .iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
    {
        if el.visible[2] > 0.0 && el.visible[3] > 0.0 {
            return Some((
                el.visible[0] + el.visible[2] * 0.5,
                el.visible[1] + el.visible[3] * 0.5,
            ));
        }
        if el.rect[2] > 0.0 && el.rect[3] > 0.0 {
            return Some((el.rect[0] + el.rect[2] * 0.5, el.rect[1] + el.rect[3] * 0.5));
        }
    }
    rt.find(key)
}

/// Resolve the center coordinates of `key`, panicking with visible keys on failure.
pub fn key_center<S: 'static>(rt: &Runtime<S>, key: &str) -> (f32, f32) {
    try_key_center(rt, key).unwrap_or_else(|| {
        let keys: Vec<String> = rt
            .elements()
            .into_iter()
            .filter_map(|e| e.key.map(|k| format!("{k} (exiting={})", e.exiting)))
            .collect();
        panic!("Element with key `{key}` not found. Present keys: {keys:?}");
    })
}

/// Move to `(x, y)`, press, and release over realistic frames.
pub fn click_at<S: 'static>(rt: &mut Runtime<S>, x: f32, y: f32) {
    rt.pointer_move(x, y);
    let _ = rt.frame(DEFAULT_FRAME_DT);
    rt.pointer_down(x, y);
    let _ = rt.frame(DEFAULT_FRAME_DT);
    rt.pointer_up(x, y);
    let _ = rt.frame(DEFAULT_FRAME_DT);
}

/// Click the center of keyed element `key`.
pub fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = key_center(rt, key);
    click_at(rt, x, y);
}

/// Move to `pos`, perform a secondary (right) mouse press, and release over realistic frames.
pub fn right_click_at<S: 'static>(rt: &mut Runtime<S>, pos: (f32, f32)) {
    let (x, y) = pos;
    rt.pointer_move(x, y);
    let _ = rt.frame(DEFAULT_FRAME_DT);
    rt.secondary_down(x, y);
    let _ = rt.frame(DEFAULT_FRAME_DT);
    rt.secondary_up(x, y);
    let _ = rt.frame(DEFAULT_FRAME_DT);
}

/// Secondary-click (right-click) the center of keyed element `key`.
pub fn right_click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let pos = key_center(rt, key);
    right_click_at(rt, pos);
}

/// Simulate a multi-frame human click: move -> pointer_down -> step `hold_frames` at `dt`
/// -> pointer_up -> step once. Exposes popup focus-loss / premature close bugs when
/// `.preserve_focus_on_press(true)` is omitted.
pub fn press_hold_release<S: 'static>(
    rt: &mut Runtime<S>,
    key: &str,
    hold_frames: usize,
    dt: f64,
) {
    let dt = if dt > 0.0 { dt } else { DEFAULT_FRAME_DT };
    let (x, y) = key_center(rt, key);
    rt.pointer_move(x, y);
    let _ = rt.frame(dt);
    rt.pointer_down(x, y);
    let _ = rt.frame(dt);
    for _ in 0..hold_frames {
        let _ = rt.frame(dt);
    }
    rt.pointer_up(x, y);
    let _ = rt.frame(dt);
}

/// Press pointer down on `key`, smoothly move by `delta` over `steps` frames, cancel
/// with `Key::Escape`, and release pointer.
pub fn drag_and_cancel_with_escape<S: 'static>(
    rt: &mut Runtime<S>,
    key: &str,
    delta: (f32, f32),
    steps: usize,
) {
    drag_and_cancel_with_escape_dt(rt, key, delta, steps, DEFAULT_FRAME_DT);
}

/// Same as [`drag_and_cancel_with_escape`], with an explicit per-step `dt`.
pub fn drag_and_cancel_with_escape_dt<S: 'static>(
    rt: &mut Runtime<S>,
    key: &str,
    delta: (f32, f32),
    steps: usize,
    dt: f64,
) {
    let dt = if dt > 0.0 { dt } else { DEFAULT_FRAME_DT };
    let steps = steps.max(1);
    let (start_x, start_y) = key_center(rt, key);

    rt.pointer_move(start_x, start_y);
    let _ = rt.frame(dt);
    rt.pointer_down(start_x, start_y);
    let _ = rt.frame(dt);

    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        rt.pointer_move(start_x + delta.0 * t, start_y + delta.1 * t);
        let _ = rt.frame(dt);
    }

    let esc = key_event(Key::Escape, Mods::default());
    rt.key(esc.clone());
    let _ = rt.key_up(esc);
    let _ = rt.frame(dt);

    rt.pointer_up(start_x + delta.0, start_y + delta.1);
    let _ = rt.frame(dt);
}

/// Smoothly drag `key` by `delta` over `steps` frames and commit on release.
pub fn drag_key<S: 'static>(
    rt: &mut Runtime<S>,
    key: &str,
    delta: (f32, f32),
    steps: usize,
) {
    let steps = steps.max(1);
    let (start_x, start_y) = key_center(rt, key);

    rt.pointer_move(start_x, start_y);
    let _ = rt.frame(DEFAULT_FRAME_DT);
    rt.pointer_down(start_x, start_y);
    let _ = rt.frame(DEFAULT_FRAME_DT);

    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        rt.pointer_move(start_x + delta.0 * t, start_y + delta.1 * t);
        let _ = rt.frame(DEFAULT_FRAME_DT);
    }

    rt.pointer_up(start_x + delta.0, start_y + delta.1);
    let _ = rt.frame(DEFAULT_FRAME_DT);
}

/// Smoothly move the pointer from `from_key` across any gap into `to_key` over `steps` frames.
/// If `to_key` opens asynchronously (e.g. hover `mouse_enter_delay`), pumps up to ~0.35s
/// while dwelling on `from_key` until `to_key` appears.
pub fn hover_bridge<S: 'static>(
    rt: &mut Runtime<S>,
    from_key: &str,
    to_key: &str,
    steps: usize,
    step_dt: f64,
) {
    let dt = if step_dt > 0.0 {
        step_dt
    } else {
        DEFAULT_FRAME_DT
    };
    let steps = steps.max(1);
    let start = key_center(rt, from_key);

    rt.pointer_move(start.0, start.1);
    let _ = rt.frame(dt);

    if try_key_center(rt, to_key).is_none() {
        let max_wait_frames = ((0.35 / dt).ceil() as usize).clamp(1, 30);
        for _ in 0..max_wait_frames {
            let _ = rt.frame(dt);
            if try_key_center(rt, to_key).is_some() {
                break;
            }
        }
    }

    let end = key_center(rt, to_key);
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let x = start.0 + (end.0 - start.0) * t;
        let y = start.1 + (end.1 - start.1) * t;
        rt.pointer_move(x, y);
        let _ = rt.frame(dt);
    }
}

/// Press and release a key with `Mods::default()`, advancing one frame.
pub fn press_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    press_key_with_mods(rt, key, Mods::default());
}

/// Press and release a key with explicit modifier flags, advancing one frame.
pub fn press_key_with_mods<S: 'static>(rt: &mut Runtime<S>, key: Key, mods: Mods) {
    let ev = key_event(key, mods);
    rt.key(ev.clone());
    let _ = rt.key_up(ev);
    let _ = rt.frame(DEFAULT_FRAME_DT);
}

/// Type UTF-8 text character-by-character into the currently focused Rune element.
pub fn type_text<S: 'static>(rt: &mut Runtime<S>, text: &str) {
    for ch in text.chars() {
        let key = match ch {
            '\n' => Key::Enter,
            '\t' => Key::Tab,
            other => Key::Text(other.to_string()),
        };
        press_key(rt, key);
    }
}

impl<S: 'static> RuneTestHarness<S> {
    /// Click the center of keyed element `key`.
    pub fn click_key(&mut self, key: &str) {
        click_key(self.runtime_mut(), key);
    }

    /// Click explicit coordinates `(x, y)`.
    pub fn click_at(&mut self, x: f32, y: f32) {
        click_at(self.runtime_mut(), x, y);
    }

    /// Secondary-click (right-click) the center of keyed element `key`.
    pub fn right_click_key(&mut self, key: &str) {
        right_click_key(self.runtime_mut(), key);
    }

    /// Move to `pos` and secondary-click (right-click) over realistic frames.
    pub fn right_click_at(&mut self, pos: (f32, f32)) {
        right_click_at(self.runtime_mut(), pos);
    }

    /// Perform a realistic multi-frame press-hold-release on `key`.
    pub fn press_hold_release(&mut self, key: &str, hold_frames: usize, dt: f64) {
        press_hold_release(self.runtime_mut(), key, hold_frames, dt);
    }

    /// Press `key`, drag by `delta` across `steps`, cancel with `Escape`, and release.
    pub fn drag_and_cancel_with_escape(&mut self, key: &str, delta: (f32, f32), steps: usize) {
        drag_and_cancel_with_escape(self.runtime_mut(), key, delta, steps);
    }

    /// Drag `key` smoothly by `delta` across `steps` and commit on release.
    pub fn drag_key(&mut self, key: &str, delta: (f32, f32), steps: usize) {
        drag_key(self.runtime_mut(), key, delta, steps);
    }

    /// Smoothly glide pointer from `from_key` across gap to `to_key`.
    pub fn hover_bridge(&mut self, from_key: &str, to_key: &str, steps: usize, step_dt: f64) {
        hover_bridge(self.runtime_mut(), from_key, to_key, steps, step_dt);
    }

    /// Press and release `key`.
    pub fn press_key(&mut self, key: Key) {
        press_key(self.runtime_mut(), key);
    }

    /// Press and release `key` with modifier keys held.
    pub fn press_key_with_mods(&mut self, key: Key, mods: Mods) {
        press_key_with_mods(self.runtime_mut(), key, mods);
    }

    /// Type text into the focused element character by character.
    pub fn type_text(&mut self, text: &str) {
        type_text(self.runtime_mut(), text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Phase, col, row, text};

    #[derive(Clone, Default)]
    struct PopupFocusState {
        focused: bool,
        preserve_focus: bool,
        picked: Option<String>,
    }

    #[test]
    fn press_hold_release_exposes_blur_without_preserve_focus_on_press() {
        let build_view = |state: &PopupFocusState, _ui: &crate::context::UiCtx| {
            let mut root = col()
                .key("root")
                .padding(16.0)
                .gap(8.0)
                .child(
                    row()
                        .key("input-trigger")
                        .size(160.0, 36.0)
                        .focusable(true)
                        .focus_on_press()
                        .on_focus_change(|s: &mut PopupFocusState, focused, _tx| {
                            s.focused = focused;
                        })
                        .child(text("Input").key("input-label")),
                );
            if state.focused {
                let mut option = row()
                    .key("popup-option")
                    .size(160.0, 32.0)
                    .on_press(|s: &mut PopupFocusState| {
                        s.picked = Some("alpha".into());
                    })
                    .child(text("Alpha").key("opt-text"));
                if state.preserve_focus {
                    option = option.preserve_focus_on_press(true);
                }
                root = root.child(option);
            }
            root
        };

        // Without preserve_focus_on_press(true), a multi-frame human click blurs on down
        // so the popup unmounts before pointer_up fires `on_press`.
        let mut buggy = RuneTestHarness::new(
            PopupFocusState {
                focused: false,
                preserve_focus: false,
                picked: None,
            },
            build_view,
            (400.0, 300.0),
        );
        buggy.click_key("input-trigger");
        assert!(buggy.state().focused);
        assert!(buggy.find("popup-option").is_some());
        buggy.press_hold_release("popup-option", 4, 1.0 / 60.0);
        assert_eq!(buggy.state().picked, None);
        assert!(!buggy.state().focused);

        // With preserve_focus_on_press(true), multi-frame click completes reliably.
        let mut fixed = RuneTestHarness::new(
            PopupFocusState {
                focused: false,
                preserve_focus: true,
                picked: None,
            },
            build_view,
            (400.0, 300.0),
        );
        fixed.click_key("input-trigger");
        assert!(fixed.state().focused);
        fixed.press_hold_release("popup-option", 4, 1.0 / 60.0);
        assert_eq!(fixed.state().picked.as_deref(), Some("alpha"));
    }

    #[derive(Clone)]
    struct DragState {
        value: f32,
    }

    #[test]
    fn drag_and_cancel_with_escape_restores_start_value() {
        let mut h = RuneTestHarness::new(
            DragState { value: 100.0 },
            |state, _ui| {
                row()
                    .key("drag-bar")
                    .size(40.0, 40.0)
                    .on_drag(|s: &mut DragState, d, _tx| match d.phase {
                        Phase::Down => {
                            d.data = s.value;
                        }
                        Phase::Move => {
                            s.value = d.data + d.dx;
                        }
                        Phase::Up => {
                            if d.cancelled() {
                                s.value = d.data;
                            }
                        }
                    })
                    .child(text(format!("{:.0}", state.value)).key("drag-val"))
            },
            (500.0, 300.0),
        );

        h.drag_and_cancel_with_escape("drag-bar", (120.0, 0.0), 5);
        assert!((h.state().value - 100.0).abs() < 1e-3);

        h.drag_key("drag-bar", (80.0, 0.0), 4);
        assert!((h.state().value - 180.0).abs() < 1e-3);
    }

    #[derive(Clone, Default)]
    struct HoverBridgeState {
        trigger_hovered: bool,
        popup_hovered: bool,
        stays_open: bool,
    }

    #[test]
    fn hover_bridge_crosses_gap_between_trigger_and_popup() {
        let mut h = RuneTestHarness::new(
            HoverBridgeState::default(),
            |state, _ui| {
                let mut root = col()
                    .key("root")
                    .padding(16.0)
                    .gap(12.0)
                    .child(
                        row()
                            .key("trigger")
                            .size(120.0, 32.0)
                            .on_hover_change(|s: &mut HoverBridgeState, inside, _tx| {
                                s.trigger_hovered = inside;
                                if inside {
                                    s.stays_open = true;
                                }
                            })
                            .child(text("Trigger").key("trg-lbl")),
                    );
                if state.stays_open {
                    root = root.child(
                        row()
                            .key("popup")
                            .size(120.0, 64.0)
                            .on_hover_change(|s: &mut HoverBridgeState, inside, _tx| {
                                s.popup_hovered = inside;
                            })
                            .child(text("Menu").key("menu-lbl")),
                    );
                }
                root
            },
            (400.0, 300.0),
        );

        h.hover_bridge("trigger", "popup", 6, 1.0 / 60.0);
        assert!(h.state().popup_hovered);
        assert!(!h.state().trigger_hovered);
    }

    #[derive(Clone, Default)]
    struct InputDriverState {
        submitted: bool,
        typed: String,
    }

    #[test]
    fn press_key_and_type_text_deliver_input_to_focused_element() {
        let mut h = RuneTestHarness::new(
            InputDriverState::default(),
            |state, _ui| {
                row()
                    .key("field")
                    .size(200.0, 36.0)
                    .focusable(true)
                    .focus_on_press()
                    .on_key(|s: &mut InputDriverState, ev, _tx| match &ev.key {
                        Key::Text(ch) => {
                            s.typed.push_str(ch);
                            true
                        }
                        Key::Enter => {
                            s.submitted = true;
                            true
                        }
                        _ => false,
                    })
                    .child(text(state.typed.clone()).key("field-txt"))
            },
            (400.0, 200.0),
        );

        h.click_key("field");
        h.type_text("abc");
        h.press_key(Key::Enter);
        assert_eq!(h.state().typed, "abc");
        assert!(h.state().submitted);
    }

    #[derive(Clone, Default)]
    struct RightClickState {
        hits: Vec<[f32; 2]>,
    }

    #[test]
    fn right_click_at_and_key_dispatch_secondary_press_coords() {
        let mut h = RuneTestHarness::new(
            RightClickState::default(),
            |_state, _ui| {
                row().padding(20.0).child(
                    row()
                        .key("ctx-target")
                        .size(120.0, 40.0)
                        .on_secondary_press_local_handler(rune::PointerHandler::from_erased(
                            |s, ev, _tx| {
                                let p = ev.window();
                                s.downcast::<RightClickState>().hits.push([p.x, p.y]);
                            },
                        )),
                )
            },
            (300.0, 200.0),
        );

        h.right_click_at((35.0, 32.0));
        h.right_click_key("ctx-target");
        assert_eq!(h.state().hits.len(), 2);
        assert!((h.state().hits[0][0] - 35.0).abs() < 0.5 && (h.state().hits[0][1] - 32.0).abs() < 0.5);
        assert!((h.state().hits[1][0] - 80.0).abs() < 0.5 && (h.state().hits[1][1] - 40.0).abs() < 0.5);
    }
}
