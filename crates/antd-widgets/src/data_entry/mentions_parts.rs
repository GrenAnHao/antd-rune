//! Sub-part contracts, rich option models, and popup/extraction helpers for [`Mentions`](super::Mentions).

use std::rc::Rc;

use rune::{AnyPressHandler, Color, Cursor, El, ScrollSpec, Tx, TxHandler, col, el, row, text};

use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::icons::AntIcon;
use crate::primitives::{MotionPrimitives, PartModifiers, Slot};
use crate::types::Placement;

/// Customizable sub-parts of [`Mentions`](super::Mentions) exposed via [`PartModifiers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MentionsPart {
    Root,
    Box,
    TextArea,
    ClearButton,
    Popup,
    OptionRow,
    Empty,
}

/// Extracted mention token parsed by [`Mentions::get_mentions`](super::Mentions::get_mentions).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionEntity {
    pub prefix: String,
    pub value: String,
}

/// Suggestion option for [`Mentions`](super::Mentions), supporting rich [`Slot`] labels.
#[derive(Clone)]
pub struct MentionOption {
    pub value: String,
    pub label: Slot,
    pub disabled: bool,
}

impl MentionOption {
    pub fn new(value: impl Into<String>) -> Self {
        let v = value.into();
        Self {
            label: Slot::Text(v.clone()),
            value: v,
            disabled: false,
        }
    }

