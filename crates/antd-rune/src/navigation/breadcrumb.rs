//! Ant Design `Breadcrumb` (`Navigation`).

use rune::{Cursor, El, row, text};
use rune_headless::Acts;

use crate::icons::AntIcon;
use crate::theme::AntTheme;

/// One item in a `Breadcrumb`.
pub struct BreadcrumbItem {
    pub title: String,
    pub icon: Option<&'static rune::Icon>,
    key: Option<String>,
    acts: Acts,
}

impl BreadcrumbItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            key: None,
            acts: Acts::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }
}

/// Hierarchical navigation path (`Home / List / Detail`).
pub struct Breadcrumb {
    key: Option<String>,
    separator: String,
    items: Vec<BreadcrumbItem>,
}

impl Breadcrumb {
    pub fn new() -> Self {
        Self {
            key: None,
            separator: "/".into(),
            items: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn separator(mut self, sep: impl Into<String>) -> Self {
        self.separator = sep.into();
        self
    }

    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let count = self.items.len();
        // Official Ant Design: separatorMargin = marginXS (8px); items have px(paddingXXS = 4px)
        // hover pill padding, so 4px row gap yields exact 8px visual distance to separator.
        let mut r = row()
            .role("navigation")
            .label("Breadcrumb")
            .flex_wrap()
            .center_y()
            .gap(theme.margin_xxs);
        if let Some(key) = &self.key {
            r = r.key(key.clone());
        }

        let item_h = theme.line_height_base;
        let icon_sz = theme.font_size;
        let mut children = Vec::new();
        for (idx, item) in self.items.into_iter().enumerate() {
            let is_last = idx + 1 == count;
            let clickable = !is_last && !item.acts.is_empty();
            let fg = if is_last {
                theme.color_text
            } else {
                theme.color_text_tertiary
            };

            let a11y_label = if item.title.trim().is_empty() {
                format!("Breadcrumb {}", idx + 1)
            } else {
                item.title.clone()
            };

            let mut node = row()
                .h(item_h)
                .gap(theme.margin_xxs)
                .center_y()
                .px(theme.padding_xxs)
                .radius(theme.border_radius_sm);

            if let Some(k) = item.key {
                node = node.key(k);
            }

            if let Some(ic) = item.icon {
                let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
                if clickable {
                    ic_b = ic_b.group_color(theme.color_text);
                }
                node = node.child(ic_b.build(theme));
            }
            if !item.title.is_empty() {
                let mut lbl = text(item.title).font(theme.font_base()).color(fg);
                if clickable {
                    lbl = lbl.group_color(theme.color_text);
                }
                node = node.child(lbl);
            }

            if clickable {
                node = node
                    .role("link")
                    .label(a11y_label)
                    .hover_group_pointer()
                    .hover_fill(theme.color_bg_text_hover)
                    .press_fill(theme.color_bg_text_active)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .focus_ring(2.0, 1.0, theme.primary.border);
                node = item.acts.apply(node, true);
            }
            children.push(node);

            if !is_last {
                children.push(
                    row()
                        .h(item_h)
                        .center_y()
                        .child(
                            text(self.separator.clone())
                                .font(theme.font_base())
                                .color(theme.color_text_tertiary),
                        ),
                );
            }
        }
        r.children(children)
    }
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}
