//! Ant Design v6 `Pagination` (`Navigation`).

use std::rc::Rc;

use rune::{Color, Curve, Cursor, Easing, El, TextStyle, Tx, el, row, text};

#[path = "pagination_parts.rs"]
mod pagination_parts;

pub use pagination_parts::clear_pagination_cache;
use pagination_parts::{
    PAGINATION_UI, build_quick_jumper, build_simple_pager, build_size_changer, ensure_ui_state,
};

use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Callback invoked when the page index changes: `(state, new_page_1_based, tx)`.
pub type PageChangeHandler = Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>;

/// Callback invoked when `page_size` changes: `(state, new_page, new_page_size, tx)`.
pub type PageSizeChangeHandler = Rc<dyn Fn(rune::StateAccess<'_>, usize, usize, &mut Tx)>;

/// Formatter invoked for `show_total`: `(total, (range_start, range_end)) -> String`.
pub type TotalRenderFn = Rc<dyn Fn(usize, (usize, usize)) -> String>;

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

/// Ant Design v6 `Pagination` supporting 1:1 ellipsis windowing, `align`, `simple` (including
/// `readOnly`), `show_total` / `show_total_fn`, `show_size_changer` (`Select` dropdown +
/// `totalBoundaryShowSizeChanger`), `show_quick_jumper`, `hide_on_single_page`, `show_less_items`,
/// `show_title`, `responsive`, custom `prev_next_text` / `custom_size_changer`, and uncontrolled fallback.
pub struct Pagination {
    key: String,
    current: usize,
    total: usize,
    page_size: usize,
    size: Option<ComponentSize>,
    align: PaginationAlign,
    simple: bool,
    simple_read_only: bool,
    disabled: bool,
    hide_on_single_page: bool,
    show_less_items: bool,
    show_title: bool,
    responsive: bool,
    show_size_changer: Option<bool>,
    total_boundary_show_size_changer: usize,
    page_size_options: Vec<usize>,
    show_total: Option<String>,
    show_total_fn: Option<TotalRenderFn>,
    show_quick_jumper: bool,
    quick_jumper_prefix: String,
    quick_jumper_suffix: String,
    quick_jumper_go_button: Option<String>,
    prev_text: Option<String>,
    next_text: Option<String>,
    custom_size_changer: Option<El>,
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
            simple_read_only: false,
            disabled: false,
            hide_on_single_page: false,
            show_less_items: false,
            show_title: true,
            responsive: false,
            show_size_changer: None,
            total_boundary_show_size_changer: 50,
            page_size_options: vec![10, 20, 50, 100],
            show_total: None,
            show_total_fn: None,
            show_quick_jumper: false,
            quick_jumper_prefix: "跳至".into(),
            quick_jumper_suffix: "页".into(),
            quick_jumper_go_button: None,
            prev_text: None,
            next_text: None,
            custom_size_changer: None,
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
        if !simple {
            self.simple_read_only = false;
        }
        self
    }

    /// Renders `simple` mode in read-only text style (`simple={{ readOnly: true }}`).
    pub fn simple_read_only(mut self, read_only: bool) -> Self {
        self.simple = true;
        self.simple_read_only = read_only;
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

    /// Controls whether native hover tooltip titles are attached to page items (default `true`).
    pub fn show_title(mut self, show: bool) -> Self {
        self.show_title = show;
        self
    }

    /// Automatically switches to `ComponentSize::Small` below `sm` (`< 576px`) when `size` is unset.
    pub fn responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Explicitly shows or hides the `pageSize` Select changer (defaults to `total > 50`).
    pub fn show_size_changer(mut self, show: bool) -> Self {
        self.show_size_changer = Some(show);
        self
    }

    /// Sets the `total` threshold above which `show_size_changer` automatically appears (default `50`).
    pub fn total_boundary_show_size_changer(mut self, boundary: usize) -> Self {
        self.total_boundary_show_size_changer = boundary;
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

    /// Formats `show_total` dynamically with `(total, (range_start, range_end))`.
    pub fn show_total_fn(mut self, f: impl Fn(usize, (usize, usize)) -> String + 'static) -> Self {
        self.show_total_fn = Some(Rc::new(f));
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

    /// Renders an explicit confirmation button (`goButton`) beside the quick jumper input.
    pub fn quick_jumper_go_button(mut self, label: impl Into<String>) -> Self {
        self.show_quick_jumper = true;
        self.quick_jumper_go_button = Some(label.into());
        self
    }

    /// Replaces `<` / `>` icons with text labels (matching Ant Design `itemRender` Previous/Next).
    pub fn prev_next_text(mut self, prev: impl Into<String>, next: impl Into<String>) -> Self {
        self.prev_text = Some(prev.into());
        self.next_text = Some(next.into());
        self
    }

    /// Supplies a custom `sizeChanger` element (matching Ant Design v6.6.0 `components.sizeChanger`).
    pub fn custom_size_changer(mut self, el: El) -> Self {
        self.custom_size_changer = Some(el);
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

    /// Builds `Pagination` using inline fallback mode for `show_size_changer` when no `OverlayLayer` is provided.
    pub fn build(self, theme: &AntTheme) -> El {
        self.build_inner(theme, None)
    }

    /// Builds `Pagination` with full `OverlayLayer` support so `show_size_changer` opens a real Ant Design `Select` dropdown.
    pub fn build_with_layer(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        self.build_inner(theme, Some(layer))
    }

    fn build_inner(self, theme: &AntTheme, layer: Option<&mut OverlayLayer>) -> El {
        let page_controlled = self.on_change.is_some();
        let size_controlled = self.on_page_size_change.is_some();
        let ui_snap = PAGINATION_UI
            .with(|m| m.borrow().get(&self.key).cloned())
            .unwrap_or_default();
        let page_size = if size_controlled {
            self.page_size
        } else if ui_snap.page_size > 0 {
            ui_snap.page_size
        } else {
            self.page_size
        }
        .max(1);
        let has_data = self.total > 0;
        let total_pages = if has_data { self.total.div_ceil(page_size).max(1) } else { 1 };
        if self.hide_on_single_page && self.total <= page_size {
            return el().key(self.key).w(0.0).h(0.0);
        }
        let current = if page_controlled {
            self.current
        } else if ui_snap.page > 0 {
            ui_snap.page
        } else {
            self.current
        }
        .clamp(1, total_pages);

        let scr = theme.screens();
        let size = match self.size {
            Some(s) => s,
            None if self.responsive && !scr.sm => ComponentSize::Small,
            None => theme.component_size,
        };
        let item_sz = theme.size_height(size);
        let item_gap = match size {
            ComponentSize::Small => theme.margin_xxs,
            ComponentSize::Middle => theme.margin_xs,
            ComponentSize::Large => theme.margin_sm,
        };
        let font = theme.font_base();
        let active_font = TextStyle::new(font.size, theme.font_weight_strong).lh(font.line_height);
        let nav_icon_sz = if size == ComponentSize::Small { 11.0 } else { 12.0 };

        let pg_key = self.key.clone();
        let user_on_change = self.on_change.clone();
        let emit_page: PageChangeHandler = Rc::new(move |s, next_p, tx| {
            if !page_controlled {
                PAGINATION_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let entry = ensure_ui_state(&mut map, &pg_key, current, page_size);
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

        let range_start = if has_data { (current - 1) * page_size + 1 } else { 0 };
        let range_end = (current * page_size).min(self.total);
        let total_summary = self
            .show_total_fn
            .as_ref()
            .map(|f| f(self.total, (range_start, range_end)))
            .or(self.show_total);
        if let Some(summary) = total_summary {
            bar = bar.child(
                text(summary)
                    .font(font)
                    .color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
                    .selectable(true),
            );
        }

        let prev_disabled = self.disabled || !has_data || current <= 1;
        let next_disabled = self.disabled || !has_data || current >= total_pages;
        let show_title = self.show_title;

        let make_nav_btn = |sub_key: &str, glyph: &'static rune::Icon, custom_lbl: Option<&str>, target: usize, dis: bool, label: &str| {
            let is_link = custom_lbl.is_some();
            let fg = if dis {
                theme.color_text_disabled
            } else if is_link {
                theme.link.base
            } else {
                theme.color_text
            };
            let mut b = el()
                .key(format!("{}/{sub_key}", self.key))
                .role("button")
                .label(label.to_owned())
                .min_w(item_sz)
                .h(item_sz)
                .center()
                .radius(theme.border_radius)
                .focusable(!dis)
                .keyboard_focus_only();
            if show_title {
                b = b.help(label.to_owned());
            }
            b = if let Some(txt) = custom_lbl {
                let mut t = text(txt.to_owned()).font(font).color(fg);
                if !dis {
                    t = t.group_color(theme.link.hover);
                }
                b.child(t)
            } else {
                b.child(AntIcon::new(glyph).size(nav_icon_sz).color(fg).build(theme))
            };
            if !dis {
                let h = emit_page.clone();
                b = if is_link { b.hover_group() } else { b.hover_fill(theme.color_bg_text_hover).press_fill(theme.color_bg_text_active) };
                b = b
                    .cursor(Cursor::Pointer)
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .on_press(rune::TxHandler::from_erased(move |s, tx| h(s, target, tx)));
            } else {
                b = b.disabled(true).cursor(Cursor::NotAllowed);
            }
            b
        };

        bar = bar.child(make_nav_btn(
            "prev",
            &crate::icons::LEFT,
            self.prev_text.as_deref(),
            current.saturating_sub(1).max(1),
            prev_disabled,
            "上一页",
        ));

        if self.simple {
            bar = bar.child(build_simple_pager(
                &self.key,
                &ui_snap,
                current,
                page_size,
                self.total,
                total_pages,
                size,
                item_sz,
                self.simple_read_only,
                self.disabled,
                emit_page.clone(),
                theme,
            ));
        } else if !has_data {
            let mut empty_cell = el()
                .key(format!("{}/page-1", self.key))
                .role("button")
                .label("页 1")
                .min_w(item_sz)
                .h(item_sz)
                .px(6.0)
                .center()
                .radius(theme.border_radius)
                .border(1.0, Color::TRANSPARENT)
                .border_layout()
                .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                .frame_motion(rune::Anim::INSTANT)
                .disabled(true)
                .cursor(Cursor::NotAllowed)
                .child(text("1").font(font).color(theme.color_text_disabled));
            if show_title {
                empty_cell = empty_cell.help("1");
            }
            bar = bar.child(empty_cell);
        } else {
            let jump_step = if self.show_less_items { 3 } else { 5 };
            let jump_anim: rune::Anim = if theme.motion {
                Curve::tween(0.2, Easing::EASE_IN_OUT).into()
            } else {
                rune::Anim::INSTANT
            };
            let entries = compute_page_window(current, total_pages, self.show_less_items);
            for entry in entries {
                match entry.token {
                    PageToken::Page(p) => {
                        if !scr.lg && (entry.after_jump_prev || entry.before_jump_next) && p != current {
                            continue;
                        }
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
                            .label(format!("页 {p}"))
                            .min_w(item_sz)
                            .h(item_sz)
                            .px(6.0)
                            .center()
                            .radius(theme.border_radius)
                            .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                            .frame_motion(rune::Anim::INSTANT)
                            .focusable(!self.disabled)
                            .keyboard_focus_only()
                            .child(lbl);
                        if show_title {
                            cell = cell.help(p.to_string());
                        }
                        if active {
                            cell = cell
                                .fill(if self.disabled { theme.color_fill } else { theme.color_bg_container })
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
                        let is_prev = entry.token == PageToken::JumpPrev;
                        let target = if is_prev {
                            current.saturating_sub(jump_step).max(1)
                        } else {
                            (current + jump_step).min(total_pages)
                        };
                        let jump_lbl = match (is_prev, self.show_less_items) {
                            (true, true) => "向前 3 页",
                            (true, false) => "向前 5 页",
                            (false, true) => "向后 3 页",
                            (false, false) => "向后 5 页",
                        };
                        let arrow_glyph = if is_prev {
                            &crate::icons::DOUBLE_LEFT
                        } else {
                            &crate::icons::DOUBLE_RIGHT
                        };
                        let sub = if is_prev { "jump-prev" } else { "jump-next" };
                        let mut ellipsis_el = el()
                            .key(format!("{}/{sub}/ellipsis", self.key))
                            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .center()
                            .child(
                                AntIcon::new(&crate::icons::ELLIPSIS)
                                    .size(16.0)
                                    .color(theme.color_text_disabled)
                                    .build(theme),
                            );
                        let mut arrow_el = el()
                            .key(format!("{}/{sub}/arrows", self.key))
                            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .center()
                            .child(
                                AntIcon::new(arrow_glyph)
                                    .size(12.0)
                                    .color(theme.primary.base)
                                    .build(theme),
                            );
                        if !self.disabled {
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
                            .key(format!("{}/{sub}", self.key))
                            .role("button")
                            .label(jump_lbl)
                            .w(item_sz)
                            .h(item_sz)
                            .center()
                            .radius(theme.border_radius)
                            .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                            .frame_motion(rune::Anim::INSTANT)
                            .focusable(!self.disabled)
                            .keyboard_focus_only()
                            .child(ellipsis_el)
                            .child(arrow_el);
                        if show_title {
                            cell = cell.help(jump_lbl);
                        }
                        if !self.disabled {
                            let h = emit_page.clone();
                            cell = cell
                                .hover_group()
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
            "下一页",
        ));

        let eff_size_changer = !self.simple
            && self
                .show_size_changer
                .unwrap_or(self.total > self.total_boundary_show_size_changer);
        let eff_quick_jumper = !self.simple && self.show_quick_jumper && self.total > page_size;
        if scr.sm && (eff_size_changer || eff_quick_jumper) {
            let opts_ml = if size == ComponentSize::Small {
                0.0
            } else {
                (theme.margin - item_gap).max(0.0)
            };
            let mut options_row = row()
                .center_y()
                .gap(theme.margin_xs)
                .ml(opts_ml)
                .transition_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                .frame_motion(rune::Anim::INSTANT);
            if eff_size_changer {
                let changer_el = match self.custom_size_changer {
                    Some(custom) => custom,
                    None => build_size_changer(
                        &self.key,
                        &ui_snap,
                        current,
                        page_size,
                        self.total,
                        &self.page_size_options,
                        size,
                        item_sz,
                        self.disabled,
                        size_controlled,
                        page_controlled,
                        self.on_page_size_change.clone(),
                        self.on_change.clone(),
                        theme,
                        layer,
                    ),
                };
                options_row = options_row.child(changer_el);
            }
            if eff_quick_jumper {
                options_row = options_row.child(build_quick_jumper(
                    &self.key,
                    &ui_snap,
                    current,
                    page_size,
                    self.total,
                    total_pages,
                    size,
                    item_sz,
                    item_gap,
                    self.quick_jumper_prefix,
                    self.quick_jumper_suffix,
                    self.quick_jumper_go_button,
                    self.disabled,
                    emit_page,
                    theme,
                ));
            }
            bar = bar.child(options_row);
        }

        bar
    }
}
