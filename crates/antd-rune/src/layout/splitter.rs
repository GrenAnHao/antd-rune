//! Ant Design `Splitter` resizable split panel (`Layout`).
//!
//! Aligned 1:1 with `.ref/ant-design/components/splitter/style/index.ts`:
//! - Zero-basis flex items (`w(0.0)` horizontal / `h(0.0)` vertical) so `ratio` maps strictly
//!   linearly to pixel width/height independent of pane text intrinsic sizes.
//! - Live laid-out container rect tracking (`on_layout_any`) so drag travel maps 1:1 to mouse
//!   pixels with zero drift and restores the initial ratio on Escape/cancel.

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{Cursor, Drag, DragHandler, El, StateAccess, Tx, col, el, row};
use rune_headless::Lens;

use crate::theme::AntTheme;

const SPLIT_BAR_HIT_SIZE: f32 = 8.0;
const SPLIT_BAR_VISUAL_SIZE: f32 = 2.0;

thread_local! {
    /// Last laid-out `[x, y, w, h]` of each mounted `Splitter` container keyed by its `self.key`.
    static SPLITTER_RECTS: RefCell<HashMap<String, [f32; 4]>> = RefCell::new(HashMap::new());
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitterLayout {
    #[default]
    Horizontal,
    Vertical,
}

/// Interactive resizable split pane (`Splitter`) storing its split ratio `[0.05..0.95]` in app state.
pub struct Splitter {
    key: String,
    layout: SplitterLayout,
    min_ratio: f32,
    max_ratio: f32,
    ratio_lens: Option<Lens<f32>>,
    first: El,
    second: El,
}

impl Splitter {
    pub fn new(key: impl Into<String>, first: El, second: El) -> Self {
        Self {
            key: key.into(),
            layout: SplitterLayout::Horizontal,
            min_ratio: 0.15,
            max_ratio: 0.85,
            ratio_lens: None,
            first,
            second,
        }
    }

    pub fn layout(mut self, layout: SplitterLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn bounds(mut self, min_ratio: f32, max_ratio: f32) -> Self {
        self.min_ratio = min_ratio.clamp(0.05, 0.9);
        self.max_ratio = max_ratio.clamp(self.min_ratio + 0.05, 0.95);
        self
    }

    pub fn bind<S: 'static>(mut self, lens: impl for<'a> Fn(&'a mut S) -> &'a mut f32 + 'static) -> Self {
        self.ratio_lens = Some(std::rc::Rc::new(move |s: StateAccess<'_>| {
            lens(s.downcast::<S>())
        }));
        self
    }

    pub fn build(self, ratio: f32, theme: &AntTheme) -> El {
        let ratio = ratio.clamp(self.min_ratio, self.max_ratio);
        let first_grow = ratio;
        let second_grow = (1.0 - ratio).max(0.001);
        let horizontal = self.layout == SplitterLayout::Horizontal;

        // Zero main-axis basis (`flex: <ratio> 1 0px`) guarantees exact linear pixel proportionality.
        let mut pane_a = col()
            .key(format!("{}/a", self.key))
            .grow(first_grow)
            .shrink()
            .clip_x()
            .clip_y()
            .child(self.first);
        let mut pane_b = col()
            .key(format!("{}/b", self.key))
            .grow(second_grow)
            .shrink()
            .clip_x()
            .clip_y()
            .child(self.second);
        if horizontal {
            pane_a = pane_a.w(0.0).min_w(0.0).h_full();
            pane_b = pane_b.w(0.0).min_w(0.0).h_full();
        } else {
            pane_a = pane_a.h(0.0).min_h(0.0).w_full();
            pane_b = pane_b.h(0.0).min_h(0.0).w_full();
        }

        let min_r = self.min_ratio;
        let max_r = self.max_ratio;

        // Official Ant Design Splitter bar: 2px subtle rail + 20px central dragger pill inside 8px hit target
        let rail = if horizontal {
            el().w(SPLIT_BAR_VISUAL_SIZE).h_full().fill(theme.color_fill_tertiary)
        } else {
            el().w_full().h(SPLIT_BAR_VISUAL_SIZE).fill(theme.color_fill_tertiary)
        };
        let rail = rail
            .group_fill(theme.primary.bg_hover);

        let grip_bar = el()
            .w(if horizontal { 2.0 } else { 20.0 })
            .h(if horizontal { 20.0 } else { 2.0 })
            .radius(1.0)
            .fill(theme.color_fill)
            .group_fill(theme.primary.base);

        let mut bar = el()
            .key(format!("{}/bar", self.key))
            .role("separator")
            .label("Resize split pane")
            .hover_group_pointer()
            .hover_fill(theme.primary.bg)
            .press_fill(theme.primary.bg_hover)
            .cursor(if horizontal { Cursor::ResizeColumn } else { Cursor::ResizeRow })
            .center()
            .child(rail)
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .center()
                    .child(grip_bar),
            );
        bar = if horizontal {
            bar.w(SPLIT_BAR_HIT_SIZE).h_full()
        } else {
            bar.w_full().h(SPLIT_BAR_HIT_SIZE)
        };

        let key_for_drag = self.key.clone();
        if let Some(lens) = self.ratio_lens {
            bar = bar.on_drag_handler(DragHandler::from_erased(
                move |s: StateAccess<'_>, d: &mut Drag, _tx: &mut Tx| {
                    if d.phase == rune::Phase::Down {
                        let start_ratio = *lens(s);
                        let measured = SPLITTER_RECTS.with(|map| map.borrow().get(&key_for_drag).copied());
                        let total_len = measured
                            .map(|r| if horizontal { r[2] } else { r[3] })
                            .filter(|&v| v > SPLIT_BAR_HIT_SIZE + 1.0)
                            .unwrap_or(600.0);
                        let usable = (total_len - SPLIT_BAR_HIT_SIZE).max(1.0);
                        d.data = start_ratio;
                        d.set_data_xy([start_ratio, usable]);
                        return;
                    }
                    let [start_ratio, usable] = d.data_xy();
                    let slot = lens(s);
                    if d.cancelled() {
                        *slot = start_ratio.clamp(min_r, max_r);
                        return;
                    }
                    let delta = if horizontal { d.dx } else { d.dy };
                    let denom = usable.max(1.0);
                    *slot = (start_ratio + delta / denom).clamp(min_r, max_r);
                },
            ));
        }

        let key_for_layout = self.key.clone();
        let outer = if horizontal {
            row().w_full().h_full().min_w(0.0).min_h(0.0)
        } else {
            col().w_full().h_full().min_w(0.0).min_h(0.0)
        };
        outer
            .key(self.key)
            .on_layout_any(move |rect, tx| {
                SPLITTER_RECTS.with(|map| {
                    map.borrow_mut().insert(key_for_layout.clone(), rect);
                });
                tx.live_only();
            })
            .border(1.0, theme.color_border_secondary)
            .radius(theme.border_radius)
            .clip_x()
            .clip_y()
            .child(pane_a)
            .child(bar)
            .child(pane_b)
    }
}
