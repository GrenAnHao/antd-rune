//! Ant Design `Pagination` (`Navigation`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, KeyHandler, TextStyle, Tx, el, row, text};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Callback invoked when the page index changes: `(state, new_page_1_based, tx)`.
pub type PageChangeHandler = Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>;

/// Callback invoked when `page_size` changes: `(state, new_page, new_page_size, tx)`.
pub type PageSizeChangeHandler = Rc<dyn Fn(rune::StateAccess<'_>, usize, usize, &mut Tx)>;

#[derive(Clone, Copy, Debug)]
struct PaginationUiState {
    page: usize,
    page_size: usize,
}

thread_local! {
    /// Uncontrolled page / page_size fallback when callbacks are omitted.
    static PAGINATION_UI: RefCell<HashMap<String, PaginationUiState>> = RefCell::new(HashMap::new());
}

/// Horizontal alignment of `Pagination` bar (Ant Design v5.19 `align`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaginationAlign {
    #[default]
    Start,
    Center,
    End,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageToken {
    Page(usize),
    JumpPrev,
    JumpNext,
}

/// Computes Ant Design's classic pagination window (`1 ... p-2 p-1 [p] p+1 p+2 ... total`).
pub fn compute_page_tokens(current: usize, total_pages: usize) -> Vec<PageToken> {
    compute_page_tokens_window(current, total_pages, false)
}

fn compute_page_tokens_window(current: usize, total_pages: usize, less: bool) -> Vec<PageToken> {
    if total_pages <= 1 {
        return vec![PageToken::Page(1)];
    }
    let threshold = if less { 5 } else { 7 };
    if total_pages <= threshold {
        return (1..=total_pages).map(PageToken::Page).collect();
    }
    let current = current.clamp(1, total_pages);
    let radius = if less { 1 } else { 2 };
    let mut out = vec![PageToken::Page(1)];
    let mut left = current.saturating_sub(radius).max(2);
    let mut right = (current + radius).min(total_pages - 1);
    let edge = radius + 2;
    if current <= edge {
        left = 2;
        right = (radius * 2 + 1).min(total_pages - 1);
    } else if current + edge - 1 >= total_pages {
        left = total_pages.saturating_sub(radius * 2).max(2);
        right = total_pages - 1;
    }
    if left > 2 {
        out.push(PageToken::JumpPrev);
    }
    for p in left..=right {
        out.push(PageToken::Page(p));
    }
    if right + 1 < total_pages {
        out.push(PageToken::JumpNext);
    }
    out.push(PageToken::Page(total_pages));
    out
}

fn apply_page_jump_key(current: usize, total_pages: usize, ev: &KeyEvent) -> Option<usize> {
    match &ev.key {
        Key::Up => Some((current + 1).min(total_pages)),
        Key::Down => Some(current.saturating_sub(1).max(1)),
        Key::Home => Some(1),
        Key::End => Some(total_pages),
        Key::Backspace | Key::Delete => Some((current / 10).max(1)),
        Key::Text(txt) if !ev.mods.ctrl && !ev.mods.cmd && !ev.mods.alt => {
            let mut val = current;
            let mut handled = false;
            for ch in txt.chars() {
                if let Some(d) = ch.to_digit(10) {
                    let appended = val.saturating_mul(10).saturating_add(d as usize);
                    val = if appended <= total_pages {
                        appended
                    } else {
                        (d as usize).clamp(1, total_pages)
                    };
                    handled = true;
                }
            }
            handled.then_some(val.clamp(1, total_pages))
        }
        _ => None,
    }
}

/// Ant Design `Pagination` supporting full ellipsis window, `align`, `simple`, `show_total`,
/// `show_size_changer`, `show_quick_jumper`, `hide_on_single_page`, `show_less_items`,
/// custom `prev_text`/`next_text`, and uncontrolled fallback.
pub struct Pagination {
    key: String,
    current: usize,
    total: usize,
    page_size: usize,
    size: Option<ComponentSize>,
    align: PaginationAlign,
    simple: bool,
    disabled: bool,
    hide_on_single_page: bool,
    show_less_items: bool,
    show_size_changer: bool,
    page_size_options: Vec<usize>,
    show_total: Option<String>,
    show_quick_jumper: bool,
    quick_jumper_prefix: String,
    quick_jumper_suffix: String,
    prev_text: Option<String>,
    next_text: Option<String>,
    on_change: Option<PageChangeHandler>,
    on_page_size_change: Option<PageSizeChangeHandler>,
}

impl Pagination {
    pub fn new(key: impl Into<String>, current: usize, total: usize) -> Self {
        Self {
            key: key.into(),
            current: current.max(1),
            total,
            page_size: 10,
            size: None,
            align: PaginationAlign::Start,
            simple: false,
            disabled: false,
            hide_on_single_page: false,
            show_less_items: false,
            show_size_changer: false,
            page_size_options: vec![10, 20, 50, 100],
            show_total: None,
            show_quick_jumper: false,
            quick_jumper_prefix: "Go to".into(),
            quick_jumper_suffix: String::new(),
            prev_text: None,
            next_text: None,
            on_change: None,
            on_page_size_change: None,
        }
    }

    pub fn page_size(mut self, size: usize) -> Self {
        self.page_size = size.max(1);
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Horizontal bar alignment (`Start` | `Center` | `End`, Ant Design v5.19).
    pub fn align(mut self, align: PaginationAlign) -> Self {
        self.align = align;
        self
    }

    pub fn simple(mut self, simple: bool) -> Self {
        self.simple = simple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn hide_on_single_page(mut self, hide: bool) -> Self {
        self.hide_on_single_page = hide;
        self
    }

    pub fn show_less_items(mut self, less: bool) -> Self {
        self.show_less_items = less;
        self
    }

    /// Displays an interactive `pageSize` changer cycling through `page_size_options`.
    pub fn show_size_changer(mut self, show: bool) -> Self {
        self.show_size_changer = show;
        self
    }

    pub fn page_size_options(mut self, options: Vec<usize>) -> Self {
        if !options.is_empty() {
            self.page_size_options = options.into_iter().map(|n| n.max(1)).collect();
        }
        self
    }

    pub fn show_total(mut self, summary: impl Into<String>) -> Self {
        self.show_total = Some(summary.into());
        self
    }

    pub fn show_quick_jumper(mut self, show: bool) -> Self {
        self.show_quick_jumper = show;
        self
    }

    pub fn quick_jumper_label(mut self, prefix: impl Into<String>, suffix: impl Into<String>) -> Self {
        self.show_quick_jumper = true;
        self.quick_jumper_prefix = prefix.into();
        self.quick_jumper_suffix = suffix.into();
        self
    }

    /// Replaces `<` / `>` icons with text labels (matching Ant Design `itemRender` Previous/Next).
    pub fn prev_next_text(mut self, prev: impl Into<String>, next: impl Into<String>) -> Self {
        self.prev_text = Some(prev.into());
        self.next_text = Some(next.into());
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, p, tx| {
            f(s.downcast::<S>(), p, tx);
        }));
        self
    }

    pub fn on_page_size_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_page_size_change = Some(Rc::new(move |s: rune::StateAccess<'_>, p, ps, tx| {
            f(s.downcast::<S>(), p, ps, tx);
        }));
        self
    }

    pub(crate) fn on_change_raw(mut self, h: PageChangeHandler) -> Self {
        self.on_change = Some(h);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let page_controlled = self.on_change.is_some();
        let size_controlled = self.on_page_size_change.is_some();
        let ui_snap = PAGINATION_UI.with(|m| m.borrow().get(&self.key).copied());
        let page_size = if size_controlled {
            self.page_size
        } else {
            ui_snap.map(|u| u.page_size).unwrap_or(self.page_size)
        }
        .max(1);
        let total_pages = self.total.div_ceil(page_size).max(1);
        if self.hide_on_single_page && total_pages <= 1 {
            return el().key(self.key).w(0.0).h(0.0);
        }
        let current = if page_controlled {
            self.current
        } else {
            ui_snap.map(|u| u.page).unwrap_or(self.current)
        }
        .clamp(1, total_pages);

        let size = self.size.unwrap_or(theme.component_size);
        let item_sz = theme.size_height(size);
        let item_gap = match size {
            ComponentSize::Small => theme.margin_xxs,
            ComponentSize::Middle => theme.margin_xs,
            ComponentSize::Large => theme.margin_sm,
        };
        let font = match size {
            ComponentSize::Small => theme.font_sm(),
            ComponentSize::Middle => theme.font_base(),
            ComponentSize::Large => theme.font_lg(),
        };
        let active_font = TextStyle::new(font.size, theme.font_weight_strong).lh(font.line_height);
        let nav_icon_sz = if size == ComponentSize::Small { 11.0 } else { 12.0 };

        let pg_key = self.key.clone();
        let user_on_change = self.on_change.clone();
        let emit_page: PageChangeHandler = Rc::new(move |s, next_p, tx| {
            if !page_controlled {
                PAGINATION_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let entry = map.entry(pg_key.clone()).or_insert(PaginationUiState {
                        page: current,
                        page_size,
                    });
                    entry.page = next_p;
                });
            }
            if let Some(h) = &user_on_change {
                h(s, next_p, tx);
            }
        });

        let mut bar = row()
            .key(self.key.clone())
            .role("navigation")
            .label("Pagination")
            .w_full()
            .flex_wrap()
            .center_y()
            .gap(item_gap);
        bar = match self.align {
            PaginationAlign::Start => bar.justify_start(),
            PaginationAlign::Center => bar.justify_center(),
            PaginationAlign::End => bar.justify_end(),
        };

        if let Some(summary) = self.show_total {
            bar = bar.child(
                text(summary)
                    .font(font)
                    .color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
                    .selectable(true)
                    .mr(theme.margin_xxs),
            );
        }

        let prev_disabled = self.disabled || current <= 1;
        let next_disabled = self.disabled || current >= total_pages;

        let make_nav_btn = |sub_key: &str, glyph: &'static rune::Icon, custom_lbl: Option<&str>, target: usize, dis: bool, label: &str| {
            let fg = if dis { theme.color_text_disabled } else { theme.color_text };
            let mut b = el()
                .key(format!("{}/{sub_key}", self.key))
                .role("button")
                .label(label.to_owned())
                .min_w(item_sz)
                .h(item_sz)
                .px(if custom_lbl.is_some() { 8.0 } else { 0.0 })
                .center()
                .radius(theme.border_radius)
                .focusable(!dis)
                .keyboard_focus_only();
            b = if let Some(txt) = custom_lbl {
                b.child(text(txt.to_owned()).font(font).color(fg))
            } else {
                b.child(AntIcon::new(glyph).size(nav_icon_sz).color(fg).build(theme))
            };
            if !dis {
                let h = emit_page.clone();
                b = b
                    .hover_fill(theme.color_bg_text_hover)
                    .press_fill(theme.color_bg_text_active)
                    .cursor(Cursor::Pointer)
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .on_press(rune::TxHandler::from_erased(move |s, tx| h(s, target, tx)));
            } else {
                b = b.disabled(true).cursor(Cursor::NotAllowed);
            }
            b
        };

        let make_page_input = |sub_key: &str, aria_label: &str, input_w: f32| {
            let input_key = format!("{}/{sub_key}", self.key);
            let mut box_el = el()
                .key(input_key.clone())
                .role("spinbutton")
                .label(aria_label.to_owned())
                .w(input_w)
                .h(item_sz)
                .px(6.0)
                .center()
                .radius(theme.border_radius)
                .border(1.0, theme.color_border)
                .border_layout()
                .fill(if self.disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                .focusable(!self.disabled)
                .child(text(format!("{current}")).font(font).color(if self.disabled {
                    theme.color_text_disabled
                } else {
                    theme.color_text
                }));
            if !self.disabled {
                let fk = input_key.clone();
                let h = emit_page.clone();
                box_el = box_el
                    .cursor(Cursor::Text)
                    .hover_border(theme.primary.hover)
                    .focus_border(theme.primary.base)
                    .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.20))
                    .on_press(rune::TxHandler::any(move |tx: &mut Tx| {
                        tx.focus(&fk, false);
                    }))
                    .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                        if let Some(next_page) = apply_page_jump_key(current, total_pages, ev) {
                            h(s, next_page, tx);
                            true
                        } else {
                            false
                        }
                    }));
            } else {
                box_el = box_el.disabled(true).cursor(Cursor::NotAllowed);
            }
            box_el
        };

        bar = bar.child(make_nav_btn(
            "prev",
            &crate::icons::LEFT,
            self.prev_text.as_deref(),
            current.saturating_sub(1).max(1),
            prev_disabled,
            "Previous page",
        ));

        if self.simple {
            let box_w = if size == ComponentSize::Small { 40.0 } else { 50.0 };
            let slash_c = if self.disabled { theme.color_text_disabled } else { theme.color_text };
            bar = bar
                .child(make_page_input("simple-input", "Current page", box_w))
                .child(text("/").font(font).color(slash_c).mx(2.0))
                .child(text(format!("{total_pages}")).font(font).color(slash_c));
        } else {
            for token in compute_page_tokens_window(current, total_pages, self.show_less_items) {
                match token {
                    PageToken::Page(p) => {
                        let active = p == current;
                        let fg = if self.disabled {
                            theme.color_text_disabled
                        } else if active {
                            theme.primary.base
                        } else {
                            theme.color_text
                        };
                        let mut lbl = text(p.to_string()).font(if active { active_font } else { font }).color(fg);
                        if active && !self.disabled {
                            lbl = lbl.group_color(theme.primary.hover);
                        }
                        let mut cell = el()
                            .key(format!("{}/page-{p}", self.key))
                            .role("button")
                            .label(format!("Page {p}"))
                            .min_w(item_sz)
                            .h(item_sz)
                            .px(6.0)
                            .center()
                            .radius(theme.border_radius)
                            .focusable(!self.disabled)
                            .keyboard_focus_only()
                            .child(lbl);

                        if active {
                            cell = cell
                                .fill(if self.disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                                .border(1.0, if self.disabled { theme.color_border } else { theme.primary.base })
                                .border_layout();
                            if !self.disabled {
                                cell = cell
                                    .hover_group_pointer()
                                    .hover_border(theme.primary.hover)
                                    .cursor(Cursor::Pointer)
                                    .focus_ring(2.0, 1.0, theme.primary.border);
                            } else {
                                cell = cell.disabled(true).cursor(Cursor::NotAllowed);
                            }
                        } else if !self.disabled {
                            let h = emit_page.clone();
                            cell = cell
                                .border(1.0, Color::TRANSPARENT)
                                .border_layout()
                                .hover_fill(theme.color_bg_text_hover)
                                .press_fill(theme.color_bg_text_active)
                                .cursor(Cursor::Pointer)
                                .focus_ring(2.0, 1.0, theme.primary.border)
                                .on_press(rune::TxHandler::from_erased(move |s, tx| h(s, p, tx)));
                        } else {
                            cell = cell
                                .border(1.0, Color::TRANSPARENT)
                                .border_layout()
                                .disabled(true)
                                .cursor(Cursor::NotAllowed);
                        }
                        bar = bar.child(cell);
                    }
                    PageToken::JumpPrev | PageToken::JumpNext => {
                        let is_prev = token == PageToken::JumpPrev;
                        let target = if is_prev {
                            current.saturating_sub(5).max(1)
                        } else {
                            (current + 5).min(total_pages)
                        };
                        let mut icon_b = AntIcon::new(&crate::icons::ELLIPSIS).size(14.0).color(if self.disabled {
                            theme.color_text_disabled
                        } else {
                            theme.color_text_tertiary
                        });
                        if !self.disabled {
                            icon_b = icon_b.group_color(theme.primary.base);
                        }
                        let mut cell = el()
                            .key(format!("{}/{}", self.key, if is_prev { "jump-prev" } else { "jump-next" }))
                            .role("button")
                            .label(if is_prev { "Previous 5 pages" } else { "Next 5 pages" })
                            .help(if is_prev { "Previous 5 pages" } else { "Next 5 pages" })
                            .w(item_sz)
                            .h(item_sz)
                            .center()
                            .radius(theme.border_radius)
                            .focusable(!self.disabled)
                            .keyboard_focus_only()
                            .child(icon_b.build(theme));
                        if !self.disabled {
                            let h = emit_page.clone();
                            cell = cell
                                .hover_group_pointer()
                                .hover_fill(theme.color_bg_text_hover)
                                .press_fill(theme.color_bg_text_active)
                                .cursor(Cursor::Pointer)
                                .focus_ring(2.0, 1.0, theme.primary.border)
                                .on_press(rune::TxHandler::from_erased(move |s, tx| h(s, target, tx)));
                        } else {
                            cell = cell.disabled(true).cursor(Cursor::NotAllowed);
                        }
                        bar = bar.child(cell);
                    }
                }
            }
        }

        bar = bar.child(make_nav_btn(
            "next",
            &crate::icons::RIGHT,
            self.next_text.as_deref(),
            (current + 1).min(total_pages),
            next_disabled,
            "Next page",
        ));

        if self.show_size_changer && !self.simple {
            let cur_idx = self.page_size_options.iter().position(|&x| x == page_size).unwrap_or(0);
            let next_size = self.page_size_options[(cur_idx + 1) % self.page_size_options.len()];
            let rec_page = (((current - 1) * page_size) / next_size + 1).clamp(1, self.total.div_ceil(next_size).max(1));
            let k_sz = self.key.clone();
            let sz_h = self.on_page_size_change.clone();
            let chg_h = self.on_change.clone();
            let mut sz_btn = row()
                .key(format!("{}/size-changer", self.key))
                .role("button")
                .label(format!("{page_size} 条/页，点击切换为 {next_size} 条/页"))
                .help("点击切换每页条数")
                .h(item_sz)
                .px(theme.padding_xs)
                .gap(4.0)
                .center_y()
                .radius(theme.border_radius)
                .border(1.0, theme.color_border)
                .border_layout()
                .fill(if self.disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                .focusable(!self.disabled)
                .keyboard_focus_only()
                .child(text(format!("{page_size} 条/页")).font(font).color(if self.disabled {
                    theme.color_text_disabled
                } else {
                    theme.color_text
                }))
                .child(AntIcon::new(&crate::icons::DOWN).size(10.0).color(theme.color_text_tertiary).build(theme));
            if !self.disabled {
                sz_btn = sz_btn
                    .hover_border(theme.primary.hover)
                    .cursor(Cursor::Pointer)
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                        if !size_controlled {
                            PAGINATION_UI.with(|m| {
                                m.borrow_mut().insert(
                                    k_sz.clone(),
                                    PaginationUiState { page: rec_page, page_size: next_size },
                                );
                            });
                        }
                        if let Some(h) = &sz_h {
                            h(s.reborrow(), rec_page, next_size, tx);
                        }
                        if let Some(h) = &chg_h {
                            h(s, rec_page, tx);
                        }
                    }));
            } else {
                sz_btn = sz_btn.disabled(true).cursor(Cursor::NotAllowed);
            }
            bar = bar.child(sz_btn);
        }

        if self.show_quick_jumper && !self.simple {
            let jumper_w = if size == ComponentSize::Small { 44.0 } else { 50.0 };
            let txt_c = if self.disabled { theme.color_text_disabled } else { theme.color_text };
            let mut jumper = row()
                .ml(theme.margin_xs)
                .gap(theme.margin_xs)
                .center_y()
                .child(text(self.quick_jumper_prefix).font(font).color(txt_c))
                .child(make_page_input("jumper-input", "Jump to page", jumper_w));
            if !self.quick_jumper_suffix.is_empty() {
                jumper = jumper.child(text(self.quick_jumper_suffix).font(font).color(txt_c));
            }
            bar = bar.child(jumper);
        }

        bar
    }
}
