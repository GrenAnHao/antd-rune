//! Sub-parts, tab bar with smooth sliding ink bar, 2D-aligned `CardGrid`, and footer actions
//! for [`Card`](super::Card).

use rune::{Anim, Cursor, El, Key, KeyEvent, KeyHandler, TextStyle, Tx, TxHandler, el, row, text};
use rune_headless::StrHandler;

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::store::WidgetStore;
use crate::theme::AntThemeExt;
use crate::types::ComponentSize;

/// Semantic sub-parts of [`super::Card`] customisable via [`PartModifiers<CardPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardPart {
    Root,
    Header,
    Title,
    Extra,
    Cover,
    Body,
    Actions,
    Tabs,
}

/// Grid cell entry inside a grid [`super::Card`] (`card/demo/grid-card.tsx`).
#[derive(Clone)]
pub struct CardGrid {
    pub key: Option<String>,
    pub width_pct: f32,
    pub hoverable: bool,
    pub child: El,
}

impl CardGrid {
    pub fn new(child: El) -> Self {
        Self {
            key: None,
            width_pct: 25.0,
            hoverable: true,
            child,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Percentage width within a 100%-wide grid row (default `25.0` = 4 columns).
    pub fn width_pct(mut self, pct: f32) -> Self {
        self.width_pct = pct.clamp(5.0, 100.0);
        self
    }

    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
    }
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CardTabState(pub String);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct CardHoverState(pub bool);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct CardGridHoverState(pub Option<usize>);

fn make_card_tab_key_handler(
    card_key: String,
    tab_key: String,
    enabled_keys: Vec<String>,
    store: WidgetStore,
    scope: String,
    on_tab_change: Option<StrHandler>,
) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev: &KeyEvent, tx: &mut Tx| {
        if enabled_keys.is_empty() {
            return false;
        }
        let target: Option<&str> = match &ev.key {
            Key::Left => enabled_keys
                .iter()
                .position(|k| k == &tab_key)
                .map(|pos| enabled_keys[(pos + enabled_keys.len() - 1) % enabled_keys.len()].as_str())
                .or_else(|| enabled_keys.first().map(String::as_str)),
            Key::Right => enabled_keys
                .iter()
                .position(|k| k == &tab_key)
                .map(|pos| enabled_keys[(pos + 1) % enabled_keys.len()].as_str())
                .or_else(|| enabled_keys.first().map(String::as_str)),
            Key::Home => enabled_keys.first().map(String::as_str),
            Key::End => enabled_keys.last().map(String::as_str),
            Key::Enter => Some(tab_key.as_str()),
            Key::Text(c) if c == " " => Some(tab_key.as_str()),
            _ => None,
        };
        let Some(next_key) = target else {
            return false;
        };
        if let Some(ref cb) = on_tab_change {
            cb(s, next_key, tx);
        } else {
            store.set(&scope, &card_key, CardTabState(next_key.to_owned()));
        }
        tx.focus(format!("{card_key}/tab-{next_key}"), true);
        true
    })
}

pub(super) struct CardTabBarCfg<'a> {
    pub card_key: &'a str,
    pub active_tab: &'a str,
    pub tab_list: Vec<CardTab>,
    pub tab_size: ComponentSize,
    pub pad: f32,
    pub tab_extra: Option<El>,
    pub on_tab_change: Option<StrHandler>,
    pub parts: &'a PartModifiers<CardPart>,
}

