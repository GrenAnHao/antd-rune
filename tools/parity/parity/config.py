"""Shared paths, component batches, dual-track parity governance constants, and thresholds."""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path
from typing import Any

TOOLS_PARITY_DIR = Path(__file__).resolve().parents[1]
REPO_ROOT = TOOLS_PARITY_DIR.parents[1]


def _resolve_ref_components_dir(repo_root: Path = REPO_ROOT) -> Path:
    """Resolves `.ref/ant-design/components`, including git worktree parent repos."""
    override = os.environ.get("ANTD_REF_COMPONENTS_DIR")
    if override:
        cand = Path(override)
        if cand.exists():
            return cand

    direct = repo_root / ".ref" / "ant-design" / "components"
    if direct.exists():
        return direct

    git_entry = repo_root / ".git"
    if git_entry.is_file():
        try:
            raw = git_entry.read_text(encoding="utf-8", errors="ignore").strip()
            if raw.lower().startswith("gitdir:"):
                gitdir = Path(raw.split(":", 1)[1].strip())
                if not gitdir.is_absolute():
                    gitdir = (repo_root / gitdir).resolve()
                common_file = gitdir / "commondir"
                if common_file.is_file():
                    common_raw = common_file.read_text(encoding="utf-8", errors="ignore").strip()
                    common_dir = (gitdir / common_raw).resolve()
                    main_root = common_dir.parent
                    wt_cand = main_root / ".ref" / "ant-design" / "components"
                    if wt_cand.exists():
                        return wt_cand
        except OSError:
            pass

    return direct


REF_COMPONENTS_DIR = _resolve_ref_components_dir()
WEB_DIR = TOOLS_PARITY_DIR / "web"
SCENARIOS_DIR = TOOLS_PARITY_DIR / "scenarios"
BASELINES_DIR = TOOLS_PARITY_DIR / "baselines"
MANIFEST_PATH = TOOLS_PARITY_DIR / "manifest.json"
MAPPING_PATH = TOOLS_PARITY_DIR / "mapping.toml"
COVERAGE_PATH = TOOLS_PARITY_DIR / "coverage.md"
REPORTS_ROOT = REPO_ROOT / "reports" / "parity"

# Dual-track parity governance constants:
# - Tier-1 (`tier1-official`): All 71 standard Ant Design v6.7.3 components (72 official
#   `.ref/ant-design/components/*` demo directories including `border-beam`).
# - Tier-2 (`tier2-desktop`): Native desktop-only extensions (e.g., `IdeDense` showcases or
#   dedicated `antd-desktop` widgets) that skip Web Playwright pixel diffs and are verified
#   via headless `Runtime` / `RuneTestHarness` tests and DX12 `--snap` captures.
TIER1_TRACK = "tier1-official"
TIER2_TRACK = "tier2-desktop"
TIER2_SECTION = "tier2-desktop"

ALLOWED_TIER1_SKIP_REASONS: frozenset[str] = frozenset({"no-css-class-model"})
ALLOWED_TIER2_VERIFY_MODES: frozenset[str] = frozenset({"headless", "dx12", "headless+dx12"})

# Canonical frozen set of all official `.ref/ant-design` v6.7.3 component slugs so Tier-1
# spoofing is rejected even when `.ref/` or `manifest.json` is unavailable.
TIER1_OFFICIAL_COMPONENTS: frozenset[str] = frozenset(
    {
        "affix",
        "alert",
        "anchor",
        "app",
        "auto-complete",
        "avatar",
        "badge",
        "border-beam",
        "breadcrumb",
        "button",
        "calendar",
        "card",
        "carousel",
        "cascader",
        "checkbox",
        "collapse",
        "color-picker",
        "config-provider",
        "date-picker",
        "descriptions",
        "divider",
        "drawer",
        "dropdown",
        "empty",
        "flex",
        "float-button",
        "form",
        "grid",
        "icon",
        "image",
        "input",
        "input-number",
        "layout",
        "list",
        "listy",
        "masonry",
        "mentions",
        "menu",
        "message",
        "modal",
        "notification",
        "pagination",
        "popconfirm",
        "popover",
        "progress",
        "qr-code",
        "radio",
        "rate",
        "result",
        "segmented",
        "select",
        "skeleton",
        "slider",
        "space",
        "spin",
        "splitter",
        "statistic",
        "steps",
        "switch",
        "table",
        "tabs",
        "tag",
        "time-picker",
        "timeline",
        "tooltip",
        "tour",
        "transfer",
        "tree",
        "tree-select",
        "typography",
        "upload",
        "watermark",
    }
)

TIER1_COMPONENT_ALIASES: dict[str, str] = {
    "qrcode": "qr-code",
}


def canonical_component_slug(slug: str) -> str:
    """Normalizes casing/underscores and gallery aliases (`qrcode` -> `qr-code`)."""
    norm = slug.strip().lower().replace("_", "-")
    return TIER1_COMPONENT_ALIASES.get(norm, norm)


def is_tier1_component(
    slug: str,
    official_components: set[str] | frozenset[str] | None = None,
) -> bool:
    """Returns `True` if `slug` names any official Ant Design v6.7.3 Tier-1 component."""
    raw_norm = slug.strip().lower().replace("_", "-")
    canon = canonical_component_slug(slug)
    pool = set(TIER1_OFFICIAL_COMPONENTS)
    if official_components:
        pool.update(canonical_component_slug(c) for c in official_components)
        pool.update(c.strip().lower().replace("_", "-") for c in official_components)
    return raw_norm in pool or canon in pool


def is_tier2_marker(value: Any) -> bool:
    """Detects explicit or disguised `tier2-desktop` markers on strings/entries."""
    if isinstance(value, bool):
        return value
    if not isinstance(value, str):
        return False
    norm = value.strip().lower().replace("_", "-")
    return norm == TIER2_TRACK or "tier2-desktop" in norm or norm == "tier2"

P0_COMPONENTS: tuple[str, ...] = (
    "button",
    "input",
    "select",
    "checkbox",
    "radio",
    "switch",
    "tabs",
    "menu",
    "anchor",
    "dropdown",
    "modal",
    "tooltip",
    "popover",
    "splitter",
    "color-picker",
    "spin",
)

BATCHES: dict[str, tuple[str, ...]] = {
    "p0": P0_COMPONENTS,
}

DEFAULT_VIEWPORT: tuple[int, int] = (720, 560)
DEFAULT_SCALE: int = 2
STAGE_PADDING_PX: float = 24.0


def find_gallery_exe() -> Path:
    """Returns the `--profile test-quick` `antd-gallery.exe` binary without touching `debug`."""
    override = os.environ.get("ANTD_GALLERY_EXE")
    if override:
        p = Path(override)
        if p.exists():
            return p
    candidates = (
        Path(r"E:\cargo-target\test-quick\antd-gallery.exe"),
        REPO_ROOT / "target" / "test-quick" / "antd-gallery.exe",
    )
    for cand in candidates:
        if cand.exists():
            return cand
    return candidates[0]


@dataclass(frozen=True)
class Thresholds:
    color_delta_e: float = 2.0
    shadow_color_delta_e: float = 3.0
    size_px: float = 1.0
    pos_px: float = 2.0
    radius_px: float = 0.5
    border_width_px: float = 0.5
    line_height_px: float = 1.0
    shadow_px: float = 1.0
    motion_duration_pct: float = 0.15
    motion_curve_rmse: float = 0.08
    pixel_gt8_pct: float = 3.0


THRESHOLDS = Thresholds()
