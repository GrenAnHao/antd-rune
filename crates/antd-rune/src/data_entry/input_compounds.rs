//! Ant Design compound `Input` controls: `PasswordInput`, `TextArea`, `SearchInput`, and `OtpInput`.

use rune::{Align, Cursor, El, TextEdit, Tx, auto_grow, col, el, row, text, text_input};
use rune_headless::EditActs;

use super::{
    Input, PWD_VIS, apply_field_chrome, field_affix_color, field_colors, field_hover_border,
    field_pad_x, field_radius, field_text_color, format_char_count, input_clear_button,
    resolve_uncontrolled_edit, wire_uncontrolled_text_field,
};
use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

/// Password `Input.Password` using Rune's `.secure().revealed(visible)` + visibility eye toggle
/// with uncontrolled text & visibility fallback.
pub struct PasswordInput<'a> {
    key: String,
    edit: &'a TextEdit,
    visible: bool,
    visibility_toggle: bool,
    placeholder: String,
    prefix: Option<El>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    has_edit_lens: bool,
    acts: EditActs,
    on_toggle_visible: Option<rune::TxHandler>,
}

impl<'a> PasswordInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, visible: bool) -> Self {
        Self {
            key: key.into(), edit, visible, visibility_toggle: true, placeholder: String::new(),
            prefix: None, size: None, variant: Variant::Outlined, status: None, disabled: false,
            has_edit_lens: false, acts: EditActs::new(), on_toggle_visible: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(el); self }
    pub fn prefix_icon(mut self, icon: &'static rune::Icon) -> Self { self.prefix = Some(rune::icon(icon, 14.0)); self }
    pub fn visibility_toggle(mut self, show: bool) -> Self { self.visibility_toggle = show; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.has_edit_lens = true;
        self.acts.edit(f);
        self
    }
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
        let affix_c = field_affix_color(theme, self.status, self.disabled);

        let effective_edit = resolve_uncontrolled_edit(&self.key, self.edit, self.has_edit_lens);
        let is_visible = if self.on_toggle_visible.is_some() {
            self.visible
        } else {
            PWD_VIS.with(|m| m.borrow().get(&self.key).copied().unwrap_or(self.visible))
        };

        let mut field = text_input(&effective_edit, font)
            .key(self.key.clone())
            .label(if !self.placeholder.is_empty() { self.placeholder.clone() } else { "Password".into() })
            .single_line().secure().revealed(is_visible).grow(1.0).min_w(0.0).h_full()
            .align_y(Align::Center).color(fg).caret(accent, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.disabled);
        if self.status == Some(ValidateStatus::Error) { field = field.invalid(true); }
        if !self.has_edit_lens {
            field = wire_uncontrolled_text_field(
                field, self.key.clone(), effective_edit, false, None, self.disabled,
            );
        }
        field = self.acts.apply(field, self.disabled);

        let mut wrap = row()
            .key(format!("{}/box", self.key)).w_full().h(h).px(field_pad_x(size)).gap(theme.padding_xxs)
            .center_y().fill(bg).radius(radius);
        if let Some(pre) = self.prefix { wrap = wrap.child(pre.color(affix_c)); }
        wrap = wrap.child(field);

        if self.visibility_toggle {
            let eye_glyph = if is_visible { &crate::icons::EYE } else { &crate::icons::EYE_INVISIBLE };
            let eye_color = if self.disabled { theme.color_text_disabled } else { theme.color_text_tertiary };
            let mut eye_btn = el()
                .key(format!("{}/eye", self.key)).role("button")
                .label(if is_visible { "Hide password" } else { "Show password" })
                .w(20.0).h(20.0).center()
                .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
                .focusable(!self.disabled).keyboard_focus_only();
            if !self.disabled {
                eye_btn = eye_btn.hover_group_pointer();
                if let Some(h_tog) = self.on_toggle_visible {
                    eye_btn = eye_btn.on_press(h_tog);
                } else {
                    let k_vis = self.key.clone();
                    let cur_v = is_visible;
                    eye_btn = eye_btn.on_press(rune::TxHandler::from_erased(move |_, _| {
                        PWD_VIS.with(|m| { m.borrow_mut().insert(k_vis.clone(), !cur_v); });
                    }));
                }
            }
            eye_btn = eye_btn.child(
                AntIcon::new(eye_glyph).size(14.0).color(eye_color)
                    .group_color(if self.disabled { eye_color } else { theme.color_text }).build(theme),
            );
            wrap = wrap.child(eye_btn);
        }

        apply_field_chrome(wrap, theme, self.variant, self.status, self.disabled, border, accent, hover_bg, None)
    }
}

