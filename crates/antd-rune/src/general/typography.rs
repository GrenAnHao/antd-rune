//! Ant Design `Typography`: `Title` and `Text` (`General`).
//! (`Paragraph` and `Link` live in sibling `typography_extra.rs`.)

use std::rc::Rc;

use rune::{Color, Cursor, El, LoopSpec, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::theme::AntTheme;
use crate::types::{hex, rgba};

pub use super::typography_extra::{Link, Paragraph};

/// Private store key payload for uncontrolled `Typography` copied state in `WidgetStore`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CopiedState(bool);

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
    pub(crate) fn color(self, theme: &AntTheme) -> Color {
        match self {
            Self::Default => theme.color_text,
            Self::Secondary => theme.color_text_secondary,
            Self::Success => theme.success.text,
            Self::Warning => theme.warning.text,
            Self::Danger => theme.error.text,
        }
    }
}

pub(crate) fn wrap_inline_decor(
    mut t: El,
    code: bool,
    keyboard: bool,
    mark: bool,
    theme: &AntTheme,
) -> El {
    if code {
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
    } else if keyboard {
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
    } else if mark {
        t = el()
            .w_fit()
            .h_fit()
            .px(3.0)
            .radius(2.0)
            .fill(hex(0xFFE58F))
            .center_y()
            .child(t);
    }
    t
}

pub(crate) fn build_copy_button(
    key_prefix: &str,
    content_to_copy: String,
    copied_override: Option<bool>,
    icons: (IconSource, IconSource),
    tooltips: (&str, &str),
    copy_h: Option<rune::TxHandler>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let copy_id = format!("{key_prefix}:{content_to_copy}");
    let is_copied = match copied_override {
        Some(val) => {
            cx.store().set(cx.scope(), &copy_id, CopiedState(val));
            val
        }
        None => cx
            .store()
            .get::<CopiedState>(cx.scope(), &copy_id)
            .is_some_and(|st| st.0),
    };
    let (glyph, icon_color, tip_label) = if is_copied {
        (icons.1, theme.success.base, tooltips.1)
    } else {
        (icons.0, theme.primary.base, tooltips.0)
    };
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let host = Rc::clone(cx.host());
    let controlled = copied_override.is_some();
    let copy_id_for_press = copy_id;
    let wrapped_press = rune::TxHandler::from_erased(move |s, tx| {
        tx.copy(content_to_copy.clone());
        let _ = host.write_clipboard_text(&content_to_copy);
        if !controlled {
            store.update(&scope, &copy_id_for_press, CopiedState::default, |st| {
                st.0 = !st.0;
            });
        }
        if let Some(h) = &copy_h {
            h.call(s, tx);
        }
    });
    el()
        .key(format!("{key_prefix}-copy"))
        .role("button")
        .label(tip_label.to_owned())
        .help(tip_label.to_owned())
        .padding(3.0)
        .radius(theme.border_radius_sm)
        .hover_fill(theme.color_fill_secondary)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .on_press(wrapped_press)
        .child(AntIcon::new(glyph).size(13.0).color(icon_color).build(cx))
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
    disabled: bool,
    mark: bool,
    code: bool,
    ellipsis_lines: Option<usize>,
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
            disabled: false,
            mark: false,
            code: false,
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn mark(mut self, mark: bool) -> Self {
        self.mark = mark;
        self
    }

    pub fn code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }

    pub fn ellipsis_lines(mut self, lines: usize) -> Self {
        self.ellipsis_lines = Some(lines.max(1));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let mut style = theme.heading(self.level);
        if self.italic {
            style = style.italic();
        }
        if self.code {
            style = style.mono();
        }
        let fg = if self.disabled {
            theme.color_text_disabled
        } else if self.mark && theme.dark {
            rgba(0, 0, 0, 0.88)
        } else {
            self.text_type.color(theme)
        };
        let len = self.content.len();
        let mut t = text(self.content)
            .role("heading")
            .level(u32::from(self.level))
            .font(style)
            .color(fg)
            .selectable(!self.disabled)
            .selection_color(theme.primary.base.alpha(0.22))
            .wrap();
        if let Some(lines) = self.ellipsis_lines {
            t = t.max_lines(lines);
        }
        if self.underline && len > 0 {
            t = t.double_underline(0, len, None);
        }
        if self.delete && len > 0 {
            t = t.strike(0, len, None);
        }
        t = wrap_inline_decor(t, self.code, false, self.mark, theme);
        if let Some(key) = self.key {
            t = t.key(key);
        }
        t
    }
}

