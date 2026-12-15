//! Cross-platform keyboard shortcut chords, conflict detection, localized formatting,
//! and focus-scoped shortcut dispatch ([`KeyChord`], [`ShortcutConflict`], [`ShortcutRegistry`]).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::str::FromStr;

use rune::{
    ActionHandler, ActionScope, BoolHandler, Chord, ChordError, ChordKey, ChordMod, El, KeyBinding,
    KeyEvent, KeyHandler, KeyPlatform, KeyPredicate, KeySequence, Keymap, Mods, StateAccess, Tx,
    TxHandler,
};

use antd_primitives::context::UiCtx;
use antd_primitives::store::WidgetStore;

use crate::locale::{DesktopLocale, ShortcutLocale};

const ACTIVE_SCOPES_STORE_KEY: &str = "__antd_desktop_shortcut_active_scopes";

/// Target desktop platform used to resolve logical `Mod` shortcuts and format key labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlatformTarget {
    Windows,
    Mac,
    Linux,
}

impl PlatformTarget {
    pub const fn current() -> Self {
        match KeyPlatform::current() {
            KeyPlatform::Mac => Self::Mac,
            KeyPlatform::Windows => Self::Windows,
            KeyPlatform::Linux => Self::Linux,
        }
    }

    pub const fn is_mac(self) -> bool { matches!(self, Self::Mac) }

    pub const fn to_rune(self) -> KeyPlatform {
        match self {
            Self::Windows => KeyPlatform::Windows,
            Self::Mac => KeyPlatform::Mac,
            Self::Linux => KeyPlatform::Linux,
        }
    }
}

impl From<KeyPlatform> for PlatformTarget {
    fn from(platform: KeyPlatform) -> Self {
        match platform {
            KeyPlatform::Mac => Self::Mac,
            KeyPlatform::Windows => Self::Windows,
            KeyPlatform::Linux => Self::Linux,
        }
    }
}

impl From<PlatformTarget> for KeyPlatform {
    fn from(target: PlatformTarget) -> Self { target.to_rune() }
}

/// Cross-platform key chord wrapping [`rune::Chord`] with logical `Mod` resolution,
/// conflict comparison, and localized label formatting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyChord(Chord);

impl KeyChord {
    pub fn parse(spec: &str) -> Result<Self, ChordError> { Chord::parse(spec).map(Self) }
    pub const fn new(key: ChordKey) -> Self { Self(Chord::new(key)) }
    pub const fn char(ch: char) -> Self { Self(Chord::new(ChordKey::Char(ch))) }
    pub const fn mod_key(ch: char) -> Self { Self(Chord::new(ChordKey::Char(ch)).with(ChordMod::Primary)) }
    pub const fn from_chord(chord: Chord) -> Self { Self(chord) }
    pub const fn as_chord(self) -> Chord { self.0 }
    pub const fn with(self, modifier: ChordMod) -> Self { Self(self.0.with(modifier)) }
    pub const fn with_mod(self) -> Self { self.with(ChordMod::Primary) }
    pub const fn with_ctrl(self) -> Self { self.with(ChordMod::Ctrl) }
    pub const fn with_alt(self) -> Self { self.with(ChordMod::Alt) }
    pub const fn with_shift(self) -> Self { self.with(ChordMod::Shift) }
    pub const fn with_super(self) -> Self { self.with(ChordMod::Super) }
    pub fn key(self) -> ChordKey { self.0.key() }
    pub fn has(self, modifier: ChordMod) -> bool { self.0.has(modifier) }
    pub fn has_mod(self) -> bool { self.0.has(ChordMod::Primary) }
    pub fn same_keys(self, other: Self, platform: PlatformTarget) -> bool { self.0.same_keys(&other.0, platform.to_rune()) }
    pub fn matches(self, ev: &KeyEvent) -> bool { self.0.matches(ev) }
    pub fn matches_on(self, ev: &KeyEvent, platform: PlatformTarget) -> bool { self.0.matches_on(ev, platform.to_rune()) }
    pub fn matches_tx(self, ev: &KeyEvent, tx: &Tx) -> bool { self.0.matches_tx(ev, tx) }
    pub fn matches_tx_on(self, ev: &KeyEvent, tx: &Tx, platform: PlatformTarget) -> bool { self.0.matches_tx_on(ev, tx, platform.to_rune()) }

