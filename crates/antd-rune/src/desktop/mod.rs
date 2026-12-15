//! Native desktop widget suite for `antd-rune`.
//!
//! This module group implements desktop-first productivity components (custom window chrome,
//! pointer-anchored context menus, scoped shortcut registry, command palette, native host-backed
//! file/folder pickers, virtual data grid, and split/dock workspace) using only core foundation
//! layers (`context`, `store`, `host`, `theme`, `locale`, `primitives`, `icons`, `types`, `motion`,
//! and `overlay`) so it remains cleanly extractable into a dedicated `antd-desktop` crate.
//!
//! All built-in UI strings, tooltips, accessibility labels, and count formatters are driven lazily
//! through [`DesktopLocale`] (via [`UiCtx::locale_ext`](crate::UiCtx::locale_ext)), with automatic
//! `en-US` / `zh-CN` derivation and full override support through [`AntLocale::with_ext`](crate::AntLocale::with_ext)
//! and [`ConfigProvider::locale`](crate::ConfigProvider::locale).

pub mod command_palette;
pub mod context_menu;
pub mod data_grid;
pub mod dock;
pub mod file_picker;
pub mod locale;
pub mod shortcuts;
pub mod window_chrome;

pub use command_palette::{CommandPalette, CommandSpec, FuzzyMatch, fuzzy_match_score};
pub use context_menu::{
    ContextMenu, ContextMenuActionFn, ContextMenuArea, ContextMenuCheckFn, ContextMenuExt,
    ContextMenuItem, ContextMenuOpenFn, ContextMenuPart, ContextMenuSelectFn, StandardEditAction,
};
pub use data_grid::{
    GridAlign, GridCellRender, GridColumn, GridColumnResizeFn, GridCopyFn, GridFilterChangeFn,
    GridFilterFn, GridFilterOption, GridPin, GridPinChangeFn, GridRowDisabledFn, GridRowKeyFn,
    GridRows, GridSelectionChangeFn, GridSelectionUpdate, GridSortChangeFn, GridSortOrder,
    GridSortState, GridSorter, GridTextFn, VirtualDataGrid, compute_auto_fit_width,
    copy_selection_to_host, is_copy_shortcut, serialize_selection_tsv,
};
pub use dock::{
    DockPanel, DockPanelPart, DockTab, DockTabState, SashDragStep, SplitAxis, SplitWorkspace,
    SplitWorkspacePart, WorkspaceNode, apply_sash_drag_step, effective_split_ratios,
    normalize_ratios, snap_threshold,
};
pub use file_picker::{
    DirectoryPicker, DropHoverState, FileDropZone, FilePicker, PathInput, PathPickerMode,
    PickerValidationError, normalize_path, normalize_path_str,
};
pub use locale::{
    CommandPaletteLocale, ContextMenuLocale, DataGridLocale, DesktopLocale, DockWorkspaceLocale,
    FilePickerLocale, ShortcutLocale, WindowChromeLocale,
};
pub use shortcuts::{
    KeyChord, PlatformTarget, ShortcutBinding, ShortcutConflict, ShortcutRegistry, ShortcutScope,
};
pub use window_chrome::{
    CaptionStyle, TitleBar, WindowActionFn, WindowChromePart, WindowFrame,
};