/// Inline Ant Design `Typography.Text` supporting `strong`, `italic`, `code`, `keyboard`, `mark`,
/// `underline`, `delete`, `disabled`, `ellipsis`, `shimmer`, and `copyable`.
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
    ellipsis: bool,
    shimmer: bool,
    copied: Option<bool>,
    copyable_enabled: bool,
    copy_text: Option<String>,
    copy_icons: (IconSource, IconSource),
    copy_tooltips: (Option<String>, Option<String>),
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
            ellipsis: false,
            shimmer: false,
            copied: None,
            copyable_enabled: false,
            copy_text: None,
            copy_icons: (
                (&crate::icons::COPY).into(),
                (&crate::icons::CHECK).into(),
            ),
            copy_tooltips: (None, None),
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

    /// Single-line truncation ellipsis (`<Text ellipsis />`).
    pub fn ellipsis(mut self, ellipsis: bool) -> Self {
        self.ellipsis = ellipsis;
        self
    }

    /// Gentle pulsing shimmer highlight (Ant Design v6.7 `shimmer`).
    pub fn shimmer(mut self, shimmer: bool) -> Self {
        self.shimmer = shimmer;
        self
    }

    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = Some(copied);
        self
    }

    /// Enables built-in uncontrolled clipboard copy without requiring a custom state callback.
    pub fn copyable_default(mut self) -> Self {
        self.copyable_enabled = true;
        self
    }

    /// Overrides the text written to the clipboard when copying.
    pub fn copy_text(mut self, txt: impl Into<String>) -> Self {
        self.copyable_enabled = true;
        self.copy_text = Some(txt.into());
        self
    }

    /// Customizes `(default_icon, copied_icon)` for the copy button.
    pub fn copy_icons(
        mut self,
        default_icon: impl Into<IconSource>,
        copied_icon: impl Into<IconSource>,
    ) -> Self {
        self.copyable_enabled = true;
        self.copy_icons = (default_icon.into(), copied_icon.into());
        self
    }

    /// Customizes `(copy, copied)` tooltip labels for the copy button (overrides `cx.locale()`).
    pub fn copy_tooltips(
        mut self,
        copy: impl Into<String>,
        copied: impl Into<String>,
    ) -> Self {
        self.copyable_enabled = true;
        self.copy_tooltips = (Some(copy.into()), Some(copied.into()));
        self
    }

    /// Customizes the idle copy button tooltip (overrides `cx.locale().typography.copy`).
    pub fn copy_tooltip(mut self, tip: impl Into<String>) -> Self {
        self.copyable_enabled = true;
        self.copy_tooltips.0 = Some(tip.into());
        self
    }

    /// Customizes the copied confirmation tooltip (overrides `cx.locale().typography.copied`).
    pub fn copied_tooltip(mut self, tip: impl Into<String>) -> Self {
        self.copyable_enabled = true;
        self.copy_tooltips.1 = Some(tip.into());
        self
    }

    pub fn copyable<S: 'static>(mut self, on_copy: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.copyable_enabled = true;
        self.copy_handler = Some(rune::TxHandler::new(on_copy));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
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
        if self.ellipsis {
            t = t.truncate();
        }
        if self.code || self.keyboard {
            t = t.trailing_space_on_double_click(false);
        }
        if self.underline && len > 0 {
            t = t.double_underline(0, len, None);
        }
        if self.delete && len > 0 {
            t = t.strike(0, len, None);
        }
        t = wrap_inline_decor(t, self.code, self.keyboard, self.mark, theme);
        if self.shimmer && theme.motion {
            t = t.looping(LoopSpec::opacity(1.6, 0.0, 0.45, 1.0));
        }

        if self.copyable_enabled {
            let key_prefix = self.key.as_deref().unwrap_or("text");
            let to_copy = self.copy_text.unwrap_or_else(|| self.content.clone());
            let typo_loc = &cx.locale().typography;
            let copy_tip = self
                .copy_tooltips
                .0
                .unwrap_or_else(|| typo_loc.copy.clone());
            let copied_tip = self
                .copy_tooltips
                .1
                .unwrap_or_else(|| typo_loc.copied.clone());
            let copy_btn = build_copy_button(
                key_prefix,
                to_copy,
                self.copied,
                self.copy_icons,
                (&copy_tip, &copied_tip),
                self.copy_handler,
                cx,
            );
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
