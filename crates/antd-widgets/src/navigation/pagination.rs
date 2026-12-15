//! Ant Design v6 `Pagination` (`Navigation`).

use std::rc::Rc;

use rune::{Cursor, El, TextStyle, Tx, el, row, text};

#[path = "pagination_parts.rs"]
mod pagination_parts;
#[path = "pagination_select.rs"]
mod pagination_select;
#[path = "pagination_tokens.rs"]
mod pagination_tokens;

use pagination_parts::{
    PaginationUiState, build_quick_jumper, build_simple_pager, update_pagination_ui,
};
use pagination_select::build_size_changer;
use pagination_tokens::{PagerWindowCfg, append_pager_window};
pub use pagination_tokens::{ItemRenderFn, PageToken, PaginationPart, compute_page_tokens};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{PartModifiers, Slot};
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

/// Ant Design v6 `Pagination` supporting 1:1 ellipsis windowing, `align`, `simple` (including
/// `readOnly`), `show_total` / `show_total_fn` / lazy `cx.locale()` templates, `show_size_changer`
/// (`Select` dropdown + `totalBoundaryShowSizeChanger`), `show_quick_jumper`, `hide_on_single_page`,
/// `show_less_items`, `show_title`, `responsive`, custom `prev_next_text` / `custom_size_changer`,
/// and `WidgetStore`-backed uncontrolled fallback.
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
    show_total_locale: bool,
    show_total_range_locale: bool,
    show_quick_jumper: bool,
    show_quick_jumper_go: bool,
    quick_jumper_prefix: Option<String>,
    quick_jumper_suffix: Option<String>,
    quick_jumper_go_button: Option<String>,
    items_per_page_text: Option<String>,
    prev_text: Option<String>,
    next_text: Option<String>,
    prev_jump_label: Option<String>,
    next_jump_label: Option<String>,
    custom_size_changer: Option<El>,
    item_render: Option<ItemRenderFn>,
    show_total_slot: Option<Slot>,
    parts: PartModifiers<PaginationPart>,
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
            show_total_locale: false,
            show_total_range_locale: false,
            show_quick_jumper: false,
            show_quick_jumper_go: false,
            quick_jumper_prefix: None,
            quick_jumper_suffix: None,
            quick_jumper_go_button: None,
            items_per_page_text: None,
            prev_text: None,
            next_text: None,
            prev_jump_label: None,
            next_jump_label: None,
            custom_size_changer: None,
            item_render: None,
            show_total_slot: None,
            parts: PartModifiers::default(),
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

    /// Explicit total summary text or template (`{total}`, `{start}`, `{end}`) overriding locale.
    pub fn show_total(mut self, summary: impl Into<String>) -> Self {
        self.show_total = Some(summary.into());
        self
    }

    /// Formats `show_total` dynamically with `(total, (range_start, range_end))`.
    pub fn show_total_fn(mut self, f: impl Fn(usize, (usize, usize)) -> String + 'static) -> Self {
        self.show_total_fn = Some(Rc::new(f));
        self
    }

    /// Displays total item count formatted lazily from `cx.locale().pagination.total_template`.
    pub fn show_total_default(mut self, show: bool) -> Self {
        self.show_total_locale = show;
        self
    }

    /// Displays active item range and total count formatted lazily from `cx.locale().pagination.total_range_template`.
    pub fn show_total_range(mut self, show: bool) -> Self {
        self.show_total_range_locale = show;
        self
    }

    pub fn show_quick_jumper(mut self, show: bool) -> Self {
        self.show_quick_jumper = show;
        self
    }

    pub fn quick_jumper_label(
        mut self,
        prefix: impl Into<String>,
        suffix: impl Into<String>,
    ) -> Self {
        self.show_quick_jumper = true;
        self.quick_jumper_prefix = Some(prefix.into());
        self.quick_jumper_suffix = Some(suffix.into());
        self
    }

    /// Enables or disables the confirmation button beside the quick jumper input, resolving its
    /// default label lazily from `cx.locale().pagination.jump_to_confirm`.
    pub fn show_quick_jumper_go_button(mut self, show: bool) -> Self {
        self.show_quick_jumper = true;
        self.show_quick_jumper_go = show;
        self
    }

    /// Renders an explicit confirmation button (`goButton`) beside the quick jumper input.
    pub fn quick_jumper_go_button(mut self, label: impl Into<String>) -> Self {
        self.show_quick_jumper = true;
        self.show_quick_jumper_go = true;
        self.quick_jumper_go_button = Some(label.into());
        self
    }

    /// Overrides the unit suffix for `pageSize` Select options (defaults to `cx.locale().pagination.items_per_page`).
    pub fn items_per_page_text(mut self, suffix: impl Into<String>) -> Self {
        self.items_per_page_text = Some(suffix.into());
        self
    }

    /// Replaces `<` / `>` icons with text labels (matching Ant Design `itemRender` Previous/Next).
    pub fn prev_next_text(mut self, prev: impl Into<String>, next: impl Into<String>) -> Self {
        self.prev_text = Some(prev.into());
        self.next_text = Some(next.into());
        self
    }

    /// Overrides the accessible tooltip/label for `JumpPrev` and `JumpNext` (`prev_5` / `next_5`).
    pub fn jump_prev_next_label(
        mut self,
        prev_jump: impl Into<String>,
        next_jump: impl Into<String>,
    ) -> Self {
        self.prev_jump_label = Some(prev_jump.into());
        self.next_jump_label = Some(next_jump.into());
        self
    }

    /// Supplies a custom `sizeChanger` element (matching Ant Design v6.6.0 `components.sizeChanger`).
    pub fn custom_size_changer(mut self, el: El) -> Self {
        self.custom_size_changer = Some(el);
        self
    }

    /// Customizes rendered page / jump items (`itemRender(page, token, original_el, cx)`).
    pub fn item_render(
        mut self,
        f: impl Fn(usize, PageToken, El, &UiCtx) -> El + 'static,
    ) -> Self {
        self.item_render = Some(Rc::new(f));
        self
    }

    /// Custom [`Slot`] for rendering total item summary.
    pub fn show_total_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.show_total_slot = Some(slot.into());
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<PaginationPart>`].
    pub fn parts(mut self, parts: PartModifiers<PaginationPart>) -> Self {
        self.parts = parts;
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

    #[cfg(feature = "data-display")]
    pub(crate) fn on_change_raw(mut self, h: PageChangeHandler) -> Self {
        self.on_change = Some(h);
        self
    }

    /// Builds `Pagination` using `cx` for theme, lazy `cx.locale().pagination` copy, `cx.store()`,
    /// and `cx.push_popup(...)` overlays.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let pg_loc = &cx.locale().pagination;
        let store = cx.store();
        let scope = cx.scope();

        let page_controlled = self.on_change.is_some();
        let size_controlled = self.on_page_size_change.is_some();
        let ui_snap = store
            .get::<PaginationUiState>(scope, &self.key)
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
        let total_pages = if has_data {
            self.total.div_ceil(page_size).max(1)
        } else {
            1
        };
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

        let store_pg = store.clone();
        let scope_pg = scope.to_owned();
        let pg_key = self.key.clone();
        let user_on_change = self.on_change.clone();
        let emit_page: PageChangeHandler = Rc::new(move |s, next_p, tx| {
            if !page_controlled {
                update_pagination_ui(&store_pg, &scope_pg, &pg_key, current, page_size, |entry| {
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

        let range_start = if has_data {
            (current - 1) * page_size + 1
        } else {
            0
        };
        let range_end = (current * page_size).min(self.total);
        let total_summary = self
            .show_total_fn
            .as_ref()
            .map(|f| f(self.total, (range_start, range_end)))
            .or_else(|| {
                self.show_total.map(|tmpl| {
                    tmpl.replace("{start}", &range_start.to_string())
                        .replace("{end}", &range_end.to_string())
                        .replace("{total}", &self.total.to_string())
                })
            })
            .or_else(|| {
                self.show_total_range_locale
                    .then(|| pg_loc.format_total_range_pair(self.total, (range_start, range_end)))
            })
            .or_else(|| {
                self.show_total_locale
                    .then(|| pg_loc.format_total(self.total))
            });
        if let Some(total_slot) = self.show_total_slot {
            let total_fg = if self.disabled {
                theme.color_text_disabled
            } else {
                theme.color_text
            };
            bar = bar.child(self.parts.apply_part(
                PaginationPart::Total,
                total_slot.render_styled(cx, font, total_fg),
                theme,
            ));
        } else if let Some(summary) = total_summary {
            bar = bar.child(self.parts.apply_part(
                PaginationPart::Total,
                text(summary)
                    .font(font)
                    .color(if self.disabled {
                        theme.color_text_disabled
                    } else {
                        theme.color_text
                    })
                    .selectable(true),
                theme,
            ));
        }

        let prev_disabled = self.disabled || !has_data || current <= 1;
        let next_disabled = self.disabled || !has_data || current >= total_pages;
        let show_title = self.show_title;

        let make_nav_btn = |sub_key: &str,
                            glyph: &'static rune::Icon,
                            custom_lbl: Option<&str>,
                            target: usize,
                            dis: bool,
                            label: &str| {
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
                b.child(AntIcon::new(glyph).size(nav_icon_sz).color(fg).build(cx))
            };
            if !dis {
                let h = emit_page.clone();
                b = if is_link {
                    b.hover_group()
                } else {
                    b.hover_fill(theme.color_bg_text_hover)
                        .press_fill(theme.color_bg_text_active)
                };
                b = b
                    .cursor(Cursor::Pointer)
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .on_press(rune::TxHandler::from_erased(move |s, tx| h(s, target, tx)));
            } else {
                b = b.disabled(true).cursor(Cursor::NotAllowed);
            }
            b
        };

        let prev_a11y = self.prev_text.as_deref().unwrap_or(&pg_loc.prev_page);
        let next_a11y = self.next_text.as_deref().unwrap_or(&pg_loc.next_page);
        bar = bar.child(self.parts.apply_part(
            PaginationPart::PrevButton,
            make_nav_btn(
                "prev",
                &crate::icons::LEFT,
                self.prev_text.as_deref(),
                current.saturating_sub(1).max(1),
                prev_disabled,
                prev_a11y,
            ),
            theme,
        ));

        if self.simple {
            bar = bar.child(build_simple_pager(
                cx,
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
            ));
        } else {
            let win_cfg = PagerWindowCfg {
                key: &self.key,
                current,
                total_pages,
                has_data,
                disabled: self.disabled,
                show_less_items: self.show_less_items,
                show_title,
                scr_lg: scr.lg,
                item_sz,
                font,
                active_font,
                prev_jump_label: self.prev_jump_label.as_deref(),
                next_jump_label: self.next_jump_label.as_deref(),
                item_render: self.item_render.as_ref(),
                parts: &self.parts,
                emit_page: &emit_page,
            };
            bar = append_pager_window(bar, &win_cfg, cx);
        }

        bar = bar.child(self.parts.apply_part(
            PaginationPart::NextButton,
            make_nav_btn(
                "next",
                &crate::icons::RIGHT,
                self.next_text.as_deref(),
                (current + 1).min(total_pages),
                next_disabled,
                next_a11y,
            ),
            theme,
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
                        cx,
                        &self.key,
                        &ui_snap,
                        current,
                        page_size,
                        self.total,
                        &self.page_size_options,
                        self.items_per_page_text.as_deref(),
                        size,
                        item_sz,
                        self.disabled,
                        size_controlled,
                        page_controlled,
                        self.on_page_size_change.clone(),
                        self.on_change.clone(),
                    ),
                };
                options_row = options_row.child(self.parts.apply_part(
                    PaginationPart::SizeChanger,
                    changer_el,
                    theme,
                ));
            }
            if eff_quick_jumper {
                let prefix = self
                    .quick_jumper_prefix
                    .unwrap_or_else(|| pg_loc.jump_to.clone());
                let suffix = self
                    .quick_jumper_suffix
                    .unwrap_or_else(|| pg_loc.page.clone());
                let go_button = if self.show_quick_jumper_go || self.quick_jumper_go_button.is_some()
                {
                    Some(
                        self.quick_jumper_go_button
                            .unwrap_or_else(|| pg_loc.jump_to_confirm.clone()),
                    )
                } else {
                    None
                };
                options_row = options_row.child(self.parts.apply_part(
                    PaginationPart::QuickJumper,
                    build_quick_jumper(
                        cx,
                        &self.key,
                        &ui_snap,
                        current,
                        page_size,
                        self.total,
                        total_pages,
                        size,
                        item_sz,
                        item_gap,
                        prefix,
                        suffix,
                        go_button,
                        self.disabled,
                        emit_page,
                    ),
                    theme,
                ));
            }
            bar = bar.child(options_row);
        }

        let bar = self.parts.apply_part(PaginationPart::Root, bar, theme);
        self.parts.apply_root(bar, theme)
    }
}
