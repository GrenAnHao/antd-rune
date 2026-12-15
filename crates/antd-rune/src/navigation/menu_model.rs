//! Data model, trigger/tooltip enums, tree helpers, and `WidgetStore` state for `Menu` (`Navigation`).

use std::collections::{HashMap, HashSet};

use crate::primitives::{IconSource, Slot};
use crate::types::{Placement, PresetColor};

/// Semantic part identifiers for `Menu` styling overrides via `PartModifiers<MenuPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuPart {
    Root,
    Item,
    SubMenuTitle,
    GroupTitle,
    Popup,
    Indicator,
    Divider,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct MenuUiState {
    pub(crate) selected: Option<String>,
    pub(crate) selected_keys: Option<Vec<String>>,
    pub(crate) open_keys: Option<Vec<String>>,
    pub(crate) popup_path: Vec<String>,
    pub(crate) hovered_anchors: HashSet<String>,
    pub(crate) hovered_popups: HashSet<String>,
    pub(crate) hovered_tooltip: Option<String>,
    pub(crate) horiz_width: Option<f32>,
    pub(crate) horiz_bar_x: Option<f32>,
    pub(crate) horiz_item_widths: HashMap<String, f32>,
    pub(crate) horiz_item_x: HashMap<String, f32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuMode {
    #[default]
    Inline,
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuTheme {
    #[default]
    Light,
    Dark,
}

/// Trigger action to expand/close floating submenus in `Horizontal` / `Vertical` / collapsed `Inline` modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuTriggerAction {
    #[default]
    Hover,
    Click,
}

/// Tooltip behavior for collapsed `Inline` leaf items (`Menu::inline_collapsed(true)`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuTooltip {
    #[default]
    Auto,
    Disabled,
    Placement(Placement),
}

/// One node in an Ant Design `Menu` (leaf item, expandable submenu, group header, or divider).
#[derive(Clone)]
pub struct MenuItem {
    pub key: String,
    pub label: String,
    pub label_slot: Option<Slot>,
    pub sub_label: Option<String>,
    pub extra: Option<String>,
    pub title: Option<String>,
    pub href: Option<String>,
    pub icon: Option<IconSource>,
    pub theme: Option<MenuTheme>,
    pub disabled: bool,
    pub danger: bool,
    pub dashed: bool,
    pub badge: Option<String>,
    pub tag: Option<String>,
    pub tag_color: Option<PresetColor>,
    pub children: Vec<MenuItem>,
    pub is_group: bool,
    pub is_divider: bool,
}

impl MenuItem {
    pub fn new(key: impl Into<String>, label: impl Into<Slot>) -> Self {
        let slot = label.into();
        let plain = slot.search_text().unwrap_or("").to_owned();
        let label_slot = (!matches!(slot, Slot::Text(_))).then_some(slot);
        Self {
            key: key.into(),
            label: plain,
            label_slot,
            sub_label: None,
            extra: None,
            title: None,
            href: None,
            icon: None,
            theme: None,
            disabled: false,
            danger: false,
            dashed: false,
            badge: None,
            tag: None,
            tag_color: None,
            children: Vec::new(),
            is_group: false,
            is_divider: false,
        }
    }

    pub fn submenu(key: impl Into<String>, label: impl Into<Slot>, children: Vec<MenuItem>) -> Self {
        Self {
            children,
            ..Self::new(key, label)
        }
    }

    pub fn group(key: impl Into<String>, label: impl Into<Slot>, children: Vec<MenuItem>) -> Self {
        Self {
            children,
            is_group: true,
            ..Self::new(key, label)
        }
    }

    /// Sets a custom [`Slot`] renderer for this menu item's label.
    pub fn label_slot(mut self, slot: impl Into<Slot>) -> Self {
        let s = slot.into();
        if let Some(txt) = s.search_text() {
            self.label = txt.to_owned();
        }
        self.label_slot = Some(s);
        self
    }

    pub fn divider(key: impl Into<String>) -> Self {
        Self {
            is_divider: true,
            ..Self::new(key, "")
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Overrides the popup submenu theme (`Light` / `Dark`) independently of its parent `Menu`.
    pub fn theme(mut self, theme: MenuTheme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Custom collapsed tooltip text (`MenuItemType.title` in official Ant Design).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// External or anchor link target (`MenuItem` link styling).
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn sub_label(mut self, sub_label: impl Into<String>) -> Self {
        self.sub_label = Some(sub_label.into());
        self
    }

    /// Right-aligned shortcut hint or metadata (Ant Design v5.21 `extra`).
    pub fn extra(mut self, extra: impl Into<String>) -> Self {
        self.extra = Some(extra.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn tag_color(mut self, color: PresetColor) -> Self {
        self.tag_color = Some(color);
        self
    }

    pub(crate) fn contains_selected(&self, selected_keys: &[String]) -> bool {
        self.children.iter().any(|c| {
            (!c.is_group && !c.is_divider && selected_keys.iter().any(|k| k == &c.key))
                || c.contains_selected(selected_keys)
        })
    }

    pub(crate) fn has_submenu_children(&self) -> bool {
        !self.is_group && !self.is_divider && !self.children.is_empty()
    }

    /// Returns the nesting depth (1-indexed for root items) of `target_key`, ignoring `group` wrappers.
    pub(crate) fn level_of(items: &[MenuItem], target_key: &str) -> Option<usize> {
        fn walk(list: &[MenuItem], target: &str, level: usize) -> Option<usize> {
            for item in list {
                if item.is_divider {
                    continue;
                }
                if item.is_group {
                    if let Some(l) = walk(&item.children, target, level) {
                        return Some(l);
                    }
                    continue;
                }
                if item.key == target {
                    return Some(level);
                }
                if !item.children.is_empty()
                    && let Some(l) = walk(&item.children, target, level + 1)
                {
                    return Some(l);
                }
            }
            None
        }
        walk(items, target_key, 1)
    }

    /// Finds an item by `key` anywhere inside `items`.
    pub(crate) fn find_item_by_key<'a>(items: &'a [MenuItem], key: &str) -> Option<&'a MenuItem> {
        for item in items {
            if item.key == key && !item.is_divider && !item.is_group {
                return Some(item);
            }
            if let Some(found) = Self::find_item_by_key(&item.children, key) {
                return Some(found);
            }
        }
        None
    }
}