/// Multi-line `Input.TextArea` supporting `auto_size(min, max)`, `allow_clear`, `show_count`, and uncontrolled fallback.
pub struct TextArea<'a> {
    key: String,
    edit: &'a TextEdit,
    placeholder: String,
    min_rows: usize,
    max_rows: usize,
    allow_clear: bool,
    show_count: bool,
    max_length: Option<usize>,
    count_max: Option<usize>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    has_edit_lens: bool,
    acts: EditActs,
    on_clear: Option<rune::TxHandler>,
}

impl<'a> TextArea<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: String::new(), min_rows: 3, max_rows: 6,
            allow_clear: false, show_count: false, max_length: None, count_max: None,
            size: None, variant: Variant::Outlined, status: None, disabled: false,
            has_edit_lens: false, acts: EditActs::new(), on_clear: None,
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
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn show_count(mut self, show: bool) -> Self { self.show_count = show; self }
    pub fn max_length(mut self, max: usize) -> Self { self.max_length = Some(max); self }
    pub fn count_max(mut self, max: usize) -> Self { self.count_max = Some(max); self.show_count = true; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.has_edit_lens = true;
        self.acts.edit(f);
        self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.acts.change(f); self }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.on_clear = Some(rune::TxHandler::new(f)); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let font = theme.size_font(size);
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

        let mut field = text_input(&effective_edit, font)
            .key(self.key.clone())
            .label(if !self.placeholder.is_empty() { self.placeholder.clone() } else { "Text area".into() })
            .return_inserts_newline(true).w_full().color(fg)
            .caret(accent, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.disabled);
        if let Some(max) = self.max_length { field = field.max_len(max); }
        if eff_status == Some(ValidateStatus::Error) { field = field.invalid(true); }
        if !self.has_edit_lens {
            field = wire_uncontrolled_text_field(
                field, self.key.clone(), effective_edit.clone(), true, self.max_length, self.disabled,
            );
        }
        field = self.acts.apply(field, self.disabled);

        let grown = auto_grow(field, self.min_rows, self.max_rows);
        let pad_y = if size == ComponentSize::Large { 7.0 } else if size == ComponentSize::Small { 2.0 } else { 4.0 };
        let mut box_row = row()
            .key(format!("{}/box", self.key)).w_full().px(field_pad_x(size)).py(pad_y).gap(theme.padding_xxs)
            .items_start().fill(bg).radius(radius)
            .child(grown.grow(1.0).min_w(0.0));
        if self.allow_clear && !self.disabled && !effective_edit.text.is_empty() {
            let unc_k = (!self.has_edit_lens).then(|| self.key.clone());
            box_row = box_row.child(input_clear_button(
                format!("{}/clear", self.key), "Clear text area", self.on_clear, unc_k, theme,
            ));
        }
        let box_col = apply_field_chrome(box_row, theme, self.variant, eff_status, self.disabled, border, accent, hover_bg, None);

        if !self.show_count { return box_col; }
        col().w_full().gap(4.0).child(box_col).child(
            row().w_full().justify_end().child(
                text(count_str).font(theme.font_sm()).color(if over_limit { theme.error.base } else { theme.color_text_tertiary }),
            ),
        )
    }
}

