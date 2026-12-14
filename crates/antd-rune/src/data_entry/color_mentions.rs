//! Ant Design `Mentions` control (`Data Entry`) with custom trigger prefixes (`@`, `#`, ...),
//! top/bottom placement, `allow_clear`, `read_only`, `auto_size`, Escape/scrim dismiss,
//! keyboard Up/Down/Enter option selection, and uncontrolled fallback.
//! Also re-exports `ColorPicker` / `ColorFormat` for compatibility.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Align, Color, Cursor, El, InputPressHandler, Key, KeyEvent, KeyHandler, ScrollSpec, Side,
    TextEdit, Transition, Tx, auto_grow, col, el, row, text,
};
use rune_headless::EditActs;

pub use super::color_picker::{ColorFormat, ColorPicker};
use crate::data_entry::input::{
    apply_field_chrome, apply_uncontrolled_text_key, field_colors, field_pad_x, field_radius,
    field_text_color,
};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Debug, Default)]
struct MentionsUiState {
    dismissed_sig: Option<(usize, usize)>,
    active_idx: Option<usize>,
    edit: Option<TextEdit>,
}

thread_local! {
    static MENTIONS_UI: RefCell<HashMap<String, MentionsUiState>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Mentions` state caches (useful for isolated tests).
pub fn clear_mentions_cache() {
    MENTIONS_UI.with(|m| m.borrow_mut().clear());
}

fn find_active_mention<'a>(text_str: &'a str, prefixes: &'a [String]) -> Option<(usize, &'a str, &'a str)> {
    let mut best: Option<(usize, &'a str, &'a str)> = None;
    for pref in prefixes {
        if pref.is_empty() {
            continue;
        }
        if let Some(idx) = text_str.rfind(pref.as_str()) {
            let after = &text_str[idx + pref.len()..];
            if !after.chars().any(char::is_whitespace) {
                if best.is_none_or(|(b_idx, _, _)| idx > b_idx) {
                    best = Some((idx, pref.as_str(), after));
                }
            }
        }
    }
    best
}

/// `Mentions` input box that shows trigger-prefix (`@`, `#`, ...) suggestion options when active.
pub struct Mentions<'a> {
    key: String,
    edit: &'a TextEdit,
    suggestions: Vec<String>,
    prefixes: Vec<String>,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Side,
    disabled: bool,
    read_only: bool,
    allow_clear: bool,
    auto_size: Option<(usize, usize)>,
    has_edit_lens: bool,
    acts: EditActs,
    on_pick: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_close: Option<rune::TxHandler>,
    on_clear: Option<rune::TxHandler>,
}

