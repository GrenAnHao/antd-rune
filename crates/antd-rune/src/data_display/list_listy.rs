//! Ant Design `List` (horizontal/vertical layout, loading, pagination) and `Listy`
//! (v6.7 virtualized list with `row_hoverable` & header/footer) (`Data Display`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, Tx, col, el, row, text};

use crate::data_display::collapse_desc::Empty;
use crate::feedback::Spin;
use crate::navigation::pagination::{PageChangeHandler, Pagination};
use crate::theme::AntTheme;
use crate::types::ComponentSize;

thread_local! {
    static LIST_PAGE_UI: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `List` pagination cache (for tests).
pub fn clear_list_cache() {
    LIST_PAGE_UI.with(|m| m.borrow_mut().clear());
}

/// Layout direction for `List` items (`Horizontal` default or `Vertical` with actions below description).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListLayout {
    #[default]
    Horizontal,
    Vertical,
}

/// One item in a standard `List`.
pub struct ListItem {
    pub avatar: Option<El>,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<El>,
    pub actions: Vec<El>,
    pub extra: Option<El>,
}

impl ListItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            avatar: None,
            title: title.into(),
            description: None,
            content: None,
            actions: Vec::new(),
            extra: None,
        }
    }

    pub fn avatar(mut self, av: El) -> Self {
        self.avatar = Some(av);
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn action(mut self, act: El) -> Self {
        self.actions.push(act);
        self
    }

    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(extra);
        self
    }
}

/// Ant Design `List` with header, footer, bordered mode, split lines, vertical layout, loading, and pagination.
pub struct List {
    key: Option<String>,
    header: Option<El>,
    footer: Option<El>,
    bordered: bool,
    split: bool,
    loading: bool,
    layout: ListLayout,
    size: ComponentSize,
    pagination: Option<(usize, usize, usize)>,
    on_page_change: Option<PageChangeHandler>,
    items: Vec<ListItem>,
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
            pagination: None,
            on_page_change: None,
            items,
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

    /// Inline bottom pagination (`(current, page_size, total)`). Slices items automatically if `items.len() > page_size`.
    pub fn pagination(mut self, current: usize, page_size: usize, total: usize) -> Self {
        self.pagination = Some((current.max(1), page_size.max(1), total));
        self
    }

