//! Ant Design `Typography`: `Paragraph` and `Link` (`General`).

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{Cursor, El, LoopSpec, col, el, row, text};
use rune_headless::Acts;

use super::typography::{TextType, build_copy_button, wrap_inline_decor};
use crate::theme::AntTheme;
use crate::types::rgba;

thread_local! {
    /// Uncontrolled expand/collapse state for expandable `Paragraph` ellipsis.
    static PARAGRAPH_EXPANDED: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}

/// Multi-line `Typography.Paragraph` with wrapping, optional ellipsis line clamp, expandable toggle,
/// suffix, copyable button, and shimmer highlight.
pub struct Paragraph {
    key: Option<String>,
    content: String,
    text_type: TextType,
    strong: bool,
    italic: bool,
    underline: bool,
    delete: bool,
    code: bool,
    mark: bool,
    disabled: bool,
    shimmer: bool,
    ellipsis_lines: Option<usize>,
    expandable: bool,
    expanded: Option<bool>,
    suffix: Option<String>,
    copyable_enabled: bool,
    copy_handler: Option<rune::TxHandler>,
    on_expand: Option<rune::TxHandler>,
}

impl Paragraph {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            key: None,
            content: content.into(),
            text_type: TextType::Default,
            strong: false,
            italic: false,
            underline: false,
            delete: false,
            code: false,
            mark: false,
            disabled: false,
            shimmer: false,
            ellipsis_lines: None,
            expandable: false,
            expanded: None,
            suffix: None,
            copyable_enabled: false,
            copy_handler: None,
            on_expand: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn text_type(mut self, ty: TextType) -> Self {
        self.text_type = ty;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.text_type = TextType::Secondary;
        self
    }

    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    pub fn underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    pub fn delete(mut self, delete: bool) -> Self {
        self.delete = delete;
        self
    }

    pub fn code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }

    pub fn mark(mut self, mark: bool) -> Self {
        self.mark = mark;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn shimmer(mut self, shimmer: bool) -> Self {
        self.shimmer = shimmer;
        self
    }

    pub fn ellipsis_lines(mut self, lines: usize) -> Self {
        self.ellipsis_lines = Some(lines.max(1));
        self
    }

    /// Shows an interactive expand / collapse toggle when clamped by `ellipsis_lines`.
    pub fn expandable(mut self, expandable: bool) -> Self {
        self.expandable = expandable;
        self
    }

    /// Controlled expanded state for `expandable` ellipsis (omit for uncontrolled toggle).
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Suffix appended after the paragraph text (matching Ant Design `ellipsis.suffix`).
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn on_expand<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_expand = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn copyable_default(mut self) -> Self {
        self.copyable_enabled = true;
        self
    }

    pub fn copyable<S: 'static>(mut self, on_copy: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.copyable_enabled = true;
        self.copy_handler = Some(rune::TxHandler::new(on_copy));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let mut style = if self.code {
            theme.font_code()
        } else if self.strong {
            theme.font_strong()
        } else {
            theme.font_base()
        };
        if self.italic {
            style = style.italic();
        }
        let fg = if self.disabled {
            theme.color_text_disabled
        } else if self.mark && theme.dark {
            rgba(0, 0, 0, 0.88)
        } else {
            self.text_type.color(theme)
        };

        let p_key = self.key.clone().unwrap_or_else(|| "paragraph".to_owned());
        let is_expanded = if self.expandable {
            self.expanded.unwrap_or_else(|| {
                PARAGRAPH_EXPANDED.with(|m| m.borrow().get(&p_key).copied().unwrap_or(false))
            })
        } else {
            false
        };

        let display_content = if let Some(suf) = &self.suffix {
            format!("{} {suf}", self.content)
        } else {
            self.content.clone()
        };
        let len = display_content.len();
        let mut t = text(display_content)
            .w_full()
            .font(style)
            .color(fg)
            .selectable(!self.disabled)
            .selection_color(theme.primary.base.alpha(0.22))
            .wrap();
        if let Some(lines) = self.ellipsis_lines {
            if !is_expanded {
                t = t.max_lines(lines);
            }
        }
        if self.underline && len > 0 {
            t = t.double_underline(0, len, None);
        }
        if self.delete && len > 0 {
            t = t.strike(0, len, None);
        }
        if self.code || self.mark {
            t = wrap_inline_decor(t, self.code, false, self.mark, theme);
        }
        if self.shimmer && theme.motion {
            t = t.looping(LoopSpec::opacity(1.6, 0.0, 0.45, 1.0));
        }

        let needs_actions = self.copyable_enabled || (self.expandable && self.ellipsis_lines.is_some());
        if !needs_actions {
            if let Some(key) = self.key {
                t = t.key(key);
            }
            return t;
        }

        let mut actions = row().gap(8.0).center_y();
        if self.expandable && self.ellipsis_lines.is_some() {
            let toggle_key = p_key.clone();
            let controlled = self.expanded.is_some();
            let user_expand = self.on_expand;
            let toggle_lbl = if is_expanded { "收起" } else { "展开" };
            let toggle_btn = el()
                .key(format!("{p_key}-expand"))
                .role("button")
                .label(toggle_lbl)
                .w_fit()
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |s, tx| {
                    if !controlled {
                        PARAGRAPH_EXPANDED.with(|m| {
                            let mut map = m.borrow_mut();
                            let cur = map.get(&toggle_key).copied().unwrap_or(false);
                            map.insert(toggle_key.clone(), !cur);
                        });
                    }
                    if let Some(h) = &user_expand {
                        h.call(s, tx);
                    }
                }))
                .child(
                    text(toggle_lbl)
                        .font(theme.font_base())
                        .color(theme.link.base)
                        .group_color(theme.link.hover),
                );
            actions = actions.child(toggle_btn);
        }
        if self.copyable_enabled {
            actions = actions.child(build_copy_button(
                &p_key,
                self.content,
                None,
                (&crate::icons::COPY, &crate::icons::CHECK),
                ("Copy", "Copied"),
                self.copy_handler,
                theme,
            ));
        }

        let mut wrap_col = col().w_full().gap(4.0).child(t).child(actions);
        if let Some(key) = self.key {
            wrap_col = wrap_col.key(key);
        }
        wrap_col
    }
}

