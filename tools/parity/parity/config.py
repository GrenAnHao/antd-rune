"""Shared paths, component batches, and parity pass/fail thresholds."""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path

TOOLS_PARITY_DIR = Path(__file__).resolve().parents[1]
REPO_ROOT = TOOLS_PARITY_DIR.parents[1]
REF_COMPONENTS_DIR = REPO_ROOT / ".ref" / "ant-design" / "components"
WEB_DIR = TOOLS_PARITY_DIR / "web"
SCENARIOS_DIR = TOOLS_PARITY_DIR / "scenarios"
BASELINES_DIR = TOOLS_PARITY_DIR / "baselines"
MANIFEST_PATH = TOOLS_PARITY_DIR / "manifest.json"
MAPPING_PATH = TOOLS_PARITY_DIR / "mapping.toml"
COVERAGE_PATH = TOOLS_PARITY_DIR / "coverage.md"
REPORTS_ROOT = REPO_ROOT / "reports" / "parity"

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
