//! Shared `List` / `Listy` types: responsive `ListGrid`, `ListPart`, `ListyPart`,
//! `ListItem` (rich `Slot`s), drag-sorting (`HOLDER_ICON` + Escape rollback), and windowing
//! (`Data Display`).

use std::rc::Rc;

use rune::{Cursor, Drag, DragHandler, El, Phase, StateAccess, Tx, col, el, row};

use crate::context::UiCtx;
use crate::icons::{AntIcon, HOLDER_ICON};
use crate::layout::ScreenMap;
use crate::primitives::Slot;
use crate::store::WidgetStore;
use crate::theme::AntTheme;

/// Semantic sub-parts of [`super::List`] customizable via `PartModifiers<ListPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListPart {
    Root,
    Header,
    Body,
    Item,
    GridCard,
    DragHandle,
    Footer,
    Pagination,
    LoadMore,
}

/// Semantic sub-parts of [`super::Listy`] customizable via `PartModifiers<ListyPart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListyPart {
    Root,
    Header,
    Body,
    Row,
    GroupHeader,
    Footer,
}

/// Layout direction for `List` items (`Horizontal` default or `Vertical` with actions below description).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListLayout {
    #[default]
    Horizontal,
    Vertical,
}

/// Placement of inline `List` pagination bar (`Top`, `Bottom`, or `Both`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListPaginationPosition {
    Top,
    #[default]
    Bottom,
    Both,
}

/// Horizontal alignment of inline `List` pagination bar (`Start`, `Center`, or `End`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListPaginationAlign {
    Start,
    Center,
    #[default]
    End,
}

/// Responsive grid card configuration matching Ant Design `List.grid` (`gutter`, `column`, `xs..xxl`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListGrid {
    pub gutter: f32,
    pub column: Option<usize>,
    pub xs: Option<usize>,
    pub sm: Option<usize>,
    pub md: Option<usize>,
    pub lg: Option<usize>,
    pub xl: Option<usize>,
    pub xxl: Option<usize>,
}

impl Default for ListGrid {
    fn default() -> Self {
        Self {
            gutter: 16.0,
            column: None,
            xs: None,
            sm: None,
            md: None,
            lg: None,
            xl: None,
            xxl: None,
        }
    }
}

impl ListGrid {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter.max(0.0);
        self
    }
    pub fn column(mut self, cols: usize) -> Self {
        self.column = Some(cols.max(1));
        self
    }
    pub fn xs(mut self, cols: usize) -> Self {
        self.xs = Some(cols.max(1));
        self
    }
    pub fn sm(mut self, cols: usize) -> Self {
        self.sm = Some(cols.max(1));
        self
    }
    pub fn md(mut self, cols: usize) -> Self {
        self.md = Some(cols.max(1));
        self
    }
    pub fn lg(mut self, cols: usize) -> Self {
        self.lg = Some(cols.max(1));
        self
    }
    pub fn xl(mut self, cols: usize) -> Self {
        self.xl = Some(cols.max(1));
        self
    }
    pub fn xxl(mut self, cols: usize) -> Self {
        self.xxl = Some(cols.max(1));
        self
    }

    /// Resolves active column count from Ant Design responsive breakpoints (`xxl` down to `xs`,
    /// falling back to `column`, then `1`).
    pub fn resolve_columns(&self, screens: ScreenMap) -> usize {
        if screens.xxl
            && let Some(c) = self.xxl
        {
            return c.max(1);
        }
        if screens.xl
            && let Some(c) = self.xl
        {
            return c.max(1);
        }
        if screens.lg
            && let Some(c) = self.lg
        {
            return c.max(1);
        }
        if screens.md
            && let Some(c) = self.md
        {
            return c.max(1);
        }
        if screens.sm
            && let Some(c) = self.sm
        {
            return c.max(1);
        }
        if screens.xs
            && let Some(c) = self.xs
        {
            return c.max(1);
        }
        self.column.or(self.xs).unwrap_or(1).max(1)
    }
}

