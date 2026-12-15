//! Rich content [`Slot`] abstraction supporting ergonomic string auto-conversion,
//! context-aware custom element rendering (`&UiCtx -> El`), and optional plain-text search metadata.

use std::borrow::Cow;
use std::fmt;
use std::rc::Rc;

use rune::{Color, El, TextStyle};

use crate::context::UiCtx;

/// Rich UI content slot supporting zero-boilerplate plain text (`From<&str>` / `From<String>`)
/// and context-aware custom renderers (`Slot::render(|cx| -> El)`).
///
/// Custom renderers may attach `.with_search_text(...)` so searchable/accessible widgets (`Select`,
/// `Menu`, `Tree`, `Transfer`, `Button`) can still filter options and generate accessible labels
/// even when the visual subtree contains badges, icons, or arbitrary layout.
///
/// # Example
///
/// ```rust
/// use antd_primitives::UiCtx;
/// use antd_primitives::primitives::Slot;
/// use antd_primitives::theme::AntTheme;
/// use rune::{row, text};
///
/// fn label_slot(slot: impl Into<Slot>) -> Slot {
///     slot.into()
/// }
///
/// let cx = UiCtx::standalone(&AntTheme::light());
///
/// // 1. Zero-boilerplate string literal conversion
/// let simple = label_slot("Confirm");
/// assert_eq!(simple.search_text(), Some("Confirm"));
/// let _el1 = simple.render_el(&cx);
///
/// // 2. Context-aware custom renderer with search metadata
/// let rich = Slot::render(|ctx| {
///     row().gap(4.0).child(text("Confirm").color(ctx.theme().primary.base))
/// })
/// .with_search_text("Confirm");
/// assert_eq!(rich.search_text(), Some("Confirm"));
/// let _el2 = rich.render_el(&cx);
/// ```
#[derive(Clone)]
pub enum Slot {
    /// Plain text rendered with active theme typography unless overridden by caller styling.
    Text(String),
    /// Custom context-aware element renderer with optional plain-text search/a11y metadata.
    Custom {
        render: Rc<dyn Fn(&UiCtx) -> El>,
        search_text: Option<String>,
    },
}

impl Default for Slot {
    fn default() -> Self {
        Self::Text(String::new())
    }
}

impl fmt::Debug for Slot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(s) => f.debug_tuple("Slot::Text").field(s).finish(),
            Self::Custom { search_text, .. } => f
                .debug_struct("Slot::Custom")
                .field("search_text", search_text)
                .finish(),
        }
    }
}

impl From<&str> for Slot {
    #[inline]
    fn from(s: &str) -> Self {
        Self::Text(s.to_owned())
    }
}

impl From<String> for Slot {
    #[inline]
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}

impl From<&String> for Slot {
    #[inline]
    fn from(s: &String) -> Self {
        Self::Text(s.clone())
    }
}

impl From<Cow<'_, str>> for Slot {
    #[inline]
    fn from(s: Cow<'_, str>) -> Self {
        Self::Text(s.into_owned())
    }
}

impl Slot {
    /// Constructs a plain-text [`Slot`].
    pub fn text(content: impl Into<String>) -> Self {
        Self::Text(content.into())
    }

    /// Constructs a custom [`Slot`] from a context-aware closure `(&UiCtx) -> El`.
    pub fn render(f: impl Fn(&UiCtx) -> El + 'static) -> Self {
        Self::Custom {
            render: Rc::new(f),
            search_text: None,
        }
    }

    /// Constructs a custom [`Slot`] displaying a pre-built static [`El`].
    pub fn el(el: El) -> Self {
        Self::render(move |_| el.clone())
    }

    /// Attaches plain-text search/accessibility metadata to a [`Slot::Custom`] (or replaces plain
    /// text when called on [`Slot::Text`]).
    pub fn with_search_text(mut self, text: impl Into<String>) -> Self {
        let txt = text.into();
        match &mut self {
            Self::Custom { search_text, .. } => *search_text = Some(txt),
            Self::Text(existing) => {
                if existing.is_empty() {
                    *existing = txt;
                }
            }
        }
        self
    }

