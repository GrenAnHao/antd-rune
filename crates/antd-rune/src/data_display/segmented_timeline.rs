//! Ant Design `Segmented` (sizes, block, icon/icon-only, multi-line `Slot`, tooltip, disabled,
//! vertical, round shape, dynamic items, keyboard roving focus, `PartModifiers<SegmentedPart>`, uncontrolled)
//! and `Timeline` (colors, Left/Right/Alternate mode, pending, reverse, label column) (`Data Display`).

#[path = "segmented_parts.rs"]
mod segmented_parts;

pub use segmented_parts::SegmentedPart;

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Anim, Color, Cursor, El, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::types::ComponentSize;

use segmented_parts::make_segmented_key_handler;

#[derive(Clone, Default)]
struct SegmentedUiState {
    value: Option<String>,
    track_origin: Option<[f32; 2]>,
    item_rects: HashMap<String, [f32; 4]>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Segmented
// ─────────────────────────────────────────────────────────────────────────────

/// Corner geometry for `Segmented` (`Default` rounded rect or `Round` pill).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SegmentedShape {
    #[default]
    Default,
    Round,
}

#[derive(Clone)]
pub struct SegmentedOption {
    pub value: String,
    pub label: Slot,
    pub icon: Option<IconSource>,
    pub disabled: bool,
    pub tooltip: Option<String>,
}

