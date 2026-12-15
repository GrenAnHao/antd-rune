//! Ant Design `Select` (`Single`, `Multiple`, `Tags`) with uncontrolled fallback, keyboard
//! navigation (`ArrowUp`/`ArrowDown`/`Enter`/`Escape`), search filtering, option groups,
//! `max_count`, `max_tag_count`, `loading`, `prefix`, clear, lazy i18n, and focus return.

#[path = "select_chrome.rs"]
mod select_chrome;

pub(crate) use select_chrome::{
    apply_field_frame, clear_button, clear_button_with_icon, measured_or_width, popup_frame,
    select_palette, size_radius,
};

use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, KeyHandler, ScrollSpec, TextEdit, Tx, col, el, row, text};
use rune_headless::{EditActs, StrHandler};

use crate::context::UiCtx;
pub use crate::data_entry::auto_complete::AutoComplete;
use crate::icons::AntIcon;
use crate::locale::is_zh_cn_tag;
use crate::primitives::{FieldChrome, PopupFrame};
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Debug, Default)]
struct SelectUiState {
    open: bool,
    selected: Option<Vec<String>>,
    active_idx: Option<usize>,
    query: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectMode {
    #[default]
    Single,
    Multiple,
    Tags,
}

/// Option entry for `Select` (optionally grouped via `.group(...)`).
#[derive(Clone)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub group: Option<String>,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            group: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }
}

fn step_enabled(enabled: &[usize], cur: Option<usize>, delta: isize) -> Option<usize> {
    if enabled.is_empty() {
        return None;
    }
    let pos = cur.and_then(|c| enabled.iter().position(|&i| i == c));
    let next_pos = match pos {
        Some(p) => (p as isize + delta).rem_euclid(enabled.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => enabled.len() - 1,
    };
    Some(enabled[next_pos])
}

/// Ant Design `Select` supporting `Single`, `Multiple`, and `Tags` modes with search, clear,
/// option groups, `max_count`, `max_tag_count`, `loading`, `prefix`, keyboard navigation,
/// lazy `cx.locale()`, and uncontrolled fallback.
pub struct Select<'a> {
    key: String,
    options: Vec<SelectOption>,
    selected: Vec<String>,
    mode: SelectMode,
    open: Option<bool>,
    placeholder: Option<String>,
    not_found_content: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    loading: bool,
    allow_clear: bool,
    searchable: bool,
    max_count: Option<usize>,
    max_tag_count: Option<usize>,
    prefix: Option<String>,
    width: Option<f32>,
    corners_override: Option<[f32; 4]>,
    border_sides_override: Option<[f32; 4]>,
    search_edit: Option<&'a TextEdit>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_choose: Option<StrHandler>,
    on_clear: Option<rune::TxHandler>,
    on_search_edit: Option<EditActs>,
}

impl<'a> Select<'a> {
    pub fn new(key: impl Into<String>, options: Vec<SelectOption>) -> Self {
        Self {
            key: key.into(),
            options,
            selected: Vec::new(),
            mode: SelectMode::Single,
            open: None,
            placeholder: None,
            not_found_content: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            loading: false,
            allow_clear: false,
            searchable: false,
            max_count: None,
            max_tag_count: None,
            prefix: None,
            width: None,
            corners_override: None,
            border_sides_override: None,
            search_edit: None,
            on_toggle: None,
            on_close: None,
            on_choose: None,
            on_clear: None,
            on_search_edit: None,
        }
    }

    pub fn value(mut self, value: Option<&str>) -> Self {
        self.selected = value.map(|v| vec![v.to_owned()]).unwrap_or_default();
        self
    }

