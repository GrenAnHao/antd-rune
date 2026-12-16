//! Ant Design `Listy<S>` (v6.6+ virtualized list with `row_hoverable`, horizontal `scroll_width`,
//! `group` headers + `sticky`, drag-sorting with Escape rollback, `on_load_more` infinite scroll,
//! and `PartModifiers<ListyPart>`) (`Data Display`).

use std::borrow::Cow;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollPos, ScrollSpec, StateAccess, Tx, col, el, row, text};

use crate::data_display::collapse_desc::Empty;
use super::list_sortable::{
    ListDragState, ListOrderState, ListReorderHandler, ListScrollState, ListyGroupSpec, ListyPart,
    array_move, attach_drag_sort_gesture, build_drag_handle, render_drop_bar,
};
use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ListyStickyState {
    key: String,
    title: String,
}

type ListyLoadMoreAttacher = Box<dyn FnOnce(El) -> El>;

/// Ant Design v6 high-performance virtualized list (`Listy`) backed by `El::virtual_rows`.
pub struct Listy<S: 'static> {
    key: String,
    count: usize,
    row_height: f32,
    viewport_height: f32,
    scroll_width: Option<f32>,
    bordered: bool,
    split: bool,
    row_hoverable: bool,
    sticky: bool,
    draggable: bool,
    drag_handle: bool,
    header: Option<El>,
    footer: Option<El>,
    group: Option<ListyGroupSpec<S>>,
    on_reorder: Option<ListReorderHandler>,
    on_load_more: Option<ListyLoadMoreAttacher>,
    row_key: Box<dyn for<'a> Fn(&'a S, usize) -> Cow<'a, str>>,
    render_row: Box<dyn Fn(&S, usize) -> El>,
    parts: PartModifiers<ListyPart>,
}

