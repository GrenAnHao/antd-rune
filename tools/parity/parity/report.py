"""Generates HTML report (`index.html`), `summary.md`, and severity-sorted `backlog.json`."""

from __future__ import annotations

import html
import json
from pathlib import Path
from typing import Any

from .compare_tree import Finding

SEVERITY_ORDER: dict[str, int] = {
    "missing-demo": 0,
    "interaction-broken": 1,
    "missing-element": 2,
    "extra-element": 2,
    "layout-major": 3,
    "color": 4,
    "typography": 4,
    "motion": 5,
    "layout-minor": 6,
    "pixel-only": 7,
}


def sort_findings(findings: list[Finding]) -> list[Finding]:
    return sorted(
        findings,
        key=lambda f: (SEVERITY_ORDER.get(f.category, f.severity_rank), f.component, f.demo, f.scenario, f.step),
    )


def write_run_reports(
    run_dir: Path,
    component_results: list[dict[str, Any]],
    all_findings: list[Finding],
    coverage_stats: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """Writes `backlog.json`, `summary.md`, and `index.html` into `run_dir`."""
    run_dir.mkdir(parents=True, exist_ok=True)
    sorted_findings = sort_findings(all_findings)

    # 1. backlog.json
    backlog_payload = [f.to_dict() for f in sorted_findings]
    (run_dir / "backlog.json").write_text(
        json.dumps(backlog_payload, indent=2, ensure_ascii=False),
        encoding="utf-8",
    )

    # 2. summary.md
    md_lines = [
        f"# Ant Design Parity Report ({run_dir.name})",
        "",
        "| Component | Mapped Demos | Passed Scenarios | Total Scenarios | Critical/Major Findings | Motion/Minor Findings |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for comp_res in component_results:
        c = comp_res["component"]
        f_list: list[Finding] = comp_res["findings"]
        crit = sum(1 for x in f_list if SEVERITY_ORDER.get(x.category, 9) <= 4)
        minor = len(f_list) - crit
        md_lines.append(
            f"| `{c}` | {comp_res['mapped_demos']} | {comp_res['passed_scenarios']} | {comp_res['total_scenarios']} | {crit} | {minor} |"
        )

    md_lines += ["", f"Total prioritized backlog items: **{len(sorted_findings)}**", ""]
    if sorted_findings:
        md_lines += ["## Top Priority Findings", ""]
        for f in sorted_findings[:25]:
            md_lines.append(
                f"- **[{f.category}]** `{f.component}/{f.demo}` ({f.scenario} / {f.step}) `{f.element}`: {f.message}"
            )
    (run_dir / "summary.md").write_text("\n".join(md_lines) + "\n", encoding="utf-8")

    # 3. index.html
    sections: list[str] = []
    for comp_res in component_results:
        c = html.escape(comp_res["component"])
        demo_blocks: list[str] = []
        for demo in comp_res.get("demos", []):
            d_title = html.escape(f"{demo['official_demo']}  ↔  {demo['rune_demo']}")
            sc_blocks: list[str] = []
            for sc in demo.get("scenarios", []):
                step_rows: list[str] = []
                for st in sc.get("steps", []):
                    triptych_rel = ""
                    if st.get("triptych"):
                        try:
                            triptych_rel = Path(st["triptych"]).relative_to(run_dir).as_posix()
                        except ValueError:
                            triptych_rel = Path(st["triptych"]).as_posix()
                    img_html = (
                        f'<img src="{html.escape(triptych_rel)}" loading="lazy" style="max-width:100%;border:1px solid #eee;border-radius:6px;" />'
                        if triptych_rel
                        else ""
                    )
                    diffs_html = "".join(
                        f"<li><b>[{html.escape(f.category)}]</b> <code>{html.escape(f.element)}</code>: {html.escape(f.message)}</li>"
                        for f in st.get("findings", [])
                    )
                    pix = st.get("pixel_metrics") or {}
                    pix_badge = f"dE>8: {pix.get('pct_delta_e_gt_8', '-')}%" if pix else ""
                    ok_msg = (
                        "✓ Tier-2 desktop check passed (Web Playwright skipped)"
                        if demo.get("web_skipped")
                        else "✓ All tree/style/motion thresholds passed"
                    )
                    step_rows.append(
                        f"<div class='step'><h4>Step: {html.escape(st['name'])} <span class='badge'>{html.escape(pix_badge)}</span></h4>"
                        f"{img_html}"
                        f"{'<ul>' + diffs_html + '</ul>' if diffs_html else f'<p class=ok>{ok_msg}</p>'}"
                        f"</div>"
                    )
                sc_blocks.append(
                    f"<details open><summary><b>Scenario: {html.escape(sc['name'])}</b></summary>{''.join(step_rows)}</details>"
                )
            demo_blocks.append(f"<div class='demo'><h3>{d_title}</h3>{''.join(sc_blocks)}</div>")
        sections.append(f"<section class='comp'><h2>{c}</h2>{''.join(demo_blocks)}</section>")

    html_doc = f"""<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8" />
<title>antd-rune Parity Report ({html.escape(run_dir.name)})</title>
<style>
body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Microsoft YaHei', sans-serif; margin: 24px; color: #1f1f1f; background: #fafafa; }}
h1 {{ margin-top: 0; }}
.comp {{ background: #fff; border: 1px solid #e8e8e8; border-radius: 8px; padding: 16px 20px; margin-bottom: 20px; }}
.demo {{ border-top: 1px solid #f0f0f0; padding-top: 12px; margin-top: 12px; }}
.step {{ margin: 10px 0 16px 12px; }}
.badge {{ font-size: 12px; color: #555; font-weight: 400; margin-left: 8px; }}
.ok {{ color: #389e0d; font-size: 13px; }}
ul {{ color: #cf1322; font-size: 13px; }}
</style>
</head>
<body>
<h1>Ant Design v6.7.3 ↔ antd-rune Parity Report</h1>
<p>Total prioritized findings: <b>{len(sorted_findings)}</b></p>
{''.join(sections)}
</body>
</html>
"""
    (run_dir / "index.html").write_text(html_doc, encoding="utf-8")
    return {
        "run_dir": str(run_dir),
        "finding_count": len(sorted_findings),
        "backlog": str(run_dir / "backlog.json"),
        "summary": str(run_dir / "summary.md"),
        "html": str(run_dir / "index.html"),
    }
