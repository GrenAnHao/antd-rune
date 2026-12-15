//! Tabbed tool panel container (`DockPanel` / `DockTab`) with localized tooltips,
//! closable tabs, collapse toggle, single-panel maximize/restore, and zero-bounce clipping.

use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, El, Orientation, StateAccess, Transition, Tx, TxHandler, col, el, row,
    text,
};

use antd_primitives::context::UiCtx;
use antd_primitives::icons::{
    AntIcon, CLOSE, DOWN, FULLSCREEN, FULLSCREEN_EXIT, LEFT, MENU_FOLD, MENU_UNFOLD, RIGHT, UP,
};
use antd_primitives::primitives::{IconSource, PartModifiers, Slot};
use antd_primitives::store::WidgetStore;
use antd_tokens::theme::AntTheme;

use crate::dock::layout::SplitAxis;
use crate::locale::DesktopLocale;

pub(crate) type TabActionFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
pub(crate) type BoolActionFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

/// Descriptor for a single tab inside a [`DockPanel`].
#[derive(Clone)]
pub struct DockTab {
    pub id: String,
    pub title: Slot,
    pub icon: Option<IconSource>,
    pub closable: bool,
    pub disabled: bool,
    pub content: Slot,
}

impl DockTab {
    /// Creates a new closable tab with `id`, rich `title` [`Slot`], and `content` [`Slot`].
    pub fn new(id: impl Into<String>, title: impl Into<Slot>, content: impl Into<Slot>) -> Self {
        Self { id: id.into(), title: title.into(), icon: None, closable: true, disabled: false, content: content.into() }
    }

    /// Attaches a leading icon to the tab pill.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.icon = Some(icon.into()); self }

    /// Controls whether the tab renders a close button (default `true`).
    pub fn closable(mut self, closable: bool) -> Self { self.closable = closable; self }

    /// Disables tab selection and closing when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
}

/// Semantic sub-parts of [`DockPanel`] customizable via [`PartModifiers<DockPanelPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DockPanelPart {
    Root,
    Header,
    TabBar,
    Tab,
    Body,
    Empty,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DockPanelStoreState {
    closed_tabs: Vec<String>,
    active_tab: String,
    maximized: bool,
    collapsed: bool,
}

/// Desktop tool-window container hosting switchable, closable tabs alongside collapse and
/// maximize/restore header actions.
///
/// Action tooltips and empty-state copy resolve lazily from [`DesktopLocale::dock_workspace`]
/// via [`UiCtx::locale_ext`] unless explicitly overridden on the builder.
pub struct DockPanel {
    id: String,
    tabs: Vec<DockTab>,
    active_tab: Option<String>,
    default_active_tab: Option<String>,
    maximized: Option<bool>,
    default_maximized: bool,
    collapsed: Option<bool>,
    default_collapsed: bool,
    collapsible: bool,
    maximizable: bool,
    collapse_body_inline: bool,
    collapse_axis: Option<SplitAxis>,
    header_extra: Option<Slot>,
    close_tooltip: Option<String>,
    maximize_tooltip: Option<String>,
    restore_tooltip: Option<String>,
    collapse_tooltip: Option<String>,
    expand_tooltip: Option<String>,
    empty_text: Option<String>,
    on_tab_change: Option<TabActionFn>,
    on_tab_close: Option<TabActionFn>,
    on_maximize_change: Option<BoolActionFn>,
    on_collapse_change: Option<BoolActionFn>,
    parts: PartModifiers<DockPanelPart>,
}

impl DockPanel {
    /// Creates a [`DockPanel`] keyed by `id`.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            active_tab: None,
            default_active_tab: None,
            maximized: None,
            default_maximized: false,
            collapsed: None,
            default_collapsed: false,
            collapsible: false,
            maximizable: true,
            collapse_body_inline: true,
            collapse_axis: None,
            header_extra: None,
            close_tooltip: None,
            maximize_tooltip: None,
            restore_tooltip: None,
            collapse_tooltip: None,
            expand_tooltip: None,
            empty_text: None,
            on_tab_change: None,
            on_tab_close: None,
            on_maximize_change: None,
            on_collapse_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Replaces the panel's tab list.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = DockTab>) -> Self { self.tabs = tabs.into_iter().collect(); self }

