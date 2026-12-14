//! Ant Design `AutoComplete` (`Data Entry`): input field with dynamic filtered suggestion
//! dropdown, optional category groups, keyboard Up/Down/Enter/Escape navigation,
//! uncontrolled open & text fallback, clear button, prefix/suffix, and focus return.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Color, Cursor, El, InputPressHandler, Key, KeyEvent, KeyHandler, ScrollSpec, TextEdit, Tx, col,
    row, text,
};
use rune_headless::{EditActs, StrHandler};

use crate::data_entry::input::{apply_uncontrolled_text_key, field_affix_color};
use crate::data_entry::select::{
    apply_field_frame, clear_button, popup_frame, record_trigger_width, select_palette, size_radius,
};
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Debug, Default)]
struct AutoUiState {
    open: bool,
    active_idx: Option<usize>,
    edit: Option<TextEdit>,
}

thread_local! {
    static AUTO_UI: RefCell<HashMap<String, AutoUiState>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `AutoComplete` state caches (useful for isolated tests).
pub fn clear_autocomplete_cache() {
    AUTO_UI.with(|m| m.borrow_mut().clear());
}

enum FilteredEntry {
    GroupHeader(String),
    Option { idx: usize, value: String },
}

/// `AutoComplete`: input field with dynamic filtered suggestion dropdown.
pub struct AutoComplete<'a> {
    key: String,
    edit: &'a TextEdit,
    options: Vec<String>,
    groups: Vec<(String, Vec<String>)>,
    open: Option<bool>,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    case_sensitive: bool,
    not_found_content: Option<String>,
    prefix: Option<El>,
    suffix: Option<El>,
    has_edit_lens: bool,
    acts: EditActs,
    on_select: Option<StrHandler>,
    on_close: Option<rune::TxHandler>,
    on_clear: Option<rune::TxHandler>,
}

