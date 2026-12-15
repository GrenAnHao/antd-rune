//! Headless desktop multi-selection, anchor-to-target range selection, arrow cursor
//! navigation, and typeahead prefix matching (`SelectionModel`).

use std::collections::BTreeSet;

use rune::{Key, KeyEvent, Mods};

/// Default pause in seconds after which typeahead starts a fresh prefix.
const DEFAULT_TYPEAHEAD_TIMEOUT_SECS: f64 = 1.0;

/// Selection cardinality policy for [`SelectionModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectionMode {
    /// At most one item may be selected at a time.
    #[default]
    Single,
    /// Arbitrary sets of items may be selected via `Shift` range and `Ctrl`/`Cmd` toggle.
    Multiple,
}

/// Outcome returned by [`SelectionModel::handle_key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionKeyOutcome {
    /// Keyboard cursor moved to `index` without changing the selected set.
    Moved(usize),
    /// Selection changed (via follow-focus, `Shift` range extension, or `Ctrl/Cmd+A`).
    SelectionChanged(usize),
    /// Item at `index` was toggled (`Space`).
    Toggled(usize),
    /// Item at `index` was activated (`Enter`).
    Activated(usize),
    /// Key event was ignored.
    Ignored,
}

/// Headless desktop selection, cursor, anchor, and typeahead state machine.
///
/// Tracks a deterministic sorted set of selected indices (`BTreeSet<usize>`), keyboard focus
/// `cursor`, range `anchor`, and timed prefix-search buffer while skipping disabled items on
/// navigation, range extension, and typeahead jumps.
///
/// # Example
///
/// ```rust
/// use antd_primitives::primitives::{SelectionMode, SelectionModel};
///
/// let mut model = SelectionModel::new(SelectionMode::Multiple);
/// model.select_only(2);
/// model.select_range(5);
/// assert_eq!(model.selected_vec(), vec![2, 3, 4, 5]);
///
/// model.toggle_item(3);
/// assert_eq!(model.selected_vec(), vec![2, 4, 5]);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionModel {
    mode: SelectionMode,
    selected: BTreeSet<usize>,
    cursor: Option<usize>,
    anchor: Option<usize>,
    wrap: bool,
    typeahead_prefix: String,
    typeahead_at: Option<f64>,
    typeahead_timeout: f64,
}

impl Default for SelectionModel {
    fn default() -> Self {
        Self::new(SelectionMode::Single)
    }
}

impl SelectionModel {
    /// Creates a new empty [`SelectionModel`] with the given [`SelectionMode`].
    pub fn new(mode: SelectionMode) -> Self {
        Self {
            mode,
            selected: BTreeSet::new(),
            cursor: None,
            anchor: None,
            wrap: false,
            typeahead_prefix: String::new(),
            typeahead_at: None,
            typeahead_timeout: DEFAULT_TYPEAHEAD_TIMEOUT_SECS,
        }
    }

    /// Creates a single-selection model.
    pub fn single() -> Self {
        Self::new(SelectionMode::Single)
    }

    /// Creates a multi-selection model.
    pub fn multiple() -> Self {
        Self::new(SelectionMode::Multiple)
    }

    /// Configures whether arrow navigation wraps around at list boundaries (default `false`).
    pub fn with_wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Updates arrow boundary wrapping behavior in place.
    pub fn set_wrap(&mut self, wrap: bool) {
        self.wrap = wrap;
    }

    /// Configures the pause duration in seconds before typeahead starts a fresh prefix.
    pub fn with_typeahead_timeout(mut self, secs: f64) -> Self {
        if secs.is_finite() && secs >= 0.0 {
            self.typeahead_timeout = secs;
        }
        self
    }

    /// Active [`SelectionMode`].
    pub fn mode(&self) -> SelectionMode {
        self.mode
    }

    /// Updates [`SelectionMode`], collapsing multi-selection to at most one item when switching
    /// to [`SelectionMode::Single`].
    pub fn set_mode(&mut self, mode: SelectionMode) {
        self.mode = mode;
        if mode == SelectionMode::Single && self.selected.len() > 1 {
            let keep = self
                .cursor
                .filter(|idx| self.selected.contains(idx))
                .or_else(|| self.selected.iter().next().copied());
            self.selected.clear();
            if let Some(idx) = keep {
                self.selected.insert(idx);
                self.cursor = Some(idx);
                self.anchor = Some(idx);
            }
        }
    }

