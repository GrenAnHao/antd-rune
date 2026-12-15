//! Ant Design v6 `Masonry` multi-column shortest-column balanced layout (`Layout`).

use rune::{El, col, row};

use super::grid::Breakpoint;
use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;

/// Semantic sub-parts of [`Masonry`] customisable via [`PartModifiers<MasonryPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MasonryPart {
    Root,
    Column,
    Item,
}

struct MasonryEntry {
    el: El,
    height_hint: Option<f32>,
    fixed_col: Option<usize>,
}

/// Distributes variable-height items across `columns` vertical columns, placing each item with
/// a height hint into the currently shortest column (or honoring explicit column pins).
pub struct Masonry {
    key: Option<String>,
    columns: usize,
    responsive_cols: Option<(usize, usize, usize, usize, usize)>,
    gutter_x: f32,
    gutter_y: f32,
    items: Vec<MasonryEntry>,
    parts: PartModifiers<MasonryPart>,
}

impl Masonry {
    pub fn new(columns: usize) -> Self {
        Self {
            key: None,
            columns: columns.max(1),
            responsive_cols: None,
            gutter_x: 16.0,
            gutter_y: 16.0,
            items: Vec::new(),
            parts: PartModifiers::default(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Configures responsive column counts across `(xs, sm, md, lg, xl)` breakpoints.
    pub fn responsive_columns(mut self, xs: usize, sm: usize, md: usize, lg: usize, xl: usize) -> Self {
        self.responsive_cols = Some((xs.max(1), sm.max(1), md.max(1), lg.max(1), xl.max(1)));
        self
    }

    pub fn gutter(mut self, gutter: f32) -> Self {
        let g = gutter.max(0.0);
        self.gutter_x = g;
        self.gutter_y = g;
        self
    }

    /// Sets separate horizontal (column) and vertical (row) gutters.
    pub fn gutter_xy(mut self, x: f32, y: f32) -> Self {
        self.gutter_x = x.max(0.0);
        self.gutter_y = y.max(0.0);
        self
    }

    pub fn item(mut self, item: El) -> Self {
        self.items.push(MasonryEntry {
            el: item,
            height_hint: None,
            fixed_col: None,
        });
        self
    }

    /// Adds an item with its known logical height so Masonry routes it to the shortest column.
    pub fn item_with_height(mut self, item: El, height: f32) -> Self {
        self.items.push(MasonryEntry {
            el: item,
            height_hint: Some(height.max(1.0)),
            fixed_col: None,
        });
        self
    }

    /// Pins an item explicitly into zero-based `column` (clamped to available columns).
    pub fn item_in_column(mut self, item: El, column: usize, height: f32) -> Self {
        self.items.push(MasonryEntry {
            el: item,
            height_hint: Some(height.max(1.0)),
            fixed_col: Some(column),
        });
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = El>) -> Self {
        for item in items {
            self = self.item(item);
        }
        self
    }

    /// Customises semantic sub-parts (`Root`, `Column`, `Item`).
    pub fn parts(mut self, parts: PartModifiers<MasonryPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn resolve_columns(&self, theme: &AntTheme) -> usize {
        if let Some((xs, sm, md, lg, xl)) = self.responsive_cols {
            match theme.breakpoint() {
                Breakpoint::Xs => xs,
                Breakpoint::Sm => sm,
                Breakpoint::Md => md,
                Breakpoint::Lg => lg,
                Breakpoint::Xl | Breakpoint::Xxl => xl,
            }
        } else {
            self.columns
        }
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let col_count = self.resolve_columns(theme).max(1);
        let mut buckets: Vec<Vec<El>> = (0..col_count).map(|_| Vec::new()).collect();
        let mut col_heights: Vec<f32> = vec![0.0; col_count];
        let any_heights = self.items.iter().any(|e| e.height_hint.is_some());

        for (idx, entry) in self.items.into_iter().enumerate() {
            let target_col = if let Some(pinned) = entry.fixed_col {
                pinned.min(col_count - 1)
            } else if any_heights {
                col_heights
                    .iter()
                    .enumerate()
                    .min_by(|a, b| a.1.total_cmp(b.1))
                    .map(|(i, _)| i)
                    .unwrap_or(idx % col_count)
            } else {
                idx % col_count
            };
            let h = entry.height_hint.unwrap_or(80.0);
            if !buckets[target_col].is_empty() {
                col_heights[target_col] += self.gutter_y;
            }
            col_heights[target_col] += h;
            buckets[target_col].push(self.parts.apply_part(MasonryPart::Item, entry.el, theme));
        }

        let mut r = row().w_full().gap(self.gutter_x).items_start();
        if let Some(key) = &self.key {
            r = r.key(key.clone());
        }
        let key_prefix = self.key.as_deref().unwrap_or("masonry");
        for (c_idx, bucket) in buckets.into_iter().enumerate() {
            r = r.child(
                self.parts.apply_part(
                    MasonryPart::Column,
                    col()
                        .key(format!("{key_prefix}-col-{c_idx}"))
                        .w(0.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(self.gutter_y)
                        .children(bucket),
                    theme,
                ),
            );
        }
        let r = self.parts.apply_part(MasonryPart::Root, r, theme);
        self.parts.apply_root(r, theme)
    }
}