impl<'a> Mentions<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, suggestions: Vec<String>) -> Self {
        Self {
            key: key.into(),
            edit,
            suggestions,
            prefixes: vec!["@".into()],
            placeholder: "Type @ to mention someone".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            placement: Side::Bottom,
            disabled: false,
            read_only: false,
            allow_clear: false,
            auto_size: None,
            has_edit_lens: false,
            acts: EditActs::new(),
            on_pick: None,
            on_close: None,
            on_clear: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn prefix(mut self, pref: impl Into<String>) -> Self { self.prefixes = vec![pref.into()]; self }
    pub fn prefixes(mut self, prefs: Vec<String>) -> Self {
        if !prefs.is_empty() { self.prefixes = prefs; }
        self
    }
    pub fn placement(mut self, side: Side) -> Self { self.placement = side; self }
    pub fn placement_top(mut self, top: bool) -> Self {
        self.placement = if top { Side::Top } else { Side::Bottom };
        self
    }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn read_only(mut self, ro: bool) -> Self { self.read_only = ro; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn auto_size(mut self, min_rows: usize, max_rows: usize) -> Self {
        let lo = min_rows.max(1);
        self.auto_size = Some((lo, max_rows.max(lo)));
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.has_edit_lens = true;
        self.acts.edit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.change(f);
        self
    }

    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_pick = Some(Rc::new(move |s: rune::StateAccess<'_>, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);

        let snap = MENTIONS_UI.with(|m| m.borrow().get(&self.key).cloned().unwrap_or_default());
        let effective_edit = if self.has_edit_lens {
            self.edit.clone()
        } else {
            snap.edit.clone().unwrap_or_else(|| self.edit.clone())
        };

        let active_match = if !self.disabled && !self.read_only {
            find_active_mention(&effective_edit.text, &self.prefixes).and_then(|(idx, pref, after)| {
                let sig = (idx, effective_edit.text.len());
                if snap.dismissed_sig == Some(sig) {
                    return None;
                }
                let q = after.to_ascii_lowercase();
                let items: Vec<String> = self
                    .suggestions
                    .iter()
                    .filter(|u| q.is_empty() || u.to_ascii_lowercase().contains(&q))
                    .cloned()
                    .collect();
                if items.is_empty() { None } else { Some((idx, pref.to_owned(), sig, items)) }
            })
        } else {
            None
        };

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let cur_sig = active_match.as_ref().map(|(_, _, sig, _)| *sig);
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            MENTIONS_UI.with(|m| {
                let mut map = m.borrow_mut();
                let st = map.entry(k_cl.clone()).or_default();
                st.dismissed_sig = cur_sig;
                st.active_idx = None;
            });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let k_pk = self.key.clone();
        let has_lens = self.has_edit_lens;
        let user_pick = self.on_pick.clone();
        let base_text = effective_edit.text.clone();
        let active_idx_pref = active_match.as_ref().map(|(idx, pref, _, _)| (*idx, pref.clone()));
        let emit_pick: Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)> = Rc::new(move |s, val, tx| {
            if !has_lens {
                if let Some((p_idx, pref)) = &active_idx_pref {
                    let prefix_part = &base_text[..*p_idx];
                    let next = format!("{prefix_part}{pref}{val} ");
                    MENTIONS_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = map.entry(k_pk.clone()).or_default();
                        st.edit = Some(TextEdit::new(next));
                        st.active_idx = None;
                        st.dismissed_sig = None;
                    });
                }
            }
            if let Some(h) = &user_pick { h(s, val, tx); }
        });

        if !self.disabled && !self.read_only {
            let nav_items = active_match.as_ref().map(|(_, _, _, it)| it.clone()).unwrap_or_default();
            let nav_key = self.key.clone();
            let nav_pick = emit_pick.clone();
            let nav_unc = !self.has_edit_lens;
            let init_edit = effective_edit.clone();
            let multi = self.auto_size.is_some();
            let key_h = KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                if !nav_items.is_empty() {
                    match &ev.key {
                        Key::Down => {
                            let len = nav_items.len();
                            MENTIONS_UI.with(|m| {
                                let mut map = m.borrow_mut();
                                let st = map.entry(nav_key.clone()).or_default();
                                st.active_idx = Some(match st.active_idx {
                                    Some(i) => (i + 1) % len,
                                    None => 0,
                                });
                            });
                            return true;
                        }
                        Key::Up => {
                            let len = nav_items.len();
                            MENTIONS_UI.with(|m| {
                                let mut map = m.borrow_mut();
                                let st = map.entry(nav_key.clone()).or_default();
                                st.active_idx = Some(match st.active_idx {
                                    Some(0) | None => len - 1,
                                    Some(i) => i - 1,
                                });
                            });
                            return true;
                        }
                        Key::Enter => {
                            let picked = MENTIONS_UI.with(|m| {
                                m.borrow().get(&nav_key).and_then(|st| st.active_idx).and_then(|i| nav_items.get(i).cloned())
                            });
                            if let Some(u) = picked {
                                nav_pick(s, &u, tx);
                                return true;
                            }
                        }
                        _ => {}
                    }
                }
                if nav_unc {
                    let mut changed = false;
                    MENTIONS_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = map.entry(nav_key.clone()).or_default();
                        let cur = st.edit.get_or_insert_with(|| init_edit.clone());
                        if apply_uncontrolled_text_key(cur, ev, multi, None) {
                            changed = true;
                            st.dismissed_sig = None;
                            st.active_idx = None;
                        }
                    });
                    return changed;
                }
                false
            });
            self.acts.key_handler(key_h);
        }

        let mut field = rune::text_input(&effective_edit, font)
            .key(self.key.clone())
            .label("Mentions")
            .color(fg)
            .caret(accent, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder, theme.color_text_placeholder)
            .read_only(self.disabled || self.read_only);
        if self.auto_size.is_some() {
            field = field.return_inserts_newline(true).w_full();
        } else {
            field = field.single_line().grow(1.0).min_w(0.0).h_full().align_y(Align::Center);
        }
        if !self.has_edit_lens && !self.disabled && !self.read_only {
            let fkey = self.key.clone();
            field = field.focusable(true).on_input_press_handler(InputPressHandler::any(move |_, tx| {
                tx.focus(&fkey, false);
                true
            }));
        }
        if self.status == Some(ValidateStatus::Error) {
            field = field.invalid(true);
        }
        field = self.acts.apply(field, self.disabled || self.read_only);
        if active_match.is_some() {
            field = field.on_escape_handler(close_handler.clone());
        }

        let box_key = format!("{}/box", self.key);
        let clear_el = (self.allow_clear && !self.disabled && !self.read_only && !effective_edit.text.is_empty()).then(|| {
            let mut btn = el()
                .key(format!("{}/clear", self.key)).role("button").label("Clear mentions")
                .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                .child(AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(theme));
            let user_clr = self.on_clear.take();
            let k_clr = self.key.clone();
            let unc = !self.has_edit_lens;
            if user_clr.is_some() || unc {
                btn = btn.on_press(rune::TxHandler::from_erased(move |s, tx| {
                    if unc {
                        MENTIONS_UI.with(|m| { m.borrow_mut().entry(k_clr.clone()).or_default().edit = Some(TextEdit::default()); });
                    }
                    if let Some(cb) = &user_clr { cb.call(s, tx); }
                }));
            }
            btn
        });

        let box_el = if let Some((min_r, max_r)) = self.auto_size {
            let pad_y = if size == ComponentSize::Large { 7.0 } else if size == ComponentSize::Small { 2.0 } else { 4.0 };
            let mut r = row()
                .key(box_key.clone()).w_full().px(field_pad_x(size)).py(pad_y).gap(theme.padding_xxs)
                .items_start().fill(bg).radius(radius)
                .child(auto_grow(field, min_r, max_r).grow(1.0).min_w(0.0));
            if let Some(clr) = clear_el { r = r.child(clr); }
            r
        } else {
            let mut r = row()
                .key(box_key.clone()).w_full().h(h).px(field_pad_x(size)).gap(theme.padding_xxs)
                .center_y().fill(bg).radius(radius).child(field);
            if let Some(clr) = clear_el { r = r.child(clr); }
            r
        };
        let box_row = apply_field_chrome(
            box_el, theme, self.variant, self.status, self.disabled, border, accent, hover_bg, None,
        );

        if let Some((_, pref, _, matches)) = active_match {
            layer.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", self.key),
                close_handler.clone(),
            ));
            let mut list = col().w_full().max_h(250.0).gap(2.0).scroll(ScrollSpec { stick_bottom: false });
            for (i, user) in matches.into_iter().enumerate() {
                let highlighted = snap.active_idx == Some(i);
                let u = user.clone();
                let ph = emit_pick.clone();
                list = list.child(
                    row()
                        .key(format!("{}/m-{i}", self.key))
                        .role("option")
                        .label(format!("{pref}{user}"))
                        .w_full()
                        .h(32.0)
                        .px(12.0)
                        .center_y()
                        .radius(theme.border_radius_sm)
                        .fill(if highlighted { theme.color_fill_tertiary } else { Color::TRANSPARENT })
                        .hover_fill(theme.color_fill_tertiary)
                        .cursor(Cursor::Pointer)
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| ph(s, &u, tx)))
                        .child(text(format!("{pref}{user}")).font(theme.font_base()).color(theme.color_text)),
                );
            }
            let mut popup = col()
                .key(format!("{}/popup", self.key))
                .role("listbox")
                .hit()
                .on_press(rune::TxHandler::any(|tx: &mut Tx| tx.live_only()))
                .min_w(180.0)
                .padding(theme.padding_xxs)
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .transition(Transition::scale(0.96).combined(Transition::opacity()))
                .anchored_fit(box_key, self.placement, Align::Start, 4.0)
                .focus_return(self.key.clone())
                .on_escape_handler(close_handler)
                .child(list);
            if theme.dark {
                popup = popup.border(1.0, theme.color_border_secondary);
            }
            popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);
            layer.push_popup(popup);
        }
        box_row
    }
}