    pub fn values(mut self, values: Vec<String>) -> Self { self.selected = values; self }
    pub fn mode(mut self, mode: SelectMode) -> Self { self.mode = mode; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn not_found_content(mut self, msg: impl Into<String>) -> Self { self.not_found_content = Some(msg.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    /// Enables built-in uncontrolled search & tag creation inside the open dropdown.
    pub fn searchable(mut self, searchable: bool) -> Self { self.searchable = searchable; self }
    /// Limits maximum selectable items in `Multiple` / `Tags` mode (official 5.13+ `maxCount`).
    pub fn max_count(mut self, max: usize) -> Self { self.max_count = Some(max.max(1)); self }
    /// Collapses extra selected tags into a `+N...` badge (official `maxTagCount`).
    pub fn max_tag_count(mut self, max: usize) -> Self { self.max_tag_count = Some(max); self }
    /// Prefix label inside the trigger (official 5.22+ `prefix`).
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self { self.prefix = Some(prefix.into()); self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn corners(mut self, corners: [f32; 4]) -> Self { self.corners_override = Some(corners); self }
    pub fn border_sides(mut self, sides: [f32; 4]) -> Self { self.border_sides_override = Some(sides); self }

    pub fn show_search<S: 'static>(
        mut self,
        edit: &'a TextEdit,
        lens: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
    ) -> Self {
        self.search_edit = Some(edit);
        let mut acts = EditActs::new();
        acts.edit(lens);
        self.on_search_edit = Some(acts);
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_choose = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let placeholder = self
            .placeholder
            .unwrap_or_else(|| locale.select.placeholder.clone());
        let search_placeholder = locale.select.search_placeholder.clone();
        let tags_search_placeholder = if is_zh_cn_tag(locale.lang_tag()) {
            "搜索或输入新标签...".to_owned()
        } else {
            "Search or type new tag...".to_owned()
        };
        let empty_text = self
            .not_found_content
            .unwrap_or_else(|| locale.select.not_found.clone());

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = size_radius(theme, size, self.variant);
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };
        let trigger_key = format!("{}/trigger", self.key);
        let is_multi = self.mode != SelectMode::Single;
        let has_builtin_search = self.search_edit.is_none() && (self.searchable || self.mode == SelectMode::Tags);

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let _ = PopupFrame::measured_trigger_width(cx, &trigger_key);
        let ui_snap = store
            .get::<SelectUiState>(scope, &self.key)
            .unwrap_or_default();
        let is_open = self.open.unwrap_or(ui_snap.open) && !self.disabled;
        let cur_selected = if self.on_choose.is_some() {
            self.selected.clone()
        } else {
            ui_snap.selected.clone().unwrap_or_else(|| self.selected.clone())
        };
        let at_max = is_multi && self.max_count.is_some_and(|mc| cur_selected.len() >= mc);

        // Unified uncontrolled + controlled emitters
        let k_ch = self.key.clone();
        let init_sel = cur_selected.clone();
        let max_c = self.max_count;
        let user_choose = self.on_choose.clone();
        let store_ch = store.clone();
        let scope_ch = scope.to_owned();
        let emit_choose: StrHandler = Rc::new(move |s, val, tx| {
            if let Some(cb) = &user_choose {
                cb(s, val, tx);
            } else {
                store_ch.update(&scope_ch, &k_ch, SelectUiState::default, |st| {
                    let list = st.selected.get_or_insert_with(|| init_sel.clone());
                    if is_multi {
                        if let Some(p) = list.iter().position(|x| x == val) {
                            list.remove(p);
                        } else if max_c.is_none_or(|mc| list.len() < mc) {
                            list.push(val.to_owned());
                        }
                    } else {
                        *list = vec![val.to_owned()];
                    }
                    st.query.clear();
                });
            }
        });

        let k_clr = self.key.clone();
        let user_clear = self.on_clear.take();
        let store_clr = store.clone();
        let scope_clr = scope.to_owned();
        let emit_clear = rune::TxHandler::from_erased(move |s, tx| {
            if let Some(cl) = &user_clear {
                cl.call(s, tx);
            } else {
                store_clr.update(&scope_clr, &k_clr, SelectUiState::default, |st| {
                    st.selected = Some(Vec::new());
                });
            }
        });

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            store_cl.update(&scope_cl, &k_cl, SelectUiState::default, |st| {
                st.open = false;
                st.active_idx = None;
                st.query.clear();
            });
            if let Some(cl) = &user_close {
                cl.call(s, tx);
            }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            let store_tog = store.clone();
            let scope_tog = scope.to_owned();
            Some(rune::TxHandler::from_erased(move |_, _| {
                store_tog.update(&scope_tog, &k_tog, SelectUiState::default, |st| {
                    st.open = !st.open;
                    if !st.open {
                        st.active_idx = None;
                        st.query.clear();
                    }
                });
            }))
        } else {
            None
        };

        let raw_search = if let Some(ed) = self.search_edit {
            ed.text.trim().to_owned()
        } else if has_builtin_search {
            ui_snap.query.trim().to_owned()
        } else {
            String::new()
        };
        let needle = raw_search.to_ascii_lowercase();
        let mut filtered: Vec<SelectOption> = self
            .options
            .iter()
            .filter(|o| needle.is_empty() || o.label.to_ascii_lowercase().contains(&needle) || o.value.to_ascii_lowercase().contains(&needle))
            .cloned()
            .collect();
        if self.mode == SelectMode::Tags
            && !raw_search.is_empty()
            && !filtered.iter().any(|o| o.value.eq_ignore_ascii_case(&raw_search) || o.label.eq_ignore_ascii_case(&raw_search))
        {
            filtered.insert(0, SelectOption::new(raw_search.clone(), raw_search.clone()));
        }

        let enabled_indices: Vec<usize> = filtered
            .iter()
            .enumerate()
            .filter(|(_, o)| !o.disabled && !(at_max && !cur_selected.iter().any(|s| s == &o.value)))
            .map(|(i, _)| i)
            .collect();
        let active_idx = ui_snap.active_idx.filter(|i| enabled_indices.contains(i));

        // Keyboard navigation handler shared across trigger and open search box
        let kb_key = self.key.clone();
        let kb_values: Vec<String> = filtered.iter().map(|o| o.value.clone()).collect();
        let kb_enabled = enabled_indices.clone();
        let kb_choose = emit_choose.clone();
        let kb_close = close_handler.clone();
        let kb_toggle = toggle_handler.clone();
        let kb_store = store.clone();
        let kb_scope = scope.to_owned();
        let make_key_handler = move |open_now: bool, capture_text: bool| {
            let (k_id, vals, en, ch, cl, tog, st_ref, sc_ref) = (
                kb_key.clone(), kb_values.clone(), kb_enabled.clone(),
                kb_choose.clone(), kb_close.clone(), kb_toggle.clone(),
                kb_store.clone(), kb_scope.clone(),
            );
            KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| match &ev.key {
                Key::Down | Key::Up => {
                    if !open_now {
                        if let Some(t) = &tog { t.call(s, tx); }
                        return true;
                    }
                    let delta = if ev.key == Key::Down { 1 } else { -1 };
                    st_ref.update(&sc_ref, &k_id, SelectUiState::default, |st| {
                        st.active_idx = step_enabled(&en, st.active_idx, delta);
                    });
                    true
                }
                Key::Enter => {
                    if !open_now {
                        if let Some(t) = &tog { t.call(s, tx); }
                        return true;
                    }
                    let pick_i = st_ref
                        .get::<SelectUiState>(&sc_ref, &k_id)
                        .and_then(|st| st.active_idx)
                        .filter(|i| en.contains(i))
                        .or_else(|| en.first().copied());
                    if let Some(idx) = pick_i && let Some(v) = vals.get(idx) {
                        ch(s.reborrow(), v, tx);
                        if !is_multi { cl.call(s, tx); }
                    }
                    true
                }
                Key::Text(txt) if capture_text && open_now => {
                    if !txt.chars().all(char::is_control) {
                        st_ref.update(&sc_ref, &k_id, SelectUiState::default, |st| {
                            st.query.push_str(txt);
                            st.active_idx = None;
                        });
                        tx.instant();
                        return true;
                    }
                    false
                }
                Key::Backspace if capture_text && open_now => {
                    st_ref.update(&sc_ref, &k_id, SelectUiState::default, |st| {
                        st.query.pop();
                        st.active_idx = None;
                    });
                    tx.instant();
                    true
                }
                _ => false,
            })
        };

        let tag_h = match size {
            ComponentSize::Small => (theme.control_height_sm - 6.0).max(16.0),
            ComponentSize::Middle => (theme.control_height - 8.0).max(20.0),
            ComponentSize::Large => (theme.control_height_lg - 8.0).max(28.0),
        };
        let tag_r = match size {
            ComponentSize::Small => theme.border_radius_xs,
            ComponentSize::Middle => theme.border_radius_sm,
            ComponentSize::Large => theme.border_radius,
        };
        let tag_font = if size == ComponentSize::Small { theme.font_sm() } else { theme.font_base() };

        let content_el = if cur_selected.is_empty() {
            text(placeholder.clone()).grow(1.0).truncate().font(font).color(theme.color_text_placeholder)
        } else if !is_multi {
            let val = &cur_selected[0];
            let lbl = self.options.iter().find(|o| &o.value == val).map_or(val.as_str(), |o| o.label.as_str());
            text(lbl.to_owned()).grow(1.0).truncate().font(font).color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
        } else {
            let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).center_y();
            let filled_variant = self.variant == Variant::Filled && !self.disabled;
            let tag_bg = if filled_variant { theme.color_bg_container } else { theme.color_fill_secondary };
            let visible_n = self.max_tag_count.map_or(cur_selected.len(), |m| m.min(cur_selected.len()));
            for (idx, val) in cur_selected.iter().take(visible_n).enumerate() {
                let lbl = self.options.iter().find(|o| &o.value == val).map_or(val.as_str(), |o| o.label.as_str());
                let mut chip = row()
                    .key(format!("{}/chip-{val}", self.key))
                    .h(tag_h).pl(8.0).pr(if self.disabled { 8.0 } else { 4.0 }).gap(4.0).center_y()
                    .radius(tag_r).fill(tag_bg)
                    .child(text(lbl.to_owned()).font(tag_font).color(if self.disabled { theme.color_text_disabled } else { theme.color_text }));
                if filled_variant { chip = chip.border(1.0, theme.color_split).border_layout(); }
                if !self.disabled {
                    let ch = emit_choose.clone();
                    let v = val.clone();
                    let x = el()
                        .key(format!("{}/tag-x-{idx}", self.key)).role("button").label(format!("Remove {lbl}"))
                        .w(14.0).h(14.0).center().hover_group_pointer().cursor(Cursor::Pointer)
                        .focusable(true).keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| ch(s, &v, tx)))
                        .child(AntIcon::new(&crate::icons::CLOSE).size(10.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(cx));
                    chip = chip.child(x);
                }
                tags = tags.child(chip);
            }
            if cur_selected.len() > visible_n {
                let extra = cur_selected.len() - visible_n;
                tags = tags.child(
                    row()
                        .key(format!("{}/tag-rest", self.key))
                        .h(tag_h).px(8.0).center_y().radius(tag_r).fill(tag_bg)
                        .child(text(format!("+{extra} ...")).font(tag_font).color(theme.color_text_secondary)),
                );
            }
            tags
        };

        let multi_py = ((h - tag_h) * 0.5 - 1.0).max(2.0);
        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(placeholder).expanded(is_open)
            .min_h(h)
            .pl(if is_multi && !cur_selected.is_empty() && self.prefix.is_none() { 4.0 } else { pad_x }).pr(pad_x)
            .py(if is_multi && !cur_selected.is_empty() { multi_py } else { 0.0 })
            .gap(6.0).center_y().corners(self.corners_override.unwrap_or([radius; 4]))
            .focusable(!self.disabled).keyboard_focus_only();
        trigger = PopupFrame::attach_trigger_width_observer(trigger, cx, trigger_key.clone(), is_open);
        trigger = if let Some(w) = self.width { trigger.w(w) } else { trigger.w_full() };

        if let Some(pre) = self.prefix {
            trigger = trigger.child(
                text(pre)
                    .font(font)
                    .color(if self.disabled { theme.color_text_disabled } else { theme.color_text_tertiary }),
            );
        }
        trigger = trigger.child(content_el);

        if is_multi && let Some(mc) = self.max_count {
            trigger = trigger.child(
                text(format!("{}/{mc}", cur_selected.len()))
                    .font(theme.font_sm())
                    .color(if at_max { theme.warning.base } else { theme.color_text_tertiary }),
            );
        }

        if self.allow_clear && !self.disabled && !cur_selected.is_empty() {
            trigger = trigger.child(clear_button(cx, format!("{}/clear", self.key), "Clear selection", Some(emit_clear)));
        }

        let suffix_icon = if self.loading {
            AntIcon::new(&crate::icons::LOADING)
                .size(12.0)
                .color(theme.color_text_quaternary)
                .spin(true)
                .build(cx)
        } else {
            let suffix_glyph = if is_open && (self.search_edit.is_some() || has_builtin_search) {
                &crate::icons::SEARCH
            } else if is_open {
                &crate::icons::UP
            } else {
                &crate::icons::DOWN
            };
            AntIcon::new(suffix_glyph)
                .size(12.0)
                .color(if self.disabled { theme.color_text_disabled } else { theme.color_text_quaternary })
                .build(cx)
        };
        trigger = trigger.child(el().w(14.0).h(14.0).center().child(suffix_icon));

        let mut fc = FieldChrome::new(trigger_key.clone())
            .variant(self.variant)
            .size(size)
            .status(self.status)
            .disabled(self.disabled)
            .focused(is_open)
            .track_focus_within(false)
            .corners(self.corners_override.unwrap_or([radius; 4]));
        if let Some(sides) = self.border_sides_override {
            fc = fc.border_sides(sides);
        }
        trigger = fc.apply(trigger, cx);
        if !self.disabled {
            trigger = trigger.cursor(Cursor::Pointer).on_key_handler(make_key_handler(is_open, has_builtin_search));
            if let Some(t) = toggle_handler {
                trigger = trigger.on_press(t);
            }
            if is_open {
                trigger = trigger.on_escape_handler(close_handler.clone());
            }
        } else {
            trigger = trigger.disabled(true).cursor(Cursor::NotAllowed);
        }

        if is_open {
            cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let mut popup = popup_frame(cx, format!("{}/popup", self.key), trigger_key, Some(close_handler.clone()))
                .on_key_handler(make_key_handler(true, has_builtin_search));

            if let (Some(edit), Some(acts)) = (self.search_edit, self.on_search_edit) {
                let mut si = rune::text_input(edit, theme.font_sm())
                    .key(format!("{}/search", self.key)).label("Search options").single_line()
                    .grow(1.0).min_w(0.0).h_full().align_y(rune::Align::Center)
                    .color(theme.color_text).caret(theme.primary.base, theme.primary.base.alpha(0.22))
                    .placeholder(search_placeholder.clone(), theme.color_text_placeholder);
                si = acts.apply(si, false).on_escape_handler(close_handler.clone()).on_key_handler(make_key_handler(true, false));
                let search_box = row()
                    .w_full().h(28.0).px(8.0).gap(6.0).center_y()
                    .fill(theme.color_bg_container).border(1.0, theme.color_border_secondary).border_layout()
                    .hover_border(theme.primary.hover).focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.20))
                    .radius(theme.border_radius_sm)
                    .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_quaternary).build(cx))
                    .child(si);
                popup = popup.child(el().w_full().padding(4.0).child(search_box));
            } else if has_builtin_search {
                let search_key = format!("{}/search", self.key);
                let focus_sk = search_key.clone();
                let mut search_box = row()
                    .key(search_key)
                    .role("textbox")
                    .label("Search options")
                    .w_full().h(28.0).px(8.0).gap(6.0).center_y()
                    .fill(theme.color_bg_container).border(1.0, theme.color_border_secondary).border_layout()
                    .hover_border(theme.primary.hover).focus_border(theme.primary.base)
                    .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.20))
                    .radius(theme.border_radius_sm)
                    .cursor(Cursor::Text)
                    .focusable(true)
                    .focus_on_press()
                    .on_press(rune::TxHandler::any(move |tx: &mut Tx| tx.focus(&focus_sk, false)))
                    .on_key_handler(make_key_handler(true, true))
                    .on_escape_handler(close_handler.clone())
                    .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_quaternary).build(cx))
                    .child(
                        text(if ui_snap.query.is_empty() {
                            if self.mode == SelectMode::Tags { tags_search_placeholder } else { search_placeholder }
                        } else {
                            ui_snap.query.clone()
                        })
                        .grow(1.0).truncate().font(theme.font_sm())
                        .color(if ui_snap.query.is_empty() { theme.color_text_placeholder } else { theme.color_text }),
                    );
                if !ui_snap.query.is_empty() {
                    let k_q = self.key.clone();
                    let store_q = store.clone();
                    let scope_q = scope.to_owned();
                    search_box = search_box.child(clear_button(
                        cx,
                        format!("{}/search-clear", self.key),
                        "Clear search",
                        Some(rune::TxHandler::from_erased(move |_, tx| {
                            store_q.update(&scope_q, &k_q, SelectUiState::default, |st| {
                                st.query.clear();
                            });
                            tx.instant();
                        })),
                    ));
                }
                popup = popup.child(el().w_full().padding(4.0).child(search_box));
            }

            let opt_h = theme.control_height;
            let mut list = col().w_full().max_h(256.0).scroll(ScrollSpec { stick_bottom: false }).gap(2.0);
            if filtered.is_empty() {
                list = list.child(
                    col().w_full().py(16.0).center().gap(4.0)
                        .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
                        .child(text(empty_text).font(theme.font_sm()).color(theme.color_text_disabled)),
                );
            } else {
                let mut last_group: Option<String> = None;
                for (i, opt) in filtered.into_iter().enumerate() {
                    if let Some(grp) = &opt.group && last_group.as_deref() != Some(grp.as_str()) {
                        last_group = Some(grp.clone());
                        list = list.child(
                            el().w_full().px(12.0).pt(6.0).pb(2.0).child(
                                text(grp.clone()).font(theme.font_sm()).color(theme.color_text_tertiary),
                            ),
                        );
                    }
                    let sel = cur_selected.iter().any(|s| s == &opt.value);
                    let row_dis = opt.disabled || (at_max && !sel);
                    let kb_active = active_idx == Some(i);
                    let row_bg = if row_dis && sel {
                        theme.color_bg_container_disabled
                    } else if sel && kb_active {
                        theme.primary.bg_hover
                    } else if sel {
                        theme.primary.bg
                    } else if kb_active {
                        theme.color_fill_tertiary
                    } else {
                        Color::TRANSPARENT
                    };
                    let indent = if opt.group.is_some() { 20.0 } else { 12.0 };
                    let mut opt_row = row()
                        .key(format!("{}/opt-{i}", self.key)).role("option").label(opt.label.clone()).a11y_selected(sel)
                        .w_full().h(opt_h).pl(indent).pr(12.0).gap(8.0).center_y().justify_between()
                        .radius(theme.border_radius_sm).fill(row_bg).focusable(!row_dis).keyboard_focus_only()
                        .child(
                            text(opt.label).grow(1.0).truncate()
                                .font(if sel { theme.font_strong() } else { theme.font_base() })
                                .color(if row_dis { theme.color_text_disabled } else if sel { theme.primary.base } else { theme.color_text }),
                        );
                    if sel {
                        let ck_c = if row_dis { theme.color_text_disabled } else { theme.primary.base };
                        opt_row = opt_row.child(AntIcon::new(&crate::icons::CHECK).size(12.0).color(ck_c).build(cx));
                    }
                    if !row_dis {
                        let ch = emit_choose.clone();
                        let cl = close_handler.clone();
                        let val = opt.value;
                        opt_row = opt_row
                            .hover_fill(if sel { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                            .cursor(Cursor::Pointer)
                            .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                                ch(s.reborrow(), &val, tx);
                                if !is_multi { cl.call(s, tx); }
                            }));
                    } else {
                        opt_row = opt_row.disabled(true).cursor(Cursor::NotAllowed);
                    }
                    list = list.child(opt_row);
                }
            }
            cx.push_popup(popup.child(list));
        }

        trigger
    }
}
