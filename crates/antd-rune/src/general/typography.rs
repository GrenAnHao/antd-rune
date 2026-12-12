//! Ant Design `Typography`: `Title`, `Text`, `Paragraph`, `Link` (`General`).

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use rune::{Color, Cursor, El, el, row, text};
use rune_headless::Acts;

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{hex, rgba};

fn copied_keys() -> &'static Mutex<HashSet<String>> {
    static KEYS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    KEYS.get_or_init(|| Mutex::new(HashSet::new()))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextType {
    #[default]
    Default,
    Secondary,
    Success,
    Warning,
    Danger,
}

impl TextType {
    fn color(self, theme: &AntTheme) -> Color {
        match self {
            Self::Default => theme.color_text,
            Self::Secondary => theme.color_text_secondary,
            Self::Success => theme.success.text,
            Self::Warning => theme.warning.text,
            Self::Danger => theme.error.text,
        }
    }
}

/// Ant Design heading (`h1` .. `h5`).
pub struct Title {
    key: Option<String>,
    content: String,
    level: u8,
    text_type: TextType,
    italic: bool,
    underline: bool,
    delete: bool,
}

impl Title {
    pub fn new(content: impl Into<String>, level: u8) -> Self {
        Self {
            key: None,
            content: content.into(),
            level: level.clamp(1, 5),
            text_type: TextType::Default,
            italic: false,
            underline: false,
            delete: false,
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

    pub fn build(self, theme: &AntTheme) -> El {
        let mut style = theme.heading(self.level);
        if self.italic {
            style = style.italic();
        }
        let len = self.content.len();
        let mut t = text(self.content)
            .role("heading")
            .level(u32::from(self.level))
            .font(style)
            .color(self.text_type.color(theme))
            .selectable(true)
            .selection_color(theme.primary.base.alpha(0.22))
            .wrap();
        if let Some(key) = self.key {
            t = t.key(key);
        }
        if self.underline && len > 0 {
            t = t.double_underline(0, len, None);
        }
        if self.delete && len > 0 {
            t = t.strike(0, len, None);
        }
        t
    }
}

/// Inline Ant Design `Typography.Text` supporting `strong`, `italic`, `code`, `keyboard`, `mark`,
/// `underline`, `delete`, `disabled`, and optional `copyable`.
pub struct Text {
    key: Option<String>,
    content: String,
    text_type: TextType,
    strong: bool,
    italic: bool,
    code: bool,
    keyboard: bool,
    mark: bool,
    underline: bool,
    delete: bool,
    disabled: bool,
    copied: Option<bool>,
    copy_handler: Option<rune::TxHandler>,
}

impl Text {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            key: None,
            content: content.into(),
            text_type: TextType::Default,
            strong: false,
            italic: false,
            code: false,
            keyboard: false,
            mark: false,
            underline: false,
            delete: false,
            disabled: false,
            copied: None,
            copy_handler: None,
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

    pub fn code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }

    pub fn keyboard(mut self, keyboard: bool) -> Self {
        self.keyboard = keyboard;
        self
    }

    pub fn mark(mut self, mark: bool) -> Self {
        self.mark = mark;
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = Some(copied);
        self
    }

    pub fn copyable<S: 'static>(mut self, on_copy: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.copy_handler = Some(rune::TxHandler::new(on_copy));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let mut style = if self.code || self.keyboard {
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
        let len = self.content.len();
        let mut t = text(self.content.clone())
            .font(style)
            .color(fg)
            .selectable(!self.disabled)
            .selection_color(theme.primary.base.alpha(0.22));
        if self.code || self.keyboard {
            t = t.trailing_space_on_double_click(false);
        }
        if self.underline && len > 0 {
            t = t.double_underline(0, len, None);
        }
        if self.delete && len > 0 {
            t = t.strike(0, len, None);
        }
        if self.code {
            let (code_bg, code_border) = if theme.dark {
                (rgba(150, 150, 150, 0.14), rgba(150, 150, 150, 0.24))
            } else {
                (hex(0xF5F5F5), rgba(100, 100, 100, 0.20))
            };
            t = el()
                .w_fit()
                .h_fit()
                .px(6.0)
                .py(1.0)
                .radius(3.0)
                .fill(code_bg)
                .border(1.0, code_border)
                .center_y()
                .child(t);
        } else if self.keyboard {
            let (kbd_bg, kbd_border) = if theme.dark {
                (rgba(150, 150, 150, 0.14), theme.color_border)
            } else {
                (rgba(150, 150, 150, 0.06), rgba(100, 100, 100, 0.20))
            };
            t = el()
                .w_fit()
                .h_fit()
                .px(6.0)
                .py(1.0)
                .radius(3.0)
                .fill(kbd_bg)
                .border_sides([1.0, 1.0, 2.0, 1.0], kbd_border)
                .center_y()
                .child(t);
        } else if self.mark {
            t = el()
                .w_fit()
                .h_fit()
                .px(3.0)
                .radius(2.0)
                .fill(hex(0xFFE58F))
                .center_y()
                .child(t);
        }

        if let Some(copy_h) = self.copy_handler {
            let copy_id = format!(
                "{}:{}",
                self.key.as_deref().unwrap_or("text"),
                self.content
            );
            let is_copied = self.copied.unwrap_or_else(|| {
                copied_keys()
                    .lock()
                    .map(|set| set.contains(&copy_id))
                    .unwrap_or(false)
            });
            let (glyph, icon_color, tip_label) = if is_copied {
                (&crate::icons::CHECK, theme.success.base, "Copied")
            } else {
                (&crate::icons::COPY, theme.primary.base, "Copy")
            };
            let copy_id_for_press = copy_id;
            let content_for_copy = self.content.clone();
            let wrapped_press = rune::TxHandler::from_erased(move |s, tx| {
                tx.copy(content_for_copy.clone());
                if let Ok(mut set) = copied_keys().lock() {
                    if !set.insert(copy_id_for_press.clone()) {
                        set.remove(&copy_id_for_press);
                    }
                }
                copy_h.call(s, tx);
            });
            let copy_btn = el()
                .key(format!("{}-copy", self.key.as_deref().unwrap_or("text")))
                .role("button")
                .label(tip_label)
                .help(tip_label)
                .padding(3.0)
                .radius(theme.border_radius_sm)
                .hover_fill(theme.color_fill_secondary)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(wrapped_press)
                .child(AntIcon::new(glyph).size(13.0).color(icon_color).build(theme));
            let mut r = row().gap(6.0).center_y().child(t).child(copy_btn);
            if let Some(key) = self.key {
                r = r.key(key);
            }
            return r;
        }
        if let Some(key) = self.key {
            t = t.key(key);
        }
        t
    }
}

