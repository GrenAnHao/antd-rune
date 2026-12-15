//! Expandable detail rows, `rowSelection` configuration (`Checkbox` / `Radio` / custom
//! selections dropdown), and hierarchical `tree-data` flattening for [`Table`](super::Table).

use std::rc::Rc;

use rune::{El, StateAccess, Tx};

use crate::context::UiCtx;
use crate::data_display::table_column::TableSelectionType;
use crate::primitives::Slot;

/// Properties passed into a custom `TableExpandable::expand_icon` renderer.
#[derive(Clone, Debug)]
pub struct TableExpandIconProps {
    pub expanded: bool,
    pub expandable: bool,
    pub row_key: String,
    pub depth: usize,
}

/// Custom selection dropdown action kind (`table/demo/row-selection-custom.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableSelectionItemKind {
    SelectAll,
    SelectInvert,
    SelectNone,
    SelectOdd,
    SelectEven,
    Custom,
}

/// One action entry in `TableRowSelection::selections`.
#[derive(Clone)]
pub struct TableSelectionItem {
    pub key: String,
    pub text: String,
    pub kind: TableSelectionItemKind,
    pub on_select: Option<Rc<dyn Fn(&[String]) -> Vec<String>>>,
}

impl TableSelectionItem {
    /// Selects every enabled row.
    pub fn select_all(text: impl Into<String>) -> Self {
        Self {
            key: "all".to_owned(),
            text: text.into(),
            kind: TableSelectionItemKind::SelectAll,
            on_select: None,
        }
    }

    /// Inverts current row selection.
    pub fn select_invert(text: impl Into<String>) -> Self {
        Self {
            key: "invert".to_owned(),
            text: text.into(),
            kind: TableSelectionItemKind::SelectInvert,
            on_select: None,
        }
    }

    /// Clears all selected rows.
    pub fn select_none(text: impl Into<String>) -> Self {
        Self {
            key: "none".to_owned(),
            text: text.into(),
            kind: TableSelectionItemKind::SelectNone,
            on_select: None,
        }
    }

    /// Selects odd-indexed rows (`1, 3, 5, ...`).
    pub fn select_odd(text: impl Into<String>) -> Self {
        Self {
            key: "odd".to_owned(),
            text: text.into(),
            kind: TableSelectionItemKind::SelectOdd,
            on_select: None,
        }
    }

    /// Selects even-indexed rows (`0, 2, 4, ...`).
    pub fn select_even(text: impl Into<String>) -> Self {
        Self {
            key: "even".to_owned(),
            text: text.into(),
            kind: TableSelectionItemKind::SelectEven,
            on_select: None,
        }
    }

    /// Custom selection rule given all selectable row keys -> resulting selected keys.
    pub fn custom(
        key: impl Into<String>,
        text: impl Into<String>,
        f: impl Fn(&[String]) -> Vec<String> + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            text: text.into(),
            kind: TableSelectionItemKind::Custom,
            on_select: Some(Rc::new(f)),
        }
    }
}

/// Full `rowSelection` configuration (`Checkbox`, `Radio`, disabled rows, custom dropdown menu, tree check rules).
#[derive(Clone)]
pub struct TableRowSelection<T: 'static> {
    pub selection_type: TableSelectionType,
    pub selected_row_keys: Option<Vec<String>>,
    pub default_selected_row_keys: Vec<String>,
    pub preserve_selected_row_keys: bool,
    pub check_strictly: bool,
    pub hide_select_all: bool,
    pub column_width: f32,
    pub column_title: Option<Slot>,
    pub get_disabled: Option<Rc<dyn Fn(&T) -> bool>>,
    pub selections: Vec<TableSelectionItem>,
    pub on_change: Option<Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>>,
}

impl<T: 'static> Default for TableRowSelection<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: 'static> TableRowSelection<T> {
    pub fn new() -> Self {
        Self {
            selection_type: TableSelectionType::Checkbox,
            selected_row_keys: None,
            default_selected_row_keys: Vec::new(),
            preserve_selected_row_keys: false,
            check_strictly: true,
            hide_select_all: false,
            column_width: 48.0,
            column_title: None,
            get_disabled: None,
            selections: Vec::new(),
            on_change: None,
        }
    }

    pub fn selection_type(mut self, ty: TableSelectionType) -> Self {
        self.selection_type = ty;
        self
    }

    pub fn selected_row_keys(mut self, keys: Vec<String>) -> Self {
        self.selected_row_keys = Some(keys);
        self
    }

    pub fn default_selected_row_keys(mut self, keys: Vec<String>) -> Self {
        self.default_selected_row_keys = keys;
        self
    }

