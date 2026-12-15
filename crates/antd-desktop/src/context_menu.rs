//! Pointer-anchored desktop context menus (`ContextMenu`, `ContextMenuArea`, `ContextMenuExt`).
//!
//! Renders native-style right-click / `Shift+F10` / `Menu` floating menus in `cx.push_popup(...)`
//! with viewport-edge clamping and automatic left/up flipping (`FloatingPlacement` +
//! `resolve_submenu_side`), cascading submenus with dynamic hover-bridges, checkable/radio items,
//! shortcut hints, keyboard traversal (`Up`/`Down`/`Left`/`Right`/`Home`/`End`/`Enter`/`Space`/`Escape`),
//! Escape focus return, and lazy localization via [`DesktopLocale::context_menu`].
//!
//! # Example
//!
//! ```rust
//! use antd_desktop::context_menu::{
//!     ContextMenu, ContextMenuArea, ContextMenuItem, StandardEditAction,
//! };
//! use antd_desktop::prelude::*;
//! use rune::text;
//!
//! let cx = UiCtx::standalone(&AntTheme::light());
//! let menu = ContextMenu::new("doc-menu")
//!     .item(ContextMenuItem::edit(StandardEditAction::Copy))
//!     .item(ContextMenuItem::edit(StandardEditAction::Paste))
//!     .item(ContextMenuItem::divider())
//!     .item(ContextMenuItem::edit(StandardEditAction::SelectAll));
//!
//! let _area = ContextMenuArea::new("doc-area", text("Right-click here"))
//!     .menu(menu)
//!     .build(&cx);
//! ```

use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{
    BoolHandler, Chord, ChordKey, ChordMod, Color, Cursor, El, HasPopup, Key, KeyEvent,
    KeyHandler, KeyPlatform, PointerEvent, PointerHandler, ScrollSpec, Side, StateAccess, Tx,
    TxHandler, col, el, row, text,
};
use rune_headless::{FloatingPlacement, Placement as HeadlessPlacement, resolve_submenu_side, scrim_handler};

use antd_primitives::context::UiCtx;
use antd_primitives::host::DesktopHost;
use antd_primitives::icons::{self, AntIcon};
use antd_primitives::primitives::{ConcentricRing, IconSource, MotionPrimitives, PartModifiers, PopupFrame, Slot};
use antd_primitives::store::WidgetStore;
use antd_primitives::theme_ext::AntThemeExt;
use antd_tokens::theme::AntTheme;
use antd_tokens::types::Placement as AntPlacement;

use crate::locale::DesktopLocale;

/// Semantic sub-part identifiers for [`ContextMenu`] and [`ContextMenuArea`] customization.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContextMenuPart {
    Root, Scrim, Menu, Submenu, Item, CheckIndicator, Icon, Label, ShortcutHint, SubmenuArrow,
    Divider, GroupHeader, Empty,
}

/// Built-in localized edit commands for context menus (`DesktopLocale::context_menu` + `DesktopHost`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StandardEditAction {
    Cut, Copy, Paste, SelectAll, Delete, Rename,
}

impl StandardEditAction {
    /// Stable item identifier used when constructed via [`ContextMenuItem::edit`].
    pub const fn default_id(self) -> &'static str {
        match self {
            Self::Cut => "edit-cut", Self::Copy => "edit-copy", Self::Paste => "edit-paste",
            Self::SelectAll => "edit-select-all", Self::Delete => "edit-delete", Self::Rename => "edit-rename",
        }
    }
    fn resolve_label<'a>(self, dl: &'a DesktopLocale) -> &'a str {
        match self {
            Self::Cut => &dl.context_menu.cut, Self::Copy => &dl.context_menu.copy, Self::Paste => &dl.context_menu.paste,
            Self::SelectAll => &dl.context_menu.select_all, Self::Delete => &dl.context_menu.delete, Self::Rename => &dl.context_menu.rename,
        }
    }
    fn default_shortcut(self, platform: KeyPlatform, dl: &DesktopLocale) -> String {
        match self {
            Self::Cut => Chord::new(ChordKey::Char('x')).with(ChordMod::Primary).label_on(platform),
            Self::Copy => Chord::new(ChordKey::Char('c')).with(ChordMod::Primary).label_on(platform),
            Self::Paste => Chord::new(ChordKey::Char('v')).with(ChordMod::Primary).label_on(platform),
            Self::SelectAll => Chord::new(ChordKey::Char('a')).with(ChordMod::Primary).label_on(platform),
            Self::Delete => dl.shortcuts.key_delete.clone(),
            Self::Rename => "F2".to_owned(),
        }
    }
    fn default_icon(self) -> Option<IconSource> {
        match self {
            Self::Cut => Some((&icons::SCISSOR).into()),
            Self::Copy => Some((&icons::COPY).into()),
            Self::Paste => Some((&icons::FILE_TEXT).into()),
            Self::SelectAll => None,
            Self::Delete => Some((&icons::DELETE).into()),
            Self::Rename => Some((&icons::EDIT).into()),
        }
    }
}

pub type ContextMenuOpenFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
pub type ContextMenuSelectFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
pub type ContextMenuActionFn = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;
pub type ContextMenuCheckFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

#[derive(Clone)]
enum ContextMenuItemKind {
    Action,
    Edit(StandardEditAction),
    Checkbox { checked: Option<bool>, default_checked: bool, on_change: Option<ContextMenuCheckFn> },
    Radio { group: String, checked: Option<bool>, default_checked: bool, on_change: Option<ContextMenuCheckFn> },
    Submenu { children: Vec<ContextMenuItem> },
    Divider,
    Group,
}

/// A single row, checkable/radio toggle, cascading submenu, section header, or divider.
#[derive(Clone)]
pub struct ContextMenuItem {
    id: String,
    kind: ContextMenuItemKind,
    label: Option<Slot>,
    icon: Option<IconSource>,
    shortcut: Option<String>,
    danger: bool,
    disabled: bool,
    close_on_select: bool,
    on_press: Option<ContextMenuActionFn>,
}

