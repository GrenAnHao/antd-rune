//! Ant Design `Pagination` (`Navigation`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, KeyHandler, TextStyle, Tx, el, row, text};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Callback invoked when the page index changes: `(state, new_page_1_based, tx)`.
pub type PageChangeHandler = Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageToken {
    Page(usize),
    JumpPrev,
    JumpNext,
}

/// Computes Ant Design's classic pagination window (`1 ... p-2 p-1 [p] p+1 p+2 ... total`).
pub fn compute_page_tokens(current: usize, total_pages: usize) -> Vec<PageToken> {
    if total_pages <= 1 {
        return vec![PageToken::Page(1)];
    }
    if total_pages <= 7 {
        return (1..=total_pages).map(PageToken::Page).collect();
    }
    let current = current.clamp(1, total_pages);
    let mut out = vec![PageToken::Page(1)];
    let mut left = current.saturating_sub(2).max(2);
    let mut right = (current + 2).min(total_pages - 1);
    if current <= 4 {
        left = 2;
        right = 5;
    } else if current + 3 >= total_pages {
        left = total_pages - 4;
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

/// Ant Design `Pagination` supporting full ellipsis window, `simple` mode, `show_total`,
/// `show_quick_jumper`, and `Small`/`Middle`/`Large` sizes.
pub struct Pagination {
    key: String,
    current: usize,
    total: usize,
    page_size: usize,
    size: Option<ComponentSize>,
    simple: bool,
    disabled: bool,
    show_total: Option<String>,
    show_quick_jumper: bool,
    quick_jumper_prefix: String,
    quick_jumper_suffix: String,
    on_change: Option<PageChangeHandler>,
}

impl Pagination {
    pub fn new(key: impl Into<String>, current: usize, total: usize) -> Self {
        Self {
            key: key.into(),
            current: current.max(1),
            total,
            page_size: 10,
            size: None,
            simple: false,
            disabled: false,
            show_total: None,
            show_quick_jumper: false,
            quick_jumper_prefix: "Go to".into(),
            quick_jumper_suffix: String::new(),
            on_change: None,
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

    pub fn simple(mut self, simple: bool) -> Self {
        self.simple = simple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, p, tx| {
            f(s.downcast::<S>(), p, tx);
        }));
        self
    }

    pub(crate) fn on_change_raw(mut self, h: PageChangeHandler) -> Self {
        self.on_change = Some(h);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let total_pages = self.total.div_ceil(self.page_size).max(1);
        let current = self.current.clamp(1, total_pages);
        let size = self.size.unwrap_or(theme.component_size);

        // Official Ant Design v6: itemSize = controlHeight (32px), itemSizeSM = controlHeightSM (24px),
        // itemSizeLG = controlHeightLG (40px), adapting automatically in Compact mode.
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

        let mut bar = row()
            .key(self.key.clone())
            .role("navigation")
            .label("Pagination")
            .flex_wrap()
            .center_y()
            .gap(item_gap);

        if let Some(summary) = self.show_total {
            bar = bar.child(
                text(summary)
                    .font(font)
                    .color(if self.disabled {
                        theme.color_text_disabled
                    } else {
                        theme.color_text
                    })
                    .selectable(true)
                    .mr(theme.margin_xxs),
            );
        }

        let prev_disabled = self.disabled || current <= 1;
        let next_disabled = self.disabled || current >= total_pages;

        let make_nav_btn = |sub_key: &str, glyph: &'static rune::Icon, target: usize, dis: bool, label: &str| {
            let fg = if dis {
                theme.color_text_disabled
            } else {
                theme.color_text
            };
            let mut b = el()
                .key(format!("{}/{sub_key}", self.key))
                .role("button")
                .label(label.to_owned())
                .w(item_sz)
                .h(item_sz)
                .center()
                .radius(theme.border_radius)
                .focusable(!dis)
                .keyboard_focus_only()
                .child(AntIcon::new(glyph).size(nav_icon_sz).color(fg).build(theme));
            if !dis {
                b = b
                    .hover_fill(theme.color_bg_text_hover)
                    .press_fill(theme.color_bg_text_active)
                    .cursor(Cursor::Pointer)
                    .focus_ring(2.0, 1.0, theme.primary.border);
                if let Some(h) = self.on_change.clone() {
                    b = b.on_press(rune::TxHandler::from_erased(move |s, tx| h(s, target, tx)));
                }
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
                .fill(if self.disabled {
                    theme.color_bg_container_disabled
                } else {
                    theme.color_bg_container
                })
                .focusable(!self.disabled)
                .child(
                    text(format!("{current}")).font(font).color(if self.disabled {
                        theme.color_text_disabled
                    } else {
                        theme.color_text
                    }),
                );
            if !self.disabled {
                let fk = input_key.clone();
                box_el = box_el
                    .cursor(Cursor::Text)
                    .hover_border(theme.primary.hover)
                    .focus_border(theme.primary.base)
                    .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.20))
                    .on_press(rune::TxHandler::any(move |tx: &mut Tx| {
                        tx.focus(&fk, false);
                    }));
                if let Some(h) = self.on_change.clone() {
                    box_el = box_el.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                        if let Some(next_page) = apply_page_jump_key(current, total_pages, ev) {
                            h(s, next_page, tx);
                            true
                        } else {
                            false
                        }
                    }));
                }
            } else {
                box_el = box_el.disabled(true).cursor(Cursor::NotAllowed);
            }
            box_el
        };

        bar = bar.child(make_nav_btn(
            "prev",
            &crate::icons::LEFT,
            current.saturating_sub(1).max(1),
            prev_disabled,
            "Previous page",
        ));

        if self.simple {
            let box_w = if size == ComponentSize::Small { 40.0 } else { 50.0 };
            let slash_c = if self.disabled {
                theme.color_text_disabled
            } else {
                theme.color_text
            };
            bar = bar
                .child(make_page_input("simple-input", "Current page", box_w))
                .child(text("/").font(font).color(slash_c).mx(2.0))
                .child(text(format!("{total_pages}")).font(font).color(slash_c));
        } else {
            for token in compute_page_tokens(current, total_pages) {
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

                        let mut lbl = text(p.to_string())
                            .font(if active { active_font } else { font })
                            .color(fg);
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
                                .fill(if self.disabled {
                                    theme.color_bg_container_disabled
                                } else {
                                    theme.color_bg_container
                                })
                                .border(
                                    1.0,
                                    if self.disabled {
                                        theme.color_border
                                    } else {
                                        theme.primary.base
                                    },
                                )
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
                            cell = cell
                                .border(1.0, Color::TRANSPARENT)
                                .border_layout()
                                .hover_fill(theme.color_bg_text_hover)
                                .press_fill(theme.color_bg_text_active)
                                .cursor(Cursor::Pointer)
                                .focus_ring(2.0, 1.0, theme.primary.border);
                        } else {
                            cell = cell
                                .border(1.0, Color::TRANSPARENT)
                                .border_layout()
                                .disabled(true)
                                .cursor(Cursor::NotAllowed);
                        }

                        if !self.disabled && !active {
                            if let Some(h) = self.on_change.clone() {
                                cell = cell.on_press(rune::TxHandler::from_erased(move |s, tx| h(s, p, tx)));
                            }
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
                        let mut icon_b = AntIcon::new(&crate::icons::ELLIPSIS).size(14.0).color(
                            if self.disabled {
                                theme.color_text_disabled
                            } else {
                                theme.color_text_tertiary
                            },
                        );
                        if !self.disabled {
                            icon_b = icon_b.group_color(theme.primary.base);
                        }
                        let mut cell = el()
                            .key(format!(
                                "{}/{}",
                                self.key,
                                if is_prev { "jump-prev" } else { "jump-next" }
                            ))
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
                            cell = cell
                                .hover_group_pointer()
                                .hover_fill(theme.color_bg_text_hover)
                                .press_fill(theme.color_bg_text_active)
                                .cursor(Cursor::Pointer)
                                .focus_ring(2.0, 1.0, theme.primary.border);
                            if let Some(h) = self.on_change.clone() {
                                cell = cell.on_press(rune::TxHandler::from_erased(move |s, tx| h(s, target, tx)));
                            }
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
            (current + 1).min(total_pages),
            next_disabled,
            "Next page",
        ));

        if self.show_quick_jumper && !self.simple {
            let jumper_w = if size == ComponentSize::Small { 44.0 } else { 50.0 };
            let txt_c = if self.disabled {
                theme.color_text_disabled
            } else {
                theme.color_text
            };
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
