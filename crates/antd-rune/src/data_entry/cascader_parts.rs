//! Shared models, field-name mapping, `ShowCheckedStrategy` math, keyword search helpers,
//! and sub-part contracts for [`Cascader`](super::Cascader) and [`CascaderPanel`](super::CascaderPanel).

use std::rc::Rc;

use rune::{El, Span, Tx, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::Slot;

#[derive(Clone, Debug, Default)]
pub(crate) struct CascaderUiState {
    pub(crate) open: bool,
    pub(crate) path: Option<Vec<String>>,
    pub(crate) expanded: Option<Vec<String>>,
    pub(crate) multi_paths: Option<Vec<Vec<String>>>,
    pub(crate) active_cursor: Option<(usize, usize)>,
    pub(crate) query: String,
    pub(crate) search_cursor: Option<usize>,
}

/// Strategy controlling which checked paths appear in `Cascader` multiple values & tags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CascaderCheckedStrategy {
    #[default]
    ShowChild,
    ShowParent,
}

/// Event that expands a parent column in `Cascader`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CascaderExpandTrigger {
    #[default]
    Click,
    Hover,
}

/// Custom property name mapping (`label`, `value`, `children`) matching `CascaderProps['fieldNames']`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CascaderFieldNames {
    pub label: String,
    pub value: String,
    pub children: String,
}

impl Default for CascaderFieldNames {
    fn default() -> Self {
        Self {
            label: "label".to_owned(),
            value: "value".to_owned(),
            children: "children".to_owned(),
        }
    }
}

impl CascaderFieldNames {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, name: impl Into<String>) -> Self {
        self.label = name.into();
        self
    }

    pub fn value(mut self, name: impl Into<String>) -> Self {
        self.value = name.into();
        self
    }

    pub fn children(mut self, name: impl Into<String>) -> Self {
        self.children = name.into();
        self
    }
}

/// Customizable sub-parts of [`Cascader`](super::Cascader) / [`CascaderPanel`](super::CascaderPanel).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CascaderPart {
    Root,
    Trigger,
    Prefix,
    Suffix,
    ClearButton,
    Tag,
    Popup,
    Panel,
    Column,
    OptionItem,
    Checkbox,
    SearchInput,
    Empty,
}

/// Multi-level node for [`Cascader`](super::Cascader) & [`CascaderPanel`](super::CascaderPanel).
#[derive(Clone)]
pub struct CascaderNode {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub is_leaf: Option<bool>,
    pub loading: bool,
    pub children: Vec<CascaderNode>,
    pub fields: Vec<(String, String)>,
}

impl CascaderNode {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            is_leaf: None,
            loading: false,
            children: Vec::new(),
            fields: Vec::new(),
        }
    }

    /// Creates an empty node whose `value`/`label` come from `.field(...)` + `CascaderFieldNames`.
    pub fn empty() -> Self {
        Self::new("", "")
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks whether this node is a leaf (`Some(false)` enables lazy loading via `on_load_data`).
    pub fn is_leaf(mut self, leaf: bool) -> Self {
        self.is_leaf = Some(leaf);
        self
    }

    /// Displays an async loading spinner next to the label while lazy children load.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn children(mut self, children: Vec<CascaderNode>) -> Self {
        self.children = children;
        self
    }

    /// Stores custom field entries (e.g. `"code"`, `"name"`) used when `field_names` remaps keys.
    pub fn field(mut self, key: impl Into<String>, val: impl Into<String>) -> Self {
        let key = key.into();
        let val = val.into();
        if let Some((_, slot)) = self.fields.iter_mut().find(|(k, _)| k == &key) {
            *slot = val;
        } else {
            self.fields.push((key, val));
        }
        self
    }

    pub(crate) fn field_or<'a>(&'a self, name: &str, fallback: &'a str) -> &'a str {
        self.fields
            .iter()
            .find(|(k, _)| k == name)
            .map_or(fallback, |(_, v)| v.as_str())
    }

    pub(crate) fn node_is_leaf(&self) -> bool {
        if !self.children.is_empty() {
            return false;
        }
        self.is_leaf != Some(false)
    }
}