impl ContextMenuItem {
    fn base(id: impl Into<String>, kind: ContextMenuItemKind) -> Self {
        Self { id: id.into(), kind, label: None, icon: None, shortcut: None, danger: false, disabled: false, close_on_select: true, on_press: None }
    }

    pub fn new(id: impl Into<String>, label: impl Into<Slot>) -> Self { Self::base(id, ContextMenuItemKind::Action).label(label) }
    pub fn checkbox(id: impl Into<String>, label: impl Into<Slot>) -> Self {
        Self::base(id, ContextMenuItemKind::Checkbox { checked: None, default_checked: false, on_change: None }).label(label)
    }
    pub fn radio(id: impl Into<String>, group: impl Into<String>, label: impl Into<Slot>) -> Self {
        Self::base(id, ContextMenuItemKind::Radio { group: group.into(), checked: None, default_checked: false, on_change: None }).label(label)
    }
    pub fn submenu(id: impl Into<String>, label: impl Into<Slot>, children: impl IntoIterator<Item = ContextMenuItem>) -> Self {
        Self::base(id, ContextMenuItemKind::Submenu { children: children.into_iter().collect() }).label(label)
    }
    pub fn divider() -> Self { Self::base("", ContextMenuItemKind::Divider) }
    pub fn group(id: impl Into<String>, label: impl Into<Slot>) -> Self { Self::base(id, ContextMenuItemKind::Group).label(label).disabled(true) }
    /// Creates a localized standard desktop edit item resolving labels via [`DesktopLocale`].
    pub fn edit(action: StandardEditAction) -> Self {
        let mut item = Self::base(action.default_id(), ContextMenuItemKind::Edit(action));
        item.icon = action.default_icon();
        item.danger = action == StandardEditAction::Delete;
        item
    }
    pub fn cut() -> Self { Self::edit(StandardEditAction::Cut) }
    pub fn copy() -> Self { Self::edit(StandardEditAction::Copy) }
    pub fn paste() -> Self { Self::edit(StandardEditAction::Paste) }
    pub fn select_all() -> Self { Self::edit(StandardEditAction::SelectAll) }
    pub fn delete() -> Self { Self::edit(StandardEditAction::Delete) }
    pub fn rename() -> Self { Self::edit(StandardEditAction::Rename) }
    pub fn id(mut self, id: impl Into<String>) -> Self { self.id = id.into(); self }
    pub fn label(mut self, label: impl Into<Slot>) -> Self { self.label = Some(label.into()); self }
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.icon = Some(icon.into()); self }
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self { self.shortcut = Some(keys.into()); self }
    pub fn chord(mut self, chord: Chord) -> Self {
        let plat = if cfg!(target_os = "macos") { KeyPlatform::Mac } else { KeyPlatform::Windows };
        self.shortcut = Some(chord.label_on(plat));
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        match &mut self.kind { ContextMenuItemKind::Checkbox { checked: c, .. } | ContextMenuItemKind::Radio { checked: c, .. } => *c = Some(checked), _ => {} }
        self
    }
    pub fn default_checked(mut self, checked: bool) -> Self {
        match &mut self.kind { ContextMenuItemKind::Checkbox { default_checked: d, .. } | ContextMenuItemKind::Radio { default_checked: d, .. } => *d = checked, _ => {} }
        self
    }
    pub fn danger(mut self, danger: bool) -> Self { self.danger = danger; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn close_on_select(mut self, close: bool) -> Self { self.close_on_select = close; self }
    pub fn on_press<S: 'static>(mut self, handler: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let th = TxHandler::new(handler);
        self.on_press = Some(Rc::new(move |s, tx| th.call(s, tx)));
        self
    }
    pub fn on_press_any(mut self, handler: TxHandler) -> Self { self.on_press = Some(Rc::new(move |s, tx| handler.call(s, tx))); self }
    pub fn on_checked_change<S: 'static>(self, handler: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_checked_change_any(BoolHandler::new(handler))
    }
    pub fn on_checked_change_any(mut self, handler: BoolHandler) -> Self {
        let cb: ContextMenuCheckFn = Rc::new(move |s, val, tx| handler.call(s, val, tx));
        match &mut self.kind { ContextMenuItemKind::Checkbox { on_change, .. } | ContextMenuItemKind::Radio { on_change, .. } => *on_change = Some(cb), _ => {} }
        self
    }

    fn is_interactive(&self) -> bool { !self.disabled && !matches!(self.kind, ContextMenuItemKind::Divider | ContextMenuItemKind::Group) }
    fn is_submenu(&self) -> bool { matches!(self.kind, ContextMenuItemKind::Submenu { .. }) }
    fn has_check_or_radio(&self) -> bool { matches!(self.kind, ContextMenuItemKind::Checkbox { .. } | ContextMenuItemKind::Radio { .. }) }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct ContextMenuRtState {
    open: bool,
    anchor_xy: [f32; 2],
    active_path: Vec<String>,
    highlighted_id: Option<String>,
    submenu_sides: Vec<(String, Side)>,
    root_rect: Option<[f32; 4]>,
    submenu_rects: Vec<(String, [f32; 4])>,
    opened_via_keyboard: bool,
    trigger_focus_key: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ContextMenuSelectionRt {
    checks: BTreeMap<String, bool>,
    radios: BTreeMap<String, String>,
}

fn sel_store_key(menu_key: &str) -> String { format!("{menu_key}/sel") }

fn menu_row_key(menu_key: &str, depth: usize, prefix: &[String], id: &str) -> String {
    if prefix.is_empty() { format!("{menu_key}/d{depth}/{id}") } else { format!("{menu_key}/d{depth}/{}/{id}", prefix.join("/")) }
}

fn is_checked_effective(item: &ContextMenuItem, siblings: &[ContextMenuItem], sel: &ContextMenuSelectionRt) -> bool {
    match &item.kind {
        ContextMenuItemKind::Checkbox { checked, default_checked, .. } => {
            checked.unwrap_or_else(|| sel.checks.get(&item.id).copied().unwrap_or(*default_checked))
        }
        ContextMenuItemKind::Radio { group, checked, default_checked, .. } => {
            if let Some(c) = checked {
                *c
            } else if let Some(chosen) = sel.radios.get(group) {
                chosen == &item.id
            } else {
                siblings.iter().find(|it| matches!(&it.kind, ContextMenuItemKind::Radio { group: g, default_checked: true, .. } if g == group))
                    .map_or(*default_checked, |it| it.id == item.id)
            }
        }
        _ => false,
    }
}

fn items_at_path<'a>(root: &'a [ContextMenuItem], path: &[String]) -> Option<&'a [ContextMenuItem]> {
    let mut cur = root;
    for seg in path {
        cur = cur.iter().find_map(|it| match &it.kind {
            ContextMenuItemKind::Submenu { children } if !it.disabled && it.id == *seg => Some(children.as_slice()),
            _ => None,
        })?;
    }
    Some(cur)
}

