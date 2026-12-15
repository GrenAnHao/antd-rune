//! Ant Design `Segmented` (sizes, block, icon/icon-only, disabled, vertical, round shape, uncontrolled)
//! and `Timeline` (colors, Left/Right/Alternate mode, pending, reverse, label column) (`Data Display`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

#[derive(Default)]
struct SegmentedUiState {
    value: Option<String>,
    track_origin: Option<[f32; 2]>,
    item_rects: HashMap<String, [f32; 4]>,
}

thread_local! {
    static SEGMENTED_UI: RefCell<HashMap<String, SegmentedUiState>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Segmented` state cache (for tests).
pub fn clear_segmented_cache() {
    SEGMENTED_UI.with(|m| m.borrow_mut().clear());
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
    pub label: String,
    pub icon: Option<&'static rune::Icon>,
    pub disabled: bool,
}

impl SegmentedOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// Icon-only option (`segmented/demo/icon-only.tsx`).
    pub fn icon_only(value: impl Into<String>, icon: &'static rune::Icon) -> Self {
        Self {
            value: value.into(),
            label: String::new(),
            icon: Some(icon),
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Pill-track `Segmented` switcher supporting horizontal/vertical orientation, round shape, block,
/// whole-control or per-item disabled state, and uncontrolled fallback.
pub struct Segmented {
    key: String,
    options: Vec<SegmentedOption>,
    value: String,
    block: bool,
    vertical: bool,
    disabled: bool,
    shape: SegmentedShape,
    size: Option<ComponentSize>,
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

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let (cur_val, thumb_rect) = SEGMENTED_UI.with(|m| {
            let map = m.borrow();
            let ui = map.get(&self.key);
            let val = if self.on_change.is_some() {
                self.value.clone()
            } else {
                ui.and_then(|s| s.value.clone()).unwrap_or_else(|| self.value.clone())
            };
            let thumb = ui.and_then(|s| {
                let [tx, ty] = s.track_origin?;
                let [ix, iy, iw, ih] = *s.item_rects.get(&val)?;
                if iw > 0.0 && ih > 0.0 {
                    Some([(ix - tx).max(0.0), (iy - ty).max(0.0), iw, ih])
                } else {
                    None
                }
            });
            (val, thumb)
        });

        let size = self.size.unwrap_or(theme.component_size);
        let h = (theme.size_height(size) - 4.0).max(20.0);
        let font = theme.size_font(size);
        let (base_track_r, base_item_r, px, icon_sz) = match size {
            ComponentSize::Small => (theme.border_radius_sm, theme.border_radius_xs, 7.0, 12.0),
            ComponentSize::Middle => (theme.border_radius, theme.border_radius_sm, 11.0, 14.0),
            ComponentSize::Large => (theme.border_radius_lg, theme.border_radius, 11.0, 16.0),
        };
        let (track_r, item_r) = match self.shape {
            SegmentedShape::Round if !self.vertical => (h * 0.5 + 2.0, h * 0.5),
            _ => (base_track_r, base_item_r),
        };

        let k_track = self.key.clone();
        let mut track = if self.vertical { col() } else { row() }
            .key(self.key.clone())
            .role("radiogroup")
            .label("Segmented options")
            .padding(2.0)
            .gap(2.0)
            .radius(track_r)
            .fill(theme.color_fill_tertiary)
            .on_layout_any(move |rect, tx| {
                let changed = SEGMENTED_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_track.clone()).or_default();
                    let diff = st
                        .track_origin
                        .is_none_or(|[ox, oy]| (ox - rect[0]).abs() > 0.5 || (oy - rect[1]).abs() > 0.5);
                    if diff {
                        st.track_origin = Some([rect[0], rect[1]]);
                    }
                    diff
                });
                if changed {
                    tx.instant();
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
                .frame_motion(crate::motion::slide_anim(theme))
                .inert();
            thumb = theme.apply_shadow(thumb, &theme.box_shadow_tertiary);
            if theme.motion {
                thumb = thumb.animated_changes();
            }
            track = track.child(thumb);
        }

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
            let is_icon_only = opt.label.is_empty() && opt.icon.is_some();

            let k_seg_item = self.key.clone();
            let v_seg_item = opt.value.clone();
            let mut item = row()
                .key(format!("{}/{}", self.key, opt.value))
                .role("radio")
                .label(if opt.label.is_empty() { opt.value.clone() } else { opt.label.clone() })
                .checked(active)
                .h(h)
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
                    let changed = SEGMENTED_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = map.entry(k_seg_item.clone()).or_default();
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
                        diff
                    });
                    if changed {
                        tx.instant();
                    } else {
                        tx.live_only();
                    }
                });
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
                item = item.child(ic_b.build(theme));
            }
            if !opt.label.is_empty() {
                let mut lbl_el = text(opt.label).font(font).color(fg);
                if !active && !item_disabled {
                    lbl_el = lbl_el.group_color(theme.color_text);
                }
                if self.block && !self.vertical {
                    lbl_el = lbl_el.truncate();
                }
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
                    item = item.on_press(rune::TxHandler::from_erased(move |_, _| {
                        SEGMENTED_UI.with(|m| {
                            m.borrow_mut().entry(seg_k.clone()).or_default().value = Some(val.clone());
                        });
                    }));
                }
            }
            track = track.child(item);
        }
        track
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Timeline
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TimelineColor {
    #[default]
    Blue,
    Green,
    Red,
    Gray,
    Custom(Color),
}

/// Alignment mode for `Timeline` (`Left` default, `Right`, or `Alternate`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineMode {
    #[default]
    Left,
    Right,
    Alternate,
}

/// One node in `Timeline`.
pub struct TimelineItem {
    pub label: Option<String>,
    pub content: String,
    pub color: TimelineColor,
    pub dot: Option<El>,
}

impl TimelineItem {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            label: None,
            content: content.into(),
            color: TimelineColor::Blue,
            dot: None,
        }
    }

    pub fn label(mut self, lbl: impl Into<String>) -> Self {
        self.label = Some(lbl.into());
        self
    }

    pub fn color(mut self, color: TimelineColor) -> Self {
        self.color = color;
        self
    }

    pub fn dot(mut self, dot: El) -> Self {
        self.dot = Some(dot);
        self
    }
}

/// Vertical `Timeline` sequence supporting `Left`/`Right`/`Alternate` modes, dedicated label column,
/// `pending` spinner node, and `reverse` ordering.
pub struct Timeline {
    key: Option<String>,
    items: Vec<TimelineItem>,
    pending: Option<String>,
    mode: TimelineMode,
    reverse: bool,
    label_column: bool,
}

impl Timeline {
    pub fn new(items: Vec<TimelineItem>) -> Self {
        Self {
            key: None,
            items,
            pending: None,
            mode: TimelineMode::Left,
            reverse: false,
            label_column: false,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn pending(mut self, pending: impl Into<String>) -> Self {
        self.pending = Some(pending.into());
        self
    }

    pub fn mode(mut self, mode: TimelineMode) -> Self {
        self.mode = mode;
        self
    }

    /// Reverses timeline item order (matching official `timeline/demo/pending.tsx`).
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Places item labels in a dedicated left column opposite the content (`timeline/demo/title.tsx`).
    pub fn label_column(mut self, enabled: bool) -> Self {
        self.label_column = enabled;
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let sel_tint = theme.primary.base.alpha(0.22);
        let mut list = col().w_full().selection_group(true);
        if let Some(key) = self.key {
            list = list.key(key);
        }
        let mut items = self.items;
        if let Some(pend) = self.pending {
            let spin_dot = AntIcon::new(&crate::icons::LOADING)
                .size(12.0)
                .color(theme.primary.base)
                .spin(true)
                .build(theme);
            items.push(TimelineItem::new(pend).color(TimelineColor::Blue).dot(spin_dot));
        }
        if self.reverse {
            items.reverse();
        }

        let len = items.len();
        for (i, item) in items.into_iter().enumerate() {
            let dot_c = match item.color {
                TimelineColor::Blue => theme.primary.base,
                TimelineColor::Green => theme.success.base,
                TimelineColor::Red => theme.error.base,
                TimelineColor::Gray => theme.color_text_quaternary,
                TimelineColor::Custom(c) => c,
            };
            let is_custom = item.dot.is_some();
            let top_off = if is_custom { 5.0 } else { 6.0 };
            let dot_el = item.dot.unwrap_or_else(|| {
                el().w(10.0)
                    .h(10.0)
                    .radius(5.0)
                    .fill(dot_c)
                    .center()
                    .child(el().w(6.0).h(6.0).radius(3.0).fill(theme.color_bg_container))
            });

            let top_seg = if i > 0 {
                el().w(2.0).h(top_off).fill(theme.color_split)
            } else {
                el().w(2.0).h(top_off)
            };
            let rail = col()
                .w(16.0)
                .items_center()
                .child(top_seg)
                .child(dot_el)
                .children((i + 1 < len).then(|| el().w(2.0).min_h(16.0).grow(1.0).fill(theme.color_split)));

            let pb = if i + 1 < len { 20.0 } else { 0.0 };

            let make_content = |align_end: bool, lbl_inline: Option<String>, content_str: String| {
                let mut c = col().w(0.0).grow(1.0).min_w(0.0).pb(pb).gap(2.0);
                if align_end {
                    c = c.items_end();
                }
                if let Some(lbl) = lbl_inline {
                    c = c.child(
                        text(lbl)
                            .font(theme.font_sm())
                            .color(theme.color_text_tertiary)
                            .selectable(true)
                            .selection_color(sel_tint),
                    );
                }
                c.child(
                    text(content_str)
                        .font(theme.font_base())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                )
            };

            let row_el = match self.mode {
                TimelineMode::Alternate => {
                    let on_right = i % 2 == 0;
                    let lbl_el = item.label.map(|l| {
                        text(l)
                            .font(theme.font_sm())
                            .color(theme.color_text_tertiary)
                            .selectable(true)
                            .selection_color(sel_tint)
                    });
                    if on_right {
                        let left_slot = col().w(0.0).grow(1.0).min_w(0.0).items_end().pb(pb).children(lbl_el);
                        let right_slot = make_content(false, None, item.content);
                        row().w_full().items_stretch().gap(12.0).child(left_slot).child(rail).child(right_slot)
                    } else {
                        let left_slot = make_content(true, None, item.content);
                        let right_slot = col().w(0.0).grow(1.0).min_w(0.0).items_start().pb(pb).children(lbl_el);
                        row().w_full().items_stretch().gap(12.0).child(left_slot).child(rail).child(right_slot)
                    }
                }
                TimelineMode::Right => {
                    let left_slot = make_content(true, item.label, item.content);
                    row().w_full().items_stretch().gap(12.0).child(left_slot).child(rail)
                }
                TimelineMode::Left if self.label_column => {
                    let lbl_slot = col()
                        .w(112.0)
                        .items_end()
                        .pb(pb)
                        .children(item.label.map(|l| {
                            text(l)
                                .font(theme.font_sm())
                                .color(theme.color_text_tertiary)
                                .selectable(true)
                                .selection_color(sel_tint)
                        }));
                    let right_slot = make_content(false, None, item.content);
                    row().w_full().items_stretch().gap(12.0).child(lbl_slot).child(rail).child(right_slot)
                }
                TimelineMode::Left => {
                    let body = make_content(false, item.label, item.content);
                    row().w_full().items_stretch().gap(12.0).child(rail).child(body)
                }
            };

            list = list.child(row_el);
        }
        list
    }
}