    /// Synthesizes Rune [`Mods`] representing this chord's modifiers on `platform`.
    pub fn mods_for(self, platform: PlatformTarget) -> Mods {
        let mut mods = Mods::NONE;
        for m in self.0.mods_on(platform.to_rune()) {
            match m {
                ChordMod::Primary => {
                    if platform.is_mac() { mods.logo = true; } else { mods.ctrl = true; }
                }
                ChordMod::Ctrl => mods.ctrl = true,
                ChordMod::Alt => mods.alt = true,
                ChordMod::Shift => mods.shift = true,
                ChordMod::Super => {
                    mods.logo = true;
                }
                ChordMod::Hyper => {}
            }
        }
        mods
    }

    /// Returns ordered keycap strings (modifiers followed by key) formatted for `platform` and `locale`.
    pub fn format_keycaps_for(self, platform: PlatformTarget, locale: &ShortcutLocale) -> Vec<String> {
        let rune_mods = self.0.mods_on(platform.to_rune());
        let has_mod = |target: ChordMod| rune_mods.contains(&target);
        let mut caps = Vec::new();
        if platform.is_mac() {
            if has_mod(ChordMod::Primary) { caps.push(locale.mac_meta.clone()); }
            if has_mod(ChordMod::Ctrl) { caps.push(locale.mac_ctrl.clone()); }
            if has_mod(ChordMod::Alt) { caps.push(locale.mac_alt.clone()); }
            if has_mod(ChordMod::Shift) { caps.push(locale.mac_shift.clone()); }
        } else {
            if has_mod(ChordMod::Primary) { caps.push(locale.mod_ctrl.clone()); }
            if has_mod(ChordMod::Alt) { caps.push(locale.mod_alt.clone()); }
            if has_mod(ChordMod::Shift) { caps.push(locale.mod_shift.clone()); }
            if has_mod(ChordMod::Super) { caps.push(locale.mod_meta.clone()); }
        }
        if has_mod(ChordMod::Hyper) { caps.push("Hyper".to_owned()); }
        caps.push(format_chord_key(self.0.key(), platform, locale));
        caps
    }

    /// Formats this chord into a display label (`"Ctrl+Shift+K"` on Windows/Linux, `"⌘⇧K"` on macOS).
    pub fn format_for(self, platform: PlatformTarget, locale: &ShortcutLocale) -> String {
        let caps = self.format_keycaps_for(platform, locale);
        if platform.is_mac() { caps.concat() } else { caps.join("+") }
    }

    pub fn format(self, cx: &UiCtx) -> String { self.format_on(PlatformTarget::current(), cx) }

    pub fn format_on(self, platform: PlatformTarget, cx: &UiCtx) -> String {
        self.format_for(platform, &cx.locale_ext::<DesktopLocale>().shortcuts)
    }
}

fn format_chord_key(key: ChordKey, platform: PlatformTarget, locale: &ShortcutLocale) -> String {
    match key {
        ChordKey::Enter => locale.key_enter.clone(),
        ChordKey::Escape => locale.key_escape.clone(),
        ChordKey::Char(' ') => locale.key_space.clone(),
        ChordKey::Backspace => locale.key_backspace.clone(),
        ChordKey::Delete => locale.key_delete.clone(),
        ChordKey::Char(c) if c.is_ascii() => c.to_ascii_uppercase().to_string(),
        ChordKey::Char(c) => c.to_uppercase().to_string(),
        ChordKey::Function(n) => format!("F{n}"),
        other => Chord::new(other).keycaps_on(platform.to_rune()).pop().unwrap_or_default(),
    }
}

impl From<Chord> for KeyChord {
    fn from(chord: Chord) -> Self { Self(chord) }
}

impl From<KeyChord> for Chord {
    fn from(chord: KeyChord) -> Self { chord.0 }
}

impl FromStr for KeyChord {
    type Err = ChordError;
    fn from_str(s: &str) -> Result<Self, Self::Err> { Self::parse(s) }
}

