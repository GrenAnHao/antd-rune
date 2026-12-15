//! Nested split-pane and tabbed dock workspace suite (`SplitWorkspace`, `DockPanel`, `WorkspaceNode`).
//!
//! # Features
//! - Recursive horizontal and vertical [`WorkspaceNode`] layout snapshots with `serde` JSON
//!   serialization/deserialization ([`WorkspaceNode::to_json`] / [`WorkspaceNode::from_json`]).
//! - Zero-drift [`DragSession`](crate::primitives::DragSession) sash dragging with `Escape`
//!   cancellation, double-click ratio reset to `default_ratios`, and min-threshold snap collapse.
//! - Multi-tabbed [`DockPanel`] headers with closable tabs, collapse toggle, single-panel
//!   maximize/restore, `.frame_motion(Anim::INSTANT)` + dual-axis clipping, and lazy
//!   [`DesktopLocale::dock_workspace`](crate::desktop::DesktopLocale) tooltips.
//!
//! # Example
//!
//! ```rust
//! use antd_rune::desktop::dock::{
//!     DockTabState, SplitAxis, SplitWorkspace, WorkspaceNode,
//! };
//! use antd_rune::prelude::*;
//!
//! let layout = WorkspaceNode::split(
//!     "main",
//!     SplitAxis::Horizontal,
//!     vec![
//!         WorkspaceNode::dock("nav", vec![DockTabState::new("files", "Explorer")]),
//!         WorkspaceNode::dock("editor", vec![DockTabState::new("lib", "lib.rs").closable(false)]),
//!     ],
//! )
//! .with_ratios(vec![0.3, 0.7])
//! .with_min_sizes(vec![120.0, 240.0])
//! .with_collapsible(vec![true, false]);
//!
//! let cx = UiCtx::standalone(&AntTheme::ide_dense());
//! let _el = SplitWorkspace::new("ide", layout)
//!     .tab_content("files", "Project files")
//!     .tab_content("lib", "pub mod dock;")
//!     .build(&cx);
//! ```

pub mod layout;
pub mod panel;
pub mod workspace;
#[cfg(test)]
mod tests;

pub use layout::{
    DockTabState, SashDragStep, SplitAxis, WorkspaceNode, apply_sash_drag_step,
    effective_split_ratios, normalize_ratios, snap_threshold,
};
pub use panel::{DockPanel, DockPanelPart, DockTab};
pub use workspace::{SplitWorkspace, SplitWorkspacePart};
