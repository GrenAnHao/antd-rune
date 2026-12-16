//! Ant Design `Card`, `CardMeta`, `CardGrid`, `CardPart`, `CardType` (`Default` / `Inner`),
//! loading `Skeleton` body, and interactive `CardTab` bar (`Data Display`).

#[path = "card_parts.rs"]
mod card_parts;

pub use card_parts::{CardGrid, CardPart, CardTab, CardType};

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, spacer, text};
use rune_headless::StrHandler;

use card_parts::{
    CardHoverState, CardTabBarCfg, CardTabState, build_card_actions, build_card_grid_body,
    build_card_tab_bar,
};
use crate::context::UiCtx;
use crate::feedback::Skeleton;
use crate::primitives::PartModifiers;
use crate::theme::AntThemeExt;
use crate::types::{ComponentSize, Variant};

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
    tab_size: Option<ComponentSize>,
    tab_extra: Option<El>,
    on_tab_change: Option<StrHandler>,
    size: ComponentSize,
    card_type: CardType,
    variant: Variant,
    hoverable: bool,
    loading: bool,
    body_padding: Option<f32>,
    grids: Vec<CardGrid>,
    parts: PartModifiers<CardPart>,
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
            tab_size: None,
            tab_extra: None,
            on_tab_change: None,
            size: ComponentSize::Middle,
            card_type: CardType::Default,
            variant: Variant::Outlined,
            hoverable: false,
            loading: false,
            body_padding: None,
            grids: Vec::new(),
            parts: PartModifiers::default(),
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

    /// Overrides the header tab bar size (`tabProps={{ size }}`); defaults to `Large` (or `Small` on small cards).
    pub fn tab_size(mut self, size: ComponentSize) -> Self {
        self.tab_size = Some(size);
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

    /// Overrides the card body padding (`0.0` for flush grid/cover layouts).
    pub fn body_padding(mut self, pad: f32) -> Self {
        self.body_padding = Some(pad.max(0.0));
        self
    }

    /// Appends a [`CardGrid`] cell inside the card body (`card/demo/grid-card.tsx`).
    pub fn grid(mut self, grid: CardGrid) -> Self {
        self.grids.push(grid);
        self
    }

    /// Appends multiple [`CardGrid`] cells inside the card body.
    pub fn grids(mut self, grids: impl IntoIterator<Item = CardGrid>) -> Self {
        self.grids.extend(grids);
        self
    }

    /// Customises semantic sub-parts (`Root`, `Header`, `Title`, `Extra`, `Cover`, `Body`, `Actions`, `Tabs`).
    pub fn parts(mut self, parts: PartModifiers<CardPart>) -> Self {
        self.parts = parts;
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
        let hdr_h = if is_sm { 38.0 } else { 56.0 };
        let sel_tint = theme.primary.base.alpha(0.22);
        let r = theme.border_radius_lg;
        let card_key_str = self.key.clone().unwrap_or_else(|| "card".into());
        let has_title_row = self.title.is_some() || self.extra.is_some();
        let has_tabs = !self.tab_list.is_empty();
        let has_header = has_title_row || has_tabs;
        let has_grids = !self.grids.is_empty();

        let hover_store_key = format!("{card_key_str}/card-hover");
        let card_hovered = self.hoverable
            && store
                .get::<CardHoverState>(scope, &hover_store_key)
                .unwrap_or_default()
                .0;

        let mut card = col().w_full().fill(theme.color_bg_container);
        card = if has_grids {
            if has_header {
                card.corners([r, r, 0.0, 0.0])
            } else {
                card.radius(0.0)
            }
        } else {
            card.radius(r)
        };
        if let Some(key) = self.key {
            card = card.key(key);
        }
        if self.variant != Variant::Borderless {
            let bc = if card_hovered { Color::TRANSPARENT } else { theme.color_border_secondary };
            card = card.border(1.0, bc).border_layout();
            if card_hovered {
                card = theme.apply_shadow(card, &theme.box_shadow_card);
            }
        } else if card_hovered {
            card = theme.apply_shadow(card, &theme.box_shadow_card);
        } else {
            card = theme.apply_shadow(card, &theme.box_shadow_tertiary);
        }
        if self.hoverable {
            let st_h = store.clone();
            let sc_h = scope.to_owned();
            let hk_h = hover_store_key;
            card = card.cursor(Cursor::Pointer).on_hover_change_any(move |inside, tx| {
                st_h.set(&sc_h, &hk_h, CardHoverState(inside));
                tx.instant();
            });
        }

        if has_header {
            let mut hdr_wrap = col()
                .w_full()
                .corners([r, r, 0.0, 0.0])
                .fill(if is_inner { theme.color_fill_alter } else { Color::TRANSPARENT })
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);

            if has_title_row {
                let mut hdr = row().w_full().px(pad).gap(12.0).center_y().justify_between();
                hdr = if has_tabs {
                    hdr.pt(if is_sm { 8.0 } else { 16.0 })
                } else {
                    hdr.min_h(hdr_h)
                };
                if let Some(t) = self.title {
                    let t_el = text(t)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate()
                        .font(if is_sm || is_inner { theme.font_strong() } else { theme.font_lg_strong() })
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint);
                    hdr = hdr.child(self.parts.apply_part(CardPart::Title, t_el, theme));
                } else {
                    hdr = hdr.child(spacer());
                }
                if let Some(ex) = self.extra {
                    let wrapped = el().color(theme.color_text).child(ex);
                    hdr = hdr.child(self.parts.apply_part(CardPart::Extra, wrapped, theme));
                }
                hdr_wrap = hdr_wrap.child(self.parts.apply_part(CardPart::Header, hdr, theme));
            }

            if has_tabs {
                let default_tab = self.tab_list.first().map(|t| t.key.clone()).unwrap_or_default();
                let controlled_active = self
                    .on_tab_change
                    .is_some()
                    .then(|| self.active_tab_key.clone())
                    .flatten();
                let active_tab = if let Some(ctrl) = controlled_active {
                    ctrl
                } else {
                    store
                        .get::<CardTabState>(scope, &card_key_str)
                        .map(|st| st.0)
                        .or_else(|| self.active_tab_key.clone())
                        .unwrap_or(default_tab)
                };
                let tab_sz = self.tab_size.unwrap_or(if is_sm {
                    ComponentSize::Small
                } else {
                    ComponentSize::Large
                });
                let tab_bar = build_card_tab_bar(
                    cx,
                    CardTabBarCfg {
                        card_key: &card_key_str,
                        active_tab: &active_tab,
                        tab_list: self.tab_list,
                        tab_size: tab_sz,
                        pad,
                        tab_extra: self.tab_extra,
                        on_tab_change: self.on_tab_change,
                        parts: &self.parts,
                    },
                );
                hdr_wrap = hdr_wrap.child(tab_bar);
            }
            card = card.child(hdr_wrap);
        }

        if let Some(cover) = self.cover {
            let cover_r = if has_header {
                0.0
            } else if self.variant != Variant::Borderless {
                (r - 1.0).max(0.0)
            } else {
                r
            };
            let cover_wrap = el().w_full().clip_corners([cover_r, cover_r, 0.0, 0.0]).child(cover);
            card = card.child(self.parts.apply_part(CardPart::Cover, cover_wrap, theme));
        }

        let eff_pad = self.body_padding.unwrap_or(if has_grids && !self.loading { 0.0 } else { pad });
        let eff_py = self.body_padding.unwrap_or(if has_grids && !self.loading { 0.0 } else { body_py });
        if self.loading || has_grids || !self.body.is_empty() {
            let body_el = if self.loading {
                col()
                    .w_full()
                    .px(eff_pad)
                    .py(eff_py)
                    .child(
                        el().w_full().py(14.0).child(
                            Skeleton::new().loading(true).active(true).title(false).rows(4).build(cx),
                        ),
                    )
            } else if has_grids {
                build_card_grid_body(cx, &card_key_str, self.grids)
            } else {
                col().w_full().px(eff_pad).py(eff_py).gap(8.0).children(self.body)
            };
            card = card.child(self.parts.apply_part(CardPart::Body, body_el, theme));
        }

        if !self.actions.is_empty() {
            card = card.child(build_card_actions(cx, self.actions, &self.parts));
        }
        let card = self.parts.apply_part(CardPart::Root, card, theme);
        self.parts.apply_root(card, theme)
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
    description_el: Option<El>,
}

impl CardMeta {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            avatar: None,
            title: title.into(),
            description: None,
            description_el: None,
        }
    }

    pub fn avatar(mut self, av: El) -> Self {
        self.avatar = Some(av);
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self.description_el = None;
        self
    }

    /// Supplies a custom rich description element (`Card.Meta` multi-paragraph or JSX content).
    pub fn description_el(mut self, el: El) -> Self {
        self.description_el = Some(el);
        self.description = None;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sel_tint = theme.primary.base.alpha(0.22);
        let mut info = col().grow(1.0).min_w(0.0).gap(8.0).selection_group(true).child(
            text(self.title)
                .w_full()
                .truncate()
                .font(theme.font_lg_strong())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint),
        );
        if let Some(d_el) = self.description_el {
            info = info.child(el().w_full().color(theme.color_text_tertiary).child(d_el));
        } else if let Some(d) = self.description {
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
