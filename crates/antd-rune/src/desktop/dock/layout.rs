//! Serializable recursive split/dock layout tree (`WorkspaceNode`) and pure tree manipulation helpers.

use serde::{Deserialize, Serialize};

const RATIO_EPS: f32 = 1e-6;
const DEFAULT_SNAP_THRESHOLD_PX: f32 = 24.0;

fn default_true() -> bool {
    true
}

/// Primary layout axis of a [`WorkspaceNode::Split`] container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SplitAxis {
    #[default]
    Horizontal,
    Vertical,
}

impl SplitAxis {
    /// Returns `true` when panes are arranged side by side (`Horizontal`).
    #[inline]
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Horizontal)
    }

    /// Returns `true` when panes are stacked top to bottom (`Vertical`).
    #[inline]
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Vertical)
    }

    /// Returns the orthogonal split axis.
    #[inline]
    pub const fn flip(self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
        }
    }
}

/// Serializable metadata for a single tab inside a [`WorkspaceNode::Dock`] pane.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DockTabState {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default = "default_true")]
    pub closable: bool,
}

impl DockTabState {
    /// Creates a closable tab descriptor with the given `id` and display `title`.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), closable: true }
    }

    /// Sets whether the user can close this tab from the dock header.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

/// Drag-start snapshot used by `SplitWorkspace` to perform zero-drift sash drags and Escape rollback.
#[derive(Clone, Debug, PartialEq)]
pub struct SashDragStep {
    pub start_ratios: Vec<f32>,
    pub start_collapsed: Vec<bool>,
    pub start_eff_i: f32,
    pub available_px: f32,
}

/// Recursive serializable layout tree representing nested horizontal/vertical splits and tabbed dock panes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WorkspaceNode {
    /// Multi-pane resizable split container along [`SplitAxis`].
    Split {
        id: String,
        axis: SplitAxis,
        ratios: Vec<f32>,
        default_ratios: Vec<f32>,
        #[serde(default)]
        min_sizes: Vec<f32>,
        #[serde(default)]
        collapsible: Vec<bool>,
        #[serde(default)]
        collapsed: Vec<bool>,
        children: Vec<WorkspaceNode>,
    },
    /// Tabbed tool-panel leaf pane.
    Dock {
        id: String,
        tabs: Vec<DockTabState>,
        #[serde(default)]
        active_tab: String,
        #[serde(default)]
        maximized: bool,
    },
}

impl WorkspaceNode {
    /// Constructs a `Split` node with normalized equal `ratios` and `default_ratios`.
    pub fn split(id: impl Into<String>, axis: SplitAxis, mut children: Vec<WorkspaceNode>) -> Self {
        for child in &mut children {
            child.normalize();
        }
        let n = children.len();
        let equal = normalize_ratios(&[], n);
        Self::Split {
            id: id.into(),
            axis,
            ratios: equal.clone(),
            default_ratios: equal,
            min_sizes: vec![0.0; n],
            collapsible: vec![false; n],
            collapsed: vec![false; n],
            children,
        }
    }

    /// Constructs a `Dock` leaf node, selecting the first tab if `tabs` is non-empty.
    pub fn dock(id: impl Into<String>, tabs: Vec<DockTabState>) -> Self {
        let active_tab = tabs.first().map(|t| t.id.clone()).unwrap_or_default();
        Self::Dock { id: id.into(), tabs, active_tab, maximized: false }
    }

    /// Sets both current `ratios` and `default_ratios` (normalized to sum to `1.0`) on a `Split`.
    pub fn with_ratios(mut self, ratios: Vec<f32>) -> Self {
        if let Self::Split { ratios: cur, default_ratios, children, .. } = &mut self {
            let norm = normalize_ratios(&ratios, children.len());
            *cur = norm.clone();
            *default_ratios = norm;
        }
        self
    }

    /// Sets only current `ratios` (preserving `default_ratios`) on a `Split`.
    pub fn with_current_ratios(mut self, ratios: Vec<f32>) -> Self {
        if let Self::Split { ratios: cur, children, .. } = &mut self {
            *cur = normalize_ratios(&ratios, children.len());
        }
        self
    }

