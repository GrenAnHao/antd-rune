//! Zero-drift drag session helper (`DragSession`) capturing `Phase::Down` start snapshots
//! inside Rune's gesture scratch (`Drag::data` / `Drag::set_data_rect`) and rolling back cleanly
//! on `Drag::cancelled()` (`Key::Escape`) without dismissing enclosing popups.

use rune::{Drag, DragHandler, El, Phase, Tx};

/// Primary axis along which a 1-D [`DragSession`] reads pointer coordinates or travel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DragAxis {
    #[default]
    Horizontal,
    Vertical,
}

/// Phase-tagged output produced by [`DragSession`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragOutcome<T> {
    /// Gesture pressed (`Phase::Down`); start snapshot saved.
    Start(T),
    /// Gesture moved (`Phase::Move`); absolute or delta-derived value from start snapshot.
    Move(T),
    /// Gesture released normally (`Phase::Up` with `!d.cancelled()`).
    Commit(T),
    /// Gesture cancelled (`Phase::Up` with `d.cancelled()`, such as `Key::Escape`); holds the
    /// exact start snapshot captured at `Phase::Down`.
    Cancelled(T),
}

impl<T: Copy> DragOutcome<T> {
    /// Extracts the value carried by any outcome variant.
    pub const fn value(self) -> T {
        match self {
            Self::Start(v) | Self::Move(v) | Self::Commit(v) | Self::Cancelled(v) => v,
        }
    }

    /// Returns `true` when the drag ended via cancellation (`Escape` / focus loss).
    pub const fn is_cancelled(self) -> bool {
        matches!(self, Self::Cancelled(_))
    }

    /// Returns `true` when the drag committed normally on pointer release.
    pub const fn is_commit(self) -> bool {
        matches!(self, Self::Commit(_))
    }

    /// Returns `true` while the gesture is actively starting or moving.
    pub const fn is_live(self) -> bool {
        matches!(self, Self::Start(_) | Self::Move(_))
    }
}

/// Stateless zero-drift drag math & rollback helper backed by [`Drag`] gesture storage.
///
/// Stores the `Phase::Down` initial snapshot inside Rune's [`Drag`] scratch (`d.data` and
/// `d.set_data_rect`), computes normalized or offset targets directly from element-local
/// coordinates (`d.x / d.w`, clamped `[0.0, 1.0]`) or cumulative travel from start (`d.dx`),
/// and emits [`DragOutcome::Cancelled`] with the exact pre-drag snapshot when `d.cancelled()` is
/// true (`Key::Escape`).
///
/// # Example
///
/// ```rust
/// use antd_primitives::primitives::{DragOutcome, DragSession};
/// use rune::{El, el};
///
/// #[derive(Default)]
/// struct SliderState {
///     value: f32,
/// }
///
/// let session = DragSession::horizontal().range(0.0, 100.0);
/// let _track: El = session.bind_normalized(
///     el().size(200.0, 24.0),
///     |s: &SliderState| s.value,
///     |s: &mut SliderState, outcome, _| {
///         s.value = outcome.value();
///     },
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragSession {
    axis: DragAxis,
    min: f32,
    max: f32,
    inset: f32,
    reversed: bool,
    fallback_span: f32,
}

impl Default for DragSession {
    fn default() -> Self {
        Self::new()
    }
}

impl DragSession {
    /// Creates a horizontal normalized `[0.0, 1.0]` drag session.
    pub const fn new() -> Self {
        Self {
            axis: DragAxis::Horizontal,
            min: 0.0,
            max: 1.0,
            inset: 0.0,
            reversed: false,
            fallback_span: 1.0,
        }
    }

    /// Creates a horizontal drag session (`d.x / d.w`, `d.dx`).
    pub const fn horizontal() -> Self {
        Self::new()
    }

    /// Creates a vertical drag session (`d.y / d.h`, `d.dy`).
    pub const fn vertical() -> Self {
        Self {
            axis: DragAxis::Vertical,
            ..Self::new()
        }
    }

    /// Sets the target domain `[min, max]` (default `[0.0, 1.0]`).
    pub fn range(mut self, min: f32, max: f32) -> Self {
        let lo = if min.is_finite() { min } else { 0.0 };
        let hi = if max.is_finite() { max } else { lo + 1.0 };
        self.min = lo.min(hi);
        self.max = lo.max(hi);
        self
    }

