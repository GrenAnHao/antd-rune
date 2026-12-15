//! Searchable desktop command palette (`CommandSpec`, `CommandPalette`, fuzzy matching,
//! `Mod+K` activation, LRU recents in `WidgetStore`, and lazy `DesktopLocale` copy).

use std::collections::HashSet;
use std::fmt;
use std::rc::Rc;

use rune::{
    Align, BoolHandler, Color, El, Key, KeyEvent, KeyHandler, ScrollSpec, StateAccess, TextEdit,
    Tx, TxHandler, col, el, row, text, text_input,
};

use antd_primitives::context::UiCtx;
use antd_primitives::icons::{AntIcon, CLOCK_CIRCLE, CLOSE_CIRCLE_FILLED, SEARCH};
use antd_primitives::primitives::{IconSource, MotionPrimitives, Slot};
use antd_primitives::store::WidgetStore;
use antd_primitives::theme_ext::AntThemeExt;
use antd_tokens::theme::AntTheme;

use crate::locale::DesktopLocale;
use crate::shortcuts::{KeyChord, PlatformTarget, ShortcutBinding, ShortcutScope};

type SelectCallback = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx) + 'static>;

/// Result of a case-insensitive subsequence [`fuzzy_match_score`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuzzyMatch {
    pub score: i32,
    pub indices: Vec<usize>,
}

/// Scores `query` against `target` using case-insensitive subsequence matching.
pub fn fuzzy_match_score(query: &str, target: &str) -> Option<FuzzyMatch> {
    let q_trimmed = query.trim();
    if q_trimmed.is_empty() {
        return Some(FuzzyMatch { score: 0, indices: Vec::new() });
    }
    let q_chars: Vec<char> = q_trimmed.chars().map(fold_lower).collect();
    let t_orig: Vec<char> = target.chars().collect();
    let t_low: Vec<char> = t_orig.iter().copied().map(fold_lower).collect();
    if q_chars.len() > t_low.len() { return None; }

    let indices = best_subsequence_indices(&q_chars, &t_orig, &t_low)?;
    let mut score = score_indices(&t_orig, &indices);
    if q_chars.len() == t_low.len() && indices.iter().enumerate().all(|(i, &ti)| i == ti) { score += 200; }
    else if indices.starts_with(&[0]) && indices.windows(2).all(|w| w[0] + 1 == w[1]) { score += 80; }
    Some(FuzzyMatch { score, indices })
}

fn fold_lower(ch: char) -> char { ch.to_lowercase().next().unwrap_or(ch) }

fn is_word_start(t_orig: &[char], idx: usize) -> bool {
    if idx == 0 { return true; }
    let (prev, curr) = (t_orig[idx - 1], t_orig[idx]);
    matches!(prev, ' ' | '\t' | ':' | '/' | '\\' | '-' | '_' | '.' | '(' | '[') || (prev.is_lowercase() && curr.is_uppercase())
}

fn best_subsequence_indices(q: &[char], t_orig: &[char], t_low: &[char]) -> Option<Vec<usize>> {
    let (n, m) = (q.len(), t_low.len());
    let (mut pos, mut greedy) = (0usize, Vec::with_capacity(n));
    for &qc in q {
        while pos < m && t_low[pos] != qc { pos += 1; }
        if pos == m { return None; }
        greedy.push(pos);
        pos += 1;
    }
    if n * m > 2048 { return Some(greedy); }
    let neg_inf = i32::MIN / 4;
    let (mut dp, mut prev_idx) = (vec![vec![neg_inf; m]; n], vec![vec![usize::MAX; m]; n]);
    for j in 0..m {
        if t_low[j] == q[0] { dp[0][j] = 6 + if is_word_start(t_orig, j) { 18 } else { 0 } - (j as i32); }
    }
    for i in 1..n {
        let (mut best_prev, mut best_k) = (neg_inf, usize::MAX);
        for j in 0..m {
            if t_low[j] == q[i] {
                let (mut best_here, mut pick_k) = (neg_inf, usize::MAX);
                if j > 0 && dp[i - 1][j - 1] > neg_inf / 2 {
                    let adj = dp[i - 1][j - 1] + 22;
                    if adj > best_here { (best_here, pick_k) = (adj, j - 1); }
                }
                if best_prev > neg_inf / 2 {
                    let boundary = if is_word_start(t_orig, j) { 18 } else { 0 };
                    let jump = best_prev + 6 + boundary - (j.saturating_sub(best_k + 1) as i32);
                    if jump > best_here { (best_here, pick_k) = (jump, best_k); }
                }
                dp[i][j] = best_here;
                prev_idx[i][j] = pick_k;
            }
            if dp[i - 1][j] > best_prev { (best_prev, best_k) = (dp[i - 1][j], j); }
        }
    }
    let (mut cur, _) = dp[n - 1].iter().enumerate().max_by_key(|&(_, s)| *s).filter(|&(_, s)| *s > neg_inf / 2)?;
    let mut out = vec![0usize; n];
    for i in (0..n).rev() { out[i] = cur; cur = prev_idx[i][cur]; }
    Some(out)
}

