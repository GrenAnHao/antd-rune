//! Ant Design `Input`, `TextArea`, `SearchInput`, `PasswordInput`, and `OtpInput` (`Data Entry`).

use rune::{Align, Color, Cursor, El, TextEdit, Tx, auto_grow, col, el, row, text, text_input};
use rune_headless::EditActs;

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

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

fn format_char_count(text_str: &str, max_length: Option<usize>) -> (String, bool) {
    let len = text_str.chars().count();
    let over = max_length.is_some_and(|m| len > m);
    let label = match max_length {
        Some(m) => format!("{len} / {m}"),
        None => format!("{len}"),
    };
    (label, over)
}

/// Single-line Ant Design `Input`.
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
    prefix: Option<El>,
    suffix: Option<El>,
    addon_before: Option<String>,
    addon_after: Option<String>,
    corners_override: Option<[f32; 4]>,
    border_sides_override: Option<[f32; 4]>,
    font_size_override: Option<f32>,
    px_override: Option<f32>,
    label: Option<String>,
    described_by: Option<String>,
    acts: EditActs,
    on_clear: Option<rune::TxHandler>,
}

impl<'a> Input<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: String::new(), size: None, variant: Variant::Outlined,
            status: None, disabled: false, read_only: false, allow_clear: false, show_count: false,
            max_length: None, prefix: None, suffix: None, addon_before: None, addon_after: None,
            corners_override: None, border_sides_override: None, font_size_override: None,
            px_override: None, label: None, described_by: None, acts: EditActs::new(), on_clear: None,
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
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(el); self }
    pub fn prefix_icon(mut self, icon: &'static rune::Icon) -> Self { self.prefix = Some(rune::icon(icon, 14.0)); self }
    pub fn suffix(mut self, el: El) -> Self { self.suffix = Some(el); self }
    pub fn addon_before(mut self, text: impl Into<String>) -> Self { self.addon_before = Some(text.into()); self }
    pub fn addon_after(mut self, text: impl Into<String>) -> Self { self.addon_after = Some(text.into()); self }
    pub fn corners(mut self, corners: [f32; 4]) -> Self { self.corners_override = Some(corners); self }
    pub fn font_size(mut self, px: f32) -> Self { self.font_size_override = Some(px); self }
    pub fn padding_x(mut self, px: f32) -> Self { self.px_override = Some(px); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn described_by(mut self, id: impl Into<String>) -> Self { self.described_by = Some(id.into()); self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self { self.acts.edit(f); self }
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
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);

        let a11y_label = self.label
            .or_else(|| (!self.placeholder.is_empty()).then(|| self.placeholder.clone()))
            .unwrap_or_else(|| "Input".into());
        let mut field = text_input(self.edit, font)
            .key(self.key.clone()).label(a11y_label).single_line().grow(1.0).min_w(0.0).h_full()
            .align_y(Align::Center).color(fg).caret(accent, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.read_only || self.disabled);
        if let Some(max) = self.max_length { field = field.max_len(max); }
        if let Some(desc) = self.described_by { field = field.described_by(desc); }
        if self.status == Some(ValidateStatus::Error) { field = field.invalid(true); }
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
            box_row, theme, self.variant, self.status, self.disabled, border, accent, hover_bg,
            self.border_sides_override,
        );

        if let Some(prefix) = self.prefix { box_row = box_row.child(prefix.color(affix_c)); }
        box_row = box_row.child(field);

        if self.allow_clear && !self.disabled && !self.edit.text.is_empty() {
            let mut clr = el()
                .key(format!("{}/clear", self.key)).role("button").label("Clear input")
                .w(16.0).h(16.0).center().cursor(Cursor::Pointer)
                .hover_group_pointer().keyboard_focus_only().press_color(theme.color_text)
                .child(
                    AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                        .size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(theme),
                );
            if let Some(h_clr) = self.on_clear { clr = clr.on_press(h_clr); }
            box_row = box_row.child(clr);
        }

        if self.show_count {
            let (count_str, over) = format_char_count(&self.edit.text, self.max_length);
            box_row = box_row.child(
                text(count_str).font(theme.font_sm()).color(if over { theme.error.base } else { theme.color_text_tertiary }),
            );
        }
        if let Some(suffix) = self.suffix { box_row = box_row.child(suffix.color(affix_c)); }
        if self.addon_before.is_none() && self.addon_after.is_none() { return box_row; }

        let (addon_bg, addon_border, addon_fg) = if self.disabled {
            (theme.color_bg_container_disabled, theme.color_border, theme.color_text_disabled)
        } else if self.variant == Variant::Filled {
            match self.status {
                Some(ValidateStatus::Error) => (theme.error.bg, Color::TRANSPARENT, theme.error.base),
                Some(ValidateStatus::Warning) => (theme.warning.bg, Color::TRANSPARENT, theme.warning.base),
                _ => (theme.color_fill_tertiary, Color::TRANSPARENT, theme.color_text),
            }
        } else {
            match self.status {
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

/// Password `Input.Password` using Rune's `.secure().revealed(visible)` + visibility eye toggle.
pub struct PasswordInput<'a> {
    key: String,
    edit: &'a TextEdit,
    visible: bool,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    acts: EditActs,
    on_toggle_visible: Option<rune::TxHandler>,
}

impl<'a> PasswordInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, visible: bool) -> Self {
        Self {
            key: key.into(), edit, visible, placeholder: String::new(), size: None,
            variant: Variant::Outlined, status: None, disabled: false, acts: EditActs::new(), on_toggle_visible: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self { self.acts.edit(f); self }
    pub fn on_toggle_visible<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_visible = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);

        let mut field = text_input(self.edit, font)
            .key(self.key.clone())
            .label(if !self.placeholder.is_empty() { self.placeholder.clone() } else { "Password".into() })
            .single_line().secure().revealed(self.visible).grow(1.0).min_w(0.0).h_full()
            .align_y(Align::Center).color(fg).caret(accent, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.disabled);
        if self.status == Some(ValidateStatus::Error) { field = field.invalid(true); }
        field = self.acts.apply(field, self.disabled);

        let eye_glyph = if self.visible { &crate::icons::EYE } else { &crate::icons::EYE_INVISIBLE };
        let eye_color = if self.disabled { theme.color_text_disabled } else { theme.color_text_tertiary };
        let mut eye_btn = el()
            .key(format!("{}/eye", self.key)).role("button")
            .label(if self.visible { "Hide password" } else { "Show password" })
            .w(20.0).h(20.0).center()
            .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
            .focusable(!self.disabled).keyboard_focus_only();
        if !self.disabled {
            eye_btn = eye_btn.hover_group_pointer();
            if let Some(h_tog) = self.on_toggle_visible { eye_btn = eye_btn.on_press(h_tog); }
        }
        eye_btn = eye_btn.child(
            AntIcon::new(eye_glyph).size(14.0).color(eye_color)
                .group_color(if self.disabled { eye_color } else { theme.color_text }).build(theme),
        );

        let wrap = row()
            .key(format!("{}/box", self.key)).w_full().h(h).px(field_pad_x(size)).gap(theme.padding_xxs)
            .center_y().fill(bg).radius(radius).child(field).child(eye_btn);
        apply_field_chrome(wrap, theme, self.variant, self.status, self.disabled, border, accent, hover_bg, None)
    }
}

