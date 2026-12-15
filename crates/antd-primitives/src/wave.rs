//! Official Ant Design click `<Wave />` pulse halo (`components/_util/wave/`).
//!
//! Renders an expanding hollow rounded-rect ring (`0 -> 6px` spread, `0.4s` ease-out-circ
//! `cubic-bezier(0.08, 0.82, 0.17, 1)`, fading opacity smoothly to `0`) strictly outside the
//! control's border using Rune's GPU `ShadowSequence` + `.shadow_outside()`.
//!
//! Active wave generations are tracked per window/app instance inside [`WidgetStore`] (zero
//! `thread_local!`) and expire automatically after [`WAVE_TTL`] or frame-epoch garbage collection.

use std::time::{Duration, Instant};

use rune::{Color, Easing, El, Shadow, ShadowBeat, ShadowSequence, el};

use crate::context::UiCtx;
use crate::store::WidgetStore;

const WAVE_TTL: Duration = Duration::from_millis(800);

#[derive(Clone, Copy, Debug)]
struct WaveEntry {
    seq: u64,
    started: Instant,
}

/// Triggers a fresh Ant Design wave pulse for `wave_key` in the root (`""`) scope of `store`
/// (monotonically bumps generation so rapid clicks replay from `t = 0` immediately).
pub fn trigger(store: &WidgetStore, wave_key: &str) {
    trigger_scoped(store, "", wave_key);
}

/// Triggers a fresh Ant Design wave pulse for `(scope, wave_key)` inside `store`.
pub fn trigger_scoped(store: &WidgetStore, scope: &str, wave_key: &str) {
    trigger_at(store, scope, wave_key, Instant::now());
}

/// Triggers a fresh Ant Design wave pulse for `wave_key` in `cx.scope()` of `cx.store()`.
pub fn trigger_ctx(cx: &UiCtx, wave_key: &str) {
    trigger_scoped(cx.store(), cx.scope(), wave_key);
}

fn trigger_at(store: &WidgetStore, scope: &str, wave_key: &str, started: Instant) {
    store.update(
        scope,
        wave_key,
        || WaveEntry { seq: 0, started },
        |entry| {
            entry.seq = entry.seq.wrapping_add(1).max(1);
            entry.started = started;
        },
    );
}