    /// Sets only `default_ratios` (used on double-click sash reset) on a `Split`.
    pub fn with_default_ratios(mut self, default_ratios: Vec<f32>) -> Self {
        if let Self::Split { default_ratios: def, children, .. } = &mut self {
            *def = normalize_ratios(&default_ratios, children.len());
        }
        self
    }

    /// Configures per-pane minimum logical pixel sizes along the split axis.
    pub fn with_min_sizes(mut self, min_sizes: Vec<f32>) -> Self {
        if let Self::Split { min_sizes: mins, children, .. } = &mut self {
            *mins = normalize_min_sizes(&min_sizes, children.len());
        }
        self
    }

    /// Configures which panes support collapsing (by drag snap-threshold or toggle trigger).
    pub fn with_collapsible(mut self, collapsible: Vec<bool>) -> Self {
        if let Self::Split { collapsible: cols, children, .. } = &mut self {
            *cols = resize_bools(&collapsible, children.len(), false);
        }
        self
    }

    /// Sets initial collapsed flags for panes in a `Split`.
    pub fn with_collapsed(mut self, collapsed: Vec<bool>) -> Self {
        if let Self::Split { collapsed: col, children, .. } = &mut self {
            *col = resize_bools(&collapsed, children.len(), false);
            ensure_one_uncollapsed(col);
        }
        self
    }

    /// Sets the active tab id on a `Dock` node (falling back to the first tab if absent).
    pub fn with_active_tab(mut self, tab_id: impl Into<String>) -> Self {
        if let Self::Dock { tabs, active_tab, .. } = &mut self {
            let wanted = tab_id.into();
            if tabs.iter().any(|t| t.id == wanted) {
                *active_tab = wanted;
            } else {
                *active_tab = tabs.first().map(|t| t.id.clone()).unwrap_or_default();
            }
        }
        self
    }

    /// Sets the maximized flag on a `Dock` node.
    pub fn with_maximized(mut self, maximized: bool) -> Self {
        if let Self::Dock { maximized: max, .. } = &mut self {
            *max = maximized;
        }
        self
    }

