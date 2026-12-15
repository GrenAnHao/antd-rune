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
pub mod file_picker;
pub mod locale;
pub mod shortcuts;

pub use locale::{
    CommandPaletteLocale, ContextMenuLocale, DataGridLocale, DesktopLocale, DockWorkspaceLocale,
    FilePickerLocale, ShortcutLocale, WindowChromeLocale,
};
