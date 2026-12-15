//! Shared state caches, counting helpers, semantic style structs, and 4-variant focus chrome
//! for `Input`, `PasswordInput`, `TextArea`, `SearchInput`, and `OtpInput`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rune::{
    Color, Cursor, EditLens, El, Key, KeyEvent, KeyHandler, Shadow, TextEdit, Tx, TxHandler, el,
};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

pub(crate) type CountStrategyFn = Rc<dyn Fn(&str) -> usize>;
pub(crate) type ExceedFormatterFn = Rc<dyn Fn(&str, usize) -> String>;
pub(crate) type CountFormatFn = Rc<dyn Fn(usize, Option<usize>) -> String>;

thread_local! {
    pub(crate) static INPUT_TEXT: RefCell<HashMap<String, TextEdit>> = RefCell::new(HashMap::new());
    pub(crate) static INPUT_FOCUSED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    pub(crate) static PWD_VIS: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
    pub(crate) static TEXTAREA_HEIGHTS: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new());
    pub(crate) static OTP_FOCUSED: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Input` / `PasswordInput` / `TextArea` / `SearchInput` / `OtpInput` caches.
pub fn clear_input_cache() {
    INPUT_TEXT.with(|m| m.borrow_mut().clear());
    INPUT_FOCUSED.with(|m| m.borrow_mut().clear());
    PWD_VIS.with(|m| m.borrow_mut().clear());
    TEXTAREA_HEIGHTS.with(|m| m.borrow_mut().clear());
    OTP_FOCUSED.with(|m| m.borrow_mut().clear());
}

pub(crate) fn clear_textarea_heights() {
    TEXTAREA_HEIGHTS.with(|m| m.borrow_mut().clear());
}

pub(crate) fn is_input_focused(key: &str) -> bool {
    INPUT_FOCUSED.with(|m| m.borrow().contains(key))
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
pub fn focus_uncontrolled_input(key: &str, seed: &str, cursor: FocusCursor, tx: &mut Tx) {
    INPUT_TEXT.with(|m| {
        let mut map = m.borrow_mut();
        let ed = map.entry(key.to_owned()).or_insert_with(|| TextEdit::new(seed));
        focus_edit(ed, key, cursor, tx);
    });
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

pub(crate) fn textarea_height_or(key: &str, initial: f32) -> f32 {
    TEXTAREA_HEIGHTS
        .with(|m| m.borrow().get(key).copied())
        .unwrap_or(initial)
}

/// Bottom-right diagonal-step corner resize grip for fixed/resizable `TextArea` boxes.
pub(crate) fn textarea_resize_grip(
    key: String,
    current_h: f32,
    min_h: f32,
    theme: &AntTheme,
) -> El {
    let grip_c = theme.color_text_quaternary;
    let grip_key = format!("{key}/resize-grip");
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
            TEXTAREA_HEIGHTS.with(|m| {
                m.borrow_mut().insert(key.clone(), next_h);
            });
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

pub(crate) fn resolve_uncontrolled_edit(key: &str, seed: &TextEdit, has_lens: bool) -> TextEdit {
    if has_lens {
        seed.clone()
    } else {
        INPUT_TEXT.with(|m| m.borrow().get(key).cloned().unwrap_or_else(|| seed.clone()))
    }
}

pub(crate) fn wire_uncontrolled_text_field_with_count(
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
            let (mut text_changed, mut caret_changed) = (false, false);
            INPUT_TEXT.with(|m| {
                let mut map = m.borrow_mut();
                let cur = map.entry(key.clone()).or_insert_with(|| seed.clone());
                let (tc, cc) = apply_uncontrolled_text_key_diff(cur, ev, multi_line, max_len);
                let ex = apply_exceed_formatter(cur, count_cfg.as_ref());
                text_changed = tc || ex;
                caret_changed = cc;
            });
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
    let accent = match status {
        Some(ValidateStatus::Error) => theme.error.base,
        Some(ValidateStatus::Warning) => theme.warning.base,
        _ => theme.primary.base,
    };
    let (bg, hover_bg) = if disabled {
        match variant {
            Variant::Borderless => (Color::TRANSPARENT, Color::TRANSPARENT),
            Variant::Underlined => (theme.components.input_bg, theme.components.input_bg),
            Variant::Outlined | Variant::Filled => (theme.color_bg_container_disabled, theme.color_bg_container_disabled),
        }
    } else {
        match variant {
            Variant::Outlined | Variant::Underlined => (theme.components.input_bg, theme.components.input_bg),
            Variant::Filled => match status {
                Some(ValidateStatus::Error) => (theme.error.bg, theme.error.bg_hover),
                Some(ValidateStatus::Warning) => (theme.warning.bg, theme.warning.bg_hover),
                _ => (theme.color_fill_tertiary, theme.color_fill_secondary),
            },
            Variant::Borderless => (Color::TRANSPARENT, Color::TRANSPARENT),
        }
    };
    let border = match (variant, status, disabled) {
        (Variant::Borderless, _, _) => None,
        (Variant::Filled, _, false) => Some(Color::TRANSPARENT),
        (_, Some(ValidateStatus::Error), _) => Some(theme.error.base),
        (_, Some(ValidateStatus::Warning), _) => Some(theme.warning.base),
        _ => Some(theme.color_border),
    };
    (bg, border, accent, hover_bg)
}

pub(crate) fn field_hover_border(theme: &AntTheme, status: Option<ValidateStatus>) -> Color {
    match status {
        Some(ValidateStatus::Error) => theme.error.border_hover,
        Some(ValidateStatus::Warning) => theme.warning.hover,
        _ => theme.primary.hover,
    }
}

pub(crate) fn field_focus_halo(theme: &AntTheme, status: Option<ValidateStatus>) -> Color {
    let alpha = if theme.dark { 0.24 } else { 0.10 };
    match status {
        Some(ValidateStatus::Error) => theme.error.base.alpha(alpha),
        Some(ValidateStatus::Warning) => theme.warning.base.alpha(if theme.dark { 0.24 } else { 0.12 }),
        _ => theme.primary.base.alpha(alpha),
    }
}

pub(crate) fn field_radius(theme: &AntTheme, variant: Variant, size: ComponentSize) -> f32 {
    if variant == Variant::Underlined {
        0.0
    } else {
        match size {
            ComponentSize::Small => theme.border_radius_sm,
            ComponentSize::Middle => theme.border_radius,
            ComponentSize::Large => theme.border_radius_lg,
        }
    }
}

pub(crate) fn field_pad_x(size: ComponentSize) -> f32 {
    if size == ComponentSize::Small { 7.0 } else { 11.0 }
}

pub(crate) fn field_text_color(
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
) -> Color {
    if disabled {
        theme.color_text_disabled
    } else if matches!(variant, Variant::Filled | Variant::Borderless) {
        match status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.color_text,
        }
    } else {
        theme.color_text
    }
}

pub(crate) fn field_affix_color(theme: &AntTheme, status: Option<ValidateStatus>, disabled: bool) -> Color {
    if disabled {
        theme.color_text_disabled
    } else {
        match status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.color_text_tertiary,
        }
    }
}

/// Applies legacy 4-variant chrome (kept for sibling modules like `Mentions`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_field_chrome(
    mut box_el: El,
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    border: Option<Color>,
    accent: Color,
    hover_bg: Color,
    border_sides_override: Option<[f32; 4]>,
) -> El {
    let hover_b = field_hover_border(theme, status);
    let halo = field_focus_halo(theme, status);
    match (variant, border) {
        (Variant::Underlined, Some(b)) => {
            box_el = box_el.border_sides([0.0, 0.0, 1.0, 0.0], b).border_layout();
            if !disabled { box_el = box_el.hover_border(hover_b); }
        }
        (Variant::Filled, Some(b)) => {
            box_el = match border_sides_override {
                Some(sides) => box_el.border_sides(sides, b).border_layout(),
                None => box_el.border(1.0, b).border_layout(),
            };
            if !disabled {
                box_el = box_el.hover_fill(hover_bg).focus_within_ring(1.5, 0.0, accent.alpha(0.85));
            }
        }
        (Variant::Outlined, Some(b)) => {
            box_el = match border_sides_override {
                Some(sides) => box_el.border_sides(sides, b).border_layout(),
                None => box_el.border(1.0, b).border_layout(),
            };
            if !disabled {
                box_el = box_el.hover_border(hover_b).hover_fill(hover_bg).focus_within_ring(2.0, 0.0, halo);
            }
        }
        _ => {}
    }
    if disabled { box_el.cursor(Cursor::NotAllowed) } else { box_el }
}

pub(crate) struct FieldChromeOpts {
    pub focused: bool,
    pub border_sides_override: Option<[f32; 4]>,
    pub border_override: Option<Color>,
    pub bg_override: Option<Color>,
    pub border_width_override: Option<f32>,
}

/// Focus-within-aware 4-variant Ant Design v6 field chrome (`Outlined`, `Filled`, `Underlined`, `Borderless`).
pub(crate) fn apply_focus_field_chrome(
    mut box_el: El,
    key: String,
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    opts: FieldChromeOpts,
) -> El {
    let (rest_bg, rest_border, accent, rest_hover_bg) = field_colors(theme, variant, status, disabled);
    let hover_b = field_hover_border(theme, status);
    let active = opts.focused && !disabled;
    let bw = opts.border_width_override.unwrap_or(1.0);

    let bg = opts.bg_override.unwrap_or_else(|| {
        if active && variant == Variant::Filled { theme.color_bg_container } else { rest_bg }
    });
    box_el = box_el.fill(bg);

    if bw > 0.0 && variant != Variant::Borderless {
        let base_border = match variant {
            Variant::Filled if active => accent,
            Variant::Filled => rest_border.unwrap_or(Color::TRANSPARENT),
            _ if active => accent,
            _ => rest_border.unwrap_or(theme.color_border),
        };
        let eff_border = if active { base_border } else { opts.border_override.unwrap_or(base_border) };
        box_el = match (variant, opts.border_sides_override) {
            (Variant::Underlined, _) => box_el.border_sides([0.0, 0.0, bw, 0.0], eff_border).border_layout(),
            (_, Some(sides)) => box_el
                .border_sides([sides[0] * bw, sides[1] * bw, sides[2] * bw, sides[3] * bw], eff_border)
                .border_layout(),
            _ => box_el.border(bw, eff_border).border_layout(),
        };
    }

    if !disabled {
        let hover_bg = opts.bg_override.unwrap_or_else(|| {
            if active && variant == Variant::Filled { theme.color_bg_container } else { rest_hover_bg }
        });
        match variant {
            Variant::Outlined => {
                box_el = box_el
                    .hover_border(if active { accent } else { hover_b })
                    .hover_fill(hover_bg);
                if active {
                    box_el = box_el.box_shadow(Shadow {
                        spread: 2.0,
                        color: field_focus_halo(theme, status),
                        ..Shadow::default()
                    });
                }
            }
            Variant::Filled => {
                box_el = box_el
                    .hover_border(if active { accent } else { Color::TRANSPARENT })
                    .hover_fill(hover_bg);
            }
            Variant::Underlined => {
                box_el = box_el.hover_border(if active { accent } else { hover_b });
            }
            Variant::Borderless => {}
        }
        box_el = box_el.on_focus_within_change_any(move |within, _| {
            INPUT_FOCUSED.with(|m| {
                let mut set = m.borrow_mut();
                if within {
                    set.insert(key.clone());
                } else {
                    set.remove(&key);
                }
            });
        });
    } else {
        box_el = box_el.cursor(Cursor::NotAllowed);
    }
    box_el
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn input_clear_button_with_icon(
    key: String,
    label: &'static str,
    icon_glyph: &'static rune::Icon,
    color_override: Option<Color>,
    user_clear: Option<TxHandler>,
    edit_lens: Option<EditLens>,
    on_change: Option<TxHandler>,
    focus_target: String,
    has_lens: bool,
    theme: &AntTheme,
) -> El {
    let icon_c = color_override.unwrap_or(theme.color_text_quaternary);
    let hover_c = color_override.unwrap_or(theme.color_text_tertiary);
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
                .build(theme),
        )
        .on_press(TxHandler::from_erased(move |mut s, tx| {
            if !has_lens {
                INPUT_TEXT.with(|m| {
                    m.borrow_mut().insert(focus_target.clone(), TextEdit::default());
                });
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