/// `Input.Search` joining a text field seamlessly with a search action button, supporting `loading`, `allow_clear`, `variant`, and `status`.
pub struct SearchInput<'a> {
    key: String,
    edit: &'a TextEdit,
    placeholder: String,
    enter_button: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    allow_clear: bool,
    loading: bool,
    disabled: bool,
    has_edit_lens: bool,
    acts: EditActs,
    on_search: Option<rune::TxHandler>,
    on_clear: Option<rune::TxHandler>,
}

impl<'a> SearchInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: "Search...".into(), enter_button: None,
            size: None, variant: Variant::Outlined, status: None, allow_clear: false,
            loading: false, disabled: false, has_edit_lens: false, acts: EditActs::new(),
            on_search: None, on_clear: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn enter_button(mut self, label: impl Into<String>) -> Self { self.enter_button = Some(label.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.has_edit_lens = true;
        self.acts.edit(f);
        self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f));
        self
    }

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
        let r = field_radius(theme, self.variant, size);
        let is_primary = self.enter_button.is_some();
        let mut inp = Input::new(self.key.clone(), self.edit)
            .placeholder(self.placeholder)
            .size(size)
            .variant(self.variant)
            .status_opt(self.status)
            .allow_clear(self.allow_clear)
            .disabled(self.disabled);
        inp.corners_override = Some([r, 0.0, 0.0, r]);
        if is_primary && self.variant == Variant::Outlined {
            inp.border_sides_override = Some([1.0, 0.0, 1.0, 1.0]);
        }
        inp.has_edit_lens = self.has_edit_lens;
        inp.acts = self.acts;
        inp.on_clear = self.on_clear;

        let btn_inactive = self.disabled || self.loading;
        let mut btn = row()
            .key(format!("{}/btn", self.key)).role("button").label("Search").h(h).center().gap(6.0)
            .corners([0.0, r, r, 0.0])
            .cursor(if self.disabled { Cursor::NotAllowed } else if self.loading { Cursor::Default } else { Cursor::Pointer })
            .focusable(!btn_inactive).keyboard_focus_only().press_on_return();
        if let Some(lbl) = self.enter_button {
            let fill = if self.disabled { theme.color_bg_container_disabled } else if self.loading { theme.primary.base.alpha(0.65) } else { theme.primary.base };
            let fg = if self.disabled { theme.color_text_disabled } else { theme.components.button_primary_color };
            btn = btn.px(if size == ComponentSize::Small { 7.0 } else { 15.0 }).fill(fill);
            if !btn_inactive {
                btn = btn.hover_fill(theme.primary.hover).press_fill(theme.primary.active);
            }
            if self.loading {
                btn = btn.child(AntIcon::new(&crate::icons::LOADING).size(13.0).color(fg).spin(true).build(theme));
            }
            btn = btn.child(text(lbl).font(theme.size_font(size)).color(fg));
        } else {
            let icon_c = if self.disabled { theme.color_text_disabled } else { theme.color_text_secondary };
            let glyph = if self.loading { &crate::icons::LOADING } else { &crate::icons::SEARCH };
            btn = btn
                .w(h).fill(if self.disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                .border_sides([1.0, 1.0, 1.0, 0.0], theme.color_border).border_layout();
            if !btn_inactive {
                btn = btn.hover_group_pointer().hover_border(theme.primary.hover).press_border(theme.primary.active);
            }
            btn = btn.child(
                AntIcon::new(glyph).size(14.0).color(icon_c).spin(self.loading)
                    .group_color(if btn_inactive { icon_c } else { theme.primary.hover }).build(theme),
            );
        }
        if !btn_inactive && let Some(h_search) = self.on_search { btn = btn.on_press(h_search); }
        row().w_full().center_y().gap(0.0).child(inp.build(theme).grow(1.0).min_w(0.0)).child(btn)
    }
}

