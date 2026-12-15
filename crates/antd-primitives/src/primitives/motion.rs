//! Fixed-topology motion primitives, directional overlay transitions, and `WidgetStore`-backed
//! picker unfold synchronization for `antd-rune` components and custom widgets.

use std::time::Duration;

use rune::{
    Anim, Curve, Easing, Edge, El, Transition, Tween, Vec2, col,
};

use crate::context::UiCtx;
use crate::drawer::DrawerPlacement;
use crate::store::WidgetStore;
use antd_tokens::theme::AntTheme;
use antd_tokens::types::Placement;

/// Fast-out, slow-in sliding duration (`~240ms`) for ink bars, thumbs, and progress rails.
pub const SLIDE_DURATION: f32 = 0.24;

/// Smooth deceleration curve (`cubic-bezier(0.22, 1.0, 0.36, 1.0)`) with zero overshoot.
pub const SLIDE_EASING: Easing = Easing::cubic(0.22, 1.0, 0.36, 1.0);

/// Official Ant Design v6 `motionDurationMid` (`0.20s`) for floating popups and hover states.
pub const POPUP_SLIDE_DURATION: f32 = 0.20;

/// Exit duration (`0.15s`) for floating popups so dismissals clear crisply without lingering.
pub const POPUP_EXIT_DURATION: f32 = 0.15;

/// Official Ant Design v6 `motionEaseOutQuint` (`cubic-bezier(0.23, 1, 0.32, 1)`) for enter curves.
pub const EASE_OUT_QUINT: Easing = Easing::cubic(0.23, 1.0, 0.32, 1.0);

/// Official Ant Design v6 `motionEaseInQuint` (`cubic-bezier(0.755, 0.05, 0.855, 0.06)`) for exit curves.
pub const EASE_IN_QUINT: Easing = Easing::cubic(0.755, 0.05, 0.855, 0.06);

/// Enter duration (`0.20s`) for modal backdrops and centered dialog cards.
pub const MODAL_ENTER_DURATION: f32 = 0.20;

/// Exit duration (`0.15s`) for modal backdrops and centered dialog cards.
pub const MODAL_EXIT_DURATION: f32 = 0.15;

/// Enter duration (`0.24s`) for edge-docked drawer panels and backdrops.
pub const DRAWER_ENTER_DURATION: f32 = 0.24;

/// Exit duration (`0.20s`) for edge-docked drawer panels and backdrops.
pub const DRAWER_EXIT_DURATION: f32 = 0.20;

/// Smooth collapse/expand duration (`0.22s`) for inline fixed-topology disclosure boxes.
pub const DISCLOSURE_DURATION: f32 = 0.22;

/// Official Ant Design v6 `motionDurationSlow` (`0.30s`) for `RangePicker` active bar slide.
pub const RANGE_BAR_DURATION: f32 = 0.30;

/// Angle (`acos(0.8)`) for pure vertical `scaleY(0.8 -> 1.0)` enter under orthographic perspective.
pub const PICKER_ENTER_ROTATE_X: f32 = 0.643_501_1;

/// Duration (ms) for `PICKER_ENTER_ROTATE_X` tween so `cos(theta)` unfolds monotonically to `1.0`.
pub const PICKER_ENTER_SCALE_Y_MS: u64 = 120;

const ORTHO_PERSPECTIVE_PT: f32 = 1.0e15;

#[derive(Clone, Default)]
struct PickerOpenMotionState {
    was_open: bool,
    enter_tween: Option<Tween<f32>>,
}

/// Edge from which a `Drawer` slides into view.
///
/// Accepts [`DrawerPlacement`], [`rune::Side`], [`rune::Edge`], or [`Placement`] via [`From`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerEdge {
    Leading,
    #[default]
    Trailing,
    Top,
    Bottom,
}