impl<'a> AutoComplete<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, options: Vec<String>) -> Self {
        Self {
            key: key.into(),
            edit,
            options,
            groups: Vec::new(),
            open: None,
            placeholder: "Type to search...".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
            case_sensitive: false,
            not_found_content: None,
            prefix: None,
            suffix: None,
            has_edit_lens: false,
            acts: EditActs::new(),
            on_select: None,
            on_close: None,
            on_clear: None,
        }
    }

    /// Configures grouped suggestion categories `(group_title, items)` (official certain-category mode).
    pub fn groups(mut self, groups: Vec<(String, Vec<String>)>) -> Self {
        self.groups = groups;
        self
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn case_sensitive(mut self, sensitive: bool) -> Self { self.case_sensitive = sensitive; self }
    pub fn not_found_content(mut self, msg: impl Into<String>) -> Self { self.not_found_content = Some(msg.into()); self }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(el); self }
    pub fn prefix_icon(mut self, icon: &'static rune::Icon) -> Self { self.prefix = Some(rune::icon(icon, 14.0)); self }
    pub fn suffix(mut self, el: El) -> Self { self.suffix = Some(el); self }
    pub fn suffix_icon(mut self, icon: &'static rune::Icon) -> Self { self.suffix = Some(rune::icon(icon, 14.0)); self }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.has_edit_lens = true;
        self.acts.edit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.change(f);
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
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
        let controlled_open = self.open.is_some();
        let snap = AUTO_UI.with(|m| m.borrow().get(&self.key).cloned().unwrap_or_default());
        let effective_edit = if self.has_edit_lens {
            self.edit.clone()
        } else {
            snap.edit.clone().unwrap_or_else(|| self.edit.clone())
        };
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;

        let raw_needle = effective_edit.text.trim();
        let lower_needle = raw_needle.to_ascii_lowercase();
        let matches_str = |cand: &str| -> bool {
            if raw_needle.is_empty() {
                true
            } else if self.case_sensitive {
                cand.contains(raw_needle)
            } else {
                cand.to_ascii_lowercase().contains(&lower_needle)
            }
        };

        let mut entries: Vec<FilteredEntry> = Vec::new();
        let mut flat_matches: Vec<String> = Vec::new();
        if !self.groups.is_empty() {
            for (title, items) in self.groups {
                let matched: Vec<String> = items.into_iter().filter(|o| matches_str(o)).collect();
                if !matched.is_empty() {
                    entries.push(FilteredEntry::GroupHeader(title));
                    for v in matched {
                        let idx = flat_matches.len();
                        flat_matches.push(v.clone());
                        entries.push(FilteredEntry::Option { idx, value: v });
                    }
                }
            }
        } else {
            for o in self.options.into_iter().filter(|o| matches_str(o)) {
                let idx = flat_matches.len();
                flat_matches.push(o.clone());
                entries.push(FilteredEntry::Option { idx, value: o });
            }
        }

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            AUTO_UI.with(|m| {
                let mut map = m.borrow_mut();
                let st = map.entry(k_cl.clone()).or_default();
                st.open = false;
                st.active_idx = None;
            });
            if let Some(cl) = &user_close {
                cl.call(s, tx);
            }
        });

        let k_sel = self.key.clone();
        let has_lens = self.has_edit_lens;
        let user_select = self.on_select.clone();
        let emit_select: StrHandler = Rc::new(move |s, val, tx| {
            if !has_lens {
                AUTO_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_sel.clone()).or_default();
                    st.edit = Some(TextEdit::new(val));
                    st.open = false;
                    st.active_idx = None;
                });
            }
            if let Some(h) = &user_select {
                h(s, val, tx);
            }
        });

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = size_radius(theme, size, self.variant);
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };
        let pal = select_palette(theme, self.variant, self.status, self.disabled, is_open);
        let affix_c = field_affix_color(theme, self.status, self.disabled);
        let box_key = format!("{}/box", self.key);

        if !controlled_open && !self.disabled && self.has_edit_lens {
            let k_chg = self.key.clone();
            self.acts.change_handler(rune::TxHandler::from_erased(move |_, _| {
                AUTO_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_chg.clone()).or_default();
                    st.open = true;
                    st.active_idx = None;
                });
            }));
        }

        // Keyboard Up / Down / Enter navigation on open suggestion list
        if !self.disabled {
            let nav_items = flat_matches.clone();
            let nav_key = self.key.clone();
            let nav_sel = emit_select.clone();
            let nav_close = close_handler.clone();
            let nav_open = is_open;
            let nav_uncontrolled = !self.has_edit_lens;
            let init_edit = effective_edit.clone();
            let open_on_type = !controlled_open;
            let key_h = KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                if nav_open && !nav_items.is_empty() {
                    match &ev.key {
                        Key::Down => {
                            let len = nav_items.len();
                            AUTO_UI.with(|m| {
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
                            AUTO_UI.with(|m| {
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
                            let picked = AUTO_UI.with(|m| {
                                m.borrow()
                                    .get(&nav_key)
                                    .and_then(|st| st.active_idx)
                                    .and_then(|i| nav_items.get(i).cloned())
                            });
                            if let Some(val) = picked {
                                nav_sel(s.reborrow(), &val, tx);
                                nav_close.call(s, tx);
                                return true;
                            }
                        }
                        _ => {}
                    }
                }
                if nav_uncontrolled {
                    let mut changed = false;
                    AUTO_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = map.entry(nav_key.clone()).or_default();
                        let cur = st.edit.get_or_insert_with(|| init_edit.clone());
                        if apply_uncontrolled_text_key(cur, ev, false, None) {
                            changed = true;
                            if open_on_type {
                                st.open = true;
                                st.active_idx = None;
                            }
                        }
                    });
                    return changed;
                }
                false
            });
            self.acts.key_handler(key_h);
        }

        let a11y_lbl = if !self.placeholder.is_empty() {
            self.placeholder.clone()
        } else {
            "Auto complete".into()
        };
        let mut field = rune::text_input(&effective_edit, font)
            .key(self.key.clone())
            .label(a11y_lbl)
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .align_y(rune::Align::Center)
            .color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
            .caret(pal.active_border, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder, theme.color_text_placeholder)
            .read_only(self.disabled);
        if !self.has_edit_lens && !self.disabled {
            field = field.focusable(true);
        }
        if (!controlled_open || !self.has_edit_lens) && !self.disabled {
            let k_click = self.key.clone();
            let fkey = self.key.clone();
            let unc = !self.has_edit_lens;
            field = field.on_input_press_handler(InputPressHandler::any(move |_, tx| {
                if !controlled_open {
                    AUTO_UI.with(|m| {
                        m.borrow_mut().entry(k_click.clone()).or_default().open = true;
                    });
                }
                if unc {
                    tx.focus(&fkey, false);
                    true
                } else {
                    false
                }
            }));
        }
        field = self.acts.apply(field, self.disabled);
        if is_open {
            field = field.on_escape_handler(close_handler.clone());
        }

        let key_for_layout = box_key.clone();
        let mut box_row = row()
            .key(box_key.clone())
            .w_full()
            .h(h)
            .px(pad_x)
            .gap(6.0)
            .center_y()
            .radius(radius)
            .on_layout_any(move |rect, tx| {
                let changed = record_trigger_width(key_for_layout.clone(), rect[2]);
                if !(is_open && changed) {
                    tx.live_only();
                }
            });
        if let Some(pre) = self.prefix {
            box_row = box_row.child(pre.color(affix_c));
        }
        box_row = box_row.child(field);

        if self.allow_clear && !self.disabled && !effective_edit.text.is_empty() {
            let clear_h = if let Some(h_clr) = self.on_clear.take() {
                let k_clr = self.key.clone();
                let unc = !self.has_edit_lens;
                Some(rune::TxHandler::from_erased(move |s, tx| {
                    if unc {
                        AUTO_UI.with(|m| {
                            m.borrow_mut().entry(k_clr.clone()).or_default().edit = Some(TextEdit::default());
                        });
                    }
                    h_clr.call(s, tx);
                }))
            } else if !self.has_edit_lens {
                let k_clr = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    AUTO_UI.with(|m| {
                        m.borrow_mut().entry(k_clr.clone()).or_default().edit = Some(TextEdit::default());
                    });
                }))
            } else {
                None
            };
            box_row = box_row.child(clear_button(format!("{}/clear", self.key), "Clear input", clear_h, theme));
        }
        if let Some(suf) = self.suffix {
            box_row = box_row.child(suf.color(affix_c));
        }

        box_row = apply_field_frame(box_row, theme, self.variant, &pal, self.disabled, is_open);
        if !self.disabled && self.variant == Variant::Outlined {
            box_row = box_row.focus_within_ring(2.0, 0.0, pal.active_border.alpha(0.22));
        } else if self.disabled {
            box_row = box_row.cursor(Cursor::NotAllowed);
        }

        let show_popup = is_open && (!flat_matches.is_empty() || self.not_found_content.is_some());
        if show_popup {
            layer.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", self.key),
                close_handler.clone(),
            ));
            let popup = popup_frame(format!("{}/popup", self.key), box_key, Some(close_handler.clone()), theme)
                .hit()
                .on_press(rune::TxHandler::any(|tx: &mut Tx| tx.live_only()))
                .focus_return(self.key.clone());
            let mut list = col().w_full().max_h(256.0).scroll(ScrollSpec { stick_bottom: false }).gap(2.0);
            let opt_h = theme.control_height;
            if flat_matches.is_empty() {
                if let Some(nf) = self.not_found_content {
                    list = list.child(
                        row().w_full().h(opt_h).px(12.0).center_y().child(
                            text(nf).font(theme.font_base()).color(theme.color_text_tertiary),
                        ),
                    );
                }
            } else {
                for entry in entries {
                    match entry {
                        FilteredEntry::GroupHeader(title) => {
                            list = list.child(
                                row().w_full().h(26.0).px(10.0).center_y().child(
                                    text(title).font(theme.font_sm()).color(theme.color_text_tertiary),
                                ),
                            );
                        }
                        FilteredEntry::Option { idx, value } => {
                            let exact = !raw_needle.is_empty()
                                && if self.case_sensitive {
                                    value == raw_needle
                                } else {
                                    value.to_ascii_lowercase() == lower_needle
                                };
                            let highlighted = snap.active_idx == Some(idx);
                            let v = value.clone();
                            let sel_h = emit_select.clone();
                            let cl_h = close_handler.clone();
                            let bg = if exact {
                                theme.primary.bg
                            } else if highlighted {
                                theme.color_fill_tertiary
                            } else {
                                Color::TRANSPARENT
                            };
                            list = list.child(
                                row()
                                    .key(format!("{}/opt-{idx}", self.key))
                                    .role("option")
                                    .label(value.clone())
                                    .a11y_selected(exact)
                                    .w_full()
                                    .h(opt_h)
                                    .px(12.0)
                                    .center_y()
                                    .radius(theme.border_radius_sm)
                                    .fill(bg)
                                    .hover_fill(if exact { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                                    .cursor(Cursor::Pointer)
                                    .focusable(true)
                                    .keyboard_focus_only()
                                    .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                                        sel_h(s.reborrow(), &v, tx);
                                        cl_h.call(s, tx);
                                    }))
                                    .child(
                                        text(value)
                                            .grow(1.0)
                                            .truncate()
                                            .font(if exact { theme.font_strong() } else { theme.font_base() })
                                            .color(if exact { theme.primary.base } else { theme.color_text }),
                                    ),
                            );
                        }
                    }
                }
            }
            layer.push_popup(popup.child(list));
        }

        box_row
    }
}
