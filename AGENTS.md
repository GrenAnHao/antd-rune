---
description: Core Ant Design v6 parity, Rune GPU/interaction invariants, and workspace quality guardrails for antd-rune.
---

# antd-rune Workspace Rules

## 1. Official Ant Design 1:1 Parity
- **Source of Truth**: Always verify component APIs, tokens, spacing, states, and interaction behavior against the local official repos `.ref/ant-design` (v6.7.3) and `.ref/ant-design-icons` before coding — never guess from memory.
- **Official SVG Icons Only**: Never hand-author approximate SVG paths for Ant Design icons. Reuse official assets and sync additions via `tools/sync_antd_assets.py`.
- **No Static Stubs**: Every component and every `antd-gallery` demo instance must be genuinely interactive (provide uncontrolled fallback state when optional `open`/`on_toggle`/`on_change` are omitted).

## 2. Rune Rendering & Interaction Invariants
- **No Sticky Mouse Focus**: Always call `configure_cx(cx, &theme)` in app views and attach `.keyboard_focus_only()` to clickable controls (buttons, tabs, menu items, pagination, steps, triggers, swatches) so focus rings appear only for keyboard navigation.
- **1:1 Drag Math (Zero Drift)**: For draggable controls (`Splitter`, `Slider`, `ColorPicker`, etc.), save the drag-start state on `Phase::Down` via `d.set_data(...)` / `d.set_data_rect(...)`, compute absolute target values from start + offset or element-local coordinates (`d.x / d.w`), and restore the saved start state when `d.cancelled()` (Escape). Never accumulate incremental per-frame deltas against live layout.
- **Zero-Drift Anchored Overlays**: Give overlay triggers `.w_fit()` so they hug content, position popups with `.anchored_fit(trigger_key, side, align, gap)`, and pair popups with `rune_headless::scrim_handler`, `.on_escape_handler(...)`, and `.focus_return(trigger_key)`.
- **Color & GPU Gradient Math**:
  - Construct linear-sRGB colors via `hex()` / `SRGB_U8_TO_LINEAR`; perform CSS-equivalent mixes and HSV conversions in sRGB space (`mix`, `rgb_to_hsv`, `hsv_to_rgb`).
  - Do **not** manually pre-apply `srgb_to_linear` to `.linear_gradient()` / `.gradient()` opacity or color stops (causes double-gamma dark crush). For 2D SV palettes, layer solid `pure_hue` + horizontal `WHITE -> WHITE.alpha(0.0)` + vertical `BLACK.alpha(0.0) -> BLACK`.
  - Soft diffused shadows and `<Wave />` halos must use `blur > 0.0` (e.g., expanding Gaussian blur with `.shadow_outside()`). Never use `blur: 0.0` for soft waves (hits Rune's hard-edged `KIND_RECT` path).
- **Selectable Documentation Text**: Keep API tables, Token tables, and doc prose selectable/copyable; do not break text selection with unselectable wrappers.
- **Responsive Reflow**: Always pass `cx.window_size().0` into `AntTheme::with_viewport(...)`. Inside horizontal `.flex_wrap()` rows, give wrapping text `.grow(1.0).min_w(0.0)` so CJK/Latin prose wraps cleanly down to `480px`. Collapse side navigation into a `Drawer` below `md` (`768px`).

## 3. Build, Testing & Code Hygiene
- **Strict Lints & File Size**: Maintain `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`, **0 compiler warnings** under `cargo check --workspace --all-targets`, and keep every `.rs` file strictly **under 800 lines**.
- **Safe Live Builds & Snapshots**: Never kill or overwrite a user's running `debug\antd-gallery.exe`. Always build and run live previews or `--snap` captures with `--profile test-quick`.
- **Real Verification Required**: Changes to interactive controls require headless `Runtime` interaction tests (pointer drag/click, Escape cancel, zero sticky focus). Changes to visual appearance, gradients, motion, or responsive layout require capturing a real DX12 `--snap` PNG and inspecting it directly via `read_file`. Any component edit must also re-run `uv run --project tools/parity parity run --component <c>` and pass `uv run --project tools/parity parity check` (updating `tools/parity/baselines/<c>.json` once metrics pass/improve).
- **Windows PowerShell 5.1**: Chain commands with `;` and check `$LASTEXITCODE` (never use `&&` or `||`).
