//! Ant Design compound `Input` controls: `PasswordInput`, `TextArea`, and `SearchInput`.

use std::rc::Rc;

use rune::{
    Align, BoolHandler, Color, Cursor, EditLens, El, ScrollSpec, TextEdit, Tx, TxHandler,
    auto_grow, col, el, row, text, text_input,
};
use rune_headless::EditActs;

use super::Input;
use super::input_parts::{
    CountConfig, FieldChromeOpts, INPUT_TEXT, PWD_VIS, apply_exceed_formatter,
    apply_focus_field_chrome, field_affix_color, field_pad_x, field_radius, field_text_color,
    format_count_config, input_clear_button_with_icon, is_input_focused, resolve_uncontrolled_edit,
    textarea_height_or, textarea_resize_grip, wire_uncontrolled_text_field_with_count,
};
use super::input_styles::{
    InputStyleInfo, InputStyles, SearchStyleInfo, SearchStyles, TextAreaStyleInfo, TextAreaStyles,
};
use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

type IconRenderFn = Rc<dyn Fn(bool) -> El>;
type InputStylesFn = Rc<dyn Fn(InputStyleInfo) -> InputStyles>;
type TextAreaStylesFn = Rc<dyn Fn(TextAreaStyleInfo) -> TextAreaStyles>;
type SearchStylesFn = Rc<dyn Fn(SearchStyleInfo) -> SearchStyles>;

/// Password `Input.Password` using Rune's `.secure().revealed(visible)` + visibility eye toggle,
/// custom `icon_render`, extra `suffix`, `allow_clear`, semantic `styles`, and uncontrolled fallback.
pub struct PasswordInput<'a> {
    key: String,
    edit: &'a TextEdit,
    visible: bool,
    visibility_toggle: bool,
    placeholder: String,
    prefix: Option<El>,
    suffix: Option<El>,
    icon_render: Option<IconRenderFn>,
    allow_clear: bool,
    clear_icon: Option<&'static rune::Icon>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    width: Option<f32>,
    styles: Option<InputStyles>,
    styles_fn: Option<InputStylesFn>,
    edit_lens: Option<EditLens>,
    acts: EditActs,
    on_change: Option<TxHandler>,
    on_clear: Option<TxHandler>,
    on_toggle_visible: Option<TxHandler>,
}

