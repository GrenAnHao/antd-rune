//! Semantic part identifiers, custom tab-bar render context, and keyboard roving focus helpers
//! for [`Tabs`](super::Tabs).

use std::rc::Rc;

use rune::{El, Key, KeyEvent, KeyHandler, StateAccess, Tx};

use crate::context::UiCtx;
use crate::store::WidgetStore;

use super::{TabPosition, TabsActiveState, TabsType};

/// Sub-part identifiers for `Tabs` styling overrides via `PartModifiers<TabsPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabsPart {
    Root,
    TabBar,
    TabItem,
    Indicator,
    AddButton,
    RemoveButton,
    Content,
    ExtraLeft,
    ExtraRight,
}

/// Metadata passed into `Tabs::custom_tab_bar` (`renderTabBar` slot).
#[derive(Clone, Debug)]
pub struct TabsBarContext {
    pub active_key: String,
    pub position: TabPosition,
    pub tabs_type: TabsType,
    pub centered: bool,
    pub panes: Vec<(String, String)>,
}

pub(crate) type TabChangeCb = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
pub(crate) type CustomTabBarFn = Rc<dyn Fn(&TabsBarContext, El, &UiCtx) -> El>;
pub(crate) type TabNodeRenderFn = Rc<dyn Fn(&str, El, &UiCtx) -> El>;

pub(crate) fn make_tab_key_handler(
    tabs_id: String,
    pane_key: String,
    enabled_keys: Vec<String>,
    vertical: bool,
    store: WidgetStore,
    scope: String,
    chg_h: Option<TabChangeCb>,
) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
        if enabled_keys.is_empty() {
            return false;
        }
        let target: Option<&str> = match &ev.key {
            Key::Left if !vertical => {
                if let Some(pos) = enabled_keys.iter().position(|k| k == &pane_key) {
                    let prev = (pos + enabled_keys.len() - 1) % enabled_keys.len();
                    Some(enabled_keys[prev].as_str())
                } else {
                    enabled_keys.first().map(String::as_str)
                }
            }
            Key::Right if !vertical => {
                if let Some(pos) = enabled_keys.iter().position(|k| k == &pane_key) {
                    let next = (pos + 1) % enabled_keys.len();
                    Some(enabled_keys[next].as_str())
                } else {
                    enabled_keys.first().map(String::as_str)
                }
            }
            Key::Up if vertical => {
                if let Some(pos) = enabled_keys.iter().position(|k| k == &pane_key) {
                    let prev = (pos + enabled_keys.len() - 1) % enabled_keys.len();
                    Some(enabled_keys[prev].as_str())
                } else {
                    enabled_keys.first().map(String::as_str)
                }
            }
            Key::Down if vertical => {
                if let Some(pos) = enabled_keys.iter().position(|k| k == &pane_key) {
                    let next = (pos + 1) % enabled_keys.len();
                    Some(enabled_keys[next].as_str())
                } else {
                    enabled_keys.first().map(String::as_str)
                }
            }
            Key::Home => enabled_keys.first().map(String::as_str),
            Key::End => enabled_keys.last().map(String::as_str),
            Key::Enter => Some(pane_key.as_str()),
            Key::Text(c) if c == " " => Some(pane_key.as_str()),
            _ => None,
        };

        let Some(next_key) = target else {
            return false;
        };
        if let Some(ref cb) = chg_h {
            cb(s, next_key, tx);
        } else {
            store.set(&scope, &tabs_id, TabsActiveState(next_key.to_owned()));
        }
        tx.focus(format!("{tabs_id}/tab-{next_key}"), true);
        true
    })
}