fn score_indices(t_orig: &[char], indices: &[usize]) -> i32 {
    let (mut score, mut prev) = (0i32, None);
    for &idx in indices {
        score += 6 + if is_word_start(t_orig, idx) { 18 } else { 0 };
        score += match prev {
            Some(p) if p + 1 == idx => 16,
            Some(p) => -((idx - p - 1) as i32),
            None => -(idx as i32),
        };
        prev = Some(idx);
    }
    score
}

/// Command entry displayed in [`CommandPalette`] and convertible into a [`ShortcutBinding`].
#[derive(Clone)]
pub struct CommandSpec {
    pub id: String,
    pub title: Slot,
    pub category: Option<String>,
    pub chord: Option<KeyChord>,
    pub icon: Option<IconSource>,
    pub search_text: Option<String>,
    pub disabled: bool,
    pub on_execute: Option<TxHandler>,
}

impl fmt::Debug for CommandSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandSpec")
            .field("id", &self.id)
            .field("category", &self.category)
            .field("chord", &self.chord)
            .field("search_text", &self.search_text)
            .field("disabled", &self.disabled)
            .field("has_on_execute", &self.on_execute.is_some())
            .finish()
    }
}

impl CommandSpec {
    pub fn new(id: impl Into<String>, title: impl Into<Slot>) -> Self {
        Self { id: id.into(), title: title.into(), category: None, chord: None, icon: None, search_text: None, disabled: false, on_execute: None }
    }

    pub fn category(mut self, category: impl Into<String>) -> Self { self.category = Some(category.into()); self }
    pub fn chord(mut self, chord: KeyChord) -> Self { self.chord = Some(chord); self }
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.icon = Some(icon.into()); self }
    pub fn search_text(mut self, text: impl Into<String>) -> Self { self.search_text = Some(text.into()); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_execute<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.on_execute = Some(TxHandler::new(f)); self }
    pub fn on_execute_handler(mut self, handler: TxHandler) -> Self { self.on_execute = Some(handler); self }

    pub fn effective_search_text(&self) -> String {
        self.search_text.clone().or_else(|| self.title.search_text().map(str::to_owned)).unwrap_or_else(|| self.id.clone())
    }

    pub fn to_shortcut(&self, scope: ShortcutScope) -> Option<ShortcutBinding> {
        let mut binding = ShortcutBinding::new(self.id.clone(), self.chord?).scope(scope).enabled(!self.disabled).label(self.effective_search_text());
        if let Some(handler) = &self.on_execute { binding = binding.on_trigger_handler(handler.clone()); }
        Some(binding)
    }
}

#[derive(Clone, Debug, Default)]
struct PaletteSessionState {
    query: TextEdit,
    selected_index: usize,
    recent_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PaletteGroup { Recent, All, Search }

struct VisibleCommand<'a> {
    spec: &'a CommandSpec,
    group: PaletteGroup,
}

fn open_store_key(key: &str) -> String { format!("{key}::open") }

/// Modal desktop command palette with `Mod+K` activation, subsequence fuzzy search,
/// `WidgetStore`-persisted LRU recents, keyboard navigation, and lazy [`DesktopLocale`] copy.
#[derive(Clone)]
pub struct CommandPalette {
    key: String,
    commands: Vec<CommandSpec>,
    open: Option<bool>,
    default_open: bool,
    hotkey: Option<KeyChord>,
    global_hotkey: bool,
    platform: Option<PlatformTarget>,
    max_recent: usize,
    width: Option<f32>,
    mask_closable: bool,
    placeholder: Option<String>,
    empty_text: Option<String>,
    recent_group: Option<String>,
    all_commands_group: Option<String>,
    navigation_hint: Option<String>,
    focus_return: Option<String>,
    on_open_change: Option<BoolHandler>,
    on_select: Option<SelectCallback>,
}