/// Builds the card header's interactive tab strip with smooth zero-overshoot ink indicator
/// and keyboard roving focus.
pub(super) fn build_card_tab_bar(cx: &UiCtx, cfg: CardTabBarCfg<'_>) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();

    let (tab_py, label_font, icon_sz, tab_gap) = match cfg.tab_size {
        ComponentSize::Small => (8.0, theme.font_base(), 13.0, 24.0),
        ComponentSize::Middle => (
            12.0,
            theme.font_base(),
            14.0,
            if theme.compact { 24.0 } else { 32.0 },
        ),
        ComponentSize::Large => (
            16.0,
            theme.font_lg(),
            15.0,
            if theme.compact { 24.0 } else { 32.0 },
        ),
    };
    let active_font = TextStyle::new(label_font.size, 500.0).lh(label_font.line_height);
    let ink_anim = if theme.motion {
        crate::motion::slide_anim(theme)
    } else {
        Anim::INSTANT
    };

    let enabled_keys: Vec<String> = cfg
        .tab_list
        .iter()
        .filter(|t| !t.disabled)
        .map(|t| t.key.clone())
        .collect();

    let mut tabs_row = row().gap(tab_gap).center_y();
    for tab in cfg.tab_list {
        let is_act = tab.key == cfg.active_tab;
        let fg = if tab.disabled {
            theme.color_text_disabled
        } else if is_act {
            theme.primary.base
        } else {
            theme.color_text
        };

        let mut item = row()
            .key(format!("{}/tab-{}", cfg.card_key, tab.key))
            .role("tab")
            .label(tab.label.clone())
            .a11y_selected(is_act)
            .gap(6.0)
            .center_y()
            .py(tab_py)
            .focusable(!tab.disabled)
            .keyboard_focus_only();

        if let Some(ic) = tab.icon {
            let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
            if !tab.disabled && !is_act {
                ic_b = ic_b.group_color(theme.primary.hover);
            }
            item = item.child(ic_b.build(cx));
        }

        let mut lbl = text(tab.label)
            .font(if is_act { active_font } else { label_font })
            .color(fg);
        if !tab.disabled && !is_act {
            lbl = lbl.group_color(theme.primary.hover);
        }
        item = item.child(lbl);

        if is_act {
            let mut ink = el()
                .key(format!("{}/ink/{}", cfg.card_key, tab.key))
                .matched(format!("card-tabs-ink:{}", cfg.card_key))
                .matched_motion(ink_anim.clone())
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(2.0)
                .fill(theme.components.tabs_ink_bar_color)
                .inert();
            if theme.motion {
                ink = ink.animated_changes();
            }
            item = item.child(ink);
        }

        if tab.disabled {
            item = item.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            item = item.hover_group_pointer().cursor(Cursor::Pointer);
            let kb_handler = make_card_tab_key_handler(
                cfg.card_key.to_owned(),
                tab.key.clone(),
                enabled_keys.clone(),
                store.clone(),
                scope.to_owned(),
                cfg.on_tab_change.clone(),
            );
            item = item.on_key_handler(kb_handler);
            let tk = tab.key;
            if let Some(cb) = cfg.on_tab_change.clone() {
                item = item.on_press(TxHandler::from_erased(move |s, tx| cb(s, &tk, tx)));
            } else {
                let st = store.clone();
                let sc = scope.to_owned();
                let ck = cfg.card_key.to_owned();
                item = item.on_press(TxHandler::from_erased(move |_, tx| {
                    st.set(&sc, &ck, CardTabState(tk.clone()));
                    tx.instant();
                }));
            }
        }
        tabs_row = tabs_row.child(item);
    }

    let mut tab_bar = row()
        .w_full()
        .px(cfg.pad)
        .gap(tab_gap)
        .center_y()
        .justify_between()
        .child(tabs_row);
    if let Some(tex) = cfg.tab_extra {
        tab_bar = tab_bar.child(el().color(theme.color_text).child(tex));
    }
    cfg.parts.apply_part(CardPart::Tabs, tab_bar, theme)
}