    /// Borrowed sorted set of currently selected item indices.
    pub fn selected(&self) -> &BTreeSet<usize> {
        &self.selected
    }

    /// Returns the currently selected indices in ascending order.
    pub fn selected_vec(&self) -> Vec<usize> {
        self.selected.iter().copied().collect()
    }

    /// Number of currently selected items.
    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    /// Returns `true` if no items are selected.
    pub fn is_selection_empty(&self) -> bool {
        self.selected.is_empty()
    }

    /// Returns `true` if `index` is currently selected.
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.contains(&index)
    }

    /// Active keyboard cursor index, if any.
    pub fn cursor(&self) -> Option<usize> {
        self.cursor
    }

    /// Sets the active keyboard cursor directly without altering selection.
    pub fn set_cursor(&mut self, cursor: Option<usize>) {
        self.cursor = cursor;
        self.reset_typeahead();
    }

    /// Current `Shift`-range anchor index, if any.
    pub fn anchor(&self) -> Option<usize> {
        self.anchor
    }

    /// Plain click: replaces the selection with `{index}` and places both cursor and anchor there.
    pub fn select_only(&mut self, index: usize) {
        self.selected.clear();
        self.selected.insert(index);
        self.cursor = Some(index);
        self.anchor = Some(index);
        self.reset_typeahead();
    }

    /// Plain click honoring `is_disabled`; returns `false` without changing state if disabled.
    pub fn select_only_if(&mut self, index: usize, is_disabled: impl Fn(usize) -> bool) -> bool {
        if is_disabled(index) { return false; }
        self.select_only(index);
        true
    }

    /// `Ctrl`/`Cmd` click: toggles `index` in [`SelectionMode::Multiple`] (or toggles/switches
    /// the single selection in [`SelectionMode::Single`]), updating cursor and anchor to `index`.
    pub fn toggle_item(&mut self, index: usize) {
        match self.mode {
            SelectionMode::Single => {
                if !self.selected.remove(&index) {
                    self.selected.clear();
                    self.selected.insert(index);
                }
            }
            SelectionMode::Multiple => {
                if !self.selected.remove(&index) { self.selected.insert(index); }
            }
        }
        self.cursor = Some(index);
        self.anchor = Some(index);
        self.reset_typeahead();
    }

    /// `Ctrl`/`Cmd` click honoring `is_disabled`; returns `false` if `index` is disabled.
    pub fn toggle_item_if(&mut self, index: usize, is_disabled: impl Fn(usize) -> bool) -> bool {
        if is_disabled(index) { return false; }
        self.toggle_item(index);
        true
    }

    /// `Shift` click: selects the contiguous inclusive range between `anchor` and `target`,
    /// preserving `anchor` and moving `cursor` to `target`.
    pub fn select_range(&mut self, target: usize) {
        self.select_range_skipping(target, |_| false);
    }

    /// `Shift` click skipping disabled items within `[anchor..=target]`.
    pub fn select_range_skipping(&mut self, target: usize, is_disabled: impl Fn(usize) -> bool) -> bool {
        self.apply_range(target, false, &is_disabled)
    }

    /// Additive `Ctrl/Cmd+Shift` range: adds all enabled items in `[anchor..=target]`.
    pub fn add_range_skipping(&mut self, target: usize, is_disabled: impl Fn(usize) -> bool) -> bool {
        self.apply_range(target, true, &is_disabled)
    }

    fn apply_range(
        &mut self,
        target: usize,
        additive: bool,
        is_disabled: &impl Fn(usize) -> bool,
    ) -> bool {
        if is_disabled(target) {
            return false;
        }
        if self.mode == SelectionMode::Single {
            self.select_only(target);
            return true;
        }
        let anchor = self.anchor.filter(|&a| !is_disabled(a)).unwrap_or(target);
        self.anchor = Some(anchor);
        let (lo, hi) = (anchor.min(target), anchor.max(target));
        if !additive {
            self.selected.clear();
        }
        for i in lo..=hi {
            if !is_disabled(i) {
                self.selected.insert(i);
            }
        }
        self.cursor = Some(target);
        self.reset_typeahead();
        true
    }

    /// Applies a pointer click on `index` with keyboard modifiers (`Shift`, `Ctrl`/`Cmd`),
    /// skipping disabled items.
    pub fn click(
        &mut self,
        index: usize,
        mods: Mods,
        is_disabled: impl Fn(usize) -> bool,
    ) -> bool {
        let toggle = mods.cmd || mods.ctrl;
        match (self.mode, mods.shift, toggle) {
            (SelectionMode::Multiple, true, true) => self.add_range_skipping(index, is_disabled),
            (SelectionMode::Multiple, true, false) => {
                self.select_range_skipping(index, is_disabled)
            }
            (_, _, true) => self.toggle_item_if(index, is_disabled),
            _ => self.select_only_if(index, is_disabled),
        }
    }

    /// Selects all enabled items in `0..len` (in [`SelectionMode::Multiple`]) or no-op in
    /// [`SelectionMode::Single`].
    pub fn select_all(&mut self, len: usize, is_disabled: impl Fn(usize) -> bool) {
        if self.mode != SelectionMode::Multiple {
            return;
        }
        self.selected = (0..len).filter(|&i| !is_disabled(i)).collect();
        if self.cursor.is_none() {
            self.cursor = self.selected.iter().next().copied();
        }
        if self.anchor.is_none() {
            self.anchor = self.cursor;
        }
        self.reset_typeahead();
    }

    /// Replaces the selected set explicitly (clamped to 1 item in [`SelectionMode::Single`]).
    pub fn set_selected(&mut self, indices: impl IntoIterator<Item = usize>) {
        self.selected.clear();
        for idx in indices {
            self.selected.insert(idx);
            if self.mode == SelectionMode::Single {
                break;
            }
        }
        self.cursor = self.selected.iter().next().copied();
        self.anchor = self.cursor;
        self.reset_typeahead();
    }

    /// Clears all selected items, cursor, anchor, and typeahead state.
    pub fn clear(&mut self) {
        self.selected.clear();
        self.cursor = None;
        self.anchor = None;
        self.reset_typeahead();
    }

    /// Moves the keyboard cursor by `delta` (`-1` up, `+1` down, `±page` for PageUp/PageDown),
    /// skipping disabled items without modifying the current selection.
    pub fn move_cursor(&mut self, delta: isize, len: usize, is_disabled: impl Fn(usize) -> bool) -> Option<usize> {
        let next = step_enabled(self.cursor, delta, len, self.wrap, &is_disabled);
        self.cursor = next;
        self.reset_typeahead();
        next
    }

    /// Moves the keyboard cursor to the first enabled item in `0..len`.
    pub fn move_cursor_home(&mut self, len: usize, is_disabled: impl Fn(usize) -> bool) -> Option<usize> {
        self.cursor = (0..len).find(|&i| !is_disabled(i));
        self.reset_typeahead();
        self.cursor
    }

    /// Moves the keyboard cursor to the last enabled item in `0..len`.
    pub fn move_cursor_end(&mut self, len: usize, is_disabled: impl Fn(usize) -> bool) -> Option<usize> {
        self.cursor = (0..len).rfind(|&i| !is_disabled(i));
        self.reset_typeahead();
        self.cursor
    }

    /// Moves the cursor by `delta` (skipping disabled items) and extends the contiguous selection
    /// from `anchor` to the landed cursor (`Shift+Arrow` semantics).
    ///
    /// In [`SelectionMode::Single`], selects only the newly focused enabled item.
    pub fn extend_selection(&mut self, delta: isize, len: usize, is_disabled: impl Fn(usize) -> bool) -> Option<usize> {
        let next = step_enabled(self.cursor, delta, len, self.wrap, &is_disabled)?;
        self.apply_extend_target(next, self.cursor, len, &is_disabled);
        Some(next)
    }

    /// Extends the contiguous selection from `anchor` to the first enabled item (`Shift+Home`).
    pub fn extend_to_home(&mut self, len: usize, is_disabled: impl Fn(usize) -> bool) -> Option<usize> {
        let next = (0..len).find(|&i| !is_disabled(i))?;
        self.apply_extend_target(next, self.cursor, len, &is_disabled);
        Some(next)
    }

    /// Extends the contiguous selection from `anchor` to the last enabled item (`Shift+End`).
    pub fn extend_to_end(&mut self, len: usize, is_disabled: impl Fn(usize) -> bool) -> Option<usize> {
        let next = (0..len).rfind(|&i| !is_disabled(i))?;
        self.apply_extend_target(next, self.cursor, len, &is_disabled);
        Some(next)
    }

    fn apply_extend_target(
        &mut self,
        next: usize,
        prev_cursor: Option<usize>,
        len: usize,
        is_disabled: &impl Fn(usize) -> bool,
    ) {
        if self.mode == SelectionMode::Single {
            self.select_only(next);
            return;
        }
        let anchor = self
            .anchor
            .filter(|&a| a < len && !is_disabled(a))
            .or_else(|| prev_cursor.filter(|&c| c < len && !is_disabled(c)))
            .unwrap_or(next);
        self.anchor = Some(anchor);
        let (lo, hi) = (anchor.min(next), anchor.max(next));
        self.selected = (lo..=hi).filter(|&i| !is_disabled(i)).collect();
        self.cursor = Some(next);
        self.reset_typeahead();
    }

    /// Performs a case-insensitive prefix search over item labels starting from the current
    /// cursor, skipping disabled items, and updates [`Self::cursor`] on match.
    ///
    /// A single-character query cycles past the current cursor so repeated key presses step
    /// through all matching items; a multi-character prefix matches starting at the current
    /// cursor so incremental typing stays on an already-matching row.
    pub fn typeahead_match<'a>(
        &mut self,
        prefix: &str,
        len: usize,
        label_at: impl Fn(usize) -> &'a str,
        is_disabled: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        if len == 0 || prefix.is_empty() {
            return None;
        }
        let mut chars = prefix.chars();
        let first = chars.next()?;
        let cycle = chars.next().is_none();
        self.find_typeahead_match(prefix, cycle, len, &label_at, &is_disabled)
            .or_else(|| {
                // If an all-identical multi-char prefix came directly from repeated input, fall back to cycling first char.
                let all_same = prefix.chars().all(|c| c == first);
                if all_same && !cycle {
                    let single = &prefix[..first.len_utf8()];
                    self.find_typeahead_match(single, true, len, &label_at, &is_disabled)
                } else {
                    None
                }
            })
    }

    /// Appends typed text `ch` at steady-clock time `now_secs` to the internal typeahead buffer
    /// (resetting after [`Self::with_typeahead_timeout`] idle) and moves the cursor to the next
    /// matching enabled item.
    pub fn typeahead_char<'a>(
        &mut self,
        ch: &str,
        now_secs: f64,
        len: usize,
        label_at: impl Fn(usize) -> &'a str,
        is_disabled: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        if len == 0 || ch.is_empty() || ch.trim().is_empty() {
            return None;
        }
        let reset = self.typeahead_at.is_none_or(|prev| {
            !now_secs.is_finite() || now_secs < prev || (now_secs - prev) > self.typeahead_timeout
        });
        if reset {
            self.typeahead_prefix.clear();
        }
        self.typeahead_at = Some(now_secs);
        push_lowercase(&mut self.typeahead_prefix, ch);

        let prefix = self.typeahead_prefix.clone();
        let mut chars = prefix.chars();
        let first = chars.next()?;
        let all_same = chars.all(|c| c == first);
        let (needle, cycle) = if all_same {
            (&prefix[..first.len_utf8()], true)
        } else {
            (prefix.as_str(), false)
        };
        self.find_typeahead_match(needle, cycle, len, &label_at, &is_disabled)
    }

    fn find_typeahead_match<'a>(
        &mut self,
        needle: &str,
        cycle: bool,
        len: usize,
        label_at: &dyn Fn(usize) -> &'a str,
        is_disabled: &dyn Fn(usize) -> bool,
    ) -> Option<usize> {
        let start = match self.cursor {
            Some(c) if c < len && cycle => (c + 1) % len,
            Some(c) if c < len => c,
            _ => 0,
        };
        let found = (0..len)
            .map(|offset| (start + offset) % len)
            .find(|&idx| !is_disabled(idx) && starts_with_ignore_case(label_at(idx), needle));
        if let Some(idx) = found {
            self.cursor = Some(idx);
        }
        found
    }

    /// Clears any accumulated typeahead prefix buffer.
    pub fn reset_typeahead(&mut self) {
        self.typeahead_prefix.clear();
        self.typeahead_at = None;
    }

    /// Decodes desktop keyboard navigation (`Up`/`Down`/`Home`/`End`/`PageUp`/`PageDown`,
    /// `Shift` extension, `Ctrl/Cmd+A`, `Space` toggle, `Enter` activate, and printable
    /// typeahead) against items `0..len`.
    pub fn handle_key<'a>(
        &mut self,
        ev: &KeyEvent,
        len: usize,
        page_size: usize,
        now_secs: f64,
        follow_focus: bool,
        label_at: impl Fn(usize) -> &'a str,
        is_disabled: impl Fn(usize) -> bool,
    ) -> SelectionKeyOutcome {
        if len == 0 || ev.mods.alt || (ev.mods.logo && !ev.mods.cmd) {
            return SelectionKeyOutcome::Ignored;
        }
        let primary_mod = ev.mods.cmd || ev.mods.ctrl;
        if ev.is_command('a') && self.mode == SelectionMode::Multiple {
            self.select_all(len, &is_disabled);
            return self
                .cursor
                .map_or(SelectionKeyOutcome::Ignored, SelectionKeyOutcome::SelectionChanged);
        }
        if primary_mod && !matches!(&ev.key, Key::Text(t) if t == " ") {
            return SelectionKeyOutcome::Ignored;
        }

        let page = page_size.max(1) as isize;
        let nav_step = match &ev.key {
            Key::Up => Some(NavTarget::Delta(-1)),
            Key::Down => Some(NavTarget::Delta(1)),
            Key::PageUp => Some(NavTarget::Delta(-page)),
            Key::PageDown => Some(NavTarget::Delta(page)),
            Key::Home => Some(NavTarget::Home),
            Key::End => Some(NavTarget::End),
            _ => None,
        };
        if let Some(step) = nav_step {
            let landed = match (ev.mods.shift, step) {
                (true, NavTarget::Delta(d)) => self.extend_selection(d, len, &is_disabled),
                (true, NavTarget::Home) => self.extend_to_home(len, &is_disabled),
                (true, NavTarget::End) => self.extend_to_end(len, &is_disabled),
                (false, NavTarget::Delta(d)) => self.move_cursor(d, len, &is_disabled),
                (false, NavTarget::Home) => self.move_cursor_home(len, &is_disabled),
                (false, NavTarget::End) => self.move_cursor_end(len, &is_disabled),
            };
            let Some(idx) = landed else { return SelectionKeyOutcome::Ignored; };
            return if ev.mods.shift {
                SelectionKeyOutcome::SelectionChanged(idx)
            } else if follow_focus {
                self.select_only(idx);
                SelectionKeyOutcome::SelectionChanged(idx)
            } else {
                SelectionKeyOutcome::Moved(idx)
            };
        }

        if let Key::Text(t) = &ev.key {
            if !ev.mods.shift && t == " " {
                if let Some(cur) = self.cursor.filter(|&i| i < len && !is_disabled(i)) {
                    self.toggle_item(cur);
                    return SelectionKeyOutcome::Toggled(cur);
                }
                return SelectionKeyOutcome::Ignored;
            }
            if !t.trim().is_empty() {
                return self
                    .typeahead_char(t, now_secs, len, label_at, is_disabled)
                    .map_or(SelectionKeyOutcome::Ignored, SelectionKeyOutcome::Moved);
            }
            return SelectionKeyOutcome::Ignored;
        }
        if !ev.mods.shift && ev.key == Key::Enter {
            if let Some(cur) = self.cursor.filter(|&i| i < len && !is_disabled(i)) {
                return SelectionKeyOutcome::Activated(cur);
            }
        }
        SelectionKeyOutcome::Ignored
    }
}

