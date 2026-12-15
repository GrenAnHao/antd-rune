"""Manifest extraction, curated/auto mapping generation, and coverage reporting."""

from __future__ import annotations

import json
import re
import subprocess
import tomllib
from dataclasses import asdict, dataclass
from difflib import SequenceMatcher
from pathlib import Path
from typing import Any

from .config import (
    COVERAGE_PATH,
    MANIFEST_PATH,
    MAPPING_PATH,
    P0_COMPONENTS,
    REF_COMPONENTS_DIR,
    find_gallery_exe,
)

CODE_RE = re.compile(r'<code\s+src="\./demo/([^"]+)\.tsx"([^>]*)>([^<]*)</code>')
IFRAME_RE = re.compile(r'iframe="(\d+)"')
VERSION_RE = re.compile(r'version="([^"]+)"')
DEBUG_RE = re.compile(r'(?:^|\s)debug(?:\s|$|=)')

SKIP_SUFFIXES = ("_semantic", "style-class")

# Curated 1:1 mappings for the 16 P0 components (`official_demo -> rune_demo_id`).
CURATED_P0_MAPPINGS: dict[str, dict[str, str]] = {
    "button": {
        "basic": "button-sugar",
        "color-variant": "button-color-variant",
        "icon": "button-icon",
        "icon-placement": "button-icon-pos",
        "size": "button-size",
        "disabled": "button-disabled",
        "loading": "button-loading",
        "multiple": "button-multiple",
        "ghost": "button-danger-ghost",
        "danger": "button-danger-ghost",
        "block": "button-block",
        "linear-gradient": "button-linear-gradient",
        "wave": "button-wave",
        "chinese-space": "button-chinese-space",
    },
    "input": {
        "basic": "inp-basic",
        "size": "inp-size",
        "variant": "inp-variants",
        "search-input": "inp-search",
        "search-input-loading": "inp-search",
        "textarea": "inp-ta-count",
        "autosize-textarea": "inp-ta-count",
        "otp": "inp-otp",
        "password-input": "inp-password",
        "allowClear": "inp-basic",
        "show-count": "inp-ta-count",
        "status": "inp-status",
        "presuffix": "inp-basic",
    },
    "select": {
        "basic": "sel-single",
        "search": "sel-single",
        "multiple": "sel-multi",
        "size": "sel-size-status",
        "tags": "sel-tags",
        "optgroup": "sel-tags",
        "variant": "sel-variants",
        "status": "sel-size-status",
        "maxCount": "sel-multi",
    },
    "checkbox": {
        "basic": "chk-basic",
        "disabled": "chk-disabled",
        "controller": "chk-controller",
        "group": "chk-group",
        "check-all": "chk-all",
        "layout": "chk-layout",
    },
    "radio": {
        "basic": "radio-basic",
        "disabled": "radio-basic",
        "radiogroup": "radio-group",
        "radiogroup-more": "radio-group",
        "radiogroup-block": "radio-block",
        "radiobutton": "radio-button",
        "size": "radio-size",
        "radiobutton-solid": "radio-button",
    },
    "switch": {
        "basic": "sw-basic",
        "disabled": "sw-disabled",
        "text": "sw-text",
        "size": "sw-size",
        "loading": "sw-loading",
    },
    "tabs": {
        "basic": "tabs-line",
        "icon": "tabs-line",
        "extra": "tabs-line",
        "centered": "tabs-centered",
        "custom-indicator": "tabs-centered",
        "size": "tabs-size-pos",
        "placement": "tabs-size-pos",
        "card": "tabs-card",
        "editable-card": "tabs-editable",
    },
    "menu": {
        "horizontal": "menu-horiz",
        "inline": "menu-inline",
        "inline-collapsed": "menu-collapsed",
        "tooltip": "menu-tooltip",
        "sider-current": "menu-accordion",
        "vertical": "menu-vertical",
        "theme": "menu-theme",
        "submenu-theme": "menu-submenu-theme",
        "switch-mode": "menu-switch",
    },
    "anchor": {
        "basic": "anchor-vert",
        "horizontal": "anchor-horiz",
        "onChange": "anchor-onchange",
        "onClick": "anchor-onclick",
        "static": "anchor-onclick",
    },
    "dropdown": {
        "basic": "dd-basic",
        "extra": "dd-extra",
        "placement": "dd-placement",
        "arrow": "dd-arrow",
        "item": "dd-item",
        "arrow-center": "dd-arrow-center",
        "trigger": "dd-trigger",
        "event": "dd-event",
        "dropdown-button": "dd-button",
        "custom-dropdown": "dd-custom-dropdown",
        "sub-menu": "dd-sub-menu",
        "overlay-open": "dd-overlay-open",
        "context-menu": "dd-context-menu",
        "loading": "dd-loading",
        "selectable": "dd-selectable",
    },
    "modal": {
        "basic": "modal-basic",
        "async": "modal-async",
        "loading": "modal-async",
        "footer": "modal-pos-width",
        "position": "modal-pos-width",
        "width": "modal-pos-width",
        "confirm": "modal-methods",
        "static-info": "modal-methods",
    },
    "tooltip": {
        "basic": "tt-basic",
        "placement": "tt-basic",
        "arrow": "tt-basic",
        "colorful": "tt-colorful",
    },
    "popover": {
        "basic": "pop-basic",
        "control": "pop-basic",
        "triggerType": "pop-triggers",
        "arrow": "pop-triggers",
        "placement": "pop-placement",
    },
    "splitter": {
        "size": "splitter-size",
        "control": "splitter-control",
        "vertical": "splitter-vertical",
        "collapsible": "splitter-collapsible",
        "collapsibleIcon": "splitter-collapsible-icon",
        "multiple": "splitter-multiple",
        "group": "splitter-group",
        "lazy": "splitter-lazy",
        "reset": "splitter-reset",
    },
    "color-picker": {
        "base": "cp-basic",
        "size": "cp-size",
        "disabled": "cp-size",
        "format": "cp-format",
        "presets": "cp-presets",
        "disabled-alpha": "cp-alpha-clear",
        "allowClear": "cp-alpha-clear",
        "text-render": "cp-alpha-clear",
    },
    "spin": {
        "basic": "spin-basic",
        "size": "spin-sizes",
        "custom-indicator": "spin-custom-indicator",
        "nested": "spin-nested",
        "tip": "spin-tip",
        "percent": "spin-percent",
        "fullscreen": "spin-percent",
    },
    "pagination": {
        "basic": "pg-basic",
        "align": "pg-align",
        "more": "pg-more",
        "changer": "pg-changer",
        "jump": "pg-jump",
        "mini": "pg-mini",
        "simple": "pg-simple",
        "controlled": "pg-controlled",
        "total": "pg-total",
        "all": "pg-all",
        "itemRender": "pg-item-render",
        "components": "pg-components",
    },
    "steps": {
        "simple": "steps-simple",
        "error": "steps-error",
        "vertical": "steps-vertical",
        "clickable": "steps-clickable",
        "panel": "steps-panel",
        "icon": "steps-icon",
        "title-placement": "steps-title-placement",
        "max-count": "steps-max-count",
        "progress-dot": "steps-progress-dot",
        "nav": "steps-nav",
        "inline": "steps-inline",
        "inline-variant": "steps-inline-variant",
        "style-class": "steps-style-class",
    },
}