impl SegmentedOption {
    /// Creates a segmented option from a value and plain text or custom [`Slot`].
    pub fn new(value: impl Into<String>, label: impl Into<Slot>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            tooltip: None,
        }
    }

    /// Icon-only option (`segmented/demo/icon-only.tsx`).
    pub fn icon_only(value: impl Into<String>, icon: impl Into<IconSource>) -> Self {
        Self {
            value: value.into(),
            label: Slot::text(""),
            icon: Some(icon.into()),
            disabled: false,
            tooltip: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a hover tooltip to this option (`segmented/demo/custom.tsx`).
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}

/// Pill-track `Segmented` switcher supporting horizontal/vertical orientation, round shape, block,
/// custom multi-line [`Slot`] items, dynamic add/remove, keyboard roving focus, whole-control or
/// per-item disabled state, `PartModifiers<SegmentedPart>`, and uncontrolled fallback.
pub struct Segmented {
    key: String,
    options: Vec<SegmentedOption>,
    value: String,
    block: bool,
    vertical: bool,
    disabled: bool,
    shape: SegmentedShape,
    size: Option<ComponentSize>,
    parts: PartModifiers<SegmentedPart>,
    on_change: Option<StrHandler>,
}

impl Segmented {
    pub fn new(key: impl Into<String>, options: Vec<SegmentedOption>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            options,
            value: value.into(),
            block: false,
            vertical: false,
            disabled: false,
            shape: SegmentedShape::Default,
            size: None,
            parts: PartModifiers::default(),
            on_change: None,
        }
    }

    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    /// Stacks options vertically (`segmented/demo/vertical.tsx`, official v5.21.0 `orientation="vertical"`).
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Disables the entire segmented control (`segmented/demo/disabled.tsx`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets pill capsule geometry (`SegmentedShape::Round`, official v5.24.0 `shape="round"`).
    pub fn shape(mut self, shape: SegmentedShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<SegmentedPart>`].
    pub fn parts(mut self, parts: PartModifiers<SegmentedPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let ui = store.get::<SegmentedUiState>(scope, &self.key);
        let mut cur_val = if self.on_change.is_some() {
            self.value.clone()
        } else {
            ui.as_ref()
                .and_then(|s| s.value.clone())
                .unwrap_or_else(|| self.value.clone())
        };
        if self.on_change.is_none()
            && !self.options.is_empty()
            && !self.options.iter().any(|o| o.value == cur_val)
        {
            if let Some(first) = self
                .options
                .iter()
                .find(|o| !self.disabled && !o.disabled)
                .or_else(|| self.options.first())
            {
                cur_val = first.value.clone();
            }
        }
        let valid_active = self.options.iter().any(|o| o.value == cur_val);
        let thumb_rect = if valid_active {
            ui.as_ref().and_then(|s| {
                let [tx, ty] = s.track_origin?;
                let [ix, iy, iw, ih] = *s.item_rects.get(&cur_val)?;
                if iw > 0.0 && ih > 0.0 {
                    Some([(ix - tx).max(0.0), (iy - ty).max(0.0), iw, ih])
                } else {
                    None
                }
            })
        } else {
            None
        };

        let size = self.size.unwrap_or(theme.component_size);
        let h = (theme.size_height(size) - 4.0).max(20.0);
        let has_custom_slot = self
            .options
            .iter()
            .any(|o| !matches!(o.label, Slot::Text(_)));
        let font = theme.size_font(size);
        let (base_track_r, base_item_r, px, icon_sz) = match size {
            ComponentSize::Small => (theme.border_radius_sm, theme.border_radius_xs, 7.0, 12.0),
            ComponentSize::Middle => (theme.border_radius, theme.border_radius_sm, 11.0, 14.0),
            ComponentSize::Large => (theme.border_radius_lg, theme.border_radius, 11.0, 16.0),
        };
        let (track_r, item_r) = match self.shape {
            SegmentedShape::Round if !self.vertical => (999.0, 999.0),
            _ => (base_track_r, base_item_r),
        };

        let k_track = self.key.clone();
        let st_track = store.clone();
        let sc_track = scope.to_owned();
        let track_motion = theme.motion;
        let mut track = if self.vertical { col() } else { row() }
            .key(self.key.clone())
            .role("radiogroup")
            .label("Segmented options")
            .padding(2.0)
            .gap(2.0)
            .radius(track_r)
            .fill(theme.color_fill_tertiary)
            .on_layout_any(move |rect, tx| {
                let mut changed = false;
                let mut had_origin = false;
                st_track.update(&sc_track, &k_track, SegmentedUiState::default, |st| {
                    had_origin = st.track_origin.is_some();
                    let diff = st
                        .track_origin
                        .is_none_or(|[ox, oy]| (ox - rect[0]).abs() > 0.5 || (oy - rect[1]).abs() > 0.5);
                    if diff {
                        st.track_origin = Some([rect[0], rect[1]]);
                    }
                    changed = diff;
                });
                if changed {
                    if had_origin && track_motion {
                        tx.animated();
                    } else {
                        tx.instant();
                    }
                } else {
                    tx.live_only();
                }
            });
        if self.block && !self.vertical {
            track = track.w_full();
        } else {
            track = track.w_fit();
        }
        if let Some([lx, ly, lw, lh]) = thumb_rect {
            let mut thumb = el()
                .key(format!("{}/thumb", self.key))
                .absolute(lx, ly)
                .w(lw)
                .h(lh)
                .radius(item_r)
                .fill(theme.color_bg_elevated)
                .frame_motion(if theme.motion {
                    crate::motion::slide_anim(theme)
                } else {
                    Anim::INSTANT
                })
                .inert();
            thumb = theme.apply_shadow(thumb, &theme.box_shadow_tertiary);
            if theme.motion {
                thumb = thumb.animated_changes();
            } else {
                thumb = thumb.instant_changes();
            }
            thumb = self.parts.apply_part(SegmentedPart::Thumb, thumb, theme);
            track = track.child(thumb);
        }

        let enabled_vals: Vec<String> = self
            .options
            .iter()
            .filter(|o| !(self.disabled || o.disabled))
            .map(|o| o.value.clone())
            .collect();

        for opt in self.options {
            let item_disabled = self.disabled || opt.disabled;
            let active = opt.value == cur_val;
            let fg = if item_disabled {
                theme.color_text_disabled
            } else if active {
                theme.color_text
            } else {
                theme.color_text_secondary
            };
            let plain_lbl = opt.label.search_text().unwrap_or("");
            let is_text_slot = matches!(opt.label, Slot::Text(_));
            let is_icon_only = is_text_slot && plain_lbl.is_empty() && opt.icon.is_some();

            let k_seg_item = self.key.clone();
            let v_seg_item = opt.value.clone();
            let cur_val_snap = cur_val.clone();
            let st_item = store.clone();
            let sc_item = scope.to_owned();
            let mut item = row()
                .key(format!("{}/{}", self.key, opt.value))
                .role("radio")
                .label(if plain_lbl.trim().is_empty() {
                    opt.value.clone()
                } else {
                    plain_lbl.to_owned()
                })
                .checked(active)
                .px(if is_icon_only { (h - icon_sz) * 0.5 } else { px })
                .gap(if is_icon_only { 0.0 } else { 6.0 })
                .center()
                .radius(item_r)
                .fill(if active && thumb_rect.is_none() {
                    theme.color_bg_elevated
                } else {
                    Color::TRANSPARENT
                })
                .focusable(!item_disabled)
                .keyboard_focus_only()
                .on_layout_any(move |rect, tx| {
                    let mut changed = false;
                    let mut had_active = false;
                    st_item.update(&sc_item, &k_seg_item, SegmentedUiState::default, |st| {
                        had_active = st.item_rects.contains_key(&cur_val_snap)
                            && st.track_origin.is_some();
                        let prev = st.item_rects.get(&v_seg_item).copied();
                        let diff = prev.is_none_or(|p| {
                            (p[0] - rect[0]).abs() > 0.5
                                || (p[1] - rect[1]).abs() > 0.5
                                || (p[2] - rect[2]).abs() > 0.5
                                || (p[3] - rect[3]).abs() > 0.5
                        });
                        if diff {
                            st.item_rects.insert(v_seg_item.clone(), rect);
                        }
                        changed = diff;
                    });
                    if changed {
                        if had_active && track_motion {
                            tx.animated();
                        } else {
                            tx.instant();
                        }
                    } else {
                        tx.live_only();
                    }
                });
            if has_custom_slot {
                item = item.h_fit().min_h(h).py(4.0);
            } else {
                item = item.h(h);
            }
            if let Some(ref tip) = opt.tooltip {
                item = item.help(tip.clone());
            }
            if self.block && !self.vertical {
                item = item.grow(1.0).min_w(0.0);
            } else if self.vertical {
                item = item.w_full();
            }
            if active && thumb_rect.is_none() {
                item = theme.apply_shadow(item, &theme.box_shadow_tertiary);
            } else if !active && !item_disabled {
                item = item.hover_group_pointer().hover_fill(theme.color_fill_secondary);
            }
            if let Some(ic) = opt.icon {
                let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
                if !active && !item_disabled {
                    ic_b = ic_b.group_color(theme.color_text);
                }
                let ic_el = self
                    .parts
                    .apply_part(SegmentedPart::Icon, ic_b.build(cx), theme);
                item = item.child(ic_el);
            }
            if !is_icon_only {
                let block_mode = self.block && !self.vertical;
                let lbl_el = opt.label.render_text_with(cx, |txt, _| {
                    let mut t = text(txt).font(font).color(fg);
                    if !active && !item_disabled {
                        t = t.group_color(theme.color_text);
                    }
                    if block_mode {
                        t = t.truncate();
                    }
                    t
                });
                let lbl_el = self
                    .parts
                    .apply_part(SegmentedPart::Label, lbl_el, theme);
                item = item.child(lbl_el);
            }

            if item_disabled {
                item = item.disabled(true).cursor(Cursor::NotAllowed);
            } else {
                item = item.cursor(Cursor::Pointer);
                let val = opt.value.clone();
                if let Some(cb) = self.on_change.clone() {
                    item = item.on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, &val, tx)));
                } else {
                    let seg_k = self.key.clone();
                    let st_press = store.clone();
                    let sc_press = scope.to_owned();
                    item = item.on_press(rune::TxHandler::from_erased(move |_, _| {
                        st_press.update(&sc_press, &seg_k, SegmentedUiState::default, |st| {
                            st.value = Some(val.clone());
                        });
                    }));
                }
                item = item.on_key_handler(make_segmented_key_handler(
                    self.key.clone(),
                    opt.value.clone(),
                    enabled_vals.clone(),
                    self.vertical,
                    store.clone(),
                    scope.to_owned(),
                    self.on_change.clone(),
                ));
            }
            item = self.parts.apply_part(SegmentedPart::Item, item, theme);
            track = track.child(item);
        }
        track = self.parts.apply_part(SegmentedPart::Track, track, theme);
        let track = self.parts.apply_part(SegmentedPart::Root, track, theme);
        self.parts.apply_root(track, theme)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Timeline
// ─────────────────────────────────────────────────────────────────────────────

#[path = "timeline.rs"]
pub mod timeline;
pub use timeline::{
    Timeline, TimelineColor, TimelineItem, TimelineMode, TimelineOrientation, TimelinePart,
    TimelineTitleSpan, TimelineVariant,
};
