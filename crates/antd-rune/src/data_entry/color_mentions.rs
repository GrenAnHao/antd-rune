//! Ant Design `Mentions` control (`Data Entry`), re-exporting `ColorPicker` for compatibility.

use std::rc::Rc;

use rune::{Align, Cursor, El, ScrollSpec, TextEdit, Transition, Tx, col, row, text};
use rune_headless::EditActs;

pub use super::color_picker::{ColorFormat, ColorPicker};
use crate::data_entry::input::{
    apply_field_chrome, field_colors, field_pad_x, field_radius, field_text_color,
};
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

// ─────────────────────────────────────────────────────────────────────────────
// Mentions
// ─────────────────────────────────────────────────────────────────────────────

/// `Mentions` input box that shows `@` suggestion options when active.
pub struct Mentions<'a> {
    key: String,
    edit: &'a TextEdit,
    suggestions: Vec<String>,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    acts: EditActs,
    on_pick: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_close: Option<rune::TxHandler>,
}

impl<'a> Mentions<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, suggestions: Vec<String>) -> Self {
        Self {
            key: key.into(),
            edit,
            suggestions,
            placeholder: "Type @ to mention someone".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            acts: EditActs::new(),
            on_pick: None,
            on_close: None,
        }
    }

    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.acts.edit(f);
        self
    }

    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_pick = Some(Rc::new(move |s: rune::StateAccess<'_>, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);

        let mut field = rune::text_input(self.edit, font)
            .key(self.key.clone())
            .label("Mentions")
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .align_y(Align::Center)
            .color(fg)
            .caret(accent, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder, theme.color_text_placeholder)
            .read_only(self.disabled);
        if self.status == Some(ValidateStatus::Error) {
            field = field.invalid(true);
        }
        field = self.acts.apply(field, self.disabled);

        let box_key = format!("{}/box", self.key);
        let box_row = row()
            .key(box_key.clone())
            .w_full()
            .h(h)
            .px(field_pad_x(size))
            .center_y()
            .fill(bg)
            .radius(radius)
            .child(field);
        let box_row = apply_field_chrome(
            box_row, theme, self.variant, self.status, self.disabled, border, accent, hover_bg, None,
        );

        if !self.disabled {
            if let Some(idx) = self.edit.text.rfind('@') {
                let raw_after = &self.edit.text[idx + 1..];
                let query = raw_after.to_ascii_lowercase();
                let matches: Vec<String> = if raw_after.chars().any(char::is_whitespace) {
                    Vec::new()
                } else {
                    self.suggestions
                        .into_iter()
                        .filter(|u| query.is_empty() || u.to_ascii_lowercase().contains(&query))
                        .collect()
                };
                if !matches.is_empty() {
                    let mut list = col()
                        .w_full()
                        .max_h(250.0)
                        .gap(2.0)
                        .scroll(ScrollSpec { stick_bottom: false });
                    for (i, user) in matches.into_iter().enumerate() {
                        let u = user.clone();
                        let ph = self.on_pick.clone();
                        list = list.child(
                            row()
                                .key(format!("{}/m-{i}", self.key))
                                .role("option")
                                .label(format!("@{user}"))
                                .w_full()
                                .h(32.0)
                                .px(12.0)
                                .center_y()
                                .radius(theme.border_radius_sm)
                                .hover_fill(theme.color_fill_tertiary)
                                .cursor(Cursor::Pointer)
                                .keyboard_focus_only()
                                .on_press(rune::TxHandler::from_erased(move |s, tx| {
                                    if let Some(h) = &ph {
                                        h(s, &u, tx);
                                    }
                                }))
                                .child(text(format!("@{user}")).font(theme.font_base()).color(theme.color_text)),
                        );
                    }
                    let mut popup = col()
                        .key(format!("{}/popup", self.key))
                        .role("listbox")
                        .min_w(180.0)
                        .padding(theme.padding_xxs)
                        .radius(theme.border_radius_lg)
                        .fill(theme.color_bg_elevated)
                        .transition(Transition::scale(0.96).combined(Transition::opacity()))
                        .anchored_fit(box_key, rune::Side::Bottom, rune::Align::Start, 4.0)
                        .child(list);
                    if theme.dark {
                        popup = popup.border(1.0, theme.color_border_secondary);
                    }
                    if let Some(close_h) = self.on_close {
                        popup = popup.on_escape_handler(close_h);
                    }
                    popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);
                    layer.push_popup(popup);
                }
            }
        }
        box_row
    }
}
