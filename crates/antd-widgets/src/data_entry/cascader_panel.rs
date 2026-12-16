//! Standalone inline `CascaderPanel` rendering multi-column cascader menus directly in layout.

use std::rc::Rc;

use rune::{El, Tx, el};

use super::cascader_parts::{
    CascaderCheckedStrategy, CascaderExpandTrigger, CascaderFieldNames, CascaderLoadDataHandler,
    CascaderMultiPathHandler, CascaderNode, CascaderOptionRender, CascaderPart,
    CascaderPathHandler, CascaderUiState, apply_field_names, expand_paths_to_leaves,
};
use super::cascader_popup::{CascaderColumnsArgs, render_cascader_columns};
use crate::context::UiCtx;
use crate::primitives::{IconSource, PartModifiers, Slot};

/// Inline `CascaderPanel` supporting single, `multiple`, `change_on_select`, `hover` expand,
/// `ShowParent`/`ShowChild` strategies, lazy `on_load_data`, `field_names`, and `CascaderPart`.
pub struct CascaderPanel {
    key: String,
    nodes: Vec<CascaderNode>,
    path: Vec<String>,
    values: Vec<Vec<String>>,
    multiple: bool,
    change_on_select: bool,
    expand_trigger: CascaderExpandTrigger,
    strategy: CascaderCheckedStrategy,
    field_names: Option<CascaderFieldNames>,
    disabled: bool,
    not_found_content: Option<String>,
    not_found_slot: Option<Slot>,
    expand_icon: Option<IconSource>,
    expand_slot: Option<Slot>,
    option_render: Option<CascaderOptionRender>,
    parts: PartModifiers<CascaderPart>,
    on_change: Option<CascaderPathHandler>,
    on_change_multiple: Option<CascaderMultiPathHandler>,
    on_load_data: Option<CascaderLoadDataHandler>,
}

impl CascaderPanel {
    pub fn new(key: impl Into<String>, nodes: Vec<CascaderNode>) -> Self {
        Self {
            key: key.into(),
            nodes,
            path: Vec::new(),
            values: Vec::new(),
            multiple: false,
            change_on_select: false,
            expand_trigger: CascaderExpandTrigger::Click,
            strategy: CascaderCheckedStrategy::ShowChild,
            field_names: None,
            disabled: false,
            not_found_content: None,
            not_found_slot: None,
            expand_icon: None,
            expand_slot: None,
            option_render: None,
            parts: PartModifiers::new(),
            on_change: None,
            on_change_multiple: None,
            on_load_data: None,
        }
    }

    pub fn path(mut self, path: Vec<String>) -> Self { self.path = path; self }
    pub fn values(mut self, paths: Vec<Vec<String>>) -> Self { self.values = paths; self.multiple = true; self }
    pub fn multiple(mut self, multiple: bool) -> Self { self.multiple = multiple; self }
    pub fn change_on_select(mut self, enabled: bool) -> Self { self.change_on_select = enabled; self }
    pub fn expand_trigger(mut self, trigger: CascaderExpandTrigger) -> Self { self.expand_trigger = trigger; self }
    pub fn show_checked_strategy(mut self, strategy: CascaderCheckedStrategy) -> Self { self.strategy = strategy; self }
    pub fn field_names(mut self, names: CascaderFieldNames) -> Self { self.field_names = Some(names); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn not_found_content(mut self, msg: impl Into<String>) -> Self { self.not_found_content = Some(msg.into()); self }
    pub fn not_found_slot(mut self, slot: impl Into<Slot>) -> Self { self.not_found_slot = Some(slot.into()); self }
    pub fn expand_icon(mut self, icon: impl Into<IconSource>) -> Self { self.expand_icon = Some(icon.into()); self }
    pub fn expand_slot(mut self, slot: impl Into<Slot>) -> Self { self.expand_slot = Some(slot.into()); self }
    pub fn option_render(mut self, f: impl Fn(&UiCtx, &CascaderNode) -> El + 'static) -> Self {
        self.option_render = Some(Rc::new(f));
        self
    }
    pub fn parts(mut self, parts: PartModifiers<CascaderPart>) -> Self { self.parts.extend_from(parts); self }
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
        self.disabled = self.disabled || cx.field_disabled();
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let raw_nodes = apply_field_names(&self.nodes, self.field_names.as_ref());
        let nodes: Vec<CascaderNode> = if self.disabled {
            fn mark_dis(items: &[CascaderNode]) -> Vec<CascaderNode> {
                items
                    .iter()
                    .map(|n| CascaderNode {
                        disabled: true,
                        children: mark_dis(&n.children),
                        ..n.clone()
                    })
                    .collect()
            }
            mark_dis(&raw_nodes)
        } else {
            raw_nodes
        };

        let empty_text = self
            .not_found_content
            .unwrap_or_else(|| cx.locale().select.not_found.clone());
        let snap = store
            .get::<CascaderUiState>(scope, &self.key)
            .unwrap_or_default();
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

        let k_chg = self.key.clone();
        let user_change = self.on_change;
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
        let user_mchange = self.on_change_multiple;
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

        let cols = render_cascader_columns(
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
                in_popup: false,
                empty_text,
                not_found_slot: self.not_found_slot,
                parts: &self.parts,
                emit_change: &emit_change,
                emit_multi: &emit_multi,
                on_load_data: self.on_load_data.as_ref(),
                close_handler: None,
            },
        );

        let panel = el()
            .key(format!("{}/panel", self.key))
            .w_fit()
            .radius(theme.border_radius_lg)
            .fill(if self.disabled {
                theme.color_bg_container_disabled
            } else {
                theme.color_bg_container
            })
            .border(1.0, theme.color_border_secondary)
            .border_layout()
            .child(cols);
        let panel = self.parts.apply_part(CascaderPart::Panel, panel, theme);
        self.parts.apply_root(panel, theme)
    }
}