/// Returns the active GPU wave overlay element for `wave_key` in `cx.scope()` if a click occurred
/// within [`WAVE_TTL`] and `cx.theme().motion` is enabled; otherwise `None` (preventing phantom
/// replays when revisiting a page).
///
/// `border_sides` is `[top, right, bottom, left]` in points so the wave sits flush with the outer
/// border edge (matching Ant Design `WaveEffect.tsx` `-borderLeftWidth / -borderTopWidth`).
pub fn overlay(
    cx: &UiCtx,
    wave_key: &str,
    color: Color,
    corners: [f32; 4],
    border_sides: [f32; 4],
) -> Option<El> {
    let theme = cx.theme();
    if !theme.motion || color.a <= 0.0 {
        return None;
    }
    let entry = cx.store().get::<WaveEntry>(cx.scope(), wave_key)?;
    if entry.seq == 0 || entry.started.elapsed() > WAVE_TTL {
        cx.store().remove::<WaveEntry>(cx.scope(), wave_key);
        return None;
    }
    let seq = entry.seq;

    // Smooth outward-diffusing Ant Design `<Wave />` halo:
    // Both `spread` (0 -> 5px) and Gaussian `blur` (1 -> 13.5px) expand monotonically along an
    // ease-out curve while alpha dissolves smoothly to 0 by 0.68s — no razor-sharp border edge
    // and no frozen plateau. `.shadow_outside()` punches out the button's exact rounded rect so
    // the soft diffused mist radiates strictly outside the border.
    const WAVE_FRAMES: [ShadowBeat; 6] = [
        ShadowBeat::new(0.00).spread(0.0).blur(1.0).alpha(1.00),
        ShadowBeat::new(0.06)
            .spread(1.6)
            .blur(3.4)
            .alpha(0.80)
            .easing(Easing::EASE_OUT),
        ShadowBeat::new(0.16)
            .spread(3.0)
            .blur(6.4)
            .alpha(0.50)
            .easing(Easing::EASE_OUT),
        ShadowBeat::new(0.30)
            .spread(4.0)
            .blur(9.4)
            .alpha(0.22)
            .easing(Easing::EASE_OUT),
        ShadowBeat::new(0.48)
            .spread(4.6)
            .blur(11.8)
            .alpha(0.06)
            .easing(Easing::EASE_OUT),
        ShadowBeat::new(0.68)
            .spread(5.0)
            .blur(13.5)
            .alpha(0.00)
            .easing(Easing::EASE_OUT),
    ];
    let [bt, br, bb, bl] = border_sides.map(|v| if v > 0.0 { -v } else { 0.0 });
    let base_alpha = if theme.dark { 0.36 } else { 0.44 };

    Some(
        el()
            .key(format!("{wave_key}/wave-{seq}"))
            .inert()
            .a11y_hidden()
            .pin(Some(bl), Some(bt), Some(br), Some(bb))
            .corners(corners)
            .shadow_outside()
            .box_shadow(Shadow {
                x: 0.0,
                y: 0.0,
                blur: 1.0,
                spread: 0.0,
                color: color.alpha(base_alpha),
                inset: false,
            })
            .shadow_sequence(ShadowSequence::new(&WAVE_FRAMES)),
    )
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Runtime};

    use super::*;
    use crate::host::HeadlessHost;
    use antd_tokens::locale::AntLocale;
    use crate::store::DEFAULT_GRACE_EPOCHS;
    use antd_tokens::theme::{AntTheme, ConfigProvider};

    fn render_wave_keys(cx: &UiCtx, wave_key: &str) -> Vec<String> {
        struct WaveViewState {
            cx: UiCtx,
            wave_key: String,
        }
        fn view(st: &WaveViewState, _: &mut Cx<WaveViewState>) -> El {
            let child = overlay(
                &st.cx,
                &st.wave_key,
                st.cx.theme().primary.base,
                [6.0; 4],
                [1.0; 4],
            );
            el().size(120.0, 48.0).children(child)
        }
        let mut rt = Runtime::new(
            WaveViewState {
                cx: cx.clone(),
                wave_key: wave_key.to_owned(),
            },
            view,
            (160.0, 80.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.elements().into_iter().filter_map(|e| e.key).collect()
    }

    #[test]
    fn wave_state_is_store_isolated_ttl_bounded_and_gc_reclaimed() {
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
            store_b,
            Rc::new(HeadlessHost::new()),
        );

        assert!(overlay(&cx_a, "btn-1", cx_a.theme().primary.base, [6.0; 4], [1.0; 4]).is_none());

        trigger(cx_a.store(), "btn-1");
        assert!(render_wave_keys(&cx_a, "btn-1").contains(&"btn-1/wave-1".to_owned()));
        assert!(overlay(&cx_b, "btn-1", cx_b.theme().primary.base, [6.0; 4], [1.0; 4]).is_none());

        // Scoped sub-context isolation under the same store.
        let scoped = cx_a.with_scope("card");
        assert!(overlay(&scoped, "btn-1", scoped.theme().primary.base, [6.0; 4], [1.0; 4]).is_none());
        trigger_ctx(&scoped, "btn-1");
        assert!(render_wave_keys(&scoped, "btn-1").contains(&"btn-1/wave-1".to_owned()));

        // Rapid re-trigger monotonically increments generation.
        trigger_ctx(&cx_a, "btn-1");
        assert!(render_wave_keys(&cx_a, "btn-1").contains(&"btn-1/wave-2".to_owned()));

        // Reduced motion suppresses wave rendering.
        let no_motion = cx_a.with_theme(ConfigProvider::new().motion(false).resolve());
        assert!(
            overlay(&no_motion, "btn-1", no_motion.theme().primary.base, [6.0; 4], [1.0; 4])
                .is_none()
        );

        // Expired entries past WAVE_TTL are evicted cleanly.
        if let Some(stale) = Instant::now().checked_sub(WAVE_TTL + Duration::from_millis(50)) {
            trigger_at(cx_a.store(), "stale-scope", "btn-stale", stale);
            let cx_stale = cx_a.with_scope("stale-scope");
            assert!(
                overlay(&cx_stale, "btn-stale", cx_stale.theme().primary.base, [6.0; 4], [1.0; 4])
                    .is_none()
            );
            assert!(store_a.get::<WaveEntry>("stale-scope", "btn-stale").is_none());
        }

        // Unmounted wave entries are reclaimed after DEFAULT_GRACE_EPOCHS.
        for _ in 0..=DEFAULT_GRACE_EPOCHS + 1 {
            store_a.finish_frame();
        }
        assert_eq!(store_a.active_entry_count(), 0);
    }
}