/// `Input.OTP`: segmented fixed-length code entry (`6` digits default) supporting `variant`,
/// custom `mask_char`, `separator`, `uppercase`, `status`, and uncontrolled fallback.
pub struct OtpInput<'a> {
    key: String,
    edit: &'a TextEdit,
    length: usize,
    mask: Option<String>,
    separator: Option<String>,
    uppercase: bool,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    has_edit_lens: bool,
    acts: EditActs,
}

impl<'a> OtpInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, length: 6, mask: None, separator: None, uppercase: false,
            size: None, variant: Variant::Outlined, status: None, disabled: false,
            has_edit_lens: false, acts: EditActs::new(),
        }
    }

    pub fn length(mut self, len: usize) -> Self { self.length = len.clamp(2, 10); self }
    pub fn mask(mut self, mask: bool) -> Self { self.mask = mask.then(|| "•".into()); self }
    pub fn mask_char(mut self, ch: impl Into<String>) -> Self { self.mask = Some(ch.into()); self }
    pub fn separator(mut self, sep: impl Into<String>) -> Self { self.separator = Some(sep.into()); self }
    pub fn uppercase(mut self, upper: bool) -> Self { self.uppercase = upper; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.has_edit_lens = true;
        self.acts.edit(f);
        self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.acts.change(f); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let w = (h + 4.0).max(28.0);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let hover_b = field_hover_border(theme, self.status);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);

        let effective_edit = resolve_uncontrolled_edit(&self.key, self.edit, self.has_edit_lens);
        let chars: Vec<char> = effective_edit.text.chars().take(self.length).collect();

        let hidden_key = format!("{}/hidden", self.key);
        let mut hidden_input = text_input(&effective_edit, theme.font_base())
            .key(hidden_key.clone()).label("One-time passcode")
            .single_line().max_len(self.length).read_only(self.disabled).w(1.0).h(1.0).opacity(0.01);
        if !self.has_edit_lens {
            hidden_input = wire_uncontrolled_text_field(
                hidden_input, self.key.clone(), effective_edit, false, Some(self.length), self.disabled,
            );
        }
        hidden_input = self.acts.apply(hidden_input, self.disabled);

        let mut cells = row().key(self.key.clone()).gap(theme.padding_xs).center_y();
        for i in 0..self.length {
            let ch = chars.get(i).copied();
            let active = !self.disabled && i == chars.len().min(self.length - 1);
            let display = match ch {
                Some(_) if self.mask.is_some() => self.mask.clone().unwrap_or_default(),
                Some(c) if self.uppercase => c.to_uppercase().to_string(),
                Some(c) => c.to_string(),
                None => String::new(),
            };
            let mut cell = el()
                .key(format!("{}/cell-{i}", self.key)).w(w).h(h).center().radius(radius).fill(bg)
                .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Text })
                .child(text(display).font(theme.size_font(size)).color(fg));
            match (self.variant, border) {
                (Variant::Underlined, Some(b)) => {
                    cell = cell.border_sides([0.0, 0.0, 1.0, 0.0], if active { accent } else { b }).border_layout();
                }
                (Variant::Filled, Some(b)) => {
                    cell = cell.border(1.0, if active { accent } else { b }).border_layout();
                    if !self.disabled { cell = cell.hover_fill(hover_bg); }
                }
                (Variant::Outlined, Some(b)) => {
                    cell = cell.border(1.0, if active { accent } else { b }).border_layout();
                }
                _ => {}
            }
            if !self.disabled {
                let target = hidden_key.clone();
                cell = cell.hover_border(hover_b).on_press(rune::TxHandler::any(move |tx: &mut Tx| {
                    tx.focus(&target, true);
                }));
                if active && self.variant == Variant::Outlined {
                    cell = cell.box_shadow(theme.focus_ring(accent));
                }
            }
            cells = cells.child(cell);
            if let Some(sep) = &self.separator
                && i + 1 < self.length
            {
                cells = cells.child(text(sep.clone()).font(theme.font_base()).color(theme.color_text_tertiary));
            }
        }
        row().w_fit().center_y().child(cells).child(hidden_input)
    }
}
