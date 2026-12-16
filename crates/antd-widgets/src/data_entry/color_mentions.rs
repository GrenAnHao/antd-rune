//! Ant Design `Mentions` control (`Data Entry`) with custom trigger prefixes (`@`, `#`, ...),
//! top/bottom placement, `allow_clear` (incl. custom `clear_icon`), `read_only`, `auto_size`,
//! async `loading` + `on_search`, `popup_render`, `Mentions::get_mentions`, Escape/scrim
//! dismiss, keyboard Up/Down/Enter option selection, `PartModifiers<MentionsPart>`, and
//! uncontrolled fallback. Also re-exports `ColorPicker` / `ColorFormat` for compatibility.

#[path = "mentions_parts.rs"]
mod mentions_parts;

use std::rc::Rc;

use rune::{
    Align, El, InputPressHandler, Key, KeyEvent, KeyHandler, Side, TextEdit, Tx, auto_grow, row,
};
use rune_headless::EditActs;

pub use super::color_picker::{ColorFormat, ColorPicker};
pub use mentions_parts::{MentionEntity, MentionOption, MentionsPart};

use mentions_parts::{
    MentionFilterFn, MentionPopupRender, MentionSearchHandler, MentionsUiState,
    extract_mentions_from_text, find_active_mention, render_mentions_popup, step_mention_enabled,
};

use crate::context::UiCtx;
use crate::data_entry::input::{
    FieldChromeOpts, apply_focus_field_chrome, apply_uncontrolled_text_key, field_colors,
    field_pad_x, field_radius, field_text_color,
};
use crate::data_entry::select::clear_button_with_icon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};

/// `Mentions` input box showing trigger-prefix (`@`, `#`, ...) suggestion popups, rich
/// [`MentionOption`] slots, async search/loading, `allow_clear`, `read_only`, and `auto_size`.
pub struct Mentions<'a> {
    key: String,
    edit: &'a TextEdit,
    options: Vec<MentionOption>,
    prefixes: Vec<String>,
    split: String,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Placement,
    disabled: bool,
    read_only: bool,
    allow_clear: bool,
    clear_icon: Option<IconSource>,
    loading: bool,
    filter_enabled: bool,
    filter_fn: Option<MentionFilterFn>,
    not_found_content: Option<Slot>,
    popup_render: Option<MentionPopupRender>,
    auto_size: Option<(usize, usize)>,
    parts: PartModifiers<MentionsPart>,
    has_edit_lens: bool,
    edit_lens: Option<rune::EditLens>,
    acts: EditActs,
    on_user_change: Option<rune::TxHandler>,
    on_search: Option<MentionSearchHandler>,
    on_pick: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_close: Option<rune::TxHandler>,
    on_clear: Option<rune::TxHandler>,
}

