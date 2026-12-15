//! Ant Design `Card`, `CardMeta`, `CardType` (`Default` / `Inner`), and interactive `CardTab` bar (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::{ComponentSize, Variant};

#[derive(Clone, Debug, PartialEq, Eq)]
struct CardTabState(String);

/// Surface nesting style of `Card` (`Default` or `Inner` matching Ant Design `type="inner"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardType {
    #[default]
    Default,
    Inner,
}

/// One tab entry in a tabbed `Card` (`tabList`).
#[derive(Clone)]
pub struct CardTab {
    pub key: String,
    pub label: String,
    pub icon: Option<IconSource>,
    pub disabled: bool,
}

impl CardTab {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Ant Design `Card` container with title, extra, cover, actions, inner type, tabs, loading, and hover elevation.
pub struct Card {
    key: Option<String>,
    title: Option<String>,
    extra: Option<El>,
    cover: Option<El>,
    actions: Vec<El>,
    body: Vec<El>,
    tab_list: Vec<CardTab>,
    active_tab_key: Option<String>,
    tab_extra: Option<El>,
    on_tab_change: Option<StrHandler>,
    size: ComponentSize,
    card_type: CardType,
    variant: Variant,
    hoverable: bool,
    loading: bool,
}

impl Card {
    pub fn new() -> Self {
        Self {
            key: None,
            title: None,
            extra: None,
            cover: None,
            actions: Vec::new(),
            body: Vec::new(),
            tab_list: Vec::new(),
            active_tab_key: None,
            tab_extra: None,
            on_tab_change: None,
            size: ComponentSize::Middle,
            card_type: CardType::Default,
            variant: Variant::Outlined,
            hoverable: false,
            loading: false,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(extra);
        self
    }

    pub fn cover(mut self, cover: El) -> Self {
        self.cover = Some(cover);
        self
    }

    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.body.extend(children);
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = size;
        self
    }

