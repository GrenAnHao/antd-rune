"""CLI entrypoint for `parity` (`manifest`, `run`, `baseline`, `check`)."""

from __future__ import annotations

import argparse
import contextlib
import datetime as dt
import json
import sys
from pathlib import Path
from typing import Any

from .baselines import (
    check_against_baseline,
    compute_component_baseline,
    latest_run_dir,
    save_baseline,
    validate_component_summary_governance,
)
from .compare_motion import compare_motion_step
from .compare_pixels import compare_screenshots
from .compare_tree import Finding, compare_trees
from .config import (
    BASELINES_DIR,
    BATCHES,
    MANIFEST_PATH,
    MAPPING_PATH,
    REPORTS_ROOT,
    TIER1_OFFICIAL_COMPONENTS,
    TIER2_TRACK,
)
from .manifest import (
    Tier2DesktopEntry,
    Tier2GovernanceError,
    build_manifest,
    generate_initial_mapping,
    load_mapping,
    normalize_map_entry,
    validate_manifest,
    validate_mapping,
    write_coverage_report,
)
from .report import write_run_reports
from .rune_capture import run_rune_scenario
from .scenarios import Scenario, build_auto_interaction_scenarios, get_scenarios_for_demo
from .web_capture import WebHarnessSession


def _load_json(path: str | Path) -> dict[str, Any]:
    return json.loads(Path(path).read_text(encoding="utf-8"))


def _evaluate_scenario(
    comp: str,
    off_demo: str,
    rune_demo: str,
    sc: Scenario,
    web_res: dict[str, Any],
    rune_res: dict[str, Any],
    trip_dir: Path,
) -> tuple[list[dict[str, Any]], list[Finding]]:
    step_reports: list[dict[str, Any]] = []
    sc_findings: list[Finding] = []
    w_caps = web_res.get("captures", {})
    r_caps = rune_res.get("captures", {})

    for err in web_res.get("errors", []):
        sc_findings.append(
            Finding(comp, off_demo, sc.name, "session", "interaction-broken", 1, "web", f"Web runtime error: {err}")
        )
    for err in rune_res.get("errors", []):
        sc_findings.append(
            Finding(comp, off_demo, sc.name, "session", "interaction-broken", 1, "rune", f"Rune runtime warning: {err}")
        )

    expect_focus = "tab" in sc.name.lower()
    for step_name, w_entry in w_caps.items():
        r_entry = r_caps.get(step_name)
        if not r_entry:
            f = Finding(
                comp, off_demo, sc.name, step_name, "interaction-broken", 1, step_name,
                f"Rune capture missing step `{step_name}`",
            )
            sc_findings.append(f)
            step_reports.append({"name": step_name, "findings": [f]})
            continue

        step_findings: list[Finding] = []
        triptych_path: Path | None = None
        pixel_metrics: dict[str, Any] = {}

        if "frames" in w_entry and "frames" in r_entry:
            w_frames = w_entry["frames"]
            r_frames = r_entry["frames"]
            w_probes = [_load_json(fr["probe"]) for fr in w_frames]
            r_probes = [_load_json(fr["probe"]) for fr in r_frames]
            trip_dir.mkdir(parents=True, exist_ok=True)
            mot = compare_motion_step(
                w_frames,
                r_frames,
                component=comp,
                demo=off_demo,
                scenario=sc.name,
                step=step_name,
                web_probes=w_probes,
                rune_probes=r_probes,
                filmstrip_dir=trip_dir,
            )
            step_findings.extend(mot["findings"])
            # Compare final frame structurally + triptych
            if w_frames and r_frames:
                tr = compare_trees(
                    w_probes[-1],
                    r_probes[-1],
                    component=comp,
                    demo=off_demo,
                    scenario=sc.name,
                    step=f"{step_name}@end",
                    expect_focus_ring=expect_focus,
                )
                step_findings.extend(tr["findings"])
                triptych_path = trip_dir / f"{step_name}_end_triptych.png"
                pixel_metrics = compare_screenshots(
                    Path(w_frames[-1]["shot"]),
                    Path(r_frames[-1]["shot"]),
                    triptych_path,
                    web_probe=w_probes[-1],
                    rune_probe=r_probes[-1],
                )
        else:
            wp = _load_json(w_entry["probe"])
            rp = _load_json(r_entry["probe"])
            tr = compare_trees(
                wp,
                rp,
                component=comp,
                demo=off_demo,
                scenario=sc.name,
                step=step_name,
                expect_focus_ring=expect_focus,
            )
            step_findings.extend(tr["findings"])
            triptych_path = trip_dir / f"{step_name}_triptych.png"
            pixel_metrics = compare_screenshots(
                Path(w_entry["shot"]),
                Path(r_entry["shot"]),
                triptych_path,
                web_probe=wp,
                rune_probe=rp,
            )

        if pixel_metrics and not pixel_metrics.get("passed", True) and not step_findings:
            step_findings.append(
                Finding(
                    comp, off_demo, sc.name, step_name, "pixel-only", 7, "canvas",
                    f"Pixels ΔE>8 is {pixel_metrics['pct_delta_e_gt_8']:.2f}% (limit 3.00%)",
                )
            )
        sc_findings.extend(step_findings)
        step_reports.append(
            {
                "name": step_name,
                "triptych": str(triptych_path) if triptych_path else None,
                "pixel_metrics": pixel_metrics,
                "findings": step_findings,
            }
        )
    return step_reports, sc_findings


