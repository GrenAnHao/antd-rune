//! Shared `WidgetStore` state records, counting helpers, semantic styles, and 4-variant focus
//! chrome helpers for `Input`, `PasswordInput`, `TextArea`, `SearchInput`, and `OtpInput`.

use std::rc::Rc;

use rune::{
    Color, Cursor, EditLens, El, Key, KeyEvent, KeyHandler, TextEdit, Tx, TxHandler, el, row,
};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{FieldChrome, IconSource};
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

pub(crate) type CountStrategyFn = Rc<dyn Fn(&str) -> usize>;
pub(crate) type ExceedFormatterFn = Rc<dyn Fn(&str, usize) -> String>;
pub(crate) type CountFormatFn = Rc<dyn Fn(usize, Option<usize>) -> String>;

/// Persistent uncontrolled `TextEdit` state stored in [`crate::WidgetStore`].
#[derive(Clone, Default)]
pub(crate) struct InputTextState(pub(crate) TextEdit);

/// Persistent uncontrolled `PasswordInput` visibility state stored in [`crate::WidgetStore`].
#[derive(Clone, Copy, Default)]
pub(crate) struct PasswordVisibleState(pub(crate) bool);

/// Persistent resizable `TextArea` height stored in [`crate::WidgetStore`].
#[derive(Clone, Copy)]
pub(crate) struct TextAreaHeightState(pub(crate) f32);

/// Persistent active cell index for `OtpInput` stored in [`crate::WidgetStore`].
#[derive(Clone, Copy)]
pub(crate) struct OtpFocusedCellState(pub(crate) usize);

/// Optional prefix/suffix content allowing lazy `IconSource` rendering inside `.build(cx)`.
pub(crate) enum AffixContent {
    El(El),
    Icon(IconSource),
}

impl AffixContent {
    pub(crate) fn render(self, cx: &UiCtx, icon_size: f32, color: Color) -> El {
        match self {
            Self::El(el) => row().center_y().color(color).child(el),
            Self::Icon(src) => row()
                .center_y()
                .child(AntIcon::new(src).size(icon_size).color(color).build(cx)),
        }
    }
}

/// Programmatic caret/selection placement mode matching Ant Design `focus({ cursor })`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusCursor {
    Start,
    End,
    All,
}

/// Moves focus onto a controlled `Input` / `TextArea` and positions its caret or selection.
pub fn focus_edit(edit: &mut TextEdit, key: &str, cursor: FocusCursor, tx: &mut Tx) {
    match cursor {
        FocusCursor::Start => {
            edit.anchor = 0;
            edit.focus = 0;
        }
        FocusCursor::End => {
            let end = edit.text.len();
            edit.anchor = end;
            edit.focus = end;
        }
        FocusCursor::All => {
            edit.anchor = 0;
            edit.focus = edit.text.len();
        }
    }
    tx.focus(key, false);
}

/// Moves focus onto an uncontrolled `Input` / `TextArea` and positions its caret or selection.
pub fn focus_uncontrolled_input(
    cx: &UiCtx,
    key: &str,
    seed: &str,
    cursor: FocusCursor,
    tx: &mut Tx,
) {
    cx.store().update(
        cx.scope(),
        key,
        || InputTextState(TextEdit::new(seed)),
        |st| focus_edit(&mut st.0, key, cursor, tx),
    );
}

/// Reads the current text buffer of an uncontrolled `Input` / `PasswordInput` / `TextArea`.
pub fn read_uncontrolled_input(store: &crate::store::WidgetStore, scope: &str, key: &str) -> String {
    store
        .get::<InputTextState>(scope, key)
        .map_or_else(String::new, |st| st.0.text.clone())
}

/// Writes/resets the text buffer of an uncontrolled `Input` / `PasswordInput` / `TextArea`.
pub fn write_uncontrolled_input(
    store: &crate::store::WidgetStore,
    scope: &str,
    key: &str,
    text: impl Into<String>,
) {
    let txt = text.into();
    if txt.is_empty() {
        store.remove::<InputTextState>(scope, key);
    } else {
        store.set(scope, key, InputTextState(TextEdit::new(txt)));
    }
}

/// Extended Ant Design `count` configuration (`show`, `max`, `strategy`, `exceed_formatter`, `formatter`).
#[derive(Clone, Default)]
pub struct CountConfig {
    pub show: bool,
    pub max: Option<usize>,
    pub strategy: Option<CountStrategyFn>,
    pub exceed_formatter: Option<ExceedFormatterFn>,
    pub formatter: Option<CountFormatFn>,
}