@dataclass
class OfficialDemo:
    component: str
    demo: str
    title: str
    iframe_height: int | None
    version: str | None
    debug: bool


@dataclass
class RuneDemo:
    slug: str
    id: str
    title: str


def parse_official_demos(ref_dir: Path = REF_COMPONENTS_DIR) -> list[OfficialDemo]:
    """Parses `.ref/ant-design/components/*/index.zh-CN.md` for all `<code src>` blocks."""
    out: list[OfficialDemo] = []
    for comp_dir in sorted(ref_dir.iterdir()):
        if not comp_dir.is_dir():
            continue
        md_path = comp_dir / "index.zh-CN.md"
        if not md_path.exists():
            continue
        raw = md_path.read_text(encoding="utf-8")
        for m in CODE_RE.finditer(raw):
            demo_name = m.group(1).strip()
            attrs = m.group(2)
            title = m.group(3).strip()
            iframe_m = IFRAME_RE.search(attrs)
            ver_m = VERSION_RE.search(attrs)
            out.append(
                OfficialDemo(
                    component=comp_dir.name,
                    demo=demo_name,
                    title=title,
                    iframe_height=int(iframe_m.group(1)) if iframe_m else None,
                    version=ver_m.group(1) if ver_m else None,
                    debug=bool(DEBUG_RE.search(attrs)),
                )
            )
    return out


