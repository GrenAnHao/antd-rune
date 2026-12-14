//! Ant Design `Input`, `TextArea`, `SearchInput`, `PasswordInput`, and `OtpInput` (`Data Entry`).

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{
    Align, Color, Cursor, El, InputPressHandler, Key, KeyEvent, KeyHandler, TextEdit, Tx, el, row,
    text, text_input,
};
use rune_headless::EditActs;

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[path = "input_compounds.rs"]
mod input_compounds;
pub use input_compounds::{OtpInput, PasswordInput, SearchInput, TextArea};

thread_local! {
    pub(crate) static INPUT_TEXT: RefCell<HashMap<String, TextEdit>> = RefCell::new(HashMap::new());
    pub(crate) static PWD_VIS: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Input` / `PasswordInput` / `TextArea` / `SearchInput` / `OtpInput` caches.
pub fn clear_input_cache() {
    INPUT_TEXT.with(|m| m.borrow_mut().clear());
    PWD_VIS.with(|m| m.borrow_mut().clear());
}

/// Applies keyboard edits to an uncontrolled `TextEdit` buffer when `.on_edit(...)` was omitted.
pub(crate) fn apply_uncontrolled_text_key(
    edit: &mut TextEdit,
    ev: &KeyEvent,
    multi_line: bool,
    max_len: Option<usize>,
) -> bool {
    if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt {
        return false;
    }
    match &ev.key {
        Key::Backspace => {
            if edit.text.is_empty() {
                return false;
            }
            let mut next = edit.text.clone();
            next.pop();
            *edit = TextEdit::new(next);
            true
        }
        Key::Enter if multi_line => {
            if max_len.is_some_and(|m| edit.text.chars().count() >= m) {
                return false;
            }
            let mut next = edit.text.clone();
            next.push('\n');
            *edit = TextEdit::new(next);
            true
        }
        Key::Text(txt) => {
            let mut next = edit.text.clone();
            let mut cur_chars = next.chars().count();
            let mut changed = false;
            for ch in txt.chars() {
                if ch.is_control() && !(multi_line && ch == '\n') {
                    continue;
                }
                if max_len.is_some_and(|m| cur_chars >= m) {
                    break;
                }
                next.push(ch);
                cur_chars += 1;
                changed = true;
            }
            if changed {
                *edit = TextEdit::new(next);
            }
            changed
        }
        _ => false,
    }
}

pub(crate) fn resolve_uncontrolled_edit(key: &str, seed: &TextEdit, has_lens: bool) -> TextEdit {
    if has_lens {
        seed.clone()
    } else {
        INPUT_TEXT.with(|m| m.borrow().get(key).cloned().unwrap_or_else(|| seed.clone()))
    }
}

pub(crate) fn wire_uncontrolled_text_field(
    field: El,
    key: String,
    seed: TextEdit,
    multi_line: bool,
    max_len: Option<usize>,
    disabled: bool,
) -> El {
    if disabled {
        return field;
    }
    let fkey = key.clone();
    field
        .focusable(true)
        .on_input_press_handler(InputPressHandler::any(move |_, tx| {
            tx.focus(&fkey, false);
            true
        }))
        .on_input_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, _| {
            INPUT_TEXT.with(|m| {
                let mut map = m.borrow_mut();
                let cur = map.entry(key.clone()).or_insert_with(|| seed.clone());
                apply_uncontrolled_text_key(cur, ev, multi_line, max_len)
            })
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
        Some(ValidateStatus::Error) => theme.error.hover,
        Some(ValidateStatus::Warning) => theme.warning.hover,
        _ => theme.primary.hover,
    }
}

pub(crate) fn field_focus_halo(theme: &AntTheme, status: Option<ValidateStatus>) -> Color {
    match status {
        Some(ValidateStatus::Error) => theme.error.base.alpha(0.14),
        Some(ValidateStatus::Warning) => theme.warning.base.alpha(0.18),
        _ => theme.primary.base.alpha(0.18),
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

/// Applies Ant Design v6 4-variant border, hover, and focus-within chrome (`Underlined` never gets a 4-sided ring).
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

pub(crate) fn format_char_count(text_str: &str, max_length: Option<usize>) -> (String, bool) {
    let len = text_str.chars().count();
    let over = max_length.is_some_and(|m| len > m);
    let label = match max_length {
        Some(m) => format!("{len} / {m}"),
        None => format!("{len}"),
    };
    (label, over)
}

pub(crate) fn input_clear_button(
    key: String,
    label: &'static str,
    user_clear: Option<rune::TxHandler>,
    uncontrolled_key: Option<String>,
    theme: &AntTheme,
) -> El {
    let mut clr = el()
        .key(key)
        .role("button")
        .label(label)
        .w(16.0)
        .h(16.0)
        .center()
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .keyboard_focus_only()
        .press_color(theme.color_text)
        .child(
            AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                .size(12.0)
                .color(theme.color_text_quaternary)
                .group_color(theme.color_text_tertiary)
                .build(theme),
        );
    if user_clear.is_some() || uncontrolled_key.is_some() {
        clr = clr.on_press(rune::TxHandler::from_erased(move |s, tx| {
            if let Some(uk) = &uncontrolled_key {
                INPUT_TEXT.with(|m| {
                    m.borrow_mut().insert(uk.clone(), TextEdit::default());
                });
            }
            if let Some(h) = &user_clear {
                h.call(s, tx);
            }
        }));
    }
    clr
}

/// Single-line Ant Design `Input` with uncontrolled fallback, prefix/suffix, count, addons, and 4 variants.
pub struct Input<'a> {
    key: String,
    edit: &'a TextEdit,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    read_only: bool,
    allow_clear: bool,
    show_count: bool,
    max_length: Option<usize>,
    count_max: Option<usize>,
    prefix: Option<El>,
    suffix: Option<El>,
    addon_before: Option<String>,
    addon_after: Option<String>,
    pub(crate) corners_override: Option<[f32; 4]>,
    pub(crate) border_sides_override: Option<[f32; 4]>,
    font_size_override: Option<f32>,
    px_override: Option<f32>,
    label: Option<String>,
    described_by: Option<String>,
    pub(crate) has_edit_lens: bool,
    pub(crate) acts: EditActs,
    pub(crate) on_clear: Option<rune::TxHandler>,
}

impl<'a> Input<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: String::new(), size: None, variant: Variant::Outlined,
            status: None, disabled: false, read_only: false, allow_clear: false, show_count: false,
            max_length: None, count_max: None, prefix: None, suffix: None, addon_before: None,
            addon_after: None, corners_override: None, border_sides_override: None,
            font_size_override: None, px_override: None, label: None, described_by: None,
            has_edit_lens: false, acts: EditActs::new(), on_clear: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn read_only(mut self, ro: bool) -> Self { self.read_only = ro; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn show_count(mut self, show: bool) -> Self { self.show_count = show; self }
    pub fn max_length(mut self, max: usize) -> Self { self.max_length = Some(max); self }
    /// Soft max character budget (Ant Design 5.10+ `count.max`): highlights counter red without truncating.
    pub fn count_max(mut self, max: usize) -> Self { self.count_max = Some(max); self.show_count = true; self }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(el); self }
    pub fn prefix_icon(mut self, icon: &'static rune::Icon) -> Self { self.prefix = Some(rune::icon(icon, 14.0)); self }
    pub fn suffix(mut self, el: El) -> Self { self.suffix = Some(el); self }
    pub fn suffix_icon(mut self, icon: &'static rune::Icon) -> Self { self.suffix = Some(rune::icon(icon, 14.0)); self }
    pub fn addon_before(mut self, text: impl Into<String>) -> Self { self.addon_before = Some(text.into()); self }
    pub fn addon_after(mut self, text: impl Into<String>) -> Self { self.addon_after = Some(text.into()); self }
    pub fn corners(mut self, corners: [f32; 4]) -> Self { self.corners_override = Some(corners); self }
    pub fn font_size(mut self, px: f32) -> Self { self.font_size_override = Some(px); self }
    pub fn padding_x(mut self, px: f32) -> Self { self.px_override = Some(px); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn described_by(mut self, id: impl Into<String>) -> Self { self.described_by = Some(id.into()); self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.has_edit_lens = true;
        self.acts.edit(f);
        self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.acts.change(f); self }
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.acts.submit(f); self }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.on_clear = Some(rune::TxHandler::new(f)); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let font = match self.font_size_override {
            Some(sz) => rune::TextStyle::new(sz, 400.0).lh((sz * 1.45).round()),
            None => theme.size_font(size),
        };
        let h = self.font_size_override.map_or_else(|| theme.size_height(size), |sz| (sz * 1.6 + 12.0).max(theme.size_height(size)));
        let radius = field_radius(theme, self.variant, size);

        let effective_edit = resolve_uncontrolled_edit(&self.key, self.edit, self.has_edit_lens);
        let count_limit = self.count_max.or(self.max_length);
        let (count_str, over_limit) = format_char_count(&effective_edit.text, count_limit);
        let eff_status = if over_limit && self.status.is_none() {
            Some(ValidateStatus::Error)
        } else {
            self.status
        };

        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, eff_status, self.disabled);
        let fg = field_text_color(theme, self.variant, eff_status, self.disabled);
        let affix_c = field_affix_color(theme, eff_status, self.disabled);

        let a11y_label = self.label
            .or_else(|| (!self.placeholder.is_empty()).then(|| self.placeholder.clone()))
            .unwrap_or_else(|| "Input".into());
        let mut field = text_input(&effective_edit, font)
            .key(self.key.clone()).label(a11y_label).single_line().grow(1.0).min_w(0.0).h_full()
            .align_y(Align::Center).color(fg).caret(accent, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.read_only || self.disabled);
        if let Some(max) = self.max_length { field = field.max_len(max); }
        if let Some(desc) = self.described_by { field = field.described_by(desc); }
        if eff_status == Some(ValidateStatus::Error) { field = field.invalid(true); }
        if !self.has_edit_lens && !self.read_only {
            field = wire_uncontrolled_text_field(
                field, self.key.clone(), effective_edit.clone(), false, self.max_length, self.disabled,
            );
        }
        field = self.acts.apply(field, self.disabled);

        let box_corners = self.corners_override.unwrap_or_else(|| {
            let l = if self.addon_before.is_some() { 0.0 } else { radius };
            let r = if self.addon_after.is_some() { 0.0 } else { radius };
            [l, r, r, l]
        });
        let pad_x = self.px_override.unwrap_or_else(|| field_pad_x(size));
        let mut box_row = row()
            .key(format!("{}/box", self.key)).w_full().h(h).px(pad_x).gap(theme.padding_xxs)
            .center_y().fill(bg).corners(box_corners);
        box_row = apply_field_chrome(
            box_row, theme, self.variant, eff_status, self.disabled, border, accent, hover_bg,
            self.border_sides_override,
        );

        if let Some(prefix) = self.prefix { box_row = box_row.child(prefix.color(affix_c)); }
        box_row = box_row.child(field);

        if self.allow_clear && !self.disabled && !self.read_only && !effective_edit.text.is_empty() {
            let unc_k = (!self.has_edit_lens).then(|| self.key.clone());
            box_row = box_row.child(input_clear_button(
                format!("{}/clear", self.key), "Clear input", self.on_clear, unc_k, theme,
            ));
        }

        if self.show_count {
            box_row = box_row.child(
                text(count_str).font(theme.font_sm()).color(if over_limit { theme.error.base } else { theme.color_text_tertiary }),
            );
        }
        if let Some(suffix) = self.suffix { box_row = box_row.child(suffix.color(affix_c)); }
        if self.addon_before.is_none() && self.addon_after.is_none() { return box_row; }

        let (addon_bg, addon_border, addon_fg) = if self.disabled {
            (theme.color_bg_container_disabled, theme.color_border, theme.color_text_disabled)
        } else if self.variant == Variant::Filled {
            match eff_status {
                Some(ValidateStatus::Error) => (theme.error.bg, Color::TRANSPARENT, theme.error.base),
                Some(ValidateStatus::Warning) => (theme.warning.bg, Color::TRANSPARENT, theme.warning.base),
                _ => (theme.color_fill_tertiary, Color::TRANSPARENT, theme.color_text),
            }
        } else {
            match eff_status {
                Some(ValidateStatus::Error) => (theme.color_fill_alter, theme.error.base, theme.error.base),
                Some(ValidateStatus::Warning) => (theme.color_fill_alter, theme.warning.base, theme.warning.base),
                _ => (theme.color_fill_alter, theme.color_border, theme.color_text),
            }
        };

        let mut outer = row().w_full().center_y().gap(0.0);
        if let Some(before) = self.addon_before {
            outer = outer.child(
                el().h(h).px(pad_x).center().fill(addon_bg)
                    .border_sides([1.0, 0.0, 1.0, 1.0], addon_border).border_layout()
                    .corners([radius, 0.0, 0.0, radius])
                    .child(text(before).font(font).color(addon_fg)),
            );
        }
        outer = outer.child(box_row.grow(1.0).min_w(0.0));
        if let Some(after) = self.addon_after {
            outer = outer.child(
                el().h(h).px(pad_x).center().fill(addon_bg)
                    .border_sides([1.0, 1.0, 1.0, 0.0], addon_border).border_layout()
                    .corners([0.0, radius, radius, 0.0])
                    .child(text(after).font(font).color(addon_fg)),
            );
        }
        outer
    }
}
