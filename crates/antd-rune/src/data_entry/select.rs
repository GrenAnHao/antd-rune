//! Ant Design `Select` (`Single`, `Multiple`, `Tags`) with uncontrolled fallback, keyboard
//! navigation (`ArrowUp`/`ArrowDown`/`Enter`/`Escape`), search filtering, clear, and focus return.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, KeyHandler, ScrollSpec, TextEdit, Transition, Tx, col, el, row, text};
use rune_headless::{EditActs, StrHandler};

pub use crate::data_entry::auto_complete::AutoComplete;
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Debug, Default)]
struct SelectUiState {
    open: bool,
    selected: Option<Vec<String>>,
    active_idx: Option<usize>,
}

thread_local! {
    /// Last laid-out width of each mounted `Select` / `AutoComplete` trigger keyed by trigger key.
    static SELECT_TRIGGER_WIDTHS: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new());
    /// Uncontrolled open/selected/keyboard-highlight state per `Select` key.
    static SELECT_UI: RefCell<HashMap<String, SelectUiState>> = RefCell::new(HashMap::new());
}

/// Clears internal `Select` UI caches (useful for isolated tests).
pub fn clear_select_cache() {
    SELECT_UI.with(|m| m.borrow_mut().clear());
}

pub(crate) fn record_trigger_width(trigger_key: String, width: f32) -> bool {
    SELECT_TRIGGER_WIDTHS.with(|m| {
        let mut map = m.borrow_mut();
        let prev = map.insert(trigger_key, width);
        prev.is_none_or(|p| (p - width).abs() > 0.5)
    })
}

fn measured_trigger_width(trigger_key: &str) -> f32 {
    SELECT_TRIGGER_WIDTHS
        .with(|m| m.borrow().get(trigger_key).copied())
        .filter(|&w| w > 40.0)
        .unwrap_or(200.0)
}

pub(crate) fn size_radius(theme: &AntTheme, size: ComponentSize, variant: Variant) -> f32 {
    if variant == Variant::Underlined {
        return 0.0;
    }
    match size {
        ComponentSize::Small => theme.border_radius_sm,
        ComponentSize::Middle => theme.border_radius,
        ComponentSize::Large => theme.border_radius_lg,
    }
}

pub(crate) struct SelectPalette {
    pub(crate) bg: Color,
    pub(crate) hover_bg: Color,
    pub(crate) border: Option<Color>,
    pub(crate) hover_border: Color,
    pub(crate) active_border: Color,
    pub(crate) outline: Option<Color>,
}

pub(crate) fn select_palette(
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    open: bool,
) -> SelectPalette {
    let (active_border, hover_border, outline) = match status {
        Some(ValidateStatus::Error) => (theme.error.base, theme.error.border_hover, Some(theme.error.base)),
        Some(ValidateStatus::Warning) => (theme.warning.base, theme.warning.hover, Some(theme.warning.base)),
        _ => (theme.primary.base, theme.primary.hover, Some(theme.primary.base)),
    };
    if disabled {
        let bg = if variant == Variant::Borderless { Color::TRANSPARENT } else { theme.color_bg_container_disabled };
        let border = (variant != Variant::Borderless).then_some(theme.color_border);
        return SelectPalette { bg, hover_bg: bg, border, hover_border: theme.color_border, active_border: theme.color_border, outline: None };
    }
    let status_border = match status {
        Some(ValidateStatus::Error) => theme.error.base,
        Some(ValidateStatus::Warning) => theme.warning.base,
        _ => theme.color_border,
    };
    match variant {
        Variant::Outlined => SelectPalette {
            bg: theme.components.input_bg,
            hover_bg: theme.components.input_bg,
            border: Some(if open { active_border } else { status_border }),
            hover_border,
            active_border,
            outline,
        },
        Variant::Filled => {
            let (rest_bg, h_bg) = match status {
                Some(ValidateStatus::Error) => (theme.error.bg, theme.error.bg_hover),
                Some(ValidateStatus::Warning) => (theme.warning.bg, theme.warning.bg_hover),
                _ => (theme.color_fill_tertiary, theme.color_fill_secondary),
            };
            SelectPalette {
                bg: if open { theme.color_bg_container } else { rest_bg },
                hover_bg: if open { theme.color_bg_container } else { h_bg },
                border: Some(if open { active_border } else { Color::TRANSPARENT }),
                hover_border: if open { active_border } else { Color::TRANSPARENT },
                active_border,
                outline: None,
            }
        }
        Variant::Borderless => SelectPalette {
            bg: Color::TRANSPARENT,
            hover_bg: Color::TRANSPARENT,
            border: None,
            hover_border: Color::TRANSPARENT,
            active_border: Color::TRANSPARENT,
            outline: None,
        },
        Variant::Underlined => SelectPalette {
            bg: theme.components.input_bg,
            hover_bg: theme.components.input_bg,
            border: Some(if open { active_border } else { status_border }),
            hover_border,
            active_border,
            outline: None,
        },
    }
}