impl DrawerEdge {
    /// Converts this drawer edge to Rune's [`rune::Edge`].
    pub const fn to_edge(self) -> Edge {
        match self {
            Self::Leading => Edge::Leading,
            Self::Trailing => Edge::Trailing,
            Self::Top => Edge::Top,
            Self::Bottom => Edge::Bottom,
        }
    }
}

impl From<DrawerPlacement> for DrawerEdge {
    fn from(value: DrawerPlacement) -> Self {
        match value {
            DrawerPlacement::Left => Self::Leading,
            DrawerPlacement::Right => Self::Trailing,
            DrawerPlacement::Top => Self::Top,
            DrawerPlacement::Bottom => Self::Bottom,
        }
    }
}

impl From<rune::Side> for DrawerEdge {
    fn from(value: rune::Side) -> Self {
        match value {
            rune::Side::Left => Self::Leading,
            rune::Side::Right => Self::Trailing,
            rune::Side::Top => Self::Top,
            rune::Side::Bottom => Self::Bottom,
        }
    }
}

impl From<Edge> for DrawerEdge {
    fn from(value: Edge) -> Self {
        match value {
            Edge::Leading => Self::Leading,
            Edge::Trailing => Self::Trailing,
            Edge::Top => Self::Top,
            Edge::Bottom => Self::Bottom,
        }
    }
}

impl From<Placement> for DrawerEdge {
    fn from(value: Placement) -> Self {
        match value {
            Placement::Left | Placement::LeftTop | Placement::LeftBottom => Self::Leading,
            Placement::Right | Placement::RightTop | Placement::RightBottom => Self::Trailing,
            Placement::Top | Placement::TopLeft | Placement::TopRight => Self::Top,
            Placement::Bottom | Placement::BottomLeft | Placement::BottomRight => Self::Bottom,
        }
    }
}

/// Coordinated enter/exit presence transitions for a `Modal` scrim and centered dialog card.
///
/// When `theme.motion == true`, both scrim and dialog keep exit retention until their fades/scales
/// settle; when `theme.motion == false`, both collapse to [`Transition::none()`] and [`Anim::INSTANT`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModalTransition {
    /// Backdrop scrim presence transition (`Transition::opacity()` or `Transition::none()`).
    pub scrim: Transition,
    /// Centered dialog presence transition (`scale(0.95) + opacity` or `Transition::none()`).
    pub dialog: Transition,
    /// Enter curve applied via `.transition_motion(enter, exit)`.
    pub enter_motion: Anim,
    /// Exit curve applied via `.transition_motion(enter, exit)`.
    pub exit_motion: Anim,
}

impl ModalTransition {
    /// Applies the scrim fade transition and motion curves onto `scrim_el`.
    pub fn apply_scrim(&self, scrim_el: El) -> El {
        scrim_el
            .transition(self.scrim)
            .transition_motion(self.enter_motion, self.exit_motion)
    }

    /// Applies the centered dialog scale+fade transition and motion curves onto `dialog_el`.
    pub fn apply_dialog(&self, dialog_el: El) -> El {
        dialog_el
            .origin(0.5, 0.5)
            .transition(self.dialog)
            .transition_motion(self.enter_motion, self.exit_motion)
    }

    /// Applies both scrim and dialog transitions as `(scrim, dialog)`.
    pub fn apply(&self, scrim_el: El, dialog_el: El) -> (El, El) {
        (self.apply_scrim(scrim_el), self.apply_dialog(dialog_el))
    }
}

/// Coordinated enter/exit presence transitions for a `Drawer` scrim and edge-sliding panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerTransition {
    /// Backdrop scrim presence transition (`Transition::opacity()` or `Transition::none()`).
    pub scrim: Transition,
    /// Edge-sliding panel transition (`move_edge(slide_edge).fade_last(0.05)` or `Transition::none()`).
    pub panel: Transition,
    /// Resolved Rune edge corresponding to the drawer placement.
    pub slide_edge: Edge,
    /// Enter curve applied via `.transition_motion(enter, exit)`.
    pub enter_motion: Anim,
    /// Exit curve applied via `.transition_motion(enter, exit)`.
    pub exit_motion: Anim,
}