    /// Returns the plain-text search/accessibility string if available.
    pub fn search_text(&self) -> Option<&str> {
        match self {
            Self::Text(s) => Some(s.as_str()),
            Self::Custom { search_text, .. } => search_text.as_deref(),
        }
    }

    /// Returns `true` if this is [`Slot::Text`].
    pub const fn is_text(&self) -> bool {
        matches!(self, Self::Text(_))
    }

    /// Returns `true` if this is [`Slot::Custom`].
    pub const fn is_custom(&self) -> bool {
        matches!(self, Self::Custom { .. })
    }

    /// Returns the borrowed string if this is [`Slot::Text`].
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(s) => Some(s.as_str()),
            Self::Custom { .. } => None,
        }
    }

    /// Renders this slot using `cx.theme().font_base()` and `cx.theme().color_text` for text slots.
    pub fn render_el(&self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        self.render_styled(cx, theme.font_base(), theme.color_text)
    }

    /// Renders [`Slot::Text`] with explicit `font` and `color`, or invokes the custom closure.
    pub fn render_styled(&self, cx: &UiCtx, font: TextStyle, color: Color) -> El {
        match self {
            Self::Text(s) => rune::text(s.clone()).font(font).color(color),
            Self::Custom { render, .. } => render(cx),
        }
    }

    /// Renders [`Slot::Text`] via `build_text(text, cx)` or invokes the custom closure.
    pub fn render_text_with(&self, cx: &UiCtx, build_text: impl FnOnce(&str, &UiCtx) -> El) -> El {
        match self {
            Self::Text(s) => build_text(s, cx),
            Self::Custom { render, .. } => render(cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, row, text};

    use super::*;
    use antd_tokens::theme::AntTheme;

    fn take_slot(slot: impl Into<Slot>) -> Slot {
        slot.into()
    }

    #[test]
    fn string_auto_conversions_and_custom_search_text_work() {
        let owned = String::from("Owned");
        let s_lit = take_slot("Confirm");
        let s_owned = take_slot(owned.clone());
        let s_ref = take_slot(&owned);

        assert_eq!(s_lit.as_text(), Some("Confirm"));
        assert_eq!(s_lit.search_text(), Some("Confirm"));
        assert_eq!(s_owned.as_text(), Some("Owned"));
        assert_eq!(s_ref.as_text(), Some("Owned"));

        let custom = Slot::render(|cx| {
            row()
                .key("custom-slot")
                .child(text("Badge").color(cx.theme().primary.base))
        })
        .with_search_text("Priority Item");
        assert!(custom.is_custom());
        assert_eq!(custom.as_text(), None);
        assert_eq!(custom.search_text(), Some("Priority Item"));

        let custom_plain = Slot::render(|_| rune::el().key("bare-custom"));
        assert_eq!(custom_plain.search_text(), None);

        struct SlotTestState {
            cx: UiCtx,
            text_slot: Slot,
            custom_slot: Slot,
        }
        fn view(st: &SlotTestState, _: &mut Cx<SlotTestState>) -> El {
            col()
                .key("slot-host")
                .size(160.0, 80.0)
                .child(st.text_slot.render_el(&st.cx).key("text-slot"))
                .child(st.custom_slot.render_el(&st.cx))
        }
        let cx = UiCtx::standalone(&AntTheme::dark());
        let state = SlotTestState {
            cx,
            text_slot: s_lit,
            custom_slot: custom,
        };
        let mut rt = Runtime::new(state, view, (160.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        let els = rt.elements();
        assert_eq!(
            els.iter()
                .find(|e| e.key.as_deref() == Some("text-slot"))
                .and_then(|e| e.text.as_deref()),
            Some("Confirm")
        );
        assert!(els.iter().any(|e| e.key.as_deref() == Some("custom-slot")));
    }
}
