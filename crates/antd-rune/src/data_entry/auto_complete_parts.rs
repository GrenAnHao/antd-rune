//! Data models, `WidgetStore` state, filtering, uncontrolled caret editing, and popup row helpers
//! for Ant Design `AutoComplete`.

use std::rc::Rc;

use rune::{
    AnyPressHandler, Color, Cursor, El, KeyEvent, ScrollSpec, Span, TextEdit, Tx, TxHandler, col,
    row, text,
};
use rune_headless::StrHandler;

use crate::context::UiCtx;
use crate::data_entry::input::apply_uncontrolled_text_key_diff;
use crate::data_entry::select::{measured_or_width, popup_frame_placed};
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::types::{ComponentSize, Placement, Variant};

/// Customizable sub-parts of [`crate::AutoComplete`] exposed via [`PartModifiers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AutoCompletePart {
    Root,
    Box,
    Input,
    Prefix,
    Suffix,
    ClearButton,
    SearchButton,
    Popup,
    GroupHeader,
    OptionRow,
    Empty,
}

pub type AutoCompletePopupRender = Rc<dyn Fn(&UiCtx, El) -> El>;

/// Rich option entry for [`crate::AutoComplete`].
#[derive(Clone)]
pub struct AutoCompleteOption {
    pub value: String,
    pub label: Option<String>,
    pub custom_label: Option<Slot>,
    pub link_prefix: Option<String>,
    pub link_text: Option<String>,
    pub right_icon: Option<IconSource>,
    pub right_text: Option<String>,
    pub disabled: bool,
}