impl fmt::Display for KeyChord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Display::fmt(&self.0, f) }
}

/// Scope target for a registered shortcut inside [`ShortcutRegistry`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum ShortcutScope {
    #[default]
    Global,
    Scoped(String),
}

impl ShortcutScope {
    pub const fn global() -> Self { Self::Global }
    pub fn scoped(name: impl Into<String>) -> Self { Self::Scoped(name.into()) }
    pub fn name(&self) -> Option<&str> {
        match self { Self::Global => None, Self::Scoped(s) => Some(s.as_str()) }
    }
}

/// One registered keyboard shortcut entry in [`ShortcutRegistry`].
#[derive(Clone)]
pub struct ShortcutBinding {
    pub id: String,
    pub label: Option<String>,
    pub chord: KeyChord,
    pub scope: ShortcutScope,
    pub enabled: bool,
    pub priority: i32,
    pub handler: Option<ActionHandler>,
}

impl fmt::Debug for ShortcutBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShortcutBinding")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("chord", &self.chord)
            .field("scope", &self.scope)
            .field("enabled", &self.enabled)
            .field("priority", &self.priority)
            .field("has_handler", &self.handler.is_some())
            .finish()
    }
}

impl ShortcutBinding {
    pub fn new(id: impl Into<String>, chord: KeyChord) -> Self {
        Self {
            id: id.into(),
            label: None,
            chord,
            scope: ShortcutScope::Global,
            enabled: true,
            priority: 0,
            handler: None,
        }
    }

    pub fn scope(mut self, scope: ShortcutScope) -> Self { self.scope = scope; self }
    pub fn global(mut self) -> Self { self.scope = ShortcutScope::Global; self }
    pub fn in_scope(mut self, scope: impl Into<String>) -> Self { self.scope = ShortcutScope::Scoped(scope.into()); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn enabled(mut self, enabled: bool) -> Self { self.enabled = enabled; self }
    pub fn priority(mut self, priority: i32) -> Self { self.priority = priority; self }

    pub fn on_trigger<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.handler = Some(ActionHandler::from(TxHandler::new(f)));
        self
    }

    pub fn on_action<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) -> bool + 'static) -> Self {
        self.handler = Some(ActionHandler::new(f));
        self
    }

    pub fn on_trigger_handler(mut self, handler: TxHandler) -> Self { self.handler = Some(ActionHandler::from(handler)); self }
    pub fn on_action_handler(mut self, handler: ActionHandler) -> Self { self.handler = Some(handler); self }
}

/// Same-scope duplicate keybinding conflict detected by [`ShortcutRegistry`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutConflict {
    pub scope: ShortcutScope,
    pub chord: KeyChord,
    pub first_id: String,
    pub first_label: Option<String>,
    pub second_id: String,
    pub second_label: Option<String>,
}

impl ShortcutConflict {
    pub fn format_warning(&self, platform: PlatformTarget, locale: &ShortcutLocale) -> String {
        let chord_str = self.chord.format_for(platform, locale);
        let existing = self.first_label.as_deref().unwrap_or(&self.first_id);
        locale.format_conflict_warning(&chord_str, existing)
    }
}

/// Focus-scoped desktop shortcut registry with parent-chain precedence, same-scope conflict
/// detection, and Rune `El` / `Keymap` integration.
#[derive(Clone, Debug, Default)]
pub struct ShortcutRegistry {
    bindings: Vec<ShortcutBinding>,
    parents: HashMap<String, String>,
    platform_override: Option<PlatformTarget>,
}