#[derive(Clone, Copy)]
enum NavTarget {
    Delta(isize),
    Home,
    End,
}

fn step_enabled(
    at: Option<usize>,
    delta: isize,
    len: usize,
    wrap: bool,
    is_disabled: &impl Fn(usize) -> bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let valid_at = at.filter(|&i| i < len);
    let Some(cur) = valid_at else {
        return if delta < 0 {
            (0..len).rfind(|&i| !is_disabled(i))
        } else {
            (0..len).find(|&i| !is_disabled(i))
        };
    };
    if delta == 0 {
        return (!is_disabled(cur))
            .then_some(cur)
            .or_else(|| (cur..len).find(|&i| !is_disabled(i)))
            .or_else(|| (0..cur).rfind(|&i| !is_disabled(i)));
    }
    if delta == 1 {
        return ((cur + 1)..len).find(|&i| !is_disabled(i)).or_else(|| {
            if wrap { (0..=cur).find(|&i| !is_disabled(i)) }
            else { (!is_disabled(cur)).then_some(cur).or_else(|| (0..cur).rfind(|&i| !is_disabled(i))) }
        });
    }
    if delta == -1 {
        return (0..cur).rfind(|&i| !is_disabled(i)).or_else(|| {
            if wrap { (cur..len).rfind(|&i| !is_disabled(i)) }
            else { (!is_disabled(cur)).then_some(cur).or_else(|| ((cur + 1)..len).find(|&i| !is_disabled(i))) }
        });
    }
    if delta > 1 {
        let target = cur.saturating_add(delta as usize).min(len - 1);
        return (target..len).find(|&i| !is_disabled(i))
            .or_else(|| ((cur + 1)..target).rfind(|&i| !is_disabled(i)))
            .or_else(|| (!is_disabled(cur)).then_some(cur));
    }
    let target = cur.saturating_sub(delta.unsigned_abs());
    (0..=target).rfind(|&i| !is_disabled(i))
        .or_else(|| ((target + 1)..cur).find(|&i| !is_disabled(i)))
        .or_else(|| (!is_disabled(cur)).then_some(cur))
}