    /// Serializes the layout tree to a JSON snapshot string.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserializes a JSON layout snapshot and normalizes invariants across the tree.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let mut node: Self = serde_json::from_str(json)?;
        node.normalize();
        Ok(node)
    }

    /// Returns this node's identifier.
    pub fn id(&self) -> &str {
        match self {
            Self::Split { id, .. } | Self::Dock { id, .. } => id,
        }
    }

    /// Finds a node anywhere in the tree by `id`.
    pub fn find(&self, id: &str) -> Option<&WorkspaceNode> {
        if self.id() == id {
            return Some(self);
        }
        if let Self::Split { children, .. } = self {
            return children.iter().find_map(|c| c.find(id));
        }
        None
    }

    /// Mutably finds a node anywhere in the tree by `id`.
    pub fn find_mut(&mut self, id: &str) -> Option<&mut WorkspaceNode> {
        if self.id() == id {
            return Some(self);
        }
        if let Self::Split { children, .. } = self {
            return children.iter_mut().find_map(|c| c.find_mut(id));
        }
        None
    }

    /// Returns the first `Dock` node currently marked `maximized == true`, if any.
    pub fn find_maximized_dock(&self) -> Option<&WorkspaceNode> {
        match self {
            Self::Dock { maximized: true, .. } => Some(self),
            Self::Dock { .. } => None,
            Self::Split { children, .. } => children.iter().find_map(Self::find_maximized_dock),
        }
    }

    /// Computes effective visible ratios for a `Split` node after accounting for `collapsed` panes.
    pub fn effective_ratios(&self) -> Option<Vec<f32>> {
        match self {
            Self::Split { ratios, collapsed, .. } => Some(effective_split_ratios(ratios, collapsed)),
            Self::Dock { .. } => None,
        }
    }

    /// Normalizes ratios, vector lengths, collapse invariants, and active tabs across the tree.
    pub fn normalize(&mut self) {
        match self {
            Self::Split {
                ratios, default_ratios, min_sizes, collapsible, collapsed, children, ..
            } => {
                for child in children.iter_mut() {
                    child.normalize();
                }
                let n = children.len();
                *default_ratios = normalize_ratios(default_ratios, n);
                *ratios = if ratios.is_empty() {
                    default_ratios.clone()
                } else {
                    normalize_ratios(ratios, n)
                };
                *min_sizes = normalize_min_sizes(min_sizes, n);
                *collapsible = resize_bools(collapsible, n, false);
                *collapsed = resize_bools(collapsed, n, false);
                ensure_one_uncollapsed(collapsed);
            }
            Self::Dock { tabs, active_tab, .. } => {
                if tabs.is_empty() {
                    active_tab.clear();
                } else if !tabs.iter().any(|t| t.id == *active_tab) {
                    *active_tab = tabs[0].id.clone();
                }
            }
        }
    }

    /// Replaces the normalized `ratios` of the split matching `split_id`.
    pub fn set_split_ratios(&mut self, split_id: &str, new_ratios: Vec<f32>) -> bool {
        let Some(Self::Split { ratios, children, .. }) = self.find_mut(split_id) else {
            return false;
        };
        let normalized = normalize_ratios(&new_ratios, children.len());
        if *ratios == normalized {
            return false;
        }
        *ratios = normalized;
        true
    }

    /// Resets adjacent panes `(sash_index, sash_index + 1)` in `split_id` to their
    /// `default_ratios` proportion and expands either pane if collapsed.
    pub fn reset_split(&mut self, split_id: &str, sash_index: usize) -> bool {
        let Some(Self::Split { ratios, default_ratios, collapsed, children, .. }) =
            self.find_mut(split_id)
        else {
            return false;
        };
        let n = children.len();
        if sash_index + 1 >= n {
            return false;
        }
        *default_ratios = normalize_ratios(default_ratios, n);
        *ratios = normalize_ratios(ratios, n);
        *collapsed = resize_bools(collapsed, n, false);

        if n == 2 {
            let changed = *ratios != *default_ratios || collapsed[0] || collapsed[1];
            *ratios = default_ratios.clone();
            collapsed[0] = false;
            collapsed[1] = false;
            return changed;
        }

        let j = sash_index + 1;
        let pair_sum = ratios[sash_index] + ratios[j];
        let def_pair = default_ratios[sash_index] + default_ratios[j];
        let (target_i, target_j) = if def_pair > RATIO_EPS {
            (pair_sum * (default_ratios[sash_index] / def_pair), pair_sum * (default_ratios[j] / def_pair))
        } else {
            (pair_sum * 0.5, pair_sum * 0.5)
        };
        let changed = (ratios[sash_index] - target_i).abs() > RATIO_EPS
            || (ratios[j] - target_j).abs() > RATIO_EPS
            || collapsed[sash_index]
            || collapsed[j];
        ratios[sash_index] = target_i;
        ratios[j] = target_j;
        collapsed[sash_index] = false;
        collapsed[j] = false;
        changed
    }

    /// Recursively resets every split node in the tree to its `default_ratios` and expands all panes.
    pub fn reset_all_splits(&mut self) -> bool {
        let Self::Split { ratios, default_ratios, collapsed, children, .. } = self else {
            return false;
        };
        let n = children.len();
        *default_ratios = normalize_ratios(default_ratios, n);
        let mut changed = *ratios != *default_ratios || collapsed.iter().any(|&c| c);
        *ratios = default_ratios.clone();
        *collapsed = vec![false; n];
        for child in children {
            changed |= child.reset_all_splits();
        }
        changed
    }

    /// Toggles the collapsed state of `pane_index` inside `split_id`.
    pub fn toggle_collapse(&mut self, split_id: &str, pane_index: usize) -> bool {
        let Some(Self::Split { collapsed, .. }) = self.find(split_id) else {
            return false;
        };
        let Some(&currently_collapsed) = collapsed.get(pane_index) else {
            return false;
        };
        self.set_collapsed(split_id, pane_index, !currently_collapsed)
    }

    /// Explicitly sets `collapsed[pane_index]` inside `split_id`, enforcing `collapsible` and
    /// ensuring at least one pane remains expanded.
    pub fn set_collapsed(&mut self, split_id: &str, pane_index: usize, want_collapsed: bool) -> bool {
        let Some(Self::Split { ratios, default_ratios, collapsible, collapsed, children, .. }) =
            self.find_mut(split_id)
        else {
            return false;
        };
        let n = children.len();
        if pane_index >= n {
            return false;
        }
        *default_ratios = normalize_ratios(default_ratios, n);
        *ratios = normalize_ratios(ratios, n);
        *collapsible = resize_bools(collapsible, n, false);
        *collapsed = resize_bools(collapsed, n, false);

        if collapsed[pane_index] == want_collapsed {
            return false;
        }
        if want_collapsed {
            if !collapsible[pane_index] || collapsed.iter().filter(|&&c| !c).count() <= 1 {
                return false;
            }
            collapsed[pane_index] = true;
            return true;
        }

        collapsed[pane_index] = false;
        // Guard against degenerate snapshots where a collapsed pane had 0 stored ratio.
        if ratios[pane_index] <= 1e-4 && n > 1 {
            let fallback = default_ratios[pane_index].max(1.0 / n as f32).min(0.8);
            let donor_sum: f32 =
                ratios.iter().enumerate().filter(|&(k, _)| k != pane_index).map(|(_, &r)| r).sum();
            if donor_sum > RATIO_EPS {
                let scale = ((1.0 - fallback) / donor_sum).max(0.0);
                for (k, r) in ratios.iter_mut().enumerate() {
                    *r = if k == pane_index { fallback } else { *r * scale };
                }
            }
        }
        true
    }

    /// Finds the parent `Split` containing child `node_id` and toggles that child's collapse state.
    pub fn toggle_collapse_by_node_id(&mut self, node_id: &str) -> bool {
        let Self::Split { id, children, .. } = self else {
            return false;
        };
        if let Some(idx) = children.iter().position(|c| c.id() == node_id) {
            let split_id = id.clone();
            return self.toggle_collapse(&split_id, idx);
        }
        children.iter_mut().any(|c| c.toggle_collapse_by_node_id(node_id))
    }

    /// Selects `tab_id` inside the `Dock` node matching `dock_id`.
    pub fn select_tab(&mut self, dock_id: &str, tab_id: &str) -> bool {
        let Some(Self::Dock { tabs, active_tab, .. }) = self.find_mut(dock_id) else {
            return false;
        };
        if active_tab == tab_id || !tabs.iter().any(|t| t.id == tab_id) {
            return false;
        }
        *active_tab = tab_id.to_owned();
        true
    }

    /// Closes `tab_id` inside `dock_id` (when `closable == true`) and updates `active_tab`.
    pub fn close_tab(&mut self, dock_id: &str, tab_id: &str) -> bool {
        let Some(Self::Dock { tabs, active_tab, .. }) = self.find_mut(dock_id) else {
            return false;
        };
        let Some(pos) = tabs.iter().position(|t| t.id == tab_id) else {
            return false;
        };
        if !tabs[pos].closable {
            return false;
        }
        let ids: Vec<&str> = tabs.iter().map(|t| t.id.as_str()).collect();
        let next = rune_headless::next_active_after_close_id(
            &ids,
            tab_id,
            (!active_tab.is_empty()).then_some(active_tab.as_str()),
        )
        .map(str::to_owned);
        tabs.remove(pos);
        *active_tab = next.unwrap_or_default();
        true
    }

    /// Appends (or replaces/activates) a tab inside `dock_id`.
    pub fn add_tab(&mut self, dock_id: &str, tab: DockTabState, activate: bool) -> bool {
        let Some(Self::Dock { tabs, active_tab, .. }) = self.find_mut(dock_id) else {
            return false;
        };
        let id = tab.id.clone();
        if let Some(existing) = tabs.iter_mut().find(|t| t.id == id) {
            *existing = tab;
        } else {
            tabs.push(tab);
        }
        if activate || active_tab.is_empty() {
            *active_tab = id;
        }
        true
    }

    /// Toggles `maximized` on `dock_id` (clearing `maximized` on all other `Dock` panes).
    pub fn toggle_maximize(&mut self, dock_id: &str) -> bool {
        let Some(Self::Dock { maximized, .. }) = self.find(dock_id) else {
            return false;
        };
        let want = !*maximized;
        self.set_maximized(dock_id, want)
    }

    /// Sets `maximized` on `dock_id` (clearing `maximized` on other `Dock` panes when `true`).
    pub fn set_maximized(&mut self, dock_id: &str, want_maximized: bool) -> bool {
        if !matches!(self.find(dock_id), Some(Self::Dock { .. })) {
            return false;
        }
        fn apply(node: &mut WorkspaceNode, target: &str, want: bool) -> bool {
            match node {
                WorkspaceNode::Dock { id, maximized, .. } => {
                    let next = if id == target {
                        want
                    } else if want {
                        false
                    } else {
                        *maximized
                    };
                    let changed = *maximized != next;
                    *maximized = next;
                    changed
                }
                WorkspaceNode::Split { children, .. } => {
                    children.iter_mut().fold(false, |acc, c| acc | apply(c, target, want))
                }
            }
        }
        apply(self, dock_id, want_maximized)
    }

    /// Applies one sash drag step on `split_id` at `sash_index`.
    pub fn apply_sash_drag(
        &mut self,
        split_id: &str,
        sash_index: usize,
        snapshot: &SashDragStep,
        raw_target_eff_i: f32,
    ) -> bool {
        apply_sash_drag_step(self, split_id, sash_index, snapshot, raw_target_eff_i)
    }
}