/// Multi-line `Input.TextArea` supporting `auto_size(min, max)` and `show_count`.
pub struct TextArea<'a> {
    key: String,
    edit: &'a TextEdit,
    placeholder: String,
    min_rows: usize,
    max_rows: usize,
    show_count: bool,
    max_length: Option<usize>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    acts: EditActs,
}

impl<'a> TextArea<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: String::new(), min_rows: 3, max_rows: 6,
            show_count: false, max_length: None, size: None, variant: Variant::Outlined,
            status: None, disabled: false, acts: EditActs::new(),
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn auto_size(mut self, min_rows: usize, max_rows: usize) -> Self {
        self.min_rows = min_rows.max(1);
        self.max_rows = max_rows.max(self.min_rows);
        self
    }
    pub fn show_count(mut self, show: bool) -> Self { self.show_count = show; self }
    pub fn max_length(mut self, max: usize) -> Self { self.max_length = Some(max); self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self { self.acts.edit(f); self }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.acts.change(f); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);

        let mut field = text_input(self.edit, font)
            .key(self.key.clone())
            .label(if !self.placeholder.is_empty() { self.placeholder.clone() } else { "Text area".into() })
            .return_inserts_newline(true).w_full().color(fg)
            .caret(accent, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.disabled);
        if let Some(max) = self.max_length { field = field.max_len(max); }
        if self.status == Some(ValidateStatus::Error) { field = field.invalid(true); }
        field = self.acts.apply(field, self.disabled);

        let grown = auto_grow(field, self.min_rows, self.max_rows);
        let pad_y = if size == ComponentSize::Large { 7.0 } else if size == ComponentSize::Small { 2.0 } else { 4.0 };
        let box_col = col()
            .key(format!("{}/box", self.key)).w_full().px(field_pad_x(size)).py(pad_y)
            .fill(bg).radius(radius).child(grown);
        let box_col = apply_field_chrome(box_col, theme, self.variant, self.status, self.disabled, border, accent, hover_bg, None);

        if !self.show_count { return box_col; }
        let (count_str, over) = format_char_count(&self.edit.text, self.max_length);
        col().w_full().gap(4.0).child(box_col).child(
            row().w_full().justify_end().child(
                text(count_str).font(theme.font_sm()).color(if over { theme.error.base } else { theme.color_text_tertiary }),
            ),
        )
    }
}

/// `Input.Search` joining a text field seamlessly with a search action button.
pub struct SearchInput<'a> {
    key: String,
    edit: &'a TextEdit,
    placeholder: String,
    enter_button: Option<String>,
    size: Option<ComponentSize>,
    acts: EditActs,
    on_search: Option<rune::TxHandler>,
}

