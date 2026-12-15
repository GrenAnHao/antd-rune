//! Recursive nested split-pane and tabbed dock workspace container (`SplitWorkspace`).
//!
//! Provides zero-drift [`DragSession`] sash dragging with `Escape` rollback, double-click sash
//! ratio reset via [`El::on_double_press`], min-threshold snap collapse/expand, single-panel
//! maximize/restore, `.frame_motion(Anim::INSTANT)` + dual-axis clipping, and lazy
//! [`DesktopLocale`] tooltips.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Anim, Cursor, Drag, DragHandler, El, LayoutHandler, Orientation, Phase, StateAccess,
    Transition, Tx, TxHandler, col, el, row,
};

use crate::context::UiCtx;
use crate::desktop::dock::layout::{
    DockTabState, SashDragStep, SplitAxis, WorkspaceNode, apply_sash_drag_step,
    effective_split_ratios,
};
use crate::desktop::dock::panel::{BoolActionFn, DockPanel, DockTab, TabActionFn};
use crate::desktop::locale::DesktopLocale;
use crate::icons::{AntIcon, DOWN, LEFT, RIGHT, UP};
use crate::primitives::{DragSession, PartModifiers, Slot};
use crate::store::WidgetStore;
use crate::theme::{AntTheme, DensityProfile};

