//! `Input.OTP`: segmented fixed-length code entry with true per-cell focus, keyboard
//! navigation (`ArrowLeft` / `ArrowRight` / `Backspace`), paste distribution, `formatter`,
//! custom `mask` / `separator` / `separator_fn`, semantic `styles`, and uncontrolled fallback.

use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, EditLens, El, InputPasteHandler, Key, KeyEvent, KeyHandler,
    Shadow, TextEdit, Tx, TxHandler, el, row, text,
};

use super::input_parts::{
    InputTextState, OtpFocusedCellState, field_colors, field_focus_halo, field_hover_border,
    field_radius, field_text_color, resolve_uncontrolled_edit,
};
use super::input_styles::{OtpStyleInfo, OtpStyles};
use crate::context::UiCtx;
use crate::types::{ComponentSize, ValidateStatus, Variant};

type FormatterFn = Rc<dyn Fn(&str) -> String>;
type SeparatorFn = Rc<dyn Fn(usize) -> Option<El>>;
type StylesFn = Rc<dyn Fn(OtpStyleInfo) -> OtpStyles>;
type InputCb = Rc<dyn Fn(rune::StateAccess<'_>, &[String], &mut Tx)>;

fn apply_otp_patch(
    cur_text: &str,
    index: usize,
    inserted: &str,
    clear_cell: bool,
    length: usize,
    uppercase: bool,
    formatter: Option<&FormatterFn>,
) -> (Vec<String>, String, usize, bool, bool) {
    let prev_chars: Vec<char> = cur_text.chars().take(length).collect();
    let mut cells: Vec<Option<char>> = vec![None; prev_chars.len().max(index + 1).min(length)];
    for (i, ch) in prev_chars.iter().enumerate() {
        cells[i] = Some(*ch);
    }

    if clear_cell {
        if index < cells.len() {
            cells[index] = None;
        }
    } else {
        let in_chars: Vec<char> = inserted.chars().collect();
        if in_chars.len() <= 1 {
            if index < length {
                cells[index] = in_chars.first().copied();
            }
        } else {
            let needed = (index + in_chars.len()).min(length);
            if cells.len() < needed {
                cells.resize(needed, None);
            }
            for (offset, ch) in in_chars.into_iter().enumerate() {
                let target = index + offset;
                if target >= length {
                    break;
                }
                cells[target] = Some(ch);
            }
        }
    }

    while matches!(cells.last(), Some(None)) {
        cells.pop();
    }

    let raw_for_fmt: String = cells.iter().map(|c| c.unwrap_or(' ')).collect();
    let mut formatted = match formatter {
        Some(f) => f(&raw_for_fmt),
        None => raw_for_fmt,
    };
    if uppercase {
        formatted = formatted.to_uppercase();
    }
    let fmt_chars: Vec<char> = formatted.chars().collect();
    let final_cells: Vec<String> = (0..cells.len().min(length))
        .map(|i| {
            if cells[i].is_none() && fmt_chars.get(i).copied() == Some(' ') {
                String::new()
            } else {
                fmt_chars.get(i).map(|c| c.to_string()).unwrap_or_default()
            }
        })
        .collect();

    let next_str: String = final_cells.iter().map(|c| if c.is_empty() { "" } else { c.as_str() }).collect();
    let next_idx = if clear_cell {
        index
    } else {
        (index + inserted.chars().count().max(1)).min(length.saturating_sub(1))
    };
    let changed = next_str != cur_text;
    let prev_full = prev_chars.len() == length;
    let all_filled = final_cells.len() == length && final_cells.iter().all(|c| !c.is_empty());
    let should_emit_change = changed && all_filled && (!prev_full || next_str != cur_text);
    (final_cells, next_str, next_idx, changed, should_emit_change)
}

/// `Input.OTP`: segmented fixed-length code entry (`6` cells default) with per-cell focus,
/// keyboard navigation, paste, `formatter`, `mask`, `separator`, and semantic `styles`.
pub struct OtpInput<'a> {
    key: String,
    edit: &'a TextEdit,
    length: usize,
    mask: Option<String>,
    separator: Option<String>,
    separator_fn: Option<SeparatorFn>,
    formatter: Option<FormatterFn>,
    uppercase: bool,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    styles: Option<OtpStyles>,
    styles_fn: Option<StylesFn>,
    edit_lens: Option<EditLens>,
    on_change: Option<TxHandler>,
    on_input: Option<InputCb>,
}

