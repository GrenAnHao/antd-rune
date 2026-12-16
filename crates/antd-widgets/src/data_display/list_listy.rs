//! Ant Design `List` (horizontal/vertical/responsive grid, drag-sorting with `HOLDER_ICON` &
//! Escape rollback, infinite load-more, virtualization, loading, pagination, `ListPart`) and
//! `Listy` (v6.7 virtualized list with horizontal scroll, sticky groups, drag-sort, `ListyPart`)
//! (`Data Display`).

#[path = "list_sortable.rs"]
pub mod list_sortable;
#[path = "listy.rs"]
pub mod listy;

pub use list_sortable::{
    ListGrid, ListItem, ListLayout, ListPaginationAlign, ListPaginationPosition, ListPart,
    ListReorderHandler, ListyGroupSpec, ListyPart, array_move,
};
pub use listy::Listy;

use std::rc::Rc;

use rune::{El, GrowthSpec, Live, ScrollSpec, StateAccess, Tx, col, el, row, text};

use list_sortable::{
    ListDragState, ListOrderState, align_pager_row, attach_drag_sort_gesture, build_drag_handle,
    render_actions_row, render_drop_bar,
};

use crate::context::UiCtx;
use crate::data_display::collapse_desc::Empty;
use crate::feedback::Spin;
use crate::navigation::pagination::{PageChangeHandler, Pagination};
use crate::primitives::{PartModifiers, Slot};
use crate::theme::AntTheme;
use crate::types::ComponentSize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ListPageState(usize);

#[derive(Clone)]
struct ListBodyRect(Live<[f32; 4]>);

impl Default for ListBodyRect {
    fn default() -> Self {
        Self(Live::new([0.0; 4]))
    }
}

type ListLoadMoreAttacher = Box<dyn FnOnce(El) -> El>;

/// Ant Design `List` with header, footer, bordered mode, split lines, vertical layout, responsive
/// `grid`, drag-sorting (`sortable` / `drag_handle`), `scroll_height` + `on_load_more`,
/// `virtual_height`, loading, pagination, and `PartModifiers<ListPart>`.
pub struct List {
    key: Option<String>,
    header: Option<El>,
    footer: Option<El>,
    bordered: bool,
    split: bool,
    loading: bool,
    layout: ListLayout,
    size: ComponentSize,
    grid: Option<ListGrid>,
    sortable: bool,
    drag_handle: bool,
    row_pitch: f32,
    grid_row_pitch: f32,
    on_reorder: Option<ListReorderHandler>,
    scroll_height: Option<f32>,
    virtual_item_height: Option<f32>,
    has_more: bool,
    loading_more: bool,
    end_message: Option<Slot>,
    load_more_node: Option<El>,
    on_load_more: Option<ListLoadMoreAttacher>,
    pagination: Option<(usize, usize, usize)>,
    pagination_pos: ListPaginationPosition,
    pagination_align: ListPaginationAlign,
    on_page_change: Option<PageChangeHandler>,
    items: Vec<ListItem>,
    parts: PartModifiers<ListPart>,
}

