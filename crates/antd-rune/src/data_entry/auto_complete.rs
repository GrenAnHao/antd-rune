//! Ant Design `AutoComplete` (`Data Entry`): input field with dynamic/static suggestion
//! dropdown, rich labels & category groups, keyboard Up/Down/Enter/Escape navigation & `backfill`,
//! uncontrolled & controlled editing, custom `TextArea`/`Input.Search` children, semantic `styles`,
//! and passive non-blocking outside-click dismissal.

use std::rc::Rc;

use rune::{
    BoolHandler, Cursor, EditLens, El, InputPressHandler, Key, KeyEvent, KeyHandler, ScrollSpec,
    TextEdit, Tx, TxHandler, col, row,
};
use rune_headless::StrHandler;

use crate::context::UiCtx;
use crate::data_entry::auto_complete_parts::{
    AutoCompleteInputKind, AutoUiState, GroupsGen, OptionsGen, apply_uncontrolled_edit_key,
    build_popup, build_search_button, first_enabled_idx, last_enabled_idx, resolve_entries,
    step_enabled_idx,
};
pub use crate::data_entry::auto_complete_parts::{
    AutoCompleteGroup, AutoCompleteOption, AutoCompletePart, AutoCompletePopupRender,
    AutoCompleteStyleInfo, AutoCompleteStyles, PopupMatchWidth,
};
use crate::data_entry::input::{
    AffixContent, field_affix_color, textarea_height_or, textarea_resize_grip,
};
use crate::data_entry::select::{
    apply_field_frame, clear_button_with_icon, select_palette, size_radius,
};
use crate::primitives::{IconSource, PartModifiers, PopupFrame};
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};

type StylesFn = Rc<dyn Fn(AutoCompleteStyleInfo) -> AutoCompleteStyles>;

/// `AutoComplete`: input field with dynamic filtered suggestion dropdown.
pub struct AutoComplete<'a> {
    key: String,
    edit: &'a TextEdit,
    options: Vec<AutoCompleteOption>,
    groups: Vec<AutoCompleteGroup>,
    options_fn: Option<OptionsGen>,
    groups_fn: Option<GroupsGen>,
    open: Option<bool>,
    default_open: bool,
    default_active_first_option: bool,
    backfill: bool,
    filter_option: Option<bool>,
    popup_match_select_width: PopupMatchWidth,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    clear_icon: Option<IconSource>,
    case_sensitive: bool,
    not_found_content: Option<String>,
    prefix: Option<AffixContent>,
    suffix: Option<AffixContent>,
    width: Option<f32>,
    input_kind: AutoCompleteInputKind,
    styles: Option<AutoCompleteStyles>,
    styles_fn: Option<StylesFn>,
    placement: Placement,
    popup_render: Option<AutoCompletePopupRender>,
    parts: PartModifiers<AutoCompletePart>,
    edit_lens: Option<EditLens>,
    on_change: Option<TxHandler>,
    on_search: Option<StrHandler>,
    on_select: Option<StrHandler>,
    on_open_change: Option<BoolHandler>,
    on_close: Option<TxHandler>,
    on_clear: Option<TxHandler>,
    on_focus: Option<TxHandler>,
    on_blur: Option<TxHandler>,
    on_input_key: Option<KeyHandler>,
}

