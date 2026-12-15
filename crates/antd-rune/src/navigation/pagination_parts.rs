//! Modular sub-builders (`size_changer` Select dropdown, `show_quick_jumper` input,
//! `simple` mode input/readonly pager, and UI state store) for `Pagination`.

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{
    Align, BoolHandler, Color, Cursor, El, InputPressHandler, Key, KeyEvent, KeyHandler, Side,
    TextEdit, Transition, Tx, col, row, text, text_input,
};

use super::{PageChangeHandler, PageSizeChangeHandler};
use crate::data_entry::select::{apply_field_frame, select_palette, size_radius};
use crate::general::Button;
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Variant};

#[derive(Clone, Debug, Default)]
pub(crate) struct PaginationUiState {
    pub(crate) page: usize,
    pub(crate) page_size: usize,
    pub(crate) size_open: bool,
    pub(crate) size_active_idx: Option<usize>,
    pub(crate) jumper_edit: TextEdit,
    pub(crate) jumper_focused: bool,
    pub(crate) simple_edit: TextEdit,
    pub(crate) simple_editing: bool,
    pub(crate) simple_focused: bool,
    pub(crate) simple_synced_page: usize,
}

thread_local! {
    /// Uncontrolled page, pageSize, dropdown open state, and inline editor buffers per `Pagination` key.
    pub(crate) static PAGINATION_UI: RefCell<HashMap<String, PaginationUiState>> =
        RefCell::new(HashMap::new());
}

/// Clears internal `Pagination` UI state caches (useful for isolated tests).
pub fn clear_pagination_cache() {
    PAGINATION_UI.with(|m| m.borrow_mut().clear());
}

pub(crate) fn ensure_ui_state<'a>(
    map: &'a mut HashMap<String, PaginationUiState>,
    key: &str,
    page: usize,
    page_size: usize,
) -> &'a mut PaginationUiState {
    map.entry(key.to_owned()).or_insert_with(|| PaginationUiState {
        page,
        page_size,
        simple_synced_page: page,
        ..PaginationUiState::default()
    })
}

/// Computes Ant Design's `@rc-component/pagination` page number after changing `pageSize`:
/// keeps `current` unless `current > new_total_pages`, clamping to `new_total_pages.max(1)`.
pub(crate) fn compute_next_page_for_size(current: usize, total: usize, next_size: usize) -> usize {
    let total_pages = if total == 0 { 0 } else { total.div_ceil(next_size.max(1)) };
    if total_pages == 0 {
        1
    } else if current > total_pages {
        total_pages
    } else {
        current.max(1)
    }
}

/// Applies digit-only keyboard edits (digits `'0'..='9'`, `Backspace`, `Delete`) onto a `TextEdit`.
fn apply_digits_only_key(edit: &mut TextEdit, ev: &KeyEvent, max_len: usize) -> bool {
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
        Key::Delete => {
            if edit.text.is_empty() {
                return false;
            }
            *edit = TextEdit::default();
            true
        }
        Key::Text(txt) => {
            let mut next = edit.text.clone();
            let mut cur_chars = next.chars().count();
            let mut changed = false;
            for ch in txt.chars() {
                if ch.is_ascii_digit() && cur_chars < max_len {
                    next.push(ch);
                    cur_chars += 1;
                    changed = true;
                }
            }
            if changed {
                *edit = TextEdit::new(next);
            }
            changed
        }
        _ => false,
    }
}