fn push_lowercase(buf: &mut String, text: &str) {
    if text.is_ascii() {
        let start = buf.len();
        buf.push_str(text);
        buf[start..].make_ascii_lowercase();
    } else {
        buf.push_str(&text.to_lowercase());
    }
}

fn starts_with_ignore_case(label: &str, needle: &str) -> bool {
    if label.is_ascii() && needle.is_ascii() {
        return label.len() >= needle.len()
            && label.as_bytes()[..needle.len()].eq_ignore_ascii_case(needle.as_bytes());
    }
    let needle_lower = if needle.is_ascii() {
        let mut s = needle.to_owned();
        s.make_ascii_lowercase();
        s
    } else {
        needle.to_lowercase()
    };
    if label.contains('Σ') {
        return label.to_lowercase().starts_with(&needle_lower);
    }
    let mut folded = label.chars().flat_map(char::to_lowercase);
    needle_lower.chars().all(|n| folded.next() == Some(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_range_and_ctrl_toggle_sequence() {
        let mut sel = SelectionModel::new(SelectionMode::Multiple);

        sel.select_only(2);
        assert_eq!(sel.selected_vec(), vec![2]);
        assert_eq!(sel.cursor(), Some(2));
        assert_eq!(sel.anchor(), Some(2));

        sel.select_range(5);
        assert_eq!(sel.selected_vec(), vec![2, 3, 4, 5]);
        assert_eq!(sel.cursor(), Some(5));
        assert_eq!(sel.anchor(), Some(2));

        sel.toggle_item(3);
        assert_eq!(sel.selected_vec(), vec![2, 4, 5]);
        assert_eq!(sel.cursor(), Some(3));
        assert_eq!(sel.anchor(), Some(3));

        // Reverse Shift selection pivots around the new anchor (3 -> 1)
        sel.select_range(1);
        assert_eq!(sel.selected_vec(), vec![1, 2, 3]);
        assert_eq!(sel.anchor(), Some(3));
        assert_eq!(sel.cursor(), Some(1));
    }

    #[test]
    fn modifier_clicks_handle_ctrl_cmd_and_single_mode() {
        let mut multi = SelectionModel::multiple();
        let shift = Mods { shift: true, ..Mods::NONE };
        let ctrl = Mods { ctrl: true, ..Mods::NONE };
        let cmd = Mods { cmd: true, ..Mods::NONE };

        assert!(multi.click(2, Mods::NONE, |_| false));
        assert!(multi.click(5, shift, |_| false));
        assert_eq!(multi.selected_vec(), vec![2, 3, 4, 5]);

        assert!(multi.click(3, ctrl, |_| false));
        assert_eq!(multi.selected_vec(), vec![2, 4, 5]);

        assert!(multi.click(6, cmd, |_| false));
        assert_eq!(multi.selected_vec(), vec![2, 4, 5, 6]);

        // Single mode clamps to at most 1 item.
        let mut single = SelectionModel::single();
        assert!(single.click(1, Mods::NONE, |_| false));
        assert!(single.click(4, shift, |_| false));
        assert_eq!(single.selected_vec(), vec![4]);
        assert!(single.click(4, ctrl, |_| false));
        assert!(single.is_selection_empty());
    }

    #[test]
    fn arrow_cursor_and_extend_selection_skip_disabled_items() {
        // Items: [0: ok, 1: disabled, 2: ok, 3: disabled, 4: ok, 5: ok]
        let disabled = |i: usize| matches!(i, 1 | 3);
        let mut sel = SelectionModel::multiple();

        assert_eq!(sel.move_cursor(1, 6, disabled), Some(0));
        assert_eq!(sel.move_cursor(1, 6, disabled), Some(2));
        assert_eq!(sel.move_cursor(1, 6, disabled), Some(4));
        assert_eq!(sel.move_cursor(1, 6, disabled), Some(5));
        // Stops at end when wrap == false
        assert_eq!(sel.move_cursor(1, 6, disabled), Some(5));
        assert_eq!(sel.move_cursor(-1, 6, disabled), Some(4));
        assert_eq!(sel.move_cursor(-1, 6, disabled), Some(2));

        // Disabled click is rejected
        assert!(!sel.select_only_if(3, disabled));
        assert!(sel.select_only_if(2, disabled));
        assert_eq!(sel.selected_vec(), vec![2]);

        // Extend selection skips disabled index 3 -> lands on 4 and excludes 3
        assert_eq!(sel.extend_selection(1, 6, disabled), Some(4));
        assert_eq!(sel.selected_vec(), vec![2, 4]);
        assert_eq!(sel.extend_selection(1, 6, disabled), Some(5));
        assert_eq!(sel.selected_vec(), vec![2, 4, 5]);
        // Shrink back from 5 -> 4, then 4 skips disabled 3 -> lands on 2
        assert_eq!(sel.extend_selection(-1, 6, disabled), Some(4));
        assert_eq!(sel.selected_vec(), vec![2, 4]);
        assert_eq!(sel.extend_selection(-1, 6, disabled), Some(2));
        assert_eq!(sel.selected_vec(), vec![2]);
    }

    #[test]
    fn typeahead_prefix_and_timed_cycling_skip_disabled() {
        let labels = ["Alpha", "Apricot", "Anchor", "Beta", "Éclair", "Gamma"];
        let disabled = |i: usize| i == 1; // "Apricot" disabled
        let label_at = |i: usize| labels[i];

        let mut sel = SelectionModel::multiple();
        assert_eq!(sel.typeahead_match("be", labels.len(), label_at, disabled), Some(3));
        assert_eq!(sel.cursor(), Some(3));

        // Single-char cycling skips disabled "Apricot" (1) and hits "Anchor" (2), then "Alpha" (0)
        assert_eq!(sel.typeahead_match("a", labels.len(), label_at, disabled), Some(0));
        assert_eq!(sel.typeahead_match("a", labels.len(), label_at, disabled), Some(2));
        assert_eq!(sel.typeahead_match("a", labels.len(), label_at, disabled), Some(0));

        // Unicode prefix match
        assert_eq!(sel.typeahead_match("éc", labels.len(), label_at, disabled), Some(4));

        // Timed typing within pause builds "ga", then resets after timeout
        assert_eq!(sel.typeahead_char("g", 1.0, labels.len(), label_at, disabled), Some(5));
        assert_eq!(sel.typeahead_char("a", 1.2, labels.len(), label_at, disabled), Some(5));
        assert_eq!(sel.typeahead_char("b", 3.0, labels.len(), label_at, disabled), Some(3));
    }

    #[test]
    fn handle_key_integrates_arrows_shift_space_and_select_all() {
        let labels = ["One", "Two", "Three", "Four"];
        let mut sel = SelectionModel::multiple();
        sel.select_only(1);

        let shift_down = KeyEvent { key: Key::Down, mods: Mods { shift: true, ..Mods::NONE } };
        assert_eq!(
            sel.handle_key(&shift_down, labels.len(), 2, 0.0, false, |i| labels[i], |_| false),
            SelectionKeyOutcome::SelectionChanged(2)
        );
        assert_eq!(sel.selected_vec(), vec![1, 2]);

        let select_all = KeyEvent {
            key: Key::Command('a'),
            mods: Mods { cmd: true, ..Mods::NONE },
        };
        assert_eq!(
            sel.handle_key(&select_all, labels.len(), 2, 0.0, false, |i| labels[i], |i| i == 0),
            SelectionKeyOutcome::SelectionChanged(2)
        );
        assert_eq!(sel.selected_vec(), vec![1, 2, 3]);
    }
}
