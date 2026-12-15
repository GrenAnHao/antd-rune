//! Unified sliding-curve timing helpers for `antd-rune` active/navigation indicators.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use crate::theme::AntTheme;

/// Fast-out, slow-in sliding duration (~240ms) for ink bars, thumbs, and progress rails.
pub const SLIDE_DURATION: f32 = 0.24;

/// Smooth deceleration curve (`cubic-bezier(0.22, 1.0, 0.36, 1.0)`) with zero overshoot.
pub const SLIDE_EASING: rune::Easing = rune::Easing::cubic(0.22, 1.0, 0.36, 1.0);

/// Returns the sliding [`rune::Anim`] for navigation/selection indicators, respecting `theme.motion`.
///
/// Uses [`rune::Curve::tween_proportional`] so mid-flight reversals replace the running segment
/// cleanly from its current pose without backward dip or bounce.
pub fn slide_anim(theme: &AntTheme) -> rune::Anim {
    if theme.motion {
        rune::Curve::tween_proportional(SLIDE_DURATION, SLIDE_EASING)
    } else {
        rune::Anim::INSTANT
    }
}

/// Official Ant Design v6 `motionDurationMid` (0.20s) for picker popups and hover states.
pub const POPUP_SLIDE_DURATION: f32 = 0.20;

/// Official Ant Design v6 `motionEaseOutQuint` (`cubic-bezier(0.23, 1, 0.32, 1)`) for popup enter.
pub const EASE_OUT_QUINT: rune::Easing = rune::Easing::cubic(0.23, 1.0, 0.32, 1.0);

/// Official Ant Design v6 `motionEaseInQuint` (`cubic-bezier(0.755, 0.05, 0.855, 0.06)`) for popup exit.
pub const EASE_IN_QUINT: rune::Easing = rune::Easing::cubic(0.755, 0.05, 0.855, 0.06);

/// Angle (`acos(0.8)`) for pure vertical `scaleY(0.8 -> 1.0)` enter under orthographic perspective.
pub const PICKER_ENTER_ROTATE_X: f32 = 0.643_501_1;

/// Duration (ms) for `PICKER_ENTER_ROTATE_X` tween so `cos(theta)` unfolds monotonically to `1.0`.
pub const PICKER_ENTER_SCALE_Y_MS: u64 = 120;

const ORTHO_PERSPECTIVE_PT: f32 = 1.0e15;

#[derive(Clone, Default)]
struct PickerOpenMotion {
    was_open: bool,
    enter_tween: Option<rune::Tween<f32>>,
}

thread_local! {
    static PICKER_OPEN_MOTION: RefCell<HashMap<String, PickerOpenMotion>> =
        RefCell::new(HashMap::new());
}

pub(crate) fn clear_picker_motion_cache() {
    PICKER_OPEN_MOTION.with(|m| m.borrow_mut().clear());
}

/// Tracks closed -> open transitions per picker key so each open plays one vertical-only unfold tween.
pub(crate) fn sync_picker_open_motion(
    key: &str,
    is_open: bool,
    motion: bool,
) -> Option<rune::Tween<f32>> {
    PICKER_OPEN_MOTION.with(|m| {
        let mut map = m.borrow_mut();
        let Some(entry) = map.get_mut(key) else {
            // First-seen open mounts at rest (matches Rune `Mount::Initial` for initial-open fixtures).
            map.insert(
                key.to_owned(),
                PickerOpenMotion {
                    was_open: is_open,
                    enter_tween: None,
                },
            );
            return None;
        };
        if !is_open {
            entry.was_open = false;
            entry.enter_tween = None;
            return None;
        }
        if !entry.was_open {
            entry.was_open = true;
            entry.enter_tween = motion.then(|| {
                rune::Tween::linear(
                    PICKER_ENTER_ROTATE_X,
                    0.0,
                    Duration::from_millis(PICKER_ENTER_SCALE_Y_MS),
                )
            });
        } else if !motion {
            entry.enter_tween = None;
        }
        entry.enter_tween.clone()
    })
}

/// Official Ant Design v6 `motionDurationSlow` (0.30s) for `RangePicker` active bar slide.
pub const RANGE_BAR_DURATION: f32 = 0.30;

/// Horizontal sliding curve for `RangePicker`'s active Start/End bar (`0.30s`, `ease-out`).
pub fn range_bar_anim(theme: &AntTheme) -> rune::Anim {
    if theme.motion {
        rune::Curve::tween_proportional(RANGE_BAR_DURATION, rune::Easing::EASE_OUT)
    } else {
        rune::Anim::INSTANT
    }
}

/// Hover/focus transition curve (`0.20s`, `ease-out`) for picker triggers and clear/suffix fades.
pub fn picker_hover_anim(theme: &AntTheme) -> rune::Anim {
    if theme.motion {
        rune::Curve::tween(POPUP_SLIDE_DURATION, rune::Easing::EASE_OUT).into()
    } else {
        rune::Anim::INSTANT
    }
}

/// Applies Ant Design `ant-slide-up` / `ant-slide-down`: vertical-only `scaleY(0.8 -> 1.0)` enter + vertical curtain exit.
pub fn apply_picker_slide_transition(
    mut el: rune::El,
    placement: crate::types::Placement,
    theme: &AntTheme,
    enter_tween: Option<&rune::Tween<f32>>,
) -> rune::El {
    if !theme.motion {
        return el.transition(rune::Transition::none());
    }
    let (ax, ay, exit_edge) = match placement {
        crate::types::Placement::BottomLeft | crate::types::Placement::Bottom => (0.0, 0.0, rune::Edge::Top),
        crate::types::Placement::BottomRight => (1.0, 0.0, rune::Edge::Top),
        crate::types::Placement::TopLeft | crate::types::Placement::Top => (0.0, 1.0, rune::Edge::Bottom),
        crate::types::Placement::TopRight => (1.0, 1.0, rune::Edge::Bottom),
        _ => (0.5, 0.0, rune::Edge::Top),
    };
    let enter_tr = rune::Transition::opacity();
    let exit_tr = rune::Transition::reveal(exit_edge).combined(rune::Transition::opacity());
    el = el
        .origin(ax, ay)
        .transition(rune::Transition::asymmetric(enter_tr, exit_tr))
        .transition_motion(
            rune::Curve::tween(POPUP_SLIDE_DURATION, EASE_OUT_QUINT),
            rune::Curve::tween(POPUP_SLIDE_DURATION, EASE_IN_QUINT),
        );
    if let Some(tw) = enter_tween {
        el = el.perspective(ORTHO_PERSPECTIVE_PT).live_rotate_x(tw);
    }
    el
}