    pub fn card_type(mut self, ty: CardType) -> Self {
        self.card_type = ty;
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Configures tabbed card header (`card/demo/tabs.tsx`).
    pub fn tab_list(mut self, tabs: Vec<CardTab>) -> Self {
        self.tab_list = tabs;
        self
    }

    pub fn active_tab_key(mut self, key: impl Into<String>) -> Self {
        self.active_tab_key = Some(key.into());
        self
    }

    pub fn tab_extra(mut self, extra: El) -> Self {
        self.tab_extra = Some(extra);
        self
    }

    pub fn on_tab_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_tab_change = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let is_sm = self.size == ComponentSize::Small;
        let is_inner = self.card_type == CardType::Inner;
        let pad = if is_sm { 12.0 } else { theme.components.card_padding_lg };
        let body_py = if is_sm { 12.0 } else if is_inner { 16.0 } else { pad };
        let hdr_h = if is_sm { 38.0 } else if is_inner { 46.0 } else { 56.0 };
        let sel_tint = theme.primary.base.alpha(0.22);
        let card_key_str = self.key.clone().unwrap_or_else(|| "card".into());

        let mut card = col()
            .w_full()
            .radius(theme.border_radius_lg)
            .clip_rounded(theme.border_radius_lg)
            .fill(theme.color_bg_container);
        if let Some(key) = self.key {
            card = card.key(key);
        }
        if self.variant != Variant::Borderless {
            card = card.border(1.0, theme.color_border_secondary).border_layout();
        } else if !self.hoverable {
            card = theme.apply_shadow(card, &theme.box_shadow_tertiary);
        }
        if self.hoverable {
            card = theme
                .apply_shadow(card, &theme.box_shadow_tertiary)
                .hover_border(Color::TRANSPARENT)
                .cursor(Cursor::Pointer);
        }

        let has_title_row = self.title.is_some() || self.extra.is_some();
        let has_tabs = !self.tab_list.is_empty();

        if has_title_row || has_tabs {
            let mut hdr_wrap = col()
                .w_full()
                .fill(if is_inner { theme.color_fill_alter } else { Color::TRANSPARENT })
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);

            if has_title_row {
                let mut hdr = row()
                    .w_full()
                    .min_h(if has_tabs { 46.0 } else { hdr_h })
                    .px(pad)
                    .center_y()
                    .justify_between();
                if let Some(t) = self.title {
                    hdr = hdr.child(
                        text(t)
                            .font(if is_sm || is_inner { theme.font_strong() } else { theme.font_lg_strong() })
                            .color(theme.color_text)
                            .selectable(true)
                            .selection_color(sel_tint),
                    );
                } else {
                    hdr = hdr.child(rune::spacer());
                }
                if let Some(ex) = self.extra {
                    hdr = hdr.child(ex);
                }
                hdr_wrap = hdr_wrap.child(hdr);
            }

            if has_tabs {
                let default_tab = self.tab_list.first().map(|t| t.key.clone()).unwrap_or_default();
                let active_tab = if self.on_tab_change.is_some() {
                    self.active_tab_key.clone().unwrap_or(default_tab)
                } else {
                    store
                        .get::<CardTabState>(scope, &card_key_str)
                        .map(|st| st.0)
                        .or_else(|| self.active_tab_key.clone())
                        .unwrap_or(default_tab)
                };

                let mut tab_bar = row().w_full().px(pad).gap(24.0).center_y().justify_between();
                let mut tabs_row = row().gap(24.0).center_y();
                for tab in self.tab_list {
                    let is_act = tab.key == active_tab;
                    let fg = if tab.disabled {
                        theme.color_text_disabled
                    } else if is_act {
                        theme.primary.base
                    } else {
                        theme.color_text
                    };
                    let mut btn = row()
                        .key(format!("{card_key_str}/tab-{}", tab.key))
                        .role("tab")
                        .label(tab.label.clone())
                        .a11y_selected(is_act)
                        .gap(6.0)
                        .center_y()
                        .py(if is_sm { 8.0 } else { 12.0 })
                        .border_sides(
                            [0.0, 0.0, 2.0, 0.0],
                            if is_act { theme.primary.base } else { Color::TRANSPARENT },
                        )
                        .focusable(!tab.disabled)
                        .keyboard_focus_only();
                    if let Some(ic) = tab.icon {
                        let mut ic_b = AntIcon::new(ic).size(if is_sm { 13.0 } else { 14.0 }).color(fg);
                        if !tab.disabled && !is_act {
                            ic_b = ic_b.group_color(theme.primary.hover);
                        }
                        btn = btn.child(ic_b.build(cx));
                    }
                    let mut lbl = text(tab.label)
                        .font(if is_sm { theme.font_base() } else { theme.font_lg() })
                        .color(fg);
                    if tab.disabled {
                        btn = btn.disabled(true).cursor(Cursor::NotAllowed);
                    } else {
                        btn = btn.hover_group_pointer().cursor(Cursor::Pointer);
                        if !is_act {
                            lbl = lbl.group_color(theme.primary.hover);
                        }
                        let tk = tab.key.clone();
                        if let Some(cb) = self.on_tab_change.clone() {
                            btn = btn.on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, &tk, tx)));
                        } else {
                            let st = store.clone();
                            let sc = scope.to_owned();
                            let ck = card_key_str.clone();
                            btn = btn.on_press(rune::TxHandler::from_erased(move |_, _| {
                                st.set(&sc, &ck, CardTabState(tk.clone()));
                            }));
                        }
                    }
                    tabs_row = tabs_row.child(btn.child(lbl));
                }
                tab_bar = tab_bar.child(tabs_row);
                if let Some(tex) = self.tab_extra {
                    tab_bar = tab_bar.child(tex);
                }
                hdr_wrap = hdr_wrap.child(tab_bar);
            }
            card = card.child(hdr_wrap);
        }

        if let Some(cover) = self.cover {
            card = card.child(cover);
        }

        let body_el = if self.loading {
            col()
                .w_full()
                .px(pad)
                .py(body_py)
                .gap(10.0)
                .child(el().w(140.0).h(16.0).radius(4.0).fill(theme.color_fill_secondary))
                .child(el().w_full().h(14.0).radius(4.0).fill(theme.color_fill_secondary))
                .child(el().w(200.0).h(14.0).radius(4.0).fill(theme.color_fill_secondary))
        } else {
            col().w_full().px(pad).py(body_py).gap(8.0).children(self.body)
        };
        card = card.child(body_el);

        if !self.actions.is_empty() {
            let len = self.actions.len();
            let mut act_row = row()
                .w_full()
                .h(46.0)
                .py(12.0)
                .fill(theme.color_bg_container)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary);
            for (idx, act) in self.actions.into_iter().enumerate() {
                let mut cell = el().w(0.0).grow(1.0).min_w(0.0).h_full().center().child(act);
                if idx + 1 < len {
                    cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
                }
                act_row = act_row.child(cell);
            }
            card = card.child(act_row);
        }
        card
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

/// `Card.Meta` (avatar + title + description block).
pub struct CardMeta {
    avatar: Option<El>,
    title: String,
    description: Option<String>,
}

impl CardMeta {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            avatar: None,
            title: title.into(),
            description: None,
        }
    }

    pub fn avatar(mut self, av: El) -> Self {
        self.avatar = Some(av);
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sel_tint = theme.primary.base.alpha(0.22);
        let mut info = col().grow(1.0).min_w(0.0).gap(6.0).selection_group(true).child(
            text(self.title)
                .font(theme.font_lg_strong())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint),
        );
        if let Some(d) = self.description {
            info = info.child(
                text(d)
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
        }
        row()
            .w_full()
            .items_start()
            .gap(16.0)
            .children(self.avatar)
            .child(info)
    }
}