fn parse_jumper_page(raw: &str, total: usize, total_pages: usize) -> Option<usize> {
    if total == 0 {
        return None;
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed
        .parse::<usize>()
        .ok()
        .map(|p| p.clamp(1, total_pages.max(1)))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_quick_jumper(
    pg_key: &str,
    ui_snap: &PaginationUiState,
    current: usize,
    page_size: usize,
    total: usize,
    total_pages: usize,
    size: ComponentSize,
    item_sz: f32,
    item_gap: f32,
    prefix: String,
    suffix: String,
    go_button: Option<String>,
    disabled: bool,
    emit_page: PageChangeHandler,
    theme: &AntTheme,
) -> El {
    let jumper_w = if size == ComponentSize::Small { 44.0 } else { 50.0 };
    let font = theme.font_base();
    let input_font = theme.size_font(size);
    let txt_c = if disabled { theme.color_text_disabled } else { theme.color_text };
    let radius = size_radius(theme, size, Variant::Outlined);
    let input_key = format!("{pg_key}/jumper-input");

    let mut field = text_input(&ui_snap.jumper_edit, input_font)
        .key(input_key.clone())
        .label("页")
        .single_line()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .align(Align::Start)
        .align_y(Align::Center)
        .color(txt_c)
        .caret(theme.primary.base, theme.primary.base.alpha(0.22))
        .read_only(disabled);

    if !disabled {
        let k_press = input_key.clone();
        let k_key = pg_key.to_owned();
        let k_sub = pg_key.to_owned();
        let k_blur = pg_key.to_owned();
        let h_key = emit_page.clone();
        let h_sub = emit_page.clone();
        let h_blur = emit_page.clone();
        let has_go_btn = go_button.is_some();

        field = field
            .focusable(true)
            .on_input_press_handler(InputPressHandler::any(move |_, tx| {
                tx.focus(&k_press, false);
                true
            }))
            .on_input_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match &ev.key {
                Key::Escape => {
                    PAGINATION_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = ensure_ui_state(&mut map, &k_key, current, page_size);
                        st.jumper_edit = TextEdit::default();
                        st.jumper_focused = false;
                    });
                    tx.blur();
                    true
                }
                Key::Enter => {
                    let parsed = PAGINATION_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = ensure_ui_state(&mut map, &k_key, current, page_size);
                        let raw = std::mem::take(&mut st.jumper_edit.text);
                        st.jumper_edit = TextEdit::default();
                        parse_jumper_page(&raw, total, total_pages)
                    });
                    if let Some(target) = parsed && target != current {
                        h_key(s, target, tx);
                    }
                    true
                }
                _ => PAGINATION_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = ensure_ui_state(&mut map, &k_key, current, page_size);
                    apply_digits_only_key(&mut st.jumper_edit, ev, 6)
                }),
            }))
            .on_submit_handler(rune::TxHandler::from_erased(move |s, tx| {
                let parsed = PAGINATION_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = ensure_ui_state(&mut map, &k_sub, current, page_size);
                    let raw = std::mem::take(&mut st.jumper_edit.text);
                    st.jumper_edit = TextEdit::default();
                    parse_jumper_page(&raw, total, total_pages)
                });
                if let Some(target) = parsed && target != current {
                    h_sub(s, target, tx);
                }
            }))
            .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, tx| {
                let parsed = PAGINATION_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = ensure_ui_state(&mut map, &k_blur, current, page_size);
                    st.jumper_focused = focused;
                    if !focused && !has_go_btn {
                        let raw = std::mem::take(&mut st.jumper_edit.text);
                        st.jumper_edit = TextEdit::default();
                        return parse_jumper_page(&raw, total, total_pages);
                    }
                    None
                });
                if let Some(target) = parsed && target != current {
                    h_blur(s, target, tx);
                }
            }));
    } else {
        field = field.disabled(true).cursor(Cursor::NotAllowed);
    }

    let box_bg = if disabled { theme.color_bg_container_disabled } else { theme.color_bg_container };
    let box_bd = if disabled {
        theme.color_border
    } else if ui_snap.jumper_focused {
        theme.primary.base
    } else {
        theme.color_border
    };
    let mut input_box = row()
        .key(format!("{pg_key}/jumper-box"))
        .w(jumper_w)
        .h(item_sz)
        .px(8.0)
        .center_y()
        .radius(radius)
        .fill(box_bg)
        .border(1.0, box_bd)
        .border_layout()
        .child(field);
    if !disabled {
        input_box = input_box
            .cursor(Cursor::Text)
            .hover_border(if ui_snap.jumper_focused { theme.primary.base } else { theme.primary.hover })
            .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.20));
    } else {
        input_box = input_box.cursor(Cursor::NotAllowed);
    }

    let mut jumper = row()
        .gap(item_gap)
        .center_y()
        .child(text(prefix).font(font).color(txt_c).selectable(true))
        .child(input_box);
    if !suffix.is_empty() {
        jumper = jumper.child(text(suffix).font(font).color(txt_c).selectable(true));
    }
    if let Some(lbl) = go_button {
        let k_btn = pg_key.to_owned();
        let h_btn = emit_page;
        jumper = jumper.child(
            Button::new(lbl)
                .key(format!("{pg_key}/jumper-go"))
                .size(size)
                .disabled(disabled)
                .on_press_handler(rune::TxHandler::from_erased(move |s, tx| {
                    let parsed = PAGINATION_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = ensure_ui_state(&mut map, &k_btn, current, page_size);
                        let raw = std::mem::take(&mut st.jumper_edit.text);
                        st.jumper_edit = TextEdit::default();
                        parse_jumper_page(&raw, total, total_pages)
                    });
                    if let Some(target) = parsed && target != current {
                        h_btn(s, target, tx);
                    }
                }))
                .build(theme),
        );
    }
    jumper
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_simple_pager(
    pg_key: &str,
    ui_snap: &PaginationUiState,
    current: usize,
    page_size: usize,
    total: usize,
    total_pages: usize,
    size: ComponentSize,
    item_sz: f32,
    read_only: bool,
    disabled: bool,
    emit_page: PageChangeHandler,
    theme: &AntTheme,
) -> El {
    let font = theme.font_base();
    let input_font = theme.size_font(size);
    let txt_c = if disabled { theme.color_text_disabled } else { theme.color_text };
    let slash = text("/").font(font).color(txt_c).ml(theme.margin_sm).mr(theme.margin_sm);
    let total_lbl = text(format!("{total_pages}")).font(font).color(txt_c);

    if read_only {
        return row()
            .center_y()
            .child(text(format!("{current}")).font(font).color(txt_c))
            .child(slash)
            .child(total_lbl);
    }

    let box_w = if size == ComponentSize::Small { 44.0 } else { 50.0 };
    let input_key = format!("{pg_key}/simple-input");
    let display_edit = if !disabled && ui_snap.simple_editing && ui_snap.simple_synced_page == current {
        ui_snap.simple_edit.clone()
    } else {
        TextEdit::new(current.to_string())
    };

    let mut field = text_input(&display_edit, input_font)
        .key(input_key.clone())
        .label("跳至")
        .single_line()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .align(Align::Center)
        .align_y(Align::Center)
        .color(txt_c)
        .caret(theme.primary.base, theme.primary.base.alpha(0.22))
        .read_only(disabled);

    if !disabled {
        let k_press = input_key.clone();
        let k_key = pg_key.to_owned();
        let k_sub = pg_key.to_owned();
        let k_blur = pg_key.to_owned();
        let h_key = emit_page.clone();
        let h_sub = emit_page.clone();
        let h_blur = emit_page;

        field = field
            .focusable(true)
            .on_input_press_handler(InputPressHandler::any(move |_, tx| {
                tx.focus(&k_press, false);
                true
            }))
            .on_input_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match &ev.key {
                Key::Up => {
                    let target = current.saturating_sub(1).max(1);
                    PAGINATION_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = ensure_ui_state(&mut map, &k_key, current, page_size);
                        st.simple_editing = false;
                        st.simple_synced_page = target;
                        st.simple_edit = TextEdit::new(target.to_string());
                    });
                    if total > 0 && target != current {
                        h_key(s, target, tx);
                    }
                    true
                }
                Key::Down => {
                    let target = (current + 1).min(total_pages.max(1));
                    PAGINATION_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = ensure_ui_state(&mut map, &k_key, current, page_size);
                        st.simple_editing = false;
                        st.simple_synced_page = target;
                        st.simple_edit = TextEdit::new(target.to_string());
                    });
                    if total > 0 && target != current {
                        h_key(s, target, tx);
                    }
                    true
                }
                Key::Escape => {
                    PAGINATION_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = ensure_ui_state(&mut map, &k_key, current, page_size);
                        st.simple_editing = false;
                        st.simple_focused = false;
                        st.simple_synced_page = current;
                        st.simple_edit = TextEdit::new(current.to_string());
                    });
                    tx.blur();
                    true
                }
                Key::Enter => {
                    let parsed = PAGINATION_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = ensure_ui_state(&mut map, &k_key, current, page_size);
                        let raw = st.simple_edit.text.clone();
                        st.simple_editing = false;
                        let target = parse_jumper_page(&raw, total, total_pages);
                        let synced = target.unwrap_or(current);
                        st.simple_synced_page = synced;
                        st.simple_edit = TextEdit::new(synced.to_string());
                        target
                    });
                    if let Some(target) = parsed && target != current {
                        h_key(s, target, tx);
                    }
                    true
                }
                _ => PAGINATION_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = ensure_ui_state(&mut map, &k_key, current, page_size);
                    if !st.simple_editing || st.simple_synced_page != current {
                        st.simple_edit = TextEdit::new(current.to_string());
                        st.simple_synced_page = current;
                        st.simple_editing = true;
                    }
                    apply_digits_only_key(&mut st.simple_edit, ev, 6)
                }),
            }))
            .on_submit_handler(rune::TxHandler::from_erased(move |s, tx| {
                let parsed = PAGINATION_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = ensure_ui_state(&mut map, &k_sub, current, page_size);
                    if !st.simple_editing {
                        return None;
                    }
                    let raw = st.simple_edit.text.clone();
                    st.simple_editing = false;
                    let target = parse_jumper_page(&raw, total, total_pages);
                    let synced = target.unwrap_or(current);
                    st.simple_synced_page = synced;
                    st.simple_edit = TextEdit::new(synced.to_string());
                    target
                });
                if let Some(target) = parsed && target != current {
                    h_sub(s, target, tx);
                }
            }))
            .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, tx| {
                let parsed = PAGINATION_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = ensure_ui_state(&mut map, &k_blur, current, page_size);
                    st.simple_focused = focused;
                    if focused {
                        if !st.simple_editing || st.simple_synced_page != current {
                            st.simple_edit = TextEdit::new(current.to_string());
                            st.simple_synced_page = current;
                            st.simple_editing = true;
                        }
                        None
                    } else {
                        let was_editing = st.simple_editing;
                        let raw = st.simple_edit.text.clone();
                        st.simple_editing = false;
                        if !was_editing {
                            return None;
                        }
                        let target = parse_jumper_page(&raw, total, total_pages);
                        let synced = target.unwrap_or(current);
                        st.simple_synced_page = synced;
                        st.simple_edit = TextEdit::new(synced.to_string());
                        target
                    }
                });
                if let Some(target) = parsed && target != current {
                    h_blur(s, target, tx);
                }
            }));
    } else {
        field = field.disabled(true).cursor(Cursor::NotAllowed);
    }

    let box_bg = if disabled { theme.color_bg_container_disabled } else { theme.color_bg_container };
    let box_bd = if disabled {
        theme.color_border
    } else if ui_snap.simple_focused {
        theme.primary.base
    } else {
        theme.color_border
    };
    let mut input_box = row()
        .key(format!("{pg_key}/simple-box"))
        .w(box_w)
        .h(item_sz)
        .px(6.0)
        .center_y()
        .radius(theme.border_radius)
        .fill(box_bg)
        .border(1.0, box_bd)
        .border_layout()
        .child(field);
    if !disabled {
        input_box = input_box
            .cursor(Cursor::Text)
            .hover_border(theme.primary.base)
            .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.20));
    } else {
        input_box = input_box.cursor(Cursor::NotAllowed);
    }

    row()
        .center_y()
        .child(input_box)
        .child(slash)
        .child(total_lbl)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_size_changer(
    pg_key: &str,
    ui_snap: &PaginationUiState,
    current: usize,
    page_size: usize,
    total: usize,
    raw_options: &[usize],
    size: ComponentSize,
    item_sz: f32,
    disabled: bool,
    size_controlled: bool,
    page_controlled: bool,
    on_page_size_change: Option<PageSizeChangeHandler>,
    on_change: Option<PageChangeHandler>,
    theme: &AntTheme,
    mut layer: Option<&mut OverlayLayer>,
) -> El {
    let mut options: Vec<usize> = raw_options.iter().copied().map(|n| n.max(1)).collect();
    if !options.contains(&page_size) {
        options.push(page_size);
    }
    options.sort_unstable();
    options.dedup();
    if options.is_empty() {
        options.push(page_size);
    }

    let trigger_key = format!("{pg_key}/size-changer");
    let has_layer = layer.is_some();
    let is_open = has_layer && !disabled && ui_snap.size_open;
    let font = theme.size_font(size);
    let radius = size_radius(theme, size, Variant::Outlined);
    let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };
    let pal = select_palette(theme, Variant::Outlined, None, disabled, is_open);

    let mut trig = row()
        .key(trigger_key.clone())
        .role("combobox")
        .label("页码")
        .expanded(is_open)
        .w_fit()
        .h(item_sz)
        .px(pad_x)
        .gap(6.0)
        .center_y()
        .radius(radius)
        .focusable(!disabled)
        .keyboard_focus_only()
        .child(
            text(format!("{page_size} 条/页"))
                .font(font)
                .color(if disabled { theme.color_text_disabled } else { theme.color_text }),
        )
        .child(
            AntIcon::new(if is_open { &crate::icons::UP } else { &crate::icons::DOWN })
                .size(12.0)
                .color(if disabled { theme.color_text_disabled } else { theme.color_text_quaternary })
                .build(theme),
        );
    trig = apply_field_frame(trig, theme, Variant::Outlined, &pal, disabled, is_open);

    if disabled {
        return trig.disabled(true).cursor(Cursor::NotAllowed);
    }

    let k_apply = pg_key.to_owned();
    let emit_size = std::rc::Rc::new(move |mut s: rune::StateAccess<'_>, next_sz: usize, tx: &mut Tx| {
        let next_cur = compute_next_page_for_size(current, total, next_sz);
        PAGINATION_UI.with(|m| {
            let mut map = m.borrow_mut();
            let st = ensure_ui_state(&mut map, &k_apply, current, page_size);
            st.size_open = false;
            st.size_active_idx = None;
            if !size_controlled {
                st.page_size = next_sz;
            }
            if !page_controlled {
                st.page = next_cur;
            }
        });
        if let Some(h) = &on_page_size_change {
            h(s.reborrow(), next_cur, next_sz, tx);
        }
        if let Some(h) = &on_change {
            h(s, next_cur, tx);
        }
    });

    if let Some(ov_layer) = layer.as_deref_mut() {
        let k_tog = pg_key.to_owned();
        let cur_idx_in_opts = options.iter().position(|&v| v == page_size);
        let toggle_h = rune::TxHandler::from_erased(move |_, tx| {
            PAGINATION_UI.with(|m| {
                let mut map = m.borrow_mut();
                let st = ensure_ui_state(&mut map, &k_tog, current, page_size);
                st.size_open = !st.size_open;
                st.size_active_idx = if st.size_open { cur_idx_in_opts } else { None };
            });
            tx.instant();
        });

        let k_close = pg_key.to_owned();
        let ret_key = trigger_key.clone();
        let close_h = rune::TxHandler::from_erased(move |_, tx| {
            PAGINATION_UI.with(|m| {
                let mut map = m.borrow_mut();
                let st = ensure_ui_state(&mut map, &k_close, current, page_size);
                st.size_open = false;
                st.size_active_idx = None;
            });
            tx.focus(&ret_key, false);
        });

        let opt_count = options.len();
        let make_kb = |open_now: bool| {
            let (k_kb, opts_kb, em_kb, cl_kb, tog_kb) = (
                pg_key.to_owned(),
                options.clone(),
                emit_size.clone(),
                close_h.clone(),
                toggle_h.clone(),
            );
            KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match &ev.key {
                Key::Down | Key::Up => {
                    if !open_now {
                        tog_kb.call(s, tx);
                        return true;
                    }
                    let delta: isize = if ev.key == Key::Down { 1 } else { -1 };
                    PAGINATION_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = ensure_ui_state(&mut map, &k_kb, current, page_size);
                        let next_i = match st.size_active_idx {
                            Some(i) => (i as isize + delta).rem_euclid(opt_count as isize) as usize,
                            None if delta >= 0 => 0,
                            None => opt_count.saturating_sub(1),
                        };
                        st.size_active_idx = Some(next_i);
                    });
                    true
                }
                Key::Enter => {
                    if !open_now {
                        tog_kb.call(s, tx);
                        return true;
                    }
                    let pick_i = PAGINATION_UI
                        .with(|m| m.borrow().get(&k_kb).and_then(|st| st.size_active_idx))
                        .filter(|&i| i < opts_kb.len())
                        .or(cur_idx_in_opts)
                        .unwrap_or(0);
                    if let Some(&opt_sz) = opts_kb.get(pick_i) {
                        em_kb(s, opt_sz, tx);
                    }
                    true
                }
                Key::Escape if open_now => {
                    cl_kb.call(s, tx);
                    true
                }
                _ => false,
            })
        };

        trig = trig
            .cursor(Cursor::Pointer)
            .on_press(toggle_h.clone())
            .on_key_handler(make_kb(is_open));
        if is_open {
            trig = trig.on_escape_handler(close_h.clone());

            ov_layer.push_popup(rune_headless::scrim_handler(
                format!("{trigger_key}/scrim"),
                close_h.clone(),
            ));

            let pop_min_w = match size {
                ComponentSize::Small => 92.0,
                ComponentSize::Middle => 104.0,
                ComponentSize::Large => 114.0,
            };
            let mut popup = col()
                .key(format!("{trigger_key}/popup"))
                .role("listbox")
                .min_w(pop_min_w)
                .padding(4.0)
                .gap(2.0)
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .transition(Transition::offset(0.0, -4.0).combined(Transition::opacity()))
                .anchored_fit(trigger_key.clone(), Side::Bottom, rune::Align::Start, 4.0)
                .focus_return(trigger_key.clone())
                .on_escape_handler(close_h.clone())
                .on_key_handler(make_kb(true));
            if theme.dark {
                popup = popup.border(1.0, theme.color_border_secondary);
            }
            popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);

            let active_idx = ui_snap.size_active_idx.filter(|&i| i < options.len());
            for (i, &opt) in options.iter().enumerate() {
                let sel = opt == page_size;
                let kb_active = active_idx == Some(i);
                let row_bg = if sel && kb_active {
                    theme.primary.bg_hover
                } else if sel {
                    theme.primary.bg
                } else if kb_active {
                    theme.color_fill_tertiary
                } else {
                    Color::TRANSPARENT
                };
                let em = emit_size.clone();
                let mut opt_row = row()
                    .key(format!("{trigger_key}/opt-{i}"))
                    .role("option")
                    .label(format!("{opt} 条/页"))
                    .a11y_selected(sel)
                    .w_full()
                    .h(theme.control_height)
                    .px(12.0)
                    .gap(8.0)
                    .center_y()
                    .justify_between()
                    .radius(theme.border_radius_sm)
                    .fill(row_bg)
                    .hover_fill(if sel { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| em(s, opt, tx)))
                    .child(
                        text(format!("{opt} 条/页"))
                            .font(if sel { theme.font_strong() } else { theme.font_base() })
                            .color(if sel { theme.primary.base } else { theme.color_text }),
                    );
                if sel {
                    opt_row = opt_row.child(
                        AntIcon::new(&crate::icons::CHECK)
                            .size(12.0)
                            .color(theme.primary.base)
                            .build(theme),
                    );
                }
                popup = popup.child(opt_row);
            }
            ov_layer.push_popup(popup);
        }
        return trig;
    }

    // Backwards-compatible fallback when caller invokes `.build(&theme)` without an `OverlayLayer`.
    let cur_idx = options.iter().position(|&x| x == page_size).unwrap_or(0);
    let next_sz = options[(cur_idx + 1) % options.len()];
    trig.cursor(Cursor::Pointer)
        .on_press(rune::TxHandler::from_erased(move |s, tx| {
            emit_size(s, next_sz, tx);
        }))
}