/// One item in a standard `List`.
pub struct ListItem {
    pub item_key: Option<String>,
    pub avatar: Option<El>,
    pub title: Slot,
    pub description: Option<Slot>,
    pub content: Option<El>,
    pub actions: Vec<El>,
    pub extra: Option<El>,
}

impl ListItem {
    pub fn new(title: impl Into<Slot>) -> Self {
        Self {
            item_key: None,
            avatar: None,
            title: title.into(),
            description: None,
            content: None,
            actions: Vec::new(),
            extra: None,
        }
    }

    pub fn item_key(mut self, key: impl Into<String>) -> Self {
        self.item_key = Some(key.into());
        self
    }

    pub fn avatar(mut self, av: El) -> Self {
        self.avatar = Some(av);
        self
    }

    pub fn description(mut self, desc: impl Into<Slot>) -> Self {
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

/// Reorder callback invoked on drag-sort commit `(state, from_idx, to_idx, tx)`.
pub type ListReorderHandler = Rc<dyn Fn(StateAccess<'_>, usize, usize, &mut Tx)>;

/// Group specification for [`super::Listy`] (`group.key` and `group.title`).
pub struct ListyGroupSpec<S: 'static> {
    pub key_fn: Rc<dyn Fn(&S, usize) -> String>,
    pub title_fn: Rc<dyn Fn(&str) -> String>,
}

impl<S: 'static> Clone for ListyGroupSpec<S> {
    fn clone(&self) -> Self {
        Self {
            key_fn: self.key_fn.clone(),
            title_fn: self.title_fn.clone(),
        }
    }
}

impl<S: 'static> ListyGroupSpec<S> {
    pub fn new(
        key_fn: impl Fn(&S, usize) -> String + 'static,
        title_fn: impl Fn(&str) -> String + 'static,
    ) -> Self {
        Self {
            key_fn: Rc::new(key_fn),
            title_fn: Rc::new(title_fn),
        }
    }
}