impl CountConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(mut self, show: bool) -> Self {
        self.show = show;
        self
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    pub fn strategy(mut self, f: impl Fn(&str) -> usize + 'static) -> Self {
        self.strategy = Some(Rc::new(f));
        self
    }

    pub fn exceed_formatter(mut self, f: impl Fn(&str, usize) -> String + 'static) -> Self {
        self.exceed_formatter = Some(Rc::new(f));
        self
    }

    pub fn formatter(mut self, f: impl Fn(usize, Option<usize>) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    pub(crate) fn measure(&self, text_str: &str) -> usize {
        match &self.strategy {
            Some(f) => f(text_str),
            None => text_str.chars().count(),
        }
    }
}

fn is_combining_or_modifier(ch: char) -> bool {
    let cp = ch as u32;
    matches!(
        cp,
        0x0300..=0x036F
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE00..=0xFE0F
            | 0xFE20..=0xFE2F
            | 0xE0100..=0xE01EF
            | 0x1F3FB..=0x1F3FF
    )
}

fn next_grapheme_end(s: &str, start: usize) -> usize {
    let mut it = s[start..].char_indices();
    let Some((_, first)) = it.next() else {
        return s.len();
    };
    let mut end = start + first.len_utf8();
    if first == '\r' && s[end..].starts_with('\n') {
        return end + 1;
    }
    let first_ri = matches!(first as u32, 0x1F1E6..=0x1F1FF);
    let mut consumed_ri_pair = false;
    let mut after_zwj = false;
    for (rel, ch) in it {
        let abs = start + rel;
        if after_zwj {
            after_zwj = false;
            end = abs + ch.len_utf8();
            continue;
        }
        if ch == '\u{200D}' {
            after_zwj = true;
            end = abs + ch.len_utf8();
            continue;
        }
        if is_combining_or_modifier(ch) {
            end = abs + ch.len_utf8();
            continue;
        }
        if first_ri && !consumed_ri_pair && matches!(ch as u32, 0x1F1E6..=0x1F1FF) {
            consumed_ri_pair = true;
            end = abs + ch.len_utf8();
            continue;
        }
        break;
    }
    end
}

/// Counts extended visual grapheme clusters (treating emoji + VS16 + skin-tone + ZWJ sequences as 1).
pub fn count_graphemes(s: &str) -> usize {
    let mut idx = 0;
    let mut count = 0;
    while idx < s.len() {
        idx = next_grapheme_end(s, idx);
        count += 1;
    }
    count
}

/// Truncates `s` to at most `max` grapheme clusters without splitting emoji sequences.
pub fn truncate_graphemes(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    let mut idx = 0;
    let mut count = 0;
    while idx < s.len() && count < max {
        idx = next_grapheme_end(s, idx);
        count += 1;
    }
    s[..idx].to_owned()
}

pub(crate) fn clamp_char_boundary(s: &str, pos: usize) -> usize {
    let mut p = pos.min(s.len());
    while p > 0 && !s.is_char_boundary(p) {
        p -= 1;
    }
    p
}

pub(crate) fn apply_exceed_formatter(edit: &mut TextEdit, cfg: Option<&CountConfig>) -> bool {
    let Some(cfg) = cfg else {
        return false;
    };
    let Some(max) = cfg.max else {
        return false;
    };
    let Some(fmt) = &cfg.exceed_formatter else {
        return false;
    };
    if cfg.measure(&edit.text) <= max {
        return false;
    }
    let next = fmt(&edit.text, max);
    if next == edit.text {
        return false;
    }
    edit.text = next;
    edit.anchor = clamp_char_boundary(&edit.text, edit.anchor);
    edit.focus = clamp_char_boundary(&edit.text, edit.focus);
    true
}

pub(crate) fn format_count_config(
    text_str: &str,
    cfg: Option<&CountConfig>,
    fallback_max: Option<usize>,
) -> (String, bool) {
    let len = cfg.map_or_else(|| text_str.chars().count(), |c| c.measure(text_str));
    let limit = cfg.and_then(|c| c.max).or(fallback_max);
    let over = limit.is_some_and(|m| len > m);
    let label = if let Some(c) = cfg
        && let Some(fmt) = &c.formatter
    {
        fmt(len, limit)
    } else {
        match limit {
            Some(m) => format!("{len} / {m}"),
            None => format!("{len}"),
        }
    };
    (label, over)
}

pub(crate) fn textarea_height_or(cx: &UiCtx, key: &str, initial: f32) -> f32 {
    cx.store()
        .get::<TextAreaHeightState>(cx.scope(), key)
        .map(|s| s.0)
        .unwrap_or(initial)
}

/// Bottom-right diagonal-step corner resize grip for fixed/resizable `TextArea` boxes.
pub(crate) fn textarea_resize_grip(
    cx: &UiCtx,
    key: String,
    current_h: f32,
    min_h: f32,
) -> El {
    let theme = cx.theme();
    let grip_c = theme.color_text_quaternary;
    let grip_key = format!("{key}/resize-grip");
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    el()
        .key(grip_key)
        .pin(None, None, Some(2.0), Some(2.0))
        .w(12.0)
        .h(12.0)
        .cursor(Cursor::ResizeRow)
        .preserve_focus_on_press(true)
        .hit()
        .child(el().pin(None, None, Some(2.0), Some(2.0)).w(7.0).h(1.0).fill(grip_c))
        .child(el().pin(None, None, Some(2.0), Some(2.0)).w(1.0).h(7.0).fill(grip_c))
        .child(el().pin(None, None, Some(5.0), Some(5.0)).w(4.0).h(1.0).fill(grip_c))
        .child(el().pin(None, None, Some(5.0), Some(5.0)).w(1.0).h(4.0).fill(grip_c))
        .on_drag_handler(rune::DragHandler::any(move |d, tx| {
            if d.phase == rune::Phase::Down {
                d.set_data_xy([current_h, 0.0]);
                return;
            }
            let [start_h, _] = d.data_xy();
            let next_h = if d.cancelled() {
                start_h
            } else {
                (start_h + d.dy).clamp(min_h, 480.0)
            };
            store.set(&scope, &key, TextAreaHeightState(next_h));
            tx.instant();
        }))
}

/// Applies full `rune-edit` keyboard editing & navigation to an uncontrolled `TextEdit`.
pub(crate) fn apply_uncontrolled_text_key_diff(
    edit: &mut TextEdit,
    ev: &KeyEvent,
    multi_line: bool,
    max_len: Option<usize>,
) -> (bool, bool) {
    if matches!(&ev.key, Key::Escape | Key::Tab) {
        return (false, false);
    }
    edit.set_return_inserts_newline(multi_line);
    edit.set_max_len(max_len);
    let prev_text = edit.text.clone();
    let (prev_a, prev_f) = (edit.anchor, edit.focus);
    let select_all = matches!(&ev.key, Key::Command('a'))
        || (ev.mods.ctrl && matches!(&ev.key, Key::Text(t) if t.eq_ignore_ascii_case("a")));
    if select_all {
        edit.anchor = 0;
        edit.focus = edit.text.len();
    } else {
        let _ = edit.key(ev, None);
    }
    (edit.text != prev_text, edit.anchor != prev_a || edit.focus != prev_f)
}

pub(crate) fn apply_uncontrolled_text_key(
    edit: &mut TextEdit,
    ev: &KeyEvent,
    multi_line: bool,
    max_len: Option<usize>,
) -> bool {
    let (tc, cc) = apply_uncontrolled_text_key_diff(edit, ev, multi_line, max_len);
    tc || cc
}

pub(crate) fn resolve_uncontrolled_edit(
    cx: &UiCtx,
    key: &str,
    seed: &TextEdit,
    has_lens: bool,
) -> TextEdit {
    if has_lens {
        seed.clone()
    } else {
        cx.store()
            .get::<InputTextState>(cx.scope(), key)
            .map(|s| s.0)
            .unwrap_or_else(|| seed.clone())
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn wire_uncontrolled_text_field_with_count(
    cx: &UiCtx,
    field: El,
    key: String,
    seed: TextEdit,
    multi_line: bool,
    max_len: Option<usize>,
    count_cfg: Option<CountConfig>,
    user_on_change: Option<TxHandler>,
    user_on_submit: Option<TxHandler>,
    user_on_key: Option<KeyHandler>,
    disabled: bool,
) -> El {
    if disabled {
        return field;
    }
    let fkey = key.clone();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    field
        .focusable(true)
        .on_input_press_handler(rune::InputPressHandler::any(move |_, tx| {
            tx.focus(&fkey, false);
            true
        }))
        .on_input_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
            if let Some(uk) = &user_on_key
                && uk.call(s.reborrow(), ev, tx)
            {
                return true;
            }
            if !multi_line
                && matches!(ev.key, Key::Enter)
                && let Some(sub) = &user_on_submit
            {
                sub.call(s, tx);
                return true;
            }
            let mut text_changed = false;
            let mut caret_changed = false;
            store.update(
                &scope,
                &key,
                || InputTextState(seed.clone()),
                |st| {
                    let (tc, cc) =
                        apply_uncontrolled_text_key_diff(&mut st.0, ev, multi_line, max_len);
                    let ex = apply_exceed_formatter(&mut st.0, count_cfg.as_ref());
                    text_changed = tc || ex;
                    caret_changed = cc;
                },
            );
            if text_changed && let Some(ch) = &user_on_change {
                ch.call(s, tx);
            }
            text_changed || caret_changed
        }))
}