def fetch_rune_demos(exe: Path | None = None) -> list[RuneDemo]:
    """Invokes `antd-gallery.exe -- --list-demos` and parses its UTF-8 JSON output."""
    exe = exe or find_gallery_exe()
    if not exe.exists():
        raise FileNotFoundError(
            f"Gallery binary not found at {exe}. Build it with: cargo build -p antd-gallery --profile test-quick"
        )
    proc = subprocess.run(
        [str(exe), "--", "--list-demos"],
        capture_output=True,
        check=True,
    )
    items = json.loads(proc.stdout.decode("utf-8"))
    return [RuneDemo(slug=x["slug"], id=x["id"], title=x["title"]) for x in items]


def classify_default_skip(component: str, demo_name: str, ref_dir: Path = REF_COMPONENTS_DIR) -> str | None:
    """Returns a canonical skip reason for demos without a native Rune counterpart."""
    # Never auto-skip curated mapped demos like button/linear-gradient or steps/style-class.
    if demo_name in CURATED_P0_MAPPINGS.get(component, {}):
        return None
    for pat in SKIP_SUFFIXES:
        if pat in demo_name:
            return "no-css-class-model"
    tsx_path = ref_dir / component / "demo" / f"{demo_name}.tsx"
    if tsx_path.exists():
        txt = tsx_path.read_text(encoding="utf-8", errors="ignore")
        if ("createStyles" in txt or "makeStyles" in txt) and "linearGradient" not in txt.lower():
            return "no-css-class-model"
    return None


def _fuzzy_match_demo(
    off: OfficialDemo,
    rune_list: list[RuneDemo],
) -> str | None:
    """Best-effort initial match for non-P0 components."""
    curated = CURATED_P0_MAPPINGS.get(off.component, {})
    if off.demo in curated:
        candidate = curated[off.demo]
        if any(r.id == candidate for r in rune_list):
            return candidate
    norm_demo = off.demo.lower().replace("_", "-")
    best_id: str | None = None
    best_score = 0.0
    for r in rune_list:
        id_tail = r.id.split("-", 1)[1] if "-" in r.id else r.id
        score = max(
            SequenceMatcher(None, norm_demo, id_tail.lower()).ratio(),
            SequenceMatcher(None, off.title, r.title).ratio() if off.title else 0.0,
        )
        if score > best_score:
            best_score = score
            best_id = r.id
    return best_id if best_score >= 0.62 else None