impl ShortcutRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn platform(mut self, platform: PlatformTarget) -> Self { self.platform_override = Some(platform); self }
    pub fn effective_platform(&self) -> PlatformTarget { self.platform_override.unwrap_or_else(PlatformTarget::current) }
    pub fn bindings(&self) -> &[ShortcutBinding] { &self.bindings }

    pub fn set_scope_parent(&mut self, child: impl Into<String>, parent: impl Into<String>) -> &mut Self {
        let (child, parent) = (child.into(), parent.into());
        if !child.is_empty() && !parent.is_empty() && child != parent {
            self.parents.insert(child, parent);
        }
        self
    }

    pub fn with_scope_parent(mut self, child: impl Into<String>, parent: impl Into<String>) -> Self {
        self.set_scope_parent(child, parent);
        self
    }

    /// Resolves immediate parent scope (explicit link first, then `/`-separated prefix).
    pub fn parent_of<'a>(&'a self, scope: &'a str) -> Option<&'a str> {
        if let Some(explicit) = self.parents.get(scope) {
            return Some(explicit.as_str());
        }
        scope.rsplit_once('/').map(|(head, _)| head).filter(|h| !h.is_empty())
    }

    pub fn register(&mut self, binding: ShortcutBinding) -> &mut Self {
        self.bindings.push(binding);
        self
    }

    pub fn with_binding(mut self, binding: ShortcutBinding) -> Self {
        self.register(binding);
        self
    }

    pub fn try_register(&mut self, binding: ShortcutBinding) -> Result<&mut Self, ShortcutConflict> {
        self.try_register_on(binding, self.effective_platform())
    }

    pub fn try_register_on(&mut self, binding: ShortcutBinding, platform: PlatformTarget) -> Result<&mut Self, ShortcutConflict> {
        if binding.enabled
            && let Some(existing) = self.bindings.iter().find(|e| Self::bindings_conflict(e, &binding, platform))
        {
            return Err(Self::make_conflict(existing, &binding));
        }
        self.bindings.push(binding);
        Ok(self)
    }

    pub fn bind_global(&mut self, id: impl Into<String>, chord: KeyChord, handler: ActionHandler) -> &mut Self {
        self.register(ShortcutBinding::new(id, chord).global().on_action_handler(handler))
    }

    pub fn bind_scoped(&mut self, scope: impl Into<String>, id: impl Into<String>, chord: KeyChord, handler: ActionHandler) -> &mut Self {
        self.register(ShortcutBinding::new(id, chord).in_scope(scope).on_action_handler(handler))
    }

    pub fn unregister(&mut self, id: &str, scope: Option<&ShortcutScope>) -> usize {
        let before = self.bindings.len();
        self.bindings.retain(|b| !(b.id == id && scope.is_none_or(|s| &b.scope == s)));
        before.saturating_sub(self.bindings.len())
    }

    pub fn conflicts(&self) -> Vec<ShortcutConflict> { self.conflicts_on(self.effective_platform()) }

    pub fn conflicts_on(&self, platform: PlatformTarget) -> Vec<ShortcutConflict> {
        let mut out = Vec::new();
        for (i, a) in self.bindings.iter().enumerate() {
            if !a.enabled { continue; }
            for b in &self.bindings[i + 1..] {
                if Self::bindings_conflict(a, b, platform) {
                    out.push(Self::make_conflict(a, b));
                }
            }
        }
        out
    }

    fn bindings_conflict(a: &ShortcutBinding, b: &ShortcutBinding, platform: PlatformTarget) -> bool {
        a.enabled && b.enabled && a.scope == b.scope && a.id != b.id && a.chord.same_keys(b.chord, platform)
    }

    fn make_conflict(first: &ShortcutBinding, second: &ShortcutBinding) -> ShortcutConflict {
        ShortcutConflict {
            scope: first.scope.clone(),
            chord: second.chord,
            first_id: first.id.clone(),
            first_label: first.label.clone(),
            second_id: second.id.clone(),
            second_label: second.label.clone(),
        }
    }

    pub fn scope_chain(&self, leaf_scope: Option<&str>) -> Vec<ShortcutScope> {
        let mut chain = Vec::new();
        let mut visited = HashSet::new();
        let mut cur = leaf_scope.filter(|s| !s.is_empty());
        while let Some(name) = cur {
            if !visited.insert(name.to_owned()) { break; }
            chain.push(ShortcutScope::Scoped(name.to_owned()));
            cur = self.parent_of(name);
        }
        chain.push(ShortcutScope::Global);
        chain
    }

    fn scope_depth(&self, scope: &str) -> usize {
        let mut depth = 0usize;
        let mut visited = HashSet::new();
        let mut cur = Some(scope);
        while let Some(name) = cur {
            if name.is_empty() || !visited.insert(name.to_owned()) { break; }
            depth += 1;
            cur = self.parent_of(name);
        }
        depth
    }

    fn match_in_chain<'a>(&'a self, ev: &KeyEvent, chain: &[ShortcutScope], platform: PlatformTarget, tx: Option<&Tx>) -> Vec<&'a ShortcutBinding> {
        let mut out = Vec::new();
        for scope in chain {
            let mut matches: Vec<(i32, usize, &ShortcutBinding)> = self
                .bindings
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    b.enabled
                        && &b.scope == scope
                        && match tx {
                            Some(t) => b.chord.matches_tx_on(ev, t, platform),
                            None => b.chord.matches_on(ev, platform),
                        }
                })
                .map(|(idx, b)| (b.priority, idx, b))
                .collect();
            matches.sort_unstable_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)));
            out.extend(matches.into_iter().map(|(_, _, b)| b));
        }
        out
    }

    fn ordered_chain_for_active(&self, active_scopes: &[String]) -> Vec<ShortcutScope> {
        let mut ranked: Vec<(usize, usize, &str)> = active_scopes
            .iter()
            .enumerate()
            .map(|(idx, s)| (self.scope_depth(s), idx, s.as_str()))
            .collect();
        ranked.sort_unstable_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)));
        let mut chain = Vec::new();
        let mut seen = HashSet::new();
        for (_, _, name) in ranked {
            for sc in self.scope_chain(Some(name)) {
                if let ShortcutScope::Scoped(s) = sc && seen.insert(s.clone()) {
                    chain.push(ShortcutScope::Scoped(s));
                }
            }
        }
        chain.push(ShortcutScope::Global);
        chain
    }

    pub fn resolve(&self, ev: &KeyEvent, active_scope: Option<&str>) -> Option<&ShortcutBinding> {
        self.resolve_on(ev, active_scope, self.effective_platform())
    }

    pub fn resolve_on(&self, ev: &KeyEvent, active_scope: Option<&str>, platform: PlatformTarget) -> Option<&ShortcutBinding> {
        let chain = self.scope_chain(active_scope);
        self.match_in_chain(ev, &chain, platform, None).into_iter().next()
    }

    pub fn dispatch(&self, ev: &KeyEvent, active_scope: Option<&str>, state: StateAccess<'_>, tx: &mut Tx) -> bool {
        let chain = self.scope_chain(active_scope);
        self.dispatch_chain(ev, &chain, state, tx)
    }

    pub fn dispatch_in_scopes(&self, ev: &KeyEvent, scopes_innermost_first: &[&str], mut state: StateAccess<'_>, tx: &mut Tx) -> bool {
        let mut chain = Vec::new();
        let mut seen = HashSet::new();
        for &scope in scopes_innermost_first {
            for sc in self.scope_chain(Some(scope)) {
                if let ShortcutScope::Scoped(s) = sc && seen.insert(s.clone()) {
                    chain.push(ShortcutScope::Scoped(s));
                }
            }
        }
        chain.push(ShortcutScope::Global);
        self.dispatch_chain(ev, &chain, state.reborrow(), tx)
    }

    fn dispatch_chain(&self, ev: &KeyEvent, chain: &[ShortcutScope], mut state: StateAccess<'_>, tx: &mut Tx) -> bool {
        let platform = self.effective_platform();
        for binding in self.match_in_chain(ev, chain, platform, Some(tx)) {
            if let Some(handler) = &binding.handler && handler.call(state.reborrow(), tx) {
                return true;
            }
        }
        false
    }

    fn attach_actions(&self, mut el: El, target: &ShortcutScope) -> El {
        for b in &self.bindings {
            if b.enabled && &b.scope == target && let Some(h) = &b.handler {
                el = el.on_action_handler(b.id.clone(), h.clone());
            }
        }
        el
    }

    pub fn attach_scope(&self, el: El, scope: impl Into<String>) -> El {
        let scope_name = scope.into();
        let reg = self.clone();
        let sn = scope_name.clone();
        let out = el
            .key_context_kv("desktop_scope", scope_name.clone())
            .chain_on_key_handler(KeyHandler::from_erased(move |state, ev, tx| {
                reg.dispatch_chain(ev, &[ShortcutScope::Scoped(sn.clone())], state, tx)
            }));
        self.attach_actions(out, &ShortcutScope::Scoped(scope_name))
    }

    /// Context-aware [`Self::attach_scope`] recording focus-within ownership in `cx.store()`
    /// so focused `text_input` descendants preserve scoped precedence.
    pub fn attach_scope_ctx(&self, cx: &UiCtx, el: El, scope: impl Into<String>) -> El {
        let scope_name = scope.into();
        let store = cx.store().clone();
        let store_scope = cx.scope().to_owned();
        let sn = scope_name.clone();
        self.attach_scope(el, scope_name).chain_on_focus_within_change_handler(BoolHandler::any(move |within, tx| {
            update_active_scope(&store, &store_scope, &sn, within);
            tx.live_only();
        }))
    }

    pub fn attach_global(&self, el: El) -> El { self.attach_global_inner(el, None) }

    pub fn attach_global_ctx(&self, cx: &UiCtx, el: El) -> El { self.attach_global_inner(el, Some(cx)) }

    fn attach_global_inner(&self, el: El, cx: Option<&UiCtx>) -> El {
        let reg_key = self.clone();
        let reg_layer = self.clone();
        let mut out = el.chain_on_key_handler(KeyHandler::from_erased(move |state, ev, tx| {
            reg_key.dispatch_chain(ev, &[ShortcutScope::Global], state, tx)
        }));
        out = match cx {
            Some(c) => {
                let store = c.store().clone();
                let store_scope = c.scope().to_owned();
                out.key_layer_handler(KeyHandler::from_erased(move |state, ev, tx| {
                    let active = active_scopes_snapshot(&store, &store_scope);
                    let chain = reg_layer.ordered_chain_for_active(&active);
                    reg_layer.dispatch_chain(ev, &chain, state, tx)
                }))
            }
            None => out.key_layer_handler(KeyHandler::from_erased(move |state, ev, tx| {
                reg_layer.dispatch_chain(ev, &[ShortcutScope::Global], state, tx)
            })),
        };
        self.attach_actions(out, &ShortcutScope::Global)
    }

    /// Exports all enabled bindings as a [`rune::Keymap`] preserving platform and scope precedence.
    pub fn to_rune_keymap(&self) -> Keymap {
        let mut km = Keymap::new().platform(self.effective_platform().to_rune());
        for b in self.bindings.iter().filter(|b| b.enabled) {
            let mut kb = KeyBinding::new(KeySequence::from(b.chord.as_chord()), b.id.clone()).priority(b.priority);
            kb = match &b.scope {
                ShortcutScope::Global => kb.scope(ActionScope::WindowFallback),
                ShortcutScope::Scoped(scope) => {
                    if let Ok(pred) = KeyPredicate::parse(&format!("desktop_scope == {scope:?}")) {
                        kb.when(pred)
                    } else {
                        kb
                    }
                }
            };
            km.push(kb);
        }
        km
    }
}