impl DrawerTransition {
    /// Applies the scrim fade transition and motion curves onto `scrim_el`.
    pub fn apply_scrim(&self, scrim_el: El) -> El {
        scrim_el
            .transition(self.scrim)
            .transition_motion(self.enter_motion, self.exit_motion)
    }

    /// Applies the edge-slide panel transition and motion curves onto `panel_el`.
    pub fn apply_panel(&self, panel_el: El) -> El {
        panel_el
            .transition(self.panel)
            .transition_motion(self.enter_motion, self.exit_motion)
    }

    /// Applies both scrim and panel transitions as `(scrim, panel)`.
    pub fn apply(&self, scrim_el: El, panel_el: El) -> (El, El) {
        (self.apply_scrim(scrim_el), self.apply_panel(panel_el))
    }
}

/// Unified fixed-topology motion primitives for popups, modals, drawers, inline disclosures,
/// sliding indicators, and `WidgetStore`-backed picker open animations.
pub struct MotionPrimitives;

impl MotionPrimitives {
    /// Returns the `(origin [ax, ay], directional_offset [ox, oy])` pair for any of the
    /// 12 Ant Design popup placements so scale and travel originate from the trigger edge.
    pub const fn popup_origin_and_offset(placement: Placement) -> ([f32; 2], [f32; 2]) {
        match placement {
            Placement::Top => ([0.5, 1.0], [0.0, 4.0]),
            Placement::TopLeft => ([0.0, 1.0], [0.0, 4.0]),
            Placement::TopRight => ([1.0, 1.0], [0.0, 4.0]),
            Placement::Bottom => ([0.5, 0.0], [0.0, -4.0]),
            Placement::BottomLeft => ([0.0, 0.0], [0.0, -4.0]),
            Placement::BottomRight => ([1.0, 0.0], [0.0, -4.0]),
            Placement::Left => ([1.0, 0.5], [4.0, 0.0]),
            Placement::LeftTop => ([1.0, 0.0], [4.0, 0.0]),
            Placement::LeftBottom => ([1.0, 1.0], [4.0, 0.0]),
            Placement::Right => ([0.0, 0.5], [-4.0, 0.0]),
            Placement::RightTop => ([0.0, 0.0], [-4.0, 0.0]),
            Placement::RightBottom => ([0.0, 1.0], [-4.0, 0.0]),
        }
    }

    /// Applies a 12-placement directional scale + offset + opacity enter/exit transition to `el`,
    /// collapsing to [`Transition::none()`] when `theme.motion == false`.
    pub fn popup_transition(el: El, placement: Placement, theme: &AntTheme) -> El {
        if !theme.motion {
            return el
                .transition(Transition::none())
                .transition_motion(Anim::INSTANT, Anim::INSTANT);
        }
        let ([ax, ay], [ox, oy]) = Self::popup_origin_and_offset(placement);
        let tr = Transition::scale_anchor(0.95, Vec2::new(ax, ay))
            .combined(Transition::offset(ox, oy))
            .combined(Transition::opacity());
        el.origin(ax, ay)
            .transition(tr)
            .transition_motion(
                Curve::tween(POPUP_SLIDE_DURATION, EASE_OUT_QUINT),
                Curve::tween(POPUP_EXIT_DURATION, EASE_IN_QUINT),
            )
    }

    /// Returns coordinated scrim and centered dialog enter/exit transitions respecting `theme.motion`.
    pub fn modal_transition(theme: &AntTheme) -> ModalTransition {
        if !theme.motion {
            return ModalTransition {
                scrim: Transition::none(),
                dialog: Transition::none(),
                enter_motion: Anim::INSTANT,
                exit_motion: Anim::INSTANT,
            };
        }
        ModalTransition {
            scrim: Transition::opacity(),
            dialog: Transition::scale(0.95).combined(Transition::opacity()),
            enter_motion: Curve::tween(MODAL_ENTER_DURATION, EASE_OUT_QUINT).into(),
            exit_motion: Curve::tween(MODAL_EXIT_DURATION, EASE_IN_QUINT).into(),
        }
    }