fn first_enabled_id(items: &[ContextMenuItem]) -> Option<String> {
    items.iter().find(|it| it.is_interactive()).map(|it| it.id.clone())
}

fn step_highlighted(items: &[ContextMenuItem], current: Option<&str>, delta: isize) -> Option<String> {
    let ids: Vec<&str> = items.iter().filter(|it| it.is_interactive()).map(|it| it.id.as_str()).collect();
    if ids.is_empty() { return None; }
    let next = match current.and_then(|c| ids.iter().position(|id| *id == c)) {
        Some(i) => (i as isize + delta).rem_euclid(ids.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => ids.len() - 1,
    };
    Some(ids[next].to_owned())
}

fn update_highlight(store: &WidgetStore, scope: &str, menu_key: &str, id: Option<String>) {
    if let Some(target) = id {
        store.update(scope, menu_key, ContextMenuRtState::default, |st| st.highlighted_id = Some(target));
    }
}

fn open_submenu_at(store: &WidgetStore, scope: &str, menu_key: &str, item: &ContextMenuItem, children: &[ContextMenuItem]) {
    let child_first = first_enabled_id(children);
    store.update(scope, menu_key, ContextMenuRtState::default, |st| {
        st.active_path.push(item.id.clone());
        st.highlighted_id = child_first;
    });
}

fn finish_menu_close(
    store: &WidgetStore, scope: &str, menu_key: &str, controlled: Option<bool>,
    on_open: &Option<ContextMenuOpenFn>, mut s: StateAccess<'_>, tx: &mut Tx, restore_focus: bool,
) {
    let mut ret_key = None;
    store.update(scope, menu_key, ContextMenuRtState::default, |st| {
        if controlled.is_none() { st.open = false; }
        st.active_path.clear();
        st.highlighted_id = None;
        st.opened_via_keyboard = false;
        ret_key = st.trigger_focus_key.clone();
    });
    if let Some(cb) = on_open { cb(s.reborrow(), false, tx); }
    if restore_focus {
        if let Some(k) = ret_key { tx.return_focus(k, true); } else { tx.restore_menu_return_focus(); }
    } else {
        tx.blur();
    }
}

#[allow(clippy::too_many_arguments)]
fn activate_menu_item(
    item: &ContextMenuItem, siblings: &[ContextMenuItem], store: &WidgetStore, scope: &str,
    menu_key: &str, host: &Rc<dyn DesktopHost>, controlled: Option<bool>,
    on_open: &Option<ContextMenuOpenFn>, on_select: &Option<ContextMenuSelectFn>,
    mut s: StateAccess<'_>, tx: &mut Tx, restore_focus: bool,
) {
    if !item.is_interactive() { return; }
    let trigger_key = store.get::<ContextMenuRtState>(scope, menu_key).and_then(|st| st.trigger_focus_key);

    match &item.kind {
        ContextMenuItemKind::Checkbox { on_change, .. } => {
            let sel = store.get::<ContextMenuSelectionRt>(scope, &sel_store_key(menu_key)).unwrap_or_default();
            let next = !is_checked_effective(item, siblings, &sel);
            store.update(scope, &sel_store_key(menu_key), ContextMenuSelectionRt::default, |sel| { sel.checks.insert(item.id.clone(), next); });
            if let Some(cb) = on_change { cb(s.reborrow(), next, tx); }
        }
        ContextMenuItemKind::Radio { group, on_change, .. } => {
            store.update(scope, &sel_store_key(menu_key), ContextMenuSelectionRt::default, |sel| { sel.radios.insert(group.clone(), item.id.clone()); });
            if let Some(cb) = on_change { cb(s.reborrow(), true, tx); }
        }
        ContextMenuItemKind::Edit(action) => match action {
            StandardEditAction::Cut | StandardEditAction::Copy => {
                if let Some(txt) = tx.text_selection().map(|sel| sel.text()).filter(|t| !t.is_empty()) {
                    let _ = host.write_clipboard_text(&txt);
                }
            }
            StandardEditAction::Paste => { let _ = host.read_clipboard_text(); }
            StandardEditAction::SelectAll => { if let Some(ref k) = trigger_key { tx.select_all_text(k.clone()); } }
            StandardEditAction::Delete | StandardEditAction::Rename => {}
        },
        _ => {}
    }

    if let Some(cb) = &item.on_press { cb(s.reborrow(), tx); }
    if let Some(cb) = on_select { cb(s.reborrow(), &item.id, tx); }
    if item.close_on_select {
        finish_menu_close(store, scope, menu_key, controlled, on_open, s, tx, restore_focus);
    }
}

/// Pointer-anchored desktop context menu overlay and interaction builder.
#[derive(Clone)]
pub struct ContextMenu {
    key: String,
    items: Vec<ContextMenuItem>,
    open: Option<bool>,
    on_open_change: Option<ContextMenuOpenFn>,
    on_select: Option<ContextMenuSelectFn>,
    min_width: Option<f32>,
    max_width: Option<f32>,
    max_height: Option<f32>,
    empty_text: Option<Slot>,
    trigger_focus_key: Option<String>,
    platform: KeyPlatform,
    parts: PartModifiers<ContextMenuPart>,
}

impl ContextMenu {
    /// Creates a new pointer-anchored context menu scoped by `key`.
    pub fn new(key: impl Into<String>) -> Self {
        let platform = if cfg!(target_os = "macos") { KeyPlatform::Mac } else { KeyPlatform::Windows };
        Self {
            key: key.into(), items: Vec::new(), open: None, on_open_change: None, on_select: None,
            min_width: None, max_width: None, max_height: None, empty_text: None,
            trigger_focus_key: None, platform, parts: PartModifiers::new(),
        }
    }

    pub fn item(mut self, item: ContextMenuItem) -> Self { self.items.push(item); self }
    pub fn items(mut self, items: impl IntoIterator<Item = ContextMenuItem>) -> Self { self.items.extend(items); self }
    /// Appends localized `Cut`, `Copy`, `Paste`, `Divider`, `Select All` edit items.
    pub fn standard_edit(self) -> Self {
        self.items([ContextMenuItem::cut(), ContextMenuItem::copy(), ContextMenuItem::paste(), ContextMenuItem::divider(), ContextMenuItem::select_all()])
    }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn min_width(mut self, w: f32) -> Self { self.min_width = Some(w.max(80.0)); self }
    pub fn max_width(mut self, w: f32) -> Self { self.max_width = Some(w.max(120.0)); self }
    pub fn max_height(mut self, h: f32) -> Self { self.max_height = Some(h.max(80.0)); self }
    pub fn empty_text(mut self, text: impl Into<Slot>) -> Self { self.empty_text = Some(text.into()); self }
    pub fn trigger_focus_key(mut self, key: impl Into<String>) -> Self { self.trigger_focus_key = Some(key.into()); self }
    pub fn platform(mut self, platform: KeyPlatform) -> Self { self.platform = platform; self }
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let bh = BoolHandler::new(f);
        self.on_open_change = Some(Rc::new(move |s, open, tx| bh.call(s, open, tx)));
        self
    }
    pub fn on_open_change_any(mut self, handler: ContextMenuOpenFn) -> Self { self.on_open_change = Some(handler); self }
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }
    pub fn on_select_any(mut self, handler: ContextMenuSelectFn) -> Self { self.on_select = Some(handler); self }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self { self.parts.push_root(f); self }
    pub fn map_part(mut self, part: ContextMenuPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self { self.parts.push_part(part, f); self }
    pub fn parts(mut self, parts: PartModifiers<ContextMenuPart>) -> Self { self.parts.extend_from(parts); self }

    #[allow(clippy::too_many_arguments)]
    fn build_item_row(
        &self, cx: &UiCtx, item: &ContextMenuItem, depth: usize, prefix: &[String], siblings: &[ContextMenuItem],
        sel: &ContextMenuSelectionRt, rt: &ContextMenuRtState, show_check: bool, show_icon: bool,
    ) -> El {
        let (theme, dl) = (cx.theme(), cx.locale_ext::<DesktopLocale>());
        let rkey = menu_row_key(&self.key, depth, prefix, &item.id);
        if matches!(item.kind, ContextMenuItemKind::Divider) {
            return self.parts.apply_part(ContextMenuPart::Divider, el().key(format!("{}/div-{depth}", self.key)).role("separator").w_full().h(1.0).mt(2.0).mb(2.0).fill(theme.color_split), theme);
        }
        if matches!(item.kind, ContextMenuItemKind::Group) {
            let hdr_el = item.label.as_ref().map_or_else(|| text("").font(theme.font_sm()), |s| s.render_styled(cx, theme.font_sm(), theme.color_text_tertiary));
            return self.parts.apply_part(ContextMenuPart::GroupHeader, row().key(rkey).px(theme.padding_xs).py(2.0).child(hdr_el), theme);
        }

        let is_hl = rt.highlighted_id.as_deref() == Some(item.id.as_str()) || rt.active_path.get(depth).is_some_and(|id| id == &item.id);
        let is_checked = is_checked_effective(item, siblings, sel);
        let ink = if item.disabled { theme.color_text_disabled } else if item.danger { theme.error.base } else { theme.color_text };
        let role = match &item.kind { ContextMenuItemKind::Checkbox { .. } => "menuitemcheckbox", ContextMenuItemKind::Radio { .. } => "menuitemradio", _ => "menuitem" };

        let mut r = row().key(rkey.clone()).role(role).w_full().min_h(theme.control_height_sm.max(24.0)).px(theme.padding_xs).gap(theme.margin_xs).radius(theme.border_radius_sm).center_y();
        if matches!(item.kind, ContextMenuItemKind::Checkbox { .. } | ContextMenuItemKind::Radio { .. }) { r = r.checked(is_checked); }
        if item.is_submenu() { r = r.has_popup(HasPopup::Menu).expanded(rt.active_path.get(depth).is_some_and(|id| id == &item.id)); }
        r = if is_hl && !item.disabled { r.fill(theme.color_bg_text_hover).focus_selected(true) } else { r.fill(Color::TRANSPARENT) };
        r = if item.disabled { r.aria_disabled(true).cursor(Cursor::NotAllowed) } else {
            r.cursor(Cursor::Pointer).hover_fill(if item.danger { theme.error.bg_hover } else { theme.color_bg_text_hover })
        };

        if show_check {
            let mut ind = el().w(14.0).h(14.0).center().shrink_by(0.0);
            if is_checked {
                ind = match &item.kind {
                    ContextMenuItemKind::Checkbox { .. } => ind.child(AntIcon::new(&icons::CHECK).size(12.0).color(theme.primary.base).build(cx).key(format!("{rkey}/checked"))),
                    ContextMenuItemKind::Radio { .. } => ind.child(ConcentricRing::new(10.0, 2.5, theme.primary.base, theme.color_bg_elevated).key(format!("{rkey}/checked")).center_dot(4.0, theme.primary.base).build()),
                    _ => ind,
                };
            }
            r = r.child(self.parts.apply_part(ContextMenuPart::CheckIndicator, ind, theme));
        }
        if show_icon {
            let mut ib = el().w(14.0).h(14.0).center().shrink_by(0.0);
            if let Some(ref ic) = item.icon { ib = ib.child(AntIcon::new(ic.clone()).size(14.0).color(ink).build(cx)); }
            r = r.child(self.parts.apply_part(ContextMenuPart::Icon, ib, theme));
        }

        let lbl = match (&item.label, &item.kind) {
            (Some(slot), _) => slot.render_styled(cx, theme.font_base(), ink),
            (None, ContextMenuItemKind::Edit(act)) => text(act.resolve_label(&dl).to_owned()).font(theme.font_base()).color(ink),
            (None, _) => text(item.id.clone()).font(theme.font_base()).color(ink),
        };
        r = r.child(self.parts.apply_part(ContextMenuPart::Label, el().grow(1.0).min_w(0.0).child(lbl.truncate()), theme));

        let hint = item.shortcut.clone().or_else(|| match &item.kind { ContextMenuItemKind::Edit(act) => Some(act.default_shortcut(self.platform, &dl)), _ => None });
        if let Some(h) = hint {
            r = r.shortcut_hint(h.clone());
            let h_el = text(h).font(theme.font_tabular(theme.font_size_sm)).color(if item.disabled { theme.color_text_disabled } else { theme.color_text_tertiary }).ml(theme.margin_sm).shrink_by(0.0);
            r = r.child(self.parts.apply_part(ContextMenuPart::ShortcutHint, h_el, theme));
        }
        if item.is_submenu() {
            let arr = AntIcon::new(&icons::RIGHT).size(11.0).color(if item.disabled { theme.color_text_disabled } else { theme.color_text_tertiary }).build(cx);
            r = r.child(self.parts.apply_part(ContextMenuPart::SubmenuArrow, el().ml(theme.margin_xs).shrink_by(0.0).child(arr), theme));
        }

        if !item.disabled {
            let (store, scope, mkey, iid, is_sub) = (cx.store().clone(), cx.scope().to_owned(), self.key.clone(), item.id.clone(), item.is_submenu());
            r = r.on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
                if !inside { tx.live_only(); return; }
                let mut changed = false;
                store.update(&scope, &mkey, ContextMenuRtState::default, |st| {
                    if st.highlighted_id.as_deref() != Some(iid.as_str()) { st.highlighted_id = Some(iid.clone()); changed = true; }
                    if is_sub && st.active_path.get(depth).map(String::as_str) != Some(iid.as_str()) {
                        st.active_path.truncate(depth); st.active_path.push(iid.clone()); changed = true;
                    } else if !is_sub && st.active_path.len() > depth { st.active_path.truncate(depth); changed = true; }
                });
                if !changed { tx.live_only(); }
            }));
            if !is_sub {
                let (store, scope, mkey, host, ctrl, oc, os, it, sibs) = (
                    cx.store().clone(), cx.scope().to_owned(), self.key.clone(), Rc::clone(cx.host()),
                    self.open, self.on_open_change.clone(), self.on_select.clone(), item.clone(), siblings.to_vec(),
                );
                r = r.on_press(TxHandler::from_erased(move |s, tx| activate_menu_item(&it, &sibs, &store, &scope, &mkey, &host, ctrl, &oc, &os, s, tx, false)));
            }
        }
        self.parts.apply_part(ContextMenuPart::Item, r, theme)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_menu_card(&self, cx: &UiCtx, card_key: String, items: &[ContextMenuItem], depth: usize, prefix: &[String], sel: &ContextMenuSelectionRt, rt: &ContextMenuRtState) -> El {
        let (theme, dl) = (cx.theme(), cx.locale_ext::<DesktopLocale>());
        let (show_check, show_icon) = (items.iter().any(|it| it.has_check_or_radio()), items.iter().any(|it| it.icon.is_some()));
        let mut card = col().key(card_key).role("menu").padding(4.0).gap(2.0).min_w(self.min_width.unwrap_or(180.0)).max_w(self.max_width.unwrap_or(320.0)).radius(theme.border_radius_lg).fill(theme.color_bg_elevated);
        if let Some(mh) = self.max_height { card = card.max_h(mh).scroll(ScrollSpec::default()); }
        if theme.dark { card = card.border(1.0, theme.color_border_secondary); }
        card = theme.apply_shadow(card, &theme.box_shadow_secondary);

        if items.is_empty() {
            let empty_el = match &self.empty_text {
                Some(slot) => slot.render_styled(cx, theme.font_base(), theme.color_text_tertiary),
                None => text(dl.context_menu.empty_text.clone()).font(theme.font_base()).color(theme.color_text_tertiary),
            };
            card = card.child(self.parts.apply_part(ContextMenuPart::Empty, el().px(theme.padding_xs).py(theme.padding_xs).center().child(empty_el), theme));
        } else {
            for (idx, item) in items.iter().enumerate() {
                let mut row_el = self.build_item_row(cx, item, depth, prefix, items, sel, rt, show_check, show_icon);
                if matches!(item.kind, ContextMenuItemKind::Divider) { row_el = row_el.key(format!("{}/d{depth}/div-{idx}", self.key)); }
                card = card.child(row_el);
            }
        }
        self.parts.apply_part(if depth == 0 { ContextMenuPart::Menu } else { ContextMenuPart::Submenu }, card, theme)
    }

    fn key_layer_handler(&self, cx: &UiCtx) -> KeyHandler {
        let (store, scope, mkey, host) = (cx.store().clone(), cx.scope().to_owned(), self.key.clone(), Rc::clone(cx.host()));
        let (ctrl, oc, os, items) = (self.open, self.on_open_change.clone(), self.on_select.clone(), self.items.clone());

        KeyHandler::from_erased(move |s, ev: &KeyEvent, tx: &mut Tx| -> bool {
            if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) { return false; }
            let rt = store.get::<ContextMenuRtState>(&scope, &mkey).unwrap_or_default();
            let depth_items = items_at_path(&items, &rt.active_path).unwrap_or(&[]);

            match &ev.key {
                Key::Escape => { finish_menu_close(&store, &scope, &mkey, ctrl, &oc, s, tx, true); true }
                Key::Down => { update_highlight(&store, &scope, &mkey, step_highlighted(depth_items, rt.highlighted_id.as_deref(), 1)); true }
                Key::Up => { update_highlight(&store, &scope, &mkey, step_highlighted(depth_items, rt.highlighted_id.as_deref(), -1)); true }
                Key::Home => { update_highlight(&store, &scope, &mkey, first_enabled_id(depth_items)); true }
                Key::End => { update_highlight(&store, &scope, &mkey, step_highlighted(depth_items, None, -1)); true }
                Key::Right => {
                    let Some(hid) = rt.highlighted_id.as_deref() else { return false; };
                    let Some(item) = depth_items.iter().find(|it| it.id == hid && it.is_interactive()) else { return false; };
                    if let ContextMenuItemKind::Submenu { children } = &item.kind { open_submenu_at(&store, &scope, &mkey, item, children); return true; }
                    false
                }
                Key::Left if !rt.active_path.is_empty() => {
                    store.update(&scope, &mkey, ContextMenuRtState::default, |st| if let Some(pid) = st.active_path.pop() { st.highlighted_id = Some(pid); });
                    true
                }
                Key::Enter => {
                    let Some(hid) = rt.highlighted_id.as_deref() else { return false; };
                    let Some(item) = depth_items.iter().find(|it| it.id == hid && it.is_interactive()) else { return false; };
                    if let ContextMenuItemKind::Submenu { children } = &item.kind { open_submenu_at(&store, &scope, &mkey, item, children); }
                    else { activate_menu_item(item, depth_items, &store, &scope, &mkey, &host, ctrl, &oc, &os, s, tx, true); }
                    true
                }
                Key::Text(t) if t == " " => {
                    let Some(hid) = rt.highlighted_id.as_deref() else { return false; };
                    let Some(item) = depth_items.iter().find(|it| it.id == hid && it.is_interactive() && !it.is_submenu()) else { return false; };
                    activate_menu_item(item, depth_items, &store, &scope, &mkey, &host, ctrl, &oc, &os, s, tx, true);
                    true
                }
                _ => false,
            }
        })
    }

    fn close_tx_handler(&self, cx: &UiCtx, restore_focus: bool) -> TxHandler {
        let (store, scope, mkey, ctrl, oc) = (cx.store().clone(), cx.scope().to_owned(), self.key.clone(), self.open, self.on_open_change.clone());
        TxHandler::from_erased(move |s, tx| finish_menu_close(&store, &scope, &mkey, ctrl, &oc, s, tx, restore_focus))
    }

    fn emit_open_overlays(&self, cx: &UiCtx, rt: &ContextMenuRtState, trigger_key: &str) {
        let (theme, dl) = (cx.theme(), cx.locale_ext::<DesktopLocale>());
        let sel = cx.store().get::<ContextMenuSelectionRt>(cx.scope(), &sel_store_key(&self.key)).unwrap_or_default();
        let probe_key = format!("{}/anchor-probe", self.key);
        cx.push_popup(el().key(probe_key.clone()).role("none").a11y_hidden().absolute(rt.anchor_xy[0], rt.anchor_xy[1]).w(1.0).h(1.0));
        cx.push_popup(self.parts.apply_part(ContextMenuPart::Scrim, scrim_handler(format!("{}/scrim", self.key), self.close_tx_handler(cx, false)), theme));

        let (store, scope, mkey) = (cx.store().clone(), cx.scope().to_owned(), self.key.clone());
        let root_card = FloatingPlacement::new(HeadlessPlacement::BottomStart).gap(0.0).margin(8.0)
            .apply(self.build_menu_card(cx, format!("{}/menu", self.key), &self.items, 0, &[], &sel, rt), &probe_key);
        let root_card = MotionPrimitives::popup_transition(root_card, AntPlacement::BottomLeft, theme)
            .focus_return(trigger_key.to_owned())
            .on_escape_handler(self.close_tx_handler(cx, true))
            .key_layer_handler(self.key_layer_handler(cx))
            .on_layout_any(move |rect, tx| {
                store.update(&scope, &mkey, ContextMenuRtState::default, |st| st.root_rect = Some(rect));
                tx.live_only();
            });
        cx.push_popup(root_card);

        let mut parent_items: &[ContextMenuItem] = &self.items;
        let mut prefix: Vec<String> = Vec::new();
        for (depth_idx, sub_id) in rt.active_path.iter().enumerate() {
            let Some(ContextMenuItem { kind: ContextMenuItemKind::Submenu { children }, .. }) = parent_items.iter().find(|it| it.id == *sub_id && !it.disabled) else { break; };
            let parent_row_key = menu_row_key(&self.key, depth_idx, &prefix, sub_id);
            prefix.push(sub_id.clone());
            let sub_key = format!("{}/sub/{}", self.key, prefix.join("/"));
            let est_side = rt.submenu_sides.iter().find(|(k, _)| k == &sub_key).map(|(_, s)| *s).unwrap_or_else(|| {
                let near_r = rt.root_rect.map_or(rt.anchor_xy[0] + 360.0 > theme.viewport_width, |rr| rr[0] + rr[2] + 190.0 > theme.viewport_width - 8.0);
                if near_r { Side::Left } else { Side::Right }
            });
            let facing_side = if est_side == Side::Left { Side::Right } else { Side::Left };
            let (st, sc, mk, sk) = (cx.store().clone(), cx.scope().to_owned(), self.key.clone(), sub_key.clone());
            let p_key = (depth_idx > 0).then(|| format!("{}/sub/{}", self.key, prefix[..depth_idx].join("/")));
            let sub_card = self.build_menu_card(cx, sub_key.clone(), children, depth_idx + 1, &prefix, &sel, rt)
                .label(dl.context_menu.submenu_aria.clone())
                .on_layout_any(move |sub_rect, tx| {
                    let mut flipped = false;
                    st.update(&sc, &mk, ContextMenuRtState::default, |s| {
                        let parent_rect = p_key.as_deref().map_or(s.root_rect, |pk| s.submenu_rects.iter().find(|(k, _)| k == pk).map(|(_, r)| *r));
                        let side = resolve_submenu_side(parent_rect, s.anchor_xy, sub_rect);
                        if let Some(pos) = s.submenu_rects.iter_mut().find(|(k, _)| k == &sk) { pos.1 = sub_rect; } else { s.submenu_rects.push((sk.clone(), sub_rect)); }
                        if let Some(pos) = s.submenu_sides.iter_mut().find(|(k, _)| k == &sk) {
                            if pos.1 != side { pos.1 = side; flipped = true; }
                        } else { s.submenu_sides.push((sk.clone(), side)); flipped = true; }
                    });
                    if !flipped { tx.live_only(); }
                });
            let shell = FloatingPlacement::new(HeadlessPlacement::RightStart).gap(0.0).margin(8.0)
                .apply(PopupFrame::hover_bridge_shell(format!("{sub_key}/bridge"), facing_side, 2.0, sub_card), &parent_row_key);
            cx.push_popup(MotionPrimitives::popup_transition(shell, AntPlacement::RightTop, theme));
            parent_items = children;
        }
    }

    /// Attaches secondary-press (right-click / `Shift+F10` / `Menu`) context menu behavior onto
    /// `target` and emits any open overlay popups into `cx.push_popup(...)`.
    pub fn attach(self, cx: &UiCtx, mut target: El) -> El {
        let trigger_key = self.trigger_focus_key.clone().or_else(|| target.key_ref().map(str::to_owned)).unwrap_or_else(|| format!("{}-trigger", self.key));
        if target.key_ref().is_none() { target = target.key(trigger_key.clone()); }
        let (st_c, sc_c, mkey, ctrl, oc, items_snap, trig) = (
            cx.store().clone(), cx.scope().to_owned(), self.key.clone(), self.open, self.on_open_change.clone(), self.items.clone(), trigger_key.clone(),
        );
        target = target.chain_on_secondary_press_local_handler(PointerHandler::from_erased(move |mut s, ev: PointerEvent, tx: &mut Tx| {
            tx.save_menu_return_focus();
            let (win, by_keys) = (ev.window(), tx.by_keys());
            let first_id = if by_keys { first_enabled_id(&items_snap) } else { None };
            st_c.update(&sc_c, &mkey, ContextMenuRtState::default, |rt| {
                rt.anchor_xy = [win.x, win.y]; rt.active_path.clear(); rt.submenu_sides.clear(); rt.submenu_rects.clear();
                rt.root_rect = None; rt.opened_via_keyboard = by_keys; rt.highlighted_id = first_id.clone();
                rt.trigger_focus_key = Some(trig.clone());
                if ctrl.is_none() { rt.open = true; }
            });
            if let Some(cb) = &oc { cb(s.reborrow(), true, tx); }
        }));
        let controlled_rt = self.open.map(|open| ContextMenuRtState { open, ..Default::default() });
        let rt_state = cx.store().resolve_state(cx.scope(), &self.key, controlled_rt.as_ref(), ContextMenuRtState::default);
        if self.open.unwrap_or(rt_state.open) { self.emit_open_overlays(cx, &rt_state, &trigger_key); }
        self.parts.apply_root(target, cx.theme())
    }
}

