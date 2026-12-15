"""Per-component parity baseline freezing and non-regression gate (`parity check`)."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from .config import BASELINES_DIR, REPORTS_ROOT, TIER2_TRACK, is_tier1_component, is_tier2_marker
from .manifest import Tier2GovernanceError


def validate_component_summary_governance(
    summary: dict[str, Any],
    *,
    official_components: set[str] | frozenset[str] | None = None,
) -> None:
    """Rejects any Tier-1 component baseline/metric marked as `tier2-desktop` or `web_skipped`."""
    comp = str(summary.get("component", "")).strip()
    if not comp:
        return
    if is_tier1_component(comp, official_components):
        if (
            is_tier2_marker(summary.get("track"))
            or is_tier2_marker(summary.get("tier"))
            or summary.get("tier2_desktop") is True
            or summary.get("web_skipped") is True
        ):
            raise Tier2GovernanceError(
                f"Standard Tier-1 component '{comp}' cannot carry `{TIER2_TRACK}` or `web_skipped` exemption."
            )


def compute_component_baseline(comp_res: dict[str, Any]) -> dict[str, Any]:
    findings = comp_res.get("findings", [])
    by_cat: dict[str, int] = {}
    for f in findings:
        cat = f.category if hasattr(f, "category") else f["category"]
        by_cat[cat] = by_cat.get(cat, 0) + 1
    payload: dict[str, Any] = {
        "component": comp_res["component"],
        "mapped_demos": int(comp_res["mapped_demos"]),
        "missing_demos": int(comp_res.get("missing_demos", 0)),
        "passed_scenarios": int(comp_res["passed_scenarios"]),
        "total_scenarios": int(comp_res["total_scenarios"]),
        "total_findings": len(findings),
        "findings_by_category": by_cat,
    }
    if "track" in comp_res:
        payload["track"] = comp_res["track"]
    if comp_res.get("web_skipped"):
        payload["web_skipped"] = True
    return payload


def save_baseline(comp_res: dict[str, Any], baselines_dir: Path = BASELINES_DIR) -> Path:
    baselines_dir.mkdir(parents=True, exist_ok=True)
    data = compute_component_baseline(comp_res)
    validate_component_summary_governance(data)
    out = baselines_dir / f"{data['component']}.json"
    out.write_text(json.dumps(data, indent=2, ensure_ascii=False), encoding="utf-8")
    return out


def latest_run_dir(reports_root: Path = REPORTS_ROOT) -> Path | None:
    if not reports_root.exists():
        return None
    dirs = [d for d in sorted(reports_root.iterdir()) if d.is_dir() and (d / "backlog.json").exists()]
    return dirs[-1] if dirs else None


def check_against_baseline(
    latest_summary: dict[str, Any],
    baselines_dir: Path = BASELINES_DIR,
) -> list[str]:
    """Returns regression error strings comparing `latest_summary` against `baselines_dir`."""
    validate_component_summary_governance(latest_summary)
    comp = latest_summary["component"]
    base_path = baselines_dir / f"{comp}.json"
    if not base_path.exists():
        return []
    base = json.loads(base_path.read_text(encoding="utf-8"))
    validate_component_summary_governance(base)
    regressions: list[str] = []

    if latest_summary["mapped_demos"] < base["mapped_demos"]:
        regressions.append(
            f"{comp}: mapped_demos dropped {base['mapped_demos']} -> {latest_summary['mapped_demos']}"
        )
    if latest_summary["total_findings"] > base["total_findings"]:
        regressions.append(
            f"{comp}: total_findings increased {base['total_findings']} -> {latest_summary['total_findings']}"
        )
    for cat, old_cnt in base.get("findings_by_category", {}).items():
        new_cnt = latest_summary.get("findings_by_category", {}).get(cat, 0)
        if new_cnt > old_cnt:
            regressions.append(f"{comp}: findings[{cat}] increased {old_cnt} -> {new_cnt}")
    return regressions