pub type CascaderPathHandler = Rc<dyn Fn(rune::StateAccess<'_>, Vec<String>, &mut Tx)>;
pub type CascaderMultiPathHandler = Rc<dyn Fn(rune::StateAccess<'_>, Vec<Vec<String>>, &mut Tx)>;
pub type CascaderDisplayRender = Rc<dyn Fn(&UiCtx, &[&str], &[&CascaderNode]) -> El>;
pub type CascaderOptionRender = Rc<dyn Fn(&UiCtx, &CascaderNode) -> El>;
pub type CascaderPopupRender = Rc<dyn Fn(&UiCtx, El) -> El>;
pub type CascaderLoadDataHandler = Rc<dyn Fn(rune::StateAccess<'_>, Vec<String>, &mut Tx)>;
pub type CascaderSearchFilter = Rc<dyn Fn(&str, &[&CascaderNode]) -> bool>;
pub type CascaderSearchRender = Rc<dyn Fn(&UiCtx, &str, &[&CascaderNode]) -> El>;
pub type CascaderSearchHandler = Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>;

pub(crate) fn apply_field_names(
    nodes: &[CascaderNode],
    names: Option<&CascaderFieldNames>,
) -> Vec<CascaderNode> {
    let Some(cfg) = names else {
        return nodes.to_vec();
    };
    nodes
        .iter()
        .map(|n| CascaderNode {
            value: n.field_or(&cfg.value, &n.value).to_owned(),
            label: n.field_or(&cfg.label, &n.label).to_owned(),
            disabled: n.disabled,
            is_leaf: n.is_leaf,
            loading: n.loading,
            children: apply_field_names(&n.children, names),
            fields: n.fields.clone(),
        })
        .collect()
}

pub(crate) fn collect_leaf_paths(node: &CascaderNode, prefix: &[String], out: &mut Vec<Vec<String>>) {
    if node.disabled {
        return;
    }
    let mut cur = prefix.to_vec();
    cur.push(node.value.clone());
    if node.children.is_empty() {
        out.push(cur);
    } else {
        for ch in &node.children {
            collect_leaf_paths(ch, &cur, out);
        }
    }
}

fn collect_descendant_leaves_for_path(
    nodes: &[CascaderNode],
    target: &[String],
    prefix: &[String],
    out: &mut Vec<Vec<String>>,
) {
    if target.is_empty() {
        return;
    }
    for n in nodes {
        if n.value == target[0] {
            if target.len() == 1 {
                collect_leaf_paths(n, prefix, out);
            } else {
                let mut next_pref = prefix.to_vec();
                next_pref.push(n.value.clone());
                collect_descendant_leaves_for_path(&n.children, &target[1..], &next_pref, out);
            }
            break;
        }
    }
}

/// Expands mixed parent/leaf paths into canonical non-disabled leaf paths for uniform check state.
pub(crate) fn expand_paths_to_leaves(nodes: &[CascaderNode], paths: &[Vec<String>]) -> Vec<Vec<String>> {
    let mut leaves = Vec::new();
    for p in paths {
        let mut expanded = Vec::new();
        collect_descendant_leaves_for_path(nodes, p, &[], &mut expanded);
        if expanded.is_empty() {
            if !leaves.contains(p) {
                leaves.push(p.clone());
            }
        } else {
            for lp in expanded {
                if !leaves.contains(&lp) {
                    leaves.push(lp);
                }
            }
        }
    }
    leaves
}

fn summarize_node_paths(
    node: &CascaderNode,
    prefix: &[String],
    checked_leaves: &[Vec<String>],
    out: &mut Vec<Vec<String>>,
) {
    if node.disabled {
        return;
    }
    let mut cur = prefix.to_vec();
    cur.push(node.value.clone());
    let mut node_leaves = Vec::new();
    collect_leaf_paths(node, prefix, &mut node_leaves);
    if !node_leaves.is_empty() && node_leaves.iter().all(|lp| checked_leaves.contains(lp)) {
        out.push(cur);
    } else if !node.children.is_empty() {
        for ch in &node.children {
            summarize_node_paths(ch, &cur, checked_leaves, out);
        }
    }
}

pub(crate) fn format_paths_for_strategy(
    nodes: &[CascaderNode],
    checked_leaves: &[Vec<String>],
    strategy: CascaderCheckedStrategy,
) -> Vec<Vec<String>> {
    match strategy {
        CascaderCheckedStrategy::ShowChild => checked_leaves.to_vec(),
        CascaderCheckedStrategy::ShowParent => {
            let mut out = Vec::new();
            for n in nodes {
                summarize_node_paths(n, &[], checked_leaves, &mut out);
            }
            out
        }
    }
}

pub(crate) fn resolve_path_nodes<'a>(
    nodes: &'a [CascaderNode],
    path: &[String],
) -> Vec<&'a CascaderNode> {
    let mut out = Vec::new();
    let mut cur_slice = nodes;
    for seg in path {
        if let Some(found) = cur_slice.iter().find(|n| &n.value == seg) {
            out.push(found);
            cur_slice = found.children.as_slice();
        } else {
            break;
        }
    }
    out
}

pub(crate) fn resolve_path_labels<'a>(nodes: &'a [CascaderNode], path: &[String]) -> Vec<&'a str> {
    resolve_path_nodes(nodes, path)
        .into_iter()
        .map(|n| n.label.as_str())
        .collect()
}