impl<'a> SearchInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: "Search...".into(), enter_button: None,
            size: None, acts: EditActs::new(), on_search: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn enter_button(mut self, label: impl Into<String>) -> Self { self.enter_button = Some(label.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self { self.acts.edit(f); self }

    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f2 = std::rc::Rc::new(f);
        let f3 = f2.clone();
        self.acts.submit(move |s, tx| f2(s, tx));
        self.on_search = Some(rune::TxHandler::new(move |s, tx| f3(s, tx)));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let r = field_radius(theme, Variant::Outlined, size);
        let is_primary = self.enter_button.is_some();
        let mut inp = Input::new(self.key.clone(), self.edit).placeholder(self.placeholder).size(size);
        inp.corners_override = Some([r, 0.0, 0.0, r]);
        if is_primary { inp.border_sides_override = Some([1.0, 0.0, 1.0, 1.0]); }
        inp.acts = self.acts;

        let mut btn = row()
            .key(format!("{}/btn", self.key)).role("button").label("Search").h(h).center().gap(6.0)
            .corners([0.0, r, r, 0.0]).cursor(Cursor::Pointer).focusable(true).keyboard_focus_only().press_on_return();
        if let Some(lbl) = self.enter_button {
            btn = btn
                .px(if size == ComponentSize::Small { 7.0 } else { 15.0 })
                .fill(theme.primary.base).hover_fill(theme.primary.hover).press_fill(theme.primary.active)
                .child(text(lbl).font(theme.size_font(size)).color(theme.components.button_primary_color));
        } else {
            btn = btn
                .w(h).fill(theme.color_bg_container)
                .border_sides([1.0, 1.0, 1.0, 0.0], theme.color_border).border_layout()
                .hover_group_pointer().hover_border(theme.primary.hover).press_border(theme.primary.active)
                .child(
                    AntIcon::new(&crate::icons::SEARCH)
                        .size(14.0).color(theme.color_text_secondary).group_color(theme.primary.hover).build(theme),
                );
        }
        if let Some(h_search) = self.on_search { btn = btn.on_press(h_search); }
        row().w_full().center_y().gap(0.0).child(inp.build(theme).grow(1.0).min_w(0.0)).child(btn)
    }
}

/// `Input.OTP`: segmented fixed-length code entry (`6` digits default).
pub struct OtpInput<'a> {
    key: String,
    edit: &'a TextEdit,
    length: usize,
    mask: bool,
    size: Option<ComponentSize>,
    status: Option<ValidateStatus>,
    disabled: bool,
    acts: EditActs,
}

impl<'a> OtpInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, length: 6, mask: false, size: None,
            status: None, disabled: false, acts: EditActs::new(),
        }
    }

    pub fn length(mut self, len: usize) -> Self { self.length = len.clamp(2, 10); self }
    pub fn mask(mut self, mask: bool) -> Self { self.mask = mask; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self { self.acts.edit(f); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let w = (h + 4.0).max(28.0);
        let radius = field_radius(theme, Variant::Outlined, size);
        let (bg, border, accent, _) = field_colors(theme, Variant::Outlined, self.status, self.disabled);
        let hover_b = field_hover_border(theme, self.status);
        let fg = if self.disabled { theme.color_text_disabled } else { theme.color_text };
        let chars: Vec<char> = self.edit.text.chars().take(self.length).collect();

        let mut hidden_input = text_input(self.edit, theme.font_base())
            .key(format!("{}/hidden", self.key)).label("One-time passcode")
            .single_line().max_len(self.length).read_only(self.disabled).w(1.0).h(1.0).opacity(0.01);
        hidden_input = self.acts.apply(hidden_input, self.disabled);

        let mut cells = row().key(self.key.clone()).gap(theme.padding_xs).center_y();
        for i in 0..self.length {
            let ch = chars.get(i).copied();
            let active = !self.disabled && i == chars.len().min(self.length - 1);
            let display = match ch {
                Some(_) if self.mask => "•".to_owned(),
                Some(c) => c.to_string(),
                None => String::new(),
            };
            let rest_b = border.unwrap_or(theme.color_border);
            let mut cell = el()
                .key(format!("{}/cell-{i}", self.key)).w(w).h(h).center().radius(radius).fill(bg)
                .border(1.0, if active { accent } else { rest_b }).border_layout()
                .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Text })
                .child(text(display).font(theme.size_font(size)).color(fg));
            if !self.disabled {
                let target = format!("{}/hidden", self.key);
                cell = cell.hover_border(hover_b).on_press(rune::TxHandler::any(move |tx: &mut Tx| {
                    tx.focus(&target, true);
                }));
                if active { cell = cell.box_shadow(theme.focus_ring(accent)); }
            }
            cells = cells.child(cell);
        }
        row().w_fit().center_y().child(cells).child(hidden_input)
    }
}
