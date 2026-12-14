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
1. Inspect the official React component source, styles, and demos under `.ref/ant-design/components/<component>/`.
2. Confirm exact Design Tokens, spacing, hover/active/disabled states, keyboard behavior (especially `Escape` and focus return), and uncontrolled defaults.
3. If an official icon is missing from `crates/antd-rune/src/icons/`, sync it from `.ref/ant-design-icons` using `tools/sync_antd_assets.py` instead of hand-coding SVG paths.

## Step 2: Implement or Refactor in `crates/antd-rune`
1. Place or modularize component code under `crates/antd-rune/src/<category>/`, keeping every `.rs` file strictly `< 800` lines.
2. Apply Rune interaction invariants:
   - Clickable triggers/items: `.keyboard_focus_only()` (never leave sticky focus on mouse click).
   - Overlays: `.w_fit()` trigger + `.anchored_fit(...)` + `rune_headless::scrim_handler` + `.on_escape_handler(...)` + `.focus_return(...)`.
   - Draggable parts: store start state on `Phase::Down` (`set_data` / `set_data_rect`), compute absolute targets, revert on `d.cancelled()` without closing the enclosing popup.
   - Uncontrolled fallback: if optional `open`/`on_toggle`/`on_change` are omitted, ensure the control still opens and responds cleanly.
   - Responsive behavior: query `theme.breakpoint()` / `theme.screens()` derived from `AntTheme::with_viewport(...)`.

## Step 3: Wire Interactive Gallery Demos & Scene Hook
1. Update the corresponding doc page in `examples/antd-gallery/src/docs/` so **every** rendered demo instance is genuinely interactive and documented in the API & Design Token tables.
2. Add or reuse a `--scene <scene-name>` entry in `examples/antd-gallery/src/state.rs` that opens the target state directly for deterministic DX12 snapshots.

## Step 4: Write Headless `Runtime` Interaction Tests
Add or extend integration tests in `crates/antd-rune/tests/` covering:
1. Real pointer interactions (`pointer_down`, `pointer_move`, `pointer_up`) and keyboard events (`Key::Escape`, text entry, arrows).
2. Geometry assertions (trigger `.w_fit()` width, popup alignment with zero drift, responsive reflow at `480px` / `720px` / `1024px`).
3. Edge cases: Escape mid-drag reverts state without dismissing popup; preset/in-panel interactions behave 1:1 with Ant Design; exit transitions settle after `rt.frame(0.4)`; zero sticky focus after clicks.

## Step 5: Capture & Visually Inspect Real DX12 Snapshots
Headless DOM tests do not catch GPU shader, gradient gamma, clipping, or CJK wrap issues. Always capture and visually inspect a real GPU screenshot:

```powershell
cargo build -p antd-gallery --profile test-quick
if ($LASTEXITCODE -eq 0) {
  & "E:\cargo-target\test-quick\antd-gallery.exe" --scene <scene-name> --size 1280x860 --snap "<artifact-dir>\snaps\<scene-name>.png"
}
```

1. Open the captured PNG with `read_file` and verify colors, gradients, borders, handle alignment, typography, and shadows pixel-by-pixel.
2. For responsive changes, capture and inspect `480x860`, `720x860`, and `1024x860`.
3. For motion effects (e.g., `<Wave />`, `Spin`), capture multi-frame filmstrips or verify offscreen GPU pixel readback before finishing.

## Step 6: Final Workspace Verification Gate
Run the full PowerShell 5.1 verification gate before reporting completion:

```powershell
Get-ChildItem -Path "crates","examples" -Recurse -Filter "*.rs" | ForEach-Object { $c = (Get-Content $_.FullName).Count; if ($c -ge 800) { "{0}: {1}" -f $_.FullName, $c } }
cargo check --workspace --all-targets; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --workspace; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo build -p antd-gallery --profile test-quick; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
uv run --project tools/parity pytest tools/parity/tests -q; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
uv run --project tools/parity parity run --component <component>; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
uv run --project tools/parity parity check
```

Confirm:
- Zero `.rs` files `>= 800` lines.
- Zero compiler warnings or errors.
- 100% workspace & parity unit tests passing.
- `parity check` exits `0` (update `tools/parity/baselines/<component>.json` with `parity baseline --component <component>` once improvements pass).
