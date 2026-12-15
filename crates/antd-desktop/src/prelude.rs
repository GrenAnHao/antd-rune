//! Convenience prelude for `antd-desktop`, re-exporting `antd-primitives` and all desktop
//! productivity suites.

pub use antd_primitives::prelude::*;

pub use crate::{
    CaptionStyle, CommandPalette, CommandPaletteLocale, CommandSpec, ContextMenu,
    ContextMenuActionFn, ContextMenuArea, ContextMenuCheckFn, ContextMenuExt, ContextMenuItem,
    ContextMenuLocale, ContextMenuOpenFn, ContextMenuPart, ContextMenuSelectFn, DataGridLocale,
    DesktopLocale, DirectoryPicker, DockPanel, DockPanelPart, DockTab, DockTabState,
    DockWorkspaceLocale, DropHoverState, FileDropZone, FilePicker, FilePickerLocale, FuzzyMatch,
    GridAlign, GridCellRender, GridColumn, GridColumnResizeFn, GridCopyFn, GridFilterChangeFn,
    GridFilterFn, GridFilterOption, GridPin, GridPinChangeFn, GridRowDisabledFn, GridRowKeyFn,
    GridRows, GridSelectionChangeFn, GridSelectionUpdate, GridSortChangeFn, GridSortOrder,
    GridSortState, GridSorter, GridTextFn, KeyChord, PathInput, PathPickerMode,
    PickerValidationError, PlatformTarget, SashDragStep, ShortcutBinding, ShortcutConflict,
    ShortcutLocale, ShortcutRegistry, ShortcutScope, SplitAxis, SplitWorkspace, SplitWorkspacePart,
    StandardEditAction, TitleBar, VirtualDataGrid, WindowActionFn, WindowChromeLocale,
    WindowChromePart, WindowFrame, WorkspaceNode, apply_sash_drag_step, compute_auto_fit_width,
    copy_selection_to_host, effective_split_ratios, fuzzy_match_score, is_copy_shortcut,
    normalize_path, normalize_path_str, normalize_ratios, serialize_selection_tsv,
    snap_threshold,
};