    /// Appends a single [`DockTab`] to the panel.
    pub fn tab(mut self, tab: DockTab) -> Self { self.tabs.push(tab); self }

    /// Sets the controlled active tab id.
    pub fn active_tab(mut self, tab_id: impl Into<String>) -> Self { self.active_tab = Some(tab_id.into()); self }

    /// Sets the initial active tab id for uncontrolled mode.
    pub fn default_active_tab(mut self, tab_id: impl Into<String>) -> Self { self.default_active_tab = Some(tab_id.into()); self }

    /// Sets the controlled maximized state.
    pub fn maximized(mut self, maximized: bool) -> Self { self.maximized = Some(maximized); self }

    /// Sets the initial maximized state for uncontrolled mode.
    pub fn default_maximized(mut self, maximized: bool) -> Self { self.default_maximized = maximized; self }

    /// Sets the controlled collapsed state.
    pub fn collapsed(mut self, collapsed: bool) -> Self { self.collapsed = Some(collapsed); self }

    /// Sets the initial collapsed state for uncontrolled mode.
    pub fn default_collapsed(mut self, collapsed: bool) -> Self { self.default_collapsed = collapsed; self }

    /// Shows or hides the header collapse toggle button (default `false`).
    pub fn collapsible(mut self, collapsible: bool) -> Self { self.collapsible = collapsible; self }

    /// Shows or hides the header maximize/restore button (default `true`).
    pub fn maximizable(mut self, maximizable: bool) -> Self { self.maximizable = maximizable; self }

    /// Controls whether `collapsed == true` collapses the body inline (disabled by
    /// `SplitWorkspace` when the enclosing split collapses the entire pane axis).
    pub(crate) fn collapse_body_inline(mut self, inline: bool) -> Self { self.collapse_body_inline = inline; self }

    /// Supplies split axis context for selecting the directional collapse icon.
    pub(crate) fn collapse_axis(mut self, axis: SplitAxis) -> Self { self.collapse_axis = Some(axis); self }

    /// Renders optional extra controls on the trailing side of the dock header.
    pub fn header_extra(mut self, extra: impl Into<Slot>) -> Self { self.header_extra = Some(extra.into()); self }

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

    /// Overrides the localized empty-panel copy (`DesktopLocale::dock_workspace.empty_panel`).
    pub fn empty_text(mut self, text: impl Into<String>) -> Self { self.empty_text = Some(text.into()); self }

    /// Callback invoked when the user activates a tab.
    pub fn on_tab_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_tab_change = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// State-erased variant of [`Self::on_tab_change`].
    pub fn on_tab_change_erased(mut self, f: TabActionFn) -> Self { self.on_tab_change = Some(f); self }

    /// Callback invoked when the user clicks a tab's close button.
    pub fn on_tab_close<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_tab_close = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// State-erased variant of [`Self::on_tab_close`].
    pub fn on_tab_close_erased(mut self, f: TabActionFn) -> Self { self.on_tab_close = Some(f); self }