pub(crate) fn field_colors(
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
) -> (Color, Option<Color>, Color, Color) {
    let pal = FieldChrome::palette(theme, variant, status, disabled);
    let accent = match status {
        Some(ValidateStatus::Error) => theme.error.base,
        Some(ValidateStatus::Warning) => theme.warning.base,
        _ => theme.primary.base,
    };
    (pal.bg, pal.border, accent, pal.hover_bg)
}

pub(crate) fn field_hover_border(theme: &AntTheme, status: Option<ValidateStatus>) -> Color {
    FieldChrome::hover_border(theme, status)
}

pub(crate) fn field_focus_halo(theme: &AntTheme, status: Option<ValidateStatus>) -> Color {
    FieldChrome::focus_halo(theme, status)
}

pub(crate) fn field_radius(theme: &AntTheme, variant: Variant, size: ComponentSize) -> f32 {
    FieldChrome::default_radius(theme, variant, size)
}

pub(crate) fn field_pad_x(size: ComponentSize) -> f32 {
    FieldChrome::default_pad_x(size)
}

pub(crate) fn field_text_color(
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
) -> Color {
    FieldChrome::text_color(theme, variant, status, disabled)
}

pub(crate) fn field_affix_color(
    theme: &AntTheme,
    status: Option<ValidateStatus>,
    disabled: bool,
) -> Color {
    FieldChrome::affix_color(theme, status, disabled)
}