    /// Returns coordinated scrim and edge-sliding panel enter/exit transitions for a `Drawer`,
    /// respecting `theme.motion`.
    pub fn drawer_transition(
        placement: impl Into<DrawerEdge>,
        theme: &AntTheme,
    ) -> DrawerTransition {
        let slide_edge = placement.into().to_edge();
        if !theme.motion {
            return DrawerTransition {
                scrim: Transition::none(),
                panel: Transition::none(),
                slide_edge,
                enter_motion: Anim::INSTANT,
                exit_motion: Anim::INSTANT,
            };
        }
        DrawerTransition {
            scrim: Transition::opacity(),
            panel: Transition::move_edge(slide_edge).fade_last(0.05),
            slide_edge,
            enter_motion: Curve::tween(DRAWER_ENTER_DURATION, EASE_OUT_QUINT).into(),
            exit_motion: Curve::tween(DRAWER_EXIT_DURATION, EASE_IN_QUINT).into(),
        }
    }

    /// Wraps `content` in a fixed-topology collapse/expand container with dual-axis clipping
    /// (`.clip_soft(0.0)`) and local `.animated_changes()` motion opt-in even inside an ancestor's
    /// `.instant_changes()` (such as [`crate::AntApp`]).
    ///
    /// - Keeps identical tree depth across `open == true` and `open == false` so focus and internal
    ///   state stay intact while animating monotonically without overshoot.
    /// - Keeps the inner content wrapper at natural height with `.shrink_by(0.0)` and
    ///   `.frame_motion(Anim::INSTANT)` so text never re-wraps or bounces while the outer bounds clip.
    /// - Marks collapsed state `.inert()` and `.a11y_hidden()` so closed controls cannot receive
    ///   pointer hits or focus.
    /// - When `theme.motion == false`, sets `.instant_changes()`, `Anim::INSTANT`, and
    ///   `Transition::none()` for zero-duration instant collapse/expand.
    pub fn animated_disclosure_box(content: El, open: bool, theme: &AntTheme) -> El {
        let inner = col()
            .w_full()
            .h_fit()
            .shrink_by(0.0)
            .frame_motion(Anim::INSTANT)
            .child(content);
        let mut outer = col()
            .w_full()
            .clip_soft(0.0)
            .opacity(if open { 1.0 } else { 0.0 })
            .transition(Transition::none())
            .child(inner);
        if open {
            outer = outer.h_fit();
        } else {
            outer = outer.h(0.0).inert().a11y_hidden();
        }
        if theme.motion {
            let frame_anim = Curve::tween_proportional(DISCLOSURE_DURATION, SLIDE_EASING);
            let opacity_anim = Curve::tween_proportional(DISCLOSURE_DURATION, EASE_OUT_QUINT);
            outer
                .animated_changes()
                .frame_motion(frame_anim)
                .opacity_motion(opacity_anim)
        } else {
            outer
                .instant_changes()
                .frame_motion(Anim::INSTANT)
                .opacity_motion(Anim::INSTANT)
        }
    }

    /// Returns the zero-overshoot sliding [`Anim`] for navigation/selection indicators (`Tabs`,
    /// `Steps`, `Segmented`, `Menu`), using [`Curve::tween_proportional`] when `theme.motion` is
    /// enabled and [`Anim::INSTANT`] otherwise.
    pub fn slide_anim(theme: &AntTheme) -> Anim {
        if theme.motion {
            Curve::tween_proportional(SLIDE_DURATION, SLIDE_EASING)
        } else {
            Anim::INSTANT
        }
    }