impl<'a> Mentions<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, suggestions: Vec<String>) -> Self {
        Self {
            key: key.into(),
            edit,
            options: suggestions.into_iter().map(MentionOption::new).collect(),
            prefixes: vec!["@".into()],
            split: " ".into(),
            placeholder: "Type @ to mention someone".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            placement: Placement::BottomLeft,
            disabled: false,
            read_only: false,
            allow_clear: false,
            clear_icon: None,
            loading: false,
            filter_enabled: true,
            filter_fn: None,
            not_found_content: None,
            popup_render: None,
            auto_size: None,
            parts: PartModifiers::new(),
            has_edit_lens: false,
            edit_lens: None,
            acts: EditActs::new(),
            on_user_change: None,
            on_search: None,
            on_pick: None,
            on_close: None,
            on_clear: None,
        }
    }

    /// Parses mention entities (`@{value}`) from `text`, matching official `Mentions.getMentions`.
    pub fn get_mentions(text: &str, prefixes: &[&str], split: &str) -> Vec<MentionEntity> {
        let prefs = if prefixes.is_empty() { &["@"] } else { prefixes };
        extract_mentions_from_text(text, prefs, split)
    }

    pub fn options(mut self, options: Vec<MentionOption>) -> Self {
        self.options = options;
        self
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn prefix(mut self, pref: impl Into<String>) -> Self { self.prefixes = vec![pref.into()]; self }
    pub fn prefixes(mut self, prefs: Vec<String>) -> Self {
        if !prefs.is_empty() {
            self.prefixes = prefs;
        }
        self
    }
    pub fn split(mut self, split: impl Into<String>) -> Self { self.split = split.into(); self }

    pub fn placement(mut self, side: Side) -> Self {
        self.placement = if side == Side::Top {
            Placement::TopLeft
        } else {
            Placement::BottomLeft
        };
        self
    }

    pub fn placement_top(mut self, top: bool) -> Self {
        self.placement = if top {
            Placement::TopLeft
        } else {
            Placement::BottomLeft
        };
        self
    }

    pub fn popup_placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn read_only(mut self, ro: bool) -> Self { self.read_only = ro; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self { self.clear_icon = Some(icon.into()); self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn filter_option(mut self, enabled: bool) -> Self { self.filter_enabled = enabled; self }
    pub fn filter_option_fn(
        mut self,
        f: impl Fn(&str, &MentionOption) -> bool + 'static,
    ) -> Self {
        self.filter_enabled = true;
        self.filter_fn = Some(Rc::new(f));
        self
    }
    pub fn not_found_content(mut self, content: impl Into<Slot>) -> Self {
        self.not_found_content = Some(content.into());
        self
    }
    pub fn popup_render(mut self, f: impl Fn(&UiCtx, El) -> El + 'static) -> Self {
        self.popup_render = Some(Rc::new(f));
        self
    }
    pub fn auto_size(mut self, min_rows: usize, max_rows: usize) -> Self {
        let lo = min_rows.max(1);
        self.auto_size = Some((lo, max_rows.max(lo)));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<MentionsPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
    pub fn map_part(
        mut self,
        part: MentionsPart,
        f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_root(f);
        self
    }

    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let f2 = Rc::clone(&f);
        self.has_edit_lens = true;
        self.edit_lens = Some(rune::EditLens::new(move |s| f(s)));
        self.acts.edit(move |s| f2(s));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_user_change = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_search<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_search = Some(Rc::new(move |s: rune::StateAccess<'_>, q, pref, tx| {
            f(s.downcast::<S>(), q, pref, tx);
        }));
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

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.status = self.status.or(cx.field_status());
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, _border, accent, _hover_bg) =
            field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);

        let box_key = format!("{}/box", self.key);
        let is_focused = !self.disabled
            && !self.read_only
            && crate::primitives::FieldChrome::is_focused(cx, &box_key);

        let snap = store
            .get::<MentionsUiState>(scope, &self.key)
            .unwrap_or_default();
        let effective_edit = if self.has_edit_lens {
            self.edit.clone()
        } else {
            snap.edit.clone().unwrap_or_else(|| self.edit.clone())
        };

        let active_match = if !self.disabled && !self.read_only && is_focused {
            find_active_mention(&effective_edit.text, &self.prefixes, &self.split).and_then(
                |(idx, pref, after)| {
                    let sig = (idx, effective_edit.text.len());
                    if snap.dismissed_sig == Some(sig) {
                        return None;
                    }
                    let q = after.to_ascii_lowercase();
                    let items: Vec<MentionOption> = self
                        .options
                        .iter()
                        .filter(|o| {
                            if !self.filter_enabled || q.is_empty() {
                                return true;
                            }
                            if let Some(f) = &self.filter_fn {
                                f(after, o)
                            } else {
                                o.value.to_ascii_lowercase().contains(&q)
                                    || o.search_text().to_ascii_lowercase().contains(&q)
                            }
                        })
                        .cloned()
                        .collect();
                    if items.is_empty() && !self.loading && self.not_found_content.is_none() {
                        None
                    } else {
                        Some((idx, pref.to_owned(), sig, items))
                    }
                },
            )
        } else {
            None
        };

        let k_cl = self.key.clone();
        let st_cl = store.clone();
        let sc_cl = scope.to_owned();
        let user_close = self.on_close.take();
        let cur_sig = active_match.as_ref().map(|(_, _, sig, _)| *sig);
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            let _ = st_cl.update::<MentionsUiState>(
                &sc_cl,
                &k_cl,
                MentionsUiState::default,
                |st| {
                    st.dismissed_sig = cur_sig;
                    st.active_idx = None;
                },
            );
            if let Some(cl) = &user_close {
                cl.call(s, tx);
            }
        });

        let k_pk = self.key.clone();
        let st_pk = store.clone();
        let sc_pk = scope.to_owned();
        let has_lens = self.has_edit_lens;
        let user_pick = self.on_pick.clone();
        let edit_lens_pick = self.edit_lens.clone();
        let base_text = effective_edit.text.clone();
        let split_tok = self.split.clone();
        let active_idx_pref = active_match
            .as_ref()
            .map(|(idx, pref, _, _)| (*idx, pref.clone()));
        let emit_pick: Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)> =
            Rc::new(move |mut s, val, tx| {
                if let Some((p_idx, pref)) = &active_idx_pref {
                    let prefix_part = &base_text[..*p_idx];
                    let next = format!("{prefix_part}{pref}{val}{split_tok}");
                    if !has_lens {
                        let _ = st_pk.update::<MentionsUiState>(
                            &sc_pk,
                            &k_pk,
                            MentionsUiState::default,
                            |st| {
                                st.edit = Some(TextEdit::new(next));
                                st.active_idx = None;
                                st.dismissed_sig = None;
                            },
                        );
                    } else if let Some(lens) = &edit_lens_pick
                        && let Some(ed) = lens.try_call(s.reborrow())
                        && user_pick.is_none()
                    {
                        *ed = TextEdit::new(next);
                    }
                }
                if let Some(h) = &user_pick {
                    h(s, val, tx);
                }
            });

        if self.on_user_change.is_some() || self.on_search.is_some() {
            let user_chg = self.on_user_change.take();
            let search_cb = self.on_search.clone();
            let chg_lens = self.edit_lens.clone();
            let prefs_chg = self.prefixes.clone();
            let split_chg = self.split.clone();
            self.acts.change_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                if let Some(sh) = &search_cb
                    && let Some(lens) = &chg_lens
                {
                    let active = lens
                        .try_call(s.reborrow())
                        .and_then(|ed| {
                            find_active_mention(&ed.text, &prefs_chg, &split_chg)
                                .map(|(_, p, q)| (p.to_owned(), q.to_owned()))
                        });
                    if let Some((pref, q)) = active {
                        sh(s.reborrow(), &q, &pref, tx);
                    }
                }
                if let Some(uc) = &user_chg {
                    uc.call(s, tx);
                }
            }));
        }

        if !self.disabled && !self.read_only {
            let nav_items = active_match
                .as_ref()
                .map(|(_, _, _, it)| it.clone())
                .unwrap_or_default();
            let nav_key = self.key.clone();
            let nav_st = store.clone();
            let nav_sc = scope.to_owned();
            let nav_pick = emit_pick.clone();
            let nav_unc = !self.has_edit_lens;
            let nav_search = self.on_search.clone();
            let nav_prefs = self.prefixes.clone();
            let nav_split = self.split.clone();
            let init_edit = effective_edit.clone();
            let multi = self.auto_size.is_some();
            let key_h = KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                if !nav_items.is_empty() {
                    match &ev.key {
                        Key::Down => {
                            let _ = nav_st.update::<MentionsUiState>(
                                &nav_sc,
                                &nav_key,
                                MentionsUiState::default,
                                |st| st.active_idx = step_mention_enabled(&nav_items, st.active_idx, 1),
                            );
                            return true;
                        }
                        Key::Up => {
                            let _ = nav_st.update::<MentionsUiState>(
                                &nav_sc,
                                &nav_key,
                                MentionsUiState::default,
                                |st| st.active_idx = step_mention_enabled(&nav_items, st.active_idx, -1),
                            );
                            return true;
                        }
                        Key::Enter => {
                            let picked = nav_st
                                .get::<MentionsUiState>(&nav_sc, &nav_key)
                                .and_then(|st| st.active_idx)
                                .or_else(|| nav_items.iter().position(|o| !o.disabled))
                                .and_then(|i| nav_items.get(i).cloned())
                                .filter(|o| !o.disabled);
                            if let Some(opt) = picked {
                                nav_pick(s, &opt.value, tx);
                                return true;
                            }
                        }
                        _ => {}
                    }
                }
                if nav_unc {
                    let mut changed = false;
                    let mut next_text = String::new();
                    let _ = nav_st.update::<MentionsUiState>(
                        &nav_sc,
                        &nav_key,
                        MentionsUiState::default,
                        |st| {
                            let cur = st.edit.get_or_insert_with(|| init_edit.clone());
                            if apply_uncontrolled_text_key(cur, ev, multi, None) {
                                changed = true;
                                st.dismissed_sig = None;
                                st.active_idx = None;
                                next_text = cur.text.clone();
                            }
                        },
                    );
                    if changed
                        && let Some(sh) = &nav_search
                        && let Some((_, pref, q)) =
                            find_active_mention(&next_text, &nav_prefs, &nav_split)
                    {
                        sh(s, q, pref, tx);
                    }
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
            field = field
                .single_line()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .align_y(Align::Center);
        }
        if !self.has_edit_lens && !self.disabled && !self.read_only {
            let fkey = self.key.clone();
            field = field
                .focusable(true)
                .on_input_press_handler(InputPressHandler::any(move |_, tx| {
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
        field = self.parts.apply_part(MentionsPart::TextArea, field, theme);

        let clear_el = (self.allow_clear
            && !self.disabled
            && !self.read_only
            && !effective_edit.text.is_empty())
        .then(|| {
            let user_clr = self.on_clear.take();
            let k_clr = self.key.clone();
            let st_clr = store.clone();
            let sc_clr = scope.to_owned();
            let lens_clr = self.edit_lens.clone();
            let unc = !self.has_edit_lens;
            let clear_h = rune::TxHandler::from_erased(move |mut s, tx| {
                if unc {
                    let _ = st_clr.update::<MentionsUiState>(
                        &sc_clr,
                        &k_clr,
                        MentionsUiState::default,
                        |st| {
                            st.edit = Some(TextEdit::default());
                            st.active_idx = None;
                            st.dismissed_sig = None;
                        },
                    );
                } else if user_clr.is_none()
                    && let Some(lens) = &lens_clr
                    && let Some(ed) = lens.try_call(s.reborrow())
                {
                    *ed = TextEdit::default();
                }
                if let Some(cb) = &user_clr {
                    cb.call(s, tx);
                }
            });
            let clr = clear_button_with_icon(
                cx,
                format!("{}/clear", self.key),
                "Clear mentions",
                self.clear_icon
                    .unwrap_or_else(|| IconSource::from(&crate::icons::CLOSE_CIRCLE_FILLED)),
                true,
                Some(clear_h),
            );
            self.parts.apply_part(MentionsPart::ClearButton, clr, theme)
        });

        let box_el = if let Some((min_r, max_r)) = self.auto_size {
            let pad_y = if size == ComponentSize::Large {
                7.0
            } else if size == ComponentSize::Small {
                2.0
            } else {
                4.0
            };
            let mut r = row()
                .key(box_key.clone())
                .w_full()
                .px(field_pad_x(size))
                .py(pad_y)
                .gap(theme.padding_xxs)
                .items_start()
                .fill(bg)
                .radius(radius)
                .child(auto_grow(field, min_r, max_r).grow(1.0).min_w(0.0));
            if let Some(clr) = clear_el {
                r = r.child(clr);
            }
            r
        } else {
            let mut r = row()
                .key(box_key.clone())
                .w_full()
                .h(h)
                .px(field_pad_x(size))
                .gap(theme.padding_xxs)
                .center_y()
                .fill(bg)
                .radius(radius)
                .child(field);
            if let Some(clr) = clear_el {
                r = r.child(clr);
            }
            r
        };

        let mut box_row = apply_focus_field_chrome(
            box_el,
            cx,
            box_key.clone(),
            self.variant,
            self.status,
            self.disabled,
            FieldChromeOpts::default(),
        );
        let k_lay = self.key.clone();
        let st_lay = store.clone();
        let sc_lay = scope.to_owned();
        box_row = box_row.on_layout_any(move |rect, tx| {
            let _ = st_lay.update::<MentionsUiState>(&sc_lay, &k_lay, MentionsUiState::default, |st| {
                st.box_rect = Some(rect);
            });
            tx.live_only();
        });
        let box_row = self.parts.apply_part(MentionsPart::Box, box_row, theme);

        if let Some((_, pref, _, matches)) = active_match {
            let popup = render_mentions_popup(
                cx,
                &self.key,
                box_key,
                self.key.clone(),
                self.placement,
                &pref,
                self.loading,
                matches,
                snap.active_idx,
                self.not_found_content,
                self.popup_render,
                &self.parts,
                emit_pick,
                close_handler,
            );
            cx.push_popup(popup);
        }
        self.parts.apply_root(box_row, theme)
    }
}