impl<'a> AutoComplete<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, options: Vec<String>) -> Self {
        Self {
            key: key.into(),
            edit,
            options: options.into_iter().map(AutoCompleteOption::new).collect(),
            groups: Vec::new(),
            options_fn: None,
            groups_fn: None,
            open: None,
            default_open: false,
            default_active_first_option: false,
            backfill: false,
            filter_option: None,
            popup_match_select_width: PopupMatchWidth::MatchTrigger,
            placeholder: String::new(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
            clear_icon: None,
            case_sensitive: false,
            not_found_content: None,
            prefix: None,
            suffix: None,
            width: None,
            input_kind: AutoCompleteInputKind::SingleLine,
            styles: None,
            styles_fn: None,
            placement: Placement::BottomLeft,
            popup_render: None,
            parts: PartModifiers::new(),
            edit_lens: None,
            on_change: None,
            on_search: None,
            on_select: None,
            on_open_change: None,
            on_close: None,
            on_clear: None,
            on_focus: None,
            on_blur: None,
            on_input_key: None,
        }
    }

    pub fn options_rich(mut self, options: Vec<AutoCompleteOption>) -> Self {
        self.options = options;
        self
    }

    /// Configures grouped suggestion categories `(group_title, items)`.
    pub fn groups(mut self, groups: Vec<(String, Vec<String>)>) -> Self {
        self.groups = groups
            .into_iter()
            .map(|(title, items)| {
                AutoCompleteGroup::new(title, items.into_iter().map(AutoCompleteOption::new).collect())
            })
            .collect();
        self
    }

    pub fn groups_rich(mut self, groups: Vec<AutoCompleteGroup>) -> Self {
        self.groups = groups;
        self
    }

    pub fn options_fn(mut self, f: impl Fn(&str) -> Vec<AutoCompleteOption> + 'static) -> Self {
        self.options_fn = Some(Rc::new(f));
        self
    }

    pub fn groups_fn(mut self, f: impl Fn(&str) -> Vec<AutoCompleteGroup> + 'static) -> Self {
        self.groups_fn = Some(Rc::new(f));
        self
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn default_open(mut self, open: bool) -> Self { self.default_open = open; self }
    pub fn default_active_first_option(mut self, on: bool) -> Self { self.default_active_first_option = on; self }
    pub fn backfill(mut self, backfill: bool) -> Self { self.backfill = backfill; self }
    pub fn filter_option(mut self, filter: bool) -> Self { self.filter_option = Some(filter); self }
    pub fn popup_match_select_width(mut self, w: PopupMatchWidth) -> Self { self.popup_match_select_width = w; self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self { self.clear_icon = Some(icon.into()); self }
    pub fn case_sensitive(mut self, sensitive: bool) -> Self { self.case_sensitive = sensitive; self }
    pub fn not_found_content(mut self, msg: impl Into<String>) -> Self { self.not_found_content = Some(msg.into()); self }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(AffixContent::El(el)); self }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.prefix = Some(AffixContent::Icon(icon.into())); self }
    pub fn suffix(mut self, el: El) -> Self { self.suffix = Some(AffixContent::El(el)); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix = Some(AffixContent::Icon(icon.into())); self }
    pub fn width(mut self, width: f32) -> Self { self.width = Some(width); self }
    pub fn textarea(mut self, height: f32) -> Self { self.input_kind = AutoCompleteInputKind::TextArea { height }; self }
    pub fn search_input_default(mut self) -> Self { self.input_kind = AutoCompleteInputKind::Search { enter_button: None }; self }
    pub fn search_input_enter_button(mut self, label: Option<String>) -> Self {
        self.input_kind = AutoCompleteInputKind::Search { enter_button: Some(label) };
        self
    }
    pub fn styles(mut self, styles: AutoCompleteStyles) -> Self { self.styles = Some(styles); self }
    pub fn styles_fn(mut self, f: impl Fn(AutoCompleteStyleInfo) -> AutoCompleteStyles + 'static) -> Self {
        self.styles_fn = Some(Rc::new(f));
        self
    }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn popup_render(mut self, f: impl Fn(&UiCtx, El) -> El + 'static) -> Self {
        self.popup_render = Some(Rc::new(f));
        self
    }
    pub fn parts(mut self, parts: PartModifiers<AutoCompletePart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: AutoCompletePart, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_root(f);
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edit_lens = Some(EditLens::new(f));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_change = Some(TxHandler::new(f));
        self
    }

    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_search = Some(Rc::new(move |s, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(BoolHandler::new(f));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(TxHandler::new(f));
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(f));
        self
    }

    pub fn on_focus<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_focus = Some(TxHandler::new(f));
        self
    }

    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_blur = Some(TxHandler::new(f));
        self
    }

    pub fn on_input_key<S: 'static>(mut self, f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static) -> Self {
        self.on_input_key = Some(KeyHandler::new(f));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.status = self.status.or(cx.field_status());
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let controlled_open = self.open.is_some();
        let has_lens = self.edit_lens.is_some();
        let default_open = self.default_open;
        let snap = store.update(scope, &self.key, AutoUiState::default, |st| {
            if default_open && !controlled_open && !st.initialized_default_open {
                st.open = true;
                st.initialized_default_open = true;
            }
        });
        let effective_edit = if has_lens {
            self.edit.clone()
        } else {
            snap.edit.clone().unwrap_or_else(|| self.edit.clone())
        };
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;

        let (entries, flat_matches) = resolve_entries(
            &effective_edit.text,
            self.options,
            self.groups,
            self.options_fn.as_ref(),
            self.groups_fn.as_ref(),
            self.filter_option,
            self.case_sensitive,
        );
        let default_idx = self.default_active_first_option.then(|| first_enabled_idx(&flat_matches)).flatten();
        let active_idx = if !is_open || flat_matches.is_empty() {
            None
        } else {
            match snap.active_idx {
                Some(i) if i < flat_matches.len() && !flat_matches[i].disabled => Some(i),
                _ => default_idx,
            }
        };

        let size = self.size.unwrap_or(theme.component_size);
        let resolved_styles = if let Some(f) = &self.styles_fn {
            f(AutoCompleteStyleInfo { variant: self.variant, size, open: is_open, disabled: self.disabled })
        } else {
            self.styles.unwrap_or_default()
        };

        let user_open_change = self.on_open_change;
        let user_open_cl = user_open_change.clone();
        let user_close = self.on_close;
        let k_open = self.key.clone();
        let store_open = store.clone();
        let scope_open = scope.to_owned();
        let open_handler = TxHandler::from_erased(move |s, tx| {
            let mut became_open = false;
            store_open.update(&scope_open, &k_open, AutoUiState::default, |st| {
                let was = if controlled_open { is_open } else { st.open };
                if !controlled_open {
                    st.open = true;
                }
                if !was {
                    st.active_idx = default_idx;
                }
                became_open = !was;
            });
            if became_open && let Some(h) = &user_open_change {
                h.call(s, true, tx);
            }
        });

        let k_cl = self.key.clone();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = TxHandler::from_erased(move |mut s, tx| {
            let mut was_open = false;
            store_cl.update(&scope_cl, &k_cl, AutoUiState::default, |st| {
                was_open = st.open || is_open;
                st.open = false;
                st.active_idx = None;
            });
            if was_open {
                if let Some(h) = &user_open_cl {
                    h.call(s.reborrow(), false, tx);
                }
                if let Some(cl) = &user_close {
                    cl.call(s, tx);
                }
            }
        });

        let k_sel = self.key.clone();
        let lens_sel = self.edit_lens.clone();
        let user_select = self.on_select;
        let user_chg_sel = self.on_change.clone();
        let store_sel = store.clone();
        let scope_sel = scope.to_owned();
        let emit_select: StrHandler = Rc::new(move |mut s, val, tx| {
            if !has_lens {
                store_sel.update(&scope_sel, &k_sel, AutoUiState::default, |st| {
                    st.edit = Some(TextEdit::new(val));
                    st.open = false;
                    st.active_idx = None;
                });
            }
            if let Some(h) = &user_select {
                h(s.reborrow(), val, tx);
            } else if let Some(lens) = &lens_sel
                && let Some(ed) = lens.try_call(s.reborrow())
            {
                *ed = TextEdit::new(val);
            }
            if let Some(chg) = &user_chg_sel {
                chg.call(s, tx);
            }
        });

        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = resolved_styles.root_radius.unwrap_or_else(|| size_radius(theme, size, self.variant));
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };
        let is_active = !self.disabled && (is_open || snap.focused);
        let pal = select_palette(theme, self.variant, self.status, self.disabled, is_active);
        let affix_c = field_affix_color(theme, self.status, self.disabled);
        let is_textarea = matches!(self.input_kind, AutoCompleteInputKind::TextArea { .. });
        let is_search = matches!(self.input_kind, AutoCompleteInputKind::Search { .. });
        let anchor_key = if is_search { format!("{}/root", self.key) } else { format!("{}/box", self.key) };
        let box_key = format!("{}/box", self.key);
        let _ = PopupFrame::measured_trigger_width(cx, &anchor_key);

        let a11y_lbl = if !effective_edit.text.is_empty() {
            effective_edit.text.clone()
        } else {
            self.placeholder.clone()
        };
        let mut field = rune::text_input(&effective_edit, font)
            .key(self.key.clone())
            .label(if a11y_lbl.is_empty() { "Auto complete".into() } else { a11y_lbl.clone() })
            .w_full()
            .color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
            .caret(theme.color_text, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder, theme.color_text_placeholder)
            .read_only(self.disabled);
        field = if is_textarea {
            field.return_inserts_newline(true)
        } else {
            field.single_line().h_full().align_y(rune::Align::Center)
        };
        if let Some(lens) = &self.edit_lens
            && !self.disabled
        {
            field = field.on_edit_handler(lens.clone());
        } else if !self.disabled {
            field = field.focusable(true);
        }

        if !self.disabled {
            let fkey = self.key.clone();
            let open_click = open_handler.clone();
            field = field.on_input_press_handler(InputPressHandler::from_erased(move |s, _, tx| {
                open_click.call(s, tx);
                if !has_lens {
                    tx.focus(&fkey, false);
                    true
                } else {
                    false
                }
            }));

            let lens_chg = self.edit_lens.clone();
            let open_chg = open_handler.clone();
            let search_chg = self.on_search.clone();
            let chg_user = self.on_change.clone();
            let k_act = self.key.clone();
            let store_act = store.clone();
            let scope_act = scope.to_owned();
            field = field.on_input_change_handler(TxHandler::from_erased(move |mut s, tx| {
                store_act.update(&scope_act, &k_act, AutoUiState::default, |st| {
                    st.active_idx = default_idx;
                });
                open_chg.call(s.reborrow(), tx);
                if let Some(sh) = &search_chg
                    && let Some(lens) = &lens_chg
                    && let Some(ed) = lens.try_call(s.reborrow())
                {
                    let txt = ed.text.clone();
                    sh(s.reborrow(), &txt, tx);
                }
                if let Some(uh) = &chg_user {
                    uh.call(s, tx);
                }
            }));

            let nav_items = flat_matches.clone();
            let nav_key = self.key.clone();
            let nav_sel = emit_select.clone();
            let nav_open_h = open_handler.clone();
            let nav_close = close_handler.clone();
            let nav_search = self.on_search.clone();
            let nav_chg = self.on_change.clone();
            let nav_user_key = self.on_input_key;
            let nav_lens = self.edit_lens.clone();
            let init_edit = effective_edit.clone();
            let backfill = self.backfill;
            let store_bf = store.clone();
            let scope_bf = scope.to_owned();
            let apply_backfill = Rc::new(move |mut s: rune::StateAccess<'_>, val: &str| {
                if !has_lens {
                    store_bf.update(&scope_bf, &nav_key, AutoUiState::default, |st| {
                        st.edit = Some(TextEdit::new(val));
                    });
                } else if let Some(lens) = &nav_lens
                    && let Some(ed) = lens.try_call(s.reborrow())
                {
                    *ed = TextEdit::new(val);
                }
            });
            let k_nav = self.key.clone();
            let store_nav = store.clone();
            let scope_nav = scope.to_owned();
            let def_first = self.default_active_first_option;
            field = field.on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                if let Some(uk) = &nav_user_key
                    && uk.call(s.reborrow(), ev, tx)
                {
                    return true;
                }
                match &ev.key {
                    Key::Down | Key::Up => {
                        let delta = if matches!(ev.key, Key::Down) { 1 } else { -1 };
                        if is_open && !nav_items.is_empty() {
                            let mut next = None;
                            store_nav.update(&scope_nav, &k_nav, AutoUiState::default, |st| {
                                let n = step_enabled_idx(&nav_items, st.active_idx.or(active_idx), delta);
                                st.active_idx = n;
                                next = n;
                            });
                            if backfill && let Some(i) = next {
                                apply_backfill(s.reborrow(), &nav_items[i].value);
                            }
                            return true;
                        }
                        if !is_open && first_enabled_idx(&nav_items).is_some() {
                            nav_open_h.call(s.reborrow(), tx);
                            let picked = if delta > 0 {
                                first_enabled_idx(&nav_items)
                            } else {
                                last_enabled_idx(&nav_items)
                            };
                            store_nav.update(&scope_nav, &k_nav, AutoUiState::default, |st| {
                                st.active_idx = picked;
                            });
                            if backfill && let Some(i) = picked {
                                apply_backfill(s.reborrow(), &nav_items[i].value);
                            }
                            return true;
                        }
                    }
                    Key::Enter if is_open => {
                        let picked_idx = store_nav
                            .get::<AutoUiState>(&scope_nav, &k_nav)
                            .and_then(|st| st.active_idx)
                            .or(active_idx);
                        if let Some(i) = picked_idx
                            && let Some(opt) = nav_items.get(i)
                            && !opt.disabled
                        {
                            nav_sel(s.reborrow(), &opt.value, tx);
                            nav_close.call(s, tx);
                            return true;
                        }
                    }
                    Key::Escape if is_open => {
                        nav_close.call(s, tx);
                        return true;
                    }
                    _ => {}
                }
                if !has_lens {
                    let (mut text_changed, mut caret_changed, mut next_txt) = (false, false, String::new());
                    store_nav.update(&scope_nav, &k_nav, AutoUiState::default, |st| {
                        let cur = st.edit.get_or_insert_with(|| init_edit.clone());
                        let (tc, cc) = apply_uncontrolled_edit_key(cur, ev, is_textarea);
                        text_changed = tc;
                        caret_changed = cc;
                        if tc {
                            st.active_idx = def_first.then_some(0);
                            next_txt = cur.text.clone();
                        }
                    });
                    if text_changed {
                        nav_open_h.call(s.reborrow(), tx);
                        if let Some(sh) = &nav_search {
                            sh(s.reborrow(), &next_txt, tx);
                        }
                        if let Some(ch) = &nav_chg {
                            ch.call(s, tx);
                        }
                    }
                    return text_changed || caret_changed;
                }
                false
            }));
        }

        let mut box_row = row().key(box_key).px(pad_x).gap(6.0);
        let textarea_eff_h = match self.input_kind {
            AutoCompleteInputKind::TextArea { height } => {
                let eh = textarea_height_or(cx, &self.key, height.max(32.0));
                box_row = box_row.h(eh).py(4.0).items_start().radius(radius);
                Some(eh)
            }
            AutoCompleteInputKind::Search { ref enter_button } => {
                let b = box_row.h(h).center_y().corners([radius, 0.0, 0.0, radius]).grow(1.0).min_w(0.0);
                box_row = if enter_button.is_some() && self.variant == Variant::Outlined {
                    b.border_sides([1.0, 0.0, 1.0, 1.0], pal.border.unwrap_or(theme.color_border))
                        .border_layout()
                } else {
                    b
                };
                None
            }
            AutoCompleteInputKind::SingleLine => {
                box_row = box_row.h(h).center_y().radius(radius);
                None
            }
        };
        if let Some(pre) = self.prefix {
            let pre_el = self.parts.apply_part(AutoCompletePart::Prefix, pre.render(cx, 14.0, affix_c), theme);
            box_row = box_row.child(pre_el);
        }
        let field = self.parts.apply_part(AutoCompletePart::Input, field, theme);
        let field_wrap = if textarea_eff_h.is_some() {
            col()
                .key(format!("{}/scroll", self.key))
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .clip_x()
                .scroll(ScrollSpec { stick_bottom: false })
                .child(field)
        } else {
            row().grow(1.0).min_w(0.0).h_full().clip_x().child(field)
        };
        box_row = box_row.child(field_wrap);
        if let Some(eh) = textarea_eff_h
            && !self.disabled
        {
            box_row = box_row.child(textarea_resize_grip(cx, self.key.clone(), eh, 32.0));
        }

        if self.allow_clear && !self.disabled && !effective_edit.text.is_empty() {
            let k_clr = self.key.clone();
            let lens_clr = self.edit_lens.clone();
            let user_clr = self.on_clear;
            let clr_search = self.on_search.clone();
            let clr_chg = self.on_change.clone();
            let store_clr = store.clone();
            let scope_clr = scope.to_owned();
            let clear_h = TxHandler::from_erased(move |mut s, tx| {
                store_clr.update(&scope_clr, &k_clr, AutoUiState::default, |st| {
                    if !has_lens {
                        st.edit = Some(TextEdit::default());
                    }
                    st.active_idx = None;
                });
                tx.focus(&k_clr, false);
                if let Some(h) = &user_clr {
                    h.call(s.reborrow(), tx);
                } else if let Some(lens) = &lens_clr
                    && let Some(ed) = lens.try_call(s.reborrow())
                {
                    *ed = TextEdit::default();
                }
                if let Some(sh) = &clr_search {
                    sh(s.reborrow(), "", tx);
                }
                if let Some(ch) = &clr_chg {
                    ch.call(s, tx);
                }
            });
            let clr = clear_button_with_icon(
                cx,
                format!("{}/clear", self.key),
                "Clear input",
                self.clear_icon.unwrap_or_else(|| IconSource::from(&crate::icons::CLOSE_CIRCLE_FILLED)),
                false,
                Some(clear_h),
            );
            box_row = box_row.child(self.parts.apply_part(AutoCompletePart::ClearButton, clr, theme));
        }
        if let Some(suf) = self.suffix {
            let suf_el = self.parts.apply_part(AutoCompletePart::Suffix, suf.render(cx, 14.0, affix_c), theme);
            box_row = box_row.child(suf_el);
        }

        // In Search mode with primary enterButton on Outlined, keep left/top/bottom 3-side border flush
        if let AutoCompleteInputKind::Search { enter_button: Some(_) } = &self.input_kind
            && self.variant == Variant::Outlined
        {
            box_row = box_row.fill(pal.bg);
            if !self.disabled {
                box_row = box_row.hover_border(pal.hover_border).hover_fill(pal.hover_bg);
                if is_active && let Some(oc) = pal.outline {
                    box_row = box_row.box_shadow(rune::Shadow {
                        spread: 2.0,
                        color: oc.alpha(if theme.dark { 0.24 } else { 0.10 }),
                        ..rune::Shadow::default()
                    });
                }
            }
        } else {
            box_row = apply_field_frame(box_row, theme, self.variant, &pal, self.disabled, is_active);
        }
        if self.disabled {
            box_row = box_row.cursor(Cursor::NotAllowed);
        }
        let box_row = self.parts.apply_part(AutoCompletePart::Box, box_row, theme);

        let mut root_el = match &self.input_kind {
            AutoCompleteInputKind::Search { enter_button } => {
                let k_s_foc = self.key.clone();
                let s_open = open_handler.clone();
                let s_search = self.on_search.clone();
                let cur_q = effective_edit.text.clone();
                let s_press = TxHandler::from_erased(move |mut s, tx| {
                    tx.focus(&k_s_foc, false);
                    s_open.call(s.reborrow(), tx);
                    if let Some(sh) = &s_search {
                        sh(s, &cur_q, tx);
                    }
                });
                let sb = self.parts.apply_part(
                    AutoCompletePart::SearchButton,
                    build_search_button(
                        cx,
                        &self.key,
                        h,
                        radius,
                        size,
                        enter_button.as_ref(),
                        self.disabled,
                        Some(s_press),
                    ),
                    theme,
                );
                row()
                    .key(anchor_key.clone())
                    .gap(0.0)
                    .center_y()
                    .child(box_row)
                    .child(sb)
            }
            _ => box_row,
        };
        root_el = root_el.role("group").label(a11y_lbl);
        root_el = if let Some(w) = self.width { root_el.w(w) } else { root_el.w_full() };

        let k_layout = self.key.clone();
        let a_layout = anchor_key.clone();
        let store_lay = store.clone();
        let scope_lay = scope.to_owned();
        root_el = root_el.on_layout_any(move |rect, tx| {
            store_lay.update(&scope_lay, &k_layout, AutoUiState::default, |st| {
                st.box_rect = Some(rect);
            });
            let changed = rect[2].is_finite()
                && rect[2] > 0.0
                && store_lay.set_trigger_width(&scope_lay, &a_layout, rect[2]);
            if !(is_open && changed) {
                tx.live_only();
            }
        });

        if !self.disabled {
            let k_foc = self.key.clone();
            let fw_close = close_handler.clone();
            let u_foc = self.on_focus;
            let u_blur = self.on_blur;
            let store_foc = store.clone();
            let scope_foc = scope.to_owned();
            root_el = root_el.on_focus_within_change_handler(BoolHandler::from_erased(move |mut s, within, tx| {
                store_foc.update(&scope_foc, &k_foc, AutoUiState::default, |st| {
                    st.focused = within;
                });
                if within {
                    if let Some(h) = &u_foc {
                        h.call(s, tx);
                    }
                } else {
                    fw_close.call(s.reborrow(), tx);
                    if let Some(h) = &u_blur {
                        h.call(s, tx);
                    }
                }
            }));
        }

        let show_popup = is_open && (!flat_matches.is_empty() || self.not_found_content.is_some());
        if show_popup {
            cx.push_popup(build_popup(
                cx,
                &self.key,
                &anchor_key,
                self.width,
                self.placement,
                self.popup_match_select_width,
                active_idx,
                entries,
                !flat_matches.is_empty(),
                self.not_found_content,
                &resolved_styles,
                self.popup_render,
                &self.parts,
                emit_select,
                close_handler,
            ));
        }

        self.parts.apply_root(root_el, theme)
    }
}