    /// Horizontal sliding curve for `RangePicker`'s active Start/End bar (`0.30s`, `ease-out`).
    pub fn range_bar_anim(theme: &AntTheme) -> Anim {
        if theme.motion {
            Curve::tween_proportional(RANGE_BAR_DURATION, Easing::EASE_OUT)
        } else {
            Anim::INSTANT
        }
    }

    /// Hover/focus transition curve (`0.20s`, `ease-out`) respecting `theme.motion`.
    pub fn hover_anim(theme: &AntTheme) -> Anim {
        if theme.motion {
            Curve::tween(POPUP_SLIDE_DURATION, Easing::EASE_OUT).into()
        } else {
            Anim::INSTANT
        }
    }

    /// Tracks closed -> open transitions in [`UiCtx::store()`] (zero `thread_local!`) so each
    /// picker popup opening plays one vertical-only unfold tween (`scaleY(0.8 -> 1.0)`), while
    /// initial-open fixtures mount settled at rest.
    pub fn sync_picker_open_motion(
        cx: &UiCtx,
        key: &str,
        is_open: bool,
    ) -> Option<Tween<f32>> {
        Self::sync_picker_open_motion_in_store(
            cx.store(),
            cx.scope(),
            key,
            is_open,
            cx.theme().motion,
        )
    }

    /// Store-explicit variant of [`Self::sync_picker_open_motion`] for callers managing a
    /// [`WidgetStore`] directly.
    pub fn sync_picker_open_motion_in_store(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        is_open: bool,
        motion: bool,
    ) -> Option<Tween<f32>> {
        if let Some(prev) = store.get::<PickerOpenMotionState>(scope, key) {
            let next = if !is_open {
                PickerOpenMotionState {
                    was_open: false,
                    enter_tween: None,
                }
            } else if !prev.was_open {
                PickerOpenMotionState {
                    was_open: true,
                    enter_tween: motion.then(|| {
                        Tween::linear(
                            PICKER_ENTER_ROTATE_X,
                            0.0,
                            Duration::from_millis(PICKER_ENTER_SCALE_Y_MS),
                        )
                    }),
                }
            } else {
                PickerOpenMotionState {
                    was_open: true,
                    enter_tween: if motion { prev.enter_tween } else { None },
                }
            };
            let ret = next.enter_tween.clone();
            store.set(scope, key, next);
            ret
        } else {
            // First-seen open mounts at rest (matches Rune `Mount::Initial` for initial-open fixtures).
            store.set(
                scope,
                key,
                PickerOpenMotionState {
                    was_open: is_open,
                    enter_tween: None,
                },
            );
            None
        }
    }

