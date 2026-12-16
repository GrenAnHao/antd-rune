# Tasks

## 1. Desktop Module Scaffold & Extensible `DesktopLocale`

- [x] 1.1 Create `crates/antd-rune/src/desktop/mod.rs` and `desktop/locale.rs` implementing `DesktopLocale` (`CustomLocale` extension with complete `en-US` and `zh-CN` copy + count formatters for all 6 desktop capabilities), document custom override examples in rustdoc, and verify automatic `en-US` / `zh-CN` resolution and custom overrides via `cargo test -p antd-rune desktop::locale`

## 2. Custom Window Chrome & Arbitrary-Region Context Menu

- [x] 2.1 Implement `TitleBar` and `WindowFrame` in `crates/antd-rune/src/desktop/window_chrome.rs` (drag spacer vs interactive slots, Windows/macOS caption styles, focus/unfocused tinting, `DesktopHost` window actions, and localized caption tooltips/a11y labels), document usage, and verify interactive slot isolation, host action dispatch, and `en-US`/`zh-CN` tooltip switching via headless `Runtime` tests (`cargo test -p antd-rune desktop::window_chrome`)
- [x] 2.2 Implement pointer-anchored `ContextMenu`, cascading submenus, checkable/radio items, preset localized edit actions (`Cut`/`Copy`/`Paste`/`Select All`), and viewport-edge flip logic in `crates/antd-rune/src/desktop/context_menu.rs` with rustdoc, and verify right-click coordinate clamping, keyboard submenu traversal, focus return, and Chinese/English edit labels via headless `Runtime` tests (`cargo test -p antd-rune desktop::context_menu`)

## 3. Cross-Platform Shortcut Registry & Localized Command Palette

- [x] 3.1 Implement `KeyChord`, platform-aware display formatting (`Ctrl+Shift+K` vs `⌘⇧K`), conflict detection, and focus-scoped `ShortcutRegistry` in `crates/antd-rune/src/desktop/shortcuts.rs` with rustdoc, and verify scoped-over-global precedence, conflict reporting, and Windows/macOS chord formatting via `cargo test -p antd-rune desktop::shortcuts`
- [x] 3.2 Implement fuzzy-searchable `CommandPalette` (LRU recent commands in `WidgetStore`, category headers, keyboard loop, and `DesktopLocale`-driven placeholder/empty/group copy) in `crates/antd-rune/src/desktop/command_palette.rs` with rustdoc, and verify `Mod+K` invocation, fuzzy filtering, `Enter` execution, and locale switching via headless `Runtime` tests (`cargo test -p antd-rune desktop::command_palette`)

## 4. Native Host-Backed File Pickers & Drop Zone

- [x] 4.1 Implement `FilePicker`, `DirectoryPicker`, `PathInput`, and `FileDropZone` (backed by `UiCtx::host()`, extension/count validation, drag-hover highlight, and `DesktopLocale` copy) in `crates/antd-rune/src/desktop/file_picker.rs` with rustdoc, and verify mocked host path picking, disallowed-extension drop rejection, and `en-US`/`zh-CN` copy switching via headless `Runtime` tests (`cargo test -p antd-rune desktop::file_picker`)

## 5. High-Density `VirtualDataGrid` & `SplitWorkspace` / `DockPanel`

- [x] 5.1 Implement `VirtualDataGrid` under `crates/antd-rune/src/desktop/data_grid/` (`mod.rs`, `header_resize.rs`, `virtual_body.rs`, `clipboard.rs`, each `< 800` lines) supporting 100k-row virtual scrolling, sticky header, left/right pinned columns, `DragSession` zero-drift column resize + Escape rollback, `SelectionModel` Shift/Mod range selection, `Mod+C` TSV clipboard export, `&UiCtx` inline cell slots, and `DesktopLocale` status/sort copy; verify 100k-row bounded rendering, Escape resize rollback, TSV copy, nested cell `Select` popup, and localized selection count via `cargo test -p antd-rune desktop::data_grid`
- [x] 5.2 Implement `SplitWorkspace` and `DockPanel` under `crates/antd-rune/src/desktop/dock/` (nested splits, double-click sash reset, min-threshold snap collapse with `.frame_motion(Anim::INSTANT)` and dual-axis clip, tabbed dock headers, `serde` layout snapshot round-trip, and `DesktopLocale` action tooltips) with rustdoc, and verify double-click reset, snap collapse, layout JSON round-trip, and localized tooltips via headless `Runtime` tests (`cargo test -p antd-rune desktop::dock`)

## 6. Gallery/Pro Showcase Integration & End-to-End Desktop Verification

- [x] 6.1 Add interactive Desktop capability pages to `examples/antd-gallery` (registered as `tier2-desktop` in `tools/parity`) and upgrade `examples/antd-pro` to showcase `VirtualDataGrid`, `ContextMenu`, and `CommandPalette` with live `zh-CN` / `en-US` locale switching, verifying `cargo check --workspace --all-targets` passes with 0 warnings and all `.rs` files `< 800` lines
- [x] 6.2 Build an automated desktop end-to-end Rune regression suite (combining `RuneTestHarness` 8-way Theme×`IdeDense`×Locale matrix tests, `HeadlessHost` clipboard/file/window action assertions, 100k-row `VirtualDataGrid` node-budget checks, and automated BOM-free `--script` playback producing DX12 `--snap` & `--strip` filmstrips via `--profile test-quick --features dev-knobs`) and verify `cargo test --workspace` and `uv run --project tools/parity parity check` pass with 0-FPS idle compliance

## Workflow follow-up

- Archive the change with `/opsx-archive` after implementation and desktop verification gates pass.