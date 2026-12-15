//! Ant Design `Select` (`Single`, `Multiple`, `Tags`) with virtual scrolling, automatic/custom
//! tokenization, `Slot` renderers (`optionRender`, `labelRender`, `tagRender`, `popupRender`),
//! `label_in_value`, `hide_selected`, responsive `maxTagCount`, multi-field search & sort,
//! `PartModifiers<SelectPart>`, keyboard navigation, lazy i18n, and uncontrolled fallback.

#[path = "select_chrome.rs"]
mod select_chrome;
#[path = "select_parts.rs"]
mod select_parts;
#[path = "select_popup.rs"]
mod select_popup;
#[path = "select_trigger.rs"]
mod select_trigger;

pub(crate) use select_chrome::{
    apply_field_frame, clear_button, clear_button_with_icon, measured_or_width, popup_frame_placed,
    select_palette, size_radius,
};
pub(crate) use select_parts::compute_responsive_visible_count;
pub use select_parts::{
    MaxTagCount, SelectFilterFn, SelectFilterSortFn, SelectLabelRender, SelectLabeledHandler,
    SelectLabeledValue, SelectMaxTagPlaceholder, SelectMode, SelectOption, SelectOptionRender,
    SelectPart, SelectPopupRender, SelectTagProps, SelectTagRender, SelectTokenizerFn,
    SelectValuesHandler,
};

use std::cmp::Ordering;
use std::rc::Rc;

use rune::{El, TextEdit, Tx};
use rune_headless::{EditActs, StrHandler};

use crate::context::UiCtx;
pub use crate::data_entry::auto_complete::AutoComplete;
use crate::data_entry::auto_complete_parts::PopupMatchWidth;
use crate::locale::is_zh_cn_tag;
use crate::primitives::{IconSource, PartModifiers, PopupFrame, Slot};
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};

use select_parts::{SelectUiState, build_popup_rows, filter_and_sort_options};
use select_popup::{SelectPopupArgs, render_select_popup};
use select_trigger::{
    SelectAddBatchHandler, SelectKbConfig, SelectTriggerArgs, build_select_key_handler,
    build_select_trigger,
};

/// Ant Design `Select` supporting `Single`, `Multiple`, and `Tags` modes with virtual scroll,
/// tokenization, custom `Slot`/render callbacks, `PartModifiers`, keyboard navigation, and
/// uncontrolled `WidgetStore` state fallback.
pub struct Select<'a> {
    key: String,
    options: Vec<SelectOption>,
    selected: Vec<String>,
    labeled_fallbacks: Vec<SelectLabeledValue>,
    mode: SelectMode,
    open: Option<bool>,
    placeholder: Option<String>,
    not_found_content: Option<String>,
    not_found_slot: Option<Slot>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Placement,
    match_select_width: PopupMatchWidth,
    disabled: bool,
    loading: bool,
    allow_clear: bool,
    searchable: bool,
    hide_selected: bool,
    label_in_value: bool,
    filter_option_enabled: bool,
    virtual_scroll: Option<bool>,
    max_count: Option<usize>,
    max_tag_count: Option<MaxTagCount>,
    max_tag_placeholder: Option<SelectMaxTagPlaceholder>,
    prefix: Option<Slot>,
    suffix_icon: Option<IconSource>,
    suffix_slot: Option<Slot>,
    width: Option<f32>,
    corners_override: Option<[f32; 4]>,
    border_sides_override: Option<[f32; 4]>,
    option_filter_props: Vec<String>,
    token_separators: Vec<String>,
    tokenizer: Option<SelectTokenizerFn>,
    filter_fn: Option<SelectFilterFn>,
    filter_sort_fn: Option<SelectFilterSortFn>,
    option_render: Option<SelectOptionRender>,
    label_render: Option<SelectLabelRender>,
    tag_render: Option<SelectTagRender>,
    popup_render: Option<SelectPopupRender>,
    parts: PartModifiers<SelectPart>,
    search_edit: Option<&'a TextEdit>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_choose: Option<StrHandler>,
    on_choose_labeled: Option<SelectLabeledHandler>,
    on_change_values: Option<SelectValuesHandler>,
    on_search: Option<StrHandler>,
    on_clear: Option<rune::TxHandler>,
    on_search_edit: Option<EditActs>,
}