impl<'a> PasswordInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, visible: bool) -> Self {
        Self {
            key: key.into(), edit, visible, visibility_toggle: true, placeholder: String::new(),
            prefix: None, suffix: None, icon_render: None, allow_clear: false, clear_icon: None,
            size: None, variant: Variant::Outlined, status: None, disabled: false, width: None,
            styles: None, styles_fn: None, edit_lens: None, acts: EditActs::new(),
            on_change: None, on_clear: None, on_toggle_visible: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(el); self }
    pub fn prefix_icon(mut self, icon: &'static rune::Icon) -> Self { self.prefix = Some(rune::icon(icon, 14.0)); self }
    pub fn suffix(mut self, el: El) -> Self { self.suffix = Some(el); self }
    pub fn icon_render(mut self, f: impl Fn(bool) -> El + 'static) -> Self { self.icon_render = Some(Rc::new(f)); self }
    pub fn visibility_toggle(mut self, show: bool) -> Self { self.visibility_toggle = show; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn clear_icon(mut self, icon: &'static rune::Icon) -> Self { self.clear_icon = Some(icon); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn styles(mut self, styles: InputStyles) -> Self { self.styles = Some(styles); self }
    pub fn styles_fn(mut self, f: impl Fn(InputStyleInfo) -> InputStyles + 'static) -> Self {
        self.styles_fn = Some(Rc::new(f));
        self
    }
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens = EditLens::new(f);
        self.edit_lens = Some(lens.clone());
        self.acts.edit_lens(lens);
        self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let h = TxHandler::new(f);
        self.on_change = Some(h.clone());
        self.acts.change_handler(h);
        self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(f));
        self
    }
    pub fn on_toggle_visible<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_visible = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let focused = !self.disabled && is_input_focused(&self.key);
        let resolved_styles = if let Some(f) = &self.styles_fn {
            f(InputStyleInfo { size, variant: self.variant, status: self.status, disabled: self.disabled, focused })
        } else {
            self.styles.unwrap_or_default()
        };
        let radius = resolved_styles.root_radius.unwrap_or_else(|| field_radius(theme, self.variant, size));
        let fg = resolved_styles
            .input_color
            .unwrap_or_else(|| field_text_color(theme, self.variant, self.status, self.disabled));
        let affix_c = field_affix_color(theme, self.status, self.disabled);

        let has_lens = self.edit_lens.is_some();
        let effective_edit = resolve_uncontrolled_edit(&self.key, self.edit, has_lens);
        let is_visible = if self.on_toggle_visible.is_some() {
            self.visible
        } else {
            PWD_VIS.with(|m| m.borrow().get(&self.key).copied().unwrap_or(self.visible))
        };

        let mut field = text_input(&effective_edit, font)
            .key(self.key.clone())
            .label(if !self.placeholder.is_empty() { self.placeholder.clone() } else { "Password".into() })
            .single_line().secure().revealed(is_visible).grow(1.0).min_w(0.0).h_full()
            .align_y(Align::Center).color(fg).caret(theme.color_text, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.disabled);
        if self.status == Some(ValidateStatus::Error) { field = field.invalid(true); }
        if !has_lens {
            field = wire_uncontrolled_text_field_with_count(
                field, self.key.clone(), effective_edit.clone(), false, None, None, self.on_change.clone(), None, None, self.disabled,
            );
        }
        field = self.acts.apply(field, self.disabled);

        let mut wrap = row()
            .key(format!("{}/box", self.key))
            .h(h).px(field_pad_x(size)).gap(theme.padding_xxs).center_y().radius(radius);
        wrap = if let Some(w) = self.width { wrap.w(w) } else { wrap.w_full() };
        if let Some(pre) = self.prefix {
            wrap = wrap.child(
                row()
                    .center_y()
                    .color(resolved_styles.prefix_color.unwrap_or(affix_c))
                    .child(pre),
            );
        }
        wrap = wrap.child(row().grow(1.0).min_w(0.0).h_full().clip_x().child(field));

        if self.allow_clear && !self.disabled && !effective_edit.text.is_empty() {
            wrap = wrap.child(input_clear_button_with_icon(
                format!("{}/clear", self.key), "Clear password",
                self.clear_icon.unwrap_or(&crate::icons::CLOSE_CIRCLE_FILLED),
                resolved_styles.clear_color, self.on_clear, self.edit_lens, self.on_change,
                self.key.clone(), has_lens, theme,
            ));
        }

        if self.visibility_toggle {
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
                    eye_btn = eye_btn.on_press(TxHandler::from_erased(move |_, _| {
                        PWD_VIS.with(|m| { m.borrow_mut().insert(k_vis.clone(), !cur_v); });
                    }));
                }
            }
            let eye_icon = if let Some(renderer) = &self.icon_render {
                renderer(is_visible)
            } else {
                let eye_glyph = if is_visible { &crate::icons::EYE } else { &crate::icons::EYE_INVISIBLE };
                AntIcon::new(eye_glyph).size(14.0).color(eye_color)
                    .group_color(if self.disabled { eye_color } else { theme.color_text }).build(theme)
            };
            eye_btn = eye_btn.child(eye_icon);
            wrap = wrap.child(eye_btn);
        }
        if let Some(suf) = self.suffix {
            wrap = wrap.child(
                row()
                    .center_y()
                    .color(resolved_styles.suffix_color.unwrap_or(affix_c))
                    .child(suf),
            );
        }

        apply_focus_field_chrome(
            wrap, self.key, theme, self.variant, self.status, self.disabled,
            FieldChromeOpts {
                focused,
                border_sides_override: None,
                border_override: resolved_styles.root_border_color,
                bg_override: resolved_styles.root_bg,
                border_width_override: resolved_styles.root_border_width,
            },
        )
    }
}