pub(crate) type WorkspaceChangeFn = Rc<dyn Fn(StateAccess<'_>, WorkspaceNode, &mut Tx)>;
pub(crate) type DynamicTabRenderer = Rc<dyn Fn(&str, &DockTabState, &UiCtx) -> El>;

/// Semantic sub-parts of [`SplitWorkspace`] customizable via [`PartModifiers<SplitWorkspacePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitWorkspacePart {
    Root,
    Pane,
    Sash,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct SplitMetrics {
    available_px: f32,
}

#[derive(Clone, Debug, PartialEq)]
struct SashDragSnapshot {
    step: SashDragStep,
    moved: bool,
}

#[derive(Clone)]
struct ActionEnv {
    store: WidgetStore,
    scope: String,
    store_key: String,
    controlled: bool,
    on_change: Option<WorkspaceChangeFn>,
}

impl ActionEnv {
    fn commit(&self, mut s: StateAccess<'_>, tx: &mut Tx, mutate: impl FnOnce(&mut WorkspaceNode) -> bool) {
        let Some(mut tree) = self.store.get::<WorkspaceNode>(&self.scope, &self.store_key) else {
            tx.live_only();
            return;
        };
        if mutate(&mut tree) {
            tx.instant();
            if !self.controlled {
                self.store.set(&self.scope, &self.store_key, tree.clone());
            }
            if let Some(cb) = &self.on_change {
                cb(s.reborrow(), tree, tx);
            }
        } else {
            tx.live_only();
        }
    }

    fn tree_action(&self, mutate: impl Fn(&mut WorkspaceNode, bool) -> bool + 'static) -> BoolActionFn {
        let env = self.clone();
        Rc::new(move |s, flag, tx| env.commit(s, tx, |tree| mutate(tree, flag)))
    }

    fn tab_action(&self, dock_id: String, mutate: impl Fn(&mut WorkspaceNode, &str, &str) -> bool + 'static) -> TabActionFn {
        let env = self.clone();
        Rc::new(move |s, tab_id, tx| env.commit(s, tx, |tree| mutate(tree, &dock_id, tab_id)))
    }

    fn apply_sash_step(
        &self,
        s: StateAccess<'_>,
        d: &mut Drag,
        tx: &mut Tx,
        session: DragSession,
        step: &SashDragStep,
        split_id: &str,
        sash_index: usize,
    ) {
        let eff = effective_split_ratios(&step.start_ratios, &step.start_collapsed);
        let pair_sum = (eff[sash_index] + eff[sash_index + 1]).max(1e-4);
        let outcome = session.range(0.0, pair_sum).step_delta(d, d.data, step.available_px);
        self.commit(s, tx, |tree| apply_sash_drag_step(tree, split_id, sash_index, step, outcome.value()));
    }

    fn sash_drag_handler(
        &self,
        ws_key: &str,
        split_id: String,
        sash_index: usize,
        axis: SplitAxis,
        fallback_span: f32,
        metrics_key: String,
    ) -> DragHandler {
        let env = self.clone();
        let drag_snap_key = format!("ws:{ws_key}:drag:{split_id}:{sash_index}");
        DragHandler::from_erased(move |s, d: &mut Drag, tx: &mut Tx| {
            let session = if axis.is_horizontal() { DragSession::horizontal() } else { DragSession::vertical() };
            match d.phase {
                Phase::Down => {
                    tx.live_only();
                    let Some(WorkspaceNode::Split { ratios, collapsed, .. }) =
                        env.store.get::<WorkspaceNode>(&env.scope, &env.store_key).and_then(|r| r.find(&split_id).cloned())
                    else {
                        return;
                    };
                    if sash_index + 1 >= ratios.len() {
                        return;
                    }
                    let eff = effective_split_ratios(&ratios, &collapsed);
                    let pair_sum = (eff[sash_index] + eff[sash_index + 1]).max(1e-4);
                    let start_eff_i = eff[sash_index];
                    let avail = env.store.get::<SplitMetrics>(&env.scope, &metrics_key).map_or(fallback_span, |m| m.available_px).max(1.0);
                    let _ = session.range(0.0, pair_sum).step_delta(d, start_eff_i, avail);
                    env.store.set(
                        &env.scope,
                        &drag_snap_key,
                        SashDragSnapshot {
                            step: SashDragStep { start_ratios: ratios, start_collapsed: collapsed, start_eff_i, available_px: avail },
                            moved: false,
                        },
                    );
                }
                Phase::Move => {
                    let Some(mut snap) = env.store.get::<SashDragSnapshot>(&env.scope, &drag_snap_key) else {
                        tx.live_only();
                        return;
                    };
                    let travel = if axis.is_horizontal() { d.dx } else { d.dy };
                    if !snap.moved && travel.abs() < 1.0 {
                        tx.live_only();
                        return;
                    }
                    snap.moved = true;
                    env.store.set(&env.scope, &drag_snap_key, snap.clone());
                    env.apply_sash_step(s, d, tx, session, &snap.step, &split_id, sash_index);
                }
                Phase::Up => {
                    let snap_opt = env.store.get::<SashDragSnapshot>(&env.scope, &drag_snap_key);
                    let _ = env.store.remove::<SashDragSnapshot>(&env.scope, &drag_snap_key);
                    let Some(snap) = snap_opt else {
                        tx.live_only();
                        return;
                    };
                    if d.cancelled() {
                        env.commit(s, tx, |tree| {
                            if let Some(WorkspaceNode::Split { ratios, collapsed, .. }) = tree.find_mut(&split_id) {
                                *ratios = snap.step.start_ratios;
                                *collapsed = snap.step.start_collapsed;
                            }
                            true
                        });
                    } else if snap.moved {
                        env.apply_sash_step(s, d, tx, session, &snap.step, &split_id, sash_index);
                    } else {
                        tx.live_only();
                    }
                }
            }
        })
    }
}

/// Nested recursive horizontal/vertical split & dock workspace container.
///
/// Supports uncontrolled [`WidgetStore`] persistence (`SplitWorkspace::new`) and controlled mode
/// (`SplitWorkspace::controlled`), serializable [`WorkspaceNode`] snapshots, 1:1 [`DragSession`]
/// sash dragging with `Escape` rollback, double-click ratio reset, min-threshold snap collapse,
/// single-panel maximize/restore, and lazy [`DesktopLocale::dock_workspace`] tooltips.
pub struct SplitWorkspace {
    key: String,
    default_layout: WorkspaceNode,
    controlled_layout: Option<WorkspaceNode>,
    registered_tabs: HashMap<String, DockTab>,
    tab_contents: HashMap<String, Slot>,
    render_tab: Option<DynamicTabRenderer>,
    sash_size: Option<f32>,
    fallback_span: f32,
    close_tooltip: Option<String>,
    maximize_tooltip: Option<String>,
    restore_tooltip: Option<String>,
    collapse_tooltip: Option<String>,
    expand_tooltip: Option<String>,
    reset_split_tooltip: Option<String>,
    empty_text: Option<String>,
    on_change: Option<WorkspaceChangeFn>,
    parts: PartModifiers<SplitWorkspacePart>,
}

impl SplitWorkspace {
    /// Creates an uncontrolled [`SplitWorkspace`] initialized from `default_layout`.
    pub fn new(key: impl Into<String>, mut default_layout: WorkspaceNode) -> Self {
        default_layout.normalize();
        Self {
            key: key.into(),
            default_layout,
            controlled_layout: None,
            registered_tabs: HashMap::new(),
            tab_contents: HashMap::new(),
            render_tab: None,
            sash_size: None,
            fallback_span: 800.0,
            close_tooltip: None,
            maximize_tooltip: None,
            restore_tooltip: None,
            collapse_tooltip: None,
            expand_tooltip: None,
            reset_split_tooltip: None,
            empty_text: None,
            on_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a controlled [`SplitWorkspace`] driven authoritatively by `layout`.
    pub fn controlled(key: impl Into<String>, mut layout: WorkspaceNode) -> Self {
        layout.normalize();
        Self { default_layout: layout.clone(), controlled_layout: Some(layout), ..Self::new(key, WorkspaceNode::dock("empty", Vec::new())) }
    }

    /// Reads the live uncontrolled [`WorkspaceNode`] snapshot for `key` from `cx.store()`.
    pub fn layout_in_store(cx: &UiCtx, key: &str) -> Option<WorkspaceNode> {
        cx.store().get::<WorkspaceNode>(cx.scope(), Self::store_key_for(key))
    }

    /// Writes a [`WorkspaceNode`] snapshot for `key` directly into `cx.store()`.
    pub fn set_layout_in_store(cx: &UiCtx, key: &str, mut layout: WorkspaceNode) {
        layout.normalize();
        cx.store().set(cx.scope(), Self::store_key_for(key), layout);
    }

    /// Serializes the stored [`WorkspaceNode`] snapshot for `key` to JSON if present.
    pub fn to_json_in_store(cx: &UiCtx, key: &str) -> Option<Result<String, serde_json::Error>> {
        Self::layout_in_store(cx, key).map(|node| node.to_json())
    }

    /// Restores a JSON snapshot for `key` into `cx.store()`, returning the normalized tree.
    pub fn from_json_in_store(cx: &UiCtx, key: &str, json: &str) -> Result<WorkspaceNode, serde_json::Error> {
        let layout = WorkspaceNode::from_json(json)?;
        Self::set_layout_in_store(cx, key, layout.clone());
        Ok(layout)
    }

    fn store_key_for(key: &str) -> String { format!("ws:{key}:layout") }

    /// Registers a full [`DockTab`] (rich title [`Slot`], icon, content [`Slot`]) by `tab.id`.
    pub fn register_tab(mut self, tab: DockTab) -> Self { self.registered_tabs.insert(tab.id.clone(), tab); self }

    /// Registers multiple [`DockTab`] definitions keyed by `tab.id`.
    pub fn register_tabs(mut self, tabs: impl IntoIterator<Item = DockTab>) -> Self {
        for tab in tabs {
            self.registered_tabs.insert(tab.id.clone(), tab);
        }
        self
    }

    /// Associates rich [`Slot`] content with `tab_id` while keeping titles/closable state in [`WorkspaceNode`].
    pub fn tab_content(mut self, tab_id: impl Into<String>, content: impl Into<Slot>) -> Self {
        self.tab_contents.insert(tab_id.into(), content.into());
        self
    }

    /// Supplies a fallback dynamic content builder `(dock_id, &DockTabState, &UiCtx) -> El`.
    pub fn render_tab(mut self, f: impl Fn(&str, &DockTabState, &UiCtx) -> El + 'static) -> Self {
        self.render_tab = Some(Rc::new(f));
        self
    }

    /// Overrides the split sash thickness in logical points.
    pub fn sash_size(mut self, px: f32) -> Self {
        if px.is_finite() && px >= 2.0 { self.sash_size = Some(px); }
        self
    }

    /// Fallback axis span in logical points used only if a drag occurs before layout measurement.
    pub fn fallback_span(mut self, px: f32) -> Self {
        if px.is_finite() && px > 0.0 { self.fallback_span = px; }
        self
    }

    /// Overrides the localized sash reset tooltip (`DesktopLocale::dock_workspace.reset_split`).
    pub fn reset_split_tooltip(mut self, tip: impl Into<String>) -> Self { self.reset_split_tooltip = Some(tip.into()); self }

    /// Overrides the localized tab close tooltip (`DesktopLocale::dock_workspace.close_tab`).
    pub fn close_tooltip(mut self, tip: impl Into<String>) -> Self { self.close_tooltip = Some(tip.into()); self }

    /// Overrides the localized maximize tooltip (`DesktopLocale::dock_workspace.maximize_panel`).
    pub fn maximize_tooltip(mut self, tip: impl Into<String>) -> Self { self.maximize_tooltip = Some(tip.into()); self }

    /// Overrides the localized restore tooltip (`DesktopLocale::dock_workspace.restore_panel`).
    pub fn restore_tooltip(mut self, tip: impl Into<String>) -> Self { self.restore_tooltip = Some(tip.into()); self }

    /// Overrides the localized collapse tooltip (`DesktopLocale::dock_workspace.collapse_panel`).
    pub fn collapse_tooltip(mut self, tip: impl Into<String>) -> Self { self.collapse_tooltip = Some(tip.into()); self }

    /// Overrides the localized expand tooltip (`DesktopLocale::dock_workspace.expand_panel`).
    pub fn expand_tooltip(mut self, tip: impl Into<String>) -> Self { self.expand_tooltip = Some(tip.into()); self }

    /// Overrides the localized empty-panel text (`DesktopLocale::dock_workspace.empty_panel`).
    pub fn empty_text(mut self, text: impl Into<String>) -> Self { self.empty_text = Some(text.into()); self }

    /// Callback invoked whenever ratios, collapsed states, tabs, or maximize flags change.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, WorkspaceNode, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, next, tx| f(s.downcast::<S>(), next, tx)));
        self
    }

    /// State-erased variant of [`Self::on_change`].
    pub fn on_change_erased(mut self, f: WorkspaceChangeFn) -> Self { self.on_change = Some(f); self }

    /// Attaches a [`PartModifiers<SplitWorkspacePart>`] set.
    pub fn parts(mut self, parts: PartModifiers<SplitWorkspacePart>) -> Self { self.parts.extend_from(parts); self }

    /// Appends a modifier targeting the workspace root element.
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self { self.parts.push_root(f); self }

    /// Appends a modifier targeting a specific [`SplitWorkspacePart`].
    pub fn map_part(mut self, part: SplitWorkspacePart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    fn resolve_sash_size(&self, theme: &AntTheme) -> f32 {
        self.sash_size.unwrap_or(match theme.density {
            DensityProfile::Standard | DensityProfile::Compact => 6.0,
            DensityProfile::DesktopCompact | DensityProfile::IdeDense => 5.0,
        })
    }

    /// Builds the [`SplitWorkspace`] element tree within `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let env = ActionEnv {
            store: cx.store().clone(),
            scope: cx.scope().to_owned(),
            store_key: Self::store_key_for(&self.key),
            controlled: self.controlled_layout.is_some(),
            on_change: self.on_change.clone(),
        };
        let layout = env.store.resolve_state(&env.scope, &env.store_key, self.controlled_layout.as_ref(), || {
            self.default_layout.clone()
        });
        let target = layout.find_maximized_dock().unwrap_or(&layout);
        let body = self.build_node(cx, target, None, false, None, &env);

        let root = instant_clip(col(), format!("ws-{}", self.key))
            .w_full().h_full().fill(theme.color_bg_layout).child(body);
        let root = self.parts.apply_part(SplitWorkspacePart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }

    fn build_node(
        &self,
        cx: &UiCtx,
        node: &WorkspaceNode,
        parent_split: Option<(&str, usize, SplitAxis)>,
        collapsible_in_parent: bool,
        collapsed_in_parent: Option<bool>,
        env: &ActionEnv,
    ) -> El {
        match node {
            WorkspaceNode::Dock { id, tabs, active_tab, maximized } => {
                self.build_dock_pane(cx, id, tabs, active_tab, *maximized, parent_split, collapsible_in_parent, collapsed_in_parent, env)
            }
            WorkspaceNode::Split { id, axis, ratios, min_sizes, collapsible, collapsed, children, .. } => {
                let _ = min_sizes;
                self.build_split_node(cx, id, *axis, ratios, collapsible, collapsed, children, env)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_dock_pane(
        &self,
        cx: &UiCtx,
        dock_id: &str,
        tabs: &[DockTabState],
        active_tab: &str,
        maximized: bool,
        parent_split: Option<(&str, usize, SplitAxis)>,
        collapsible_in_parent: bool,
        collapsed_in_parent: Option<bool>,
        env: &ActionEnv,
    ) -> El {
        let dock_tabs: Vec<DockTab> = tabs.iter().map(|st| self.resolve_dock_tab(dock_id, st)).collect();
        let mut panel = DockPanel::new(format!("{}/{}", self.key, dock_id))
            .tabs(dock_tabs)
            .active_tab(active_tab.to_owned())
            .maximized(maximized)
            .collapse_body_inline(false);

        if let Some(tip) = &self.close_tooltip { panel = panel.close_tooltip(tip.clone()); }
        if let Some(tip) = &self.maximize_tooltip { panel = panel.maximize_tooltip(tip.clone()); }
        if let Some(tip) = &self.restore_tooltip { panel = panel.restore_tooltip(tip.clone()); }
        if let Some(tip) = &self.collapse_tooltip { panel = panel.collapse_tooltip(tip.clone()); }
        if let Some(tip) = &self.expand_tooltip { panel = panel.expand_tooltip(tip.clone()); }
        if let Some(txt) = &self.empty_text { panel = panel.empty_text(txt.clone()); }

        if let Some((split_id, pane_idx, axis)) = parent_split
            && collapsible_in_parent
            && !maximized
        {
            let sid = split_id.to_owned();
            panel = panel
                .collapsible(true)
                .collapsed(collapsed_in_parent.unwrap_or(false))
                .collapse_axis(axis)
                .on_collapse_change_erased(env.tree_action(move |tree, want| tree.set_collapsed(&sid, pane_idx, want)));
        }

        let did = dock_id.to_owned();
        panel
            .on_tab_change_erased(env.tab_action(did.clone(), |tree, d_id, t_id| tree.select_tab(d_id, t_id)))
            .on_tab_close_erased(env.tab_action(did.clone(), |tree, d_id, t_id| tree.close_tab(d_id, t_id)))
            .on_maximize_change_erased(env.tree_action(move |tree, want_max| tree.set_maximized(&did, want_max)))
            .build(cx)
    }

    fn resolve_dock_tab(&self, dock_id: &str, state: &DockTabState) -> DockTab {
        if let Some(reg) = self.registered_tabs.get(&state.id) {
            let mut tab = reg.clone();
            tab.closable = state.closable;
            return tab;
        }
        let content = if let Some(slot) = self.tab_contents.get(&state.id) {
            slot.clone()
        } else if let Some(renderer) = &self.render_tab {
            let renderer = Rc::clone(renderer);
            let (did, st_clone) = (dock_id.to_owned(), state.clone());
            Slot::render(move |ctx| renderer(&did, &st_clone, ctx))
        } else {
            Slot::text(state.title.clone())
        };
        DockTab::new(state.id.clone(), state.title.clone(), content).closable(state.closable)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_split_node(
        &self,
        cx: &UiCtx,
        split_id: &str,
        axis: SplitAxis,
        ratios: &[f32],
        collapsible: &[bool],
        collapsed: &[bool],
        children: &[WorkspaceNode],
        env: &ActionEnv,
    ) -> El {
        let theme = cx.theme();
        let eff = effective_split_ratios(ratios, collapsed);
        let sash_px = self.resolve_sash_size(theme);
        let total_sash_px = children.len().saturating_sub(1) as f32 * sash_px;

        let split_key = format!("ws-{}/split/{}", self.key, split_id);
        let metrics_key = format!("ws:{}:metrics:{}", self.key, split_id);
        // Touch metrics entry so epoch GC keeps it alive while mounted.
        let _ = env.store.get::<SplitMetrics>(&env.scope, &metrics_key);

        let mut container = instant_clip(if axis.is_horizontal() { row() } else { col() }, split_key.clone())
            .w_full()
            .h_full()
            .on_layout_handler(LayoutHandler::from_erased({
                let (m_store, m_scope, m_key) = (env.store.clone(), env.scope.clone(), metrics_key.clone());
                move |_, rect, tx| {
                    let span = if axis.is_horizontal() { rect[2] } else { rect[3] };
                    m_store.set(&m_scope, &m_key, SplitMetrics { available_px: (span - total_sash_px).max(1.0) });
                    tx.live_only();
                }
            }));

        for (i, child) in children.iter().enumerate() {
            if i > 0 {
                container = container.child(self.build_sash(
                    cx, split_id, &split_key, i - 1, axis, sash_px, collapsible, collapsed, &metrics_key, env,
                ));
            }

            let is_col = collapsed.get(i).copied().unwrap_or(false);
            let is_collapsible = collapsible.get(i).copied().unwrap_or(false);
            let ratio = eff.get(i).copied().unwrap_or(0.0);
            let child_el = self.build_node(cx, child, Some((split_id, i, axis)), is_collapsible, Some(is_col), env);

            let inner = instant_clip(col(), format!("{split_key}/pane-inner/{i}")).w_full().h_full().child(child_el);
            let pane = instant_clip(col(), format!("{split_key}/pane/{i}")).child(inner);
            let pane = if axis.is_horizontal() { pane.h_full() } else { pane.w_full() };
            let pane = if is_col {
                if axis.is_horizontal() { pane.w(0.0) } else { pane.h(0.0) }
                    .grow(0.0).flex_basis(0.0).opacity(0.0).inert().a11y_hidden()
            } else {
                pane.grow(ratio.max(1e-4)).flex_basis(0.0)
            };

            container = container.child(self.parts.apply_part(SplitWorkspacePart::Pane, pane, theme));
        }

        container
    }

    #[allow(clippy::too_many_arguments)]
    fn build_sash(
        &self,
        cx: &UiCtx,
        split_id: &str,
        split_key: &str,
        sash_index: usize,
        axis: SplitAxis,
        sash_px: f32,
        collapsible: &[bool],
        collapsed: &[bool],
        metrics_key: &str,
        env: &ActionEnv,
    ) -> El {
        let theme = cx.theme();
        let loc = &cx.locale_ext::<DesktopLocale>().dock_workspace;
        let reset_tip = self.reset_split_tooltip.as_deref().unwrap_or(&loc.reset_split);
        let collapse_tip = self.collapse_tooltip.as_deref().unwrap_or(&loc.collapse_panel);
        let expand_tip = self.expand_tooltip.as_deref().unwrap_or(&loc.expand_panel);

        let drag_handler = env.sash_drag_handler(
            &self.key, split_id.to_owned(), sash_index, axis, self.fallback_span, metrics_key.to_owned(),
        );
        let sid = split_id.to_owned();
        let double_handler = env.tree_action(move |tree, _| tree.reset_split(&sid, sash_index));
        let double_tx = TxHandler::from_erased(move |s, tx| double_handler(s, true, tx));

        let (cursor, orientation, line_el, grip_el) = if axis.is_horizontal() {
            (
                Cursor::ResizeEw, Orientation::Vertical,
                row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(el().w(1.0).h_full().fill(theme.color_split)),
                el().w(2.0).h(24.0).radius(1.0).fill(theme.color_text_quaternary).group_fill(theme.primary.base),
            )
        } else {
            (
                Cursor::ResizeNs, Orientation::Horizontal,
                col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(el().w_full().h(1.0).fill(theme.color_split)),
                el().w(24.0).h(2.0).radius(1.0).fill(theme.color_text_quaternary).group_fill(theme.primary.base),
            )
        };

        let mut sash = if axis.is_horizontal() { col().w(sash_px).h_full() } else { row().w_full().h(sash_px) }
            .key(format!("{split_key}/sash/{sash_index}"))
            .shrink_by(0.0).center().role("separator").orientation(orientation)
            .label(reset_tip.to_owned()).help(reset_tip.to_owned())
            .cursor(cursor).fill(theme.color_bg_layout)
            .hover_group_pointer().hover_fill(theme.primary.bg_hover).press_fill(theme.primary.bg)
            .frame_motion(Anim::INSTANT).transition(Transition::none())
            .on_drag_handler(drag_handler).on_double_press(double_tx)
            .child(line_el).child(grip_el);

        for (pane_index, is_start) in [(sash_index, true), (sash_index + 1, false)] {
            if collapsible.get(pane_index).copied().unwrap_or(false) {
                let is_col = collapsed.get(pane_index).copied().unwrap_or(false);
                sash = sash.child(build_sash_toggle_btn(
                    cx, split_id, split_key, sash_index, pane_index, is_start, axis, is_col, collapse_tip, expand_tip, env,
                ));
            }
        }

        self.parts.apply_part(SplitWorkspacePart::Sash, sash, theme)
    }
}

fn instant_clip(base: El, key: String) -> El {
    base.key(key).min_w(0.0).min_h(0.0).clip_soft(0.0).frame_motion(Anim::INSTANT).transition(Transition::none())
}

#[allow(clippy::too_many_arguments)]
fn build_sash_toggle_btn(
    cx: &UiCtx,
    split_id: &str,
    split_key: &str,
    sash_index: usize,
    pane_index: usize,
    is_start_side: bool,
    axis: SplitAxis,
    is_collapsed: bool,
    collapse_tip: &str,
    expand_tip: &str,
    env: &ActionEnv,
) -> El {
    let theme = cx.theme();
    let tip = if is_collapsed { expand_tip } else { collapse_tip };
    let icon_ref = match (axis, is_start_side, is_collapsed) {
        (SplitAxis::Horizontal, true, true) | (SplitAxis::Horizontal, false, false) => &RIGHT,
        (SplitAxis::Horizontal, true, false) | (SplitAxis::Horizontal, false, true) => &LEFT,
        (SplitAxis::Vertical, true, true) | (SplitAxis::Vertical, false, false) => &DOWN,
        (SplitAxis::Vertical, true, false) | (SplitAxis::Vertical, false, true) => &UP,
    };

    let sid = split_id.to_owned();
    let handler = env.tree_action(move |tree, _| tree.toggle_collapse(&sid, pane_index));
    let offset = if is_collapsed { 0.0 } else { -4.0 };
    let (w, h, top, right, bottom, left) = match (axis, is_start_side) {
        (SplitAxis::Horizontal, true) => (14.0, 22.0, Some(6.0), None, None, Some(offset)),
        (SplitAxis::Horizontal, false) => (14.0, 22.0, None, Some(offset), Some(6.0), None),
        (SplitAxis::Vertical, true) => (22.0, 14.0, Some(offset), None, None, Some(6.0)),
        (SplitAxis::Vertical, false) => (22.0, 14.0, None, Some(6.0), Some(offset), None),
    };
    let (fill, border_c, icon_c) = if is_collapsed {
        (theme.primary.bg, theme.primary.border, theme.primary.base)
    } else {
        (theme.color_bg_elevated, theme.color_border, theme.color_text_secondary)
    };

    el().key(format!("{split_key}/sash/{sash_index}/toggle-{pane_index}"))
        .pin(top, right, bottom, left).size(w, h).center()
        .fill(fill).border(1.0, border_c).border_layout().radius(theme.border_radius_xs)
        .hover_group_pointer().hover_fill(theme.primary.bg_hover).press_fill(theme.primary.bg)
        .cursor(Cursor::Pointer).focusable(true).keyboard_focus_only().press_on_return()
        .focus_ring(2.0, 0.0, theme.primary.border)
        .help(tip.to_owned()).label(tip.to_owned())
        .on_press(TxHandler::from_erased(move |s, tx| handler(s, true, tx)))
        .child(AntIcon::new(icon_ref).size(10.0).color(icon_c).group_color(theme.primary.base).build(cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::AntLocale;
    use crate::testing::RuneTestHarness;
    use crate::theme::{DensityProfile, ThemeAlgorithm, ThemeConfig};
    use rune::text;

    fn demo_layout() -> WorkspaceNode {
        WorkspaceNode::split(
            "root",
            SplitAxis::Horizontal,
            vec![
                WorkspaceNode::dock("sidebar", vec![DockTabState::new("explorer", "Explorer"), DockTabState::new("outline", "Outline")]),
                WorkspaceNode::split(
                    "right",
                    SplitAxis::Vertical,
                    vec![
                        WorkspaceNode::dock("editor", vec![DockTabState::new("main_rs", "main.rs").closable(false), DockTabState::new("lib_rs", "lib.rs")]),
                        WorkspaceNode::dock("bottom", vec![DockTabState::new("terminal", "Terminal"), DockTabState::new("output", "Output")]),
                    ],
                ).with_ratios(vec![0.65, 0.35]),
            ],
        ).with_ratios(vec![0.30, 0.70]).with_min_sizes(vec![120.0, 240.0]).with_collapsible(vec![true, false])
    }

    fn build_demo_ws(ws: SplitWorkspace) -> SplitWorkspace {
        ws.tab_content("explorer", "Files tree")
            .tab_content("outline", "Symbols outline")
            .tab_content("main_rs", Slot::render(|cx| text("fn main() {}").color(cx.theme().color_text).key("main-code")))
            .tab_content("lib_rs", "pub mod desktop;")
            .tab_content("terminal", "$ cargo test")
            .tab_content("output", "Build succeeded")
    }

    fn double_click_key<S: 'static>(h: &mut RuneTestHarness<S>, key: &str) {
        let (x, y) = crate::testing::drivers::key_center(h.runtime(), key);
        let rt = h.runtime_mut();
        rt.pointer_move(x, y); let _ = rt.frame(0.016);
        rt.pointer_down(x, y); let _ = rt.frame(0.016);
        rt.pointer_up(x, y); let _ = rt.frame(0.05);
        rt.pointer_down(x, y); let _ = rt.frame(0.016);
        rt.pointer_up(x, y); let _ = rt.frame(0.016);
    }

    #[test]
    fn double_click_sash_resets_ratios_to_default_and_escape_cancels_drag() {
        let mut h = RuneTestHarness::new(
            demo_layout(),
            |layout, ui| {
                build_demo_ws(SplitWorkspace::controlled("ide", layout.clone()).on_change(|s: &mut WorkspaceNode, next, _| *s = next)).build(ui)
            },
            (1005.0, 600.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        let p0_init = h.presented("ws-ide/split/root/pane/0").unwrap().0[2];
        let p1_init = h.presented("ws-ide/split/root/pane/1").unwrap().0[2];
        assert!((p0_init / (p0_init + p1_init) - 0.30).abs() < 0.01);

        // Drag sash right by ~180px (~48% : 52%)
        h.drag_key("ws-ide/split/root/sash/0", (180.0, 0.0), 6);
        let p0_drag = h.presented("ws-ide/split/root/pane/0").unwrap().0[2];
        let p1_drag = h.presented("ws-ide/split/root/pane/1").unwrap().0[2];
        assert!((p0_drag / (p0_drag + p1_drag) - 0.48).abs() < 0.015);

        // Escape mid-drag cancels cleanly back to 48% : 52%.
        h.drag_and_cancel_with_escape("ws-ide/split/root/sash/0", (-150.0, 0.0), 4);
        let p0_after_esc = h.presented("ws-ide/split/root/pane/0").unwrap().0[2];
        assert!((p0_after_esc - p0_drag).abs() < 1.0);

        // Double-click sash resets back to exact 30% : 70%, then returns to 0-FPS idle.
        double_click_key(&mut h, "ws-ide/split/root/sash/0");
        let p0_reset = h.presented("ws-ide/split/root/pane/0").unwrap().0[2];
        let p1_reset = h.presented("ws-ide/split/root/pane/1").unwrap().0[2];
        assert!((p0_reset / (p0_reset + p1_reset) - 0.30).abs() < 0.005);

        h.runtime_mut().pointer_leave();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn snap_collapse_clips_both_axes_and_restore_recovers_width() {
        let mut h = RuneTestHarness::new(
            demo_layout(),
            |layout, ui| {
                build_demo_ws(SplitWorkspace::controlled("snap", layout.clone()).on_change(|s: &mut WorkspaceNode, next, _| *s = next)).build(ui)
            },
            (1006.0, 600.0),
        );

        let p0_before = h.presented("ws-snap/split/root/pane/0").unwrap().0[2];
        assert!(p0_before > 280.0);

        // Drag left below snap threshold (< 60px from 300px => -260px) -> snaps collapsed to 0px.
        h.drag_key("ws-snap/split/root/sash/0", (-260.0, 0.0), 6);
        let pane0 = h.presented("ws-snap/split/root/pane/0").unwrap();
        assert!(pane0.0[2] <= 0.5, "expected collapsed width 0, got {}", pane0.0[2]);
        assert_eq!(pane0.1, 0.0);

        // Inner content must be strictly clipped on both axes (visible area = 0).
        let inner_vis = h.elements().into_iter().find(|e| e.key.as_deref() == Some("dock-panel-snap/sidebar/body")).map(|e| e.visible).unwrap();
        assert!(inner_vis[2] <= 0.5 || inner_vis[3] <= 0.5);

        // Click expand toggle button on sash -> restores exact pre-collapse width!
        h.click_key("ws-snap/split/root/sash/0/toggle-0");
        h.assert_no_sticky_mouse_focus();
        let p0_restored = h.presented("ws-snap/split/root/pane/0").unwrap().0[2];
        assert!((p0_restored - p0_before).abs() < 1.0);

        // Collapse again via drag, then drag collapsed sash outward to restore.
        h.drag_key("ws-snap/split/root/sash/0", (-260.0, 0.0), 6);
        assert!(h.presented("ws-snap/split/root/pane/0").unwrap().0[2] <= 0.5);
        h.drag_key("ws-snap/split/root/sash/0", (180.0, 0.0), 5);
        assert!(h.presented("ws-snap/split/root/pane/0").unwrap().0[2] >= 120.0);
    }

    #[test]
    fn tab_switch_close_maximize_json_roundtrip_and_locale_zero_fps_idle() {
        let mut h = RuneTestHarness::with_config(
            (),
            |_, ui| build_demo_ws(SplitWorkspace::new("uncontrolled", demo_layout())).build(ui),
            (1000.0, 620.0),
            ThemeConfig { algorithms: vec![ThemeAlgorithm::Dark], density: Some(DensityProfile::IdeDense), ..ThemeConfig::default() },
            AntLocale::zh_cn(),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        let tip_of = |harness: &RuneTestHarness<()>, key: &str| -> Option<String> {
            harness.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).and_then(|e| e.help)
        };
        assert_eq!(tip_of(&h, "ws-uncontrolled/split/root/sash/0").as_deref(), Some("重置拆分比例"));
        assert_eq!(tip_of(&h, "dock-panel-uncontrolled/bottom/maximize").as_deref(), Some("最大化面板"));
        assert_eq!(tip_of(&h, "dock-panel-uncontrolled/bottom/tab-close/terminal").as_deref(), Some("关闭"));

        // Switch tab and close a tab in bottom dock.
        h.click_key("dock-panel-uncontrolled/bottom/tab/output");
        assert!(h.find("dock-panel-uncontrolled/bottom/content/output").is_some());
        h.click_key("dock-panel-uncontrolled/bottom/tab-close/terminal");
        assert!(h.find("dock-panel-uncontrolled/bottom/tab/terminal").is_none());

        // Maximize bottom dock -> fills workspace; tooltip flips to "还原面板".
        h.click_key("dock-panel-uncontrolled/bottom/maximize");
        assert!(h.find("ws-uncontrolled/split/root").is_none());
        assert_eq!(tip_of(&h, "dock-panel-uncontrolled/bottom/maximize").as_deref(), Some("还原面板"));
        let max_rect = h.presented("dock-panel-uncontrolled/bottom").unwrap().0;
        assert!(max_rect[2] > 990.0 && max_rect[3] > 610.0);

        // Restore -> split layout returns; verify JSON snapshot export & re-import.
        h.click_key("dock-panel-uncontrolled/bottom/maximize");
        assert!(h.find("ws-uncontrolled/split/root").is_some());

        let exported_json = h.store().get::<WorkspaceNode>("", "ws:uncontrolled:layout").unwrap().to_json().unwrap();
        let imported = WorkspaceNode::from_json(&exported_json).unwrap();
        if let Some(WorkspaceNode::Dock { tabs, active_tab, .. }) = imported.find("bottom") {
            assert_eq!(tabs.len(), 1);
            assert_eq!(active_tab, "output");
        } else {
            panic!("expected bottom dock in snapshot");
        }

        // Switch to en-US and verify English tooltips + 0-FPS idle.
        h.set_locale(AntLocale::en_us());
        assert_eq!(tip_of(&h, "ws-uncontrolled/split/root/sash/0").as_deref(), Some("Reset Split Ratio"));
        assert_eq!(tip_of(&h, "dock-panel-uncontrolled/bottom/maximize").as_deref(), Some("Maximize Panel"));
        h.assert_no_sticky_mouse_focus();
        h.assert_no_duplicate_keys();

        h.runtime_mut().pointer_leave();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }
}
