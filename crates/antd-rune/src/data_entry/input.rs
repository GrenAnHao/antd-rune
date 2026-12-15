//! Ant Design `Input`, `TextArea`, `SearchInput`, `PasswordInput`, and `OtpInput` (`Data Entry`).

#[path = "input_compounds.rs"]
mod input_compounds;
#[path = "input_otp.rs"]
mod input_otp;
#[path = "input_parts.rs"]
mod input_parts;
#[path = "input_search.rs"]
mod input_search;
#[path = "input_styles.rs"]
mod input_styles;

use std::rc::Rc;

use rune::{
    Align, BoolHandler, Color, EditLens, El, KeyEvent, KeyHandler, TextEdit, Tx, TxHandler, row,
    text, text_input,
};

pub use input_compounds::{PasswordInput, TextArea};
pub use input_otp::OtpInput;
pub(crate) use input_parts::{
    AffixContent, FieldChromeOpts, apply_exceed_formatter, apply_focus_field_chrome,
    apply_uncontrolled_text_key, apply_uncontrolled_text_key_diff, field_affix_color, field_colors,
    field_focus_halo, field_hover_border, field_pad_x, field_radius, field_text_color,
    format_count_config, input_clear_button_with_icon, resolve_uncontrolled_edit,
    textarea_height_or, textarea_resize_grip,
};
pub use input_parts::{
    CountConfig, FocusCursor, count_graphemes, focus_edit, focus_uncontrolled_input,
    read_uncontrolled_input, truncate_graphemes, write_uncontrolled_input,
};
pub use input_search::SearchInput;
pub use input_styles::{
    InputPart, InputStyleInfo, InputStyles, OtpStyleInfo, OtpStyles, SearchStyleInfo,
    SearchStyles, TextAreaStyleInfo, TextAreaStyles,
};

use crate::context::UiCtx;
use crate::primitives::{FieldChrome, IconSource, PartModifiers};
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

type InputStylesFn = Rc<dyn Fn(InputStyleInfo) -> InputStyles>;

/// Single-line Ant Design `Input` with uncontrolled fallback, prefix/suffix, advanced `CountConfig`,
/// `allow_clear` (controlled & uncontrolled), addons, 4-variant focus chrome, `InputPart`
/// modifiers, and semantic `styles`.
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
    clear_icon: Option<IconSource>,
    show_count: bool,
    max_length: Option<usize>,
    count_max: Option<usize>,
    count_cfg: Option<CountConfig>,
    prefix: Option<AffixContent>,
    suffix: Option<AffixContent>,
    addon_before: Option<String>,
    addon_after: Option<String>,
    width: Option<f32>,
    pub(crate) corners_override: Option<[f32; 4]>,
    pub(crate) border_sides_override: Option<[f32; 4]>,
    font_size_override: Option<f32>,
    px_override: Option<f32>,
    label: Option<String>,
    described_by: Option<String>,
    styles: Option<InputStyles>,
    styles_fn: Option<InputStylesFn>,
    parts: PartModifiers<InputPart>,
    pub(crate) edit_lens: Option<EditLens>,
    pub(crate) on_change: Option<TxHandler>,
    pub(crate) on_submit: Option<TxHandler>,
    pub(crate) on_clear: Option<TxHandler>,
    on_focus: Option<TxHandler>,
    on_blur: Option<TxHandler>,
    on_focus_change: Option<BoolHandler>,
    on_input_key: Option<KeyHandler>,
}

