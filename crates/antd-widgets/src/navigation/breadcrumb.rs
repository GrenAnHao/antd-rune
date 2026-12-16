//! Ant Design v6 `Breadcrumb` (`Navigation`) with `:param` route template substitution (`withParams`),
//! custom `Slot` titles and separators, per-item dropdown menus, and `PartModifiers<BreadcrumbPart>`.

use std::collections::HashMap;

use rune::{Cursor, El, Tx, row, text};
use rune_headless::{Acts, StrHandler};

use super::dropdown::{Dropdown, DropdownItem, DropdownTrigger};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};

/// Semantic part identifiers for `Breadcrumb` styling overrides via [`PartModifiers<BreadcrumbPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BreadcrumbPart {
    Root,
    Item,
    Link,
    Separator,
    DropdownTrigger,
}

fn substitute_params(template: &str, params: &HashMap<String, String>) -> String {
    if params.is_empty() || !template.contains(':') {
        return template.to_owned();
    }
    let bytes = template.as_bytes();
    let mut out = String::with_capacity(template.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b':' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len()
                && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
            {
                end += 1;
            }
            if end > start {
                let name = &template[start..end];
                if let Some(val) = params.get(name) {
                    out.push_str(val);
                    i = end;
                    continue;
                }
            }
        }
        let ch = template[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// One item in a `Breadcrumb`, optionally carrying an icon, custom separator slot, or dropdown menu.
pub struct BreadcrumbItem {
    pub title: Slot,
    pub icon: Option<IconSource>,
    key: Option<String>,
    href: Option<String>,
    separator: Option<Slot>,
    menu_items: Vec<DropdownItem>,
    on_menu_select: Option<StrHandler>,
    acts: Acts,
}

impl BreadcrumbItem {
    pub fn new(title: impl Into<Slot>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            key: None,
            href: None,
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

    /// Optional route/link metadata (`href`, participates in `:param` template substitution).
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Custom separator [`Slot`] rendered immediately after this item (`separator-component.tsx`).
    pub fn separator(mut self, sep: impl Into<Slot>) -> Self {
        self.separator = Some(sep.into());
        self
    }

    /// Attaches a dropdown menu to this breadcrumb item (emitted via `UiCtx::push_popup`).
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

/// Hierarchical navigation path (`Home / List / Detail`) with `:param` substitution, icons,
/// custom separator slots, anchored dropdown menus, and `PartModifiers<BreadcrumbPart>`.
pub struct Breadcrumb {
    key: Option<String>,
    separator: Slot,
    params: HashMap<String, String>,
    items: Vec<BreadcrumbItem>,
    parts: PartModifiers<BreadcrumbPart>,
}

impl Breadcrumb {
    pub fn new() -> Self {
        Self {
            key: None,
            separator: Slot::text("/"),
            params: HashMap::new(),
            items: Vec::new(),
            parts: PartModifiers::default(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets global separator as text or custom [`Slot`].
    pub fn separator(mut self, sep: impl Into<Slot>) -> Self {
        self.separator = sep.into();
        self
    }

    /// Route template parameter map (`withParams`, e.g. `[("id", "1")]` replacing `:id`).
    pub fn params<K, V, I>(mut self, params: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        for (k, v) in params {
            self.params.insert(k.into(), v.into());
        }
        self
    }

    /// Inserts one route template parameter (`:key -> value`).
    pub fn param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.insert(key.into(), value.into());
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<BreadcrumbPart>`].
    pub fn parts(mut self, parts: PartModifiers<BreadcrumbPart>) -> Self {
        self.parts = parts;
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let count = self.items.len();
        let bc_key = self.key.clone().unwrap_or_else(|| "breadcrumb".to_owned());
        let mut r = row()
            .role("navigation")
            .label("Breadcrumb")
            .flex_wrap()
            .center_y()
            .gap(0.0);
        if let Some(key) = &self.key {
            r = r.key(key.clone());
        }

        let item_h = theme.line_height_base;
        let icon_sz = theme.font_size;
        let items = self.items;
        let clickable_flags: Vec<bool> = items
            .iter()
            .map(|item| !item.menu_items.is_empty() || !item.acts.is_empty() || item.href.is_some())
            .collect();
        let mut children = Vec::new();
        for (idx, item) in items.into_iter().enumerate() {
            let is_last = idx + 1 == count;
            let has_menu = !item.menu_items.is_empty();
            let clickable = clickable_flags[idx];
            let next_clickable = clickable_flags.get(idx + 1).copied().unwrap_or(false);
            let fg = if is_last && !clickable {
                theme.color_text
            } else {
                theme.color_text_tertiary
            };

            let resolved_title = match &item.title {
                Slot::Text(raw) => Slot::text(substitute_params(raw, &self.params)),
                _ => item.title.clone(),
            };
            let plain_title = resolved_title.search_text().unwrap_or("").trim().to_owned();
            let a11y_label = if plain_title.is_empty() {
                format!("Breadcrumb {}", idx + 1)
            } else {
                plain_title
            };

            let mut node = row()
                .h(item_h)
                .gap(theme.margin_xxs)
                .center_y()
                .px(if clickable { theme.padding_xxs } else { 0.0 })
                .radius(theme.border_radius_sm);

            if let Some(k) = item.key {
                node = node.key(k);
            }

            if let Some(ic) = item.icon {
                let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
                if clickable {
                    ic_b = ic_b.group_color(theme.color_text);
                }
                node = node.child(ic_b.build(cx));
            }
            let title_non_empty = match &resolved_title {
                Slot::Text(t) => !t.is_empty(),
                _ => true,
            };
            if title_non_empty {
                let lbl = resolved_title.render_text_with(cx, |txt, _| {
                    let mut t = text(txt).font(theme.font_base()).color(fg);
                    if clickable {
                        t = t.group_color(theme.color_text);
                    }
                    t
                });
                node = node.child(lbl);
            }
            if has_menu {
                node = node.child(
                    AntIcon::new(&crate::icons::DOWN)
                        .size(theme.font_size_sm)
                        .color(fg)
                        .group_color(theme.color_text)
                        .build(cx),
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
                node = self.parts.apply_part(BreadcrumbPart::Link, node, theme);
            } else {
                node = self.parts.apply_part(BreadcrumbPart::Item, node, theme);
            }

            if has_menu {
                let trig = self
                    .parts
                    .apply_part(BreadcrumbPart::DropdownTrigger, node, theme);
                let mut dd = Dropdown::new(format!("{bc_key}/dd-{idx}"), trig, item.menu_items)
                    .triggers([DropdownTrigger::Hover, DropdownTrigger::Click]);
                if let Some(sel_h) = item.on_menu_select {
                    dd = dd.on_select_raw(sel_h);
                }
                node = dd.build(cx);
            }

            children.push(node);

            if !is_last {
                let sep_slot = item.separator.unwrap_or_else(|| self.separator.clone());
                let sep_content = sep_slot.render_styled(cx, theme.font_base(), theme.color_text_tertiary);
                let sep_pl = if clickable {
                    (theme.margin_xs - theme.padding_xxs).max(0.0)
                } else {
                    theme.margin_xs
                };
                let sep_pr = if next_clickable {
                    (theme.margin_xs - theme.padding_xxs).max(0.0)
                } else {
                    theme.margin_xs
                };
                let sep_el = self.parts.apply_part(
                    BreadcrumbPart::Separator,
                    row().h(item_h).pl(sep_pl).pr(sep_pr).center_y().child(sep_content),
                    theme,
                );
                children.push(sep_el);
            }
        }
        let out = self.parts.apply_part(BreadcrumbPart::Root, r.children(children), theme);
        self.parts.apply_root(out, theme)
    }
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}