/// Moves element `from` to `to` in-place (official `@dnd-kit/sortable` `arrayMove` equivalent).
pub fn array_move<T>(items: &mut Vec<T>, from: usize, to: usize) {
    if from < items.len() && to < items.len() && from != to {
        let item = items.remove(from);
        items.insert(to, item);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ListDragState {
    pub(crate) dragging: Option<usize>,
    pub(crate) target: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ListOrderState {
    pub(crate) len: usize,
    pub(crate) order: Vec<usize>,
}

impl ListOrderState {
    pub(crate) fn effective(&self, len: usize) -> Vec<usize> {
        if self.len == len && self.order.len() == len {
            self.order.clone()
        } else {
            (0..len).collect()
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ListScrollState {
    pub(crate) scroll_y: f32,
    pub(crate) max_y: f32,
    pub(crate) fired_at_max: Option<i32>,
}

pub(crate) fn compute_drop_target(
    start_idx: usize,
    total: usize,
    cols: usize,
    col_pitch: f32,
    row_pitch: f32,
    dx: f32,
    dy: f32,
) -> usize {
    if total <= 1 {
        return 0;
    }
    let cols = cols.max(1);
    if cols == 1 {
        let drow = (dy / row_pitch.max(24.0)).round() as isize;
        return (start_idx as isize + drow).clamp(0, (total - 1) as isize) as usize;
    }
    let start_row = (start_idx / cols) as isize;
    let start_col = (start_idx % cols) as isize;
    let dcol = (dx / col_pitch.max(48.0)).round() as isize;
    let drow = (dy / row_pitch.max(36.0)).round() as isize;
    let new_col = (start_col + dcol).clamp(0, (cols - 1) as isize);
    let max_row = ((total - 1) / cols) as isize;
    let new_row = (start_row + drow).clamp(0, max_row);
    let idx = (new_row * cols as isize + new_col).clamp(0, (total - 1) as isize) as usize;
    idx
}

pub(crate) fn attach_drag_sort_gesture(
    el_in: El,
    store: &WidgetStore,
    scope: &str,
    drag_key: &str,
    idx: usize,
    total: usize,
    cols: usize,
    col_pitch: f32,
    row_pitch: f32,
    on_commit: Rc<dyn Fn(StateAccess<'_>, usize, usize, &mut Tx)>,
) -> El {
    let (st_d, sc_d, dk) = (store.clone(), scope.to_owned(), drag_key.to_owned());
    el_in
        .cursor(Cursor::Grab)
        .on_drag_handler(DragHandler::from_erased(move |s, d: &mut Drag, tx| {
            match d.phase {
                Phase::Down => {
                    d.set_data_rect([idx as f32, col_pitch, row_pitch, cols as f32]);
                    st_d.set(
                        &sc_d,
                        &dk,
                        ListDragState {
                            dragging: Some(idx),
                            target: Some(idx),
                        },
                    );
                    tx.instant();
                }
                Phase::Move => {
                    let [start_f, cp, rp, cols_f] = d.data_rect();
                    let target = compute_drop_target(
                        start_f as usize,
                        total,
                        cols_f as usize,
                        cp,
                        rp,
                        d.dx,
                        d.dy,
                    );
                    let prev = st_d.get::<ListDragState>(&sc_d, &dk).unwrap_or_default();
                    if prev.target != Some(target) {
                        st_d.set(
                            &sc_d,
                            &dk,
                            ListDragState {
                                dragging: Some(start_f as usize),
                                target: Some(target),
                            },
                        );
                        tx.instant();
                    }
                }
                Phase::Up => {
                    let [start_f, cp, rp, cols_f] = d.data_rect();
                    st_d.remove::<ListDragState>(&sc_d, &dk);
                    if !d.cancelled() {
                        let from = start_f as usize;
                        let target = compute_drop_target(
                            from,
                            total,
                            cols_f as usize,
                            cp,
                            rp,
                            d.dx,
                            d.dy,
                        );
                        if from != target {
                            on_commit(s, from, target, tx);
                        }
                    }
                    tx.instant();
                }
            }
        }))
}

pub(crate) fn build_drag_handle(
    cx: &UiCtx,
    key: String,
    theme: &AntTheme,
    store: &WidgetStore,
    scope: &str,
    drag_key: &str,
    idx: usize,
    total: usize,
    cols: usize,
    col_pitch: f32,
    row_pitch: f32,
    on_commit: Rc<dyn Fn(StateAccess<'_>, usize, usize, &mut Tx)>,
) -> El {
    let base = el()
        .key(key)
        .role("button")
        .label("Drag to reorder")
        .w(24.0)
        .h(24.0)
        .center()
        .radius(theme.border_radius_sm)
        .hover_fill(theme.color_fill_tertiary)
        .focusable(true)
        .keyboard_focus_only()
        .child(
            AntIcon::new(&HOLDER_ICON)
                .size(14.0)
                .color(theme.color_text_tertiary)
                .build(cx),
        );
    attach_drag_sort_gesture(
        base,
        store,
        scope,
        drag_key,
        idx,
        total,
        cols,
        col_pitch,
        row_pitch,
        on_commit,
    )
}

pub(crate) fn render_actions_row(actions: Vec<El>, theme: &AntTheme) -> El {
    let mut acts_row = row().gap(8.0).center_y();
    let n = actions.len();
    for (ai, act) in actions.into_iter().enumerate() {
        acts_row = acts_row.child(act);
        if ai + 1 < n {
            acts_row = acts_row.child(el().w(1.0).h(14.0).fill(theme.color_split));
        }
    }
    acts_row
}

pub(crate) fn render_drop_bar(key: String, theme: &AntTheme) -> El {
    col().w_full().child(
        el().key(key)
            .w_full()
            .h(2.0)
            .radius(1.0)
            .fill(theme.primary.base),
    )
}

pub(crate) fn align_pager_row(pager_el: El, align: ListPaginationAlign, pad_top: bool) -> El {
    let base = if pad_top {
        row().w_full().pt(20.0).center_y()
    } else {
        row().w_full().pb(20.0).center_y()
    };
    let fitted = pager_el.w_fit();
    match align {
        ListPaginationAlign::Start => base.child(fitted),
        ListPaginationAlign::Center => base.child(rune::spacer()).child(fitted).child(rune::spacer()),
        ListPaginationAlign::End => base.child(rune::spacer()).child(fitted),
    }
}