impl<'a> Input<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: String::new(), size: None, variant: Variant::Outlined,
            status: None, disabled: false, read_only: false, allow_clear: false, clear_icon: None,
            show_count: false, max_length: None, count_max: None, count_cfg: None,
            prefix: None, suffix: None, addon_before: None, addon_after: None, width: None,
            corners_override: None, border_sides_override: None, font_size_override: None,
            px_override: None, label: None, described_by: None, styles: None, styles_fn: None,
            parts: PartModifiers::new(), edit_lens: None, on_change: None, on_submit: None,
            on_clear: None, on_focus: None, on_blur: None, on_focus_change: None,
            on_input_key: None,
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
    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self { self.clear_icon = Some(icon.into()); self }
    pub fn show_count(mut self, show: bool) -> Self { self.show_count = show; self }
    pub fn max_length(mut self, max: usize) -> Self { self.max_length = Some(max); self }
    /// Soft max character budget (Ant Design 5.10+ `count.max`): highlights counter red without truncating.
    pub fn count_max(mut self, max: usize) -> Self { self.count_max = Some(max); self.show_count = true; self }
    pub fn count(mut self, cfg: CountConfig) -> Self { self.show_count = cfg.show; self.count_cfg = Some(cfg); self }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(AffixContent::El(el)); self }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.prefix = Some(AffixContent::Icon(icon.into())); self }
    pub fn suffix(mut self, el: El) -> Self { self.suffix = Some(AffixContent::El(el)); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix = Some(AffixContent::Icon(icon.into())); self }
    pub fn addon_before(mut self, text: impl Into<String>) -> Self { self.addon_before = Some(text.into()); self }
    pub fn addon_after(mut self, text: impl Into<String>) -> Self { self.addon_after = Some(text.into()); self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn corners(mut self, corners: [f32; 4]) -> Self { self.corners_override = Some(corners); self }
    pub fn border_sides(mut self, sides: [f32; 4]) -> Self { self.border_sides_override = Some(sides); self }
    pub fn font_size(mut self, px: f32) -> Self { self.font_size_override = Some(px); self }
    pub fn padding_x(mut self, px: f32) -> Self { self.px_override = Some(px); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn described_by(mut self, id: impl Into<String>) -> Self { self.described_by = Some(id.into()); self }
    pub fn styles(mut self, styles: InputStyles) -> Self { self.styles = Some(styles); self }
    pub fn styles_fn(mut self, f: impl Fn(InputStyleInfo) -> InputStyles + 'static) -> Self {
        self.styles_fn = Some(Rc::new(f));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<InputPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    pub fn map_part(mut self, part: InputPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edit_lens = Some(EditLens::new(f));
        self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_change = Some(TxHandler::new(f));
        self
    }
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_submit = Some(TxHandler::new(f));
        self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(f));
        self
    }
    pub fn on_focus<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_focus = Some(TxHandler::new(f));
        self
    }
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_blur = Some(TxHandler::new(f));
        self
    }
    pub fn on_focus_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_focus_change = Some(BoolHandler::new(f));
        self
    }
    pub fn on_input_key<S: 'static>(mut self, f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static) -> Self {
        self.on_input_key = Some(KeyHandler::new(f));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.status = self.status.or(cx.field_status());
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let size = self.size.unwrap_or(theme.component_size);
        let font = match self.font_size_override {
            Some(sz) => rune::TextStyle::new(sz, 400.0).lh((sz * 1.45).round()),
            None => theme.size_font(size),
        };
        let h = self.font_size_override.map_or_else(|| theme.size_height(size), |sz| (sz * 1.6 + 12.0).max(theme.size_height(size)));

        let has_lens = self.edit_lens.is_some();
        let effective_edit = resolve_uncontrolled_edit(cx, &self.key, self.edit, has_lens);
        let count_limit = self.count_max.or(self.max_length);
        let (count_str, over_limit) = format_count_config(&effective_edit.text, self.count_cfg.as_ref(), count_limit);
        let eff_status = if over_limit && self.status.is_none() {
            Some(ValidateStatus::Error)
        } else {
            self.status
        };

        let focused = !self.disabled && FieldChrome::is_focused(cx, &self.key);
        let resolved_styles = if let Some(f) = &self.styles_fn {
            f(InputStyleInfo { size, variant: self.variant, status: eff_status, disabled: self.disabled, focused })
        } else {
            self.styles.unwrap_or_default()
        };
        let radius = resolved_styles.root_radius.unwrap_or_else(|| field_radius(theme, self.variant, size));
        let fg = resolved_styles.input_color.unwrap_or_else(|| {
            if over_limit && !self.disabled {
                theme.error.base
            } else {
                field_text_color(theme, self.variant, eff_status, self.disabled)
            }
        });
        let affix_c = field_affix_color(theme, eff_status, self.disabled);

        let a11y_label = self.label
            .or_else(|| (!self.placeholder.is_empty()).then(|| self.placeholder.clone()))
            .unwrap_or_else(|| "Input".into());
        let mut field = text_input(&effective_edit, font)
            .key(self.key.clone()).label(a11y_label).single_line().grow(1.0).min_w(0.0).h_full()
            .align_y(Align::Center).color(fg).caret(theme.color_text, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.read_only || self.disabled);
        if let Some(max) = self.max_length { field = field.max_len(max); }
        if let Some(desc) = self.described_by { field = field.described_by(desc); }
        if eff_status == Some(ValidateStatus::Error) { field = field.invalid(true); }

        if has_lens && !self.read_only {
            if let Some(lens) = &self.edit_lens {
                field = field.on_edit_handler(lens.clone());
            }
            if !self.disabled {
                let lens_chg = self.edit_lens.clone();
                let cfg_chg = self.count_cfg.clone();
                let user_chg = self.on_change.clone();
                field = field.on_input_change_handler(TxHandler::from_erased(move |mut s, tx| {
                    if let Some(lens) = &lens_chg
                        && let Some(ed) = lens.try_call(s.reborrow())
                    {
                        apply_exceed_formatter(ed, cfg_chg.as_ref());
                    }
                    if let Some(ch) = &user_chg {
                        ch.call(s, tx);
                    }
                }));
                if let Some(sub) = &self.on_submit {
                    field = field.on_submit_handler(sub.clone());
                }
                if let Some(uk) = &self.on_input_key {
                    field = field.on_input_key_handler(uk.clone());
                }
            }
        } else if !self.read_only {
            field = input_parts::wire_uncontrolled_text_field_with_count(
                cx, field, self.key.clone(), effective_edit.clone(), false, self.max_length,
                self.count_cfg.clone(), self.on_change.clone(), self.on_submit.clone(),
                self.on_input_key, self.disabled,
            );
        }

        if !self.disabled && (self.on_focus.is_some() || self.on_blur.is_some() || self.on_focus_change.is_some()) {
            let uf = self.on_focus;
            let ub = self.on_blur;
            let ufc = self.on_focus_change;
            field = field.on_focus_change_handler(BoolHandler::from_erased(move |mut s, foc, tx| {
                if let Some(h) = &ufc { h.call(s.reborrow(), foc, tx); }
                if foc {
                    if let Some(h) = &uf { h.call(s, tx); }
                } else if let Some(h) = &ub {
                    h.call(s, tx);
                }
            }));
        }

        let box_corners = self.corners_override.unwrap_or_else(|| {
            let l = if self.addon_before.is_some() { 0.0 } else { radius };
            let r = if self.addon_after.is_some() { 0.0 } else { radius };
            [l, r, r, l]
        });
        let pad_x = self.px_override.unwrap_or_else(|| field_pad_x(size));
        let mut box_row = row()
            .key(format!("{}/box", self.key)).h(h).px(pad_x).gap(theme.padding_xxs)
            .center_y().corners(box_corners);
        if self.addon_before.is_none() && self.addon_after.is_none() {
            box_row = if let Some(w) = self.width { box_row.w(w) } else { box_row.w_full() };
        }

        if let Some(prefix) = self.prefix {
            let prefix_el = prefix.render(cx, 14.0, resolved_styles.prefix_color.unwrap_or(affix_c));
            box_row = box_row.child(self.parts.apply_part(InputPart::Prefix, prefix_el, theme));
        }
        box_row = box_row.child(row().grow(1.0).min_w(0.0).h_full().clip_x().child(field));

        if self.allow_clear && !self.disabled && !self.read_only && !effective_edit.text.is_empty() {
            let clr = input_clear_button_with_icon(
                cx,
                format!("{}/clear", self.key),
                "Clear input",
                self.clear_icon.unwrap_or_else(|| IconSource::from(&crate::icons::CLOSE_CIRCLE_FILLED)),
                resolved_styles.clear_color,
                self.on_clear,
                self.edit_lens,
                self.on_change,
                self.key.clone(),
                has_lens,
            );
            box_row = box_row.child(self.parts.apply_part(InputPart::ClearButton, clr, theme));
        }
        if self.show_count {
            let count_c = resolved_styles
                .count_color
                .unwrap_or_else(|| if over_limit { theme.error.base } else { theme.color_text_tertiary });
            let count_el = text(count_str).font(theme.font_sm()).color(count_c);
            box_row = box_row.child(self.parts.apply_part(InputPart::Count, count_el, theme));
        }
        if let Some(suffix) = self.suffix {
            let suffix_el = suffix.render(cx, 14.0, resolved_styles.suffix_color.unwrap_or(affix_c));
            box_row = box_row.child(self.parts.apply_part(InputPart::Suffix, suffix_el, theme));
        }

        let chrome_row = apply_focus_field_chrome(
            box_row, cx, self.key, self.variant, eff_status, self.disabled,
            FieldChromeOpts {
                border_sides_override: self.border_sides_override,
                border_override: resolved_styles.root_border_color,
                bg_override: resolved_styles.root_bg,
                border_width_override: resolved_styles.root_border_width,
            },
        );
        let frame_row = self.parts.apply_part(InputPart::Frame, chrome_row, theme);

        let root = if self.addon_before.is_none() && self.addon_after.is_none() {
            frame_row
        } else {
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

            let mut outer = row().center_y().gap(0.0);
            outer = if let Some(w) = self.width { outer.w(w) } else { outer.w_full() };
            if let Some(before) = self.addon_before {
                outer = outer.child(
                    rune::el().h(h).px(pad_x).center().fill(addon_bg)
                        .border_sides([1.0, 0.0, 1.0, 1.0], addon_border).border_layout()
                        .corners([radius, 0.0, 0.0, radius])
                        .child(text(before).font(font).color(addon_fg)),
                );
            }
            outer = outer.child(frame_row.grow(1.0).min_w(0.0));
            if let Some(after) = self.addon_after {
                outer = outer.child(
                    rune::el().h(h).px(pad_x).center().fill(addon_bg)
                        .border_sides([1.0, 1.0, 1.0, 0.0], addon_border).border_layout()
                        .corners([0.0, radius, radius, 0.0])
                        .child(text(after).font(font).color(addon_fg)),
                );
            }
            outer
        };

        let root = self.parts.apply_part(InputPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}
