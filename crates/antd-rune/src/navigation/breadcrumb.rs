//! Ant Design `Breadcrumb` (`Navigation`).

use rune::{Cursor, El, Tx, row, text};
use rune_headless::{Acts, StrHandler};

use super::dropdown::{Dropdown, DropdownItem, DropdownTrigger};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;

/// One item in a `Breadcrumb`, optionally carrying an icon, custom separator, or dropdown menu.
pub struct BreadcrumbItem {
    pub title: String,
    pub icon: Option<&'static rune::Icon>,
    key: Option<String>,
    separator: Option<String>,
    menu_items: Vec<DropdownItem>,
    on_menu_select: Option<StrHandler>,
    acts: Acts,
}

impl BreadcrumbItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            key: None,
            separator: None,
            menu_items: Vec::new(),
            on_menu_select: None,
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

    /// Custom separator rendered immediately after this item (Ant Design `separator-component.tsx`).
    pub fn separator(mut self, sep: impl Into<String>) -> Self {
        self.separator = Some(sep.into());
        self
    }

    /// Attaches a dropdown menu to this breadcrumb item (requires `build_with_overlay`).
    pub fn menu(mut self, items: Vec<DropdownItem>) -> Self {
        self.menu_items = items;
        self
    }

    /// Callback when a dropdown menu item attached to this breadcrumb segment is selected.
    pub fn on_menu_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_menu_select = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }
}

/// Hierarchical navigation path (`Home / List / Detail`) with optional icons, per-item separators,
/// and anchored dropdown menus.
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
        self.build_inner(theme, None)
    }

    /// Builds the `Breadcrumb` with `OverlayLayer` support for segments carrying `.menu(...)` dropdowns.
    pub fn build_with_overlay(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        self.build_inner(theme, Some(layer))
    }

    fn build_inner(self, theme: &AntTheme, mut layer: Option<&mut OverlayLayer>) -> El {
        let count = self.items.len();
        let bc_key = self.key.clone().unwrap_or_else(|| "breadcrumb".to_owned());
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
            let has_menu = !item.menu_items.is_empty() && layer.is_some();
            let clickable = has_menu || (!is_last && !item.acts.is_empty());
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
            if has_menu {
                node = node.child(
                    AntIcon::new(&crate::icons::DOWN)
                        .size(10.0)
                        .color(fg)
                        .group_color(theme.color_text)
                        .build(theme),
                );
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
                if !has_menu {
                    node = item.acts.apply(node, true);
                }
            }

            if has_menu {
                if let Some(ref mut ov) = layer {
                    let mut dd = Dropdown::new(format!("{bc_key}/dd-{idx}"), node, item.menu_items)
                        .triggers([DropdownTrigger::Hover, DropdownTrigger::Click]);
                    if let Some(sel_h) = item.on_menu_select {
                        dd = dd.on_select_raw(sel_h);
                    }
                    node = dd.build(theme, ov);
                }
            }

            children.push(node);

            if !is_last {
                let sep_str = item.separator.unwrap_or_else(|| self.separator.clone());
                children.push(
                    row()
                        .h(item_h)
                        .center_y()
                        .child(
                            text(sep_str)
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