/// Normalizes a ratio vector of length `len` so finite non-negative entries sum to `1.0`.
pub fn normalize_ratios(raw: &[f32], len: usize) -> Vec<f32> {
    if len == 0 {
        return Vec::new();
    }
    let fallback = 1.0 / len as f32;
    let mut out: Vec<f32> = (0..len)
        .map(|i| raw.get(i).copied().filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(fallback))
        .collect();
    let sum: f32 = out.iter().sum();
    if sum <= RATIO_EPS {
        return vec![fallback; len];
    }
    for v in &mut out {
        *v /= sum;
    }
    out
}

/// Computes effective visible ratios (`0.0` for collapsed panes, normalized across open panes).
pub fn effective_split_ratios(ratios: &[f32], collapsed: &[bool]) -> Vec<f32> {
    let n = ratios.len();
    if n == 0 {
        return Vec::new();
    }
    let norm = normalize_ratios(ratios, n);
    let col = resize_bools(collapsed, n, false);
    let open_sum: f32 =
        norm.iter().enumerate().filter(|&(i, _)| !col[i]).map(|(_, &r)| r).sum();
    if open_sum <= RATIO_EPS {
        return norm;
    }
    norm.iter().enumerate().map(|(i, &r)| if col[i] { 0.0 } else { r / open_sum }).collect()
}

