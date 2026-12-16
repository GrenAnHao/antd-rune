//! Ant Design `Cascader` & inline `CascaderPanel` (`Data Entry`) with `ShowParent`/`ShowChild`
//! checked strategies, `Hover`/`Click` expand triggers, `change_on_select`, keyword `show_search`
//! with path highlight, lazy `on_load_data`, `field_names`, `display_render`/`option_render`/
//! `popup_render`/`custom_trigger` slots, `PartModifiers<CascaderPart>`, full multi-column
//! keyboard drill-down (`Up`/`Down`/`Left`/`Right`/`Enter`/`Escape`), and `focus_return`.

#[path = "cascader_panel.rs"]
mod cascader_panel;
#[path = "cascader_parts.rs"]
mod cascader_parts;
#[path = "cascader_popup.rs"]
mod cascader_popup;
#[path = "cascader_trigger.rs"]
mod cascader_trigger;

use std::rc::Rc;

use rune::{El, Side, Tx};

pub use super::select::{MaxTagCount, SelectOption};
#[cfg(feature = "data-display")]
pub use crate::data_entry::tree_select::TreeSelect;
pub use cascader_panel::CascaderPanel;
pub use cascader_parts::{
    CascaderCheckedStrategy, CascaderDisplayRender, CascaderExpandTrigger, CascaderFieldNames,
    CascaderLoadDataHandler, CascaderMultiPathHandler, CascaderNode, CascaderOptionRender,
    CascaderPart, CascaderPathHandler, CascaderPopupRender, CascaderSearchFilter,
    CascaderSearchHandler, CascaderSearchRender,
};

use cascader_parts::{
    CascaderUiState, apply_field_names, expand_paths_to_leaves, flatten_search_matches,
    placement_from_side_align,
};
use cascader_popup::{
    CascaderColumnsArgs, render_cascader_columns, render_cascader_popup,
    render_cascader_search_list,
};
use cascader_trigger::{
    CascaderKbConfig, CascaderTriggerArgs, build_cascader_key_handler, build_cascader_trigger,
};

use crate::context::UiCtx;
use crate::data_entry::input::{AffixContent, field_radius};
use crate::primitives::{IconSource, PartModifiers, PopupFrame, Slot};
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};

/// Multi-column drill-down `Cascader` supporting single & multiple (`ShowParent`/`ShowChild`),
/// `hover` expand, `change_on_select`, keyword search, lazy `load_data`, `field_names`,
/// `Slot` renderers, `PartModifiers<CascaderPart>`, and full keyboard drill-down.
pub struct Cascader {
    key: String,
    nodes: Vec<CascaderNode>,
    path: Vec<String>,
    values: Vec<Vec<String>>,
    multiple: bool,
    change_on_select: bool,
    expand_trigger: CascaderExpandTrigger,
    strategy: CascaderCheckedStrategy,
    field_names: Option<CascaderFieldNames>,
    show_search: bool,
    open: Option<bool>,
    placeholder: Option<String>,
    not_found_content: Option<String>,
    not_found_slot: Option<Slot>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    max_tag_count: Option<MaxTagCount>,
    placement: Placement,
    width: Option<f32>,
    prefix: Option<AffixContent>,
    prefix_slot: Option<Slot>,
    suffix_icon: Option<IconSource>,
    suffix_slot: Option<Slot>,
    expand_icon: Option<IconSource>,
    expand_slot: Option<Slot>,
    custom_trigger: Option<Slot>,
    display_render: Option<CascaderDisplayRender>,
    option_render: Option<CascaderOptionRender>,
    popup_render: Option<CascaderPopupRender>,
    search_filter: Option<CascaderSearchFilter>,
    search_render: Option<CascaderSearchRender>,
    parts: PartModifiers<CascaderPart>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<CascaderPathHandler>,
    on_change_multiple: Option<CascaderMultiPathHandler>,
    on_search: Option<CascaderSearchHandler>,
    on_load_data: Option<CascaderLoadDataHandler>,
}

