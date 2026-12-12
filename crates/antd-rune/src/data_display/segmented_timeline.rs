//! Ant Design `Segmented` and `Timeline` components (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

// ─────────────────────────────────────────────────────────────────────────────
// Segmented
// ─────────────────────────────────────────────────────────────────────────────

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

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Pill-track `Segmented` switcher.
pub struct Segmented {
    key: String,
    options: Vec<SegmentedOption>,
    value: String,
    block: bool,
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
            size: None,
            on_change: None,
        }
    }

    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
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
        let size = self.size.unwrap_or(theme.component_size);
        let h = (theme.size_height(size) - 4.0).max(20.0);
        let font = theme.size_font(size);
        let (track_r, item_r, px, icon_sz) = match size {
            ComponentSize::Small => (theme.border_radius_sm, theme.border_radius_xs, 7.0, 12.0),
            ComponentSize::Middle => (theme.border_radius, theme.border_radius_sm, 11.0, 14.0),
            ComponentSize::Large => (theme.border_radius_lg, theme.border_radius, 11.0, 16.0),
        };

        let mut track = row()
            .key(self.key.clone())
            .role("radiogroup")
            .label("Segmented options")
            .padding(2.0)
            .gap(2.0)
            .radius(track_r)
            .fill(theme.color_fill_tertiary);
        if self.block {
            track = track.w_full();
        } else {
            track = track.w_fit();
        }

        for opt in self.options {
            let active = opt.value == self.value;
            let fg = if opt.disabled {
                theme.color_text_disabled
            } else if active {
                theme.color_text
            } else {
                theme.color_text_secondary
            };

            let mut item = row()
                .key(format!("{}/{}", self.key, opt.value))
                .role("radio")
                .label(opt.label.clone())
                .checked(active)
                .h(h)
                .px(px)
                .gap(6.0)
                .center()
                .radius(item_r)
                .fill(if active { theme.color_bg_elevated } else { Color::TRANSPARENT })
                .focusable(!opt.disabled)
                .keyboard_focus_only();
            if self.block {
                item = item.grow(1.0).min_w(0.0);
            }
            if active {
                item = theme.apply_shadow(item, &theme.box_shadow_tertiary);
            } else if !opt.disabled {
                item = item.hover_group_pointer().hover_fill(theme.color_fill_secondary);
            }
            if let Some(ic) = opt.icon {
                let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
                if !active && !opt.disabled {
                    ic_b = ic_b.group_color(theme.color_text);
                }
                item = item.child(ic_b.build(theme));
            }
            let mut lbl_el = text(opt.label).font(font).color(fg);
            if !active && !opt.disabled {
                lbl_el = lbl_el.group_color(theme.color_text);
            }
            if self.block {
                lbl_el = lbl_el.truncate();
            }
            item = item.child(lbl_el);

            if opt.disabled {
                item = item.disabled(true).cursor(Cursor::NotAllowed);
            } else {
                item = item.cursor(Cursor::Pointer);
                if let Some(cb) = self.on_change.clone() {
                    let val = opt.value.clone();
                    item = item.on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, &val, tx)));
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineColor {
    #[default]
    Blue,
    Green,
    Red,
    Gray,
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

/// Vertical `Timeline` sequence.
pub struct Timeline {
    key: Option<String>,
    items: Vec<TimelineItem>,
    pending: Option<String>,
}

impl Timeline {
    pub fn new(items: Vec<TimelineItem>) -> Self {
        Self {
            key: None,
            items,
            pending: None,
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

        let len = items.len();
        for (i, item) in items.into_iter().enumerate() {
            let dot_c = match item.color {
                TimelineColor::Blue => theme.primary.base,
                TimelineColor::Green => theme.success.base,
                TimelineColor::Red => theme.error.base,
                TimelineColor::Gray => theme.color_text_quaternary,
            };
            let is_custom = item.dot.is_some();
            let top_off = if is_custom { 5.0 } else { 6.0 };
            let dot_el = item.dot.unwrap_or_else(|| {
                el().w(10.0)
                    .h(10.0)
                    .radius(5.0)
                    .fill(theme.color_bg_container)
                    .border(2.0, dot_c)
                    .border_layout()
            });

            // Continuous 2px rail strictly centered in an even 16px track (zero subpixel offset or gap).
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

            let mut body = col()
                .grow(1.0)
                .min_w(0.0)
                .pb(if i + 1 < len { 20.0 } else { 0.0 })
                .gap(2.0);
            if let Some(lbl) = item.label {
                body = body.child(
                    text(lbl)
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary)
                        .selectable(true)
                        .selection_color(sel_tint),
                );
            }
            body = body.child(
                text(item.content)
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );

            list = list.child(row().w_full().items_stretch().gap(12.0).child(rail).child(body));
        }
        list
    }
}
