//! Ant Design `Switch` toggle (`Data Entry`) with 0.2s ease-in-out handle & inner-label glide,
//! click `<Wave />` diffused halo, text & icon children, loading spinner, sizes, and uncontrolled fallback.

use rune::{Anim, Cursor, Curve, Easing, El, Shadow, Spring, Tx, TxHandler, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::{ComponentSize, hex, rgba};

#[derive(Clone, Copy)]
struct SwitchUiState(bool);

/// Ant Design `Switch` toggle with 0.2s ease-in-out handle & label glide, diffused `<Wave />`
/// click halo, text/icon children, loading spinner, and official `Middle` / `Small` sizes.
pub struct Switch {
    key: String,
    checked: bool,
    disabled: bool,
    loading: bool,
    small: Option<bool>,
    wave: bool,
    checked_text: Option<String>,
    unchecked_text: Option<String>,
    checked_icon: Option<IconSource>,
    unchecked_icon: Option<IconSource>,
    label: Option<String>,
    has_handler: bool,
    press_handlers: Vec<TxHandler>,
}

impl Switch {
    pub fn new(key: impl Into<String>, checked: bool) -> Self {
        Self {
            key: key.into(),
            checked,
            disabled: false,
            loading: false,
            small: None,
            wave: true,
            checked_text: None,
            unchecked_text: None,
            checked_icon: None,
            unchecked_icon: None,
            label: None,
            has_handler: false,
            press_handlers: Vec::new(),
        }
    }

    pub fn small(mut self, small: bool) -> Self {
        self.small = Some(small);
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.small = Some(size == ComponentSize::Small);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Enables or disables the official Ant Design click wave pulse halo (default `true`).
    pub fn wave(mut self, enabled: bool) -> Self {
        self.wave = enabled;
        self
    }

    pub fn checked_children(mut self, label: impl Into<String>) -> Self {
        self.checked_text = Some(label.into());
        self
    }

    pub fn unchecked_children(mut self, label: impl Into<String>) -> Self {
        self.unchecked_text = Some(label.into());
        self
    }

    pub fn checked_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.checked_icon = Some(icon.into());
        self
    }

    pub fn unchecked_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.unchecked_icon = Some(icon.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.has_handler = true;
        self.press_handlers.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.has_handler = true;
        self.press_handlers.push(TxHandler::new(f));
        self
    }

    /// Fires when clicking an interactive `Switch` without disabling uncontrolled toggling.
    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press_handlers.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        let is_small = self
            .small
            .unwrap_or_else(|| cx.field_size() == Some(ComponentSize::Small));
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let cur_checked = if self.has_handler {
            self.checked
        } else {
            store
                .get::<SwitchUiState>(scope, &self.key)
                .map(|s| s.0)
                .unwrap_or(self.checked)
        };

        let pad = 2.0;
        let (min_w, h, knob_sz, inner_min, inner_max, icon_sz, loading_icon_sz): (
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = if is_small {
            (28.0, 16.0, 12.0, 6.0, 18.0, 10.0, 9.0)
        } else {
            (44.0, 22.0, 18.0, 9.0, 24.0, 12.0, theme.font_size)
        };

        let switch_anim: Anim = if theme.motion {
            Curve::tween(0.2, Easing::EASE_IN_OUT).into()
        } else {
            Anim::INSTANT
        };
        let track_spring = if theme.motion { rune::tok::motion::SNAPPY } else { Spring::NONE };

        let interactive = !self.disabled && !self.loading;
        let track_bg = if cur_checked {
            theme.primary.base
        } else {
            theme.color_text_quaternary
        };
        let hover_bg = if cur_checked {
            theme.primary.hover
        } else {
            theme.color_text_tertiary
        };

        let mut track = el()
            .key(self.key.clone())
            .role("switch")
            .checked(cur_checked)
            .w_fit()
            .min_w(min_w)
            .h(h)
            .radius(h * 0.5)
            .fill(track_bg)
            .motion(track_spring)
            .focusable(interactive)
            .keyboard_focus_only()
            .focus_ring(3.0, 1.0, theme.primary.border);

        if theme.motion {
            track = track.animated_changes();
        }
        if let Some(lbl) = self.label {
            track = track.label(lbl);
        }

        let has_inner = self.checked_text.is_some()
            || self.checked_icon.is_some()
            || self.unchecked_text.is_some()
            || self.unchecked_icon.is_some();
        if has_inner {
            let inner_font = rune::TextStyle::new(theme.font_size_sm, 400.0).lh(h);
            let build_slot = |txt: Option<String>, ic: Option<IconSource>| -> El {
                let mut slot = row().h(h).gap(4.0).center().shrink_by(0.0);
                if let Some(glyph) = ic {
                    slot = slot.child(
                        AntIcon::new(glyph)
                            .size(icon_sz)
                            .color(theme.color_text_light_solid)
                            .build(cx),
                    );
                }
                if let Some(lbl) = txt {
                    slot = slot.child(text(lbl).font(inner_font).color(theme.color_text_light_solid));
                }
                slot
            };

            let slide_dx = min_w;
            let checked_slot = build_slot(self.checked_text, self.checked_icon)
                .key(format!("{}/inner-checked", self.key))
                .offset(if cur_checked { 0.0 } else { -slide_dx }, 0.0)
                .opacity(if cur_checked { 1.0 } else { 0.0 })
                .offset_motion(switch_anim.clone())
                .opacity_motion(switch_anim.clone())
                .frame_motion(switch_anim.clone());
            let unchecked_slot = build_slot(self.unchecked_text, self.unchecked_icon)
                .key(format!("{}/inner-unchecked", self.key))
                .offset(if cur_checked { slide_dx } else { 0.0 }, -h)
                .opacity(if cur_checked { 0.0 } else { 1.0 })
                .offset_motion(switch_anim.clone())
                .opacity_motion(switch_anim.clone())
                .frame_motion(switch_anim.clone());

            let (pl, pr) = if cur_checked {
                (inner_min, inner_max)
            } else {
                (inner_max, inner_min)
            };
            let inner_clip = col()
                .key(format!("{}/inner", self.key))
                .inert()
                .min_w(min_w)
                .h(h)
                .pl(pl)
                .pr(pr)
                .items_center()
                .clip_rounded(h * 0.5)
                .frame_motion(switch_anim.clone())
                .child(checked_slot)
                .child(unchecked_slot);
            track = track.child(inner_clip);
        }

        let mut knob = el()
            .key(format!("{}/knob", self.key))
            .inert()
            .w(knob_sz)
            .h(knob_sz)
            .radius(knob_sz * 0.5)
            .fill(theme.color_text_light_solid)
            .center()
            .frame_motion(switch_anim);
        knob = if cur_checked {
            knob.pin(None, Some(pad), Some(pad), None)
        } else {
            knob.pin(Some(pad), Some(pad), None, None)
        };
        if interactive {
            knob = knob.box_shadow(Shadow {
                y: 2.0,
                blur: 4.0,
                color: rgba(0, 35, 11, 0.20),
                ..Shadow::default()
            });
        }
        if self.loading {
            let ring_c = if cur_checked {
                theme.primary.base
            } else {
                rgba(0, 0, 0, 0.65)
            };
            knob = knob.child(
                AntIcon::new(&crate::icons::LOADING)
                    .size(loading_icon_sz)
                    .color(ring_c)
                    .spin(true)
                    .build(cx),
            );
        }
        track = track.child(knob);

        let wave_enabled = self.wave && interactive && theme.motion;
        if wave_enabled {
            let wave_color = if cur_checked {
                theme.primary.base
            } else {
                hex(0x8C8C8C)
            };
            if let Some(wave_el) = crate::wave::overlay(cx, &self.key, wave_color, [h * 0.5; 4], [0.0; 4]) {
                track = track.child(wave_el);
            }
        }

        if interactive {
            let wave_key = self.key;
            let has_handler = self.has_handler;
            let handlers = self.press_handlers;
            let store = store.clone();
            let scope = scope.to_owned();
            track = track
                .hover_fill(hover_bg)
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    if wave_enabled {
                        crate::wave::trigger_scoped(&store, &scope, &wave_key);
                    }
                    if !has_handler {
                        store.set(&scope, &wave_key, SwitchUiState(!cur_checked));
                    }
                    for h in &handlers {
                        h.call(s.reborrow(), tx);
                    }
                }));
        } else {
            track = track.opacity(0.65).cursor(Cursor::NotAllowed).disabled(true);
        }

        track
    }
}