    /// Callback invoked when the user clicks the maximize/restore button.
    pub fn on_maximize_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_maximize_change = Some(Rc::new(move |s, max, tx| f(s.downcast::<S>(), max, tx)));
        self
    }

    /// State-erased variant of [`Self::on_maximize_change`].
    pub fn on_maximize_change_erased(mut self, f: BoolActionFn) -> Self { self.on_maximize_change = Some(f); self }

    /// Callback invoked when the user clicks the collapse/expand header button.
    pub fn on_collapse_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_collapse_change = Some(Rc::new(move |s, col, tx| f(s.downcast::<S>(), col, tx)));
        self
    }

    /// State-erased variant of [`Self::on_collapse_change`].
    pub fn on_collapse_change_erased(mut self, f: BoolActionFn) -> Self { self.on_collapse_change = Some(f); self }

    /// Attaches a [`PartModifiers<DockPanelPart>`] set.
    pub fn parts(mut self, parts: PartModifiers<DockPanelPart>) -> Self { self.parts.extend_from(parts); self }

    /// Appends a modifier targeting the root element of this [`DockPanel`].
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self { self.parts.push_root(f); self }

    /// Appends a modifier targeting a specific [`DockPanelPart`].
    pub fn map_part(mut self, part: DockPanelPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Builds the [`DockPanel`] element tree within `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let dl = cx.locale_ext::<DesktopLocale>();
        let loc = &dl.dock_workspace;

        let close_tip = self.close_tooltip.as_deref().unwrap_or(&loc.close_tab);
        let max_tip = self.maximize_tooltip.as_deref().unwrap_or(&loc.maximize_panel);
        let restore_tip = self.restore_tooltip.as_deref().unwrap_or(&loc.restore_panel);
        let collapse_tip = self.collapse_tooltip.as_deref().unwrap_or(&loc.collapse_panel);
        let expand_tip = self.expand_tooltip.as_deref().unwrap_or(&loc.expand_panel);
        let empty_copy = self.empty_text.as_deref().unwrap_or(&loc.empty_panel);

        let store_key = format!("dock-panel:{}", self.id);
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let default_active = self
            .default_active_tab
            .as_deref()
            .filter(|wanted| self.tabs.iter().any(|t| t.id == *wanted))
            .or_else(|| self.tabs.iter().find(|t| !t.disabled).map(|t| t.id.as_str()))
            .or_else(|| self.tabs.first().map(|t| t.id.as_str()))
            .unwrap_or("")
            .to_owned();

        let mut st = store.get_or_insert_with(&scope, &store_key, || DockPanelStoreState {
            closed_tabs: Vec::new(),
            active_tab: default_active,
            maximized: self.default_maximized,
            collapsed: self.default_collapsed,
        });

        let uncontrolled_close = self.on_tab_close.is_none();
        let visible_tabs: Vec<&DockTab> = self
            .tabs
            .iter()
            .filter(|t| !uncontrolled_close || !st.closed_tabs.iter().any(|c| c == &t.id))
            .collect();

        let is_maximized = self.maximized.unwrap_or(st.maximized);
        let is_collapsed = self.collapsed.unwrap_or(st.collapsed);

        let active_id = self
            .active_tab
            .as_deref()
            .filter(|id| visible_tabs.iter().any(|t| t.id == *id))
            .or_else(|| {
                (!st.active_tab.is_empty() && visible_tabs.iter().any(|t| t.id == st.active_tab))
                    .then_some(st.active_tab.as_str())
            })
            .or_else(|| visible_tabs.iter().find(|t| !t.disabled).map(|t| t.id.as_str()))
            .or_else(|| visible_tabs.first().map(|t| t.id.as_str()))
            .unwrap_or("")
            .to_owned();

        if st.active_tab != active_id || st.maximized != is_maximized || st.collapsed != is_collapsed {
            st.active_tab = active_id.clone();
            st.maximized = is_maximized;
            st.collapsed = is_collapsed;
            store.set(&scope, &store_key, st);
        }

        let panel_key = format!("dock-panel-{}", self.id);
        let header_h = (theme.control_height + 4.0).max(26.0);
        let radius = if theme.compact { theme.border_radius_sm } else { theme.border_radius };

        let tab_bar = self.build_tab_bar(cx, &panel_key, &store_key, &visible_tabs, &active_id, close_tip);
        let actions = self.build_header_actions(
            cx, &panel_key, &store_key, is_maximized, is_collapsed, max_tip, restore_tip, collapse_tip, expand_tip,
        );

        let header = row()
            .key(format!("{panel_key}/header"))
            .w_full().h(header_h).min_w(0.0).shrink_by(0.0)
            .items_center().justify_between()
            .pl(theme.padding_xs).pr(theme.padding_xs).gap(theme.padding_xs)
            .fill(theme.color_fill_alter)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
            .border_layout()
            .child(tab_bar)
            .child(actions);
        let header = self.parts.apply_part(DockPanelPart::Header, header, theme);

        let active_tab = visible_tabs.iter().copied().find(|t| t.id == active_id);
        let body_collapsed = is_collapsed && self.collapse_body_inline;

        let body_inner = if let Some(tab) = active_tab {
            let tab_cx = cx.with_scope(&format!("{}/tab/{}", self.id, tab.id));
            panel_col(format!("{panel_key}/content/{}", tab.id))
                .h_full()
                .child(tab.content.render_el(&tab_cx))
        } else {
            let empty_el = col()
                .key(format!("{panel_key}/empty"))
                .w_full().h_full().min_w(0.0).min_h(0.0).center().padding(theme.padding)
                .child(
                    text(empty_copy.to_owned())
                        .key(format!("{panel_key}/empty-text"))
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary),
                );
            self.parts.apply_part(DockPanelPart::Empty, empty_el, theme)
        };

        let body = panel_col(format!("{panel_key}/body")).clip_soft(0.0).child(body_inner);
        let body = if body_collapsed {
            body.h(0.0).grow(0.0).flex_basis(0.0).opacity(0.0).inert().a11y_hidden()
        } else {
            body.grow(1.0).flex_basis(0.0)
        };
        let body = self.parts.apply_part(DockPanelPart::Body, body, theme);

        let root = panel_col(panel_key)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .border_layout()
            .radius(radius)
            .clip_rounded(radius)
            .child(header)
            .child(body);
        let root = if body_collapsed { root.h_fit() } else { root.h_full() };
        let root = self.parts.apply_part(DockPanelPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }

    fn build_tab_bar(
        &self,
        cx: &UiCtx,
        panel_key: &str,
        store_key: &str,
        visible_tabs: &[&DockTab],
        active_id: &str,
        close_tip: &str,
    ) -> El {
        let theme = cx.theme();
        let tab_h = (theme.control_height + 2.0).max(24.0);
        let tab_font = if theme.compact { theme.font_sm() } else { theme.font_base() };
        let icon_sz = (tab_font.size + 1.0).clamp(12.0, 15.0);
        let close_sz = (theme.font_size_sm - 2.0).clamp(9.0, 11.0);
        let close_btn_box = (tab_h - 8.0).clamp(16.0, 20.0);

        let total = visible_tabs.len();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let controlled_active = self.active_tab.is_some();

        let strip = row()
            .key(format!("{panel_key}/tablist"))
            .grow(1.0).min_w(0.0).h_full().items_center().gap(2.0).clip_x();
        let mut strip = rune_headless::aria_tab_list(strip, format!("{} tabs", self.id), Some(Orientation::Horizontal));

        let visible_ids: Vec<String> = visible_tabs.iter().map(|t| t.id.clone()).collect();

        for (idx, tab) in visible_tabs.iter().enumerate() {
            let is_active = tab.id == active_id;
            let ink = if tab.disabled {
                theme.color_text_disabled
            } else if is_active {
                theme.color_text
            } else {
                theme.color_text_secondary
            };

            let title_text = tab.title.search_text().unwrap_or(tab.id.as_str()).to_owned();
            let tab_bg = if is_active { theme.color_bg_container } else { Color::TRANSPARENT };

            let title_el = tab.title.render_text_with(cx, |txt, _| {
                text(txt.to_owned()).font(tab_font).color(ink).truncate().min_w(0.0)
            });

            let mut tab_btn = row()
                .key(format!("{panel_key}/tab/{}", tab.id))
                .h_full().min_w(0.0).shrink().center_y().gap(theme.padding_xxs)
                .pl(theme.padding_xs).pr(if tab.closable { 2.0 } else { theme.padding_xs })
                .keyboard_focus_only().focus_ring(2.0, 0.0, theme.primary.border)
                .label(title_text);

            if let Some(ic) = &tab.icon {
                tab_btn = tab_btn.child(AntIcon::new(ic.clone()).size(icon_sz).color(ink).build(cx));
            }
            tab_btn = tab_btn.child(title_el);

            if !tab.disabled {
                let (tid, st_handle, sc, sk, cb) = (
                    tab.id.clone(), store.clone(), scope.clone(), store_key.to_owned(), self.on_tab_change.clone(),
                );
                tab_btn = tab_btn.cursor(Cursor::Pointer).press_on_return().on_press(TxHandler::from_erased(
                    move |mut s, tx| {
                        tx.instant();
                        if !controlled_active {
                            st_handle.update(&sc, &sk, DockPanelStoreState::default, |st| st.active_tab = tid.clone());
                        }
                        if let Some(f) = &cb {
                            f(s.reborrow(), &tid, tx);
                        }
                    },
                ));
            } else {
                tab_btn = tab_btn.disabled(true);
            }
            tab_btn = rune_headless::aria_tab(tab_btn, idx, total, is_active, !tab.disabled);

            let mut pill = row()
                .key(format!("{panel_key}/tab-pill/{}", tab.id))
                .h_full().min_w(0.0).shrink().items_center()
                .pr(if tab.closable { theme.padding_xxs } else { 0.0 })
                .fill(tab_bg).radius(theme.border_radius_xs)
                .frame_motion(Anim::INSTANT).transition(Transition::none());
            if !is_active && !tab.disabled {
                pill = pill.hover_fill(theme.color_bg_text_hover);
            }
            if is_active {
                pill = pill.border_sides([0.0, 0.0, 2.0, 0.0], theme.primary.base).border_layout();
            }
            pill = pill.child(tab_btn);

            if tab.closable && !tab.disabled {
                let (tid, st_handle, sc, sk, cb) = (
                    tab.id.clone(), store.clone(), scope.clone(), store_key.to_owned(), self.on_tab_close.clone(),
                );
                let (ids_snap, active_snap) = (visible_ids.clone(), active_id.to_owned());

                let close_btn = build_header_icon_btn(
                    cx, &format!("{panel_key}/tab-close/{}", tab.id), close_btn_box, close_sz, &CLOSE,
                    theme.color_text_tertiary, close_tip,
                    TxHandler::from_erased(move |mut s, tx| {
                        tx.instant();
                        if cb.is_none() {
                            let id_refs: Vec<&str> = ids_snap.iter().map(String::as_str).collect();
                            let next_active = rune_headless::next_active_after_close_id(
                                &id_refs, &tid, (!active_snap.is_empty()).then_some(active_snap.as_str()),
                            ).map(str::to_owned).unwrap_or_default();
                            st_handle.update(&sc, &sk, DockPanelStoreState::default, |st| {
                                if !st.closed_tabs.iter().any(|c| c == &tid) {
                                    st.closed_tabs.push(tid.clone());
                                }
                                st.active_tab = next_active;
                            });
                        } else if let Some(f) = &cb {
                            f(s.reborrow(), &tid, tx);
                        }
                    }),
                );
                pill = pill.child(close_btn);
            }

            pill = self.parts.apply_part(DockPanelPart::Tab, pill, theme);
            strip = strip.child(pill);
        }

        self.parts.apply_part(DockPanelPart::TabBar, strip, theme)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_header_actions(
        &self,
        cx: &UiCtx,
        panel_key: &str,
        store_key: &str,
        is_maximized: bool,
        is_collapsed: bool,
        max_tip: &str,
        restore_tip: &str,
        collapse_tip: &str,
        expand_tip: &str,
    ) -> El {
        let theme = cx.theme();
        let btn_sz = theme.control_height_sm.clamp(18.0, 24.0);
        let icon_sz = (theme.font_size_sm + 1.0).clamp(12.0, 14.0);
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let make_toggle = |suffix: &str, icon: &'static rune::Icon, tip: &str, next_val: bool,
                           controlled: bool, is_collapse: bool, cb: Option<BoolActionFn>,
                           st_h: WidgetStore, sc: String, sk: String| {
            build_header_icon_btn(
                cx, &format!("{panel_key}/{suffix}"), btn_sz, icon_sz, icon, theme.color_text_secondary, tip,
                TxHandler::from_erased(move |mut s, tx| {
                    tx.instant();
                    if !controlled {
                        st_h.update(&sc, &sk, DockPanelStoreState::default, |st| {
                            if is_collapse { st.collapsed = next_val; } else { st.maximized = next_val; }
                        });
                    }
                    if let Some(f) = &cb {
                        f(s.reborrow(), next_val, tx);
                    }
                }),
            )
        };

        let mut bar = row().key(format!("{panel_key}/actions")).w_fit().h_full().shrink_by(0.0).items_center().gap(2.0);
        if let Some(extra) = &self.header_extra {
            bar = bar.child(extra.render_el(cx));
        }

        if self.collapsible {
            let tip = if is_collapsed { expand_tip } else { collapse_tip };
            let icon = match (self.collapse_axis, is_collapsed) {
                (Some(SplitAxis::Horizontal), true) => &RIGHT,
                (Some(SplitAxis::Horizontal), false) => &LEFT,
                (Some(SplitAxis::Vertical), true) => &DOWN,
                (Some(SplitAxis::Vertical), false) => &UP,
                (None, true) => &MENU_UNFOLD,
                (None, false) => &MENU_FOLD,
            };
            bar = bar.child(make_toggle(
                "collapse", icon, tip, !is_collapsed, self.collapsed.is_some(), true,
                self.on_collapse_change.clone(), store.clone(), scope.clone(), store_key.to_owned(),
            ));
        }

        if self.maximizable {
            let tip = if is_maximized { restore_tip } else { max_tip };
            let icon = if is_maximized { &FULLSCREEN_EXIT } else { &FULLSCREEN };
            bar = bar.child(make_toggle(
                "maximize", icon, tip, !is_maximized, self.maximized.is_some(), false,
                self.on_maximize_change.clone(), store, scope, store_key.to_owned(),
            ));
        }

        bar
    }
}

fn panel_col(key: String) -> El {
    col().key(key).w_full().min_w(0.0).min_h(0.0).frame_motion(Anim::INSTANT).transition(Transition::none())
}

#[allow(clippy::too_many_arguments)]
fn build_header_icon_btn(
    cx: &UiCtx,
    key: &str,
    btn_sz: f32,
    icon_sz: f32,
    icon: &'static rune::Icon,
    icon_color: Color,
    tip: &str,
    on_press: TxHandler,
) -> El {
    let theme = cx.theme();
    el().key(key.to_owned())
        .size(btn_sz, btn_sz).shrink_by(0.0).center().radius(theme.border_radius_xs)
        .hover_group_pointer().hover_fill(theme.color_bg_text_hover).press_fill(theme.color_bg_text_active)
        .cursor(Cursor::Pointer).focusable(true).keyboard_focus_only().press_on_return()
        .focus_ring(2.0, 0.0, theme.primary.border)
        .help(tip.to_owned()).label(tip.to_owned())
        .on_press(on_press)
        .child(AntIcon::new(icon).size(icon_sz).color(icon_color).group_color(theme.color_text).build(cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use antd_primitives::testing::RuneTestHarness;
    use antd_tokens::locale::AntLocale;
    use antd_tokens::theme::ThemeConfig;

    #[test]
    fn dock_panel_tab_switch_close_collapse_and_maximize_work_uncontrolled() {
        let mut h = RuneTestHarness::new(
            (),
            |_, ui| {
                DockPanel::new("tools")
                    .collapsible(true)
                    .tabs([
                        DockTab::new("out", "Output", "Output content").closable(true),
                        DockTab::new("term", "Terminal", "Terminal content").closable(true),
                        DockTab::new("pinned", "Pinned", "Pinned content").closable(false),
                    ])
                    .build(ui)
            },
            (480.0, 320.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        assert!(h.find("dock-panel-tools/content/out").is_some());
        h.click_key("dock-panel-tools/tab/term");
        h.assert_no_sticky_mouse_focus();
        assert!(h.find("dock-panel-tools/content/term").is_some());

        // Close active "term" -> advances to "pinned".
        h.click_key("dock-panel-tools/tab-close/term");
        assert!(h.find("dock-panel-tools/tab/term").is_none());
        assert!(h.find("dock-panel-tools/content/pinned").is_some());
        assert!(h.find("dock-panel-tools/tab-close/pinned").is_none());

        // Collapse toggles inline body closed cleanly to 0 height.
        h.click_key("dock-panel-tools/collapse");
        let collapsed_body = h.presented("dock-panel-tools/body").unwrap().0;
        assert!(collapsed_body[3] <= 0.5);
        h.click_key("dock-panel-tools/collapse");
        let expanded_body = h.presented("dock-panel-tools/body").unwrap().0;
        assert!(expanded_body[3] > 50.0);

        // Toggle maximize uncontrolled and close remaining closable tab.
        h.click_key("dock-panel-tools/maximize");
        h.click_key("dock-panel-tools/maximize");
        h.click_key("dock-panel-tools/tab-close/out");
        assert!(h.find("dock-panel-tools/tab/out").is_none());

        h.runtime_mut().pointer_leave();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn dock_panel_tooltips_and_empty_copy_follow_desktop_locale_with_override_precedence() {
        let mut h = RuneTestHarness::with_config(
            false,
            |&maximized, ui| {
                DockPanel::new("loc")
                    .collapsible(true)
                    .maximized(maximized)
                    .tabs([DockTab::new("a", "Alpha", "Body")])
                    .build(ui)
            },
            (400.0, 240.0),
            ThemeConfig::default(),
            AntLocale::en_us(),
        );

        let tip_of = |harness: &RuneTestHarness<bool>, key: &str| -> String {
            harness.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).and_then(|e| e.help).unwrap_or_default()
        };

        assert_eq!(tip_of(&h, "dock-panel-loc/maximize"), "Maximize Panel");
        assert_eq!(tip_of(&h, "dock-panel-loc/tab-close/a"), "Close");
        assert_eq!(tip_of(&h, "dock-panel-loc/collapse"), "Collapse Panel");

        h.set_locale(AntLocale::zh_cn());
        assert_eq!(tip_of(&h, "dock-panel-loc/maximize"), "最大化面板");
        assert_eq!(tip_of(&h, "dock-panel-loc/tab-close/a"), "关闭");
        assert_eq!(tip_of(&h, "dock-panel-loc/collapse"), "折叠面板");

        *h.state_mut() = true;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        assert_eq!(tip_of(&h, "dock-panel-loc/maximize"), "还原面板");

        let mut custom_dl = DesktopLocale::zh_cn();
        custom_dl.dock_workspace.restore_panel = "退出全屏".into();
        h.set_locale(AntLocale::zh_cn().with_ext(custom_dl));
        assert_eq!(tip_of(&h, "dock-panel-loc/maximize"), "退出全屏");

        // Empty panel localized copy check
        let empty_h = RuneTestHarness::with_config(
            (), |_, ui| DockPanel::new("empty").build(ui), (320.0, 200.0), ThemeConfig::default(), AntLocale::zh_cn(),
        );
        let empty_txt = empty_h.elements().into_iter()
            .find(|e| e.key.as_deref() == Some("dock-panel-empty/empty-text"))
            .and_then(|e| e.text);
        assert_eq!(empty_txt.as_deref(), Some("暂无打开的页签"));
    }
}
