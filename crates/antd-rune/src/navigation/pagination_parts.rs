//! Modular sub-builders (`show_quick_jumper` input, `simple` mode input/readonly pager,
//! and `WidgetStore`-backed UI state) for `Pagination`.

use rune::{
    Align, BoolHandler, Cursor, El, InputPressHandler, Key, KeyEvent, KeyHandler, TextEdit, row,
    text, text_input,
};

use super::PageChangeHandler;
use crate::context::UiCtx;
use crate::general::Button;
use crate::primitives::FieldChrome;
use crate::store::WidgetStore;
use crate::types::{ComponentSize, Variant};

#[derive(Clone, Debug, Default)]
pub(super) struct PaginationUiState {
    pub(super) page: usize,
    pub(super) page_size: usize,
    pub(super) size_open: bool,
    pub(super) size_active_idx: Option<usize>,
    pub(super) jumper_edit: TextEdit,
    pub(super) jumper_focused: bool,
    pub(super) simple_edit: TextEdit,
    pub(super) simple_editing: bool,
    pub(super) simple_focused: bool,
    pub(super) simple_synced_page: usize,
}

pub(super) fn update_pagination_ui(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    default_page: usize,
    default_page_size: usize,
    f: impl FnOnce(&mut PaginationUiState),
) {
    store.update(
        scope,
        key,
        || PaginationUiState {
            page: default_page,
            page_size: default_page_size,
            simple_synced_page: default_page,
            ..PaginationUiState::default()
        },
        f,
    );
}

