//! Ant Design `SearchInput` (`Input.Search`): text input paired flush with a search button.

use std::rc::Rc;

use rune::{Color, Cursor, EditLens, El, TextEdit, Tx, TxHandler, row, text};

use super::Input;
use super::input_parts::{AffixContent, InputTextState, field_radius};
use super::input_styles::{InputStyles, SearchStyleInfo, SearchStyles};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{FieldChrome, IconSource};
use crate::types::{ComponentSize, ValidateStatus, Variant};

type SearchStylesFn = Rc<dyn Fn(SearchStyleInfo) -> SearchStyles>;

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
    placeholder: Option<String>,
    enter_mode: EnterButtonMode,
    search_icon: IconSource,
    prefix: Option<AffixContent>,
    suffix: Option<AffixContent>,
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
            key: key.into(), edit, placeholder: None, enter_mode: EnterButtonMode::Default,
            search_icon: IconSource::from(&crate::icons::SEARCH), prefix: None, suffix: None,
            size: None, variant: Variant::Outlined, status: None, allow_clear: false,
            loading: false, disabled: false, width: None, corners_override: None,
            border_sides_override: None, styles: None, styles_fn: None, edit_lens: None,
            on_change: None, on_search: None, on_clear: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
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
    pub fn search_icon(mut self, icon: impl Into<IconSource>) -> Self { self.search_icon = icon.into(); self }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(AffixContent::El(el)); self }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.prefix = Some(AffixContent::Icon(icon.into())); self }
    pub fn suffix(mut self, el: El) -> Self { self.suffix = Some(AffixContent::El(el)); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix = Some(AffixContent::Icon(icon.into())); self }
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

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.status = self.status.or(cx.field_status());
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let locale = cx.locale();
        let placeholder = self
            .placeholder
            .unwrap_or_else(|| locale.select.search_placeholder.clone());
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let r = field_radius(theme, self.variant, size);
        let focused = !self.disabled && FieldChrome::is_focused(cx, &self.key);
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
            .placeholder(placeholder)
            .size(size)
            .variant(self.variant)
            .status_opt(self.status)
            .allow_clear(self.allow_clear)
            .disabled(self.disabled)
            .corners([left_tl, 0.0, 0.0, left_bl]);

        if let Some(pre) = self.prefix {
            inp = match pre {
                AffixContent::El(el) => inp.prefix(el),
                AffixContent::Icon(src) => inp.prefix_icon(src),
            };
        }
        if let Some(suf) = self.suffix {
            inp = match suf {
                AffixContent::El(el) => inp.suffix(el),
                AffixContent::Icon(src) => inp.suffix_icon(src),
            };
        }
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
            let store_c = cx.store().clone();
            let scope_c = cx.scope().to_owned();
            inp.on_clear = Some(TxHandler::from_erased(move |mut s, tx| {
                if !has_lens {
                    store_c.set(&scope_c, &k_c, InputTextState(TextEdit::default()));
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
            .key(format!("{}/btn", self.key)).role("button").label(locale.common.search.clone()).h(h).center().gap(6.0)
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
                    btn = btn.child(AntIcon::new(&crate::icons::LOADING).size(13.0).color(fg).spin(true).build(cx));
                }
                btn = btn.child(text(lbl).font(theme.size_font(size)).color(fg));
            }
            EnterButtonMode::IconPrimary => {
                let fill = if self.disabled { theme.color_bg_container_disabled } else if self.loading { theme.primary.base.alpha(0.65) } else { theme.primary.base };
                let fg = if self.disabled { theme.color_text_disabled } else { theme.components.button_primary_color };
                let glyph = if self.loading { IconSource::from(&crate::icons::LOADING) } else { self.search_icon };
                let icon_bw = if size == ComponentSize::Small { 32.0 } else if size == ComponentSize::Large { 50.0 } else { 46.0 };
                btn = btn.w(icon_bw).fill(fill);
                if !btn_inactive { btn = btn.hover_fill(theme.primary.hover).press_fill(theme.primary.active); }
                btn = btn.child(AntIcon::new(glyph).size(14.0).color(fg).spin(self.loading).build(cx));
            }
            EnterButtonMode::Default => {
                let icon_c = resolved_styles.button_icon_color.or(resolved_styles.button_color).unwrap_or_else(|| {
                    if self.disabled { theme.color_text_disabled } else { theme.color_text_secondary }
                });
                let glyph = if self.loading { IconSource::from(&crate::icons::LOADING) } else { self.search_icon };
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
                        .build(cx),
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
        let mut root = row().center_y().gap(0.0).child(inp.build(cx).grow(1.0).min_w(0.0)).child(btn);
        root = if let Some(w) = self.width { root.w(w) } else { root.w_full() };
        root
    }
}