    /// Applies Ant Design `ant-slide-up` / `ant-slide-down` vertical unfold + reveal exit
    /// transition onto a picker popup element, respecting `theme.motion`.
    pub fn apply_picker_slide_transition(
        mut el: El,
        placement: Placement,
        theme: &AntTheme,
        enter_tween: Option<&Tween<f32>>,
    ) -> El {
        if !theme.motion {
            return el
                .transition(Transition::none())
                .transition_motion(Anim::INSTANT, Anim::INSTANT);
        }
        let (ax, ay, exit_edge) = match placement {
            Placement::BottomLeft | Placement::Bottom => (0.0, 0.0, Edge::Top),
            Placement::BottomRight => (1.0, 0.0, Edge::Top),
            Placement::TopLeft | Placement::Top => (0.0, 1.0, Edge::Bottom),
            Placement::TopRight => (1.0, 1.0, Edge::Bottom),
            _ => (0.5, 0.0, Edge::Top),
        };
        let enter_tr = Transition::opacity();
        let exit_tr = Transition::reveal(exit_edge).combined(Transition::opacity());
        el = el
            .origin(ax, ay)
            .transition(Transition::asymmetric(enter_tr, exit_tr))
            .transition_motion(
                Curve::tween(POPUP_SLIDE_DURATION, EASE_OUT_QUINT),
                Curve::tween(POPUP_SLIDE_DURATION, EASE_IN_QUINT),
            );
        if let Some(tw) = enter_tween {
            el = el.perspective(ORTHO_PERSPECTIVE_PT).live_rotate_x(tw);
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Runtime, col, el, text};

    use super::*;
    use crate::app_root::{AntApp, configure_cx};
    use crate::host::HeadlessHost;
    use antd_tokens::locale::AntLocale;
    use antd_tokens::theme::ConfigProvider;

    fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<rune::ElementInfo> {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
    }

    #[test]
    fn slide_anim_and_all_twelve_popup_placements_respect_motion_token() {
        let motion_on = ConfigProvider::new().motion(true).resolve();
        let motion_off = ConfigProvider::new().motion(false).resolve();

        assert_ne!(MotionPrimitives::slide_anim(&motion_on), Anim::INSTANT);
        assert_eq!(MotionPrimitives::slide_anim(&motion_off), Anim::INSTANT);
        assert_ne!(MotionPrimitives::range_bar_anim(&motion_on), Anim::INSTANT);
        assert_eq!(MotionPrimitives::range_bar_anim(&motion_off), Anim::INSTANT);
        assert_ne!(MotionPrimitives::hover_anim(&motion_on), Anim::INSTANT);
        assert_eq!(MotionPrimitives::hover_anim(&motion_off), Anim::INSTANT);

        let placements = [
            Placement::Top,
            Placement::TopLeft,
            Placement::TopRight,
            Placement::Bottom,
            Placement::BottomLeft,
            Placement::BottomRight,
            Placement::Left,
            Placement::LeftTop,
            Placement::LeftBottom,
            Placement::Right,
            Placement::RightTop,
            Placement::RightBottom,
        ];
        for pl in placements {
            let (origin, offset) = MotionPrimitives::popup_origin_and_offset(pl);
            assert!(origin[0] >= 0.0 && origin[0] <= 1.0);
            assert!(origin[1] >= 0.0 && origin[1] <= 1.0);
            assert!(offset[0] != 0.0 || offset[1] != 0.0);

            let _on_el = MotionPrimitives::popup_transition(el().size(120.0, 48.0), pl, &motion_on);
            let _off_el =
                MotionPrimitives::popup_transition(el().size(120.0, 48.0), pl, &motion_off);
        }

        let modal_on = MotionPrimitives::modal_transition(&motion_on);
        let modal_off = MotionPrimitives::modal_transition(&motion_off);
        assert_ne!(modal_on.scrim, Transition::none());
        assert_ne!(modal_on.dialog, Transition::none());
        assert_eq!(modal_off.scrim, Transition::none());
        assert_eq!(modal_off.dialog, Transition::none());
        assert_eq!(modal_off.enter_motion, Anim::INSTANT);
        assert_eq!(modal_off.exit_motion, Anim::INSTANT);

        for edge in [
            DrawerPlacement::Left,
            DrawerPlacement::Right,
            DrawerPlacement::Top,
            DrawerPlacement::Bottom,
        ] {
            let dr_on = MotionPrimitives::drawer_transition(edge, &motion_on);
            let dr_off = MotionPrimitives::drawer_transition(edge, &motion_off);
            assert_ne!(dr_on.scrim, Transition::none());
            assert_ne!(dr_on.panel, Transition::none());
            assert_eq!(dr_off.scrim, Transition::none());
            assert_eq!(dr_off.panel, Transition::none());
        }
    }

    #[test]
    fn runtime_disclosure_box_animates_inside_instant_changes_and_snaps_without_motion() {
        struct State {
            open: bool,
            motion: bool,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(s.motion).resolve();
            configure_cx(cx, &theme);
            let panel = el()
                .key("disc-content")
                .w(240.0)
                .h(80.0)
                .fill(theme.color_bg_container)
                .child(text("Disclosure body").key("disc-text"));
            let disc = MotionPrimitives::animated_disclosure_box(panel, s.open, &theme)
                .key("disc-box");
            let body = col()
                .key("outer-body")
                .w(300.0)
                .padding(16.0)
                .child(disc)
                .child(el().key("below-sibling").w(240.0).h(24.0));
            let ui_cx = UiCtx::standalone(&theme);
            AntApp::new(body).build(&ui_cx)
        }

        // 1. motion = true: smoothly expands from 0 -> 80 inside AntApp's `.instant_changes()`
        let mut rt = Runtime::new(
            State {
                open: false,
                motion: true,
            },
            view,
            (400.0, 300.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        let closed_box = find_el(&rt, "disc-box").expect("disclosure box mounted while closed");
        assert!(closed_box.rect[3] <= 0.5, "collapsed height must start at 0");
        assert_eq!(closed_box.opacity, 0.0);
        // Fixed topology: inner content stays mounted inside the clipped box.
        assert!(find_el(&rt, "disc-content").is_some());

        rt.update(|s, tx| {
            s.open = true;
            tx.animated();
        });
        rt.frame(0.016);
        rt.frame(0.04);
        let mid_box = find_el(&rt, "disc-box").expect("mid-expand box");
        let mid_h = rt.presented("disc-box").map_or(mid_box.rect[3], |p| p.0[3]);
        assert!(
            mid_h > 5.0 && mid_h < 78.0,
            "disclosure box must smoothly expand inside instant_changes, got mid_h={mid_h}"
        );
        assert!(mid_box.opacity > 0.05 && mid_box.opacity < 0.99);

        let mut max_h = mid_h;
        let mut still_animating = true;
        for _ in 0..30 {
            still_animating = rt.frame(0.02);
            let h = rt.presented("disc-box").map_or(0.0, |p| p.0[3]);
            max_h = max_h.max(h);
        }
        let end_h = rt.presented("disc-box").expect("settled box").0[3];
        assert!((end_h - 80.0).abs() <= 1.0, "expected settled height 80, got {end_h}");
        assert!(max_h <= end_h + 0.5, "disclosure must not overshoot: max={max_h}, end={end_h}");
        assert!(!still_animating, "disclosure must settle to 0-FPS idle");

        // 2. motion = false: snaps from 0 -> 80 in 1 frame with zero animation frames.
        let mut rt_off = Runtime::new(
            State {
                open: false,
                motion: false,
            },
            view,
            (400.0, 300.0),
            Env::new(true, 1.0),
        );
        rt_off.frame(0.0);
        assert!(rt_off.presented("disc-box").expect("closed").0[3] <= 0.5);
        rt_off.update(|s, tx| {
            s.open = true;
            tx.animated();
        });
        let anim_off = rt_off.frame(0.016);
        let snap_h = rt_off.presented("disc-box").expect("snapped").0[3];
        assert!((snap_h - 80.0).abs() <= 0.5, "motion=false must snap height immediately, got {snap_h}");
        assert!(!anim_off, "motion=false disclosure must not keep animating");
    }

    #[test]
    fn runtime_modal_and_drawer_transitions_respect_motion_retention() {
        struct State {
            modal_open: bool,
            drawer_open: bool,
            motion: bool,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(s.motion).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::standalone(&theme);
            if s.modal_open {
                let tr = MotionPrimitives::modal_transition(&theme);
                let scrim = tr.apply_scrim(
                    el().key("m-scrim")
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .fill(theme.color_bg_mask),
                );
                let dialog = tr.apply_dialog(
                    el().key("m-dialog")
                        .size(200.0, 120.0)
                        .fill(theme.color_bg_elevated),
                );
                ui_cx.push_modal(scrim.center().child(dialog));
            }
            if s.drawer_open {
                let tr = MotionPrimitives::drawer_transition(DrawerPlacement::Right, &theme);
                let scrim = tr.apply_scrim(
                    el().key("d-scrim")
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .fill(theme.color_bg_mask),
                );
                let panel = tr.apply_panel(
                    el().key("d-panel")
                        .w(160.0)
                        .h_full()
                        .pin(None, Some(0.0), Some(0.0), Some(0.0))
                        .fill(theme.color_bg_elevated),
                );
                ui_cx.push_modal(scrim.child(panel));
            }
            AntApp::new(el().key("root").w_full().h_full()).build(&ui_cx)
        }

        // motion = true retains exiting nodes briefly while fading/sliding out.
        let mut rt = Runtime::new(
            State {
                modal_open: true,
                drawer_open: true,
                motion: true,
            },
            view,
            (500.0, 400.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(find_el(&rt, "m-dialog").is_some());
        assert!(find_el(&rt, "d-panel").is_some());

        rt.update(|s, tx| {
            s.modal_open = false;
            s.drawer_open = false;
            tx.animated();
        });
        rt.frame(0.016);
        let exiting_modal = find_el(&rt, "m-dialog").expect("exiting modal retained mid-exit");
        let exiting_drawer = find_el(&rt, "d-panel").expect("exiting drawer retained mid-exit");
        assert!(exiting_modal.exiting);
        assert!(exiting_drawer.exiting);

        for _ in 0..25 {
            rt.frame(0.02);
        }
        assert!(find_el(&rt, "m-dialog").is_none());
        assert!(find_el(&rt, "d-panel").is_none());

        // motion = false unmounts immediately with zero visible linger.
        let mut rt_off = Runtime::new(
            State {
                modal_open: true,
                drawer_open: true,
                motion: false,
            },
            view,
            (500.0, 400.0),
            Env::new(true, 1.0),
        );
        rt_off.frame(0.0);
        rt_off.update(|s, tx| {
            s.modal_open = false;
            s.drawer_open = false;
            tx.animated();
        });
        rt_off.frame(0.016);
        assert!(find_el(&rt_off, "m-dialog").is_none_or(|e| e.opacity == 0.0));
        assert!(find_el(&rt_off, "d-panel").is_none_or(|e| e.opacity == 0.0));
        rt_off.frame(0.016);
        assert!(find_el(&rt_off, "m-dialog").is_none());
        assert!(find_el(&rt_off, "d-panel").is_none());
    }

    #[test]
    fn sync_picker_open_motion_is_store_backed_isolated_and_reclaimed() {
        let store_a = WidgetStore::new();
        let store_b = WidgetStore::new();
        let cx_a = UiCtx::new(
            AntTheme::light(),
            AntLocale::en_us(),
            store_a.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let cx_b = UiCtx::new(
            AntTheme::light(),
            AntLocale::en_us(),
            store_b.clone(),
            Rc::new(HeadlessHost::new()),
        );

        // Initial-open mounts settled (returns None), initial-closed returns None.
        assert!(MotionPrimitives::sync_picker_open_motion(&cx_a, "dp-init-open", true).is_none());
        assert!(MotionPrimitives::sync_picker_open_motion(&cx_a, "dp-1", false).is_none());

        // Closed -> open on cx_a emits unfold tween without affecting cx_b with identical key.
        assert!(MotionPrimitives::sync_picker_open_motion(&cx_a, "dp-1", true).is_some());
        assert!(MotionPrimitives::sync_picker_open_motion(&cx_b, "dp-1", false).is_none());

        // Reduced motion clears enter tween.
        let cx_no_motion = cx_a.with_theme(ConfigProvider::new().motion(false).resolve());
        assert!(MotionPrimitives::sync_picker_open_motion(&cx_no_motion, "dp-1", true).is_none());

        // Epoch GC reclaims entries once no longer accessed past grace window.
        for _ in 0..=crate::store::DEFAULT_GRACE_EPOCHS + 1 {
            store_a.finish_frame();
        }
        assert_eq!(store_a.active_entry_count(), 0);
    }
}
