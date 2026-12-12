//! Ant Design `Masonry` multi-column balanced card/item layout (`Layout`).

use rune::{El, col, row};

use crate::theme::AntTheme;

/// Distributes items evenly across `columns` vertical columns with `gutter` spacing.
pub struct Masonry {
    key: Option<String>,
    columns: usize,
    gutter: f32,
    items: Vec<El>,
}

impl Masonry {
    pub fn new(columns: usize) -> Self {
        Self {
            key: None,
            columns: columns.max(1),
            gutter: 16.0,
            items: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter.max(0.0);
        self
    }

    pub fn item(mut self, item: El) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn build(self, _theme: &AntTheme) -> El {
        let mut buckets: Vec<Vec<El>> = (0..self.columns).map(|_| Vec::new()).collect();
        for (idx, item) in self.items.into_iter().enumerate() {
            buckets[idx % self.columns].push(item);
        }
        let mut r = row().w_full().gap(self.gutter).items_start();
        if let Some(key) = self.key {
            r = r.key(key);
        }
        for (c_idx, bucket) in buckets.into_iter().enumerate() {
            r = r.child(
                col()
                    .key(format!("masonry-col-{c_idx}"))
                    .w(0.0)
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(self.gutter)
                    .children(bucket),
            );
        }
        r
    }
}
