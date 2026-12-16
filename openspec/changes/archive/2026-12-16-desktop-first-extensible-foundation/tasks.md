# Tasks

## 0. Clean Working-Tree Baseline Precondition

- [x] 0.1 Settle and commit all pre-existing in-flight working-tree edits so `git status --porcelain` (excluding `openspec/`) is completely clean and `cargo test --workspace` passes before starting the global `UiCtx` migration

## 1. Theme Density, Open Custom Tokens & Universal i18n Locale Engine

- [x] 1.1 Implement `DensityProfile` (`Standard`, `Compact`, `DesktopCompact`, `IdeDense`) scaling and `AntTheme::font_tabular` in `crates/antd-rune/src/theme/density.rs`, wire them into `ThemeConfig` / `ConfigProvider` / `AntTheme` (keeping `theme/token.rs` under 800 lines), and verify height/spacing scaling, dark-mode composition, and tabular numeral style metrics via `cargo test -p antd-rune theme::density`
- [x] 1.2 Implement `CustomToken` trait and `ThemeExtensions` (`TypeId` registry + lazy fallback derivation) in `crates/antd-rune/src/theme/ext.rs` with rustdoc usage examples, re-export in `antd_rune::prelude`, and verify Light/Dark/Primary re-derivation and unregistered safe fallback via `cargo test -p antd-rune theme::ext`
- [x] 1.3 Implement `AntLocale` (built-in `en-US` and `zh-CN` packs covering all built-in widgets, calendar weekday/month/first-day-of-week rules, and count formatters) plus `CustomLocale` / `LocaleExtensions` under `crates/antd-rune/src/locale/` (`mod.rs`, `en_us.rs`, `zh_cn.rs`, `ext.rs`), wire `.locale(...)` into `ConfigProvider`, and verify built-in packs, template formatters, and `CustomLocale` language-tag derivation via `cargo test -p antd-rune locale`

## 2. Scoped `WidgetStore`, `DesktopHost` & Unified `UiCtx` Foundation

- [x] 2.1 Implement instance-isolated `WidgetStore` (`Rc<RefCell<...>>` handle, scoped key pathing, controlled/uncontrolled state helper, and frame-epoch GC with configurable grace window and persistent-scope opt-in) in `crates/antd-rune/src/store.rs`, and verify dual-instance key isolation, controlled override, and 1000-key unmount reclamation via `cargo test -p antd-rune store`
- [x] 2.2 Implement pure-Rust `DesktopHost` provider traits (`FileDialogProvider`, `ClipboardProvider`, `WindowControlProvider`) and scriptable `HeadlessHost` in `crates/antd-rune/src/host.rs` alongside an optional `native-host` Cargo feature boundary in `crates/antd-rune/Cargo.toml`, and verify popup-free default builds plus mock file/window dispatch via `cargo test -p antd-rune host`
- [x] 2.3 Implement `UiCtx` (`theme`, `locale`, 4-tier `OverlaySink`, `store`, `host`, `with_theme`, `with_locale`, `with_scope`, and `cx.memo` overlay slice capture/replay) in `crates/antd-rune/src/context.rs` and update `AntApp` / `AppFeedback` (`app_root.rs`, `overlay.rs` using `cx.locale()` for modal action buttons), verifying nested sub-theme/sub-locale overlay emission, 4-tier z-order, and `cx.memo` cache-hit overlay replay via `cargo test -p antd-rune context`

## 3. Public Primitives & Three-Tier Customization Contracts

- [x] 3.1 Implement and publish `MotionPrimitives` (`popup_transition`, `modal_transition`, `drawer_transition`, `animated_disclosure_box`, `slide_anim`), `PopupTriggerController`, `FieldChrome`, `PopupFrame`, `ConcentricRing`, and `CircularArc` under `crates/antd-rune/src/primitives/` with rustdoc, move trigger-width measurement into `WidgetStore`, and verify `theme.motion = true/false` transitions plus 4-variant focus chrome via headless `Runtime` tests (`cargo test -p antd-rune primitives`)
- [x] 3.2 Implement headless `SelectionModel` (single, `Ctrl/Cmd` toggle, `Shift` range, arrow cursor, typeahead) and zero-drift `DragSession` (`Phase::Down` snapshot + `Escape` rollback) under `crates/antd-rune/src/primitives/`, and verify Shift/Ctrl multi-select sequences and Escape drag rollback via `cargo test -p antd-rune primitives`
- [x] 3.3 Implement `IconSource` (`Static`, `Dynamic`, `Custom`), `Slot` (`Text` + `&UiCtx -> El` custom renderer), and `PartModifiers<P>` (`.map_root` / `.map_part`) under `crates/antd-rune/src/primitives/`, and verify `From<&str>` / `From<&'static Icon>` ergonomics and part modifier composition via `cargo test -p antd-rune primitives`
- [x] 3.4 Implement `RuneTestHarness` (multi-frame press/drag-Escape/hover-bridge drivers, `assert_no_duplicate_keys` / `assert_no_sticky_mouse_focus` / `assert_motion_curve_and_zero_fps_idle` / `assert_store_gc_clean`, 8-way Theme×Density×Locale matrix runner, and BOM-free UTF-8 `--script` JSON builder) under `crates/antd-rune/src/testing/` (gated by `#[cfg(test)]` / `testing` feature), and verify all harness assertions via `cargo test -p antd-rune testing`