pub(crate) fn apply_field_frame(
    mut box_el: El,
    theme: &AntTheme,
    variant: Variant,
    pal: &SelectPalette,
    disabled: bool,
    open: bool,
) -> El {
    box_el = box_el.fill(pal.bg);
    match (variant, pal.border) {
        (Variant::Underlined, Some(b)) => {
            box_el = box_el.border_sides([0.0, 0.0, 1.0, 0.0], b).border_layout();
            if !disabled {
                box_el = box_el.hover_border(pal.hover_border);
            }
        }
        (_, Some(b)) => {
            box_el = box_el.border(1.0, b).border_layout();
            if !disabled {
                box_el = box_el.hover_border(pal.hover_border).hover_fill(pal.hover_bg);
                if open && let Some(oc) = pal.outline {
                    box_el = box_el.box_shadow(theme.focus_ring(oc));
                }
            }
        }
        _ => {}
    }
    box_el
}

pub(crate) fn clear_button(key: String, label: &'static str, on_clear: Option<rune::TxHandler>, theme: &AntTheme) -> El {
    let mut clr = el()
        .key(key)
        .role("button")
        .label(label)
        .w(16.0)
        .h(16.0)
        .center()
        .hover_group_pointer()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .child(
            AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                .size(12.0)
                .color(theme.color_text_quaternary)
                .group_color(theme.color_text_tertiary)
                .build(theme),
        );
    if let Some(h) = on_clear {
        clr = clr.on_press(h);
    }
    clr
}