impl List {
    pub fn new(items: Vec<ListItem>) -> Self {
        Self {
            key: None,
            header: None,
            footer: None,
            bordered: false,
            split: true,
            loading: false,
            layout: ListLayout::Horizontal,
            size: ComponentSize::Middle,
            grid: None,
            sortable: false,
            drag_handle: false,
            row_pitch: 56.0,
            grid_row_pitch: 128.0,
            on_reorder: None,
            scroll_height: None,
            virtual_item_height: None,
            has_more: false,
            loading_more: false,
            end_message: None,
            load_more_node: None,
            on_load_more: None,
            pagination: None,
            pagination_pos: ListPaginationPosition::Bottom,
            pagination_align: ListPaginationAlign::End,
            on_page_change: None,
            items,
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn header(mut self, hdr: El) -> Self {
        self.header = Some(hdr);
        self
    }

    pub fn footer(mut self, ftr: El) -> Self {
        self.footer = Some(ftr);
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn split(mut self, split: bool) -> Self {
        self.split = split;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn item_layout(mut self, layout: ListLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = size;
        self
    }

    /// Configures responsive multi-column card grid (`list/demo/grid.tsx`, `responsive.tsx`).
    pub fn grid(mut self, grid: ListGrid) -> Self {
        self.grid = Some(grid);
        self
    }

    /// Enables drag-and-drop reordering with `Escape` rollback (`list/demo/drag-sorting.tsx`).
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Restricts drag initiation to a `HolderOutlined` drag handle (`list/demo/drag-sorting-handler.tsx`).
    pub fn drag_handle(mut self, handle_only: bool) -> Self {
        self.drag_handle = handle_only;
        if handle_only {
            self.sortable = true;
        }
        self
    }

    pub fn row_pitch(mut self, pitch: f32) -> Self {
        self.row_pitch = pitch.max(24.0);
        self
    }

    pub fn grid_row_pitch(mut self, pitch: f32) -> Self {
        self.grid_row_pitch = pitch.max(48.0);
        self
    }

    pub fn on_reorder<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(move |s: StateAccess<'_>, from, to, tx| {
            f(s.downcast::<S>(), from, to, tx);
        }));
        self
    }

    pub fn on_reorder_raw(mut self, handler: ListReorderHandler) -> Self {
        self.on_reorder = Some(handler);
        self
    }

    /// Wraps the list body in a vertical scroll viewport of `height` points (`list/demo/infinite-load.tsx`).
    pub fn scroll_height(mut self, height: f32) -> Self {
        self.scroll_height = Some(height.max(60.0));
        self
    }

    /// Windows list rows via `El::virtualize(row_height)` inside a `viewport_height` scroll viewport.
    pub fn virtual_height(mut self, viewport_height: f32, row_height: f32) -> Self {
        self.scroll_height = Some(viewport_height.max(60.0));
        self.virtual_item_height = Some(row_height.max(20.0));
        self
    }

    pub fn has_more(mut self, more: bool) -> Self {
        self.has_more = more;
        self
    }

    pub fn loading_more(mut self, loading: bool) -> Self {
        self.loading_more = loading;
        self
    }

    pub fn end_message(mut self, msg: impl Into<Slot>) -> Self {
        self.end_message = Some(msg.into());
        self
    }

    pub fn load_more_node(mut self, node: El) -> Self {
        self.load_more_node = Some(node);
        self
    }

    /// Callback invoked when the scroll viewport reaches its bottom (`has_more` must be `true`).
    pub fn on_load_more<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_load_more = Some(Box::new(move |el_in: El| {
            el_in.on_at_bottom_if::<S>(move |s, at| {
                if at {
                    f(s);
                    true
                } else {
                    false
                }
            })
        }));
        self
    }

    /// Inline bottom pagination (`(current, page_size, total)`). Slices items automatically if `items.len() > page_size`.
    pub fn pagination(mut self, current: usize, page_size: usize, total: usize) -> Self {
        self.pagination = Some((current.max(1), page_size.max(1), total));
        self
    }

    pub fn pagination_position(mut self, pos: ListPaginationPosition) -> Self {
        self.pagination_pos = pos;
        self
    }

    pub fn pagination_align(mut self, align: ListPaginationAlign) -> Self {
        self.pagination_align = align;
        self
    }