/// Interactive `Typography.Link` (`colorPrimary`, pointer cursor, accessible `"link"` role).
pub struct Link {
    key: Option<String>,
    content: String,
    text_type: Option<TextType>,
    strong: bool,
    italic: bool,
    delete: bool,
    code: bool,
    disabled: bool,
    underline: bool,
    acts: Acts,
}

impl Link {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            key: None,
            content: content.into(),
            text_type: None,
            strong: false,
            italic: false,
            delete: false,
            code: false,
            disabled: false,
            underline: false,
            acts: Acts::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn text_type(mut self, ty: TextType) -> Self {
        self.text_type = Some(ty);
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        if danger {
            self.text_type = Some(TextType::Danger);
        }
        self
    }

    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    pub fn delete(mut self, delete: bool) -> Self {
        self.delete = delete;
        self
    }

    pub fn code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let (fg, hover_fg) = if self.disabled {
            (theme.color_text_disabled, theme.color_text_disabled)
        } else if let Some(ty) = self.text_type {
            let c = ty.color(theme);
            let hc = match ty {
                TextType::Danger => theme.error.hover,
                TextType::Success => theme.success.hover,
                TextType::Warning => theme.warning.hover,
                _ => theme.link.hover,
            };
            (c, hc)
        } else {
            (theme.link.base, theme.link.hover)
        };
        let mut style = if self.code {
            theme.font_code()
        } else if self.strong {
            theme.font_strong()
        } else {
            theme.font_base()
        };
        if self.italic {
            style = style.italic();
        }
        let len = self.content.len();
        let a11y_label = if self.content.trim().is_empty() {
            "Link".to_owned()
        } else {
            self.content.clone()
        };
        let mut t = text(self.content).font(style).color(fg);
        if self.underline && len > 0 {
            t = t.double_underline(0, len, None);
        }
        if self.delete && len > 0 {
            t = t.strike(0, len, None);
        }
        if !self.disabled {
            t = t.group_color(hover_fg);
        }
        if self.code {
            t = wrap_inline_decor(t, true, false, false, theme);
        }

        let mut wrap = el()
            .w_fit()
            .role("link")
            .label(a11y_label)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(t);
        if !self.disabled {
            wrap = wrap.hover_group_pointer().cursor(Cursor::Pointer);
        } else {
            wrap = wrap.disabled(true).cursor(Cursor::NotAllowed);
        }
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        self.acts.apply(wrap, !self.disabled)
    }
}