/// Multi-line `Typography.Paragraph` with wrapping and optional ellipsis line clamp.
pub struct Paragraph {
    key: Option<String>,
    content: String,
    text_type: TextType,
    strong: bool,
    ellipsis_lines: Option<usize>,
}

impl Paragraph {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            key: None,
            content: content.into(),
            text_type: TextType::Default,
            strong: false,
            ellipsis_lines: None,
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

    pub fn ellipsis_lines(mut self, lines: usize) -> Self {
        self.ellipsis_lines = Some(lines.max(1));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let style = if self.strong { theme.font_strong() } else { theme.font_base() };
        let mut t = text(self.content)
            .w_full()
            .font(style)
            .color(self.text_type.color(theme))
            .selectable(true)
            .selection_color(theme.primary.base.alpha(0.22))
            .wrap();
        if let Some(lines) = self.ellipsis_lines {
            t = t.max_lines(lines);
        }
        if let Some(key) = self.key {
            t = t.key(key);
        }
        t
    }
}

/// Interactive `Typography.Link` (`colorPrimary`, pointer cursor, accessible `"link"` role).
pub struct Link {
    key: Option<String>,
    content: String,
    disabled: bool,
    underline: bool,
    acts: Acts,
}

impl Link {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            key: None,
            content: content.into(),
            disabled: false,
            underline: false,
            acts: Acts::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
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
        let fg = if self.disabled { theme.color_text_disabled } else { theme.link.base };
        let len = self.content.len();
        let a11y_label = if self.content.trim().is_empty() {
            "Link".to_owned()
        } else {
            self.content.clone()
        };
        let mut t = text(self.content).font(theme.font_base()).color(fg);
        if self.underline && len > 0 {
            t = t.double_underline(0, len, None);
        }
        if !self.disabled {
            t = t.group_color(theme.link.hover);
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