def validate_parity_governance(
    *,
    mapping: dict[str, Any] | None = None,
    manifest: dict[str, Any] | None = None,
    metrics: dict[str, Any] | None = None,
    mapping_path: Path | None = None,
    manifest_path: Path | None = None,
    baselines_dir: Path | None = None,
) -> list[Tier2DesktopEntry]:
    """Enforces Tier-1 vs `tier2-desktop` governance across manifest, mapping, baselines, and metrics."""
    m_path = MANIFEST_PATH if manifest_path is None else manifest_path
    map_path = MAPPING_PATH if mapping_path is None else mapping_path
    base_dir = BASELINES_DIR if baselines_dir is None else baselines_dir

    man = manifest
    if man is None and m_path.exists():
        man = _load_json(m_path)
    if man is not None:
        validate_manifest(man, strict_all_tier1=False)

    official_components = set(TIER1_OFFICIAL_COMPONENTS)
    if man is not None:
        official_components.update(str(item["component"]) for item in man.get("official", []))

    loaded_mapping = mapping
    if loaded_mapping is None and map_path.exists():
        loaded_mapping = load_mapping(map_path)
    tier2_entries = validate_mapping(loaded_mapping or {}, manifest=man)

    if base_dir.exists():
        for bp in sorted(base_dir.glob("*.json")):
            validate_component_summary_governance(
                _load_json(bp),
                official_components=official_components,
            )

    if metrics is not None:
        for comp_key, summary in metrics.items():
            if isinstance(summary, dict):
                merged = {"component": summary.get("component", comp_key), **summary}
                validate_component_summary_governance(
                    merged,
                    official_components=official_components,
                )

    return tier2_entries


def _run_tier2_suite(
    suite: str,
    entries: list[Tier2DesktopEntry],
    run_dir: Path,
) -> tuple[dict[str, Any], list[Finding]]:
    """Executes declared `tier2-desktop` entries without invoking Web Playwright."""
    comp_findings: list[Finding] = []
    demo_reports: list[dict[str, Any]] = []
    passed_sc = 0
    total_sc = 0

    for entry in entries:
        total_sc += 1
        rune_demo = entry.rune or ""
        if entry.verify == "headless" or not rune_demo:
            passed_sc += 1
            sc_reports = [
                {
                    "name": "headless",
                    "steps": [
                        {
                            "name": "headless_contract",
                            "triptych": None,
                            "pixel_metrics": {},
                            "findings": [],
                        }
                    ],
                }
            ]
        else:
            raw_base = run_dir / "raw" / suite / entry.demo / "static"
            sc_findings: list[Finding] = []
            try:
                r_res = run_rune_scenario(
                    entry.gallery_slug or suite,
                    rune_demo,
                    [{"capture": "static"}],
                    raw_base / "rune",
                )
                for err in r_res.get("errors", []):
                    sc_findings.append(
                        Finding(
                            suite,
                            entry.demo,
                            "static",
                            "session",
                            "interaction-broken",
                            1,
                            "rune",
                            f"Rune runtime warning: {err}",
                        )
                    )
            except Exception as exc:  # noqa: BLE001
                sc_findings.append(
                    Finding(
                        suite,
                        entry.demo,
                        "static",
                        "execute",
                        "interaction-broken",
                        1,
                        entry.demo,
                        f"Tier-2 Rune capture failed: {exc}",
                    )
                )
            if not sc_findings:
                passed_sc += 1
            comp_findings.extend(sc_findings)
            sc_reports = [
                {
                    "name": "static",
                    "steps": [
                        {
                            "name": "dx12_static",
                            "triptych": None,
                            "pixel_metrics": {},
                            "findings": sc_findings,
                        }
                    ],
                }
            ]

        demo_reports.append(
            {
                "official_demo": f"[tier2-desktop] {entry.demo}",
                "rune_demo": rune_demo or "(headless)",
                "track": TIER2_TRACK,
                "web_skipped": True,
                "scenarios": sc_reports,
            }
        )

    comp_res = {
        "component": suite,
        "track": TIER2_TRACK,
        "web_skipped": True,
        "mapped_demos": len(entries),
        "missing_demos": 0,
        "passed_scenarios": passed_sc,
        "total_scenarios": total_sc,
        "findings": comp_findings,
        "demos": demo_reports,
    }
    return comp_res, comp_findings