/// Snap-collapse threshold in logical pixels for a collapsible pane with minimum size `min_size`.
#[inline]
pub fn snap_threshold(min_size: f32) -> f32 {
    if min_size.is_finite() && min_size > 0.0 {
        min_size * 0.5
    } else {
        DEFAULT_SNAP_THRESHOLD_PX
    }
}

/// Applies a zero-drift sash drag update using the `Phase::Down` snapshot `snapshot`.
pub fn apply_sash_drag_step(
    root: &mut WorkspaceNode,
    split_id: &str,
    sash_index: usize,
    snapshot: &SashDragStep,
    raw_target_eff_i: f32,
) -> bool {
    let Some(WorkspaceNode::Split { ratios, min_sizes, collapsible, collapsed, children, .. }) =
        root.find_mut(split_id)
    else {
        return false;
    };
    let n = children.len();
    if sash_index + 1 >= n
        || snapshot.start_ratios.len() != n
        || snapshot.start_collapsed.len() != n
    {
        return false;
    }
    *min_sizes = normalize_min_sizes(min_sizes, n);
    *collapsible = resize_bools(collapsible, n, false);
    *collapsed = resize_bools(collapsed, n, false);

    let j = sash_index + 1;
    let start_eff = effective_split_ratios(&snapshot.start_ratios, &snapshot.start_collapsed);
    let pair_eff = (start_eff[sash_index] + start_eff[j]).max(0.0);
    if pair_eff <= RATIO_EPS {
        return false;
    }

    let avail = snapshot.available_px.max(1.0);
    let pair_px = pair_eff * avail;
    let target_px_i = raw_target_eff_i.clamp(0.0, pair_eff) * avail;
    let target_px_j = (pair_px - target_px_i).max(0.0);

    let (min_i, min_j) = (min_sizes[sash_index], min_sizes[j]);
    let snap_i = collapsible[sash_index] && target_px_i < snap_threshold(min_i);
    let snap_j = !snap_i && collapsible[j] && target_px_j < snap_threshold(min_j);

    let mut next_collapsed = snapshot.start_collapsed.clone();
    let mut next_ratios = snapshot.start_ratios.clone();

    if snap_i || snap_j {
        next_collapsed[sash_index] = snap_i;
        next_collapsed[j] = snap_j;
    } else {
        next_collapsed[sash_index] = false;
        next_collapsed[j] = false;
        let clamped_px_i = if min_i + min_j <= pair_px {
            target_px_i.clamp(min_i, pair_px - min_j)
        } else if min_i + min_j > 0.0 {
            pair_px * (min_i / (min_i + min_j))
        } else {
            pair_px * 0.5
        };
        let new_eff_i = (clamped_px_i / avail).clamp(0.0, pair_eff);
        let new_eff_j = (pair_eff - new_eff_i).max(0.0);
        let other_collapsed_sum: f32 = snapshot
            .start_ratios
            .iter()
            .enumerate()
            .filter(|&(k, _)| k != sash_index && k != j && next_collapsed[k])
            .map(|(_, &r)| r)
            .sum();
        let active_budget = (1.0 - other_collapsed_sum).max(1e-4);

        for (k, r) in next_ratios.iter_mut().enumerate() {
            *r = if k == sash_index {
                new_eff_i * active_budget
            } else if k == j {
                new_eff_j * active_budget
            } else if next_collapsed[k] {
                snapshot.start_ratios[k]
            } else {
                start_eff[k] * active_budget
            };
        }
        next_ratios = normalize_ratios(&next_ratios, n);
    }

    ensure_one_uncollapsed(&mut next_collapsed);
    let changed = *ratios != next_ratios || *collapsed != next_collapsed;
    *ratios = next_ratios;
    *collapsed = next_collapsed;
    changed
}