## 4. Component Migration & i18n Part A (General, Other, Layout, Feedback)

- [x] 4.1 Migrate `general/` (`Button`, `FloatButton`, `Icon`, `Typography`) and `other/` (`Affix`, `BorderBeam`, `ConfigProvider`) to `.build(&UiCtx)`, replace `thread_local!` caches in `float_button.rs`, `typography_extra.rs`, and `wave.rs` with `cx.store()`, migrate `Typography` copy/edit/expand tooltips to lazy `cx.locale()`, wire `IconSource` and `Button` part modifiers, and verify `general`/`other` `en-US` & `zh-CN` tests pass with zero remaining `thread_local!` macros
- [x] 4.2 Mechanically migrate `layout/` (`Divider`, `Flex`, `Grid`, `Layout`, `Masonry`, `Space`, `Splitter`) and `feedback/` (`Alert`, `Drawer`, `Message`, `Modal`, `Notification`, `Popconfirm`, `Progress`, `Result`, `Skeleton`, `Spin`, `Watermark`) to `.build(&UiCtx)`, remove `thread_local!` from `layout.rs`, `splitter_bar.rs`, `alert.rs`, and `popconfirm.rs`, switch `Modal`, `Drawer`, and `Popconfirm` default labels/a11y copy to lazy `cx.locale()`, and verify headless `Runtime` + locale-switch tests pass without premature structural churn

## 5. Component Migration & i18n Part B (Navigation, Data Entry, Data Display)

- [x] 5.1 Mechanically migrate `navigation/` (`Anchor`, `Breadcrumb`, `Dropdown`, `Menu`, `Pagination`, `Steps`, `Tabs`) to `.build(&UiCtx)` (splitting >750-line files as needed to keep all `.rs` files `< 800` lines), replace all 6 `navigation/*.rs` `thread_local!` caches with `cx.store()`, wire `IconSource`, migrate `Pagination` copy/templates to `cx.locale()`, and verify `navigation` existing headless and `zh-CN`/`en-US` tests pass
- [x] 5.2 Mechanically migrate all 18 `data_entry/` components to `.build(&UiCtx)` on top of `primitives::FieldChrome`, remove all 17 `data_entry/*.rs` `thread_local!` maps in favor of `cx.store()`, switch `Select`, `Cascader`, `TreeSelect`, `DatePicker`, `RangePicker`, `TimePicker`, `Transfer`, `Upload`, and `Form` default placeholders/calendar headers/button copy to lazy `cx.locale()`, wire `InputPart` benchmark modifiers on `Input` plus `Upload` `cx.host().pick_files(...)`, and verify headless focus-chrome, mock host file-picker, and `zh-CN`/`en-US` tests pass
- [x] 5.3 Mechanically migrate all 21 `data_display/` components to `.build(&UiCtx)`, remove all 10 `data_display/*.rs` `thread_local!` maps, migrate `Empty`, `Table` (sort/filter/empty), `Calendar`, `Tour`, `Image`, and `QRCode` copy to lazy `cx.locale()`, update `TableColumn::render` to pass `&UiCtx`, and verify via headless `Runtime` tests (nested `Select` popup in `Table` cell + `zh-CN`/`en-US` switch across data-display widgets) plus a scan confirming zero `thread_local!` usages remain in `crates/antd-rune/src/`

## 6. Examples, Docs, Governance & End-to-End Verification

- [x] 6.1 Migrate `examples/antd-gallery` (using `cx.memo`, wiring live navbar `中文 / English` toggle to `AntLocale::zh_cn()` / `AntLocale::en_us()`, and showcasing `IdeDense` density / custom `Slot` rendering) and `examples/antd-pro` to `UiCtx` + `WidgetStore` + `.build(&cx)`, update `docs/REACT_TO_ANTD_RUNE.md` for `UiCtx`, `AntLocale`/`CustomLocale`, and extension APIs, and verify `cargo check --workspace --all-targets` succeeds with 0 compiler warnings and every `.rs` file strictly `< 800` lines
- [x] 6.2 Add `tier2-desktop` exemption handling to `tools/parity` (strictly restricted to desktop-only density/suite additions, preserving `.ref/ant-design` v6.7.3 & `coverage.md` enforcement across all 71 standard components) and update `AGENTS.md`, verifying `uv run --project tools/parity parity check` passes
- [x] 6.3 Execute full workspace automated Rune verification (`cargo test --workspace` including `RuneTestHarness` Theme×Density×Locale matrix and `WidgetStore` GC sweeps across `antd-gallery` / `antd-pro`, plus automated BOM-free `--script` playback and DX12 `--snap` / `--strip` captures under `--profile test-quick --features dev-knobs`) to verify visual fidelity, overlay stacking, and 0-FPS idle behavior

## Workflow follow-up

- Archive the change with `/opsx-archive` after implementation and visual/headless verification gates pass.