pub(crate) fn cascader_check_box(
    cx: &UiCtx,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
) -> El {
    let theme = cx.theme();
    let active = checked && !indeterminate;
    let (bg, border) = if disabled {
        (theme.color_bg_container_disabled, theme.color_border)
    } else if active {
        (theme.primary.base, theme.primary.base)
    } else {
        (theme.color_bg_container, theme.color_border)
    };
    let mut box_el = rune::el()
        .w(14.0)
        .h(14.0)
        .radius(theme.border_radius_xs)
        .fill(bg)
        .border(1.0, border)
        .border_layout()
        .center();
    if active {
        let fg = if disabled {
            theme.color_text_disabled
        } else {
            theme.color_text_light_solid
        };
        box_el = box_el.child(AntIcon::new(&crate::icons::CHECK).size(9.0).color(fg).build(cx));
    } else if indeterminate {
        box_el = box_el.child(
            rune::el()
                .w(7.0)
                .h(7.0)
                .radius(1.0)
                .fill(if disabled {
                    theme.color_text_disabled
                } else {
                    theme.primary.base
                }),
        );
    }
    box_el
}

#[derive(Clone)]
pub(crate) struct CascaderSearchItem {
    pub(crate) path_values: Vec<String>,
    pub(crate) path_nodes: Vec<CascaderNode>,
    pub(crate) disabled: bool,
}

fn collect_search_paths(
    nodes: &[CascaderNode],
    prefix_nodes: &[CascaderNode],
    change_on_select: bool,
    anc_disabled: bool,
    out: &mut Vec<CascaderSearchItem>,
) {
    for n in nodes {
        let mut next_nodes = prefix_nodes.to_vec();
        next_nodes.push(n.clone());
        let dis = anc_disabled || n.disabled;
        let is_leaf = n.children.is_empty();
        if is_leaf || change_on_select {
            let path_values = next_nodes.iter().map(|x| x.value.clone()).collect();
            out.push(CascaderSearchItem {
                path_values,
                path_nodes: next_nodes.clone(),
                disabled: dis,
            });
        }
        if !n.children.is_empty() {
            collect_search_paths(&n.children, &next_nodes, change_on_select, dis, out);
        }
    }
}

pub(crate) fn flatten_search_matches(
    nodes: &[CascaderNode],
    query: &str,
    change_on_select: bool,
    filter_fn: Option<&CascaderSearchFilter>,
) -> Vec<CascaderSearchItem> {
    let mut all = Vec::new();
    collect_search_paths(nodes, &[], change_on_select, false, &mut all);
    let q_lower = query.trim().to_ascii_lowercase();
    if q_lower.is_empty() {
        return all;
    }
    all.into_iter()
        .filter(|item| {
            let refs: Vec<&CascaderNode> = item.path_nodes.iter().collect();
            if let Some(f) = filter_fn {
                f(query, &refs)
            } else {
                refs.iter()
                    .any(|n| n.label.to_ascii_lowercase().contains(&q_lower))
                    || refs
                        .iter()
                        .map(|n| n.label.as_str())
                        .collect::<Vec<_>>()
                        .join(" / ")
                        .to_ascii_lowercase()
                        .contains(&q_lower)
            }
        })
        .collect()
}

