//! Ant Design `@rc-component/pagination` windowing tokens and page/ellipsis cell rendering.

use std::rc::Rc;

use rune::{Color, Cursor, Curve, Easing, El, TextStyle, el, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;

use super::PageChangeHandler;

/// Semantic part identifiers for `Pagination` styling overrides via `PartModifiers<PaginationPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaginationPart {
    Root,
    PrevButton,
    NextButton,
    PageItem,
    ActivePageItem,
    JumpPrev,
    JumpNext,
    Total,
    SizeChanger,
    QuickJumper,
}

/// Custom element wrapper/renderer for page/jump items (`Pagination::item_render`).
pub type ItemRenderFn = Rc<dyn Fn(usize, PageToken, El, &UiCtx) -> El>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageToken {
    Page(usize),
    JumpPrev,
    JumpNext,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PageWindowEntry {
    token: PageToken,
    after_jump_prev: bool,
    before_jump_next: bool,
}

/// Computes Ant Design's constant-width `@rc-component/pagination` window (`1 ••• 5 [6] 7 ••• 50`).
pub fn compute_page_tokens(current: usize, total_pages: usize) -> Vec<PageToken> {
    compute_page_window(current, total_pages, false)
        .into_iter()
        .map(|entry| entry.token)
        .collect()
}

fn compute_page_window(current: usize, total_pages: usize, less: bool) -> Vec<PageWindowEntry> {
    if total_pages <= 1 {
        return vec![PageWindowEntry {
            token: PageToken::Page(1),
            after_jump_prev: false,
            before_jump_next: false,
        }];
    }
    let buffer = if less { 1 } else { 2 };
    if total_pages <= 3 + buffer * 2 {
        return (1..=total_pages)
            .map(|p| PageWindowEntry {
                token: PageToken::Page(p),
                after_jump_prev: false,
                before_jump_next: false,
            })
            .collect();
    }

    let cur = current.clamp(1, total_pages);
    let mut left = cur.saturating_sub(buffer).max(1);
    let mut right = (cur + buffer).min(total_pages);
    if cur.saturating_sub(1) <= buffer {
        right = (1 + buffer * 2).min(total_pages);
    }
    if total_pages.saturating_sub(cur) <= buffer {
        left = total_pages.saturating_sub(buffer * 2).max(1);
    }

    let has_jump_prev = cur.saturating_sub(1) >= buffer * 2 && cur != 3;
    let has_jump_next =
        total_pages.saturating_sub(cur) >= buffer * 2 && cur != total_pages.saturating_sub(2);

    if !less && has_jump_prev && right != total_pages {
        left += 1;
    }
    if !less && has_jump_next && left != 1 {
        right -= 1;
    }

    let mut out = Vec::new();
    if left > 1 {
        out.push(PageWindowEntry {
            token: PageToken::Page(1),
            after_jump_prev: false,
            before_jump_next: false,
        });
    }
    if has_jump_prev {
        out.push(PageWindowEntry {
            token: PageToken::JumpPrev,
            after_jump_prev: false,
            before_jump_next: false,
        });
    }
    for p in left..=right {
        out.push(PageWindowEntry {
            token: PageToken::Page(p),
            after_jump_prev: has_jump_prev && p == left,
            before_jump_next: has_jump_next && p == right,
        });
    }
    if has_jump_next {
        out.push(PageWindowEntry {
            token: PageToken::JumpNext,
            after_jump_prev: false,
            before_jump_next: false,
        });
    }
    if right < total_pages {
        out.push(PageWindowEntry {
            token: PageToken::Page(total_pages),
            after_jump_prev: false,
            before_jump_next: false,
        });
    }
    out
}

pub(super) struct PagerWindowCfg<'a> {
    pub key: &'a str,
    pub current: usize,
    pub total_pages: usize,
    pub has_data: bool,
    pub disabled: bool,
    pub show_less_items: bool,
    pub show_title: bool,
    pub scr_lg: bool,
    pub item_sz: f32,
    pub font: TextStyle,
    pub active_font: TextStyle,
    pub prev_jump_label: Option<&'a str>,
    pub next_jump_label: Option<&'a str>,
    pub item_render: Option<&'a ItemRenderFn>,
    pub parts: &'a PartModifiers<PaginationPart>,
    pub emit_page: &'a PageChangeHandler,
}