/// Multi-line `Input.TextArea` supporting `rows`, `auto_size`, `auto_size_bool`, fixed `.height(f32)`
/// + drag `.resizable(bool)`, `allow_clear`, `show_count`, `CountConfig`, `styles`, and uncontrolled fallback.
pub struct TextArea<'a> {
    key: String,
    edit: &'a TextEdit,
    placeholder: String,
    min_rows: usize,
    max_rows: usize,
    fixed_rows: Option<usize>,
    fixed_height: Option<f32>,
    resizable: Option<bool>,
    allow_clear: bool,
    clear_icon: Option<&'static rune::Icon>,
    show_count: bool,
    max_length: Option<usize>,
    count_max: Option<usize>,
    count_cfg: Option<CountConfig>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    width: Option<f32>,
    styles: Option<TextAreaStyles>,
    styles_fn: Option<TextAreaStylesFn>,
    edit_lens: Option<EditLens>,
    on_change: Option<TxHandler>,
    on_clear: Option<TxHandler>,
    on_focus: Option<TxHandler>,
    on_blur: Option<TxHandler>,
}

impl<'a> TextArea<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: String::new(), min_rows: 3, max_rows: 6,
            fixed_rows: None, fixed_height: None, resizable: None,
            allow_clear: false, clear_icon: None, show_count: false, max_length: None,
            count_max: None, count_cfg: None, size: None, variant: Variant::Outlined,
            status: None, disabled: false, width: None, styles: None, styles_fn: None,
            edit_lens: None, on_change: None, on_clear: None, on_focus: None, on_blur: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn rows(mut self, rows: usize) -> Self { self.fixed_rows = Some(rows.max(1)); self }
    pub fn height(mut self, h: f32) -> Self { self.fixed_height = Some(h.max(32.0)); self }
    pub fn resizable(mut self, on: bool) -> Self { self.resizable = Some(on); self }
    pub fn auto_size(mut self, min_rows: usize, max_rows: usize) -> Self {
        self.fixed_rows = None;
        self.fixed_height = None;
        self.min_rows = min_rows.max(1);
        self.max_rows = max_rows.max(self.min_rows);
        self.resizable = Some(false);
        self
    }
    pub fn auto_size_bool(self, on: bool) -> Self {
        if on { self.auto_size(1, 24) } else { self }
    }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn clear_icon(mut self, icon: &'static rune::Icon) -> Self { self.clear_icon = Some(icon); self }
    pub fn show_count(mut self, show: bool) -> Self { self.show_count = show; self }
    pub fn max_length(mut self, max: usize) -> Self { self.max_length = Some(max); self }
    pub fn count_max(mut self, max: usize) -> Self { self.count_max = Some(max); self.show_count = true; self }
    pub fn count(mut self, cfg: CountConfig) -> Self { self.show_count = cfg.show; self.count_cfg = Some(cfg); self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn styles(mut self, styles: TextAreaStyles) -> Self { self.styles = Some(styles); self }
    pub fn styles_fn(mut self, f: impl Fn(TextAreaStyleInfo) -> TextAreaStyles + 'static) -> Self {
        self.styles_fn = Some(Rc::new(f));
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

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let font = theme.size_font(size);
        let lh = if font.line_height > 0.0 { font.line_height } else { 22.0 };
        let radius = field_radius(theme, self.variant, size);

        let has_lens = self.edit_lens.is_some();
        let effective_edit = resolve_uncontrolled_edit(&self.key, self.edit, has_lens);
        let count_limit = self.count_max.or(self.max_length);
        let (count_str, over_limit) = format_count_config(&effective_edit.text, self.count_cfg.as_ref(), count_limit);
        let eff_status = if over_limit && self.status.is_none() {
            Some(ValidateStatus::Error)
        } else {
            self.status
        };
        let focused = !self.disabled && is_input_focused(&self.key);
        let resolved_styles = if let Some(f) = &self.styles_fn {
            f(TextAreaStyleInfo {
                size, variant: self.variant, status: eff_status, disabled: self.disabled,
                focused, show_count: self.show_count,
            })
        } else {
            self.styles.unwrap_or_default()
        };
        let fg = resolved_styles.textarea_color.unwrap_or_else(|| {
            if over_limit && !self.disabled {
                theme.error.base
            } else {
                field_text_color(theme, self.variant, eff_status, self.disabled)
            }
        });

        let mut field = text_input(&effective_edit, font)
            .key(self.key.clone())
            .label(if !self.placeholder.is_empty() { self.placeholder.clone() } else { "Text area".into() })
            .return_inserts_newline(true).w_full().color(fg)
            .caret(theme.color_text, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder.clone(), theme.color_text_placeholder)
            .read_only(self.disabled);
        if let Some(max) = self.max_length { field = field.max_len(max); }
        if eff_status == Some(ValidateStatus::Error) { field = field.invalid(true); }

        if has_lens {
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
            }
        } else {
            field = wire_uncontrolled_text_field_with_count(
                field, self.key.clone(), effective_edit.clone(), true, self.max_length,
                self.count_cfg.clone(), self.on_change.clone(), None, None, self.disabled,
            );
        }

        if !self.disabled && (self.on_focus.is_some() || self.on_blur.is_some()) {
            let uf = self.on_focus;
            let ub = self.on_blur;
            field = field.on_focus_change_handler(BoolHandler::from_erased(move |s, foc, tx| {
                if foc {
                    if let Some(h) = &uf { h.call(s, tx); }
                } else if let Some(h) = &ub {
                    h.call(s, tx);
                }
            }));
        }

        let pad_y = if size == ComponentSize::Large { 7.0 } else if size == ComponentSize::Small { 2.0 } else { 4.0 };
        let allow_resize = resolved_styles.resizable.unwrap_or_else(|| {
            self.resizable.unwrap_or(self.fixed_rows.is_some())
        });
        let init_h = self.fixed_height.or_else(|| {
            self.fixed_rows
                .map(|r| (r as f32 * lh + pad_y * 2.0 + 2.0).round())
                .or_else(|| allow_resize.then(|| (self.min_rows as f32 * lh + pad_y * 2.0 + 2.0).round()))
        });
        let eff_fixed = init_h.map(|init| textarea_height_or(&self.key, init));
        let show_clear = self.allow_clear && !self.disabled && !effective_edit.text.is_empty();
        let inner = if eff_fixed.is_some() {
            let mut sbox = col()
                .key(format!("{}/scroll", self.key))
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .clip_x()
                .scroll(ScrollSpec { stick_bottom: false })
                .child(field.w_full());
            if show_clear {
                sbox = sbox.pr(20.0);
            }
            sbox
        } else {
            let mut ag = auto_grow(field, self.min_rows, self.max_rows).grow(1.0).min_w(0.0);
            if show_clear {
                ag = ag.pr(20.0);
            }
            ag
        };

        let mut box_row = row()
            .key(format!("{}/box", self.key)).px(field_pad_x(size)).py(pad_y).gap(theme.padding_xxs)
            .items_start().radius(radius)
            .child(inner);
        box_row = if let Some(w) = self.width { box_row.w(w) } else { box_row.w_full() };
        if let Some(fh) = eff_fixed {
            box_row = box_row.h(fh);
            if allow_resize && !self.disabled {
                box_row = box_row.child(textarea_resize_grip(self.key.clone(), fh, 32.0, theme));
            }
        }
        if show_clear {
            let clear_el = input_clear_button_with_icon(
                format!("{}/clear", self.key), "Clear text area",
                self.clear_icon.unwrap_or(&crate::icons::CLOSE_CIRCLE_FILLED),
                None, self.on_clear, self.edit_lens, self.on_change,
                self.key.clone(), has_lens, theme,
            )
            .pin(None, Some(8.0), Some(11.0), None);
            box_row = box_row.child(clear_el);
        }
        let box_col = apply_focus_field_chrome(
            box_row, self.key, theme, self.variant, eff_status, self.disabled,
            FieldChromeOpts {
                focused,
                border_sides_override: None,
                border_override: resolved_styles.root_border_color,
                bg_override: resolved_styles.root_bg,
                border_width_override: resolved_styles.root_border_width,
            },
        );

        if !self.show_count {
            return box_col;
        }
        let count_c = resolved_styles
            .count_color
            .unwrap_or_else(|| if over_limit { theme.error.base } else { theme.color_text_tertiary });
        let mut outer = col().gap(4.0).child(box_col).child(
            row().w_full().justify_end().child(text(count_str).font(theme.font_sm()).color(count_c)),
        );
        if let Some(w) = self.width { outer = outer.w(w); } else { outer = outer.w_full(); }
        outer
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum EnterButtonMode {
    Default,
    IconPrimary,
    LabelPrimary(String),
}

/// `Input.Search`: text input paired flush with a search button (outlined/filled/icon/label/loading).
pub struct SearchInput<'a> {
    key: String,
    edit: &'a TextEdit,
    placeholder: String,
    enter_mode: EnterButtonMode,
    search_icon: &'static rune::Icon,
    prefix: Option<El>,
    suffix: Option<El>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    allow_clear: bool,
    loading: bool,
    disabled: bool,
    width: Option<f32>,
    corners_override: Option<[f32; 4]>,
    border_sides_override: Option<[f32; 4]>,
    styles: Option<SearchStyles>,
    styles_fn: Option<SearchStylesFn>,
    edit_lens: Option<EditLens>,
    on_change: Option<TxHandler>,
    on_search: Option<TxHandler>,
    on_clear: Option<TxHandler>,
}

impl<'a> SearchInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(), edit, placeholder: "Search...".into(), enter_mode: EnterButtonMode::Default,
            search_icon: &crate::icons::SEARCH, prefix: None, suffix: None,
            size: None, variant: Variant::Outlined, status: None, allow_clear: false,
            loading: false, disabled: false, width: None, corners_override: None,
            border_sides_override: None, styles: None, styles_fn: None, edit_lens: None,
            on_change: None, on_search: None, on_clear: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn enter_button(mut self, label: impl Into<String>) -> Self {
        let lbl = label.into();
        self.enter_mode = if lbl.is_empty() { EnterButtonMode::IconPrimary } else { EnterButtonMode::LabelPrimary(lbl) };
        self
    }
    /// Uses primary solid icon-only search button (`<Input.Search enterButton />`).
    pub fn enter_button_icon(mut self, icon_primary: bool) -> Self {
        self.enter_mode = if icon_primary { EnterButtonMode::IconPrimary } else { EnterButtonMode::Default };
        self
    }
    pub fn search_icon(mut self, icon: &'static rune::Icon) -> Self { self.search_icon = icon; self }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(el); self }
    pub fn suffix(mut self, el: El) -> Self { self.suffix = Some(el); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn corners(mut self, corners: [f32; 4]) -> Self { self.corners_override = Some(corners); self }
    pub fn border_sides(mut self, sides: [f32; 4]) -> Self { self.border_sides_override = Some(sides); self }
    pub fn styles(mut self, styles: SearchStyles) -> Self { self.styles = Some(styles); self }
    pub fn styles_fn(mut self, f: impl Fn(SearchStyleInfo) -> SearchStyles + 'static) -> Self {
        self.styles_fn = Some(Rc::new(f));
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
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(f));
        self
    }
    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_search = Some(TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let r = field_radius(theme, self.variant, size);
        let focused = !self.disabled && is_input_focused(&self.key);
        let resolved_styles = if let Some(f) = &self.styles_fn {
            f(SearchStyleInfo {
                size, variant: self.variant, status: self.status, disabled: self.disabled,
                focused, loading: self.loading,
            })
        } else {
            self.styles.unwrap_or_default()
        };

        let left_tl = self.corners_override.map_or(r, |c| c[0]);
        let left_bl = self.corners_override.map_or(r, |c| c[3]);
        let right_tr = self.corners_override.map_or(r, |c| c[1]);
        let right_br = self.corners_override.map_or(r, |c| c[2]);

        let is_primary = !matches!(self.enter_mode, EnterButtonMode::Default);
        let mut inp = Input::new(self.key.clone(), self.edit)
            .placeholder(self.placeholder)
            .size(size)
            .variant(self.variant)
            .status_opt(self.status)
            .allow_clear(self.allow_clear)
            .disabled(self.disabled)
            .corners([left_tl, 0.0, 0.0, left_bl]);

        if let Some(pre) = self.prefix { inp = inp.prefix(pre); }
        if let Some(suf) = self.suffix { inp = inp.suffix(suf); }
        if is_primary && self.variant == Variant::Outlined {
            let mut sides = self.border_sides_override.unwrap_or([1.0, 1.0, 1.0, 1.0]);
            sides[1] = 0.0;
            inp.border_sides_override = Some(sides);
        } else if let Some(sides) = self.border_sides_override {
            inp.border_sides_override = Some(sides);
        }

        let inp_styles = InputStyles {
            root_border_width: resolved_styles.root_border_width,
            root_border_color: resolved_styles.input_border_color,
            input_color: resolved_styles.input_color.or(resolved_styles.root_color),
            prefix_color: resolved_styles.prefix_color,
            suffix_color: resolved_styles.suffix_color,
            count_color: resolved_styles.count_color,
            ..InputStyles::default()
        };
        inp = inp.styles(inp_styles);

        if let Some(lens) = &self.edit_lens {
            inp.edit_lens = Some(lens.clone());
        }
        if let Some(chg) = &self.on_change {
            inp.on_change = Some(chg.clone());
        }
        if !self.disabled && !self.loading && let Some(sh) = &self.on_search {
            inp.on_submit = Some(sh.clone());
        }
        if !self.disabled && (self.on_clear.is_some() || self.on_search.is_some()) {
            let uc = self.on_clear;
            let sh = self.on_search.clone();
            let lens_c = self.edit_lens.clone();
            let has_lens = lens_c.is_some();
            let k_c = self.key.clone();
            inp.on_clear = Some(TxHandler::from_erased(move |mut s, tx| {
                if !has_lens {
                    INPUT_TEXT.with(|m| { m.borrow_mut().insert(k_c.clone(), TextEdit::default()); });
                }
                if let Some(h) = &uc {
                    h.call(s.reborrow(), tx);
                } else if let Some(lens) = &lens_c
                    && let Some(ed) = lens.try_call(s.reborrow())
                {
                    *ed = TextEdit::default();
                }
                if let Some(search_h) = &sh {
                    search_h.call(s, tx);
                }
            }));
        } else {
            inp.on_clear = self.on_clear;
        }

        let btn_inactive = self.disabled || self.loading;
        let mut btn = row()
            .key(format!("{}/btn", self.key)).role("button").label("Search").h(h).center().gap(6.0)
            .corners([0.0, right_tr, right_br, 0.0])
            .cursor(if self.disabled { Cursor::NotAllowed } else if self.loading { Cursor::Default } else { Cursor::Pointer })
            .focusable(!btn_inactive).preserve_focus_on_press(true).keyboard_focus_only().press_on_return();

        match self.enter_mode {
            EnterButtonMode::LabelPrimary(lbl) => {
                let fill = if self.disabled { theme.color_bg_container_disabled } else if self.loading { theme.primary.base.alpha(0.65) } else { theme.primary.base };
                let fg = if self.disabled { theme.color_text_disabled } else { theme.components.button_primary_color };
                btn = btn.px(if size == ComponentSize::Small { 7.0 } else { 15.0 }).fill(fill);
                if !btn_inactive { btn = btn.hover_fill(theme.primary.hover).press_fill(theme.primary.active); }
                if self.loading {
                    btn = btn.child(AntIcon::new(&crate::icons::LOADING).size(13.0).color(fg).spin(true).build(theme));
                }
                btn = btn.child(text(lbl).font(theme.size_font(size)).color(fg));
            }
            EnterButtonMode::IconPrimary => {
                let fill = if self.disabled { theme.color_bg_container_disabled } else if self.loading { theme.primary.base.alpha(0.65) } else { theme.primary.base };
                let fg = if self.disabled { theme.color_text_disabled } else { theme.components.button_primary_color };
                let glyph = if self.loading { &crate::icons::LOADING } else { self.search_icon };
                let icon_bw = if size == ComponentSize::Small { 32.0 } else if size == ComponentSize::Large { 50.0 } else { 46.0 };
                btn = btn.w(icon_bw).fill(fill);
                if !btn_inactive { btn = btn.hover_fill(theme.primary.hover).press_fill(theme.primary.active); }
                btn = btn.child(AntIcon::new(glyph).size(14.0).color(fg).spin(self.loading).build(theme));
            }
            EnterButtonMode::Default => {
                let icon_c = resolved_styles.button_icon_color.or(resolved_styles.button_color).unwrap_or_else(|| {
                    if self.disabled { theme.color_text_disabled } else { theme.color_text_secondary }
                });
                let glyph = if self.loading { &crate::icons::LOADING } else { self.search_icon };
                match self.variant {
                    Variant::Filled => {
                        let rest = if self.disabled { theme.color_bg_container_disabled } else { theme.color_fill_tertiary };
                        btn = btn.w(h).fill(rest);
                        if !btn_inactive { btn = btn.hover_fill(theme.color_fill_secondary).press_fill(theme.color_fill); }
                    }
                    Variant::Borderless => {
                        btn = btn.w(h).fill(Color::TRANSPARENT);
                        if !btn_inactive { btn = btn.hover_fill(theme.color_fill_tertiary); }
                    }
                    Variant::Underlined => {
                        let b = resolved_styles.button_border_color.unwrap_or(theme.color_border);
                        btn = btn.w(h).fill(theme.components.input_bg).border_sides([0.0, 0.0, 1.0, 0.0], b).border_layout();
                        if !btn_inactive { btn = btn.hover_group_pointer().hover_border(theme.primary.hover); }
                    }
                    Variant::Outlined => {
                        let b = resolved_styles.button_border_color.unwrap_or(theme.color_border);
                        btn = btn
                            .w(h)
                            .fill(if self.disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                            .border_sides([1.0, 1.0, 1.0, 0.0], b)
                            .border_layout();
                        if !btn_inactive {
                            btn = btn.hover_group_pointer().hover_border(theme.primary.hover).press_border(theme.primary.active);
                        }
                    }
                }
                btn = btn.child(
                    AntIcon::new(glyph).size(14.0).color(icon_c).spin(self.loading)
                        .group_color(if btn_inactive || resolved_styles.button_icon_color.is_some() { icon_c } else { theme.primary.hover })
                        .build(theme),
                );
            }
        }
        if !btn_inactive && let Some(h_search) = self.on_search {
            let k_foc = self.key.clone();
            btn = btn.on_press(TxHandler::from_erased(move |s, tx| {
                tx.focus(&k_foc, false);
                h_search.call(s, tx);
            }));
        }
        let mut root = row().center_y().gap(0.0).child(inp.build(theme).grow(1.0).min_w(0.0)).child(btn);
        root = if let Some(w) = self.width { root.w(w) } else { root.w_full() };
        root
    }
}