impl<'a> OtpInput<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(),
            edit,
            length: 6,
            mask: None,
            separator: None,
            separator_fn: None,
            formatter: None,
            uppercase: false,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            styles: None,
            styles_fn: None,
            edit_lens: None,
            on_change: None,
            on_input: None,
        }
    }

    pub fn length(mut self, len: usize) -> Self { self.length = len.clamp(2, 10); self }
    pub fn mask(mut self, mask: bool) -> Self { self.mask = mask.then(|| "•".into()); self }
    pub fn mask_char(mut self, ch: impl Into<String>) -> Self { self.mask = Some(ch.into()); self }
    pub fn separator(mut self, sep: impl Into<String>) -> Self { self.separator = Some(sep.into()); self }
    pub fn separator_fn(mut self, f: impl Fn(usize) -> Option<El> + 'static) -> Self {
        self.separator_fn = Some(Rc::new(f));
        self
    }
    pub fn formatter(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }
    pub fn uppercase(mut self, upper: bool) -> Self { self.uppercase = upper; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn styles(mut self, styles: OtpStyles) -> Self { self.styles = Some(styles); self }
    pub fn styles_fn(mut self, f: impl Fn(OtpStyleInfo) -> OtpStyles + 'static) -> Self {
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
    pub fn on_input<S: 'static>(mut self, f: impl Fn(&mut S, &[String], &mut Tx) + 'static) -> Self {
        self.on_input = Some(Rc::new(move |s, cells, tx| f(s.downcast::<S>(), cells, tx)));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.status = self.status.or(cx.field_status());
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let hover_b = field_hover_border(theme, self.status);
        let resolved_styles = if let Some(f) = &self.styles_fn {
            f(OtpStyleInfo { size, variant: self.variant, status: self.status, disabled: self.disabled })
        } else {
            self.styles.unwrap_or_default()
        };
        let w = resolved_styles.input_width.unwrap_or_else(|| (h + 4.0).max(28.0));
        let fg = resolved_styles
            .input_color
            .unwrap_or_else(|| field_text_color(theme, self.variant, self.status, self.disabled));

        let has_lens = self.edit_lens.is_some();
        let effective_edit = resolve_uncontrolled_edit(cx, &self.key, self.edit, has_lens);
        let raw_chars: Vec<char> = if self.uppercase {
            effective_edit.text.to_uppercase().chars().take(self.length).collect()
        } else {
            effective_edit.text.chars().take(self.length).collect()
        };
        let focused_idx = (!self.disabled)
            .then(|| store.get::<OtpFocusedCellState>(scope, &self.key).map(|s| s.0))
            .flatten();
        let first_empty_idx = raw_chars.len().min(self.length.saturating_sub(1));

        let mut cells = row()
            .key(self.key.clone())
            .role("group")
            .label("One-time passcode")
            .gap(theme.padding_xs)
            .center_y();

        for i in 0..self.length {
            let ch = raw_chars.get(i).copied();
            let active = focused_idx == Some(i);
            let display = match ch {
                Some(_) if self.mask.is_some() => self.mask.clone().unwrap_or_default(),
                Some(c) => c.to_string(),
                None => String::new(),
            };
            let cell_bg = if active && self.variant == Variant::Filled {
                theme.color_bg_container
            } else {
                bg
            };
            let cell_key = format!("{}/cell-{i}", self.key);
            let mut cell = el()
                .key(cell_key.clone())
                .role("textbox")
                .label(format!("OTP Character {} of {}", i + 1, self.length))
                .w(w)
                .h(h)
                .center()
                .radius(radius)
                .fill(cell_bg)
                .focusable(!self.disabled)
                .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Text })
                .child(text(display).font(theme.size_font(size)).color(fg));

            let bw = resolved_styles.root_border_width.unwrap_or(1.0);
            let rest_b = resolved_styles
                .input_border_color
                .or(border)
                .unwrap_or(Color::TRANSPARENT);
            if bw > 0.0 || resolved_styles.input_border_color.is_some() {
                let eff_bw = if bw > 0.0 { bw } else { 1.0 };
                match (self.variant, border) {
                    (Variant::Underlined, Some(_)) => {
                        cell = cell
                            .border_sides([0.0, 0.0, eff_bw, 0.0], if active { accent } else { rest_b })
                            .border_layout();
                    }
                    (Variant::Filled, Some(_)) => {
                        let b = if active {
                            accent
                        } else {
                            resolved_styles.input_border_color.unwrap_or(Color::TRANSPARENT)
                        };
                        cell = cell.border(eff_bw, b).border_layout();
                    }
                    (Variant::Outlined, Some(_)) => {
                        cell = cell.border(eff_bw, if active { accent } else { rest_b }).border_layout();
                    }
                    _ => {
                        if let Some(bc) = resolved_styles.input_border_color {
                            cell = cell.border(eff_bw, if active { accent } else { bc }).border_layout();
                        }
                    }
                }
            }

            if !self.disabled {
                let k_foc = self.key.clone();
                let focus_target = format!("{}/cell-{}", self.key, i.min(first_empty_idx));
                let store_f = store.clone();
                let scope_f = scope.to_owned();
                cell = cell
                    .hover_border(if active { accent } else if self.variant == Variant::Filled { Color::TRANSPARENT } else { hover_b })
                    .on_press(TxHandler::from_erased(move |_, tx| {
                        tx.focus(&focus_target, false);
                    }))
                    .on_focus_change_handler(BoolHandler::from_erased(move |_, foc, _| {
                        if foc {
                            store_f.set(&scope_f, &k_foc, OtpFocusedCellState(i));
                        } else if store_f
                            .get::<OtpFocusedCellState>(&scope_f, &k_foc)
                            .map(|s| s.0)
                            == Some(i)
                        {
                            store_f.remove::<OtpFocusedCellState>(&scope_f, &k_foc);
                        }
                    }));
                if self.variant == Variant::Filled {
                    cell = cell.hover_fill(if active { theme.color_bg_container } else { hover_bg });
                }
                if active && self.variant == Variant::Outlined {
                    cell = cell.box_shadow(Shadow {
                        spread: 2.0,
                        color: field_focus_halo(theme, self.status),
                        ..Shadow::default()
                    });
                }

                // Keyboard navigation + typing + Backspace + paste
                let k_op = self.key.clone();
                let lens_op = self.edit_lens.clone();
                let seed_txt = effective_edit.text.clone();
                let fmt_op = self.formatter.clone();
                let upper = self.uppercase;
                let len_max = self.length;
                let chg_h = self.on_change.clone();
                let inp_h = self.on_input.clone();
                let store_op = store.clone();
                let scope_op = scope.to_owned();

                let run_edit = Rc::new(
                    move |mut s: rune::StateAccess<'_>, inserted: &str, clear_cell: bool, move_idx: Option<usize>, tx: &mut Tx| {
                        let cur_txt = if let Some(lens) = &lens_op
                            && let Some(ed) = lens.try_call(s.reborrow())
                        {
                            ed.text.clone()
                        } else {
                            store_op
                                .get::<InputTextState>(&scope_op, &k_op)
                                .map(|e| e.0.text.clone())
                                .unwrap_or_else(|| seed_txt.clone())
                        };
                        if clear_cell && inserted.is_empty() && cur_txt.chars().nth(i).is_none() {
                            if let Some(prev) = i.checked_sub(1) {
                                tx.focus(&format!("{k_op}/cell-{prev}"), false);
                            }
                            return;
                        }
                        let (cells_vec, next_str, next_focus, changed, emit_chg) = apply_otp_patch(
                            &cur_txt,
                            i,
                            inserted,
                            clear_cell,
                            len_max,
                            upper,
                            fmt_op.as_ref(),
                        );
                        if changed {
                            let next_ed = TextEdit::new(next_str);
                            if let Some(lens) = &lens_op
                                && let Some(ed) = lens.try_call(s.reborrow())
                            {
                                *ed = next_ed;
                            } else {
                                store_op.set(&scope_op, &k_op, InputTextState(next_ed));
                            }
                            if let Some(ih) = &inp_h {
                                ih(s.reborrow(), &cells_vec, tx);
                            }
                            if emit_chg && let Some(ch) = &chg_h {
                                ch.call(s.reborrow(), tx);
                            }
                        }
                        let dest = move_idx.unwrap_or(next_focus).min(len_max.saturating_sub(1));
                        tx.focus(&format!("{k_op}/cell-{dest}"), false);
                    },
                );

                let run_key = run_edit.clone();
                let k_nav = self.key.clone();
                cell = cell.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                    match &ev.key {
                        Key::Left => {
                            if i > 0 {
                                tx.focus(&format!("{k_nav}/cell-{}", i - 1), false);
                            }
                            true
                        }
                        Key::Right => {
                            if i + 1 < len_max {
                                tx.focus(&format!("{k_nav}/cell-{}", i + 1), false);
                            }
                            true
                        }
                        Key::Backspace => {
                            run_key(s, "", true, i.checked_sub(1), tx);
                            true
                        }
                        Key::Text(txt)
                            if !ev.mods.ctrl && !ev.mods.cmd && !ev.mods.logo && !txt.chars().all(char::is_control) =>
                        {
                            let cleaned: String = txt.chars().filter(|c| !c.is_control()).collect();
                            if !cleaned.is_empty() {
                                run_key(s, &cleaned, false, None, tx);
                                return true;
                            }
                            false
                        }
                        _ => false,
                    }
                }));

                let run_paste = run_edit;
                cell = cell.on_input_paste_handler(InputPasteHandler::from_erased(
                    move |s, content, tx| {
                        let pasted = content.text();
                        let cleaned: String = pasted.chars().filter(|c| !c.is_control()).collect();
                        if cleaned.is_empty() {
                            return false;
                        }
                        run_paste(s, &cleaned, false, None, tx);
                        true
                    },
                ));
            }
            cells = cells.child(cell);

            if i + 1 < self.length {
                let sep_el = if let Some(f) = &self.separator_fn {
                    f(i)
                } else {
                    self.separator.as_ref().map(|s| {
                        text(s.clone())
                            .font(theme.font_base())
                            .color(resolved_styles.separator_color.unwrap_or(theme.color_text_tertiary))
                    })
                };
                if let Some(sep) = sep_el {
                    cells = cells.child(sep);
                }
            }
        }
        cells.w_fit()
    }
}