pub(crate) fn render_highlighted_search_path(
    cx: &UiCtx,
    nodes: &[CascaderNode],
    query: &str,
    disabled: bool,
) -> El {
    let theme = cx.theme();
    let full = nodes
        .iter()
        .map(|n| n.label.as_str())
        .collect::<Vec<_>>()
        .join(" / ");
    let base_fg = if disabled {
        theme.color_text_disabled
    } else {
        theme.color_text
    };
    let q = query.trim();
    if q.is_empty() {
        return text(full).truncate().font(theme.font_base()).color(base_fg);
    }
    let full_lower = full.to_ascii_lowercase();
    let q_lower = q.to_ascii_lowercase();
    let mut spans = Vec::new();
    let mut start = 0usize;
    while let Some(pos) = full_lower[start..].find(&q_lower) {
        let abs = start + pos;
        let end = abs + q_lower.len();
        if end <= full.len() && full.is_char_boundary(abs) && full.is_char_boundary(end) {
            spans.push(Span {
                start: abs as u32,
                end: end as u32,
                color: Some(if disabled {
                    theme.color_text_disabled
                } else {
                    theme.primary.base
                }),
                ..Default::default()
            });
        }
        start = end.max(start + 1);
        if start >= full_lower.len() {
            break;
        }
    }
    text(full)
        .spans(spans)
        .truncate()
        .font(theme.font_base())
        .color(base_fg)
}

pub(crate) fn step_node_enabled(nodes: &[CascaderNode], cur: Option<usize>, delta: isize) -> Option<usize> {
    let enabled: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| !n.disabled)
        .map(|(i, _)| i)
        .collect();
    if enabled.is_empty() {
        return None;
    }
    let pos = cur.and_then(|c| enabled.iter().position(|&i| i == c));
    let next_pos = match pos {
        Some(p) => (p as isize + delta).rem_euclid(enabled.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => enabled.len() - 1,
    };
    Some(enabled[next_pos])
}

pub(crate) fn step_search_enabled(
    items: &[CascaderSearchItem],
    cur: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let enabled: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| !item.disabled)
        .map(|(i, _)| i)
        .collect();
    if enabled.is_empty() {
        return None;
    }
    let pos = cur.and_then(|c| enabled.iter().position(|&i| i == c));
    let next_pos = match pos {
        Some(p) => (p as isize + delta).rem_euclid(enabled.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => enabled.len() - 1,
    };
    Some(enabled[next_pos])
}

pub(crate) fn placement_from_side_align(
    side: rune::Side,
    align: rune::Align,
) -> crate::types::Placement {
    use crate::types::Placement;
    match (side, align) {
        (rune::Side::Top, rune::Align::End) => Placement::TopRight,
        (rune::Side::Top, rune::Align::Center) => Placement::Top,
        (rune::Side::Top, _) => Placement::TopLeft,
        (rune::Side::Bottom, rune::Align::End) => Placement::BottomRight,
        (rune::Side::Bottom, rune::Align::Center) => Placement::Bottom,
        _ => Placement::BottomLeft,
    }
}

pub(crate) fn render_cascader_empty(cx: &UiCtx, msg: String, slot: Option<Slot>) -> El {
    let theme = cx.theme();
    if let Some(s) = slot {
        rune::col().w_full().py(16.0).center().child(s.render_el(cx))
    } else {
        rune::col()
            .w_full()
            .py(16.0)
            .px(16.0)
            .center()
            .gap(4.0)
            .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
            .child(
                text(msg)
                    .font(theme.font_sm())
                    .color(theme.color_text_disabled),
            )
    }
}
