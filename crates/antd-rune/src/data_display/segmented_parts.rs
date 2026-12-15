//! Semantic part identifiers and keyboard roving-focus helpers for [`Segmented`](super::Segmented).

use rune::{Key, KeyEvent, KeyHandler, Tx};
use rune_headless::StrHandler;

use crate::store::WidgetStore;

use super::SegmentedUiState;

/// Sub-part identifiers for `Segmented` styling overrides via `PartModifiers<SegmentedPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SegmentedPart {
    Root,
    Track,
    Thumb,
    Item,
    Icon,
    Label,
}

pub(crate) fn make_segmented_key_handler(
    seg_key: String,
    item_val: String,
    enabled_vals: Vec<String>,
    vertical: bool,
    store: WidgetStore,
    scope: String,
    on_change: Option<StrHandler>,
) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev: &KeyEvent, tx: &mut Tx| {
        if enabled_vals.is_empty() {
            return false;
        }
        let target: Option<&str> = match &ev.key {
            Key::Left if !vertical => {
                if let Some(pos) = enabled_vals.iter().position(|v| v == &item_val) {
                    let prev = (pos + enabled_vals.len() - 1) % enabled_vals.len();
                    Some(enabled_vals[prev].as_str())
                } else {
                    enabled_vals.first().map(String::as_str)
                }
            }
            Key::Right if !vertical => {
                if let Some(pos) = enabled_vals.iter().position(|v| v == &item_val) {
                    let next = (pos + 1) % enabled_vals.len();
                    Some(enabled_vals[next].as_str())
                } else {
                    enabled_vals.first().map(String::as_str)
                }
            }
            Key::Up if vertical => {
                if let Some(pos) = enabled_vals.iter().position(|v| v == &item_val) {
                    let prev = (pos + enabled_vals.len() - 1) % enabled_vals.len();
                    Some(enabled_vals[prev].as_str())
                } else {
                    enabled_vals.first().map(String::as_str)
                }
            }
            Key::Down if vertical => {
                if let Some(pos) = enabled_vals.iter().position(|v| v == &item_val) {
                    let next = (pos + 1) % enabled_vals.len();
                    Some(enabled_vals[next].as_str())
                } else {
                    enabled_vals.first().map(String::as_str)
                }
            }
            Key::Home => enabled_vals.first().map(String::as_str),
            Key::End => enabled_vals.last().map(String::as_str),
            Key::Enter => Some(item_val.as_str()),
            Key::Text(c) if c == " " => Some(item_val.as_str()),
            _ => None,
        };
        let Some(next_val) = target else {
            return false;
        };
        if let Some(ref cb) = on_change {
            cb(s, next_val, tx);
        } else {
            let v_owned = next_val.to_owned();
            store.update(&scope, &seg_key, SegmentedUiState::default, |st| {
                st.value = Some(v_owned);
            });
        }
        tx.focus(format!("{seg_key}/{next_val}"), true);
        true
    })
}
