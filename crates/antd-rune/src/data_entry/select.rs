//! Ant Design `Select` (`Single`, `Multiple`, `Tags`) and `AutoComplete` (`Data Entry`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, TextEdit, Transition, Tx, col, el, row, text};
use rune_headless::{EditActs, StrHandler};

use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

thread_local! {
    /// Last laid-out width of each mounted `Select` / `AutoComplete` trigger keyed by trigger key.
    static SELECT_TRIGGER_WIDTHS: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new());
}

fn measured_trigger_width(trigger_key: &str) -> f32 {
    SELECT_TRIGGER_WIDTHS
        .with(|m| m.borrow().get(trigger_key).copied())
        .filter(|&w| w > 40.0)
        .unwrap_or(200.0)
}

fn size_radius(theme: &AntTheme, size: ComponentSize, variant: Variant) -> f32 {
    if variant == Variant::Underlined {
        return 0.0;
    }
    match size {
        ComponentSize::Small => theme.border_radius_sm,
        ComponentSize::Middle => theme.border_radius,
        ComponentSize::Large => theme.border_radius_lg,
    }
}

struct SelectPalette {
    bg: Color,
    hover_bg: Color,
    border: Option<Color>,
    hover_border: Color,
    active_border: Color,
    outline: Option<Color>,
}

fn select_palette(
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

fn apply_field_frame(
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
                if open {
                    if let Some(oc) = pal.outline {
                        box_el = box_el.box_shadow(theme.focus_ring(oc));
                    }
                }
            }
        }
        _ => {}
    }
    box_el
}