    pub fn on_page_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_page_change = Some(Rc::new(move |s: StateAccess<'_>, p, tx| {
            f(s.downcast::<S>(), p, tx);
        }));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<ListPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    pub fn map_part(mut self, part: ListPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let (px, py) = match (self.bordered, self.size) {
            (_, ComponentSize::Small) => (16.0, 8.0),
            (false, ComponentSize::Middle) => (0.0, 12.0),
            (true, ComponentSize::Middle) => (24.0, 12.0),
            (_, ComponentSize::Large) => (24.0, 16.0),
        };
        let sel_tint = theme.primary.base.alpha(0.22);
        let list_key = self.key.clone().unwrap_or_else(|| "list".into());
        let order_key = format!("{list_key}/order");
        let drag_key = format!("{list_key}/drag");
        let rect_key = format!("{list_key}/body-rect");

        let total_items = self.items.len();
        let controlled_reorder = self.on_reorder.is_some();
        let mut items = self.items;
        if self.sortable && !controlled_reorder && total_items > 1 {
            let order = store
                .get::<ListOrderState>(scope, &order_key)
                .map_or_else(|| (0..total_items).collect(), |st| st.effective(total_items));
            if order.iter().enumerate().any(|(i, &orig)| i != orig) {
                let mut slots: Vec<Option<ListItem>> = items.into_iter().map(Some).collect();
                items = order
                    .into_iter()
                    .filter_map(|orig| slots.get_mut(orig).and_then(Option::take))
                    .collect();
            }
        }

        let effective_page = self.pagination.map(|(cur, ps, total)| {
            let p = if self.on_page_change.is_some() {
                cur
            } else {
                store
                    .get::<ListPageState>(scope, &list_key)
                    .map_or(cur, |st| st.0)
            };
            (p.max(1), ps, total)
        });

        let visible_items: Vec<ListItem> = if let Some((cur, ps, _)) = effective_page {
            if items.len() > ps {
                let start = (cur - 1).saturating_mul(ps);
                items.into_iter().skip(start).take(ps).collect()
            } else {
                items
            }
        } else {
            items
        };

        let drag_preview = if self.sortable {
            store.get::<ListDragState>(scope, &drag_key).unwrap_or_default()
        } else {
            ListDragState::default()
        };

        let count = visible_items.len();
        let cols = self
            .grid
            .map_or(1, |g| g.resolve_columns(theme.screens()));
        let body_rect_holder = store.get_or_insert_with(scope, &rect_key, ListBodyRect::default);
        let measured_w = body_rect_holder.0.get()[2];
        let col_pitch = if cols > 1 {
            if measured_w > 40.0 {
                measured_w / cols as f32
            } else {
                220.0
            }
        } else {
            200.0
        };
        let row_pitch = if cols > 1 {
            self.grid_row_pitch
        } else {
            self.row_pitch
        };

        let user_reorder = self.on_reorder.clone();
        let (st_mv, sc_mv, ok_mv) = (store.clone(), scope.to_owned(), order_key);
        let page_offset = effective_page.map_or(0, |(c, ps, _)| (c - 1).saturating_mul(ps));
        let emit_reorder: Rc<dyn Fn(StateAccess<'_>, usize, usize, &mut Tx)> =
            Rc::new(move |s, from, to, tx| {
                let abs_from = from + page_offset;
                let abs_to = to + page_offset;
                if let Some(cb) = &user_reorder {
                    cb(s, abs_from, abs_to, tx);
                } else if total_items > 1 {
                    let _ = st_mv.update::<ListOrderState>(
                        &sc_mv,
                        &ok_mv,
                        ListOrderState::default,
                        |st| {
                            if st.len != total_items || st.order.len() != total_items {
                                st.len = total_items;
                                st.order = (0..total_items).collect();
                            }
                            array_move(&mut st.order, abs_from, abs_to);
                        },
                    );
                }
            });

        let mut root = col()
            .w_full()
            .selection_group(true)
            .fill(if self.grid.is_some() && !self.bordered {
                theme.color_bg_layout.alpha(0.0)
            } else {
                theme.color_bg_container
            });
        if self.pagination.is_none()
            && let Some(key) = &self.key
        {
            root = root.key(key.clone());
        }
        if self.bordered {
            root = root
                .radius(theme.border_radius_lg)
                .clip_rounded(theme.border_radius_lg)
                .border(1.0, theme.color_border);
        }
        if let Some(hdr) = self.header {
            let mut hdr_el = el().w_full().px(px).py(py).child(hdr);
            if self.split {
                hdr_el = hdr_el.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
            }
            hdr_el = self.parts.apply_part(ListPart::Header, hdr_el, theme);
            root = root.child(hdr_el);
        }

        let mut body = col().w_full().drawn_rect_into(&body_rect_holder.0);
        if visible_items.is_empty() {
            body = body.child(
                el().w_full()
                    .padding(theme.padding)
                    .center()
                    .child(Empty::new().simple(true).build(cx)),
            );
        } else if let Some(grid_cfg) = self.grid {
            let gutter = grid_cfg.gutter;
            let mut item_cards: Vec<El> = Vec::with_capacity(count);
            for (idx, item) in visible_items.into_iter().enumerate() {
                let is_dragging = drag_preview.dragging == Some(idx);
                let is_target = drag_preview.target == Some(idx) && !is_dragging;
                let border_c = if is_dragging || is_target {
                    theme.primary.base
                } else {
                    theme.color_border_secondary
                };
                let title_str = item.title.search_text().unwrap_or("").trim().to_owned();
                let mut card = col()
                    .w_full()
                    .fill(theme.color_bg_container)
                    .radius(theme.border_radius_lg)
                    .border(if is_dragging || is_target { 1.5 } else { 1.0 }, border_c);
                if let Some(ref ik) = item.item_key {
                    card = card.key(format!("{list_key}/card-{ik}"));
                } else {
                    card = card.key(format!("{list_key}/card-{idx}"));
                }
                let maybe_handle = if self.sortable && self.drag_handle {
                    Some(self.parts.apply_part(
                        ListPart::DragHandle,
                        build_drag_handle(
                            cx,
                            format!("{list_key}/drag-{idx}"),
                            theme,
                            store,
                            scope,
                            &drag_key,
                            idx,
                            count,
                            cols,
                            col_pitch,
                            row_pitch,
                            emit_reorder.clone(),
                        ),
                        theme,
                    ))
                } else {
                    None
                };

                let show_hdr =
                    !title_str.is_empty() || maybe_handle.is_some() || item.extra.is_some();
                if show_hdr {
                    let mut hdr = row()
                        .w_full()
                        .px(24.0)
                        .py(16.0)
                        .gap(8.0)
                        .center_y()
                        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
                    if let Some(h) = maybe_handle {
                        hdr = hdr.child(h);
                    }
                    let title_el = match item.title {
                        Slot::Text(s) => text(s)
                            .font(theme.font_lg_strong())
                            .color(theme.color_text)
                            .selectable(true)
                            .selection_color(sel_tint)
                            .truncate(),
                        Slot::Custom { render, .. } => render(cx),
                    };
                    hdr = hdr.child(el().grow(1.0).min_w(0.0).child(title_el));
                    if let Some(ex) = item.extra {
                        hdr = hdr.child(ex);
                    }
                    card = card.child(hdr);
                }

                let mut body_col = col().w_full().padding(24.0).gap(8.0);
                if let Some(av) = item.avatar {
                    body_col = body_col.child(av);
                }
                if let Some(desc) = item.description {
                    let desc_el = match desc {
                        Slot::Text(s) => text(s)
                            .font(theme.font_base())
                            .color(theme.color_text_tertiary)
                            .wrap(),
                        Slot::Custom { render, .. } => render(cx),
                    };
                    body_col = body_col.child(desc_el);
                }
                if let Some(content) = item.content {
                    body_col = body_col.child(content);
                }
                if !item.actions.is_empty() {
                    body_col = body_col.child(render_actions_row(item.actions, theme));
                }
                card = card.child(body_col);
                if self.sortable && !self.drag_handle {
                    card = attach_drag_sort_gesture(
                        card,
                        store,
                        scope,
                        &drag_key,
                        idx,
                        count,
                        cols,
                        col_pitch,
                        row_pitch,
                        emit_reorder.clone(),
                    );
                }
                let card = self.parts.apply_part(ListPart::GridCard, card, theme);
                item_cards.push(card);
            }
            let mut grid_rows = col().w_full().gap(gutter);
            for chunk in item_cards.chunks(cols) {
                let missing = cols - chunk.len();
                let mut g_row = row().w_full().gap(gutter).items_start();
                for c in chunk {
                    g_row = g_row.child(el().grow(1.0).flex_basis(0.0).min_w(0.0).child(c.clone()));
                }
                for _ in 0..missing {
                    g_row = g_row.child(el().grow(1.0).flex_basis(0.0).min_w(0.0));
                }
                grid_rows = grid_rows.child(g_row);
            }
            body = body.child(grid_rows);
        } else {
            let mut list_rows: Vec<El> = Vec::with_capacity(count);
            for (idx, item) in visible_items.into_iter().enumerate() {
                let is_dragging = drag_preview.dragging == Some(idx);
                let is_target = drag_preview.target == Some(idx) && !is_dragging;
                let title_el = match item.title {
                    Slot::Text(s) => text(s)
                        .font(theme.font_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                    Slot::Custom { render, .. } => render(cx),
                };
                let mut meta_text = col().grow(1.0).min_w(0.0).gap(4.0).child(title_el);
                if let Some(desc) = item.description {
                    let desc_el = match desc {
                        Slot::Text(s) => text(s)
                            .font(theme.font_base())
                            .color(theme.color_text_tertiary)
                            .selectable(true)
                            .selection_color(sel_tint)
                            .wrap(),
                        Slot::Custom { render, .. } => render(cx),
                    };
                    meta_text = meta_text.child(desc_el);
                }
                let drag_handle = if self.sortable && self.drag_handle {
                    Some(self.parts.apply_part(
                        ListPart::DragHandle,
                        build_drag_handle(
                            cx,
                            format!("{list_key}/drag-{idx}"),
                            theme,
                            store,
                            scope,
                            &drag_key,
                            idx,
                            count,
                            1,
                            col_pitch,
                            row_pitch,
                            emit_reorder.clone(),
                        ),
                        theme,
                    ))
                } else {
                    None
                };
                let meta_row = row()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(16.0)
                    .items_start()
                    .children(drag_handle)
                    .children(item.avatar)
                    .child(meta_text);

                let mut r = if self.layout == ListLayout::Vertical {
                    let mut main_col = col().grow(1.0).min_w(0.0).gap(12.0).child(meta_row);
                    if let Some(b) = item.content {
                        main_col = main_col.child(b);
                    }
                    if !item.actions.is_empty() {
                        main_col = main_col.child(render_actions_row(item.actions, theme));
                    }
                    let mut vrow = row()
                        .w_full()
                        .px(px)
                        .py(py + 4.0)
                        .gap(24.0)
                        .items_start()
                        .child(main_col);
                    if let Some(ex) = item.extra {
                        vrow = vrow.child(ex);
                    }
                    vrow
                } else {
                    let mut hrow = row()
                        .w_full()
                        .px(px)
                        .py(py)
                        .gap(16.0)
                        .center_y()
                        .child(meta_row);
                    if !item.actions.is_empty() {
                        hrow = hrow.child(render_actions_row(item.actions, theme));
                    }
                    if let Some(ex) = item.extra {
                        hrow = hrow.child(ex);
                    }
                    hrow
                };
                if let Some(ref ik) = item.item_key {
                    r = r.key(format!("{list_key}/item-{ik}"));
                } else {
                    r = r.key(format!("{list_key}/item-{idx}"));
                }
                if is_dragging {
                    r = r.fill(theme.primary.bg);
                }
                if self.split && idx + 1 < count {
                    r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
                }
                if self.sortable && !self.drag_handle {
                    r = attach_drag_sort_gesture(
                        r,
                        store,
                        scope,
                        &drag_key,
                        idx,
                        count,
                        1,
                        col_pitch,
                        row_pitch,
                        emit_reorder.clone(),
                    );
                }
                r = self.parts.apply_part(ListPart::Item, r, theme);
                if is_target {
                    r = col()
                        .w_full()
                        .child(render_drop_bar(format!("{list_key}/drop-{idx}"), theme))
                        .child(r);
                }
                list_rows.push(r);
            }
            if let Some(vh) = self.virtual_item_height {
                body = body.child(
                    col().key(format!("{list_key}/vrows"))
                        .w_full()
                        .growth(GrowthSpec::default())
                        .virtualize(vh)
                        .children(list_rows),
                );
            } else {
                body = body.children(list_rows);
            }
        }

        if let Some(lm) = self.load_more_node {
            body = body.child(self.parts.apply_part(ListPart::LoadMore, lm, theme));
        } else if self.loading_more {
            body = body.child(self.parts.apply_part(
                ListPart::LoadMore,
                row()
                    .w_full()
                    .py(12.0)
                    .center()
                    .child(Spin::new().key(format!("{list_key}/more-spin")).build(cx)),
                theme,
            ));
        } else if !self.has_more
            && let Some(end) = self.end_message
        {
            let msg_el = match end {
                Slot::Text(s) => row()
                    .w_full()
                    .py(12.0)
                    .gap(12.0)
                    .center_y()
                    .child(el().grow(1.0).h(1.0).fill(theme.color_split))
                    .child(text(s).font(theme.font_sm()).color(theme.color_text_tertiary))
                    .child(el().grow(1.0).h(1.0).fill(theme.color_split)),
                Slot::Custom { render, .. } => render(cx),
            };
            body = body.child(self.parts.apply_part(ListPart::LoadMore, msg_el, theme));
        }

        if let Some(sh) = self.scroll_height {
            let mut vp = body
                .key(format!("{list_key}/scroll"))
                .h(sh)
                .min_h(0.0)
                .scroll(ScrollSpec { stick_bottom: false });
            if let Some(attacher) = self.on_load_more
                && self.has_more
                && !self.loading
                && !self.loading_more
            {
                vp = attacher(vp);
            }
            body = vp;
        }
        body = self.parts.apply_part(ListPart::Body, body, theme);
        root = root.child(body);

        if let Some(ftr) = self.footer {
            let mut ftr_el = el().w_full().px(px).py(py).child(ftr);
            if self.split {
                ftr_el = ftr_el.border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split);
            }
            ftr_el = self.parts.apply_part(ListPart::Footer, ftr_el, theme);
            root = root.child(ftr_el);
        }

        if self.loading {
            root = root.child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .fill(theme.color_bg_container.alpha(0.65))
                    .center()
                    .child(Spin::new().key(format!("{list_key}/spin")).build(cx)),
            );
        }

        let Some((cur, ps, total)) = effective_page else {
            let root = self.parts.apply_part(ListPart::Root, root, theme);
            return self.parts.apply_root(root, theme);
        };

        let make_pager = |suffix: &str, pad_top: bool| {
            let mut pager = Pagination::new(format!("{list_key}/pager{suffix}"), cur, total)
                .page_size(ps)
                .size(self.size);
            if let Some(ref ph) = self.on_page_change {
                pager = pager.on_change_raw(ph.clone());
            } else {
                let (st, sc, lk) = (store.clone(), scope.to_owned(), list_key.clone());
                pager = pager.on_change_raw(Rc::new(move |_, p, _| {
                    st.set(&sc, &lk, ListPageState(p));
                }));
            }
            self.parts.apply_part(
                ListPart::Pagination,
                align_pager_row(pager.build(cx), self.pagination_align, pad_top),
                theme,
            )
        };
        let mut wrap = col().w_full();
        if matches!(self.pagination_pos, ListPaginationPosition::Top | ListPaginationPosition::Both) {
            wrap = wrap.child(make_pager("-top", false));
        }
        wrap = wrap.child(root);
        if matches!(self.pagination_pos, ListPaginationPosition::Bottom | ListPaginationPosition::Both) {
            wrap = wrap.child(make_pager("", true));
        }
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        let wrap = self.parts.apply_part(ListPart::Root, wrap, theme);
        self.parts.apply_root(wrap, theme)
    }
}