/// Convenience wrapper area component binding a [`ContextMenu`] around a child subtree.
pub struct ContextMenuArea { key: String, content: El, menu: ContextMenu, focusable: bool }

impl ContextMenuArea {
    pub fn new(key: impl Into<String>, content: El) -> Self {
        let k: String = key.into();
        Self { menu: ContextMenu::new(format!("{k}/menu")), key: k, content, focusable: true }
    }
    pub fn menu(mut self, menu: ContextMenu) -> Self { self.menu = menu; self }
    pub fn items(mut self, items: impl IntoIterator<Item = ContextMenuItem>) -> Self { self.menu = self.menu.items(items); self }
    pub fn standard_edit(mut self) -> Self { self.menu = self.menu.standard_edit(); self }
    pub fn focusable(mut self, focusable: bool) -> Self { self.focusable = focusable; self }
    pub fn build(self, cx: &UiCtx) -> El {
        let trigger_key = format!("{}-trigger", self.key);
        let mut area = el().key(trigger_key.clone()).role("region").child(self.content);
        if self.focusable { area = area.focusable(true).keyboard_focus_only(); }
        self.menu.trigger_focus_key(trigger_key).attach(cx, area)
    }
}

/// Extension trait adding `.with_context_menu(&cx, menu)` directly onto any [`El`].
pub trait ContextMenuExt { fn with_context_menu(self, cx: &UiCtx, menu: ContextMenu) -> El; }
impl ContextMenuExt for El { fn with_context_menu(self, cx: &UiCtx, menu: ContextMenu) -> El { menu.attach(cx, self) } }

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use rune::{Key, el, text};
    use super::*;
    use antd_primitives::testing::RuneTestHarness;
    use antd_primitives::testing::assertions::{assert_focus_returned, assert_no_sticky_mouse_focus};
    use antd_tokens::locale::AntLocale;

    #[test]
    fn right_click_near_bottom_right_clamps_and_flips_inside_viewport() {
        let mut h = RuneTestHarness::new((), |_, ui| {
            let menu = ContextMenu::new("edge-ctx").items([
                ContextMenuItem::copy(), ContextMenuItem::paste(),
                ContextMenuItem::submenu("more", "More", [ContextMenuItem::new("sub-a", "Action A")]),
            ]);
            el().key("edge-area").w_full().h_full().with_context_menu(ui, menu)
        }, (400.0, 300.0));

        h.right_click_at((380.0, 285.0));
        let els = h.elements();
        let menu_el = els.iter().find(|e| !e.exiting && e.key.as_deref() == Some("edge-ctx/menu")).expect("menu open");
        assert!(menu_el.rect[0] >= 8.0 && menu_el.rect[0] + menu_el.rect[2] <= 392.0, "x clamped: {:?}", menu_el.rect);
        assert!(menu_el.rect[1] >= 8.0 && menu_el.rect[1] + menu_el.rect[3] <= 292.0, "y flipped: {:?}", menu_el.rect);

        h.press_key(Key::Down); h.press_key(Key::Down); h.press_key(Key::Down); h.press_key(Key::Right);
        let els2 = h.elements();
        let parent_r = els2.iter().find(|e| !e.exiting && e.key.as_deref() == Some("edge-ctx/menu")).unwrap().rect;
        let sub_r = els2.iter().find(|e| !e.exiting && e.key.as_deref() == Some("edge-ctx/sub/more")).unwrap().rect;
        assert!(sub_r[0] < parent_r[0], "submenu flipped left: sub={sub_r:?} parent={parent_r:?}");

        h.click_at(20.0, 20.0);
        assert_no_sticky_mouse_focus(h.runtime());
        assert!(h.elements().into_iter().all(|e| e.exiting || e.key.as_deref() != Some("edge-ctx/menu")));
        assert!(h.next_wake().is_none(), "ContextMenu must idle at 0 FPS once dismissed");
    }

    #[test]
    fn cascading_submenu_keyboard_traversal_and_escape_focus_return() {
        let picked: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let picked_ref = Rc::clone(&picked);
        let mut h = RuneTestHarness::new((), move |_, ui| {
            let p = Rc::clone(&picked_ref);
            let menu = ContextMenu::new("nav-ctx")
                .item(ContextMenuItem::new("open", "Open"))
                .item(ContextMenuItem::submenu("share", "Share", [ContextMenuItem::new("email", "Email"), ContextMenuItem::new("link", "Copy Link")]))
                .on_select(move |_: &mut (), id, _| p.borrow_mut().push(id.to_owned()));
            ContextMenuArea::new("nav-area", text("Doc").key("doc-label")).menu(menu).build(ui)
        }, (480.0, 320.0));

        h.right_click_key("nav-area-trigger");
        h.press_key(Key::Down); h.press_key(Key::Down); h.press_key(Key::Right);
        assert!(h.elements().iter().any(|e| !e.exiting && e.key.as_deref() == Some("nav-ctx/sub/share")));
        h.press_key(Key::Left);
        assert!(h.elements().iter().all(|e| e.exiting || e.key.as_deref() != Some("nav-ctx/sub/share")));
        h.press_key(Key::Right); h.press_key(Key::Down); h.press_key(Key::Enter);
        assert_eq!(*picked.borrow(), vec!["link".to_string()]);
        assert_focus_returned(h.runtime(), "nav-area-trigger");

        h.right_click_key("nav-area-trigger");
        assert!(h.elements().iter().any(|e| !e.exiting && e.key.as_deref() == Some("nav-ctx/menu")));
        h.press_key(Key::Escape);
        assert!(h.elements().iter().all(|e| e.exiting || e.key.as_deref() != Some("nav-ctx/menu")));
        assert_focus_returned(h.runtime(), "nav-area-trigger");
    }

    #[test]
    fn checkable_radio_and_localized_standard_edit_actions() {
        let (paste_reads, wrap_val) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(false)));
        let (pr_ref, wv_ref) = (Rc::clone(&paste_reads), Rc::clone(&wrap_val));
        let mut h = RuneTestHarness::new((), move |_, ui| {
            let (pr, wv, host) = (Rc::clone(&pr_ref), Rc::clone(&wv_ref), Rc::clone(ui.host()));
            let menu = ContextMenu::new("edit-ctx").items([
                ContextMenuItem::cut(), ContextMenuItem::copy(), ContextMenuItem::select_all(), ContextMenuItem::divider(),
                ContextMenuItem::checkbox("wrap", "Word Wrap").on_checked_change(move |_: &mut (), v, _| wv.set(v)),
                ContextMenuItem::radio("lf", "eol", "LF").default_checked(true),
                ContextMenuItem::radio("crlf", "eol", "CRLF"),
                ContextMenuItem::paste().on_press(move |_: &mut (), _| {
                    if host.read_clipboard_text().as_deref() == Some("hello-clip") { pr.set(pr.get() + 1); }
                }),
            ]);
            ContextMenuArea::new("edit-area", text("Editor")).menu(menu).build(ui)
        }, (520.0, 420.0));
        h.host().set_clipboard_text("hello-clip");

        h.right_click_key("edit-area-trigger");
        let texts_en: Vec<String> = h.elements().into_iter().filter(|e| !e.exiting).filter_map(|e| e.text).collect();
        for expected in ["Cut", "Copy", "Paste", "Select All"] { assert!(texts_en.iter().any(|t| t == expected), "missing {expected}"); }
        h.click_key("edit-ctx/d0/wrap");
        assert!(wrap_val.get());

        h.set_locale(AntLocale::zh_cn());
        h.right_click_key("edit-area-trigger");
        let els_zh = h.elements();
        assert!(els_zh.iter().any(|e| !e.exiting && e.key.as_deref() == Some("edit-ctx/d0/wrap/checked")));
        let texts_zh: Vec<String> = els_zh.iter().filter(|e| !e.exiting).filter_map(|e| e.text.clone()).collect();
        for expected in ["剪切", "复制", "粘贴", "全选"] { assert!(texts_zh.iter().any(|t| t == expected), "missing zh-CN {expected}"); }

        h.click_key("edit-ctx/d0/crlf");
        h.right_click_key("edit-area-trigger");
        assert!(h.elements().iter().any(|e| !e.exiting && e.key.as_deref() == Some("edit-ctx/d0/crlf/checked")));
        h.press_key(Key::Up);
        h.press_key(Key::Enter);
        assert_eq!(paste_reads.get(), 1);
    }
}
