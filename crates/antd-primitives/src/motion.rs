//! Unified sliding-curve and picker transition helpers for `antd-rune` indicators and popups.
//!
//! All state-backed motion synchronization (`sync_picker_open_motion`) delegates to
//! [`crate::primitives::motion::MotionPrimitives`] and [`WidgetStore`] (zero `thread_local!`).

use crate::context::UiCtx;
use crate::primitives::motion::MotionPrimitives;
use crate::store::WidgetStore;
use antd_tokens::theme::AntTheme;

pub use crate::primitives::motion::{
    EASE_IN_QUINT, EASE_OUT_QUINT, PICKER_ENTER_ROTATE_X, PICKER_ENTER_SCALE_Y_MS,
    POPUP_SLIDE_DURATION, RANGE_BAR_DURATION, SLIDE_DURATION, SLIDE_EASING,
};

/// Returns the sliding [`rune::Anim`] for navigation/selection indicators, respecting `theme.motion`.
///
/// Uses [`rune::Curve::tween_proportional`] so mid-flight reversals replace the running segment
/// cleanly from its current pose without backward dip or bounce.
pub fn slide_anim(theme: &AntTheme) -> rune::Anim {
    MotionPrimitives::slide_anim(theme)
}

/// Horizontal sliding curve for `RangePicker`'s active Start/End bar (`0.30s`, `ease-out`).
pub fn range_bar_anim(theme: &AntTheme) -> rune::Anim {
    MotionPrimitives::range_bar_anim(theme)
}

/// Hover/focus transition curve (`0.20s`, `ease-out`) for picker triggers and clear/suffix fades.
pub fn picker_hover_anim(theme: &AntTheme) -> rune::Anim {
    MotionPrimitives::hover_anim(theme)
}

/// Tracks closed -> open transitions in `cx.store()` (zero `thread_local!`) so each open plays
/// one vertical-only unfold tween (`scaleY(0.8 -> 1.0)`).
pub fn sync_picker_open_motion(
    cx: &UiCtx,
    key: &str,
    is_open: bool,
) -> Option<rune::Tween<f32>> {
    MotionPrimitives::sync_picker_open_motion(cx, key, is_open)
}

/// Store-explicit variant of [`sync_picker_open_motion`] for callers managing a [`WidgetStore`]
/// directly.
pub fn sync_picker_open_motion_in_store(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    is_open: bool,
    motion: bool,
) -> Option<rune::Tween<f32>> {
    MotionPrimitives::sync_picker_open_motion_in_store(store, scope, key, is_open, motion)
}

/// Applies Ant Design `ant-slide-up` / `ant-slide-down`: vertical-only `scaleY(0.8 -> 1.0)` enter
/// + vertical curtain exit, respecting `theme.motion`.
pub fn apply_picker_slide_transition(
    el: rune::El,
    placement: antd_tokens::types::Placement,
    theme: &AntTheme,
    enter_tween: Option<&rune::Tween<f32>>,
) -> rune::El {
    MotionPrimitives::apply_picker_slide_transition(el, placement, theme, enter_tween)
}

#[cfg(test)]
mod tests {
    use rune::{Anim, Cx, El, Env, Runtime, el};

    use super::*;
    use antd_tokens::theme::ConfigProvider;
    use antd_tokens::types::Placement;

    #[test]
    fn motion_helpers_respect_theme_motion_and_store_isolation() {
        let on = ConfigProvider::new().motion(true).resolve();
        let off = ConfigProvider::new().motion(false).resolve();

        assert_ne!(slide_anim(&on), Anim::INSTANT);
        assert_eq!(slide_anim(&off), Anim::INSTANT);
        assert_ne!(range_bar_anim(&on), Anim::INSTANT);
        assert_eq!(range_bar_anim(&off), Anim::INSTANT);
        assert_ne!(picker_hover_anim(&on), Anim::INSTANT);
        assert_eq!(picker_hover_anim(&off), Anim::INSTANT);

        let cx = UiCtx::standalone(&on);
        assert!(sync_picker_open_motion(&cx, "dp", false).is_none());
        let tween = sync_picker_open_motion(&cx, "dp", true);
        assert!(tween.is_some());

        let store = WidgetStore::new();
        assert!(sync_picker_open_motion_in_store(&store, "s", "k", false, true).is_none());
        assert!(sync_picker_open_motion_in_store(&store, "s", "k", true, true).is_some());

        struct PickerMotionState {
            open: bool,
            motion: bool,
            store: WidgetStore,
        }
        fn view(st: &PickerMotionState, _: &mut Cx<PickerMotionState>) -> El {
            let theme = ConfigProvider::new().motion(st.motion).resolve();
            let ui_cx = UiCtx::new(
                theme.clone(),
                antd_tokens::locale::AntLocale::en_us(),
                st.store.clone(),
                std::rc::Rc::new(crate::host::HeadlessHost::new()),
            );
            let tw = sync_picker_open_motion(&ui_cx, "dp-rt", st.open);
            let child = st.open.then(|| {
                apply_picker_slide_transition(
                    el().key("dp-pop").size(120.0, 80.0),
                    Placement::BottomLeft,
                    &theme,
                    tw.as_ref(),
                )
            });
            el().size(200.0, 160.0).children(child)
        }

        let mut rt_on = Runtime::new(
            PickerMotionState {
                open: true,
                motion: true,
                store: WidgetStore::new(),
            },
            view,
            (200.0, 160.0),
            Env::new(true, 1.0),
        );
        rt_on.frame(0.0);
        rt_on.update(|st, tx| {
            st.open = false;
            tx.animated();
        });
        rt_on.frame(0.016);
        let exiting = rt_on
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("dp-pop"))
            .expect("motion=true retains exiting popup");
        assert!(exiting.exiting);

        let mut rt_off = Runtime::new(
            PickerMotionState {
                open: true,
                motion: false,
                store: WidgetStore::new(),
            },
            view,
            (200.0, 160.0),
            Env::new(true, 1.0),
        );
        rt_off.frame(0.0);
        rt_off.update(|st, tx| {
            st.open = false;
            tx.animated();
        });
        rt_off.frame(0.016);
        assert!(
            rt_off
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("dp-pop"))
                .is_none_or(|e| e.opacity == 0.0)
        );
    }
}