#[derive(Default)]
pub(crate) struct FieldChromeOpts {
    pub border_sides_override: Option<[f32; 4]>,
    pub border_override: Option<Color>,
    pub bg_override: Option<Color>,
    pub border_width_override: Option<f32>,
}

/// Applies focus-within-aware 4-variant Ant Design v6 field chrome via [`FieldChrome`].
pub(crate) fn apply_focus_field_chrome(
    box_el: El,
    cx: &UiCtx,
    key: String,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    opts: FieldChromeOpts,
) -> El {
    let mut fc = FieldChrome::new(key)
        .variant(variant)
        .status(status)
        .disabled(disabled);
    if let Some(sides) = opts.border_sides_override {
        fc = fc.border_sides(sides);
    }
    if let Some(bc) = opts.border_override {
        fc = fc.border_color(bc);
    }
    if let Some(bg) = opts.bg_override {
        fc = fc.bg(bg);
    }
    if let Some(bw) = opts.border_width_override {
        fc = fc.border_width(bw);
    }
    fc.apply(box_el, cx)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn input_clear_button_with_icon(
    cx: &UiCtx,
    key: String,
    label: &'static str,
    icon_glyph: IconSource,
    color_override: Option<Color>,
    user_clear: Option<TxHandler>,
    edit_lens: Option<EditLens>,
    on_change: Option<TxHandler>,
    focus_target: String,
    has_lens: bool,
) -> El {
    let theme = cx.theme();
    let icon_c = color_override.unwrap_or(theme.color_text_quaternary);
    let hover_c = color_override.unwrap_or(theme.color_text_tertiary);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    el()
        .key(key)
        .role("button")
        .label(label)
        .w(16.0)
        .h(16.0)
        .center()
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .focusable(false)
        .preserve_focus_on_press(true)
        .keyboard_focus_only()
        .press_color(theme.color_text)
        .child(
            AntIcon::new(icon_glyph)
                .size(12.0)
                .color(icon_c)
                .group_color(hover_c)
                .build(cx),
        )
        .on_press(TxHandler::from_erased(move |mut s, tx| {
            if !has_lens {
                store.set(&scope, &focus_target, InputTextState(TextEdit::default()));
            }
            if let Some(h) = &user_clear {
                h.call(s.reborrow(), tx);
            } else if let Some(lens) = &edit_lens
                && let Some(ed) = lens.try_call(s.reborrow())
            {
                *ed = TextEdit::default();
            }
            tx.focus(&focus_target, false);
            if let Some(chg) = &on_change {
                chg.call(s, tx);
            }
        }))
}
