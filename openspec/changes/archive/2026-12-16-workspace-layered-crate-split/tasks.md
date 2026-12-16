# Tasks

## 1. Extract Foundation Crates (`antd-tokens` & `antd-primitives`)

- [x] 1.1 Create `crates/antd-tokens` moving linear-sRGB color types, 3-tier theme engine, `DensityProfile`, `ThemeExtensions`, and `AntLocale` / `LocaleExtensions` into it with workspace lint inheritance, and verify standalone compilation and unit tests via `cargo test -p antd-tokens`
- [x] 1.2 Create `crates/antd-primitives` moving `UiCtx`, `OverlaySink`, `WidgetStore`, `DesktopHost` (with optional `native-host` feature), core system icons, `primitives/*`, and `testing::RuneTestHarness` (behind an optional `testing` feature) into it, and verify standalone zero-widget compilation and automated harness tests via `cargo test -p antd-primitives --all-features`

## 2. Extract Widget Suites (`antd-widgets`, `antd-desktop`, `antd-pro-kit`)

- [x] 2.1 Create `crates/antd-widgets` housing the 71 standard components with category Cargo features (`general`, `layout`, `navigation`, `data-entry`, `data-display`, `feedback`, `other`, `full-icons`), update `tools/sync_antd_assets.py` icon output paths, and verify `cargo test -p antd-widgets` and `python tools/sync_antd_assets.py --check` (or dry-run validation) succeed
- [x] 2.2 Create `crates/antd-desktop` housing the 6 desktop-native widget suites and `DesktopLocale`, and `crates/antd-pro-kit` housing reusable enterprise composite patterns (`SchemaForm`, `ProToolbar`) with `ProLocale`, verifying cross-crate `en-US` / `zh-CN` locale propagation and headless tests via `cargo test -p antd-desktop -p antd-pro-kit`

## 3. Umbrella Facade Feature Matrix & Third-Party Extension Contract

- [x] 3.1 Refactor `crates/antd-rune` into the feature-gated umbrella facade re-exporting enabled layers in `prelude`, and verify all feature combinations (`--no-default-features`, `--features general,data-entry`, `--features desktop`, `--all-features`) compile with 0 warnings via `cargo check -p antd-rune`
- [x] 3.2 Implement a black-box external extension contract test (`crates/antd-primitives/tests/custom_widget_contract.rs`) depending only on `antd-tokens` + `antd-primitives` (`features = ["testing"]`) driven by `RuneTestHarness` (verifying `CustomToken`, `CustomLocale` 8-way Theme×Density×i18n matrix, multi-frame focus/popup motion, 0-FPS idle, and `WidgetStore` GC), author `docs/CUSTOM_WIDGET_GUIDE.md` (including Rune automated testing & `--script`/`--strip` GPU filmstrip recipes) + update `README.md` / `README.zh-CN.md` / `AGENTS.md`, and verify via `cargo test --workspace --doc` and `cargo test -p antd-primitives --features testing --test custom_widget_contract`

## 4. Full Workspace Integration Check

- [x] 4.1 Verify full workspace health across all 6 crates and 2 example apps (`cargo check --workspace --all-targets` with 0 warnings, scan confirming every `.rs` file `< 800` lines, `cargo test --workspace`, and `uv run --project tools/parity parity check`)

## Workflow follow-up

- Archive the change with `/opsx-archive` after workspace crate split and feature-matrix checks pass.