    pub fn preserve_selected_row_keys(mut self, preserve: bool) -> Self {
        self.preserve_selected_row_keys = preserve;
        self
    }

    pub fn check_strictly(mut self, strict: bool) -> Self {
        self.check_strictly = strict;
        self
    }

    pub fn hide_select_all(mut self, hide: bool) -> Self {
        self.hide_select_all = hide;
        self
    }

    pub fn column_width(mut self, width: f32) -> Self {
        self.column_width = width.max(32.0);
        self
    }

    pub fn column_title(mut self, title: impl Into<Slot>) -> Self {
        self.column_title = Some(title.into());
        self
    }

    pub fn get_disabled(mut self, f: impl Fn(&T) -> bool + 'static) -> Self {
        self.get_disabled = Some(Rc::new(f));
        self
    }

    pub fn selections(mut self, items: Vec<TableSelectionItem>) -> Self {
        self.selections = items;
        self
    }

    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, keys, tx| {
            f(s.downcast::<S>(), keys, tx);
        }));
        self
    }
}

/// Expandable row configuration (`expandedRowRender`, `rowExpandable`, `showExpandAll`, etc.).
#[derive(Clone)]
pub struct TableExpandable<T: 'static> {
    pub expanded_row_render: Option<Rc<dyn Fn(&T, usize, &UiCtx) -> El>>,
    pub row_expandable: Option<Rc<dyn Fn(&T) -> bool>>,
    pub expanded_row_keys: Option<Vec<String>>,
    pub default_expanded_row_keys: Vec<String>,
    pub default_expand_all_rows: bool,
    pub show_expand_all: bool,
    pub expand_row_by_click: bool,
    pub column_width: f32,
    pub expand_icon: Option<Rc<dyn Fn(&TableExpandIconProps, &UiCtx) -> El>>,
    pub on_expand: Option<Rc<dyn Fn(StateAccess<'_>, bool, &str, &mut Tx)>>,
    pub on_expanded_rows_change: Option<Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>>,
}

impl<T: 'static> Default for TableExpandable<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: 'static> TableExpandable<T> {
    pub fn new() -> Self {
        Self {
            expanded_row_render: None,
            row_expandable: None,
            expanded_row_keys: None,
            default_expanded_row_keys: Vec::new(),
            default_expand_all_rows: false,
            show_expand_all: false,
            expand_row_by_click: false,
            column_width: 48.0,
            expand_icon: None,
            on_expand: None,
            on_expanded_rows_change: None,
        }
    }

    pub fn expanded_row_render(
        mut self,
        f: impl Fn(&T, usize, &UiCtx) -> El + 'static,
    ) -> Self {
        self.expanded_row_render = Some(Rc::new(f));
        self
    }

    pub fn row_expandable(mut self, f: impl Fn(&T) -> bool + 'static) -> Self {
        self.row_expandable = Some(Rc::new(f));
        self
    }

    pub fn expanded_row_keys(mut self, keys: Vec<String>) -> Self {
        self.expanded_row_keys = Some(keys);
        self
    }

    pub fn default_expanded_row_keys(mut self, keys: Vec<String>) -> Self {
        self.default_expanded_row_keys = keys;
        self
    }

    pub fn default_expand_all_rows(mut self, expand_all: bool) -> Self {
        self.default_expand_all_rows = expand_all;
        self
    }

    pub fn show_expand_all(mut self, show: bool) -> Self {
        self.show_expand_all = show;
        self
    }

    pub fn expand_row_by_click(mut self, enable: bool) -> Self {
        self.expand_row_by_click = enable;
        self
    }

    pub fn column_width(mut self, width: f32) -> Self {
        self.column_width = width.max(32.0);
        self
    }

    pub fn expand_icon(
        mut self,
        f: impl Fn(&TableExpandIconProps, &UiCtx) -> El + 'static,
    ) -> Self {
        self.expand_icon = Some(Rc::new(f));
        self
    }

    pub fn on_expand<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_expand = Some(Rc::new(move |s, exp, rk, tx| {
            f(s.downcast::<S>(), exp, rk, tx);
        }));
        self
    }

    pub fn on_expanded_rows_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_expanded_rows_change = Some(Rc::new(move |s, keys, tx| {
            f(s.downcast::<S>(), keys, tx);
        }));
        self
    }
}

pub(crate) type ChildrenSliceFn<T> = Rc<dyn for<'r> Fn(&'r T) -> &'r [T]>;

/// Zero-copy borrowed flattened row entry for standard and hierarchical `tree-data` tables.
pub(crate) struct FlatRowEntry<'a, T: 'static> {
    pub item: &'a T,
    pub key: String,
    pub depth: usize,
    pub has_children: bool,
    pub descendant_keys: Vec<String>,
}