/// Renders equal-percentage-width `CardGrid` rows with hairline alignment and floating hover card shadow.
pub(super) fn build_card_grid_body(cx: &UiCtx, card_key: &str, grids: Vec<CardGrid>) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let grid_hover_key = format!("{card_key}/grid-hover");
    let hovered_idx = store
        .get::<CardGridHoverState>(scope, &grid_hover_key)
        .unwrap_or_default()
        .0;

    let mut grid_rows: Vec<Vec<CardGrid>> = Vec::new();
    let mut cur_row: Vec<CardGrid> = Vec::new();
    let mut used_pct = 0.0f32;
    for g in grids {
        if !cur_row.is_empty() && used_pct + g.width_pct > 100.01 {
            grid_rows.push(std::mem::take(&mut cur_row));
            used_pct = 0.0;
        }
        used_pct += g.width_pct;
        cur_row.push(g);
    }
    if !cur_row.is_empty() {
        grid_rows.push(cur_row);
    }

    let total_rows = grid_rows.len();
    let mut grid_col = rune::col().w_full();
    let mut flat_idx = 0usize;
    for (ri, r_cells) in grid_rows.into_iter().enumerate() {
        let mut row_el = row().w_full().items_stretch();
        let mut sum_pct = 0.0f32;
        let row_len = r_cells.len();
        let mut row_has_hover = false;

        for (ci, g) in r_cells.into_iter().enumerate() {
            let idx = flat_idx;
            flat_idx += 1;
            sum_pct += g.width_pct;
            let right_b = if ci + 1 < row_len || sum_pct < 99.5 { 1.0 } else { 0.0 };
            let bot_b = if ri + 1 < total_rows { 1.0 } else { 0.0 };
            let is_hov = g.hoverable && hovered_idx == Some(idx);
            if is_hov {
                row_has_hover = true;
            }

            let mut cell = el()
                .w_frac(g.width_pct / 100.0)
                .min_w(0.0)
                .padding(theme.components.card_padding_lg)
                .center()
                .fill(theme.color_bg_container)
                .border_sides([0.0, right_b, bot_b, 0.0], theme.color_border_secondary)
                .border_layout()
                .child(g.child);
            if let Some(gk) = g.key {
                cell = cell.key(gk);
            }
            if g.hoverable {
                let st_h = store.clone();
                let sc_h = scope.to_owned();
                let hk_h = grid_hover_key.clone();
                cell = cell
                    .cursor(Cursor::Pointer)
                    .on_hover_change_any(move |inside, tx| {
                        let _ = st_h.update::<CardGridHoverState>(
                            &sc_h,
                            &hk_h,
                            CardGridHoverState::default,
                            |s| {
                                if inside {
                                    s.0 = Some(idx);
                                } else if s.0 == Some(idx) {
                                    s.0 = None;
                                }
                            },
                        );
                        tx.instant();
                    });
                if is_hov {
                    cell = theme.apply_shadow(cell, &theme.box_shadow_card).raise();
                }
            }
            row_el = row_el.child(cell);
        }

        if sum_pct < 99.5 {
            row_el = row_el.child(el().w_frac((100.0 - sum_pct) / 100.0).min_w(0.0));
        }
        if row_has_hover {
            row_el = row_el.paint_order(1);
        }
        grid_col = grid_col.child(row_el);
    }
    grid_col
}

/// Renders the footer actions bar with vertical dividers and primary-blue hover tint group.
pub(super) fn build_card_actions(
    cx: &UiCtx,
    actions: Vec<El>,
    parts: &PartModifiers<CardPart>,
) -> El {
    let theme = cx.theme();
    let r = theme.border_radius_lg;
    let len = actions.len();
    let mut act_row = row()
        .w_full()
        .h(46.0)
        .py(12.0)
        .corners([0.0, 0.0, r, r])
        .fill(theme.color_bg_container)
        .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary);
    for (idx, act) in actions.into_iter().enumerate() {
        let mut cell = el()
            .w(0.0)
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .center()
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .color(theme.color_text_secondary)
            .child(act);
        if idx + 1 < len {
            cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
        }
        act_row = act_row.child(cell);
    }
    parts.apply_part(CardPart::Actions, act_row, theme)
}