/// Computes Ant Design's `@rc-component/pagination` page number after changing `pageSize`:
/// keeps `current` unless `current > new_total_pages`, clamping to `new_total_pages.max(1)`.
pub(super) fn compute_next_page_for_size(current: usize, total: usize, next_size: usize) -> usize {
    let total_pages = if total == 0 {
        0
    } else {
        total.div_ceil(next_size.max(1))
    };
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
pub(super) fn build_quick_jumper(
    cx: &UiCtx,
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
) -> El {
    let theme = cx.theme();
    let pg_loc = &cx.locale().pagination;
    let store = cx.store();
    let scope = cx.scope();

    let jumper_w = if size == ComponentSize::Small { 44.0 } else { 50.0 };
    let font = theme.font_base();
    let input_font = theme.size_font(size);
    let txt_c = if disabled {
        theme.color_text_disabled
    } else {
        theme.color_text
    };
    let radius = FieldChrome::default_radius(theme, Variant::Outlined, size);
    let input_key = format!("{pg_key}/jumper-input");

    let mut field = text_input(&ui_snap.jumper_edit, input_font)
        .key(input_key.clone())
        .label(pg_loc.page.clone())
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
        let store_key = store.clone();
        let scope_key = scope.to_owned();
        let k_key = pg_key.to_owned();
        let store_sub = store.clone();
        let scope_sub = scope.to_owned();
        let k_sub = pg_key.to_owned();
        let store_blur = store.clone();
        let scope_blur = scope.to_owned();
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
            .on_input_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                match &ev.key {
                    Key::Escape => {
                        update_pagination_ui(
                            &store_key,
                            &scope_key,
                            &k_key,
                            current,
                            page_size,
                            |st| {
                                st.jumper_edit = TextEdit::default();
                                st.jumper_focused = false;
                            },
                        );
                        tx.blur();
                        true
                    }
                    Key::Enter => {
                        let mut parsed = None;
                        update_pagination_ui(
                            &store_key,
                            &scope_key,
                            &k_key,
                            current,
                            page_size,
                            |st| {
                                let raw = std::mem::take(&mut st.jumper_edit.text);
                                st.jumper_edit = TextEdit::default();
                                parsed = parse_jumper_page(&raw, total, total_pages);
                            },
                        );
                        if let Some(target) = parsed
                            && target != current
                        {
                            h_key(s, target, tx);
                        }
                        true
                    }
                    _ => {
                        let mut changed = false;
                        update_pagination_ui(
                            &store_key,
                            &scope_key,
                            &k_key,
                            current,
                            page_size,
                            |st| {
                                changed = apply_digits_only_key(&mut st.jumper_edit, ev, 6);
                            },
                        );
                        changed
                    }
                }
            }))
            .on_submit_handler(rune::TxHandler::from_erased(move |s, tx| {
                let mut parsed = None;
                update_pagination_ui(
                    &store_sub,
                    &scope_sub,
                    &k_sub,
                    current,
                    page_size,
                    |st| {
                        let raw = std::mem::take(&mut st.jumper_edit.text);
                        st.jumper_edit = TextEdit::default();
                        parsed = parse_jumper_page(&raw, total, total_pages);
                    },
                );
                if let Some(target) = parsed
                    && target != current
                {
                    h_sub(s, target, tx);
                }
            }))
            .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, tx| {
                let mut parsed = None;
                update_pagination_ui(
                    &store_blur,
                    &scope_blur,
                    &k_blur,
                    current,
                    page_size,
                    |st| {
                        st.jumper_focused = focused;
                        if !focused && !has_go_btn {
                            let raw = std::mem::take(&mut st.jumper_edit.text);
                            st.jumper_edit = TextEdit::default();
                            parsed = parse_jumper_page(&raw, total, total_pages);
                        }
                    },
                );
                if let Some(target) = parsed
                    && target != current
                {
                    h_blur(s, target, tx);
                }
            }));
    } else {
        field = field.disabled(true).cursor(Cursor::NotAllowed);
    }

    let box_bg = if disabled {
        theme.color_bg_container_disabled
    } else {
        theme.color_bg_container
    };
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
            .hover_border(if ui_snap.jumper_focused {
                theme.primary.base
            } else {
                theme.primary.hover
            })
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
        let store_btn = store.clone();
        let scope_btn = scope.to_owned();
        let k_btn = pg_key.to_owned();
        let h_btn = emit_page;
        jumper = jumper.child(
            Button::new(lbl)
                .key(format!("{pg_key}/jumper-go"))
                .size(size)
                .disabled(disabled)
                .on_press_handler(rune::TxHandler::from_erased(move |s, tx| {
                    let mut parsed = None;
                    update_pagination_ui(
                        &store_btn,
                        &scope_btn,
                        &k_btn,
                        current,
                        page_size,
                        |st| {
                            let raw = std::mem::take(&mut st.jumper_edit.text);
                            st.jumper_edit = TextEdit::default();
                            parsed = parse_jumper_page(&raw, total, total_pages);
                        },
                    );
                    if let Some(target) = parsed
                        && target != current
                    {
                        h_btn(s, target, tx);
                    }
                }))
                .build(cx),
        );
    }
    jumper
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_simple_pager(
    cx: &UiCtx,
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
) -> El {
    let theme = cx.theme();
    let pg_loc = &cx.locale().pagination;
    let store = cx.store();
    let scope = cx.scope();

    let font = theme.font_base();
    let input_font = theme.size_font(size);
    let txt_c = if disabled {
        theme.color_text_disabled
    } else {
        theme.color_text
    };
    let slash = text("/")
        .font(font)
        .color(txt_c)
        .ml(theme.margin_sm)
        .mr(theme.margin_sm);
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
    let display_edit =
        if !disabled && ui_snap.simple_editing && ui_snap.simple_synced_page == current {
            ui_snap.simple_edit.clone()
        } else {
            TextEdit::new(current.to_string())
        };

    let mut field = text_input(&display_edit, input_font)
        .key(input_key.clone())
        .label(pg_loc.jump_to.clone())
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
        let store_key = store.clone();
        let scope_key = scope.to_owned();
        let k_key = pg_key.to_owned();
        let store_sub = store.clone();
        let scope_sub = scope.to_owned();
        let k_sub = pg_key.to_owned();
        let store_blur = store.clone();
        let scope_blur = scope.to_owned();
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
            .on_input_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                match &ev.key {
                    Key::Up => {
                        let target = current.saturating_sub(1).max(1);
                        update_pagination_ui(
                            &store_key,
                            &scope_key,
                            &k_key,
                            current,
                            page_size,
                            |st| {
                                st.simple_editing = false;
                                st.simple_synced_page = target;
                                st.simple_edit = TextEdit::new(target.to_string());
                            },
                        );
                        if total > 0 && target != current {
                            h_key(s, target, tx);
                        }
                        true
                    }
                    Key::Down => {
                        let target = (current + 1).min(total_pages.max(1));
                        update_pagination_ui(
                            &store_key,
                            &scope_key,
                            &k_key,
                            current,
                            page_size,
                            |st| {
                                st.simple_editing = false;
                                st.simple_synced_page = target;
                                st.simple_edit = TextEdit::new(target.to_string());
                            },
                        );
                        if total > 0 && target != current {
                            h_key(s, target, tx);
                        }
                        true
                    }
                    Key::Escape => {
                        update_pagination_ui(
                            &store_key,
                            &scope_key,
                            &k_key,
                            current,
                            page_size,
                            |st| {
                                st.simple_editing = false;
                                st.simple_focused = false;
                                st.simple_synced_page = current;
                                st.simple_edit = TextEdit::new(current.to_string());
                            },
                        );
                        tx.blur();
                        true
                    }
                    Key::Enter => {
                        let mut parsed = None;
                        update_pagination_ui(
                            &store_key,
                            &scope_key,
                            &k_key,
                            current,
                            page_size,
                            |st| {
                                let raw = st.simple_edit.text.clone();
                                st.simple_editing = false;
                                let target = parse_jumper_page(&raw, total, total_pages);
                                let synced = target.unwrap_or(current);
                                st.simple_synced_page = synced;
                                st.simple_edit = TextEdit::new(synced.to_string());
                                parsed = target;
                            },
                        );
                        if let Some(target) = parsed
                            && target != current
                        {
                            h_key(s, target, tx);
                        }
                        true
                    }
                    _ => {
                        let mut changed = false;
                        update_pagination_ui(
                            &store_key,
                            &scope_key,
                            &k_key,
                            current,
                            page_size,
                            |st| {
                                if !st.simple_editing || st.simple_synced_page != current {
                                    st.simple_edit = TextEdit::new(current.to_string());
                                    st.simple_synced_page = current;
                                    st.simple_editing = true;
                                }
                                changed = apply_digits_only_key(&mut st.simple_edit, ev, 6);
                            },
                        );
                        changed
                    }
                }
            }))
            .on_submit_handler(rune::TxHandler::from_erased(move |s, tx| {
                let mut parsed = None;
                update_pagination_ui(
                    &store_sub,
                    &scope_sub,
                    &k_sub,
                    current,
                    page_size,
                    |st| {
                        if !st.simple_editing {
                            return;
                        }
                        let raw = st.simple_edit.text.clone();
                        st.simple_editing = false;
                        let target = parse_jumper_page(&raw, total, total_pages);
                        let synced = target.unwrap_or(current);
                        st.simple_synced_page = synced;
                        st.simple_edit = TextEdit::new(synced.to_string());
                        parsed = target;
                    },
                );
                if let Some(target) = parsed
                    && target != current
                {
                    h_sub(s, target, tx);
                }
            }))
            .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, tx| {
                let mut parsed = None;
                update_pagination_ui(
                    &store_blur,
                    &scope_blur,
                    &k_blur,
                    current,
                    page_size,
                    |st| {
                        st.simple_focused = focused;
                        if focused {
                            if !st.simple_editing || st.simple_synced_page != current {
                                st.simple_edit = TextEdit::new(current.to_string());
                                st.simple_synced_page = current;
                                st.simple_editing = true;
                            }
                        } else {
                            let was_editing = st.simple_editing;
                            let raw = st.simple_edit.text.clone();
                            st.simple_editing = false;
                            if !was_editing {
                                return;
                            }
                            let target = parse_jumper_page(&raw, total, total_pages);
                            let synced = target.unwrap_or(current);
                            st.simple_synced_page = synced;
                            st.simple_edit = TextEdit::new(synced.to_string());
                            parsed = target;
                        }
                    },
                );
                if let Some(target) = parsed
                    && target != current
                {
                    h_blur(s, target, tx);
                }
            }));
    } else {
        field = field.disabled(true).cursor(Cursor::NotAllowed);
    }

    let box_bg = if disabled {
        theme.color_bg_container_disabled
    } else {
        theme.color_bg_container
    };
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
        .radius(FieldChrome::default_radius(theme, Variant::Outlined, size))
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
