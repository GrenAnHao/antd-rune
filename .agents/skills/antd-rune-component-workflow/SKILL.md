---
name: antd-rune-component-workflow
description: >-
  Step-by-step workflow to build, fix, test, and visually verify Ant Design v6
  components and gallery documentation pages in the antd-rune Rust/Rune workspace.
  Use when implementing a new antd-rune component, fixing visual/interaction bugs,
  updating responsive layouts, or verifying DX12 rendered output against official Ant Design.
---

# antd-rune Component Development & Verification Workflow

Follow this end-to-end procedure whenever creating, refactoring, or fixing any component in `crates/antd-rune` or documentation page in `examples/antd-gallery`.

## Step 0: Run Parity Baseline & Read Backlog
Before editing a component `<component>`:

```powershell
cargo build -p antd-gallery --profile test-quick
if ($LASTEXITCODE -eq 0) { uv run --project tools/parity parity run --component <component> }
```

Inspect `reports/parity/<latest>/backlog.json`, `summary.md`, and `index.html` for missing demos, broken interactions, structural/style deltas, and motion mismatches before planning fixes.

## Step 1: Audit Official Ant Design Reference
1. Inspect the official React component source, `style/*.ts`, and all non-debug demos (including `style-class.tsx` v6.0 semantic `styles`/`styles_fn`) under `.ref/ant-design/components/<component>/`.
2. Confirm exact Design Tokens, spacing, 4-variant focus/hover/active/disabled states, keyboard behavior (`ArrowLeft`/`ArrowRight`/`Up`/`Down`/`Enter`/`Backspace`/`Escape` and focus return), and uncontrolled defaults.
3. If an official icon is missing from `crates/antd-rune/src/icons/`, sync it from `.ref/ant-design-icons` using `tools/sync_antd_assets.py` instead of hand-coding SVG paths.

## Step 2: Implement or Refactor in `crates/antd-rune`
1. Place or modularize component code under `crates/antd-rune/src/<category>/`, keeping every `.rs` file strictly `< 800` lines.
2. Apply Rune interaction invariants:
   - Clickable triggers/items: `.keyboard_focus_only()` (never leave sticky focus on mouse click).
   - Overlays: `.w_fit()` trigger + `.anchored_fit(...)` + `rune_headless::scrim_handler` + `.on_escape_handler(...)` + `.focus_return(...)`.
   - Draggable parts: store start state on `Phase::Down` (`set_data` / `set_data_rect`), compute absolute targets, revert on `d.cancelled()` without closing the enclosing popup.
   - Uncontrolled fallback: if optional `open`/`on_toggle`/`on_change` are omitted, ensure the control still opens and responds cleanly.
   - Responsive behavior: query `theme.breakpoint()` / `theme.screens()` derived from `AntTheme::with_viewport(...)`.
   - Fixed-topology motion & anti-bounce: never swap tree depth on state toggles (`Spin`, swatches, indicators); keep keyed concentric/overlay layers (`.pin(0,0,0,0)`) animated on synchronized `Curve::tween(...)`, put `.frame_motion(Anim::INSTANT)` on inner resizing wrappers, and clip collapsed panels on both axes.
   - Anti-aliased circles & 0-FPS idle: use concentric borderless circles matching the enclosing surface token (no circular `.border(...)`), reuse `feedback::circular_arc::build_circular_arc` (`clock = false`) for arcs, memoize heavy static trees (`memo`), and keep idle pages at 0 FPS.
   - Handlers & focus retention: use `*_any`/`from_erased` callbacks, keep `EditLens` for controlled clear/count, apply `.preserve_focus_on_press(true)` only on popup rows / clear / search buttons (never on standalone focus-clearing icon toggles), and inherit affix colors via wrapper elements.

## Step 3: Wire Interactive Gallery Demos & Scene Hook
1. Implement dedicated `< 800`-line doc page module(s) under `examples/antd-gallery/src/docs/` mapping **every** official non-debug demo 1:1 in `tools/parity/mapping.toml` (avoid double-mapping combined demos), ensuring every instance is genuinely interactive and documented in API & Token tables.
2. Add or reuse a `--scene <scene-name>` entry in `examples/antd-gallery/src/state.rs` (and support `-- --demo <component>/<demo-id>` or `-- --component <component> --dark`) for deterministic DX12 snapshots.