    pub fn on_page_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_page_change = Some(Rc::new(move |s: rune::StateAccess<'_>, p, tx| {
            f(s.downcast::<S>(), p, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let (px, py) = match self.size {
            ComponentSize::Small => (16.0, 8.0),
            ComponentSize::Middle => (24.0, 12.0),
            ComponentSize::Large => (24.0, 16.0),
        };
        let sel_tint = theme.primary.base.alpha(0.22);
        let list_key = self.key.clone().unwrap_or_else(|| "list".into());

        let effective_page = self.pagination.map(|(cur, ps, total)| {
            let p = if self.on_page_change.is_some() {
                cur
            } else {
                LIST_PAGE_UI.with(|m| m.borrow().get(&list_key).copied().unwrap_or(cur))
            };
            (p.max(1), ps, total)
        });

        let visible_items: Vec<ListItem> = if let Some((cur, ps, _)) = effective_page {
            if self.items.len() > ps {
                let start = (cur - 1).saturating_mul(ps);
                self.items.into_iter().skip(start).take(ps).collect()
            } else {
                self.items
            }
        } else {
            self.items
        };

        let mut root = col()
            .w_full()
            .selection_group(true)
            .fill(theme.color_bg_container);
        if self.pagination.is_none() {
            if let Some(key) = &self.key {
                root = root.key(key.clone());
            }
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
            root = root.child(hdr_el);
        }

        let render_actions = |actions: Vec<El>| -> El {
            let mut acts_row = row().gap(8.0).center_y();
            let n = actions.len();
            for (ai, act) in actions.into_iter().enumerate() {
                acts_row = acts_row.child(act);
                if ai + 1 < n {
                    acts_row = acts_row.child(el().w(1.0).h(14.0).fill(theme.color_split));
                }
            }
            acts_row
        };

        if visible_items.is_empty() {
            root = root.child(
                el().w_full()
                    .padding(theme.padding)
                    .center()
                    .child(Empty::new().simple(true).build(theme)),
            );
        } else {
            let count = visible_items.len();
            for (idx, item) in visible_items.into_iter().enumerate() {
                let mut meta_text = col().grow(1.0).min_w(0.0).gap(4.0).child(
                    text(item.title)
                        .font(theme.font_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                );
                if let Some(desc) = item.description {
                    meta_text = meta_text.child(
                        text(desc)
                            .font(theme.font_base())
                            .color(theme.color_text_tertiary)
                            .selectable(true)
                            .selection_color(sel_tint)
                            .wrap(),
                    );
                }
                let meta_row = row()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(16.0)
                    .items_start()
                    .children(item.avatar)
                    .child(meta_text);

                let mut r = if self.layout == ListLayout::Vertical {
                    let mut main_col = col().grow(1.0).min_w(0.0).gap(12.0).child(meta_row);
                    if let Some(body) = item.content {
                        main_col = main_col.child(body);
                    }
                    if !item.actions.is_empty() {
                        main_col = main_col.child(render_actions(item.actions));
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
                        hrow = hrow.child(render_actions(item.actions));
                    }
                    if let Some(ex) = item.extra {
                        hrow = hrow.child(ex);
                    }
                    hrow
                };

                if self.split && idx + 1 < count {
                    r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
                }
                root = root.child(r);
            }
        }

        if let Some(ftr) = self.footer {
            let mut ftr_el = el().w_full().px(px).py(py).child(ftr);
            if self.split {
                ftr_el = ftr_el.border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split);
            }
            root = root.child(ftr_el);
        }

        if self.loading {
            root = root.child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .fill(theme.color_bg_container.alpha(0.65))
                    .center()
                    .child(Spin::new().key(format!("{list_key}/spin")).build(theme)),
            );
        }

        let Some((cur, ps, total)) = effective_page else {
            return root;
        };

        let mut pager = Pagination::new(format!("{list_key}/pager"), cur, total)
            .page_size(ps)
            .size(self.size);
        if let Some(ph) = self.on_page_change {
            pager = pager.on_change_raw(ph);
        } else {
            let lk = list_key.clone();
            pager = pager.on_change_raw(Rc::new(move |_, p, _| {
                LIST_PAGE_UI.with(|m| {
                    m.borrow_mut().insert(lk.clone(), p);
                });
            }));
        }

        let mut wrap = col()
            .w_full()
            .child(root)
            .child(row().w_full().pt(16.0).justify_end().child(pager.build(theme)));
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        wrap
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Listy (Antd v6.6+ Virtualized List over `El::virtual_rows`)
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design v6 high-performance virtualized list (`Listy`) backed by `El::virtual_rows`.
pub struct Listy<S: 'static> {
    key: String,
    count: usize,
    row_height: f32,
    viewport_height: f32,
    bordered: bool,
    row_hoverable: bool,
    header: Option<El>,
    footer: Option<El>,
    row_key: Box<dyn for<'a> Fn(&'a S, usize) -> std::borrow::Cow<'a, str>>,
    render_row: Box<dyn Fn(&S, usize) -> El>,
}

impl<S: 'static> Listy<S> {
    pub fn new(
        key: impl Into<String>,
        count: usize,
        row_height: f32,
        viewport_height: f32,
        row_key: impl for<'a> Fn(&'a S, usize) -> std::borrow::Cow<'a, str> + 'static,
        render_row: impl Fn(&S, usize) -> El + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            count,
            row_height: row_height.max(16.0),
            viewport_height: viewport_height.max(40.0),
            bordered: true,
            row_hoverable: true,
            header: None,
            footer: None,
            row_key: Box::new(row_key),
            render_row: Box::new(render_row),
        }
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Enables row hover highlight (`colorFillTertiary`, official v6.7.0 `rowHoverable`, default `true`).
    pub fn row_hoverable(mut self, hoverable: bool) -> Self {
        self.row_hoverable = hoverable;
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

    pub fn build(self, theme: &AntTheme) -> El {
        let hover_bg = theme.color_fill_tertiary;
        let row_hoverable = self.row_hoverable;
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
            vp = vp.center().child(Empty::new().simple(true).build(theme));
        } else {
            let rk = self.row_key;
            let rr = self.render_row;
            let rows = col()
                .key(format!("{}/rows", self.key))
                .w_full()
                .growth(GrowthSpec::default())
                .virtual_rows(
                    self.count,
                    self.row_height,
                    move |s: &S, i| rk(s, i),
                    move |s: &S, i| {
                        let row_el = rr(s, i);
                        if row_hoverable {
                            row_el.hover_fill(hover_bg)
                        } else {
                            row_el
                        }
                    },
                );
            vp = vp.scroll(ScrollSpec { stick_bottom: false }).child(rows);
        }

        if self.header.is_none() && self.footer.is_none() {
            if self.bordered {
                vp = vp
                    .radius(theme.border_radius_lg)
                    .clip_rounded(theme.border_radius_lg)
                    .border(1.0, theme.color_border_secondary);
            }
            return vp;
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
            shell = shell.child(
                el().w_full()
                    .px(16.0)
                    .py(10.0)
                    .fill(theme.color_fill_alter)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
                    .child(hdr),
            );
        }
        shell = shell.child(vp);
        if let Some(ftr) = self.footer {
            shell = shell.child(
                el().w_full()
                    .px(16.0)
                    .py(8.0)
                    .fill(theme.color_fill_alter)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
                    .child(ftr),
            );
        }
        shell
    }
}