#[derive(Clone, Default)]
struct ActiveShortcutScopes(Vec<String>);

fn update_active_scope(store: &WidgetStore, store_scope: &str, name: &str, within: bool) {
    let _ = store.update(store_scope, ACTIVE_SCOPES_STORE_KEY, ActiveShortcutScopes::default, |st| {
        st.0.retain(|existing| existing != name);
        if within {
            st.0.push(name.to_owned());
        }
    });
}

fn active_scopes_snapshot(store: &WidgetStore, store_scope: &str) -> Vec<String> {
    store
        .get::<ActiveShortcutScopes>(store_scope, ACTIVE_SCOPES_STORE_KEY)
        .map_or_else(Vec::new, |st| st.0)
}

#[cfg(test)]
mod tests {
    use rune::{Key, KeyContext, KeyEvent, Mods, TextEdit, col, el, text, text_input};

    use super::*;
    use antd_primitives::testing::RuneTestHarness;
    use antd_tokens::locale::AntLocale;
    use antd_tokens::theme::AntTheme;

    #[test]
    fn platform_and_locale_chord_formatting() {
        let chord = KeyChord::parse("mod+shift+k").expect("valid chord");
        let (en, zh) = (ShortcutLocale::en_us(), ShortcutLocale::zh_cn());
        assert_eq!(chord.format_for(PlatformTarget::Windows, &en), "Ctrl+Shift+K");
        assert_eq!(chord.format_for(PlatformTarget::Linux, &en), "Ctrl+Shift+K");
        assert_eq!(chord.format_for(PlatformTarget::Mac, &en), "⌘⇧K");
        assert_eq!(chord.format_for(PlatformTarget::Mac, &zh), "⌘⇧K");

        let mod_p = KeyChord::parse("mod+shift+p").unwrap();
        assert_eq!(mod_p.format_for(PlatformTarget::Mac, &en), "⌘⇧P");
        assert_eq!(mod_p.format_for(PlatformTarget::Windows, &en), "Ctrl+Shift+P");

        let enter_chord = KeyChord::parse("mod+enter").unwrap();
        assert_eq!(enter_chord.format_for(PlatformTarget::Windows, &en), "Ctrl+Enter");
        assert_eq!(enter_chord.format_for(PlatformTarget::Windows, &zh), "Ctrl+回车");
        assert_eq!(enter_chord.format_for(PlatformTarget::Mac, &en), "⌘Enter");
        assert_eq!(enter_chord.format_for(PlatformTarget::Mac, &zh), "⌘回车");

        let en_cx = UiCtx::standalone(&AntTheme::light());
        let zh_cx = en_cx.with_locale(AntLocale::zh_cn());
        assert_eq!(enter_chord.format_on(PlatformTarget::Windows, &en_cx), "Ctrl+Enter");
        assert_eq!(enter_chord.format_on(PlatformTarget::Windows, &zh_cx), "Ctrl+回车");
    }