pub(crate) fn popup_frame(
    popup_key: String,
    anchor_key: String,
    on_close: Option<rune::TxHandler>,
    theme: &AntTheme,
) -> El {
    let pop_w = measured_trigger_width(&anchor_key);
    let mut popup = col()
        .key(popup_key)
        .role("listbox")
        .min_w(pop_w)
        .padding(4.0)
        .gap(2.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .transition(Transition::offset(0.0, -4.0).combined(Transition::opacity()))
        .anchored_fit(anchor_key.clone(), rune::Side::Bottom, rune::Align::Start, 4.0)
        .focus_return(anchor_key);
    if theme.dark {
        popup = popup.border(1.0, theme.color_border_secondary);
    }
    popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);
    if let Some(close_h) = on_close {
        popup = popup.on_escape_handler(close_h);
    }
    popup
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectMode {
    #[default]
    Single,
    Multiple,
    Tags,
}

/// Option entry for `Select`.
#[derive(Clone)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), disabled: false }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

fn step_enabled(enabled: &[usize], cur: Option<usize>, delta: isize) -> Option<usize> {
    if enabled.is_empty() {
        return None;
    }
    let pos = cur.and_then(|c| enabled.iter().position(|&i| i == c));
    let next_pos = match pos {
        Some(p) => (p as isize + delta).rem_euclid(enabled.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => enabled.len() - 1,
    };
    Some(enabled[next_pos])
}

/// Ant Design `Select` supporting `Single`, `Multiple`, and `Tags` modes with search, clear,
/// keyboard navigation (`ArrowUp`/`ArrowDown`/`Enter`/`Escape`), and uncontrolled fallback.
pub struct Select<'a> {
    key: String,
    options: Vec<SelectOption>,
    selected: Vec<String>,
    mode: SelectMode,
    open: Option<bool>,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    search_edit: Option<&'a TextEdit>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_choose: Option<StrHandler>,
    on_clear: Option<rune::TxHandler>,
    on_search_edit: Option<EditActs>,
}

impl<'a> Select<'a> {
    pub fn new(key: impl Into<String>, options: Vec<SelectOption>) -> Self {
        Self {
            key: key.into(),
            options,
            selected: Vec::new(),
            mode: SelectMode::Single,
            open: None,
            placeholder: "Please select".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
            search_edit: None,
            on_toggle: None,
            on_close: None,
            on_choose: None,
            on_clear: None,
            on_search_edit: None,
        }
    }

    pub fn value(mut self, value: Option<&str>) -> Self {
        self.selected = value.map(|v| vec![v.to_owned()]).unwrap_or_default();
        self
    }

    pub fn values(mut self, values: Vec<String>) -> Self { self.selected = values; self }
    pub fn mode(mut self, mode: SelectMode) -> Self { self.mode = mode; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }

    pub fn show_search<S: 'static>(
        mut self,
        edit: &'a TextEdit,
        lens: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
    ) -> Self {
        self.search_edit = Some(edit);
        let mut acts = EditActs::new();
        acts.edit(lens);
        self.on_search_edit = Some(acts);
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_choose = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = size_radius(theme, size, self.variant);
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };
        let trigger_key = format!("{}/trigger", self.key);
        let is_multi = self.mode != SelectMode::Single;

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let ui_snap = SELECT_UI.with(|m| m.borrow().get(&self.key).cloned().unwrap_or_default());
        let is_open = self.open.unwrap_or(ui_snap.open) && !self.disabled;
        let cur_selected = if self.on_choose.is_some() {
            self.selected.clone()
        } else {
            ui_snap.selected.clone().unwrap_or_else(|| self.selected.clone())
        };
        let pal = select_palette(theme, self.variant, self.status, self.disabled, is_open);

        // Unified uncontrolled + controlled emitters
        let k_ch = self.key.clone();
        let init_sel = cur_selected.clone();
        let user_choose = self.on_choose.clone();
        let emit_choose: StrHandler = Rc::new(move |s, val, tx| {
            if let Some(cb) = &user_choose {
                cb(s, val, tx);
            } else {
                SELECT_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_ch.clone()).or_default();
                    let list = st.selected.get_or_insert_with(|| init_sel.clone());
                    if is_multi {
                        if let Some(p) = list.iter().position(|x| x == val) { list.remove(p); } else { list.push(val.to_owned()); }
                    } else {
                        *list = vec![val.to_owned()];
                    }
                });
            }
        });

        let k_clr = self.key.clone();
        let user_clear = self.on_clear.take();
        let emit_clear = rune::TxHandler::from_erased(move |s, tx| {
            if let Some(cl) = &user_clear {
                cl.call(s, tx);
            } else {
                SELECT_UI.with(|m| { m.borrow_mut().entry(k_clr.clone()).or_default().selected = Some(Vec::new()); });
            }
        });

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            SELECT_UI.with(|m| {
                let mut map = m.borrow_mut();
                let st = map.entry(k_cl.clone()).or_default();
                st.open = false;
                st.active_idx = None;
            });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            Some(rune::TxHandler::from_erased(move |_, _| {
                SELECT_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_tog.clone()).or_default();
                    st.open = !st.open;
                    if !st.open { st.active_idx = None; }
                });
            }))
        } else {
            None
        };

        let raw_search = self.search_edit.map(|e| e.text.trim()).unwrap_or("");
        let needle = raw_search.to_ascii_lowercase();
        let mut filtered: Vec<SelectOption> = self
            .options
            .iter()
            .filter(|o| needle.is_empty() || o.label.to_ascii_lowercase().contains(&needle))
            .cloned()
            .collect();
        if self.mode == SelectMode::Tags
            && !raw_search.is_empty()
            && !filtered.iter().any(|o| o.value.eq_ignore_ascii_case(raw_search) || o.label.eq_ignore_ascii_case(raw_search))
        {
            filtered.insert(0, SelectOption::new(raw_search, raw_search));
        }

        let enabled_indices: Vec<usize> = filtered.iter().enumerate().filter(|(_, o)| !o.disabled).map(|(i, _)| i).collect();
        let active_idx = ui_snap.active_idx.filter(|i| enabled_indices.contains(i));

        // Keyboard navigation handler shared across trigger and open search box
        let kb_key = self.key.clone();
        let kb_values: Vec<String> = filtered.iter().map(|o| o.value.clone()).collect();
        let kb_enabled = enabled_indices.clone();
        let kb_choose = emit_choose.clone();
        let kb_close = close_handler.clone();
        let kb_toggle = toggle_handler.clone();
        let make_key_handler = move |open_now: bool| {
            let (k_id, vals, en, ch, cl, tog) = (
                kb_key.clone(), kb_values.clone(), kb_enabled.clone(),
                kb_choose.clone(), kb_close.clone(), kb_toggle.clone(),
            );
            KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| match ev.key {
                Key::Down | Key::Up => {
                    if !open_now {
                        if let Some(t) = &tog { t.call(s, tx); }
                        return true;
                    }
                    let delta = if ev.key == Key::Down { 1 } else { -1 };
                    SELECT_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = map.entry(k_id.clone()).or_default();
                        st.active_idx = step_enabled(&en, st.active_idx, delta);
                    });
                    true
                }
                Key::Enter => {
                    if !open_now {
                        if let Some(t) = &tog { t.call(s, tx); }
                        return true;
                    }
                    let pick_i = SELECT_UI
                        .with(|m| m.borrow().get(&k_id).and_then(|st| st.active_idx))
                        .filter(|i| en.contains(i))
                        .or_else(|| en.first().copied());
                    if let Some(idx) = pick_i && let Some(v) = vals.get(idx) {
                        ch(s.reborrow(), v, tx);
                        if !is_multi { cl.call(s, tx); }
                    }
                    true
                }
                _ => false,
            })
        };

        let tag_h = match size {
            ComponentSize::Small => (theme.control_height_sm - 6.0).max(16.0),
            ComponentSize::Middle => (theme.control_height - 8.0).max(20.0),
            ComponentSize::Large => (theme.control_height_lg - 8.0).max(28.0),
        };
        let tag_r = match size {
            ComponentSize::Small => theme.border_radius_xs,
            ComponentSize::Middle => theme.border_radius_sm,
            ComponentSize::Large => theme.border_radius,
        };
        let tag_font = if size == ComponentSize::Small { theme.font_sm() } else { theme.font_base() };

        let content_el = if cur_selected.is_empty() {
            text(self.placeholder.clone()).grow(1.0).truncate().font(font).color(theme.color_text_placeholder)
        } else if !is_multi {
            let val = &cur_selected[0];
            let lbl = self.options.iter().find(|o| &o.value == val).map_or(val.as_str(), |o| o.label.as_str());
            text(lbl.to_owned()).grow(1.0).truncate().font(font).color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
        } else {
            let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).center_y();
            let filled_variant = self.variant == Variant::Filled && !self.disabled;
            let tag_bg = if filled_variant { theme.color_bg_container } else { theme.color_fill_secondary };
            for (idx, val) in cur_selected.iter().enumerate() {
                let lbl = self.options.iter().find(|o| &o.value == val).map_or(val.as_str(), |o| o.label.as_str());
                let mut chip = row()
                    .key(format!("{}/chip-{val}", self.key))
                    .h(tag_h).pl(8.0).pr(if self.disabled { 8.0 } else { 4.0 }).gap(4.0).center_y()
                    .radius(tag_r).fill(tag_bg)
                    .child(text(lbl.to_owned()).font(tag_font).color(if self.disabled { theme.color_text_disabled } else { theme.color_text }));
                if filled_variant { chip = chip.border(1.0, theme.color_split).border_layout(); }
                if !self.disabled {
                    let ch = emit_choose.clone();
                    let v = val.clone();
                    let x = el()
                        .key(format!("{}/tag-x-{idx}", self.key)).role("button").label(format!("Remove {lbl}"))
                        .w(14.0).h(14.0).center().hover_group_pointer().cursor(Cursor::Pointer)
                        .focusable(true).keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| ch(s, &v, tx)))
                        .child(AntIcon::new(&crate::icons::CLOSE).size(10.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(theme));
                    chip = chip.child(x);
                }
                tags = tags.child(chip);
            }
            tags
        };

        let multi_py = ((h - tag_h) * 0.5 - 1.0).max(2.0);
        let key_for_layout = trigger_key.clone();
        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(self.placeholder).expanded(is_open)
            .w_full().min_h(h)
            .pl(if is_multi && !cur_selected.is_empty() { 4.0 } else { pad_x }).pr(pad_x)
            .py(if is_multi && !cur_selected.is_empty() { multi_py } else { 0.0 })
            .gap(6.0).center_y().radius(radius).focusable(!self.disabled).keyboard_focus_only()
            .on_layout_any(move |rect, tx| {
                let changed = record_trigger_width(key_for_layout.clone(), rect[2]);
                if !(is_open && changed) {
                    tx.live_only();
                }
            })
            .child(content_el);

        if self.allow_clear && !self.disabled && !cur_selected.is_empty() {
            trigger = trigger.child(clear_button(format!("{}/clear", self.key), "Clear selection", Some(emit_clear), theme));
        }

        let suffix_glyph = if is_open && self.search_edit.is_some() {
            &crate::icons::SEARCH
        } else if is_open {
            &crate::icons::UP
        } else {
            &crate::icons::DOWN
        };
        trigger = trigger.child(
            el().w(14.0).h(14.0).center().child(
                AntIcon::new(suffix_glyph).size(12.0).color(if self.disabled { theme.color_text_disabled } else { theme.color_text_quaternary }).build(theme),
            ),
        );

        trigger = apply_field_frame(trigger, theme, self.variant, &pal, self.disabled, is_open);
        if !self.disabled {
            trigger = trigger.cursor(Cursor::Pointer).on_key_handler(make_key_handler(is_open));
            if let Some(t) = toggle_handler {
                trigger = trigger.on_press(t);
            }
            if is_open {
                trigger = trigger.on_escape_handler(close_handler.clone());
            }
        } else {
            trigger = trigger.disabled(true).cursor(Cursor::NotAllowed);
        }

        if is_open {
            layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let mut popup = popup_frame(format!("{}/popup", self.key), trigger_key, Some(close_handler.clone()), theme)
                .on_key_handler(make_key_handler(true));

            if let (Some(edit), Some(acts)) = (self.search_edit, self.on_search_edit) {
                let mut si = rune::text_input(edit, theme.font_sm())
                    .key(format!("{}/search", self.key)).label("Search options").single_line()
                    .grow(1.0).min_w(0.0).h_full().align_y(rune::Align::Center)
                    .color(theme.color_text).caret(theme.primary.base, theme.primary.base.alpha(0.22))
                    .placeholder("Search...", theme.color_text_placeholder);
                si = acts.apply(si, false).on_escape_handler(close_handler.clone()).on_key_handler(make_key_handler(true));
                let search_box = row()
                    .w_full().h(28.0).px(8.0).gap(6.0).center_y()
                    .fill(theme.color_bg_container).border(1.0, theme.color_border_secondary).border_layout()
                    .hover_border(theme.primary.hover).focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.20))
                    .radius(theme.border_radius_sm)
                    .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_quaternary).build(theme))
                    .child(si);
                popup = popup.child(el().w_full().padding(4.0).child(search_box));
            }

            let opt_h = theme.control_height;
            let mut list = col().w_full().max_h(256.0).scroll(ScrollSpec { stick_bottom: false }).gap(2.0);
            if filtered.is_empty() {
                list = list.child(
                    col().w_full().py(16.0).center().gap(4.0)
                        .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
                        .child(text("No Data").font(theme.font_sm()).color(theme.color_text_disabled)),
                );
            } else {
                for (i, opt) in filtered.into_iter().enumerate() {
                    let sel = cur_selected.iter().any(|s| s == &opt.value);
                    let kb_active = active_idx == Some(i);
                    let row_bg = if opt.disabled && sel {
                        theme.color_bg_container_disabled
                    } else if sel && kb_active {
                        theme.primary.bg_hover
                    } else if sel {
                        theme.primary.bg
                    } else if kb_active {
                        theme.color_fill_tertiary
                    } else {
                        Color::TRANSPARENT
                    };
                    let mut opt_row = row()
                        .key(format!("{}/opt-{i}", self.key)).role("option").label(opt.label.clone()).a11y_selected(sel)
                        .w_full().h(opt_h).px(12.0).gap(8.0).center_y().justify_between()
                        .radius(theme.border_radius_sm).fill(row_bg).focusable(!opt.disabled).keyboard_focus_only()
                        .child(
                            text(opt.label).grow(1.0).truncate()
                                .font(if sel { theme.font_strong() } else { theme.font_base() })
                                .color(if opt.disabled { theme.color_text_disabled } else if sel { theme.primary.base } else { theme.color_text }),
                        );
                    if sel {
                        let ck_c = if opt.disabled { theme.color_text_disabled } else { theme.primary.base };
                        opt_row = opt_row.child(AntIcon::new(&crate::icons::CHECK).size(12.0).color(ck_c).build(theme));
                    }
                    if !opt.disabled {
                        let ch = emit_choose.clone();
                        let cl = close_handler.clone();
                        let val = opt.value;
                        opt_row = opt_row
                            .hover_fill(if sel { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                            .cursor(Cursor::Pointer)
                            .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                                ch(s.reborrow(), &val, tx);
                                if !is_multi { cl.call(s, tx); }
                            }));
                    } else {
                        opt_row = opt_row.disabled(true).cursor(Cursor::NotAllowed);
                    }
                    list = list.child(opt_row);
                }
            }
            layer.push_popup(popup.child(list));
        }

        trigger
    }
}