pub(super) fn append_pager_window(mut bar: El, cfg: &PagerWindowCfg<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let pg_loc = &cx.locale().pagination;

    if !cfg.has_data {
        let mut empty_cell = el()
            .key(format!("{}/page-1", cfg.key))
            .role("button")
            .label(pg_loc.format_page(1))
            .min_w(cfg.item_sz)
            .h(cfg.item_sz)
            .px(6.0)
            .center()
            .radius(theme.border_radius)
            .border(1.0, Color::TRANSPARENT)
            .border_layout()
            .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
            .frame_motion(rune::Anim::INSTANT)
            .disabled(true)
            .cursor(Cursor::NotAllowed)
            .child(text("1").font(cfg.font).color(theme.color_text_disabled));
        if cfg.show_title {
            empty_cell = empty_cell.help("1");
        }
        return bar.child(empty_cell);
    }

    let jump_step = if cfg.show_less_items { 3 } else { 5 };
    let jump_anim: rune::Anim = if theme.motion {
        Curve::tween(0.2, Easing::EASE_IN_OUT).into()
    } else {
        rune::Anim::INSTANT
    };
    let entries = compute_page_window(cfg.current, cfg.total_pages, cfg.show_less_items);
    for entry in entries {
        match entry.token {
            PageToken::Page(p) => {
                if !cfg.scr_lg
                    && (entry.after_jump_prev || entry.before_jump_next)
                    && p != cfg.current
                {
                    continue;
                }
                let active = p == cfg.current;
                let fg = if cfg.disabled {
                    theme.color_text_disabled
                } else if active {
                    theme.primary.base
                } else {
                    theme.color_text
                };
                let mut lbl = text(p.to_string())
                    .font(if active { cfg.active_font } else { cfg.font })
                    .color(fg);
                if active && !cfg.disabled {
                    lbl = lbl.group_color(theme.primary.hover);
                }
                let mut cell = el()
                    .key(format!("{}/page-{p}", cfg.key))
                    .role("button")
                    .label(pg_loc.format_page(p))
                    .min_w(cfg.item_sz)
                    .h(cfg.item_sz)
                    .px(6.0)
                    .center()
                    .radius(theme.border_radius)
                    .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                    .frame_motion(rune::Anim::INSTANT)
                    .focusable(!cfg.disabled)
                    .keyboard_focus_only()
                    .child(lbl);
                if cfg.show_title {
                    cell = cell.help(p.to_string());
                }
                if active {
                    cell = cell
                        .fill(if cfg.disabled {
                            theme.color_fill
                        } else {
                            theme.color_bg_container
                        })
                        .border(
                            1.0,
                            if cfg.disabled {
                                theme.color_border
                            } else {
                                theme.primary.base
                            },
                        )
                        .border_layout();
                    if !cfg.disabled {
                        cell = cell
                            .hover_group_pointer()
                            .hover_border(theme.primary.hover)
                            .cursor(Cursor::Pointer)
                            .focus_ring(2.0, 1.0, theme.primary.border);
                    } else {
                        cell = cell.disabled(true).cursor(Cursor::NotAllowed);
                    }
                } else if !cfg.disabled {
                    let h = cfg.emit_page.clone();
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
                if let Some(ir) = cfg.item_render {
                    cell = ir(p, PageToken::Page(p), cell, cx);
                }
                cell = cfg.parts.apply_part(
                    if active {
                        PaginationPart::ActivePageItem
                    } else {
                        PaginationPart::PageItem
                    },
                    cell,
                    theme,
                );
                bar = bar.child(cell);
            }
            PageToken::JumpPrev | PageToken::JumpNext => {
                let is_prev = entry.token == PageToken::JumpPrev;
                let target = if is_prev {
                    cfg.current.saturating_sub(jump_step).max(1)
                } else {
                    (cfg.current + jump_step).min(cfg.total_pages)
                };
                let jump_lbl = match (is_prev, cfg.show_less_items) {
                    (true, true) => cfg.prev_jump_label.unwrap_or(&pg_loc.prev_3),
                    (true, false) => cfg.prev_jump_label.unwrap_or(&pg_loc.prev_5),
                    (false, true) => cfg.next_jump_label.unwrap_or(&pg_loc.next_3),
                    (false, false) => cfg.next_jump_label.unwrap_or(&pg_loc.next_5),
                };
                let arrow_glyph = if is_prev {
                    &crate::icons::DOUBLE_LEFT
                } else {
                    &crate::icons::DOUBLE_RIGHT
                };
                let sub = if is_prev { "jump-prev" } else { "jump-next" };
                let mut ellipsis_el = el()
                    .key(format!("{}/{sub}/ellipsis", cfg.key))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .center()
                    .child(
                        AntIcon::new(&crate::icons::ELLIPSIS)
                            .size(16.0)
                            .color(theme.color_text_disabled)
                            .build(cx),
                    );
                let mut arrow_el = el()
                    .key(format!("{}/{sub}/arrows", cfg.key))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .center()
                    .child(
                        AntIcon::new(arrow_glyph)
                            .size(12.0)
                            .color(theme.primary.base)
                            .build(cx),
                    );
                if !cfg.disabled {
                    ellipsis_el = ellipsis_el
                        .group_opacity(1.0, 0.0)
                        .group_motion(jump_anim.clone(), jump_anim.clone());
                    arrow_el = arrow_el
                        .group_opacity(0.0, 1.0)
                        .group_motion(jump_anim.clone(), jump_anim.clone());
                } else {
                    arrow_el = arrow_el.opacity(0.0);
                }
                let mut cell = el()
                    .key(format!("{}/{sub}", cfg.key))
                    .role("button")
                    .label(jump_lbl.to_owned())
                    .w(cfg.item_sz)
                    .h(cfg.item_sz)
                    .center()
                    .radius(theme.border_radius)
                    .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                    .frame_motion(rune::Anim::INSTANT)
                    .focusable(!cfg.disabled)
                    .keyboard_focus_only()
                    .child(ellipsis_el)
                    .child(arrow_el);
                if cfg.show_title {
                    cell = cell.help(jump_lbl.to_owned());
                }
                if !cfg.disabled {
                    let h = cfg.emit_page.clone();
                    cell = cell
                        .hover_group()
                        .cursor(Cursor::Pointer)
                        .focus_ring(2.0, 1.0, theme.primary.border)
                        .on_press(rune::TxHandler::from_erased(move |s, tx| h(s, target, tx)));
                } else {
                    cell = cell.disabled(true).cursor(Cursor::NotAllowed);
                }
                if let Some(ir) = cfg.item_render {
                    cell = ir(target, entry.token, cell, cx);
                }
                cell = cfg.parts.apply_part(
                    if is_prev {
                        PaginationPart::JumpPrev
                    } else {
                        PaginationPart::JumpNext
                    },
                    cell,
                    theme,
                );
                bar = bar.child(cell);
            }
        }
    }
    bar
}