    /// Sets symmetric end insets (in logical points, e.g. half-handle radius) subtracted from
    /// both ends of the active track span.
    pub fn inset(mut self, inset_px: f32) -> Self {
        self.inset = if inset_px.is_finite() && inset_px > 0.0 {
            inset_px
        } else {
            0.0
        };
        self
    }

    /// Reverses the normalized axis direction (`1.0 - norm`, and negated delta travel).
    pub const fn reversed(mut self, reversed: bool) -> Self {
        self.reversed = reversed;
        self
    }

    /// Fallback track span in logical points when `d.w` / `d.h` is zero or unavailable.
    pub fn fallback_span(mut self, span: f32) -> Self {
        if span.is_finite() && span > 0.0 {
            self.fallback_span = span;
        }
        self
    }

    /// Computes element-local normalized X coordinate (`d.x / d.w`), clamped to `[0.0, 1.0]`.
    pub fn normalized_x(d: &Drag) -> f32 {
        if d.w.is_finite() && d.w > 0.0 && d.x.is_finite() {
            (d.x / d.w).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Computes element-local normalized Y coordinate (`d.y / d.h`), clamped to `[0.0, 1.0]`.
    pub fn normalized_y(d: &Drag) -> f32 {
        if d.h.is_finite() && d.h > 0.0 && d.y.is_finite() {
            (d.y / d.h).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Computes element-local normalized `[x, y]` coordinates, each clamped to `[0.0, 1.0]`.
    pub fn normalized_xy(d: &Drag) -> [f32; 2] {
        [Self::normalized_x(d), Self::normalized_y(d)]
    }

    /// Computes normalized position `[0.0, 1.0]` along the configured axis, honoring `inset` and
    /// `reversed`.
    pub fn normalized(&self, d: &Drag) -> f32 {
        let (pos, raw_span) = match self.axis {
            DragAxis::Horizontal => (d.x, d.w),
            DragAxis::Vertical => (d.y, d.h),
        };
        let span = if raw_span.is_finite() && raw_span > 0.0 {
            raw_span
        } else {
            self.fallback_span.max(1.0)
        };
        let usable = (span - 2.0 * self.inset).max(1.0);
        let raw_norm = if pos.is_finite() {
            ((pos - self.inset) / usable).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.reversed {
            1.0 - raw_norm
        } else {
            raw_norm
        }
    }

    /// Maps the current pointer position to `[min, max]` via [`Self::normalized`].
    pub fn value_from_pointer(&self, d: &Drag) -> f32 {
        let t = self.normalized(d);
        (self.min + t * (self.max - self.min)).clamp(self.min, self.max)
    }

    /// Steps an absolute-coordinate drag (`d.x / d.w`, e.g. sliders and color bars).
    ///
    /// On `Phase::Down`, snapshots `start_value` into `d.data` and `d.set_data_rect`.
    /// On `Phase::Up` with `d.cancelled()`, returns [`DragOutcome::Cancelled`] carrying the exact
    /// pre-drag `start_value`.
    pub fn step_absolute(&self, d: &mut Drag, start_value: f32) -> DragOutcome<f32> {
        let clamped_start = start_value.clamp(self.min, self.max);
        match d.phase {
            Phase::Down => {
                let raw_span = match self.axis {
                    DragAxis::Horizontal => d.w,
                    DragAxis::Vertical => d.h,
                };
                let span = if raw_span.is_finite() && raw_span > 0.0 {
                    raw_span
                } else {
                    self.fallback_span.max(1.0)
                };
                d.data = clamped_start;
                d.set_data_rect([clamped_start, self.min, self.max, span]);
                DragOutcome::Start(self.value_from_pointer(d))
            }
            Phase::Move => DragOutcome::Move(self.value_from_pointer(d)),
            Phase::Up => {
                let [saved_start, _, _, _] = d.data_rect();
                if d.cancelled() {
                    DragOutcome::Cancelled(saved_start)
                } else {
                    DragOutcome::Commit(self.value_from_pointer(d))
                }
            }
        }
    }

    /// Steps a delta-from-snapshot drag (`saved_start + delta_px / pixels_per_unit`, e.g.
    /// splitters where `pixels_per_unit = container_px`, or column widths where `pixels_per_unit = 1.0`).
    ///
    /// Never accumulates incremental per-frame deltas against live layout.
    pub fn step_delta(
        &self,
        d: &mut Drag,
        start_value: f32,
        pixels_per_unit: f32,
    ) -> DragOutcome<f32> {
        let clamped_start = start_value.clamp(self.min, self.max);
        match d.phase {
            Phase::Down => {
                let effective_scale = if pixels_per_unit.is_finite() && pixels_per_unit > 0.0 {
                    pixels_per_unit
                } else {
                    self.fallback_span.max(1.0)
                };
                d.data = clamped_start;
                d.set_data_rect([clamped_start, effective_scale, self.min, self.max]);
                DragOutcome::Start(clamped_start)
            }
            Phase::Move => DragOutcome::Move(self.delta_value(d)),
            Phase::Up => {
                let [saved_start, _, _, _] = d.data_rect();
                if d.cancelled() {
                    DragOutcome::Cancelled(saved_start)
                } else {
                    DragOutcome::Commit(self.delta_value(d))
                }
            }
        }
    }

    /// Steps a delta drag where `span_px` represents the entire `[min, max]` domain span.
    pub fn step_delta_domain(
        &self,
        d: &mut Drag,
        start_value: f32,
        span_px: f32,
    ) -> DragOutcome<f32> {
        let domain = (self.max - self.min).max(1e-6);
        let px_per_unit = if span_px.is_finite() && span_px > 0.0 {
            span_px / domain
        } else {
            self.fallback_span.max(1.0) / domain
        };
        self.step_delta(d, start_value, px_per_unit)
    }

    fn delta_value(&self, d: &Drag) -> f32 {
        let [saved_start, px_per_unit, lo, hi] = d.data_rect();
        let delta_px = match self.axis {
            DragAxis::Horizontal => d.dx,
            DragAxis::Vertical => d.dy,
        };
        let signed = if self.reversed { -delta_px } else { delta_px };
        let delta_units = if signed.is_finite() {
            signed / px_per_unit.max(1e-6)
        } else {
            0.0
        };
        (saved_start + delta_units).clamp(lo, hi)
    }

    /// Steps a 2-D normalized `[0.0, 1.0] × [0.0, 1.0]` drag (such as an SV color palette),
    /// snapshotting `start_xy` at `Phase::Down` and rolling back on `d.cancelled()`.
    pub fn step_2d(d: &mut Drag, start_xy: [f32; 2]) -> DragOutcome<[f32; 2]> {
        let sx = start_xy[0].clamp(0.0, 1.0);
        let sy = start_xy[1].clamp(0.0, 1.0);
        match d.phase {
            Phase::Down => {
                let w = if d.w.is_finite() && d.w > 0.0 { d.w } else { 1.0 };
                let h = if d.h.is_finite() && d.h > 0.0 { d.h } else { 1.0 };
                d.set_data_rect([sx, sy, w, h]);
                DragOutcome::Start(Self::normalized_xy(d))
            }
            Phase::Move => DragOutcome::Move(Self::normalized_xy(d)),
            Phase::Up => {
                let [saved_x, saved_y, _, _] = d.data_rect();
                if d.cancelled() {
                    DragOutcome::Cancelled([saved_x, saved_y])
                } else {
                    DragOutcome::Commit(Self::normalized_xy(d))
                }
            }
        }
    }

    /// Attaches a state-typed absolute-position drag handler onto `el`.
    pub fn bind_normalized<S: 'static>(
        self,
        el: El,
        read_start: impl Fn(&S) -> f32 + 'static,
        on_outcome: impl Fn(&mut S, DragOutcome<f32>, &mut Tx) + 'static,
    ) -> El {
        el.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
            let start = if d.phase == Phase::Down {
                read_start(s)
            } else {
                d.data
            };
            let outcome = self.step_absolute(d, start);
            on_outcome(s, outcome, tx);
        })
    }

    /// Attaches a state-typed delta-from-snapshot drag handler onto `el`.
    pub fn bind_delta<S: 'static>(
        self,
        el: El,
        read_start: impl Fn(&S) -> (f32, f32) + 'static,
        on_outcome: impl Fn(&mut S, DragOutcome<f32>, &mut Tx) + 'static,
    ) -> El {
        el.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
            let (start, span) = if d.phase == Phase::Down {
                read_start(s)
            } else {
                (d.data, self.fallback_span)
            };
            let outcome = self.step_delta(d, start, span);
            on_outcome(s, outcome, tx);
        })
    }

    /// Creates a type-erased [`DragHandler`] for component builders that store state in
    /// [`WidgetStore`](crate::store::WidgetStore) or erased lenses rather than concrete `S`.
    pub fn normalized_handler(
        self,
        read_start: impl Fn(rune::StateAccess<'_>) -> f32 + 'static,
        on_outcome: impl Fn(rune::StateAccess<'_>, DragOutcome<f32>, &mut Tx) + 'static,
    ) -> DragHandler {
        DragHandler::from_erased(move |mut s, d: &mut Drag, tx: &mut Tx| {
            let start = if d.phase == Phase::Down {
                read_start(s.reborrow())
            } else {
                d.data
            };
            let outcome = self.step_absolute(d, start);
            on_outcome(s, outcome, tx);
        })
    }
}

#[cfg(test)]
mod tests {
    use rune::{Color, Cx, Env, Key, KeyEvent, Runtime, col, el};
    use rune_headless::Dismiss;

    use super::*;

    #[test]
    fn normalized_coordinates_clamp_and_handle_zero_bounds() {
        let mut rt_state = 0.0_f32;
        fn view(_val: &f32, _: &mut Cx<f32>) -> El {
            let session = DragSession::horizontal().range(0.0, 100.0);
            let bar = session.bind_normalized(
                el().key("bar").size(200.0, 20.0).fill(Color::WHITE),
                |s: &f32| *s,
                |s: &mut f32, outcome, tx| {
                    *s = outcome.value();
                    tx.live_only();
                },
            );
            col().w_full().h_full().items_start().child(bar)
        }
        let mut rt = Runtime::new(rt_state, view, (240.0, 60.0), Env::new(true, 1.0));
        rt.frame(0.0);

        // Press at 25% (x=50 of 200) -> 25.0
        rt.pointer_down(50.0, 10.0);
        rt.frame(0.016);
        assert!((rt.state - 25.0).abs() < 0.01, "got {}", rt.state);

        // Drag far past right edge -> clamped to 100.0
        rt.pointer_move(280.0, 10.0);
        rt.frame(0.016);
        assert!((rt.state - 100.0).abs() < 0.01, "got {}", rt.state);

        // Drag far left of left edge -> clamped to 0.0
        rt.pointer_move(-30.0, 10.0);
        rt.frame(0.016);
        assert!((rt.state - 0.0).abs() < 0.01, "got {}", rt.state);

        // Release at 60% (x=120 of 200) -> 60.0
        rt.pointer_up(120.0, 10.0);
        rt.frame(0.016);
        assert!((rt.state - 60.0).abs() < 0.01, "got {}", rt.state);
        rt_state = rt.state;
        assert!((rt_state - 60.0).abs() < 0.01);
    }

    #[test]
    fn headless_drag_escape_rolls_back_without_dismissing_enclosing_popup() {
        struct PopupDragState {
            popup_open: bool,
            value: f32,
            last_cancelled: bool,
        }

        fn view(s: &PopupDragState, _: &mut Cx<PopupDragState>) -> El {
            let mut layers = Vec::new();
            if s.popup_open {
                let session = DragSession::horizontal().range(0.0, 100.0);
                let slider = session.bind_normalized(
                    el().key("popup-slider").size(200.0, 24.0).fill(Color::WHITE),
                    |st: &PopupDragState| st.value,
                    |st: &mut PopupDragState, outcome, _| {
                        st.last_cancelled = outcome.is_cancelled();
                        st.value = outcome.value();
                    },
                );
                let popup = el()
                    .key("popup-card")
                    .pin(Some(20.0), Some(20.0), None, None)
                    .size(220.0, 60.0)
                    .padding(10.0)
                    .child(slider);
                let mounted = Dismiss::non_modal("popup-scrim", |st: &mut PopupDragState| {
                    st.popup_open = false;
                })
                .mount(popup, &mut layers);
                layers.push(mounted);
            }
            col()
                .key("root")
                .size(300.0, 200.0)
                .child(el().key("base").size(300.0, 200.0))
                .children(layers)
        }

        let init = PopupDragState {
            popup_open: true,
            value: 30.0,
            last_cancelled: false,
        };
        let mut rt = Runtime::new(init, view, (300.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);

        let rect = rt.presented("popup-slider").unwrap().0;
        let cy = rect[1] + rect[3] * 0.5;
        let start_x = rect[0] + rect[2] * 0.30; // 30%
        let moved_x = rect[0] + rect[2] * 0.85; // 85%

        // Down -> Move -> value updates live
        rt.pointer_down(start_x, cy);
        rt.frame(0.016);
        rt.pointer_move(moved_x, cy);
        rt.frame(0.016);
        assert!((rt.state.value - 85.0).abs() < 1.0, "expected ~85, got {}", rt.state.value);
        assert!(rt.state.popup_open);

        // Escape cancels drag, restores exact 30.0 snapshot, and leaves popup open!
        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(rt.state.last_cancelled, "expected DragOutcome::Cancelled");
        assert!(
            (rt.state.value - 30.0).abs() < 0.001,
            "expected exact rollback to 30.0, got {}",
            rt.state.value
        );
        assert!(
            rt.state.popup_open,
            "Escape cancelling active drag must not dismiss enclosing popup"
        );

        // Pressing Escape a second time (now that drag is inactive) DOES dismiss the popup.
        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(!rt.state.popup_open);
    }

    #[test]
    fn delta_mode_tracks_zero_drift_and_cancels_on_escape() {
        struct SplitState {
            ratio: f32,
        }

        fn view(s: &SplitState, _: &mut Cx<SplitState>) -> El {
            let session = DragSession::horizontal().range(0.1, 0.9);
            let handle = session.bind_delta(
                el().key("split-handle").size(20.0, 100.0).fill(Color::WHITE),
                |st: &SplitState| (st.ratio, 400.0),
                |st: &mut SplitState, outcome, _| {
                    st.ratio = outcome.value();
                },
            );
            col()
                .key("split-root")
                .size(400.0, 100.0)
                .pl(s.ratio * 400.0 - 10.0)
                .child(handle)
        }

        let mut rt = Runtime::new(SplitState { ratio: 0.25 }, view, (400.0, 100.0), Env::new(true, 1.0));
        rt.frame(0.0);

        let hr = rt.presented("split-handle").unwrap().0;
        let hx = hr[0] + hr[2] * 0.5;
        let hy = hr[1] + hr[3] * 0.5;

        rt.pointer_down(hx, hy);
        rt.frame(0.016);
        // Move +100px out of 400px -> +0.25 -> 0.50 (even though handle moved!)
        rt.pointer_move(hx + 100.0, hy);
        rt.frame(0.016);
        assert!((rt.state.ratio - 0.50).abs() < 0.005, "got {}", rt.state.ratio);

        // Move another +40px (total +140px = +0.35 -> 0.60)
        rt.pointer_move(hx + 140.0, hy);
        rt.frame(0.016);
        assert!((rt.state.ratio - 0.60).abs() < 0.005, "got {}", rt.state.ratio);

        // Escape restores exact 0.25
        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!((rt.state.ratio - 0.25).abs() < 0.001, "got {}", rt.state.ratio);
    }

    #[test]
    fn step_2d_clamps_and_rolls_back_on_escape() {
        struct S2d {
            xy: [f32; 2],
        }
        fn view(_s: &S2d, _: &mut Cx<S2d>) -> El {
            let pad = el()
                .key("sv-pad")
                .size(100.0, 100.0)
                .fill(Color::WHITE)
                .on_drag(|st: &mut S2d, d: &mut Drag, _| {
                    st.xy = DragSession::step_2d(d, st.xy).value();
                });
            col().w_full().h_full().items_start().child(pad)
        }
        let mut rt = Runtime::new(S2d { xy: [0.2, 0.8] }, view, (150.0, 150.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.pointer_down(20.0, 80.0);
        rt.frame(0.016);
        rt.pointer_move(90.0, 10.0);
        rt.frame(0.016);
        assert!((rt.state.xy[0] - 0.9).abs() < 0.02);
        assert!((rt.state.xy[1] - 0.1).abs() < 0.02);

        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!((rt.state.xy[0] - 0.2).abs() < 0.001);
        assert!((rt.state.xy[1] - 0.8).abs() < 0.001);
    }
}
