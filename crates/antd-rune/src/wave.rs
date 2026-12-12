//! Official Ant Design click `<Wave />` pulse halo (`components/_util/wave/`).
//!
//! Renders an expanding hollow rounded-rect ring (`0 -> 6px` spread, `0.4s` ease-out-circ
//! `cubic-bezier(0.08, 0.82, 0.17, 1)`, fading opacity smoothly to `0`) strictly outside the
//! control's border using Rune's GPU `ShadowSequence` + `.shadow_outside()`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use rune::{Color, Easing, El, Shadow, ShadowBeat, ShadowSequence, el};

const WAVE_TTL: Duration = Duration::from_millis(800);

thread_local! {
    static WAVE_EVENTS: RefCell<HashMap<String, (u64, Instant)>> = RefCell::new(HashMap::new());
}

/// Triggers a fresh Ant Design wave pulse for `wave_key` (monotonically bumps generation so rapid
/// clicks replay from `t = 0` immediately).
pub fn trigger(wave_key: &str) {
    let now = Instant::now();
    WAVE_EVENTS.with(|map| {
        let mut m = map.borrow_mut();
        if m.len() > 64 {
            m.retain(|_, (_, ts)| now.saturating_duration_since(*ts) <= WAVE_TTL);
        }
        let entry = m.entry(wave_key.to_owned()).or_insert((0, now));
        entry.0 = entry.0.wrapping_add(1).max(1);
        entry.1 = now;
    });
}

/// Clears tracked wave generations (useful for isolated unit/integration tests).
pub fn clear_all() {
    WAVE_EVENTS.with(|map| map.borrow_mut().clear());
}

/// Returns the active GPU wave overlay element for `wave_key` if a click occurred recently and
/// motion is enabled; otherwise `None` (preventing phantom replays when revisiting a page).
///
/// `border_sides` is `[top, right, bottom, left]` in points so the wave sits flush with the outer
/// border edge (matching Ant Design `WaveEffect.tsx` `-borderLeftWidth / -borderTopWidth`).
pub fn overlay(
    wave_key: &str,
    color: Color,
    corners: [f32; 4],
    border_sides: [f32; 4],
    dark: bool,
    motion: bool,
) -> Option<El> {
    if !motion || color.a <= 0.0 {
        return None;
    }
    let seq = WAVE_EVENTS.with(|map| {
        let mut m = map.borrow_mut();
        let (seq, started) = *m.get(wave_key)?;
        if started.elapsed() > WAVE_TTL {
            m.remove(wave_key);
            return None;
        }
        Some(seq)
    })?;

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
    let base_alpha = if dark { 0.36 } else { 0.44 };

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