fn collect_all_descendant_keys<'a, T: 'static>(
    item: &'a T,
    row_key: &dyn Fn(&T) -> String,
    children_fn: Option<&ChildrenSliceFn<T>>,
    out: &mut Vec<String>,
) {
    let Some(cf) = children_fn else {
        return;
    };
    for child in cf(item) {
        out.push(row_key(child));
        collect_all_descendant_keys(child, row_key, Some(cf), out);
    }
}

/// Collects all expandable keys across top-level rows (and nested tree rows if `children_fn` is set).
pub(crate) fn collect_all_expandable_keys<'a, T: 'static>(
    items: &'a [T],
    row_key: &dyn Fn(&T) -> String,
    children_fn: Option<&ChildrenSliceFn<T>>,
    expandable: Option<&TableExpandable<T>>,
    out: &mut Vec<String>,
) {
    for item in items {
        let rk = row_key(item);
        let has_tree_kids = children_fn.is_some_and(|cf| !cf(item).is_empty());
        let has_detail = expandable.is_some_and(|ex| {
            ex.expanded_row_render.is_some()
                && ex.row_expandable.as_ref().is_none_or(|pred| pred(item))
        });
        if has_tree_kids || has_detail {
            out.push(rk);
        }
        if let Some(cf) = children_fn {
            collect_all_expandable_keys(cf(item), row_key, Some(cf), expandable, out);
        }
    }
}

/// Flattens top-level (or already-sorted/filtered) rows and any expanded `tree-data` subtrees.
pub(crate) fn flatten_visible_rows<'a, T: 'static>(
    items: &'a [&'a T],
    row_key: &dyn Fn(&T) -> String,
    children_fn: Option<&ChildrenSliceFn<T>>,
    expanded_keys: &[String],
) -> Vec<FlatRowEntry<'a, T>> {
    fn walk_children<'a, T: 'static>(
        slice: &'a [T],
        depth: usize,
        row_key: &dyn Fn(&T) -> String,
        children_fn: &ChildrenSliceFn<T>,
        expanded_keys: &[String],
        out: &mut Vec<FlatRowEntry<'a, T>>,
    ) {
        for item in slice {
            let key = row_key(item);
            let kids = children_fn(item);
            let has_children = !kids.is_empty();
            let mut desc = Vec::new();
            collect_all_descendant_keys(item, row_key, Some(children_fn), &mut desc);
            let is_exp = expanded_keys.iter().any(|k| k == &key);
            out.push(FlatRowEntry {
                item,
                key,
                depth,
                has_children,
                descendant_keys: desc,
            });
            if has_children && is_exp {
                walk_children(kids, depth + 1, row_key, children_fn, expanded_keys, out);
            }
        }
    }

    let mut out = Vec::with_capacity(items.len());
    for &item in items {
        let key = row_key(item);
        let kids = children_fn.map_or(&[][..], |cf| cf(item));
        let has_children = !kids.is_empty();
        let mut desc = Vec::new();
        collect_all_descendant_keys(item, row_key, children_fn, &mut desc);
        let is_exp = expanded_keys.iter().any(|k| k == &key);
        out.push(FlatRowEntry {
            item,
            key,
            depth: 0,
            has_children,
            descendant_keys: desc,
        });
        if has_children && is_exp && let Some(cf) = children_fn {
            walk_children(kids, 1, row_key, cf, expanded_keys, &mut out);
        }
    }
    out
}

/// Applies `TableSelectionItem` transformation to `selected_keys` and `visible_enabled_keys`.
pub(crate) fn apply_selection_item(
    item: &TableSelectionItem,
    current_selected: &[String],
    visible_enabled: &[String],
) -> Vec<String> {
    match item.kind {
        TableSelectionItemKind::SelectAll => visible_enabled.to_vec(),
        TableSelectionItemKind::SelectNone => Vec::new(),
        TableSelectionItemKind::SelectInvert => visible_enabled
            .iter()
            .filter(|k| !current_selected.iter().any(|s| s == *k))
            .cloned()
            .collect(),
        TableSelectionItemKind::SelectOdd => visible_enabled
            .iter()
            .enumerate()
            .filter(|(i, _)| i % 2 == 1)
            .map(|(_, k)| k.clone())
            .collect(),
        TableSelectionItemKind::SelectEven => visible_enabled
            .iter()
            .enumerate()
            .filter(|(i, _)| i % 2 == 0)
            .map(|(_, k)| k.clone())
            .collect(),
        TableSelectionItemKind::Custom => item
            .on_select
            .as_ref()
            .map_or_else(|| current_selected.to_vec(), |f| f(visible_enabled)),
    }
}