impl CommandPalette {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(), commands: Vec::new(), open: None, default_open: false,
            hotkey: Some(KeyChord::mod_key('k')), global_hotkey: true, platform: None, max_recent: 5,
            width: None, mask_closable: true, placeholder: None, empty_text: None,
            recent_group: None, all_commands_group: None, navigation_hint: None, focus_return: None,
            on_open_change: None, on_select: None,
        }
    }

    pub fn command(mut self, cmd: CommandSpec) -> Self { self.commands.push(cmd); self }
    pub fn commands(mut self, cmds: impl IntoIterator<Item = CommandSpec>) -> Self { self.commands.extend(cmds); self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn default_open(mut self, open: bool) -> Self { self.default_open = open; self }
    pub fn hotkey(mut self, hotkey: Option<KeyChord>) -> Self { self.hotkey = hotkey; self }
    pub fn no_hotkey(mut self) -> Self { self.hotkey = None; self }
    pub fn global_hotkey(mut self, enabled: bool) -> Self { self.global_hotkey = enabled; self }
    pub fn platform(mut self, platform: PlatformTarget) -> Self { self.platform = Some(platform); self }
    pub fn max_recent(mut self, max: usize) -> Self { self.max_recent = max; self }
    pub fn width(mut self, width: f32) -> Self { self.width = Some(width); self }
    pub fn mask_closable(mut self, closable: bool) -> Self { self.mask_closable = closable; self }
    pub fn placeholder(mut self, text: impl Into<String>) -> Self { self.placeholder = Some(text.into()); self }
    pub fn empty_text(mut self, text: impl Into<String>) -> Self { self.empty_text = Some(text.into()); self }
    pub fn recent_group(mut self, text: impl Into<String>) -> Self { self.recent_group = Some(text.into()); self }
    pub fn all_commands_group(mut self, text: impl Into<String>) -> Self { self.all_commands_group = Some(text.into()); self }
    pub fn navigation_hint(mut self, text: impl Into<String>) -> Self { self.navigation_hint = Some(text.into()); self }
    pub fn focus_return_to(mut self, key: impl Into<String>) -> Self { self.focus_return = Some(key.into()); self }
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self { self.on_open_change = Some(BoolHandler::new(f)); self }
    pub fn on_open_change_handler(mut self, handler: BoolHandler) -> Self { self.on_open_change = Some(handler); self }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |state, id, tx| {
            if let Some(s) = state.cast::<S>() { f(s, id, tx); }
        }));
        self
    }

    pub fn on_select_handler(mut self, f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn is_open(cx: &UiCtx, key: &str) -> bool { cx.store().get::<bool>(cx.scope(), &open_store_key(key)).unwrap_or(false) }
    pub fn recent_ids(cx: &UiCtx, key: &str) -> Vec<String> { cx.store().get::<PaletteSessionState>(cx.scope(), key).map_or_else(Vec::new, |st| st.recent_ids) }
    pub fn set_open(store: &WidgetStore, scope: &str, key: &str, open: bool) {
        store.set(scope, &open_store_key(key), open);
        store.update(scope, key, PaletteSessionState::default, |st| { st.query = TextEdit::default(); st.selected_index = 0; });
    }
    pub fn open_palette(cx: &UiCtx, key: &str) { Self::set_open(cx.store(), cx.scope(), key, true); }
    pub fn close_palette(cx: &UiCtx, key: &str) { Self::set_open(cx.store(), cx.scope(), key, false); }

    pub fn build(self, cx: &UiCtx) -> El {
        let (theme, dl, scope, store) = (cx.theme(), cx.locale_ext::<DesktopLocale>(), cx.scope().to_owned(), cx.store().clone());
        let pl = &dl.command_palette;

        let effective_open = store.resolve_state(&scope, &open_store_key(&self.key), self.open.as_ref(), || self.default_open);
        let session = store.get_or_insert_with(&scope, &self.key, PaletteSessionState::default);
        let host = self.build_host(&store, &scope, effective_open);
        if !effective_open { return host; }

        let visible = collect_visible_commands(&self.commands, &session.query.text, &session.recent_ids, self.max_recent);
        let active_idx = resolve_active_index(&visible, session.selected_index);
        let platform = self.platform.unwrap_or_else(PlatformTarget::current);
        let modal = self.build_modal(
            cx, theme, &dl, &store, &scope, &session, &visible, active_idx, platform,
            self.placeholder.as_deref().unwrap_or(&pl.placeholder),
            self.empty_text.as_deref().unwrap_or(&pl.empty_text),
            self.recent_group.as_deref().unwrap_or(&pl.recent_group),
            self.all_commands_group.as_deref().unwrap_or(&pl.all_commands_group),
            self.navigation_hint.as_deref().unwrap_or(&pl.navigation_hint),
        );
        cx.push_modal(modal);
        host
    }

    fn make_open_action(&self, store: &WidgetStore, scope: &str, target_open: bool) -> rune::ActionHandler {
        let (s, sc, k, oc, ctrl) = (store.clone(), scope.to_owned(), self.key.clone(), self.on_open_change.clone(), self.open.is_some());
        rune::ActionHandler::from_erased(move |state, tx| {
            apply_open_transition(&s, &sc, &k, target_open, ctrl, oc.as_ref(), state, tx);
            true
        })
    }

    fn build_host(&self, store: &WidgetStore, scope: &str, effective_open: bool) -> El {
        let mut host = el().key(format!("{}-host", self.key)).w(0.0).h(0.0)
            .on_action_handler(format!("{}.toggle", self.key), self.make_open_action(store, scope, !effective_open))
            .on_action_handler(format!("{}.open", self.key), self.make_open_action(store, scope, true));
        if !effective_open && self.global_hotkey && let Some(hotkey) = self.hotkey {
            let (s_hk, sc_hk, k_hk, oc_hk, plat, ctrl) = (store.clone(), scope.to_owned(), self.key.clone(), self.on_open_change.clone(), self.platform, self.open.is_some());
            host = host.key_layer_handler(KeyHandler::from_erased(move |state, ev, tx| {
                if !matches_hotkey(hotkey, ev, tx, plat) { return false; }
                apply_open_transition(&s_hk, &sc_hk, &k_hk, true, ctrl, oc_hk.as_ref(), state, tx);
                true
            }));
        }
        host
    }

    #[allow(clippy::too_many_arguments)]
    fn build_modal(
        &self, cx: &UiCtx, theme: &AntTheme, dl: &DesktopLocale, store: &WidgetStore, scope: &str,
        session: &PaletteSessionState, visible: &[VisibleCommand<'_>], active_idx: Option<usize>,
        platform: PlatformTarget, placeholder: &str, empty_text: &str, recent_group: &str,
        all_group: &str, nav_hint: &str,
    ) -> El {
        let motion = MotionPrimitives::modal_transition(theme);
        let nav = self.nav_ctx(store, scope, visible);
        let close_tx = nav.close_handler();

        let search_row = self.build_search_row(cx, theme, dl, store, scope, session, visible.len(), placeholder, nav.clone());
        let list = self.build_results_list(cx, theme, dl, store, scope, visible, active_idx, platform, empty_text, recent_group, all_group);
        let footer = row().key(format!("{}-footer", self.key)).w_full().px(14.0).py(8.0).fill(theme.color_fill_alter)
            .child(text(nav_hint.to_owned()).font(theme.font_sm()).color(theme.color_text_tertiary));

        let vp_w = theme.viewport_width;
        let vp_h = (vp_w * 0.75).max(480.0);
        let dialog_w = self.width.unwrap_or(560.0).min((vp_w - 32.0).max(280.0));
        let max_h = (vp_h - 96.0).max(240.0);

        let mut dialog = col().key(format!("{}-dialog", self.key)).w(dialog_w).max_h(max_h)
            .fill(theme.color_bg_elevated).border(1.0, theme.color_border_secondary).radius(theme.border_radius_lg).clip_x()
            .modal_handler(self.mask_closable, close_tx.clone()).on_escape_handler(close_tx.clone())
            .key_layer_handler(KeyHandler::from_erased(move |st, ev, tx| nav.handle_key(ev, tx, st)))
            .child(search_row).child(el().w_full().h(1.0).fill(theme.color_split))
            .child(list).child(el().w_full().h(1.0).fill(theme.color_split)).child(footer);

        dialog = theme.apply_shadow(dialog, &theme.box_shadow);
        if let Some(ret) = &self.focus_return { dialog = dialog.focus_return(ret.clone()); }
        let dialog = motion.apply_dialog(dialog);

        let mut backdrop = col().key(format!("{}-backdrop", self.key)).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(theme.color_bg_mask).items_center().pt((vp_h * 0.14).clamp(24.0, 96.0)).px(16.0);
        if self.mask_closable {
            backdrop = backdrop.child(rune_headless::scrim_handler(format!("{}-scrim", self.key), close_tx));
        }
        motion.apply_scrim(backdrop).child(dialog)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_search_row(
        &self, cx: &UiCtx, theme: &AntTheme, dl: &DesktopLocale, store: &WidgetStore, scope: &str,
        session: &PaletteSessionState, visible_count: usize, placeholder: &str, nav: PaletteNavCtx,
    ) -> El {
        let (store_in, scope_in, key_in, input_key) = (store.clone(), scope.to_owned(), self.key.clone(), format!("{}-input", self.key));
        let fkey = input_key.clone();
        let input = text_input(&session.query, theme.font_lg())
            .key(input_key).label(placeholder.to_owned()).single_line().focusable(true).autofocus()
            .grow(1.0).min_w(0.0).h(theme.control_height_lg).align_y(Align::Center).color(theme.color_text)
            .caret(theme.color_text, theme.primary.base.alpha(0.22))
            .placeholder(placeholder.to_owned(), theme.color_text_placeholder)
            .on_input_press_handler(rune::InputPressHandler::any(move |_, tx| { tx.focus(&fkey, false); true }))
            .on_input_key_handler(KeyHandler::from_erased(move |app_state, ev, tx| {
                if matches!(ev.key, Key::Escape | Key::Tab) { return false; }
                if nav.handle_key(ev, tx, app_state) { return true; }
                let mut handled = false;
                store_in.update(&scope_in, &key_in, PaletteSessionState::default, |st| {
                    let prev = st.query.text.clone();
                    st.query.set_return_inserts_newline(false);
                    let outcome = st.query.key(ev, None);
                    let changed = st.query.text != prev;
                    if changed { st.selected_index = 0; }
                    handled = changed || outcome.copy.is_some()
                        || matches!(ev.key, Key::Backspace | Key::Delete | Key::Left | Key::Right | Key::Home | Key::End)
                        || matches!(&ev.key, Key::Text(s) if !s.is_empty() && !ev.mods.ctrl && !ev.mods.cmd && !ev.mods.logo)
                        || ev.edit_command().is_some();
                });
                handled
            }));

        let count_text = dl.command_palette.format_results_count(visible_count);
        let mut r = row().key(format!("{}-search", self.key)).w_full().items_center().gap(8.0).px(14.0).py(10.0)
            .child(AntIcon::new(&SEARCH).size(theme.font_size_lg).color(theme.color_text_tertiary).build(cx))
            .child(input)
            .child(text(count_text).font(theme.font_sm()).color(theme.color_text_tertiary));

        if !session.query.text.is_empty() {
            let (s_clr, sc_clr, k_clr) = (store.clone(), scope.to_owned(), self.key.clone());
            r = r.child(
                el().key(format!("{}-clear", self.key)).padding(4.0).radius(theme.border_radius_sm)
                    .hover_fill(theme.color_bg_text_hover).preserve_focus_on_press(true).keyboard_focus_only()
                    .on_press(TxHandler::any(move |_| {
                        s_clr.update(&sc_clr, &k_clr, PaletteSessionState::default, |st| { st.query = TextEdit::default(); st.selected_index = 0; });
                    }))
                    .child(AntIcon::new(&CLOSE_CIRCLE_FILLED).size(14.0).color(theme.color_text_tertiary).build(cx)),
            );
        }
        r
    }

    #[allow(clippy::too_many_arguments)]
    fn build_results_list(
        &self, cx: &UiCtx, theme: &AntTheme, dl: &DesktopLocale, store: &WidgetStore, scope: &str,
        visible: &[VisibleCommand<'_>], active_idx: Option<usize>, platform: PlatformTarget,
        empty_text: &str, recent_group: &str, all_group: &str,
    ) -> El {
        let mut list = col().key(format!("{}-list", self.key)).w_full().max_h(360.0)
            .scroll(ScrollSpec { stick_bottom: false }).padding(8.0).gap(4.0);
        if visible.is_empty() {
            return list.child(col().key(format!("{}-empty", self.key)).w_full().py(28.0).items_center()
                .child(text(empty_text.to_owned()).font(theme.font_base()).color(theme.color_text_tertiary)));
        }
        let mut last_group: Option<PaletteGroup> = None;
        for (idx, item) in visible.iter().enumerate() {
            if last_group != Some(item.group) {
                match item.group {
                    PaletteGroup::Recent => list = list.child(build_group_header(format!("{}-group-recent", self.key), recent_group, theme)),
                    PaletteGroup::All => list = list.child(build_group_header(format!("{}-group-all", self.key), all_group, theme)),
                    PaletteGroup::Search => {}
                }
                last_group = Some(item.group);
            }
            list = list.child(self.build_result_row(cx, theme, dl, store, scope, idx, item, active_idx == Some(idx), platform));
        }
        list
    }

    #[allow(clippy::too_many_arguments)]
    fn build_result_row(
        &self, cx: &UiCtx, theme: &AntTheme, dl: &DesktopLocale, store: &WidgetStore, scope: &str,
        idx: usize, item: &VisibleCommand<'_>, selected: bool, platform: PlatformTarget,
    ) -> El {
        let spec = item.spec;
        let bg = if selected { theme.primary.bg } else { Color::TRANSPARENT };
        let fg = if spec.disabled { theme.color_text_disabled } else if selected { theme.primary.base } else { theme.color_text };
        let mut r = row().key(format!("{}-row-{idx}-{}", self.key, spec.id)).w_full().items_center().gap(8.0)
            .px(10.0).py(8.0).radius(theme.border_radius_sm).fill(bg).preserve_focus_on_press(true);

        if !spec.disabled {
            let (s_c, sc_c, k_c, id_c, ex_c, oc_c, os_c) = (
                store.clone(), scope.to_owned(), self.key.clone(), spec.id.clone(),
                spec.on_execute.clone(), self.on_open_change.clone(), self.on_select.clone(),
            );
            let (max_rec, ctrl) = (self.max_recent, self.open.is_some());
            r = r.hover_fill(if selected { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                .on_press(TxHandler::from_erased(move |app_state, tx| {
                    execute_entry(app_state, tx, &s_c, &sc_c, &k_c, &id_c, ex_c.as_ref(), max_rec, ctrl, oc_c.as_ref(), os_c.as_ref());
                }));
        }
        if let Some(icon) = &spec.icon {
            r = r.child(AntIcon::new(icon.clone()).size(theme.font_size).color(fg).build(cx));
        } else if item.group == PaletteGroup::Recent {
            r = r.child(AntIcon::new(&CLOCK_CIRCLE).size(theme.font_size_sm).color(theme.color_text_tertiary).build(cx));
        }
        let mut label_row = row().grow(1.0).min_w(0.0).items_center().gap(6.0);
        if let Some(cat) = &spec.category {
            label_row = label_row.child(text(format!("{cat}:")).font(theme.font_sm()).color(theme.color_text_tertiary));
        }
        r = r.child(label_row.child(spec.title.render_styled(cx, theme.font_base(), fg).grow(1.0).min_w(0.0)));
        if let Some(chord) = spec.chord {
            r = r.child(
                el().px(6.0).py(2.0).radius(theme.border_radius_xs).fill(theme.color_fill_quaternary)
                    .border(1.0, theme.color_border_secondary)
                    .child(text(chord.format_for(platform, &dl.shortcuts)).font(theme.font_code()).color(theme.color_text_secondary)),
            );
        }
        r
    }

    fn nav_ctx(&self, store: &WidgetStore, scope: &str, visible: &[VisibleCommand<'_>]) -> PaletteNavCtx {
        PaletteNavCtx {
            store: store.clone(),
            scope: scope.to_owned(),
            key: self.key.clone(),
            hotkey: self.hotkey,
            platform: self.platform,
            max_recent: self.max_recent,
            controlled: self.open.is_some(),
            enabled: Rc::new(visible.iter().enumerate().filter(|(_, v)| !v.spec.disabled).map(|(i, v)| (i, v.spec.id.clone(), v.spec.on_execute.clone())).collect()),
            on_open_change: self.on_open_change.clone(),
            on_select: self.on_select.clone(),
        }
    }
}

#[derive(Clone)]
struct PaletteNavCtx {
    store: WidgetStore,
    scope: String,
    key: String,
    hotkey: Option<KeyChord>,
    platform: Option<PlatformTarget>,
    max_recent: usize,
    controlled: bool,
    enabled: Rc<Vec<(usize, String, Option<TxHandler>)>>,
    on_open_change: Option<BoolHandler>,
    on_select: Option<SelectCallback>,
}

impl PaletteNavCtx {
    fn close_handler(&self) -> TxHandler {
        let this = self.clone();
        TxHandler::from_erased(move |state, tx| {
            apply_open_transition(&this.store, &this.scope, &this.key, false, this.controlled, this.on_open_change.as_ref(), state, tx);
        })
    }

    fn handle_key(&self, ev: &KeyEvent, tx: &mut Tx, state: StateAccess<'_>) -> bool {
        if let Some(hk) = self.hotkey && matches_hotkey(hk, ev, tx, self.platform) {
            apply_open_transition(&self.store, &self.scope, &self.key, false, self.controlled, self.on_open_change.as_ref(), state, tx);
            return true;
        }
        match ev.key {
            Key::Escape => {
                apply_open_transition(&self.store, &self.scope, &self.key, false, self.controlled, self.on_open_change.as_ref(), state, tx);
                true
            }
            Key::Down => { self.step(1); true }
            Key::Up => { self.step(-1); true }
            Key::PageDown => { self.select_edge(false); true }
            Key::PageUp => { self.select_edge(true); true }
            Key::Enter => {
                let cur = self.store.get::<PaletteSessionState>(&self.scope, &self.key).map_or(0, |s| s.selected_index);
                let picked = self.enabled.iter().find(|(idx, _, _)| *idx >= cur).or_else(|| self.enabled.first());
                if let Some((_, id, exec)) = picked {
                    execute_entry(state, tx, &self.store, &self.scope, &self.key, id, exec.as_ref(), self.max_recent, self.controlled, self.on_open_change.as_ref(), self.on_select.as_ref());
                }
                true
            }
            _ => false,
        }
    }

    fn step(&self, delta: isize) {
        if self.enabled.is_empty() { return; }
        self.store.update(&self.scope, &self.key, PaletteSessionState::default, |st| {
            let cur = self.enabled.iter().position(|(idx, _, _)| *idx >= st.selected_index).unwrap_or(0);
            let next = ((cur as isize + delta).rem_euclid(self.enabled.len() as isize)) as usize;
            st.selected_index = self.enabled[next].0;
        });
    }

    fn select_edge(&self, first: bool) {
        let Some(target) = (if first { self.enabled.first() } else { self.enabled.last() }) else { return; };
        self.store.update(&self.scope, &self.key, PaletteSessionState::default, |st| {
            st.selected_index = target.0;
        });
    }
}

fn build_group_header(key: String, label: &str, theme: &AntTheme) -> El {
    el().key(key).w_full().px(10.0).pt(6.0).pb(2.0)
        .child(text(label.to_owned()).font(theme.font_sm()).color(theme.color_text_tertiary))
}

fn collect_visible_commands<'a>(commands: &'a [CommandSpec], query: &str, recent_ids: &[String], max_recent: usize) -> Vec<VisibleCommand<'a>> {
    if query.trim().is_empty() {
        let (mut out, mut used) = (Vec::with_capacity(commands.len()), HashSet::new());
        for rid in recent_ids.iter().take(max_recent) {
            if let Some((idx, spec)) = commands.iter().enumerate().find(|(i, c)| !used.contains(i) && c.id == *rid) {
                used.insert(idx);
                out.push(VisibleCommand { spec, group: PaletteGroup::Recent });
            }
        }
        for (idx, spec) in commands.iter().enumerate() {
            if !used.contains(&idx) {
                out.push(VisibleCommand { spec, group: PaletteGroup::All });
            }
        }
        return out;
    }
    let mut ranked: Vec<(i32, bool, usize, usize, &'a CommandSpec)> = commands.iter().enumerate()
        .filter_map(|(orig_idx, spec)| {
            let score = score_command(query, spec)?;
            let recent_pos = recent_ids.iter().position(|id| id == &spec.id);
            Some((score, recent_pos.is_some(), recent_pos.unwrap_or(usize::MAX), orig_idx, spec))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)).then_with(|| a.2.cmp(&b.2)).then_with(|| a.3.cmp(&b.3)));
    ranked.into_iter().map(|(_, _, _, _, spec)| VisibleCommand { spec, group: PaletteGroup::Search }).collect()
}

fn score_command(query: &str, spec: &CommandSpec) -> Option<i32> {
    let title_text = spec.effective_search_text();
    let title_score = fuzzy_match_score(query, &title_text).map(|m| m.score + 50);
    let combined_score = spec.category.as_ref().and_then(|cat| fuzzy_match_score(query, &format!("{cat}: {title_text}")).map(|m| m.score));
    match (title_score, combined_score) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

fn resolve_active_index(visible: &[VisibleCommand<'_>], selected: usize) -> Option<usize> {
    if visible.is_empty() { return None; }
    let clamped = selected.min(visible.len() - 1);
    if !visible[clamped].spec.disabled { return Some(clamped); }
    visible.iter().enumerate().skip(clamped).chain(visible.iter().enumerate().take(clamped))
        .find(|(_, item)| !item.spec.disabled).map(|(i, _)| i)
}

fn matches_hotkey(hotkey: KeyChord, ev: &KeyEvent, tx: &Tx, platform: Option<PlatformTarget>) -> bool {
    match platform {
        Some(p) => hotkey.matches_tx_on(ev, tx, p),
        None => hotkey.matches_tx(ev, tx),
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_open_transition(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    open: bool,
    controlled: bool,
    on_open_change: Option<&BoolHandler>,
    state: StateAccess<'_>,
    tx: &mut Tx,
) {
    if !controlled {
        CommandPalette::set_open(store, scope, key, open);
    } else {
        store.update(scope, key, PaletteSessionState::default, |st| {
            st.query = TextEdit::default();
            st.selected_index = 0;
        });
    }
    if let Some(cb) = on_open_change {
        cb.call(state, open, tx);
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_entry(
    mut state: StateAccess<'_>,
    tx: &mut Tx,
    store: &WidgetStore,
    scope: &str,
    key: &str,
    cmd_id: &str,
    on_execute: Option<&TxHandler>,
    max_recent: usize,
    controlled: bool,
    on_open_change: Option<&BoolHandler>,
    on_select: Option<&SelectCallback>,
) {
    store.update(scope, key, PaletteSessionState::default, |st| {
        if max_recent > 0 {
            st.recent_ids.retain(|id| id != cmd_id);
            st.recent_ids.insert(0, cmd_id.to_owned());
            st.recent_ids.truncate(max_recent);
        }
        st.query = TextEdit::default();
        st.selected_index = 0;
    });
    if !controlled {
        store.set(scope, &open_store_key(key), false);
    }
    if let Some(cb) = on_open_change {
        cb.call(state.reborrow(), false, tx);
    }
    if let Some(exec) = on_execute {
        exec.call(state.reborrow(), tx);
    }
    if let Some(sel) = on_select {
        sel(state, cmd_id, tx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use antd_primitives::app_root::AntApp;
    use antd_primitives::testing::RuneTestHarness;
    use antd_tokens::locale::AntLocale;

    #[derive(Clone, Default)]
    struct PaletteTestState {
        executed: Vec<String>,
        open_events: Vec<bool>,
    }

    fn test_commands() -> Vec<CommandSpec> {
        vec![
            CommandSpec::new("git.status", "Git: Status").category("Git").chord(KeyChord::mod_key('g'))
                .on_execute(|s: &mut PaletteTestState, _| s.executed.push("git.status".into())),
            CommandSpec::new("settings.open", "Open User Settings").category("Preferences").chord(KeyChord::parse("mod+,").unwrap())
                .on_execute(|s: &mut PaletteTestState, _| s.executed.push("settings.open".into())),
            CommandSpec::new("file.save", "Save File").category("File").chord(KeyChord::mod_key('s'))
                .on_execute(|s: &mut PaletteTestState, _| s.executed.push("file.save".into())),
        ]
    }

    #[test]
    fn fuzzy_match_ranks_subsequences_and_rejects_missing_chars() {
        let m_gs = fuzzy_match_score("gs", "Git: Status").expect("gs should match Git: Status");
        let m_other = fuzzy_match_score("gs", "Plugins List").expect("gs should match Plugins List");
        assert!(m_gs.score > m_other.score);
        assert!(fuzzy_match_score("xyz", "Git: Status").is_none());
        assert!(fuzzy_match_score("设置", "打开工作区设置").is_some());
    }

    #[test]
    fn mod_k_fuzzy_filter_enter_updates_lru_and_escape_returns_focus() {
        let view = |s: &PaletteTestState, cx: &UiCtx| {
            let trigger = el().key("palette-trigger").size(120.0, 32.0).focusable(true).focus_on_press().child(text("Open"));
            let palette = CommandPalette::new("cmd-palette")
                .commands(test_commands())
                .focus_return_to("palette-trigger")
                .on_open_change(|st: &mut PaletteTestState, open, _| st.open_events.push(open))
                .build(cx);
            let _ = &s.executed;
            AntApp::new(col().child(trigger).child(palette)).build(cx)
        };

        let mut h = RuneTestHarness::new(PaletteTestState::default(), view, (960.0, 640.0));
        h.click_key("palette-trigger");
        h.assert_focus_returned("palette-trigger");

        let mod_k = KeyChord::mod_key('k').mods_for(PlatformTarget::current());
        h.press_key_with_mods(Key::Command('k'), mod_k);
        assert!(h.find("cmd-palette-dialog").is_some(), "Mod+K should open palette");
        assert!(h.find("cmd-palette-input").is_some());

        h.type_text("gstat");
        assert!(h.find("cmd-palette-row-0-git.status").is_some());
        assert!(h.find("cmd-palette-row-1-settings.open").is_none());

        h.press_key(Key::Enter);
        assert_eq!(h.state().executed, vec!["git.status"]);
        assert!(h.find("cmd-palette-dialog").is_none());

        h.press_key_with_mods(Key::Command('k'), mod_k);
        assert!(h.find("cmd-palette-group-recent").is_some());
        assert!(h.find("cmd-palette-group-all").is_some());
        assert!(h.find("cmd-palette-row-0-git.status").is_some());

        h.press_key(Key::Down);
        h.press_key(Key::Enter);
        assert_eq!(h.state().executed, vec!["git.status", "settings.open"]);

        h.press_key_with_mods(Key::Command('k'), mod_k);
        assert!(h.find("cmd-palette-dialog").is_some());
        h.press_key(Key::Escape);
        assert!(h.find("cmd-palette-dialog").is_none());
        h.assert_focus_returned("palette-trigger");
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn command_palette_switches_locale_copy_lazily() {
        let view = |_s: &PaletteTestState, cx: &UiCtx| {
            let palette = CommandPalette::new("loc-palette").default_open(true).commands(test_commands()).build(cx);
            AntApp::new(palette).build(cx)
        };
        let mut h = RuneTestHarness::new(PaletteTestState::default(), view, (800.0, 600.0));
        let all_en = DesktopLocale::en_us().command_palette.all_commands_group;
        let all_text = h.elements().iter().filter_map(|e| e.text.as_deref()).collect::<Vec<_>>().join(" ");
        assert!(all_text.contains(&all_en));

        h.set_locale(AntLocale::zh_cn());
        assert!(h.elements().iter().any(|e| e.text.as_deref() == Some(DesktopLocale::zh_cn().command_palette.all_commands_group.as_str())));

        h.type_text("zzzz");
        assert!(h.find("loc-palette-empty").is_some());
        assert!(h.elements().iter().any(|e| e.text.as_deref() == Some(DesktopLocale::zh_cn().command_palette.empty_text.as_str())));
    }
}