## Step 4: Write Headless `Runtime` Interaction Tests
Add or extend integration tests in `crates/antd-rune/tests/` covering:
1. Real pointer interactions (`pointer_down`, frame stepping while held, `pointer_move`, `pointer_up`) and keyboard events (`Key::Escape`, text entry, arrows, backspace, paste).
2. Geometry assertions (trigger `.w_fit()` width, popup alignment with zero drift, responsive reflow at `480px` / `720px` / `1024px`).
3. Motion & edge cases: sample mid-transition frames (`dt = 0.03s..0.09s`) and settle windows (`~0.5s`) to verify constant node count (zero exiting ghosts), `< 0.1px` center stability, monotonic non-overshooting interpolation, rapid mid-flight toggle convergence, Escape mid-drag rollback without dismissing popups, zero sticky focus, and return to 0-FPS idle after settling.

## Step 5: Capture & Visually Inspect Real DX12 Snapshots
Headless DOM tests do not catch GPU shader, gradient gamma, clipping, or CJK wrap issues. Always capture and visually inspect a real GPU screenshot:

```powershell
cargo build -p antd-gallery --profile test-quick --features dev-knobs
if ($LASTEXITCODE -eq 0) {
  & "E:\cargo-target\test-quick\antd-gallery.exe" --size 1280x900 --snap "<artifact-dir>\snaps\<scene-name>.png" -- --component <component>
}
```

1. Open the captured PNG with `read_file` and verify colors, gradients, borders, handle alignment, typography, and shadows pixel-by-pixel.
2. For responsive changes, capture and inspect `480x860`, `720x860`, and `1024x860`.
3. For isolated interactive demos (`-- --demo <comp>/<id>`) and motion filmstrips, write a Python script in `<scratch>` that emits BOM-free UTF-8 `{"events": [...]}` (`click` by `key`, `type`, `key`, `move`, `mark`) and invokes `antd-gallery.exe`:

```powershell
& "E:\cargo-target\test-quick\antd-gallery.exe" --scene <scene> --size 1280x820 --script "<scratch>\script.json" --start 0.10 --fps 30 --frames 24 --cols 4 --strip "<scratch>\strip.png" --crop "x,y,w,h"
```

   Scale cropped strips/regions 2×–4× with `Image.NEAREST` (Pillow via `uv run --project tools/parity python -`) and inspect with `read_file` to catch sub-pixel aliasing, gap tinting, or ghosting.
4. When diagnosing a user-recorded `.mp4` bug without `ffmpeg` installed, extract high-FPS cropped contact sheets via `uv run --project tools/parity python -` using Playwright `chromium.launch(channel="msedge")` + `<video>` + `<canvas>` + Pillow (guarding `abs(v.currentTime - t) < 0.001` so seeking to `t = 0` never hangs `onseeked`).

## Step 6: Final Workspace Verification Gate
Run the full PowerShell 5.1 verification gate before reporting completion:

```powershell
Get-ChildItem -Path "crates","examples" -Recurse -Filter "*.rs" | ForEach-Object { $c = (Get-Content $_.FullName).Count; if ($c -ge 800) { "{0}: {1}" -f $_.FullName, $c } }
cargo check --workspace --all-targets; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --workspace; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo build -p antd-gallery --profile test-quick --features dev-knobs; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
uv run --project tools/parity pytest tools/parity/tests -q; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
uv run --project tools/parity parity manifest; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
uv run --project tools/parity parity run --component <component>; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
uv run --project tools/parity parity check
```

Confirm:
- Zero `.rs` files `>= 800` lines.
- Zero compiler warnings or errors.
- 100% workspace & parity unit tests passing.
- `parity check` exits `0` (update `tools/parity/baselines/<component>.json` with `parity baseline --component <component>` once improvements pass).