    #[test]
    fn mod_matching_differs_between_windows_and_macos() {
        let mod_k = KeyChord::parse("mod+k").unwrap();
        let ctrl_ev = KeyEvent { key: Key::Command('k'), mods: Mods::CTRL };
        let mac_ev = KeyEvent { key: Key::Command('k'), mods: Mods::LOGO };
        assert!(mod_k.matches_on(&ctrl_ev, PlatformTarget::Windows));
        assert!(!mod_k.matches_on(&ctrl_ev, PlatformTarget::Mac));
        assert!(mod_k.matches_on(&mac_ev, PlatformTarget::Mac));
        assert!(!mod_k.matches_on(&mac_ev, PlatformTarget::Windows));
    }

    #[test]
    fn conflict_detection_reports_same_scope_collisions_and_allows_cross_scope() {
        let mut reg = ShortcutRegistry::new().platform(PlatformTarget::Windows);
        reg.register(ShortcutBinding::new("app.find", KeyChord::parse("mod+f").unwrap()).label("Global Find").global());
        reg.try_register(ShortcutBinding::new("grid.find", KeyChord::parse("mod+f").unwrap()).label("Table Find").in_scope("data-grid"))
            .expect("cross-scope override must not conflict");
        assert!(reg.conflicts().is_empty());

        let dup = ShortcutBinding::new("app.search", KeyChord::parse("ctrl+f").unwrap()).label("Search").global();
        let err = reg.try_register(dup.clone()).unwrap_err();
        assert_eq!(err.first_id, "app.find");
        assert_eq!(err.second_id, "app.search");
        assert_eq!(err.format_warning(PlatformTarget::Windows, &ShortcutLocale::en_us()), "Shortcut \"Ctrl+F\" conflicts with \"Global Find\"");
        assert_eq!(err.format_warning(PlatformTarget::Windows, &ShortcutLocale::zh_cn()), "快捷键 \"Ctrl+F\" 与 \"Global Find\" 冲突");

        reg.try_register_on(dup, PlatformTarget::Mac).expect("Mod+F and Ctrl+F must be distinct on macOS");
    }

