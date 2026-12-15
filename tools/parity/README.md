# `antd-rune` Dual-Track Parity Verification (`tools/parity`)

`tools/parity` enforces 1:1 visual, structural, and motion parity against official Ant Design v6.7.3 (`.ref/ant-design`) under a strict **dual-track governance model**:

## Track 1: Tier-1 Official Components (`tier1-official`)
- **Scope**: All 71 standard Ant Design v6.7.3 components (72 official `.ref/ant-design/components/*` demo directories including `border-beam`, plus the `qrcode` gallery slug alias for `qr-code`).
- **Verification**:
  1. `manifest.json`, `mapping.toml`, and `coverage.md` track every visible official `.ref/ant-design` demo (`mapped`, `missing`, or `skip`).
  2. Only `skip = "no-css-class-model"` is allowed in Tier-1 (for CSS-class/CSS-in-JS demos without a native Rune counterpart).
  3. Mapped Tier-1 demos run side-by-side Web Playwright (`tools/parity/web`) vs Rune DX12 (`--scene isolate`) structural tree, CIEDE2000 pixel, and temporal motion comparisons, gated by frozen `tools/parity/baselines/*.json`.

## Track 2: Tier-2 Desktop Extensions (`tier2-desktop`)
- **Scope**: Strictly restricted to native desktop-only extensions that have no Ant Design Web counterpart—for example `DensityProfile::IdeDense` / `DesktopCompact` showcases or future `antd-desktop` widgets.
- **Verification**: Automatically skips Web Playwright capture and pixel diffing (`web_skipped = true`), and is verified instead via headless `Runtime` / `RuneTestHarness` tests (`cargo test`) and native DX12 `--snap` captures (`run_rune_scenario`).
- **Coverage Isolation**: Tier-2 entries are reported in a separate `## Tier-2 Desktop Extensions (\`tier2-desktop\`)` section in `coverage.md` and never inflate Tier-1 `Mapped`, reduce Tier-1 `Missing`, or alter Tier-1 coverage percentages.

## Declaring `tier2-desktop` Entries in `mapping.toml`

Preferred nested table form (using a non-Tier-1 suite name):

```toml
[tier2-desktop.desktop-density]
"ide-dense" = { rune = "cfg-ide-dense", gallery_slug = "config-provider", verify = "headless+dx12", reason = "IdeDense 24px desktop density showcase" }

[tier2-desktop.command-palette]
"basic" = { rune = "cmd-palette-basic", verify = "headless+dx12", reason = "Desktop-only command palette widget" }
```

Allowed `verify` modes: `"headless+dx12"` (default), `"dx12"`, or `"headless"` (skips DX12 gallery capture when no gallery demo exists yet). `gallery_slug` is optional and specifies the `antd-gallery --demo <slug>/<id>` host page when a desktop-only showcase lives on an existing page without modifying that Tier-1 component's official demo tracking.

## Governance Enforcement (Zero Tier-1 Spoofing)

`parity manifest`, `parity run`, `parity baseline`, and `parity check` all enforce `validate_mapping` / `validate_manifest` / `validate_component_summary_governance` and exit non-zero (`Tier2GovernanceError`) on any violation:
- Marking any standard Tier-1 component (`[button]`, `[config-provider]`, `[select]`, `[qrcode]`, etc.) as `tier2-desktop` or placing it under `[tier2-desktop.<tier1>]`.
- Marking any official Tier-1 demo or Tier-1 table entry with `skip = "tier2-desktop"`, `track = "tier2-desktop"`, `tier = "tier2-desktop"`, `tier2_desktop = true`, or any non-`no-css-class-model` skip reason.
- Claiming `official_demo` or an official Tier-1 demo name on `gallery_slug` from inside `[tier2-desktop.*]`.
- Tampering a Tier-1 `baselines/<comp>.json` or `metrics.json` entry with `track = "tier2-desktop"` or `web_skipped = true`.

## CLI Commands

```powershell
# Refresh manifest.json & coverage.md (validates Tier-1/Tier-2 rules)
uv run --project tools/parity parity manifest

# Run Tier-1 web+Rune parity or Tier-2 desktop-only checks (skips Playwright)
uv run --project tools/parity parity run --component button
uv run --project tools/parity parity run --component desktop-density
uv run --project tools/parity parity run --component tier2-desktop

# Check frozen baselines and enforce dual-track governance
uv run --project tools/parity parity check

# Run Python unit tests
uv run --project tools/parity pytest tools/parity/tests -q
```