impl AutoCompleteOption {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: None,
            custom_label: None,
            link_prefix: None,
            link_text: None,
            right_icon: None,
            right_text: None,
            disabled: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn label_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.custom_label = Some(slot.into());
        self
    }

    pub fn link_label(mut self, prefix: impl Into<String>, link: impl Into<String>) -> Self {
        self.link_prefix = Some(prefix.into());
        self.link_text = Some(link.into());
        self
    }

    pub fn right_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.right_icon = Some(icon.into());
        self
    }

    pub fn right_text(mut self, txt: impl Into<String>) -> Self {
        self.right_text = Some(txt.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl From<String> for AutoCompleteOption {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for AutoCompleteOption {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

/// Option group category for [`crate::AutoComplete`].
#[derive(Clone)]
pub struct AutoCompleteGroup {
    pub title: String,
    pub extra_link: Option<String>,
    pub options: Vec<AutoCompleteOption>,
}

impl AutoCompleteGroup {
    pub fn new(title: impl Into<String>, options: Vec<AutoCompleteOption>) -> Self {
        Self { title: title.into(), extra_link: None, options }
    }

    pub fn extra_link(mut self, link: impl Into<String>) -> Self {
        self.extra_link = Some(link.into());
        self
    }
}

/// Popup width behavior matching Ant Design `popupMatchSelectWidth` (`boolean | number`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum PopupMatchWidth {
    #[default]
    MatchTrigger,
    MinTrigger,
    Fixed(f32),
}

/// Component state snapshot passed to [`crate::AutoComplete::styles_fn`].
#[derive(Clone, Copy, Debug)]
pub struct AutoCompleteStyleInfo {
    pub variant: Variant,
    pub size: ComponentSize,
    pub open: bool,
    pub disabled: bool,
}

/// Semantic style overrides matching Ant Design v6 `AutoCompleteProps['styles']`.
#[derive(Clone, Debug, Default)]
pub struct AutoCompleteStyles {
    pub root_radius: Option<f32>,
    pub popup_border_width: Option<f32>,
    pub popup_border_color: Option<Color>,
    pub popup_list_bg: Option<Color>,
    pub popup_item_color: Option<Color>,
    pub group_title_color: Option<Color>,
    pub group_title_bold: bool,
    pub option_indent_left: Option<f32>,
}

impl AutoCompleteStyles {
    pub fn root_radius(mut self, r: f32) -> Self {
        self.root_radius = Some(r);
        self
    }
    pub fn popup_border(mut self, width: f32, color: Color) -> Self {
        self.popup_border_width = Some(width);
        self.popup_border_color = Some(color);
        self
    }
    pub fn popup_list_bg(mut self, bg: Color) -> Self {
        self.popup_list_bg = Some(bg);
        self
    }
    pub fn popup_item_color(mut self, color: Color) -> Self {
        self.popup_item_color = Some(color);
        self
    }
    pub fn group_title_color(mut self, color: Color) -> Self {
        self.group_title_color = Some(color);
        self
    }
    pub fn group_title_bold(mut self, bold: bool) -> Self {
        self.group_title_bold = bold;
        self
    }
    pub fn option_indent_left(mut self, px: f32) -> Self {
        self.option_indent_left = Some(px);
        self
    }
}

#[derive(Clone, Debug)]
pub(crate) enum AutoCompleteInputKind {
    SingleLine,
    TextArea { height: f32 },
    Search { enter_button: Option<Option<String>> },
}

#[derive(Clone, Debug, Default)]
pub(crate) struct AutoUiState {
    pub(crate) open: bool,
    pub(crate) initialized_default_open: bool,
    pub(crate) focused: bool,
    pub(crate) active_idx: Option<usize>,
    pub(crate) edit: Option<TextEdit>,
    pub(crate) box_rect: Option<[f32; 4]>,
}

pub(crate) enum FilteredEntry {
    GroupHeader { title: String, extra_link: Option<String> },
    Option { idx: usize, option: AutoCompleteOption, grouped: bool },
}

pub(crate) type OptionsGen = Rc<dyn Fn(&str) -> Vec<AutoCompleteOption>>;
pub(crate) type GroupsGen = Rc<dyn Fn(&str) -> Vec<AutoCompleteGroup>>;

/// Applies keyboard edits to an uncontrolled [`TextEdit`] using the shared `input` engine.
pub(crate) fn apply_uncontrolled_edit_key(
    cur: &mut TextEdit,
    ev: &KeyEvent,
    multiline: bool,
) -> (bool, bool) {
    apply_uncontrolled_text_key_diff(cur, ev, multiline, None)
}

fn option_matches(opt: &AutoCompleteOption, raw: &str, lower: &str, case_sensitive: bool) -> bool {
    if raw.is_empty() {
        return true;
    }
    let matches_str = |s: &str| {
        if case_sensitive {
            s.contains(raw)
        } else {
            s.to_ascii_lowercase().contains(lower)
        }
    };
    matches_str(&opt.value) || opt.label.as_deref().is_some_and(matches_str)
}

pub(crate) fn resolve_entries(
    query: &str,
    options: Vec<AutoCompleteOption>,
    groups: Vec<AutoCompleteGroup>,
    options_fn: Option<&OptionsGen>,
    groups_fn: Option<&GroupsGen>,
    filter_option: Option<bool>,
    case_sensitive: bool,
) -> (Vec<FilteredEntry>, Vec<AutoCompleteOption>) {
    let is_dynamic = groups_fn.is_some() || options_fn.is_some();
    let should_filter = filter_option.unwrap_or(!is_dynamic);
    let raw = query.trim();
    let lower = raw.to_ascii_lowercase();

    let resolved_groups = groups_fn.map(|f| f(query)).unwrap_or(groups);
    let mut entries = Vec::new();
    let mut flat = Vec::new();
    if !resolved_groups.is_empty() {
        for g in resolved_groups {
            let matched: Vec<AutoCompleteOption> = g
                .options
                .into_iter()
                .filter(|o| !should_filter || option_matches(o, raw, &lower, case_sensitive))
                .collect();
            if !matched.is_empty() {
                entries.push(FilteredEntry::GroupHeader { title: g.title, extra_link: g.extra_link });
                for opt in matched {
                    let idx = flat.len();
                    flat.push(opt.clone());
                    entries.push(FilteredEntry::Option { idx, option: opt, grouped: true });
                }
            }
        }
        return (entries, flat);
    }

    let resolved_opts = options_fn.map(|f| f(query)).unwrap_or(options);
    for opt in resolved_opts {
        if !should_filter || option_matches(&opt, raw, &lower, case_sensitive) {
            let idx = flat.len();
            flat.push(opt.clone());
            entries.push(FilteredEntry::Option { idx, option: opt, grouped: false });
        }
    }
    (entries, flat)
}

pub(crate) fn first_enabled_idx(opts: &[AutoCompleteOption]) -> Option<usize> {
    opts.iter().position(|o| !o.disabled)
}

pub(crate) fn last_enabled_idx(opts: &[AutoCompleteOption]) -> Option<usize> {
    opts.iter().rposition(|o| !o.disabled)
}

pub(crate) fn step_enabled_idx(
    opts: &[AutoCompleteOption],
    cur: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let len = opts.len();
    if len == 0 || opts.iter().all(|o| o.disabled) {
        return None;
    }
    let start = match cur {
        Some(i) if i < len => i,
        _ => return if delta >= 0 { first_enabled_idx(opts) } else { last_enabled_idx(opts) },
    };
    for step in 1..=len {
        let next = if delta >= 0 {
            (start + step) % len
        } else {
            (start + len - (step % len)) % len
        };
        if !opts[next].disabled {
            return Some(next);
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_search_button(
    cx: &UiCtx,
    key: &str,
    h: f32,
    r: f32,
    size: ComponentSize,
    enter_button: Option<&Option<String>>,
    disabled: bool,
    on_press: Option<rune::TxHandler>,
) -> El {
    let theme = cx.theme();
    let mut btn = row()
        .key(format!("{key}/search-btn"))
        .role("button")
        .label(cx.locale().common.search.clone())
        .h(h)
        .center()
        .gap(6.0)
        .corners([0.0, r, r, 0.0])
        .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer })
        .focusable(false)
        .preserve_focus_on_press(true);
    match enter_button {
        Some(Some(lbl)) => {
            let fill = if disabled { theme.color_bg_container_disabled } else { theme.primary.base };
            let fg = if disabled { theme.color_text_disabled } else { theme.components.button_primary_color };
            btn = btn.px(if size == ComponentSize::Small { 7.0 } else { 15.0 }).fill(fill);
            if !disabled {
                btn = btn.hover_fill(theme.primary.hover).press_fill(theme.primary.active);
            }
            btn = btn.child(text(lbl.clone()).font(theme.size_font(size)).color(fg));
        }
        Some(None) => {
            let fill = if disabled { theme.color_bg_container_disabled } else { theme.primary.base };
            let fg = if disabled { theme.color_text_disabled } else { theme.components.button_primary_color };
            btn = btn.w(h).fill(fill);
            if !disabled {
                btn = btn.hover_fill(theme.primary.hover).press_fill(theme.primary.active);
            }
            btn = btn.child(AntIcon::new(&crate::icons::SEARCH).size(15.0).color(fg).build(cx));
        }
        None => {
            let icon_c = if disabled { theme.color_text_disabled } else { theme.color_text_secondary };
            btn = btn
                .w(h)
                .fill(if disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                .border_sides([1.0, 1.0, 1.0, 0.0], theme.color_border)
                .border_layout();
            if !disabled {
                btn = btn
                    .hover_group_pointer()
                    .hover_border(theme.primary.hover)
                    .press_border(theme.primary.active);
            }
            btn = btn.child(
                AntIcon::new(&crate::icons::SEARCH)
                    .size(15.0)
                    .color(icon_c)
                    .group_color(if disabled { icon_c } else { theme.primary.hover })
                    .build(cx),
            );
        }
    }
    if !disabled && let Some(h_press) = on_press {
        btn = btn.on_press(h_press);
    }
    btn
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_option_row(
    cx: &UiCtx,
    ac_key: &str,
    idx: usize,
    opt: AutoCompleteOption,
    grouped: bool,
    highlighted: bool,
    styles: &AutoCompleteStyles,
    parts: &PartModifiers<AutoCompletePart>,
    emit_select: StrHandler,
    close_handler: rune::TxHandler,
) -> El {
    let theme = cx.theme();
    let display = opt.label.clone().unwrap_or_else(|| opt.value.clone());
    let flat_display = display.replace(['\r', '\n'], " ");
    let left_pad = styles.option_indent_left.unwrap_or(if grouped { 24.0 } else { 12.0 });
    let bg = if opt.disabled {
        Color::TRANSPARENT
    } else if highlighted {
        theme.color_fill_tertiary
    } else {
        Color::TRANSPARENT
    };
    let item_fg = if opt.disabled {
        theme.color_text_disabled
    } else {
        styles.popup_item_color.unwrap_or(theme.color_text)
    };
    let font = theme.font_base();

    let left_node = if let Some(slot) = opt.custom_label {
        rune::el()
            .grow(1.0)
            .min_w(0.0)
            .child(slot.render_styled(cx, font, item_fg))
    } else if let (Some(prefix), Some(link)) = (opt.link_prefix, opt.link_text) {
        let flat_prefix = prefix.replace(['\r', '\n'], " ");
        let flat_link = link.replace(['\r', '\n'], " ");
        let link_c = theme.seed.color_link.unwrap_or(theme.primary.base);
        let full = format!("{flat_prefix}{flat_link}");
        text(full.clone())
            .spans(vec![Span {
                start: flat_prefix.len() as u32,
                end: full.len() as u32,
                color: Some(link_c),
                ..Default::default()
            }])
            .truncate()
            .grow(1.0)
            .min_w(0.0)
            .font(font)
            .color(item_fg)
    } else {
        text(flat_display)
            .truncate()
            .grow(1.0)
            .min_w(0.0)
            .font(font)
            .color(item_fg)
    };

    let mut content = row().w_full().min_w(0.0).clip_x().center_y().justify_between().gap(8.0).child(left_node);
    if opt.right_icon.is_some() || opt.right_text.is_some() {
        let mut right_box = row().center_y().gap(4.0).shrink_by(0.0);
        let right_c = if opt.disabled { theme.color_text_disabled } else { theme.color_text_secondary };
        if let Some(ic) = opt.right_icon {
            right_box = right_box.child(AntIcon::new(ic).size(12.0).color(right_c).build(cx));
        }
        if let Some(rt) = opt.right_text {
            right_box = right_box.child(text(rt).font(theme.font_sm()).color(right_c));
        }
        content = content.child(right_box);
    }

    let mut opt_row = row()
        .key(format!("{ac_key}/opt-{idx}"))
        .role("option")
        .label(display)
        .a11y_selected(false)
        .disabled(opt.disabled)
        .w_full()
        .h(theme.control_height)
        .pl(left_pad)
        .pr(12.0)
        .clip_x()
        .center_y()
        .radius(theme.border_radius_sm)
        .fill(bg)
        .cursor(if opt.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
        .focusable(false)
        .preserve_focus_on_press(true)
        .child(content);

    if !opt.disabled {
        let k_hov = ac_key.to_owned();
        let store_hov = cx.store().clone();
        let scope_hov = cx.scope().to_owned();
        opt_row = opt_row.on_hover_change_any(move |hovered, tx| {
            let mut changed = false;
            store_hov.update(&scope_hov, &k_hov, AutoUiState::default, |st| {
                if hovered {
                    if st.active_idx != Some(idx) {
                        st.active_idx = Some(idx);
                        changed = true;
                    }
                } else if st.active_idx == Some(idx) {
                    st.active_idx = None;
                    changed = true;
                }
            });
            if !changed {
                tx.live_only();
            }
        });
        let val = opt.value;
        opt_row = opt_row.on_press(TxHandler::from_erased(move |mut s, tx| {
            emit_select(s.reborrow(), &val, tx);
            close_handler.call(s, tx);
        }));
    }
    parts.apply_part(AutoCompletePart::OptionRow, opt_row, theme)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_popup(
    cx: &UiCtx,
    ac_key: &str,
    anchor_key: &str,
    width: Option<f32>,
    placement: Placement,
    popup_match_select_width: PopupMatchWidth,
    active_idx: Option<usize>,
    entries: Vec<FilteredEntry>,
    has_matches: bool,
    not_found_content: Option<String>,
    resolved_styles: &AutoCompleteStyles,
    popup_render: Option<AutoCompletePopupRender>,
    parts: &PartModifiers<AutoCompletePart>,
    emit_select: StrHandler,
    close_handler: TxHandler,
) -> El {
    let theme = cx.theme();
    let k_any = ac_key.to_owned();
    let cl_any = close_handler.clone();
    let store_any = cx.store().clone();
    let scope_any = cx.scope().to_owned();
    let mut popup = popup_frame_placed(
        cx,
        format!("{ac_key}/popup"),
        anchor_key.to_owned(),
        placement,
        None,
        Some(close_handler.clone()),
    )
    .gap(0.0)
    .hit()
    .preserve_focus_on_press(true)
    .on_press(TxHandler::any(|tx: &mut Tx| tx.live_only()))
    .focus_return(ac_key.to_owned())
    .on_any_press_handler(AnyPressHandler::from_erased(move |s, _btn, ev, tx| {
        let in_popup = ev.x >= 0.0 && ev.y >= 0.0 && ev.x <= ev.w && ev.y <= ev.h;
        let in_box = store_any
            .get::<AutoUiState>(&scope_any, &k_any)
            .and_then(|st| st.box_rect)
            .is_some_and(|[x, y, w, h]| {
                ev.window_x >= x && ev.window_x <= x + w && ev.window_y >= y && ev.window_y <= y + h
            });
        if !in_popup && !in_box {
            cl_any.call(s, tx);
        } else {
            tx.live_only();
        }
    }));

    popup = match popup_match_select_width {
        PopupMatchWidth::MatchTrigger => popup.w(measured_or_width(cx, anchor_key, width)),
        PopupMatchWidth::MinTrigger => popup,
        PopupMatchWidth::Fixed(w) => popup.min_w(0.0).w(w),
    };
    if let (Some(bw), Some(bc)) = (resolved_styles.popup_border_width, resolved_styles.popup_border_color) {
        popup = popup.border(bw, bc);
    }
    if let Some(bg) = resolved_styles.popup_list_bg {
        popup = popup.fill(bg);
    }

    let mut list = col().w_full().max_h(256.0).scroll(ScrollSpec { stick_bottom: false }).gap(0.0);
    if !has_matches {
        if let Some(nf) = not_found_content {
            let empty_el = row().w_full().h(theme.control_height).px(12.0).center_y().child(
                text(nf).font(theme.font_base()).color(theme.color_text_tertiary),
            );
            list = list.child(parts.apply_part(AutoCompletePart::Empty, empty_el, theme));
        }
    } else {
        for entry in entries {
            match entry {
                FilteredEntry::GroupHeader { title, extra_link } => {
                    let hdr_c = resolved_styles.group_title_color.unwrap_or(theme.color_text_secondary);
                    let hdr_font = if resolved_styles.group_title_bold { theme.font_strong() } else { theme.font_sm() };
                    let mut hdr = row().w_full().h(32.0).px(12.0).center_y().justify_between()
                        .child(text(title).font(hdr_font).color(hdr_c));
                    if let Some(link) = extra_link {
                        hdr = hdr.child(text(link).font(theme.font_sm()).color(theme.seed.color_link.unwrap_or(theme.primary.base)));
                    }
                    list = list.child(parts.apply_part(AutoCompletePart::GroupHeader, hdr, theme));
                }
                FilteredEntry::Option { idx, option, grouped } => {
                    list = list.child(render_option_row(
                        cx,
                        ac_key,
                        idx,
                        option,
                        grouped,
                        active_idx == Some(idx),
                        resolved_styles,
                        parts,
                        emit_select.clone(),
                        close_handler.clone(),
                    ));
                }
            }
        }
    }
    let body = if let Some(render_p) = popup_render { render_p(cx, list) } else { list };
    parts.apply_part(AutoCompletePart::Popup, popup.child(body), theme)
}