    #[test]
    fn scoped_precedence_beats_parent_and_global_in_runtime() {
        #[derive(Clone, Default)]
        struct PaneState {
            log: Vec<String>,
            grid_filter: TextEdit,
        }

        let reg = ShortcutRegistry::new()
            .with_scope_parent("data-grid", "workspace")
            .with_binding(ShortcutBinding::new("app.find", KeyChord::parse("mod+f").unwrap()).on_trigger(|s: &mut PaneState, _| s.log.push("global:find".into())))
            .with_binding(ShortcutBinding::new("app.save", KeyChord::parse("mod+s").unwrap()).on_trigger(|s: &mut PaneState, _| s.log.push("global:save".into())))
            .with_binding(ShortcutBinding::new("ws.build", KeyChord::parse("mod+b").unwrap()).in_scope("workspace").on_trigger(|s: &mut PaneState, _| s.log.push("workspace:build".into())))
            .with_binding(ShortcutBinding::new("grid.find", KeyChord::parse("mod+f").unwrap()).in_scope("data-grid").on_trigger(|s: &mut PaneState, _| s.log.push("grid:find".into())));
        assert!(reg.conflicts().is_empty());

        let mut h = RuneTestHarness::new(
            PaneState::default(),
            move |state, ui| {
                let grid = reg.attach_scope_ctx(
                    ui,
                    col().key("grid-pane").size(220.0, 100.0)
                        .child(el().key("grid-cell").size(180.0, 32.0).focusable(true).focus_on_press().child(text("Grid Cell")))
                        .child(text_input(&state.grid_filter, ui.theme().font_base()).key("grid-input").size(180.0, 28.0).single_line().on_edit(|s: &mut PaneState| &mut s.grid_filter)),
                    "data-grid",
                );
                let workspace = reg.attach_scope_ctx(ui, col().key("ws-pane").size(260.0, 140.0).child(grid), "workspace");
                let root = col().key("root").size(400.0, 300.0).padding(12.0).gap(12.0)
                    .child(el().key("global-btn").size(160.0, 32.0).focusable(true).focus_on_press().child(text("Global Area")))
                    .child(workspace);
                reg.attach_global_ctx(ui, root)
            },
            (400.0, 300.0),
        );

        let mod_flags = KeyChord::mod_key('f').mods_for(PlatformTarget::current());
        h.press_key_with_mods(Key::Command('f'), mod_flags);
        assert_eq!(h.state().log, vec!["global:find"]);

        h.click_key("grid-cell");
        h.press_key_with_mods(Key::Command('f'), mod_flags);
        h.press_key_with_mods(Key::Command('b'), mod_flags);
        h.press_key_with_mods(Key::Command('s'), mod_flags);
        assert_eq!(h.state().log, vec!["global:find", "grid:find", "workspace:build", "global:save"]);

        h.click_key("grid-input");
        h.press_key_with_mods(Key::Command('f'), mod_flags);
        assert_eq!(h.state().log.last().map(String::as_str), Some("grid:find"));

        h.click_key("global-btn");
        h.press_key_with_mods(Key::Command('f'), mod_flags);
        assert_eq!(h.state().log.last().map(String::as_str), Some("global:find"));
    }

    #[test]
    fn to_rune_keymap_exports_scoped_and_global_bindings() {
        let reg = ShortcutRegistry::new()
            .platform(PlatformTarget::Linux)
            .with_binding(ShortcutBinding::new("app.find", KeyChord::parse("mod+f").unwrap()))
            .with_binding(ShortcutBinding::new("grid.find", KeyChord::parse("mod+f").unwrap()).in_scope("data-grid"));
        let km = reg.to_rune_keymap();
        assert_eq!(km.len(), 2);
        let ctx = KeyContext::new().with_kv("desktop_scope", "data-grid");
        let ev = KeyEvent { key: Key::Command('f'), mods: Mods::CTRL };
        let matched = km.match_strokes(&[rune::StrokeRef::from_event(&ev)], &ctx, &[&ctx]);
        assert_eq!(matched.exact.first().and_then(|o| o.as_deref()), Some("grid.find"));
    }
}