impl<'a> Select<'a> {
    pub fn new(key: impl Into<String>, options: Vec<SelectOption>) -> Self {
        Self {
            key: key.into(),
            options,
            selected: Vec::new(),
            labeled_fallbacks: Vec::new(),
            mode: SelectMode::Single,
            open: None,
            placeholder: None,
            not_found_content: None,
            not_found_slot: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            placement: Placement::BottomLeft,
            match_select_width: PopupMatchWidth::MatchTrigger,
            disabled: false,
            loading: false,
            allow_clear: false,
            searchable: false,
            hide_selected: false,
            label_in_value: false,
            filter_option_enabled: true,
            virtual_scroll: None,
            max_count: None,
            max_tag_count: None,
            max_tag_placeholder: None,
            prefix: None,
            suffix_icon: None,
            suffix_slot: None,
            width: None,
            corners_override: None,
            border_sides_override: None,
            option_filter_props: Vec::new(),
            token_separators: Vec::new(),
            tokenizer: None,
            filter_fn: None,
            filter_sort_fn: None,
            option_render: None,
            label_render: None,
            tag_render: None,
            popup_render: None,
            parts: PartModifiers::new(),
            search_edit: None,
            on_toggle: None,
            on_close: None,
            on_choose: None,
            on_choose_labeled: None,
            on_change_values: None,
            on_search: None,
            on_clear: None,
            on_search_edit: None,
        }
    }

    pub fn value(mut self, value: Option<&str>) -> Self {
        self.selected = value.map(|v| vec![v.to_owned()]).unwrap_or_default();
        self
    }

    pub fn values(mut self, values: Vec<String>) -> Self { self.selected = values; self }

    pub fn labeled_value(mut self, value: Option<SelectLabeledValue>) -> Self {
        self.label_in_value = true;
        if let Some(lv) = value {
            self.selected = vec![lv.value.clone()];
            self.labeled_fallbacks = vec![lv];
        } else {
            self.selected.clear();
            self.labeled_fallbacks.clear();
        }
        self
    }

    pub fn labeled_values(mut self, values: Vec<SelectLabeledValue>) -> Self {
        self.label_in_value = true;
        self.selected = values.iter().map(|v| v.value.clone()).collect();
        self.labeled_fallbacks = values;
        self
    }