def run_parity(components: list[str], *, static_only: bool = False, with_auto: bool = True) -> dict[str, Any]:
    if not MANIFEST_PATH.exists():
        man = build_manifest(write=True)
    else:
        man = _load_json(MANIFEST_PATH)
    mapping = load_mapping(MAPPING_PATH) if MAPPING_PATH.exists() else generate_initial_mapping(man, out_path=MAPPING_PATH)
    tier2_entries = validate_parity_governance(mapping=mapping, manifest=man)
    cov = write_coverage_report(man, mapping)

    tier2_by_suite: dict[str, list[Tier2DesktopEntry]] = {}
    for entry in tier2_entries:
        tier2_by_suite.setdefault(entry.suite, []).append(entry)

    expanded_components: list[str] = []
    for comp in components:
        if comp == TIER2_TRACK:
            for suite in tier2_by_suite:
                if suite not in expanded_components:
                    expanded_components.append(suite)
        elif comp not in expanded_components:
            expanded_components.append(comp)

    needs_web = any(
        comp not in tier2_by_suite
        and any(
            normalize_map_entry(raw_entry)["status"] == "mapped"
            for raw_entry in mapping.get(comp, {}).values()
        )
        for comp in expanded_components
    )

    stamp = dt.datetime.now().strftime("%Y%m%d_%H%M%S")
    run_dir = REPORTS_ROOT / stamp
    run_dir.mkdir(parents=True, exist_ok=True)

    comp_results: list[dict[str, Any]] = []
    all_findings: list[Finding] = []

    with contextlib.ExitStack() as stack:
        ws = stack.enter_context(WebHarnessSession()) if needs_web else None
        for comp in expanded_components:
            if comp in tier2_by_suite:
                comp_res, comp_f = _run_tier2_suite(comp, tier2_by_suite[comp], run_dir)
                all_findings.extend(comp_f)
                comp_results.append(comp_res)
                continue

            comp_map = mapping.get(comp, {})
            comp_findings: list[Finding] = []
            demo_reports: list[dict[str, Any]] = []
            mapped_cnt = 0
            missing_cnt = 0
            total_sc = 0
            passed_sc = 0

            # Deduplicate identical rune demo targets for interactive runs while checking every mapped demo.
            for off_demo, raw_entry in comp_map.items():
                norm = normalize_map_entry(raw_entry)
                if norm["status"] == "skip":
                    continue
                if norm["status"] == "missing":
                    missing_cnt += 1
                    f = Finding(
                        comp, off_demo, "manifest", "coverage", "missing-demo", 0, off_demo,
                        f"Official visible demo `{comp}/{off_demo}` has no antd-rune counterpart yet",
                    )
                    comp_findings.append(f)
                    continue

                mapped_cnt += 1
                rune_demo = str(norm["rune"])
                iframe_h = norm.get("iframe")
                sc_list = get_scenarios_for_demo(comp, off_demo, rune_demo, static_only=static_only)
                sc_reports: list[dict[str, Any]] = []

                web_static_probe: dict[str, Any] | None = None
                rune_static_probe: dict[str, Any] | None = None
                has_curated = any(s.source == "yaml" for s in sc_list)

                def _exec_sc(sc: Scenario) -> None:
                    nonlocal total_sc, passed_sc, web_static_probe, rune_static_probe
                    assert ws is not None
                    total_sc += 1
                    raw_base = run_dir / "raw" / comp / off_demo / sc.name
                    trip_dir = run_dir / "triptychs" / comp / off_demo / sc.name
                    try:
                        w_res = ws.run_scenario(
                            f"{comp}/{off_demo}",
                            sc.steps,
                            raw_base / "web",
                            viewport=sc.viewport,
                            iframe_height=iframe_h,
                        )
                        r_res = run_rune_scenario(
                            comp,
                            rune_demo,
                            sc.steps,
                            raw_base / "rune",
                            viewport=sc.viewport,
                        )
                        if sc.name == "static" and "static" in w_res.get("captures", {}) and "static" in r_res.get("captures", {}):
                            web_static_probe = _load_json(w_res["captures"]["static"]["probe"])
                            rune_static_probe = _load_json(r_res["captures"]["static"]["probe"])
                        step_reps, sc_f = _evaluate_scenario(
                            comp, off_demo, rune_demo, sc, w_res, r_res, trip_dir
                        )
                        if not sc_f:
                            passed_sc += 1
                        comp_findings.extend(sc_f)
                        sc_reports.append({"name": sc.name, "steps": step_reps})
                    except Exception as exc:  # noqa: BLE001
                        f = Finding(
                            comp, off_demo, sc.name, "execute", "interaction-broken", 1, sc.name,
                            f"Scenario failed to execute: {exc}",
                        )
                        comp_findings.append(f)
                        sc_reports.append({"name": sc.name, "steps": [{"name": "error", "findings": [f]}]})

                for sc in sc_list:
                    _exec_sc(sc)

                if with_auto and not static_only and not has_curated and web_static_probe and rune_static_probe:
                    for auto_sc in build_auto_interaction_scenarios(web_static_probe, rune_static_probe, max_controls=1):
                        _exec_sc(auto_sc)

                demo_reports.append(
                    {
                        "official_demo": off_demo,
                        "rune_demo": rune_demo,
                        "scenarios": sc_reports,
                    }
                )

            all_findings.extend(comp_findings)
            comp_results.append(
                {
                    "component": comp,
                    "mapped_demos": mapped_cnt,
                    "missing_demos": missing_cnt,
                    "passed_scenarios": passed_sc,
                    "total_scenarios": total_sc,
                    "findings": comp_findings,
                    "demos": demo_reports,
                }
            )

    summary_info = write_run_reports(run_dir, comp_results, all_findings, coverage_stats=cov)
    metrics_payload = {cr["component"]: compute_component_baseline(cr) for cr in comp_results}
    (run_dir / "metrics.json").write_text(json.dumps(metrics_payload, indent=2, ensure_ascii=False), encoding="utf-8")
    return {**summary_info, "comp_results": comp_results, "metrics": metrics_payload}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="parity", description="antd-rune parity verification CLI")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_man = sub.add_parser("manifest", help="Extract manifest.json, mapping.toml, and coverage.md")
    p_man.add_argument("--init-mapping", action="store_true", help="Overwrite mapping.toml with generated mapping")

    p_run = sub.add_parser("run", help="Capture web + Rune and compare parity")
    p_run.add_argument("--component", help="Single component slug (e.g. anchor) or 'tier2-desktop'")
    p_run.add_argument("--batch", choices=list(BATCHES.keys()), help="Predefined component batch")
    p_run.add_argument("--static-only", action="store_true", help="Run only static capture scenarios")
    p_run.add_argument("--no-auto", action="store_true", help="Disable auto-synthesized hover/press/Tab scenarios")

    p_base = sub.add_parser("baseline", help="Freeze passing component baseline metrics")
    p_base.add_argument("--component", required=True, help="Component slug, 'p0', or 'tier2-desktop'")

    p_chk = sub.add_parser("check", help="Check latest run against frozen baselines and governance")
    p_chk.add_argument("--component", help="Optional component slug filter")

    args = parser.parse_args(argv)

    try:
        if args.cmd == "manifest":
            man = build_manifest(write=True)
            validate_manifest(man, strict_all_tier1=False)
            mapping = (
                generate_initial_mapping(man, out_path=MAPPING_PATH)
                if (args.init_mapping or not MAPPING_PATH.exists())
                else load_mapping(MAPPING_PATH)
            )
            tier2_entries = validate_mapping(mapping, manifest=man)
            stats = write_coverage_report(man, mapping)
            p0, all_s = stats["p0"], stats["all"]
            print(f"Manifest built: {man['official_visible']} official visible demos, {man['rune_total']} Rune demos.")
            print(f"P0 coverage: {p0[1]}/{p0[1]+p0[2]} mapped ({p0[4]:.1f}%), skipped={p0[3]}.")
            print(f"All coverage: {all_s[1]}/{all_s[1]+all_s[2]} mapped ({all_s[4]:.1f}%), skipped={all_s[3]}.")
            if tier2_entries:
                print(f"Tier-2 desktop entries: {len(tier2_entries)} (Web Playwright skipped).")
            return 0

        if args.cmd == "run":
            if args.component:
                targets = [args.component]
            elif args.batch:
                targets = list(BATCHES[args.batch])
            else:
                print("Specify --component or --batch", file=sys.stderr)
                return 2
            res = run_parity(targets, static_only=args.static_only, with_auto=not args.no_auto)
            print(f"Parity run completed -> {res['run_dir']}")
            print(f"Total findings: {res['finding_count']} (backlog: {res['backlog']}, html: {res['html']})")
            return 0

        if args.cmd == "baseline":
            run_dir = latest_run_dir(REPORTS_ROOT)
            if not run_dir or not (run_dir / "metrics.json").exists():
                print("No completed parity run found; run `parity run` first.", file=sys.stderr)
                return 1
            metrics = _load_json(run_dir / "metrics.json")
            tier2_entries = validate_parity_governance(metrics=metrics)
            if args.component == "p0":
                comps = list(BATCHES["p0"])
            elif args.component == TIER2_TRACK:
                comps = list(dict.fromkeys(e.suite for e in tier2_entries))
            else:
                comps = [args.component]
            for c in comps:
                if c in metrics:
                    payload = {
                        "component": c,
                        "mapped_demos": metrics[c]["mapped_demos"],
                        "missing_demos": metrics[c]["missing_demos"],
                        "passed_scenarios": metrics[c]["passed_scenarios"],
                        "total_scenarios": metrics[c]["total_scenarios"],
                        "findings": [
                            {"category": k}
                            for k, v in metrics[c]["findings_by_category"].items()
                            for _ in range(v)
                        ],
                    }
                    if "track" in metrics[c]:
                        payload["track"] = metrics[c]["track"]
                    if metrics[c].get("web_skipped"):
                        payload["web_skipped"] = True
                    out = save_baseline(payload, baselines_dir=BASELINES_DIR)
                    print(f"Saved baseline: {out}")
            return 0

        if args.cmd == "check":
            run_dir = latest_run_dir(REPORTS_ROOT)
            metrics = _load_json(run_dir / "metrics.json") if (run_dir and (run_dir / "metrics.json").exists()) else None
            tier2_entries = validate_parity_governance(metrics=metrics)
            tier2_suites = list(dict.fromkeys(e.suite for e in tier2_entries))
            if not run_dir or metrics is None:
                print("No completed parity run found; run `parity run` first.", file=sys.stderr)
                return 1
            if args.component == TIER2_TRACK:
                targets = tier2_suites
            elif args.component:
                targets = [args.component]
            else:
                targets = [p.stem for p in sorted(BASELINES_DIR.glob("*.json"))] if BASELINES_DIR.exists() else []
            regressions: list[str] = []
            for c in targets:
                if c in metrics:
                    regressions.extend(check_against_baseline(metrics[c], baselines_dir=BASELINES_DIR))
            if regressions:
                for reg in regressions:
                    print(f"REGRESSION: {reg}", file=sys.stderr)
                return 1
            print(f"Parity non-regression check PASSED ({len(targets)} baselined component(s)).")
            return 0
    except Tier2GovernanceError as exc:
        print(f"GOVERNANCE ERROR: {exc}", file=sys.stderr)
        return 1

    return 1


if __name__ == "__main__":
    raise SystemExit(main())