def build_manifest(
    write: bool = True,
    ref_dir: Path = REF_COMPONENTS_DIR,
    exe: Path | None = None,
) -> dict[str, Any]:
    """Extracts official + Rune demo manifests and writes `manifest.json`."""
    official = parse_official_demos(ref_dir)
    rune_demos = fetch_rune_demos(exe)
    payload = {
        "official_version": "6.7.3",
        "p0_components": list(P0_COMPONENTS),
        "official_total": len(official),
        "official_visible": sum(1 for d in official if not d.debug),
        "rune_total": len(rune_demos),
        "official": [asdict(d) for d in official],
        "rune": [asdict(d) for d in rune_demos],
    }
    if write:
        MANIFEST_PATH.parent.mkdir(parents=True, exist_ok=True)
        MANIFEST_PATH.write_text(json.dumps(payload, indent=2, ensure_ascii=False), encoding="utf-8")
    return payload


def _toml_quote(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def generate_initial_mapping(
    manifest: dict[str, Any],
    out_path: Path = MAPPING_PATH,
    ref_dir: Path = REF_COMPONENTS_DIR,
) -> dict[str, dict[str, Any]]:
    """Writes `mapping.toml` grouped by component for all official visible demos."""
    rune_by_comp: dict[str, list[RuneDemo]] = {}
    for item in manifest["rune"]:
        rune_by_comp.setdefault(item["slug"], []).append(RuneDemo(**item))

    lines: list[str] = [
        "# Mapping between official Ant Design v6.7.3 visible demos and antd-rune gallery demos.",
        '# Syntax per component: `"official-demo" = "rune-demo-id"`, `{ skip = "reason" }`, or `{ missing = true }`.',
        "",
    ]
    parsed_map: dict[str, dict[str, Any]] = {}

    off_by_comp: dict[str, list[OfficialDemo]] = {}
    for item in manifest["official"]:
        od = OfficialDemo(**item)
        if not od.debug:
            off_by_comp.setdefault(od.component, []).append(od)

    for comp in sorted(off_by_comp.keys()):
        lines.append(f"[{comp}]")
        comp_entries: dict[str, Any] = {}
        rlist = rune_by_comp.get(comp, [])
        for od in off_by_comp[comp]:
            skip_reason = classify_default_skip(comp, od.demo, ref_dir)
            if skip_reason:
                lines.append(f"{_toml_quote(od.demo)} = {{ skip = {_toml_quote(skip_reason)} }}")
                comp_entries[od.demo] = {"skip": skip_reason}
                continue
            matched = _fuzzy_match_demo(od, rlist)
            if matched:
                if od.iframe_height:
                    lines.append(
                        f"{_toml_quote(od.demo)} = {{ rune = {_toml_quote(matched)}, iframe = {od.iframe_height} }}"
                    )
                    comp_entries[od.demo] = {"rune": matched, "iframe": od.iframe_height}
                else:
                    lines.append(f"{_toml_quote(od.demo)} = {_toml_quote(matched)}")
                    comp_entries[od.demo] = matched
            else:
                lines.append(f"{_toml_quote(od.demo)} = {{ missing = true }}")
                comp_entries[od.demo] = {"missing": True}
        lines.append("")
        parsed_map[comp] = comp_entries

    out_path.write_text("\n".join(lines), encoding="utf-8")
    return parsed_map


def load_mapping(path: Path = MAPPING_PATH) -> dict[str, dict[str, Any]]:
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def normalize_map_entry(entry: Any) -> dict[str, Any]:
    if isinstance(entry, str):
        return {"status": "mapped", "rune": entry}
    if isinstance(entry, dict):
        if "skip" in entry:
            return {"status": "skip", "reason": entry["skip"]}
        if entry.get("missing"):
            return {"status": "missing"}
        if "rune" in entry:
            return {
                "status": "mapped",
                "rune": entry["rune"],
                "iframe": entry.get("iframe"),
            }
    return {"status": "missing"}


def write_coverage_report(
    manifest: dict[str, Any],
    mapping: dict[str, dict[str, Any]],
    out_path: Path = COVERAGE_PATH,
) -> dict[str, Any]:
    """Generates `coverage.md` and returns aggregate P0 and All stats."""
    off_by_comp: dict[str, list[OfficialDemo]] = {}
    for item in manifest["official"]:
        od = OfficialDemo(**item)
        if not od.debug:
            off_by_comp.setdefault(od.component, []).append(od)

    rune_counts: dict[str, int] = {}
    for item in manifest["rune"]:
        rune_counts[item["slug"]] = rune_counts.get(item["slug"], 0) + 1

    rows: list[dict[str, Any]] = []
    for comp in sorted(off_by_comp.keys()):
        demos = off_by_comp[comp]
        comp_map = mapping.get(comp, {})
        mapped = 0
        missing = 0
        skipped = 0
        skip_reasons: set[str] = set()
        for od in demos:
            st = normalize_map_entry(comp_map.get(od.demo, {"missing": True}))
            if st["status"] == "mapped":
                mapped += 1
            elif st["status"] == "skip":
                skipped += 1
                skip_reasons.add(str(st["reason"]))
            else:
                missing += 1
        denom = mapped + missing
        pct = (100.0 * mapped / denom) if denom else 100.0
        rows.append(
            {
                "component": comp,
                "p0": comp in P0_COMPONENTS,
                "official_visible": len(demos),
                "rune_demos": rune_counts.get(comp, 0),
                "mapped": mapped,
                "missing": missing,
                "skipped": skipped,
                "coverage_pct": pct,
                "skip_reasons": sorted(skip_reasons),
            }
        )

    p0_rows = [r for r in rows if r["p0"]]

    def agg(sub: list[dict[str, Any]]) -> tuple[int, int, int, int, float]:
        vis = sum(r["official_visible"] for r in sub)
        mp = sum(r["mapped"] for r in sub)
        ms = sum(r["missing"] for r in sub)
        sk = sum(r["skipped"] for r in sub)
        pct = (100.0 * mp / (mp + ms)) if (mp + ms) else 100.0
        return vis, mp, ms, sk, pct

    p0_agg = agg(p0_rows)
    all_agg = agg(rows)

    md: list[str] = [
        "# Official Ant Design v6.7.3 Demo Coverage (`coverage.md`)",
        "",
        f"- **P0 Batch ({len(p0_rows)} components)**: Official visible `{p0_agg[0]}`, Mapped `{p0_agg[1]}`, Missing `{p0_agg[2]}`, Skipped `{p0_agg[3]}`, Coverage **`{p0_agg[4]:.1f}%`** *(excl. skipped)*",
        f"- **All Components ({len(rows)} official components)**: Official visible `{all_agg[0]}`, Mapped `{all_agg[1]}`, Missing `{all_agg[2]}`, Skipped `{all_agg[3]}`, Coverage **`{all_agg[4]:.1f}%`** *(excl. skipped)*",
        "",
        "## P0 Components",
        "",
        "| Component | Official Visible | Rune Demos | Mapped | Missing | Skipped | Coverage | Skip Reasons |",
        "|---|---:|---:|---:|---:|---:|---:|---|",
    ]
    for r in p0_rows:
        md.append(
            f"| `{r['component']}` | {r['official_visible']} | {r['rune_demos']} | {r['mapped']} | {r['missing']} | {r['skipped']} | {r['coverage_pct']:.1f}% | {', '.join(r['skip_reasons']) or '-'} |"
        )
    md += [
        "",
        "## All Components",
        "",
        "| Component | Batch | Official Visible | Rune Demos | Mapped | Missing | Skipped | Coverage |",
        "|---|---|---:|---:|---:|---:|---:|---:|",
    ]
    for r in rows:
        b = "P0" if r["p0"] else "-"
        md.append(
            f"| `{r['component']}` | {b} | {r['official_visible']} | {r['rune_demos']} | {r['mapped']} | {r['missing']} | {r['skipped']} | {r['coverage_pct']:.1f}% |"
        )
    out_path.write_text("\n".join(md) + "\n", encoding="utf-8")
    return {"p0": p0_agg, "all": all_agg, "rows": rows}