fn clear_button(key: String, label: &'static str, on_clear: Option<rune::TxHandler>, theme: &AntTheme) -> El {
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

fn popup_frame(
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
        .anchored_fit(anchor_key, rune::Side::Bottom, rune::Align::Start, 4.0);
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

/// Ant Design `Select` supporting `Single`, `Multiple`, and `Tags` modes with search & clear.
pub struct Select<'a> {
    key: String,
    options: Vec<SelectOption>,
    selected: Vec<String>,
    mode: SelectMode,
    open: bool,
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
            open: false,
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
    pub fn open(mut self, open: bool) -> Self { self.open = open; self }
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

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = size_radius(theme, size, self.variant);
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };
        let pal = select_palette(theme, self.variant, self.status, self.disabled, self.open);
        let trigger_key = format!("{}/trigger", self.key);
        let is_multi = self.mode != SelectMode::Single;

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

        let content_el = if self.selected.is_empty() {
            text(self.placeholder.clone())
                .grow(1.0)
                .truncate()
                .font(font)
                .color(theme.color_text_placeholder)
        } else if !is_multi {
            let val = &self.selected[0];
            let lbl = self.options.iter().find(|o| &o.value == val).map_or(val.as_str(), |o| o.label.as_str());
            text(lbl.to_owned())
                .grow(1.0)
                .truncate()
                .font(font)
                .color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
        } else {
            let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).center_y();
            let filled_variant = self.variant == Variant::Filled && !self.disabled;
            let tag_bg = if filled_variant { theme.color_bg_container } else { theme.color_fill_secondary };
            for (idx, val) in self.selected.iter().enumerate() {
                let lbl = self.options.iter().find(|o| &o.value == val).map_or(val.as_str(), |o| o.label.as_str());
                let mut chip = row()
                    .key(format!("{}/chip-{val}", self.key))
                    .h(tag_h)
                    .pl(8.0)
                    .pr(if self.disabled { 8.0 } else { 4.0 })
                    .gap(4.0)
                    .center_y()
                    .radius(tag_r)
                    .fill(tag_bg)
                    .child(
                        text(lbl.to_owned())
                            .font(tag_font)
                            .color(if self.disabled { theme.color_text_disabled } else { theme.color_text }),
                    );
                if filled_variant {
                    chip = chip.border(1.0, theme.color_split).border_layout();
                }
                if !self.disabled {
                    let mut x = el()
                        .key(format!("{}/tag-x-{idx}", self.key))
                        .role("button")
                        .label(format!("Remove {lbl}"))
                        .w(14.0)
                        .h(14.0)
                        .center()
                        .hover_group_pointer()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .child(
                            AntIcon::new(&crate::icons::CLOSE)
                                .size(10.0)
                                .color(theme.color_text_tertiary)
                                .group_color(theme.color_text)
                                .build(theme),
                        );
                    if let Some(ch) = self.on_choose.clone() {
                        let v = val.clone();
                        x = x.on_press(rune::TxHandler::from_erased(move |s, tx| ch(s, &v, tx)));
                    }
                    chip = chip.child(x);
                }
                tags = tags.child(chip);
            }
            tags
        };

        let multi_py = ((h - tag_h) * 0.5 - 1.0).max(2.0);
        let key_for_layout = trigger_key.clone();
        let mut trigger = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(self.placeholder)
            .expanded(self.open)
            .w_full()
            .min_h(h)
            .pl(if is_multi && !self.selected.is_empty() { 4.0 } else { pad_x })
            .pr(pad_x)
            .py(if is_multi && !self.selected.is_empty() { multi_py } else { 0.0 })
            .gap(6.0)
            .center_y()
            .radius(radius)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .on_layout_any(move |rect, tx| {
                SELECT_TRIGGER_WIDTHS.with(|m| { m.borrow_mut().insert(key_for_layout.clone(), rect[2]); });
                tx.live_only();
            })
            .child(content_el);

        if self.allow_clear && !self.disabled && !self.selected.is_empty() {
            trigger = trigger.child(clear_button(format!("{}/clear", self.key), "Clear selection", self.on_clear, theme));
        }

        let suffix_glyph = if self.open && self.search_edit.is_some() {
            &crate::icons::SEARCH
        } else if self.open {
            &crate::icons::UP
        } else {
            &crate::icons::DOWN
        };
        trigger = trigger.child(
            el().w(14.0).h(14.0).center().child(
                AntIcon::new(suffix_glyph)
                    .size(12.0)
                    .color(if self.disabled { theme.color_text_disabled } else { theme.color_text_quaternary })
                    .build(theme),
            ),
        );

        trigger = apply_field_frame(trigger, theme, self.variant, &pal, self.disabled, self.open);
        if !self.disabled {
            trigger = trigger.cursor(Cursor::Pointer);
            if let Some(t) = self.on_toggle {
                trigger = trigger.on_press(t);
            }
            if self.open {
                if let Some(cl) = self.on_close.clone() {
                    trigger = trigger.on_escape_handler(cl);
                }
            }
        } else {
            trigger = trigger.disabled(true).cursor(Cursor::NotAllowed);
        }

        if self.open {
            if let Some(close_h) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_h));
            }
            let raw_search = self.search_edit.map(|e| e.text.trim()).unwrap_or("");
            let needle = raw_search.to_ascii_lowercase();
            let mut filtered: Vec<SelectOption> = self
                .options
                .into_iter()
                .filter(|o| needle.is_empty() || o.label.to_ascii_lowercase().contains(&needle))
                .collect();
            if self.mode == SelectMode::Tags
                && !raw_search.is_empty()
                && !filtered.iter().any(|o| o.value.eq_ignore_ascii_case(raw_search) || o.label.eq_ignore_ascii_case(raw_search))
            {
                filtered.insert(0, SelectOption::new(raw_search, raw_search));
            }

            let mut popup = popup_frame(format!("{}/popup", self.key), trigger_key, self.on_close.clone(), theme);

            if let (Some(edit), Some(acts)) = (self.search_edit, self.on_search_edit) {
                let mut si = rune::text_input(edit, theme.font_sm())
                    .key(format!("{}/search", self.key))
                    .label("Search options")
                    .single_line()
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full()
                    .align_y(rune::Align::Center)
                    .color(theme.color_text)
                    .caret(theme.primary.base, theme.primary.base.alpha(0.22))
                    .placeholder("Search...", theme.color_text_placeholder);
                si = acts.apply(si, false);
                if let Some(close_h) = self.on_close.clone() {
                    si = si.on_escape_handler(close_h);
                }
                let search_box = row()
                    .w_full()
                    .h(28.0)
                    .px(8.0)
                    .gap(6.0)
                    .center_y()
                    .fill(theme.color_bg_container)
                    .border(1.0, theme.color_border_secondary)
                    .border_layout()
                    .hover_border(theme.primary.hover)
                    .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.20))
                    .radius(theme.border_radius_sm)
                    .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_quaternary).build(theme))
                    .child(si);
                popup = popup.child(el().w_full().padding(4.0).child(search_box));
            }

            let opt_h = theme.control_height;
            let mut list = col().w_full().max_h(256.0).scroll(ScrollSpec { stick_bottom: false }).gap(2.0);
            if filtered.is_empty() {
                list = list.child(
                    col()
                        .w_full()
                        .py(16.0)
                        .center()
                        .gap(4.0)
                        .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
                        .child(text("No Data").font(theme.font_sm()).color(theme.color_text_disabled)),
                );
            } else {
                for (i, opt) in filtered.into_iter().enumerate() {
                    let sel = self.selected.iter().any(|s| s == &opt.value);
                    let row_bg = if opt.disabled && sel {
                        theme.color_bg_container_disabled
                    } else if sel {
                        theme.primary.bg
                    } else {
                        Color::TRANSPARENT
                    };
                    let mut opt_row = row()
                        .key(format!("{}/opt-{i}", self.key))
                        .role("option")
                        .label(opt.label.clone())
                        .a11y_selected(sel)
                        .w_full()
                        .h(opt_h)
                        .px(12.0)
                        .gap(8.0)
                        .center_y()
                        .justify_between()
                        .radius(theme.border_radius_sm)
                        .fill(row_bg)
                        .focusable(!opt.disabled)
                        .keyboard_focus_only()
                        .child(
                            text(opt.label)
                                .grow(1.0)
                                .truncate()
                                .font(if sel { theme.font_strong() } else { theme.font_base() })
                                .color(if opt.disabled {
                                    theme.color_text_disabled
                                } else if sel {
                                    theme.primary.base
                                } else {
                                    theme.color_text
                                }),
                        );
                    if sel {
                        let ck_c = if opt.disabled { theme.color_text_disabled } else { theme.primary.base };
                        opt_row = opt_row.child(AntIcon::new(&crate::icons::CHECK).size(12.0).color(ck_c).build(theme));
                    }
                    if !opt.disabled {
                        opt_row = opt_row
                            .hover_fill(if sel { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                            .cursor(Cursor::Pointer);
                        let choose_h = self.on_choose.clone();
                        let close_h = self.on_close.clone();
                        let val = opt.value.clone();
                        opt_row = opt_row.on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                            if let Some(ch) = &choose_h { ch(s.reborrow(), &val, tx); }
                            if !is_multi {
                                if let Some(cl) = &close_h { cl.call(s, tx); }
                            }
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

/// `AutoComplete`: input field with dynamic filtered suggestion dropdown.
pub struct AutoComplete<'a> {
    key: String,
    edit: &'a TextEdit,
    options: Vec<String>,
    open: bool,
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
            open: false,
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

    pub fn open(mut self, open: bool) -> Self { self.open = open; self }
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

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let needle = self.edit.text.trim().to_ascii_lowercase();
        let matches: Vec<String> = self
            .options
            .into_iter()
            .filter(|o| needle.is_empty() || o.to_ascii_lowercase().contains(&needle))
            .collect();

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = size_radius(theme, size, self.variant);
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };
        let pal = select_palette(theme, self.variant, self.status, self.disabled, self.open);
        let box_key = format!("{}/box", self.key);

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
        if self.open {
            if let Some(cl) = self.on_close.clone() {
                field = field.on_escape_handler(cl);
            }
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
                SELECT_TRIGGER_WIDTHS.with(|m| { m.borrow_mut().insert(key_for_layout.clone(), rect[2]); });
                tx.live_only();
            })
            .child(field);

        if self.allow_clear && !self.disabled && !self.edit.text.is_empty() {
            box_row = box_row.child(clear_button(format!("{}/clear", self.key), "Clear input", self.on_clear, theme));
        }

        box_row = apply_field_frame(box_row, theme, self.variant, &pal, self.disabled, self.open);
        if !self.disabled && self.variant == Variant::Outlined {
            box_row = box_row.focus_within_ring(2.0, 0.0, pal.active_border.alpha(0.22));
        } else if self.disabled {
            box_row = box_row.cursor(Cursor::NotAllowed);
        }

        if self.open && !matches.is_empty() && !self.disabled {
            if let Some(close_h) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_h));
            }
            let popup = popup_frame(format!("{}/popup", self.key), box_key, self.on_close.clone(), theme);
            let mut list = col().w_full().max_h(256.0).scroll(ScrollSpec { stick_bottom: false }).gap(2.0);
            let opt_h = theme.control_height;
            for (i, item) in matches.into_iter().enumerate() {
                let exact = !needle.is_empty() && item.to_ascii_lowercase() == needle;
                let v = item.clone();
                let sel_h = self.on_select.clone();
                let close_h = self.on_close.clone();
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
                            if let Some(cl) = &close_h { cl.call(s, tx); }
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