impl Cascader {
    pub fn new(key: impl Into<String>, nodes: Vec<CascaderNode>, path: Vec<String>) -> Self {
        Self {
            key: key.into(),
            nodes,
            path,
            values: Vec::new(),
            multiple: false,
            change_on_select: false,
            expand_trigger: CascaderExpandTrigger::Click,
            strategy: CascaderCheckedStrategy::ShowChild,
            field_names: None,
            show_search: false,
            open: None,
            placeholder: None,
            not_found_content: None,
            not_found_slot: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
            max_tag_count: None,
            placement: Placement::BottomLeft,
            width: None,
            prefix: None,
            prefix_slot: None,
            suffix_icon: None,
            suffix_slot: None,
            expand_icon: None,
            expand_slot: None,
            custom_trigger: None,
            display_render: None,
            option_render: None,
            popup_render: None,
            search_filter: None,
            search_render: None,
            parts: PartModifiers::new(),
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_change_multiple: None,
            on_search: None,
            on_load_data: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn not_found_content(mut self, msg: impl Into<String>) -> Self { self.not_found_content = Some(msg.into()); self }
    pub fn not_found_slot(mut self, slot: impl Into<Slot>) -> Self { self.not_found_slot = Some(slot.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn change_on_select(mut self, enabled: bool) -> Self { self.change_on_select = enabled; self }
    pub fn expand_trigger(mut self, trigger: CascaderExpandTrigger) -> Self { self.expand_trigger = trigger; self }
    pub fn show_checked_strategy(mut self, strategy: CascaderCheckedStrategy) -> Self { self.strategy = strategy; self }
    pub fn field_names(mut self, names: CascaderFieldNames) -> Self { self.field_names = Some(names); self }
    pub fn show_search(mut self, enabled: bool) -> Self { self.show_search = enabled; self }
    pub fn multiple(mut self, multiple: bool) -> Self { self.multiple = multiple; self }
    pub fn max_tag_count(mut self, max: impl Into<MaxTagCount>) -> Self { self.max_tag_count = Some(max.into()); self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }

    pub fn values(mut self, paths: Vec<Vec<String>>) -> Self {
        self.values = paths;
        self.multiple = true;
        self
    }

    pub fn placement(mut self, side: Side, align: rune::Align) -> Self {
        self.placement = placement_from_side_align(side, align);
        self
    }

    pub fn popup_placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(AffixContent::El(el)); self }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix = Some(AffixContent::Icon(icon.into()));
        self
    }
    pub fn prefix_slot(mut self, slot: impl Into<Slot>) -> Self { self.prefix_slot = Some(slot.into()); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix_icon = Some(icon.into()); self }
    pub fn suffix(mut self, slot: impl Into<Slot>) -> Self { self.suffix_slot = Some(slot.into()); self }
    pub fn expand_icon(mut self, icon: impl Into<IconSource>) -> Self { self.expand_icon = Some(icon.into()); self }
    pub fn expand_slot(mut self, slot: impl Into<Slot>) -> Self { self.expand_slot = Some(slot.into()); self }
    pub fn custom_trigger(mut self, trigger: impl Into<Slot>) -> Self { self.custom_trigger = Some(trigger.into()); self }

    pub fn display_render(
        mut self,
        f: impl Fn(&UiCtx, &[&str], &[&CascaderNode]) -> El + 'static,
    ) -> Self {
        self.display_render = Some(Rc::new(f));
        self
    }

    pub fn option_render(mut self, f: impl Fn(&UiCtx, &CascaderNode) -> El + 'static) -> Self {
        self.option_render = Some(Rc::new(f));
        self
    }

    pub fn popup_render(mut self, f: impl Fn(&UiCtx, El) -> El + 'static) -> Self {
        self.popup_render = Some(Rc::new(f));
        self
    }

    pub fn search_filter(mut self, f: impl Fn(&str, &[&CascaderNode]) -> bool + 'static) -> Self {
        self.show_search = true;
        self.search_filter = Some(Rc::new(f));
        self
    }

    pub fn search_render(
        mut self,
        f: impl Fn(&UiCtx, &str, &[&CascaderNode]) -> El + 'static,
    ) -> Self {
        self.show_search = true;
        self.search_render = Some(Rc::new(f));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<CascaderPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    pub fn map_part(
        mut self,
        part: CascaderPart,
        f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_root(f);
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

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, path, tx| {
            f(s.downcast::<S>(), path, tx);
        }));
        self
    }

    pub fn on_change_multiple<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<Vec<String>>, &mut Tx) + 'static,
    ) -> Self {
        self.multiple = true;
        self.on_change_multiple = Some(Rc::new(move |s: rune::StateAccess<'_>, paths, tx| {
            f(s.downcast::<S>(), paths, tx);
        }));
        self
    }

    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.show_search = true;
        self.on_search = Some(Rc::new(move |s: rune::StateAccess<'_>, q, tx| {
            f(s.downcast::<S>(), q, tx);
        }));
        self
    }

    pub fn on_load_data<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_load_data = Some(Rc::new(move |s: rune::StateAccess<'_>, path, tx| {
            f(s.downcast::<S>(), path, tx);
        }));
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
        let nodes = apply_field_names(&self.nodes, self.field_names.as_ref());

        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| locale.select.placeholder.clone());
        let search_placeholder = locale.select.search_placeholder.clone();
        let empty_text = self
            .not_found_content
            .clone()
            .unwrap_or_else(|| locale.select.not_found.clone());
        let size = self.size.unwrap_or(theme.component_size);
        let radius = field_radius(theme, self.variant, size);

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let trigger_key = format!("{}/trigger", self.key);
        let measured_w = PopupFrame::measured_trigger_width(cx, &trigger_key);
        let snap = store
            .get::<CascaderUiState>(scope, &self.key)
            .unwrap_or_default();
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let cur_path = if self.on_change.is_some() {
            self.path.clone()
        } else {
            snap.path.clone().unwrap_or_else(|| self.path.clone())
        };
        let cur_multi = if self.on_change_multiple.is_some() {
            self.values.clone()
        } else {
            snap.multi_paths
                .clone()
                .unwrap_or_else(|| self.values.clone())
        };
        let checked_leaves = if self.multiple {
            expand_paths_to_leaves(&nodes, &cur_multi)
        } else {
            Vec::new()
        };
        let active_cols_path = snap.expanded.clone().unwrap_or_else(|| {
            if self.multiple {
                cur_multi.first().cloned().unwrap_or_default()
            } else {
                cur_path.clone()
            }
        });

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            store_cl.update(&scope_cl, &k_cl, CascaderUiState::default, |st| {
                st.open = false;
                st.active_cursor = None;
                st.search_cursor = None;
                st.query.clear();
            });
            if let Some(cl) = &user_close {
                cl.call(s, tx);
            }
        });

        let show_search_open = self.show_search;
        let trig_focus_k = trigger_key.clone();
        let was_open = is_open;
        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(rune::TxHandler::from_erased(move |s, tx| {
                if show_search_open && !was_open {
                    tx.focus(&trig_focus_k, false);
                }
                t.call(s, tx);
            }))
        } else if !controlled_open {
            let k_tog = self.key.clone();
            let store_tog = store.clone();
            let scope_tog = scope.to_owned();
            Some(rune::TxHandler::from_erased(move |_, tx| {
                let mut opened = false;
                store_tog.update(&scope_tog, &k_tog, CascaderUiState::default, |st| {
                    st.open = !st.open;
                    opened = st.open;
                    if !st.open {
                        st.active_cursor = None;
                        st.search_cursor = None;
                        st.query.clear();
                    }
                });
                if show_search_open && opened {
                    tx.focus(&trig_focus_k, false);
                }
            }))
        } else {
            None
        };

        let k_chg = self.key.clone();
        let user_change = self.on_change.take();
        let store_chg = store.clone();
        let scope_chg = scope.to_owned();
        let emit_change: CascaderPathHandler = Rc::new(move |s, path, tx| {
            if let Some(cb) = &user_change {
                cb(s, path, tx);
            } else {
                store_chg.update(&scope_chg, &k_chg, CascaderUiState::default, |st| {
                    st.path = Some(path);
                });
            }
        });

        let k_mchg = self.key.clone();
        let user_mchange = self.on_change_multiple.take();
        let store_mchg = store.clone();
        let scope_mchg = scope.to_owned();
        let emit_multi: CascaderMultiPathHandler = Rc::new(move |s, paths, tx| {
            if let Some(cb) = &user_mchange {
                cb(s, paths, tx);
            } else {
                store_mchg.update(&scope_mchg, &k_mchg, CascaderUiState::default, |st| {
                    st.multi_paths = Some(paths);
                });
            }
        });

        let search_matches = if is_open && self.show_search && !snap.query.trim().is_empty() {
            flatten_search_matches(
                &nodes,
                &snap.query,
                self.change_on_select,
                self.search_filter.as_ref(),
            )
        } else {
            Vec::new()
        };

        let kb_cfg = Rc::new(CascaderKbConfig {
            key: self.key.clone(),
            nodes: nodes.clone(),
            active_cols_path: active_cols_path.clone(),
            checked_leaves: checked_leaves.clone(),
            search_matches: search_matches.clone(),
            q_nonempty: is_open && self.show_search && !snap.query.trim().is_empty(),
            show_search: self.show_search,
            change_on_select: self.change_on_select,
            is_multi: self.multiple,
            strategy: self.strategy,
            emit_change: emit_change.clone(),
            emit_multi: emit_multi.clone(),
            close_handler: close_handler.clone(),
            toggle_handler: toggle_handler.clone(),
            on_load_data: self.on_load_data.clone(),
            on_search: self.on_search.clone(),
        });

        let trigger = build_cascader_trigger(
            cx,
            CascaderTriggerArgs {
                key: &self.key,
                trigger_key: trigger_key.clone(),
                nodes: &nodes,
                cur_path: &cur_path,
                cur_multi: &cur_multi,
                placeholder,
                size,
                variant: self.variant,
                status: self.status,
                radius,
                width: self.width,
                measured_w,
                disabled: self.disabled,
                allow_clear: self.allow_clear,
                is_open,
                multiple: self.multiple,
                max_tag_count: self.max_tag_count,
                prefix: self.prefix,
                prefix_slot: self.prefix_slot,
                suffix_icon: self.suffix_icon,
                suffix_slot: self.suffix_slot,
                custom_trigger: self.custom_trigger,
                display_render: self.display_render,
                emit_change: emit_change.clone(),
                emit_multi: emit_multi.clone(),
                close_handler: close_handler.clone(),
                toggle_handler,
                key_handler: build_cascader_key_handler(
                    cx,
                    Rc::clone(&kb_cfg),
                    is_open,
                    self.show_search,
                ),
                parts: &self.parts,
            },
        );

        if is_open {
            cx.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", self.key),
                close_handler.clone(),
            ));
            let body_list = if self.show_search && !snap.query.trim().is_empty() {
                render_cascader_search_list(
                    cx,
                    &self.key,
                    &nodes,
                    &search_matches,
                    &snap.query,
                    &checked_leaves,
                    snap.search_cursor,
                    self.multiple,
                    self.strategy,
                    empty_text.clone(),
                    self.not_found_slot.clone(),
                    self.search_render.as_ref(),
                    &self.parts,
                    &emit_change,
                    &emit_multi,
                    &close_handler,
                )
            } else {
                render_cascader_columns(
                    cx,
                    CascaderColumnsArgs {
                        widget_key: &self.key,
                        nodes: &nodes,
                        active_cols_path: &active_cols_path,
                        active_cursor: snap.active_cursor,
                        checked_leaves: &checked_leaves,
                        multiple: self.multiple,
                        change_on_select: self.change_on_select,
                        expand_trigger: self.expand_trigger,
                        strategy: self.strategy,
                        expand_icon: self.expand_icon.as_ref(),
                        expand_slot: self.expand_slot.as_ref(),
                        option_render: self.option_render.as_ref(),
                        in_popup: true,
                        empty_text,
                        not_found_slot: self.not_found_slot,
                        parts: &self.parts,
                        emit_change: &emit_change,
                        emit_multi: &emit_multi,
                        on_load_data: self.on_load_data.as_ref(),
                        close_handler: Some(&close_handler),
                    },
                )
            };

            let popup = render_cascader_popup(
                cx,
                &self.key,
                trigger_key,
                self.placement,
                self.show_search,
                &snap.query,
                search_placeholder,
                build_cascader_key_handler(cx, Rc::clone(&kb_cfg), true, true),
                build_cascader_key_handler(cx, kb_cfg, true, self.show_search),
                self.on_search,
                self.popup_render,
                &self.parts,
                body_list,
                close_handler,
            );
            cx.push_popup(popup);
        }

        self.parts.apply_root(trigger, theme)
    }
}