    pub fn mode(mut self, mode: SelectMode) -> Self { self.mode = mode; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn not_found_content(mut self, msg: impl Into<String>) -> Self { self.not_found_content = Some(msg.into()); self }
    pub fn not_found_slot(mut self, slot: impl Into<Slot>) -> Self { self.not_found_slot = Some(slot.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn popup_match_select_width(mut self, mode: impl Into<PopupMatchWidth>) -> Self {
        self.match_select_width = mode.into();
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn searchable(mut self, searchable: bool) -> Self { self.searchable = searchable; self }
    pub fn hide_selected(mut self, hide: bool) -> Self { self.hide_selected = hide; self }
    pub fn label_in_value(mut self, enabled: bool) -> Self { self.label_in_value = enabled; self }
    pub fn filter_option(mut self, enabled: bool) -> Self { self.filter_option_enabled = enabled; self }
    pub fn virtual_scroll(mut self, enabled: bool) -> Self { self.virtual_scroll = Some(enabled); self }
    pub fn max_count(mut self, max: usize) -> Self { self.max_count = Some(max.max(1)); self }
    pub fn max_tag_count(mut self, max: impl Into<MaxTagCount>) -> Self { self.max_tag_count = Some(max.into()); self }

    pub fn max_tag_placeholder(
        mut self,
        render: impl Fn(&UiCtx, &[SelectOption]) -> El + 'static,
    ) -> Self {
        self.max_tag_placeholder = Some(Rc::new(render));
        self
    }

    pub fn prefix(mut self, prefix: impl Into<Slot>) -> Self { self.prefix = Some(prefix.into()); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix_icon = Some(icon.into()); self }
    pub fn suffix(mut self, suffix: impl Into<Slot>) -> Self { self.suffix_slot = Some(suffix.into()); self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn corners(mut self, corners: [f32; 4]) -> Self { self.corners_override = Some(corners); self }
    pub fn border_sides(mut self, sides: [f32; 4]) -> Self { self.border_sides_override = Some(sides); self }
    pub fn option_filter_prop(mut self, prop: impl Into<String>) -> Self {
        self.option_filter_props = vec![prop.into()];
        self
    }
    pub fn option_filter_props(mut self, props: Vec<String>) -> Self { self.option_filter_props = props; self }
    pub fn token_separators(mut self, separators: Vec<String>) -> Self { self.token_separators = separators; self }
    pub fn tokenizer(mut self, f: impl Fn(&str) -> Vec<String> + 'static) -> Self {
        self.tokenizer = Some(Rc::new(f));
        self
    }
    pub fn filter_option_fn(mut self, f: impl Fn(&str, &SelectOption) -> bool + 'static) -> Self {
        self.filter_option_enabled = true;
        self.filter_fn = Some(Rc::new(f));
        self
    }
    pub fn filter_sort(mut self, f: impl Fn(&SelectOption, &SelectOption) -> Ordering + 'static) -> Self {
        self.filter_sort_fn = Some(Rc::new(f));
        self
    }
    pub fn option_render(mut self, f: impl Fn(&UiCtx, &SelectOption) -> El + 'static) -> Self {
        self.option_render = Some(Rc::new(f));
        self
    }
    pub fn label_render(mut self, f: impl Fn(&UiCtx, Option<&SelectOption>, &str) -> El + 'static) -> Self {
        self.label_render = Some(Rc::new(f));
        self
    }
    pub fn tag_render(mut self, f: impl Fn(&UiCtx, SelectTagProps) -> El + 'static) -> Self {
        self.tag_render = Some(Rc::new(f));
        self
    }
    pub fn popup_render(mut self, f: impl Fn(&UiCtx, El) -> El + 'static) -> Self {
        self.popup_render = Some(Rc::new(f));
        self
    }
    pub fn parts(mut self, parts: PartModifiers<SelectPart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(
        mut self,
        part: SelectPart,
        f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_root(f);
        self
    }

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
    pub fn on_choose_labeled<S: 'static>(
        mut self,
        f: impl Fn(&mut S, SelectLabeledValue, &mut Tx) + 'static,
    ) -> Self {
        self.on_choose_labeled = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx)
        }));
        self
    }
    pub fn on_change_values<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change_values = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx)
        }));
        self
    }
    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_search = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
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
        let radius = size_radius(theme, size, self.variant);
        let trigger_key = format!("{}/trigger", self.key);
        let is_multi = self.mode != SelectMode::Single;
        let has_builtin_search = self.search_edit.is_none()
            && (self.searchable || self.mode == SelectMode::Tags || self.on_search.is_some());

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let measured_w = PopupFrame::measured_trigger_width(cx, &trigger_key);
        let ui_snap = store
            .get::<SelectUiState>(scope, &self.key)
            .unwrap_or_default();
        let is_open = self.open.unwrap_or(ui_snap.open) && !self.disabled;
        let is_controlled_value = self.on_choose.is_some()
            || self.on_choose_labeled.is_some()
            || self.on_change_values.is_some();
        let cur_selected = if is_controlled_value {
            self.selected
        } else {
            ui_snap.selected.unwrap_or(self.selected)
        };
        let at_max = is_multi && self.max_count.is_some_and(|mc| cur_selected.len() >= mc);

        let raw_search = if let Some(ed) = self.search_edit {
            ed.text.trim().to_owned()
        } else if has_builtin_search {
            ui_snap.query.trim().to_owned()
        } else {
            String::new()
        };
        let filtered = filter_and_sort_options(
            &self.options,
            &cur_selected,
            &raw_search,
            self.mode,
            self.hide_selected,
            self.filter_option_enabled,
            self.filter_fn.as_ref(),
            &self.option_filter_props,
            self.filter_sort_fn.as_ref(),
        );

        let label_lookup: Vec<(String, String)> = self
            .options
            .iter()
            .map(|o| (o.value.clone(), o.label.clone()))
            .chain(filtered.iter().map(|o| (o.value.clone(), o.label.clone())))
            .chain(self.labeled_fallbacks.into_iter().map(|lv| (lv.value, lv.label)))
            .collect();

        let k_ch = self.key.clone();
        let init_sel = cur_selected.clone();
        let max_c = self.max_count;
        let user_choose = self.on_choose.take();
        let user_choose_lbl = self.on_choose_labeled.take();
        let user_vals = self.on_change_values.take();
        let user_vals_clr = user_vals.clone();
        let store_ch = store.clone();
        let scope_ch = scope.to_owned();
        let lookup_ch = label_lookup.clone();
        let user_vals_batch = user_vals.clone();
        let user_choose_batch = user_choose.clone();
        let user_choose_lbl_batch = user_choose_lbl.clone();
        let init_sel_batch = init_sel.clone();
        let k_batch = k_ch.clone();
        let store_batch = store.clone();
        let scope_batch = scope.to_owned();
        let lookup_batch = label_lookup.clone();
        let emit_add_batch: SelectAddBatchHandler = Rc::new(move |mut s, tokens, tx| {
            let mut next_list = init_sel_batch.clone();
            let mut added = Vec::new();
            for val in tokens {
                if !next_list.iter().any(|x| x == val)
                    && max_c.is_none_or(|mc| next_list.len() < mc)
                {
                    next_list.push(val.clone());
                    added.push(val.clone());
                }
            }
            if added.is_empty() {
                return;
            }
            if is_controlled_value {
                if let Some(cb) = &user_choose_batch {
                    for val in &added {
                        cb(s.reborrow(), val, tx);
                    }
                }
                if let Some(cb_lbl) = &user_choose_lbl_batch {
                    for val in &added {
                        let lbl = lookup_batch
                            .iter()
                            .find(|(v, _)| v == val)
                            .map_or(val.as_str(), |(_, l)| l.as_str())
                            .to_owned();
                        cb_lbl(s.reborrow(), SelectLabeledValue::new(val, lbl), tx);
                    }
                }
                if let Some(cb_vals) = &user_vals_batch {
                    cb_vals(s, next_list, tx);
                }
            } else {
                store_batch.update(&scope_batch, &k_batch, SelectUiState::default, |st| {
                    let list = st.selected.get_or_insert_with(|| init_sel_batch.clone());
                    for val in &added {
                        if !list.iter().any(|x| x == val)
                            && max_c.is_none_or(|mc| list.len() < mc)
                        {
                            list.push(val.clone());
                        }
                    }
                });
            }
        });
        let emit_choose: StrHandler = Rc::new(move |mut s, val, tx| {
            let mut next_list = init_sel.clone();
            if is_multi {
                if let Some(p) = next_list.iter().position(|x| x == val) {
                    next_list.remove(p);
                } else if max_c.is_none_or(|mc| next_list.len() < mc) {
                    next_list.push(val.to_owned());
                }
            } else {
                next_list = vec![val.to_owned()];
            }
            if is_controlled_value {
                if let Some(cb) = &user_choose {
                    cb(s.reborrow(), val, tx);
                }
                if let Some(cb_lbl) = &user_choose_lbl {
                    let lbl = lookup_ch
                        .iter()
                        .find(|(v, _)| v == val)
                        .map_or(val, |(_, l)| l.as_str())
                        .to_owned();
                    cb_lbl(s.reborrow(), SelectLabeledValue::new(val, lbl), tx);
                }
                if let Some(cb_vals) = &user_vals {
                    cb_vals(s, next_list, tx);
                }
                store_ch.update(&scope_ch, &k_ch, SelectUiState::default, |st| {
                    st.query.clear();
                });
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

        let user_clear = self.on_clear.take();
        let k_clr = self.key.clone();
        let store_clr = store.clone();
        let scope_clr = scope.to_owned();
        let emit_clear = rune::TxHandler::from_erased(move |mut s, tx| {
            if let Some(cl) = &user_clear {
                cl.call(s.reborrow(), tx);
            }
            if let Some(cb_vals) = &user_vals_clr {
                cb_vals(s, Vec::new(), tx);
            } else if !is_controlled_value {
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

        let enabled_indices: Vec<usize> = filtered
            .iter()
            .enumerate()
            .filter(|(_, o)| !o.disabled && !(at_max && !cur_selected.iter().any(|s| s == &o.value)))
            .map(|(i, _)| i)
            .collect();
        let active_idx = ui_snap.active_idx.filter(|i| enabled_indices.contains(i));

        let kb_cfg = Rc::new(SelectKbConfig {
            key: self.key.clone(),
            values: filtered.iter().map(|o| o.value.clone()).collect(),
            enabled: enabled_indices,
            is_multi,
            seps: self.token_separators,
            tokenizer: self.tokenizer,
            cur_selected: cur_selected.clone(),
            emit_choose: emit_choose.clone(),
            emit_add_batch,
            close_handler: close_handler.clone(),
            toggle_handler: toggle_handler.clone(),
            on_search: self.on_search.take(),
        });

        let trigger = build_select_trigger(
            cx,
            SelectTriggerArgs {
                key: &self.key,
                trigger_key: trigger_key.clone(),
                options: &self.options,
                labeled_fallbacks: &label_lookup,
                cur_selected: &cur_selected,
                placeholder,
                size,
                variant: self.variant,
                status: self.status,
                radius,
                corners_override: self.corners_override,
                border_sides_override: self.border_sides_override,
                width: self.width,
                measured_w,
                disabled: self.disabled,
                loading: self.loading,
                allow_clear: self.allow_clear,
                is_open,
                is_multi,
                at_max,
                has_search_active: self.search_edit.is_some() || has_builtin_search,
                max_count: self.max_count,
                max_tag_count: self.max_tag_count,
                max_tag_placeholder: self.max_tag_placeholder,
                label_render: self.label_render,
                tag_render: self.tag_render,
                prefix: self.prefix,
                suffix_icon: self.suffix_icon,
                suffix_slot: self.suffix_slot,
                emit_choose: emit_choose.clone(),
                emit_clear,
                close_handler: close_handler.clone(),
                toggle_handler,
                key_handler: build_select_key_handler(cx, Rc::clone(&kb_cfg), is_open, has_builtin_search),
                parts: &self.parts,
            },
        );

        if is_open {
            cx.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", self.key),
                close_handler.clone(),
            ));
            let rows = build_popup_rows(filtered);
            let popup = render_select_popup(
                cx,
                SelectPopupArgs {
                    key: &self.key,
                    trigger_key: &trigger_key,
                    mode: self.mode,
                    placement: self.placement,
                    match_width: self.match_select_width,
                    search_edit: self.search_edit,
                    on_search_edit: self.on_search_edit,
                    has_builtin_search,
                    query: &ui_snap.query,
                    search_placeholder,
                    tags_search_placeholder,
                    empty_text,
                    not_found_slot: self.not_found_slot,
                    rows,
                    raw_search: &raw_search,
                    cur_selected,
                    active_idx,
                    at_max,
                    is_multi,
                    virtual_scroll: self.virtual_scroll,
                    emit_choose,
                    close_handler,
                    key_handler_popup: build_select_key_handler(cx, Rc::clone(&kb_cfg), true, has_builtin_search),
                    key_handler_search_edit: build_select_key_handler(cx, Rc::clone(&kb_cfg), true, false),
                    key_handler_search_builtin: build_select_key_handler(cx, kb_cfg, true, true),
                    option_render: self.option_render,
                    popup_render: self.popup_render,
                    parts: self.parts.clone(),
                },
            );
            cx.push_popup(popup);
        }

        self.parts.apply_root(trigger, theme)
    }
}
