//! Ant Design `AutoComplete` (`Data Entry`): input field with dynamic filtered suggestion dropdown,
//! uncontrolled open fallback, keyboard Escape dismiss, and focus return.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, TextEdit, Tx, col, row, text};
use rune_headless::{EditActs, StrHandler};

use crate::data_entry::select::{
    apply_field_frame, clear_button, popup_frame, record_trigger_width, select_palette, size_radius,
};
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

thread_local! {
    static AUTO_OPEN: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `AutoComplete` open-state caches (useful for isolated tests).
pub fn clear_autocomplete_cache() {
    AUTO_OPEN.with(|m| m.borrow_mut().clear());
}

/// `AutoComplete`: input field with dynamic filtered suggestion dropdown.
pub struct AutoComplete<'a> {
    key: String,
    edit: &'a TextEdit,
    options: Vec<String>,
    open: Option<bool>,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    acts: EditActs,
    on_select: Option<StrHandler>,
    on_close: Option<rune::TxHandler>,
    on_clear: Option<rune::TxHandler>,
}

impl<'a> AutoComplete<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, options: Vec<String>) -> Self {
        Self {
            key: key.into(),
            edit,
            options,
            open: None,
            placeholder: "Type to search...".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
            acts: EditActs::new(),
            on_select: None,
            on_close: None,
            on_clear: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.acts.edit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.change(f);
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let needle = self.edit.text.trim().to_ascii_lowercase();
        let matches: Vec<String> = self
            .options
            .into_iter()
            .filter(|o| needle.is_empty() || o.to_ascii_lowercase().contains(&needle))
            .collect();

        let controlled_open = self.open.is_some();
        let cached_open = AUTO_OPEN.with(|m| m.borrow().get(&self.key).copied().unwrap_or(false));
        let is_open = self.open.unwrap_or(cached_open) && !self.disabled;

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            AUTO_OPEN.with(|m| { m.borrow_mut().insert(k_cl.clone(), false); });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = size_radius(theme, size, self.variant);
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };
        let pal = select_palette(theme, self.variant, self.status, self.disabled, is_open);
        let box_key = format!("{}/box", self.key);

        if !controlled_open && !self.disabled {
            let k_chg = self.key.clone();
            self.acts.change_handler(rune::TxHandler::from_erased(move |_, _| {
                AUTO_OPEN.with(|m| { m.borrow_mut().insert(k_chg.clone(), true); });
            }));
        }

        let a11y_lbl = if !self.placeholder.is_empty() { self.placeholder.clone() } else { "Auto complete".into() };
        let mut field = rune::text_input(self.edit, font)
            .key(self.key.clone())
            .label(a11y_lbl)
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .align_y(rune::Align::Center)
            .color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
            .caret(pal.active_border, theme.primary.base.alpha(0.22))
            .placeholder(self.placeholder, theme.color_text_placeholder)
            .read_only(self.disabled);
        field = self.acts.apply(field, self.disabled);
        if is_open {
            field = field.on_escape_handler(close_handler.clone());
        }

        let key_for_layout = box_key.clone();
        let mut box_row = row()
            .key(box_key.clone())
            .w_full()
            .h(h)
            .px(pad_x)
            .gap(6.0)
            .center_y()
            .radius(radius)
            .on_layout_any(move |rect, tx| {
                let changed = record_trigger_width(key_for_layout.clone(), rect[2]);
                if !(is_open && changed) {
                    tx.live_only();
                }
            })
            .child(field);

        if self.allow_clear && !self.disabled && !self.edit.text.is_empty() {
            box_row = box_row.child(clear_button(format!("{}/clear", self.key), "Clear input", self.on_clear, theme));
        }

        box_row = apply_field_frame(box_row, theme, self.variant, &pal, self.disabled, is_open);
        if !self.disabled && self.variant == Variant::Outlined {
            box_row = box_row.focus_within_ring(2.0, 0.0, pal.active_border.alpha(0.22));
        } else if self.disabled {
            box_row = box_row.cursor(Cursor::NotAllowed);
        }

        if is_open && !matches.is_empty() {
            layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let popup = popup_frame(format!("{}/popup", self.key), box_key, Some(close_handler.clone()), theme);
            let mut list = col().w_full().max_h(256.0).scroll(ScrollSpec { stick_bottom: false }).gap(2.0);
            let opt_h = theme.control_height;
            for (i, item) in matches.into_iter().enumerate() {
                let exact = !needle.is_empty() && item.to_ascii_lowercase() == needle;
                let v = item.clone();
                let sel_h = self.on_select.clone();
                let cl_h = close_handler.clone();
                list = list.child(
                    row()
                        .key(format!("{}/opt-{i}", self.key))
                        .role("option")
                        .label(item.clone())
                        .a11y_selected(exact)
                        .w_full()
                        .h(opt_h)
                        .px(12.0)
                        .center_y()
                        .radius(theme.border_radius_sm)
                        .fill(if exact { theme.primary.bg } else { Color::TRANSPARENT })
                        .hover_fill(if exact { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                            if let Some(h) = &sel_h { h(s.reborrow(), &v, tx); }
                            cl_h.call(s, tx);
                        }))
                        .child(
                            text(item)
                                .grow(1.0)
                                .truncate()
                                .font(if exact { theme.font_strong() } else { theme.font_base() })
                                .color(if exact { theme.primary.base } else { theme.color_text }),
                        ),
                );
            }
            layer.push_popup(popup.child(list));
        }

        box_row
    }
}