    pub fn label(mut self, label: impl Into<Slot>) -> Self {
        self.label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn search_text(&self) -> &str {
        self.label.search_text().unwrap_or(self.value.as_str())
    }
}

impl From<&str> for MentionOption {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for MentionOption {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

pub type MentionFilterFn = Rc<dyn Fn(&str, &MentionOption) -> bool>;
pub type MentionSearchHandler = Rc<dyn Fn(rune::StateAccess<'_>, &str, &str, &mut Tx)>;
pub type MentionPopupRender = Rc<dyn Fn(&UiCtx, El) -> El>;

#[derive(Clone, Debug, Default)]
pub(crate) struct MentionsUiState {
    pub(crate) dismissed_sig: Option<(usize, usize)>,
    pub(crate) active_idx: Option<usize>,
    pub(crate) edit: Option<rune::TextEdit>,
    pub(crate) box_rect: Option<[f32; 4]>,
}

pub(crate) fn find_active_mention<'a>(
    text_str: &'a str,
    prefixes: &'a [String],
    split: &str,
) -> Option<(usize, &'a str, &'a str)> {
    let mut best: Option<(usize, &'a str, &'a str)> = None;
    for pref in prefixes {
        if pref.is_empty() {
            continue;
        }
        if let Some(idx) = text_str.rfind(pref.as_str()) {
            let valid_start = idx == 0
                || split.is_empty()
                || text_str[..idx].ends_with(split)
                || text_str[..idx].chars().next_back().is_some_and(char::is_whitespace);
            if !valid_start {
                continue;
            }
            let after = &text_str[idx + pref.len()..];
            let has_delim = after.chars().any(char::is_whitespace)
                || (!split.is_empty() && split != " " && after.contains(split));
            if !has_delim && best.is_none_or(|(b_idx, _, _)| idx > b_idx) {
                best = Some((idx, pref.as_str(), after));
            }
        }
    }
    best
}

pub(crate) fn extract_mentions_from_text(
    text_str: &str,
    prefixes: &[&str],
    split: &str,
) -> Vec<MentionEntity> {
    let mut out = Vec::new();
    let mut i = 0usize;
    let bytes = text_str.as_bytes();
    while i < bytes.len() {
        let rest = &text_str[i..];
        let matched_pref = prefixes.iter().copied().find(|p| !p.is_empty() && rest.starts_with(p));
        let valid_boundary = i == 0
            || text_str[..i].chars().next_back().is_some_and(char::is_whitespace)
            || (!split.is_empty() && text_str[..i].ends_with(split));
        if let Some(pref) = matched_pref
            && valid_boundary
        {
            let after = &text_str[i + pref.len()..];
            let end_offset = after
                .char_indices()
                .find(|&(off, ch)| {
                    ch.is_whitespace() || (!split.is_empty() && after[off..].starts_with(split))
                })
                .map(|(off, _)| off)
                .unwrap_or(after.len());
            let val = &after[..end_offset];
            if !val.is_empty() {
                out.push(MentionEntity {
                    prefix: pref.to_owned(),
                    value: val.to_owned(),
                });
            }
            i += pref.len() + end_offset;
            continue;
        }
        if let Some(ch) = rest.chars().next() {
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

pub(crate) fn step_mention_enabled(
    items: &[MentionOption],
    cur: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let enabled: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, o)| !o.disabled)
        .map(|(i, _)| i)
        .collect();
    if enabled.is_empty() {
        return None;
    }
    let pos = cur.and_then(|c| enabled.iter().position(|&i| i == c));
    let next_pos = match pos {
        Some(p) => (p as isize + delta).rem_euclid(enabled.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => enabled.len() - 1,
    };
    Some(enabled[next_pos])
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_mentions_popup(
    cx: &UiCtx,
    widget_key: &str,
    box_key: String,
    input_key: String,
    placement: Placement,
    pref: &str,
    loading: bool,
    matches: Vec<MentionOption>,
    active_idx: Option<usize>,
    not_found: Option<Slot>,
    popup_render: Option<MentionPopupRender>,
    parts: &PartModifiers<MentionsPart>,
    emit_pick: Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>,
    close_handler: TxHandler,
) -> El {
    let theme = cx.theme();
    let mut list = col()
        .w_full()
        .max_h(250.0)
        .gap(2.0)
        .scroll(ScrollSpec { stick_bottom: false });

    if loading && matches.is_empty() {
        let load_el = row()
            .w_full()
            .h(32.0)
            .px(12.0)
            .center()
            .gap(6.0)
            .child(
                AntIcon::new(&crate::icons::LOADING)
                    .size(14.0)
                    .color(theme.primary.base)
                    .spin(true)
                    .build(cx),
            );
        list = list.child(parts.apply_part(MentionsPart::Empty, load_el, theme));
    } else if matches.is_empty() {
        let empty = if let Some(slot) = not_found {
            el().w_full().py(12.0).center().child(slot.render_el(cx))
        } else {
            row()
                .w_full()
                .h(32.0)
                .px(12.0)
                .center()
                .child(
                    text(cx.locale().select.not_found.clone())
                        .font(theme.font_sm())
                        .color(theme.color_text_disabled),
                )
        };
        list = list.child(parts.apply_part(MentionsPart::Empty, empty, theme));
    } else {
        for (i, opt) in matches.into_iter().enumerate() {
            let highlighted = active_idx == Some(i) && !opt.disabled;
            let row_fg = if opt.disabled {
                theme.color_text_disabled
            } else {
                theme.color_text
            };
            let label_node = if opt.label.is_text() {
                let text_lbl = opt.label.as_text().unwrap_or(&opt.value);
                let display = if text_lbl == opt.value {
                    format!("{pref}{text_lbl}")
                } else {
                    text_lbl.to_owned()
                };
                text(display).font(theme.font_base()).color(row_fg)
            } else {
                opt.label.render_styled(cx, theme.font_base(), row_fg)
            };

            let mut item_row = row()
                .key(format!("{widget_key}/m-{i}"))
                .role("option")
                .label(format!("{pref}{}", opt.value))
                .disabled(opt.disabled)
                .w_full()
                .h(32.0)
                .px(12.0)
                .center_y()
                .radius(theme.border_radius_sm)
                .fill(if highlighted {
                    theme.color_fill_tertiary
                } else {
                    Color::TRANSPARENT
                })
                .cursor(if opt.disabled {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                })
                .preserve_focus_on_press(true)
                .keyboard_focus_only()
                .child(label_node);
            if !opt.disabled {
                let u = opt.value;
                let ph = emit_pick.clone();
                item_row = item_row
                    .hover_fill(theme.color_fill_tertiary)
                    .on_press(TxHandler::from_erased(move |s, tx| ph(s, &u, tx)));
            }
            list = list.child(parts.apply_part(MentionsPart::OptionRow, item_row, theme));
        }
    }

    let body = if let Some(render_p) = popup_render {
        render_p(cx, list)
    } else {
        list
    };

    let (side, align) = placement.to_side_align();
    let k_any = widget_key.to_owned();
    let cl_any = close_handler.clone();
    let store_any = cx.store().clone();
    let scope_any = cx.scope().to_owned();
    let mut popup = col()
        .key(format!("{widget_key}/popup"))
        .role("listbox")
        .hit()
        .preserve_focus_on_press(true)
        .on_press(TxHandler::any(|tx: &mut Tx| tx.live_only()))
        .min_w(180.0)
        .padding(theme.padding_xxs)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .anchored_fit(box_key, side, align, 4.0)
        .focus_return(input_key)
        .on_escape_handler(close_handler)
        .on_any_press_handler(AnyPressHandler::from_erased(move |s, _btn, ev, tx| {
            let in_popup = ev.x >= 0.0 && ev.y >= 0.0 && ev.x <= ev.w && ev.y <= ev.h;
            let in_box = store_any
                .get::<MentionsUiState>(&scope_any, &k_any)
                .and_then(|st| st.box_rect)
                .is_some_and(|[x, y, w, h]| {
                    ev.window_x >= x
                        && ev.window_x <= x + w
                        && ev.window_y >= y
                        && ev.window_y <= y + h
                });
            if !in_popup && !in_box {
                cl_any.call(s, tx);
            } else {
                tx.live_only();
            }
        }))
        .child(body);
    popup = MotionPrimitives::popup_transition(popup, placement, theme);
    if theme.dark {
        popup = popup.border(1.0, theme.color_border_secondary);
    }
    popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);
    parts.apply_part(MentionsPart::Popup, popup, theme)
}
