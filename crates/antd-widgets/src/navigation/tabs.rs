//! Ant Design `Tabs` (`Line`, `Card`, `EditableCard`) (`Navigation`) with `Slot` labels,
//! `customTabBar` / `render_tab_node`, zero-overshoot `slide_anim` ink bar, keyboard roving focus,
//! and `PartModifiers<TabsPart>`.

#[path = "tabs_parts.rs"]
mod tabs_parts;

pub use tabs_parts::{TabsBarContext, TabsPart};

use rune::{Anim, Color, Cursor, El, TextStyle, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::types::ComponentSize;

use tabs_parts::{CustomTabBarFn, TabNodeRenderFn, make_tab_key_handler};

/// Store-backed uncontrolled active tab key fallback when `Tabs` omits `on_change`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TabsActiveState(pub(crate) String);

#[derive(Clone, Debug, Default)]
struct TabsClosedUiState(Vec<String>);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsType {
    #[default]
    Line,
    Card,
    EditableCard,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

/// Horizontal alignment of a custom-width ink indicator bar (Ant Design v5.13 `indicator.align`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabIndicatorAlign {
    Start,
    #[default]
    Center,
    End,
}

/// One tab pane in `Tabs`.
pub struct TabPane {
    pub key: String,
    pub label: Slot,
    pub icon: Option<IconSource>,
    pub close_icon: Option<IconSource>,
    pub disabled: bool,
    pub closable: bool,
    pub content: El,
}

impl TabPane {
    pub fn new(key: impl Into<String>, label: impl Into<Slot>, content: El) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            close_icon: None,
            disabled: false,
            closable: true,
            content,
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Overrides the remove/close icon for this pane (`closeIcon`).
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

/// Ant Design `Tabs` container with `Line`, `Card`, and `EditableCard` modes, `centered`,
/// `extra_left`/`extra`, `hide_add`, custom `indicator_size`/`indicator_align`, `customTabBar`,
/// `PartModifiers<TabsPart>`, keyboard roving focus, and uncontrolled fallback.
pub struct Tabs {
    key: String,
    active_key: String,
    tabs_type: TabsType,
    position: TabPosition,
    size: Option<ComponentSize>,
    centered: bool,
    hide_add: bool,
    tab_bar_gutter: Option<f32>,
    indicator_size: Option<f32>,
    indicator_align: TabIndicatorAlign,
    add_icon: IconSource,
    remove_icon: IconSource,
    items: Vec<TabPane>,
    extra_left: Option<El>,
    extra: Option<El>,
    custom_tab_bar: Option<CustomTabBarFn>,
    render_tab_node: Option<TabNodeRenderFn>,
    parts: PartModifiers<TabsPart>,
    on_change: Option<StrHandler>,
    on_close: Option<StrHandler>,
    on_add: Option<rune::TxHandler>,
}

impl Tabs {
    pub fn new(key: impl Into<String>, active_key: impl Into<String>, items: Vec<TabPane>) -> Self {
        Self {
            key: key.into(),
            active_key: active_key.into(),
            tabs_type: TabsType::Line,
            position: TabPosition::Top,
            size: None,
            centered: false,
            hide_add: false,
            tab_bar_gutter: None,
            indicator_size: None,
            indicator_align: TabIndicatorAlign::Center,
            add_icon: (&crate::icons::PLUS).into(),
            remove_icon: (&crate::icons::CLOSE).into(),
            items,
            extra_left: None,
            extra: None,
            custom_tab_bar: None,
            render_tab_node: None,
            parts: PartModifiers::default(),
            on_change: None,
            on_close: None,
            on_add: None,
        }
    }

    pub fn tabs_type(mut self, ty: TabsType) -> Self {
        self.tabs_type = ty;
        self
    }

    pub fn position(mut self, pos: TabPosition) -> Self {
        self.position = pos;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Centers horizontal tab labels across the tab strip (matching Ant Design `centered`).
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Hides the built-in `+` button in `EditableCard` mode (`hideAdd`).
    pub fn hide_add(mut self, hide: bool) -> Self {
        self.hide_add = hide;
        self
    }

    /// Custom spacing in px between adjacent `Line` tabs (`tabBarGutter`).
    pub fn tab_bar_gutter(mut self, px: f32) -> Self {
        self.tab_bar_gutter = Some(px.max(0.0));
        self
    }

    /// Custom fixed width (in px) for the active Line ink bar (`indicator.size`, v5.13).
    pub fn indicator_size(mut self, px: f32) -> Self {
        self.indicator_size = Some(px.max(4.0));
        self
    }

    /// Alignment of a custom-width ink bar under the active tab (`indicator.align`, v5.13).
    pub fn indicator_align(mut self, align: TabIndicatorAlign) -> Self {
        self.indicator_align = align;
        self
    }

    pub fn add_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.add_icon = icon.into();
        self
    }

    /// Custom [`Slot`] for the `EditableCard` add button (`addIcon`).
    pub fn add_icon_slot(mut self, slot: impl Into<Slot>) -> Self {
        let slot = slot.into();
        self.add_icon = IconSource::custom(move |cx, _, _| slot.render_el(cx));
        self
    }

    pub fn remove_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.remove_icon = icon.into();
        self
    }

    /// Custom [`Slot`] for tab remove/close icons (`removeIcon`).
    pub fn remove_icon_slot(mut self, slot: impl Into<Slot>) -> Self {
        let slot = slot.into();
        self.remove_icon = IconSource::custom(move |cx, _, _| slot.render_el(cx));
        self
    }

    /// Extra content mounted to the left of horizontal tabs (`tabBarExtraContent.left`).
    pub fn extra_left(mut self, extra: El) -> Self {
        self.extra_left = Some(extra);
        self
    }

    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(extra);
        self
    }

    /// Wraps or replaces the rendered tab bar (`renderTabBar` slot).
    pub fn custom_tab_bar(
        mut self,
        f: impl Fn(&TabsBarContext, El, &UiCtx) -> El + 'static,
    ) -> Self {
        self.custom_tab_bar = Some(std::rc::Rc::new(f));
        self
    }

    /// Alias for [`Tabs::custom_tab_bar`] (`renderTabBar`).
    pub fn render_tab_bar(
        self,
        f: impl Fn(&TabsBarContext, El, &UiCtx) -> El + 'static,
    ) -> Self {
        self.custom_tab_bar(f)
    }

    /// Wraps each tab node rendered inside the tab strip (matching `custom-tab-bar-node`).
    pub fn render_tab_node(
        mut self,
        f: impl Fn(&str, El, &UiCtx) -> El + 'static,
    ) -> Self {
        self.render_tab_node = Some(std::rc::Rc::new(f));
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<TabsPart>`].
    pub fn parts(mut self, parts: PartModifiers<TabsPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_close = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_add<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_add = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let close_word = cx.locale().common.close.clone();
        let controlled = self.on_change.is_some();
        let controlled_state = controlled.then(|| TabsActiveState(self.active_key.clone()));
        let mut active_key = store
            .resolve_state(&scope, &self.key, controlled_state.as_ref(), || {
                TabsActiveState(self.active_key.clone())
            })
            .0;

        let closed_store_key = format!("{}/closed", self.key);
        let close_controlled = self.on_close.is_some();
        let closed_keys: Vec<String> = if close_controlled {
            store.resolve_state(
                &scope,
                &closed_store_key,
                Some(&TabsClosedUiState::default()),
                TabsClosedUiState::default,
            );
            Vec::new()
        } else {
            store
                .resolve_state(&scope, &closed_store_key, None, TabsClosedUiState::default)
                .0
        };

        let is_card = matches!(self.tabs_type, TabsType::Card | TabsType::EditableCard);
        let vertical = matches!(self.position, TabPosition::Left | TabPosition::Right);
        let size = self.size.unwrap_or(ComponentSize::Middle);

        let (card_h, card_px, card_r, line_py, title_font) = match size {
            ComponentSize::Small => (
                theme.control_height,
                theme.padding_xs,
                theme.border_radius,
                theme.padding_xs,
                theme.font_base(),
            ),
            ComponentSize::Middle => (
                theme.control_height_lg,
                theme.padding,
                theme.border_radius_lg,
                theme.padding_sm,
                theme.font_base(),
            ),
            ComponentSize::Large => (
                theme.control_height_lg + 8.0,
                theme.padding,
                theme.border_radius_lg,
                theme.padding,
                theme.font_lg(),
            ),
        };
        let active_font = TextStyle::new(title_font.size, 500.0).lh(title_font.line_height);
        let icon_sz = if size == ComponentSize::Large { 16.0 } else { 14.0 };
        let line_gap = self.tab_bar_gutter.unwrap_or(if size == ComponentSize::Small || theme.compact {
            24.0
        } else {
            32.0
        });

        let strip_border = match self.position {
            TabPosition::Top => [0.0, 0.0, 1.0, 0.0],
            TabPosition::Bottom => [1.0, 0.0, 0.0, 0.0],
            TabPosition::Left => [0.0, 1.0, 0.0, 0.0],
            TabPosition::Right => [0.0, 0.0, 0.0, 1.0],
        };
        let card_corners = match self.position {
            TabPosition::Top => [card_r, card_r, 0.0, 0.0],
            TabPosition::Bottom => [0.0, 0.0, card_r, card_r],
            TabPosition::Left => [card_r, 0.0, 0.0, card_r],
            TabPosition::Right => [0.0, card_r, card_r, 0.0],
        };
        let active_card_sides = match self.position {
            TabPosition::Top => [1.0, 1.0, 0.0, 1.0],
            TabPosition::Bottom => [0.0, 1.0, 1.0, 1.0],
            TabPosition::Left => [1.0, 0.0, 1.0, 1.0],
            TabPosition::Right => [1.0, 1.0, 1.0, 0.0],
        };

        let make_card_seam = || {
            if vertical {
                el().w_full().h(2.0).border_sides(strip_border, theme.color_border_secondary)
            } else {
                el().w(2.0).h(card_h).border_sides(strip_border, theme.color_border_secondary)
            }
        };

        let mut active_content: Option<El> = None;
        let mut tab_strip = if vertical {
            col().min_w(140.0).gap(if is_card { 0.0 } else { theme.margin })
        } else {
            row()
                .w_full()
                .center_y()
                .gap(if is_card { 0.0 } else { line_gap })
        }
        .role("tablist");

        if !is_card {
            tab_strip = tab_strip.border_sides(strip_border, theme.color_border_secondary);
        }
        if !vertical {
            if let Some(left_ex) = self.extra_left {
                let left_part = self.parts.apply_part(TabsPart::ExtraLeft, left_ex, theme);
                tab_strip = tab_strip.child(left_part);
            }
            if self.centered {
                tab_strip = tab_strip.child(rune::spacer());
            }
        }

        let items: Vec<TabPane> = std::mem::take(&mut self.items)
            .into_iter()
            .filter(|p| close_controlled || !closed_keys.iter().any(|ck| ck == &p.key))
            .collect();
        if !controlled && !items.is_empty() && !items.iter().any(|p| p.key == active_key) {
            if let Some(first_enabled) = items.iter().find(|p| !p.disabled).or_else(|| items.first()) {
                active_key = first_enabled.key.clone();
            }
        }
        let enabled_keys: Vec<String> = items
            .iter()
            .filter(|p| !p.disabled)
            .map(|p| p.key.clone())
            .collect();
        let bar_ctx = TabsBarContext {
            active_key: active_key.clone(),
            position: self.position,
            tabs_type: self.tabs_type,
            centered: self.centered,
            panes: items
                .iter()
                .map(|p| {
                    let lbl = p
                        .label
                        .search_text()
                        .unwrap_or(p.key.as_str())
                        .to_owned();
                    (p.key.clone(), lbl)
                })
                .collect(),
        };
        let item_count = items.len();
        let custom_ind = !is_card && !vertical && self.indicator_size.is_some();

        for (idx, pane) in items.into_iter().enumerate() {
            if is_card && idx > 0 {
                tab_strip = tab_strip.child(make_card_seam());
            }

            let is_active = pane.key == active_key;
            if is_active {
                active_content = Some(pane.content);
            }
            let fg = if pane.disabled {
                theme.color_text_disabled
            } else if is_active {
                theme.primary.base
            } else {
                theme.color_text
            };
            let plain_lbl = pane.label.search_text().map(str::to_owned);
            let a11y_label = match plain_lbl.as_deref().map(str::trim) {
                Some(s) if !s.is_empty() => s.to_owned(),
                _ => pane.key.clone(),
            };

            let mut tab_row = row().center_y().gap(8.0);
            let hover_tint = (!pane.disabled && !is_active).then_some(theme.primary.hover);
            if let Some(ic) = pane.icon {
                let mut builder = AntIcon::new(ic).size(icon_sz).color(fg);
                if let Some(hc) = hover_tint {
                    builder = builder.group_color(hc);
                }
                tab_row = tab_row.child(builder.build(cx));
            }
            let lbl_font = if is_active { active_font } else { title_font };
            let label_el = pane.label.render_text_with(cx, |txt, _| {
                let mut t = text(txt).font(lbl_font).color(fg);
                if let Some(hc) = hover_tint {
                    t = t.group_color(hc);
                }
                t
            });
            tab_row = tab_row.child(label_el);

            if self.tabs_type == TabsType::EditableCard && pane.closable && !pane.disabled {
                let close_k = pane.key.clone();
                let rm_ic = pane.close_icon.unwrap_or_else(|| self.remove_icon.clone());
                let mut x_btn = el()
                    .key(format!("{}/close-{}", self.key, pane.key))
                    .role("button")
                    .label(format!("{close_word} {a11y_label}"))
                    .w(16.0)
                    .h(16.0)
                    .center()
                    .radius(4.0)
                    .hover_group_pointer()
                    .hover_fill(theme.color_fill_secondary)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .child(
                        AntIcon::new(rm_ic)
                            .size(10.0)
                            .color(theme.color_text_tertiary)
                            .group_color(theme.color_text)
                            .build(cx),
                    );
                if let Some(close_h) = self.on_close.clone() {
                    x_btn = x_btn.on_press(rune::TxHandler::from_erased(move |s, tx| {
                        close_h(s, &close_k, tx)
                    }));
                } else {
                    let st_c = store.clone();
                    let sc_c = scope.clone();
                    let ck = closed_store_key.clone();
                    x_btn = x_btn.on_press(rune::TxHandler::from_erased(move |_, _| {
                        let mut list = st_c
                            .get::<TabsClosedUiState>(&sc_c, &ck)
                            .unwrap_or_default();
                        if !list.0.iter().any(|x| x == &close_k) {
                            list.0.push(close_k.clone());
                        }
                        st_c.set(&sc_c, &ck, list);
                    }));
                }
                x_btn = self.parts.apply_part(TabsPart::RemoveButton, x_btn, theme);
                tab_row = tab_row.child(x_btn);
            }

            let ink_anim = if theme.motion {
                crate::motion::slide_anim(theme)
            } else {
                Anim::INSTANT
            };
            let mut tab = if custom_ind {
                let ind_w = self.indicator_size.unwrap_or(20.0);
                let mut ind_bar = el().w(ind_w).h(2.0);
                if is_active {
                    let mut bar = el()
                        .key(format!("{}/ink-{}", self.key, pane.key))
                        .matched(format!("tabs-ink:{}", self.key))
                        .matched_motion(ink_anim.clone())
                        .w(ind_w)
                        .h(2.0)
                        .radius(1.0)
                        .fill(theme.components.tabs_ink_bar_color)
                        .inert();
                    if theme.motion {
                        bar = bar.animated_changes();
                    }
                    bar = self.parts.apply_part(TabsPart::Indicator, bar, theme);
                    ind_bar = ind_bar.child(bar);
                }
                let mut c = col().py(line_py).gap(4.0);
                c = match self.indicator_align {
                    TabIndicatorAlign::Start => c.items_start(),
                    TabIndicatorAlign::Center => c.items_center(),
                    TabIndicatorAlign::End => c.items_end(),
                };
                if self.position == TabPosition::Bottom {
                    c.child(ind_bar).child(tab_row)
                } else {
                    c.child(tab_row).child(ind_bar)
                }
            } else if is_card {
                let card_sides = if is_active { active_card_sides } else { [1.0, 1.0, 1.0, 1.0] };
                let mut c = tab_row
                    .px(card_px)
                    .h(card_h)
                    .corners(card_corners)
                    .border_sides(card_sides, theme.color_border_secondary)
                    .border_layout()
                    .fill(if is_active { theme.color_bg_container } else { theme.color_fill_alter });
                if vertical {
                    c = c.w_full();
                }
                c
            } else {
                let mut c = if vertical {
                    tab_row.w_full().py(theme.padding_xs).px(theme.padding_lg)
                } else {
                    tab_row.py(line_py)
                };
                if is_active {
                    let mut ink = el()
                        .key(format!("{}/ink-{}", self.key, pane.key))
                        .matched(format!("tabs-ink:{}", self.key))
                        .matched_motion(ink_anim.clone())
                        .fill(theme.components.tabs_ink_bar_color)
                        .inert();
                    ink = match self.position {
                        TabPosition::Top => ink.pin(Some(0.0), None, Some(0.0), Some(0.0)).h(2.0),
                        TabPosition::Bottom => ink.pin(Some(0.0), Some(0.0), Some(0.0), None).h(2.0),
                        TabPosition::Left => ink.pin(None, Some(0.0), Some(0.0), Some(0.0)).w(2.0),
                        TabPosition::Right => ink.pin(Some(0.0), Some(0.0), None, Some(0.0)).w(2.0),
                    };
                    if theme.motion {
                        ink = ink.animated_changes();
                    }
                    ink = self.parts.apply_part(TabsPart::Indicator, ink, theme);
                    c = c.child(ink);
                }
                c
            };

            tab = tab
                .key(format!("{}/tab-{}", self.key, pane.key))
                .role("tab")
                .label(a11y_label)
                .a11y_selected(is_active)
                .focusable(!pane.disabled)
                .keyboard_focus_only();

            if !pane.disabled {
                let tabs_id = self.key.clone();
                let k = pane.key.clone();
                let chg_h = self.on_change.clone();
                let store_p = store.clone();
                let scope_p = scope.clone();
                let kb_handler = make_tab_key_handler(
                    self.key.clone(),
                    pane.key.clone(),
                    enabled_keys.clone(),
                    vertical,
                    store.clone(),
                    scope.clone(),
                    self.on_change.clone(),
                );
                tab = tab
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .on_press(rune::TxHandler::from_erased(move |s, tx| {
                        if !controlled {
                            store_p.set(&scope_p, &tabs_id, TabsActiveState(k.clone()));
                        }
                        if let Some(h) = &chg_h {
                            h(s, &k, tx);
                        }
                    }))
                    .on_key_handler(kb_handler);
            } else {
                tab = tab.disabled(true).cursor(Cursor::NotAllowed);
            }

            tab = self.parts.apply_part(TabsPart::TabItem, tab, theme);
            if let Some(ref node_fn) = self.render_tab_node {
                tab = node_fn(&pane.key, tab, cx);
            }
            tab_strip = tab_strip.child(tab);
        }

        if self.tabs_type == TabsType::EditableCard && !self.hide_add {
            if item_count > 0 {
                tab_strip = tab_strip.child(make_card_seam());
            }
            let mut add_btn = el()
                .key(format!("{}/add", self.key))
                .role("button")
                .label("Add tab")
                .w(card_h)
                .h(card_h)
                .center()
                .corners(card_corners)
                .border(1.0, theme.color_border_secondary)
                .border_layout()
                .fill(Color::TRANSPARENT)
                .hover_group_pointer()
                .hover_fill(theme.color_fill_quaternary)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.border)
                .child(
                    AntIcon::new(self.add_icon)
                        .size(13.0)
                        .color(theme.color_text)
                        .group_color(theme.primary.hover)
                        .build(cx),
                );
            if let Some(add_h) = self.on_add {
                add_btn = add_btn.on_press(add_h);
            }
            add_btn = self.parts.apply_part(TabsPart::AddButton, add_btn, theme);
            tab_strip = tab_strip.child(add_btn);
        }

        if !vertical {
            let right_ex = self
                .extra
                .map(|ex| self.parts.apply_part(TabsPart::ExtraRight, ex, theme));
            if is_card {
                let mut tail = row()
                    .grow(1.0)
                    .h(card_h)
                    .center_y()
                    .justify_end()
                    .border_sides(strip_border, theme.color_border_secondary);
                if let Some(extra) = right_ex {
                    tail = tail.child(extra);
                }
                tab_strip = tab_strip.child(tail);
            } else {
                tab_strip = tab_strip.child(rune::spacer());
                if let Some(extra) = right_ex {
                    tab_strip = tab_strip.child(extra);
                }
            }
        }

        tab_strip = self.parts.apply_part(TabsPart::TabBar, tab_strip, theme);
        if let Some(ref render_bar) = self.custom_tab_bar {
            tab_strip = render_bar(&bar_ctx, tab_strip, cx);
        }

        let panel = self.parts.apply_part(
            TabsPart::Content,
            col()
                .key(format!("{}/panel", self.key))
                .role("tabpanel")
                .w_full()
                .pt(if vertical || self.position == TabPosition::Bottom {
                    0.0
                } else {
                    theme.margin
                })
                .children(active_content),
            theme,
        );

        let root = match self.position {
            TabPosition::Top => col().key(self.key).w_full().child(tab_strip).child(panel),
            TabPosition::Bottom => col()
                .key(self.key)
                .w_full()
                .gap(theme.margin)
                .child(panel)
                .child(tab_strip),
            TabPosition::Left => row()
                .key(self.key)
                .w_full()
                .gap(theme.padding_lg)
                .items_start()
                .child(tab_strip)
                .child(panel.grow(1.0).min_w(0.0)),
            TabPosition::Right => row()
                .key(self.key)
                .w_full()
                .gap(theme.padding_lg)
                .items_start()
                .child(panel.grow(1.0).min_w(0.0))
                .child(tab_strip),
        };
        let root = self.parts.apply_part(TabsPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}