impl<S: 'static> Listy<S> {
    pub fn new(
        key: impl Into<String>,
        count: usize,
        row_height: f32,
        viewport_height: f32,
        row_key: impl for<'a> Fn(&'a S, usize) -> Cow<'a, str> + 'static,
        render_row: impl Fn(&S, usize) -> El + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            count,
            row_height: row_height.max(16.0),
            viewport_height: viewport_height.max(40.0),
            scroll_width: None,
            bordered: false,
            split: true,
            row_hoverable: true,
            sticky: false,
            draggable: false,
            drag_handle: false,
            header: None,
            footer: None,
            group: None,
            on_reorder: None,
            on_load_more: None,
            row_key: Box::new(row_key),
            render_row: Box::new(render_row),
            parts: PartModifiers::new(),
        }
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Toggles 1px `colorSplit` bottom dividers between virtualized items (default `true`).
    pub fn split(mut self, split: bool) -> Self {
        self.split = split;
        self
    }

    /// Enables row hover highlight (`colorFillTertiary`, official v6.7.0 `rowHoverable`, default `true`).
    pub fn row_hoverable(mut self, hoverable: bool) -> Self {
        self.row_hoverable = hoverable;
        self
    }

    /// Sets horizontal scroll content width (`Listy.scrollWidth`, `listy/demo/horizontal.tsx`).
    pub fn scroll_width(mut self, width: f32) -> Self {
        self.scroll_width = Some(width.max(120.0));
        self
    }

    /// Groups items by `key_fn` and renders divider headers using `title_fn`.
    pub fn group(
        mut self,
        key_fn: impl Fn(&S, usize) -> String + 'static,
        title_fn: impl Fn(&str) -> String + 'static,
    ) -> Self {
        self.group = Some(ListyGroupSpec::new(key_fn, title_fn));
        self
    }

    /// Sticks the active group header at the top of the viewport while scrolling (`listy/demo/group.tsx`).
    pub fn sticky(mut self, sticky: bool) -> Self {
        self.sticky = sticky;
        self
    }

    /// Enables drag-and-drop row sorting with `Escape` rollback.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// Restricts drag initiation to a `HolderOutlined` drag handle at the start of each row.
    pub fn drag_handle(mut self, handle_only: bool) -> Self {
        self.drag_handle = handle_only;
        if handle_only {
            self.draggable = true;
        }
        self
    }

    pub fn on_reorder(mut self, f: impl Fn(&mut S, usize, usize, &mut Tx) + 'static) -> Self {
        self.on_reorder = Some(Rc::new(move |s: StateAccess<'_>, from, to, tx| {
            f(s.downcast::<S>(), from, to, tx);
        }));
        self
    }

    /// Fires once each time scrolling reaches the bottom of the viewport (`listy/demo/infinite.tsx`).
    pub fn on_scroll_end(mut self, f: impl Fn(&mut S) + 'static) -> Self {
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

    pub fn header(mut self, hdr: El) -> Self {
        self.header = Some(hdr);
        self
    }

    pub fn footer(mut self, ftr: El) -> Self {
        self.footer = Some(ftr);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<ListyPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    pub fn map_part(mut self, part: ListyPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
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
        let hover_bg = theme.color_fill_tertiary;
        let row_hoverable = self.row_hoverable;

        let order_key = format!("{}/order", self.key);
        let drag_key = format!("{}/drag", self.key);
        let sticky_key = format!("{}/sticky", self.key);
        let scroll_key = format!("{}/scroll", self.key);

        let controlled_reorder = self.on_reorder.is_some();
        let effective_order: Vec<usize> = if !self.draggable || controlled_reorder {
            (0..self.count).collect()
        } else {
            store
                .get::<ListOrderState>(scope, &order_key)
                .map_or_else(|| (0..self.count).collect(), |st| st.effective(self.count))
        };
        let drag_preview = if self.draggable {
            store.get::<ListDragState>(scope, &drag_key).unwrap_or_default()
        } else {
            ListDragState::default()
        };

        let mut vp = col()
            .w_full()
            .h(self.viewport_height)
            .min_h(0.0)
            .selection_group(true)
            .fill(theme.color_bg_container);
        if self.header.is_none() && self.footer.is_none() {
            vp = vp.key(self.key.clone());
        }

        if self.count == 0 {
            vp = vp.center().child(Empty::new().simple(true).build(cx));
        } else {
            let rk = Rc::new(self.row_key);
            let rr = Rc::new(self.render_row);
            let order_rk = effective_order.clone();
            let order_rr = effective_order.clone();
            let order_h = effective_order.clone();
            let order_vis = effective_order.clone();

            let count = self.count;
            let row_height = self.row_height;
            let scroll_width = self.scroll_width;
            let group_opt = self.group.clone();
            let draggable = self.draggable;
            let drag_handle = self.drag_handle;
            let user_reorder = self.on_reorder.clone();
            let init_order = effective_order.clone();
            let (st_mv, sc_mv, ok_mv) = (store.clone(), scope.to_owned(), order_key.clone());
            let emit_reorder: Rc<dyn Fn(StateAccess<'_>, usize, usize, &mut Tx)> =
                Rc::new(move |s, from, to, tx| {
                    if let Some(cb) = &user_reorder {
                        cb(s, from, to, tx);
                    } else {
                        let _ = st_mv.update::<ListOrderState>(
                            &sc_mv,
                            &ok_mv,
                            ListOrderState::default,
                            |st| {
                                if st.len != count || st.order.len() != count {
                                    st.len = count;
                                    st.order = init_order.clone();
                                }
                                array_move(&mut st.order, from, to);
                            },
                        );
                    }
                });

            let group_fill = crate::types::alpha_over(theme.color_fill_alter, theme.color_bg_container);
            let group_border = theme.color_split;
            let group_text_color = theme.color_text_tertiary;
            let group_font = theme.font_strong();
            let split_rows = self.split;
            let split_col = theme.color_split;
            let primary_tint = theme.primary.bg;
            let primary_color = theme.primary.base;
            let theme_snap = theme.clone();
            let cx_snap = cx.clone();
            let st_drag = store.clone();
            let sc_drag = scope.to_owned();
            let dk_drag = drag_key.clone();
            let lkey = self.key.clone();
            let group_part_mods = self.parts.clone();
            let row_part_mods = self.parts.clone();
            let group_h = group_opt.clone();

            let mut rows_col = col().key(format!("{}/rows", self.key)).w_full();
            if let Some(sw) = scroll_width {
                rows_col = rows_col.min_w(sw);
            }
            rows_col = rows_col.growth(GrowthSpec::default()).virtual_rows(
                count,
                row_height,
                move |s: &S, i| {
                    let eff = order_rk.get(i).copied().unwrap_or(i);
                    rk(s, eff)
                },
                move |s: &S, i| {
                    let eff = order_rr.get(i).copied().unwrap_or(i);
                    let mut row_el = rr(s, eff);
                    if let Some(sw) = scroll_width {
                        row_el = row_el.min_w(sw);
                    }
                    if row_hoverable {
                        row_el = row_el.hover_fill(hover_bg);
                    }
                    if split_rows {
                        row_el = row_el.border_sides([0.0, 0.0, 1.0, 0.0], split_col);
                    }
                    if draggable {
                        let is_dragging = drag_preview.dragging == Some(i);
                        let is_target = drag_preview.target == Some(i) && !is_dragging;
                        if drag_handle {
                            let handle = build_drag_handle(
                                &cx_snap,
                                format!("{lkey}/drag-h-{eff}"),
                                &theme_snap,
                                &st_drag,
                                &sc_drag,
                                &dk_drag,
                                i,
                                count,
                                1,
                                200.0,
                                row_height,
                                emit_reorder.clone(),
                            );
                            row_el = row()
                                .w_full()
                                .center_y()
                                .gap(6.0)
                                .child(handle)
                                .child(el().grow(1.0).min_w(0.0).child(row_el));
                        } else {
                            row_el = attach_drag_sort_gesture(
                                row_el,
                                &st_drag,
                                &sc_drag,
                                &dk_drag,
                                i,
                                count,
                                1,
                                200.0,
                                row_height,
                                emit_reorder.clone(),
                            );
                        }
                        if is_dragging {
                            row_el = row_el.fill(primary_tint);
                        }
                        if is_target {
                            row_el = col()
                                .w_full()
                                .child(render_drop_bar(format!("{lkey}/drop-{i}"), &theme_snap))
                                .child(row_el);
                        }
                    }
                    row_el = row_part_mods.apply_part(ListyPart::Row, row_el, &theme_snap);

                    if let Some(ref grp) = group_opt {
                        let gkey = (grp.key_fn)(s, eff);
                        let boundary = if i == 0 {
                            true
                        } else {
                            let prev_eff = order_rr.get(i - 1).copied().unwrap_or(i - 1);
                            (grp.key_fn)(s, prev_eff) != gkey
                        };
                        if boundary {
                            let gtitle = (grp.title_fn)(&gkey);
                            let mut gh = row()
                                .key(format!("{lkey}/grp-{i}"))
                                .w_full()
                                .h(38.0)
                                .px(16.0)
                                .center_y()
                                .fill(group_fill)
                                .border_sides([0.0, 0.0, 1.0, 0.0], group_border)
                                .child(text(gtitle).font(group_font).color(group_text_color));
                            if let Some(sw) = scroll_width {
                                gh = gh.min_w(sw);
                            }
                            gh = group_part_mods.apply_part(
                                ListyPart::GroupHeader,
                                gh,
                                &theme_snap,
                            );
                            let _ = primary_color;
                            return col().w_full().child(gh).child(row_el);
                        }
                    }
                    row_el
                },
            );

            if !controlled_reorder && self.draggable {
                rows_col = rows_col.virtual_rows_version(effective_order);
            }
            if let Some(ref grp) = group_h {
                let grp_c = grp.clone();
                rows_col = rows_col.virtual_row_heights(move |s: &S, i| {
                    let eff = order_h.get(i).copied().unwrap_or(i);
                    let gkey = (grp_c.key_fn)(s, eff);
                    let boundary = i == 0 || {
                        let prev = order_h.get(i - 1).copied().unwrap_or(i - 1);
                        (grp_c.key_fn)(s, prev) != gkey
                    };
                    if boundary { row_height + 38.0 } else { row_height }
                });
                if self.sticky {
                    let grp_v = grp.clone();
                    let st_v = store.clone();
                    let sc_v = scope.to_owned();
                    let sk_v = sticky_key.clone();
                    rows_col = rows_col.on_visible_rows(move |s: &mut S, range: std::ops::Range<usize>| {
                        let Some(eff) = order_vis.get(range.start).copied() else {
                            return false;
                        };
                        let gk = (grp_v.key_fn)(s, eff);
                        let prev = st_v.get::<ListyStickyState>(&sc_v, &sk_v);
                        if prev.as_ref().is_some_and(|p| p.key == gk) {
                            return false;
                        }
                        let title = (grp_v.title_fn)(&gk);
                        st_v.set(&sc_v, &sk_v, ListyStickyState { key: gk, title });
                        true
                    });
                }
            }

            vp = if scroll_width.is_some() {
                vp.scroll(ScrollSpec { stick_bottom: false }).scroll_xy()
            } else {
                vp.scroll(ScrollSpec { stick_bottom: false })
            };
            let (st_sc, sc_sc, sk_sc) = (store.clone(), scope.to_owned(), scroll_key.clone());
            vp = vp.chain_scroll_offset(move |pos: ScrollPos| {
                st_sc.set(
                    &sc_sc,
                    &sk_sc,
                    ListScrollState {
                        scroll_y: pos.offset[1],
                        max_y: pos.max[1],
                        fired_at_max: None,
                    },
                );
            });
            if let Some(attacher) = self.on_load_more {
                vp = attacher(vp);
            }
            vp = vp.child(rows_col);

            if self.sticky
                && self.group.is_some()
                && let Some(sticky_st) = store.get::<ListyStickyState>(scope, &sticky_key)
                && store
                    .get::<ListScrollState>(scope, &scroll_key)
                    .is_some_and(|ss| ss.scroll_y > 1.0)
            {
                let sticky_bg = crate::types::alpha_over(theme.color_fill_alter, theme.color_bg_container);
                let pinned = self.parts.apply_part(
                    ListyPart::GroupHeader,
                    row()
                        .key(format!("{}/sticky-hdr", self.key))
                        .pin(Some(0.0), Some(0.0), None, Some(0.0))
                        .h(38.0)
                        .px(16.0)
                        .center_y()
                        .fill(sticky_bg)
                        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
                        .child(
                            text(sticky_st.title)
                                .font(theme.font_strong())
                                .color(theme.color_text_tertiary),
                        ),
                    theme,
                );
                vp = vp.child(pinned);
            }
        }

        let vp = self.parts.apply_part(ListyPart::Body, vp, theme);
        if self.header.is_none() && self.footer.is_none() {
            let mut out = vp;
            if self.bordered {
                out = out
                    .radius(theme.border_radius_lg)
                    .clip_rounded(theme.border_radius_lg)
                    .border(1.0, theme.color_border_secondary);
            }
            let out = self.parts.apply_part(ListyPart::Root, out, theme);
            return self.parts.apply_root(out, theme);
        }

        let mut shell = col()
            .key(self.key)
            .w_full()
            .fill(theme.color_bg_container);
        if self.bordered {
            shell = shell
                .radius(theme.border_radius_lg)
                .clip_rounded(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary);
        }
        if let Some(hdr) = self.header {
            let hdr_el = self.parts.apply_part(
                ListyPart::Header,
                el().w_full()
                    .px(16.0)
                    .py(10.0)
                    .fill(theme.color_fill_alter)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
                    .child(hdr),
                theme,
            );
            shell = shell.child(hdr_el);
        }
        shell = shell.child(vp);
        if let Some(ftr) = self.footer {
            let ftr_el = self.parts.apply_part(
                ListyPart::Footer,
                el().w_full()
                    .px(16.0)
                    .py(8.0)
                    .fill(theme.color_fill_alter)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
                    .child(ftr),
                theme,
            );
            shell = shell.child(ftr_el);
        }
        let shell = self.parts.apply_part(ListyPart::Root, shell, theme);
        self.parts.apply_root(shell, theme)
    }
}