fn normalize_min_sizes(raw: &[f32], len: usize) -> Vec<f32> {
    (0..len)
        .map(|i| raw.get(i).copied().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0))
        .collect()
}

fn resize_bools(raw: &[bool], len: usize, default: bool) -> Vec<bool> {
    (0..len).map(|i| raw.get(i).copied().unwrap_or(default)).collect()
}

fn ensure_one_uncollapsed(collapsed: &mut [bool]) {
    if !collapsed.is_empty() && collapsed.iter().all(|&c| c) {
        collapsed[0] = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_workspace() -> WorkspaceNode {
        WorkspaceNode::split(
            "root-split",
            SplitAxis::Horizontal,
            vec![
                WorkspaceNode::dock(
                    "left-dock",
                    vec![
                        DockTabState::new("files", "Explorer"),
                        DockTabState::new("search", "Search").closable(false),
                    ],
                ),
                WorkspaceNode::split(
                    "right-split",
                    SplitAxis::Vertical,
                    vec![
                        WorkspaceNode::dock("editor-dock", vec![DockTabState::new("main", "main.rs")]),
                        WorkspaceNode::dock(
                            "bottom-dock",
                            vec![
                                DockTabState::new("term", "Terminal"),
                                DockTabState::new("problems", "Problems"),
                            ],
                        )
                        .with_active_tab("problems"),
                    ],
                )
                .with_ratios(vec![0.7, 0.3]),
            ],
        )
        .with_ratios(vec![0.3, 0.7])
        .with_min_sizes(vec![120.0, 200.0])
        .with_collapsible(vec![true, false])
    }

    #[test]
    fn json_snapshot_round_trip_preserves_nested_tree_ratios_collapse_and_active_tabs() {
        let mut tree = sample_workspace();
        assert!(tree.set_split_ratios("root-split", vec![0.48, 0.52]));
        assert!(tree.toggle_collapse("root-split", 0));
        assert!(tree.toggle_maximize("bottom-dock"));

        let json = tree.to_json().expect("serialize workspace");
        let restored = WorkspaceNode::from_json(&json).expect("deserialize workspace");
        assert_eq!(restored, tree);
        assert_eq!(restored.find_maximized_dock().map(WorkspaceNode::id), Some("bottom-dock"));
    }

    #[test]
    fn double_click_reset_and_three_pane_effective_ratios_work() {
        let mut tree = WorkspaceNode::split(
            "tri",
            SplitAxis::Horizontal,
            vec![
                WorkspaceNode::dock("a", vec![DockTabState::new("t1", "A")]),
                WorkspaceNode::dock("b", vec![DockTabState::new("t2", "B")]),
                WorkspaceNode::dock("c", vec![DockTabState::new("t3", "C")]),
            ],
        )
        .with_ratios(vec![0.2, 0.5, 0.3])
        .with_collapsible(vec![true, false, true]);

        assert!(tree.set_split_ratios("tri", vec![0.35, 0.35, 0.30]));
        assert!(tree.toggle_collapse("tri", 0));
        let eff = tree.find("tri").unwrap().effective_ratios().unwrap();
        assert!((eff[0] - 0.0).abs() < 1e-5);
        assert!((eff[1] - (0.35 / 0.65)).abs() < 1e-5);
        assert!((eff[2] - (0.30 / 0.65)).abs() < 1e-5);

        // Resetting sash 0 restores [0.2, 0.5] ratio pair while leaving pane C at 0.30.
        assert!(tree.reset_split("tri", 0));
        let eff_after = tree.find("tri").unwrap().effective_ratios().unwrap();
        assert!((eff_after[0] - 0.2).abs() < 1e-5);
        assert!((eff_after[1] - 0.5).abs() < 1e-5);
        assert!((eff_after[2] - 0.3).abs() < 1e-5);
    }

    #[test]
    fn drag_step_snaps_below_min_threshold_and_restores_pre_collapse_ratio() {
        let mut tree = sample_workspace();
        let snap = SashDragStep {
            start_ratios: vec![0.3, 0.7],
            start_collapsed: vec![false, false],
            start_eff_i: 0.3,
            available_px: 1000.0,
        };

        // Drag to 80px (above 60px snap threshold, below 120px min_size) -> clamps at 120px (0.12).
        assert!(tree.apply_sash_drag("root-split", 0, &snap, 0.08));
        if let Some(WorkspaceNode::Split { ratios, collapsed, .. }) = tree.find("root-split") {
            assert!(!collapsed[0]);
            assert!((ratios[0] - 0.12).abs() < 1e-4);
        }

        // Drag to 40px (below 60px snap threshold) -> snaps collapsed and preserves pre-drag 0.30.
        assert!(tree.apply_sash_drag("root-split", 0, &snap, 0.04));
        if let Some(WorkspaceNode::Split { ratios, collapsed, .. }) = tree.find("root-split") {
            assert!(collapsed[0]);
            assert!((ratios[0] - 0.30).abs() < 1e-4);
        }

        // Expanding restores exact 0.30 : 0.70.
        assert!(tree.toggle_collapse("root-split", 0));
        let eff = tree.find("root-split").unwrap().effective_ratios().unwrap();
        assert!((eff[0] - 0.30).abs() < 1e-4);
        assert!((eff[1] - 0.70).abs() < 1e-4);
    }

    #[test]
    fn tab_close_and_maximize_preserve_invariants() {
        let mut tree = sample_workspace();
        assert!(!tree.close_tab("left-dock", "search")); // non-closable
        assert!(tree.close_tab("left-dock", "files"));
        if let Some(WorkspaceNode::Dock { tabs, active_tab, .. }) = tree.find("left-dock") {
            assert_eq!(tabs.len(), 1);
            assert_eq!(active_tab, "search");
        }

        // Only one dock can be maximized at a time.
        assert!(tree.toggle_maximize("left-dock"));
        assert!(tree.toggle_maximize("bottom-dock"));
        assert_eq!(tree.find_maximized_dock().map(WorkspaceNode::id), Some("bottom-dock"));
        assert!(tree.toggle_maximize("bottom-dock"));
        assert!(tree.find_maximized_dock().is_none());
    }
}
