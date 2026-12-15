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
    ALLOWED_TIER1_SKIP_REASONS,
    ALLOWED_TIER2_VERIFY_MODES,
    COVERAGE_PATH,
    MANIFEST_PATH,
    MAPPING_PATH,
    P0_COMPONENTS,
    REF_COMPONENTS_DIR,
    TIER1_OFFICIAL_COMPONENTS,
    TIER1_TRACK,
    TIER2_SECTION,
    TIER2_TRACK,
    canonical_component_slug,
    find_gallery_exe,
    is_tier1_component,
    is_tier2_marker,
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


class Tier2GovernanceError(ValueError):
    """Raised when `tier2-desktop` is illegally applied to Tier-1 components or official demos."""


@dataclass(frozen=True)
class Tier2DesktopEntry:
    suite: str
    demo: str
    rune: str | None
    gallery_slug: str | None = None
    verify: str = "headless+dx12"
    reason: str = "desktop-only extension"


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
        '# Tier-1 syntax per official component: `"official-demo" = "rune-demo-id"`, `{ skip = "no-css-class-model" }`, or `{ missing = true }`.',
        '# Tier-2 desktop-only additions (never Tier-1 components/demos): `[tier2-desktop.<suite>]` with `"demo" = { rune = "rune-id", verify = "headless+dx12", reason = "..." }`.',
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


def _tier2_normalized(entry: dict[str, Any]) -> dict[str, Any]:
    return {
        "status": "tier2-desktop",
        "track": TIER2_TRACK,
        "rune": entry.get("rune"),
        "verify": str(entry.get("verify", "headless+dx12")),
        "reason": str(entry.get("reason", "desktop-only extension")),
        "gallery_slug": entry.get("gallery_slug"),
    }


def normalize_map_entry(entry: Any, *, default_track: str = TIER1_TRACK) -> dict[str, Any]:
    if default_track == TIER2_TRACK:
        if isinstance(entry, str):
            return _tier2_normalized({"rune": entry})
        if isinstance(entry, dict):
            if "skip" in entry:
                return {"status": "skip", "reason": entry["skip"]}
            if entry.get("missing"):
                return {"status": "missing"}
            return _tier2_normalized(entry)
        return {"status": "missing"}

    if isinstance(entry, str):
        return {"status": "mapped", "rune": entry}
    if isinstance(entry, dict):
        if (
            is_tier2_marker(entry.get("track"))
            or is_tier2_marker(entry.get("tier"))
            or entry.get("tier2_desktop") is True
        ):
            return _tier2_normalized(entry)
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


def _collect_official_index(
    manifest: dict[str, Any] | None = None,
    ref_dir: Path | None = None,
) -> tuple[set[str], dict[str, set[str]]]:
    official_components: set[str] = set(TIER1_OFFICIAL_COMPONENTS)
    official_demos_by_comp: dict[str, set[str]] = {}

    if manifest is not None:
        for item in manifest.get("official", []):
            comp = str(item["component"])
            demo = str(item["demo"])
            official_components.add(comp)
            official_demos_by_comp.setdefault(comp, set()).add(demo)
        return official_components, official_demos_by_comp

    if ref_dir is not None and ref_dir.exists():
        for od in parse_official_demos(ref_dir):
            official_components.add(od.component)
            official_demos_by_comp.setdefault(od.component, set()).add(od.demo)
        return official_components, official_demos_by_comp

    if MANIFEST_PATH.exists():
        try:
            loaded = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
            for item in loaded.get("official", []):
                comp = str(item["component"])
                demo = str(item["demo"])
                official_components.add(comp)
                official_demos_by_comp.setdefault(comp, set()).add(demo)
        except (OSError, json.JSONDecodeError, KeyError):
            pass

    return official_components, official_demos_by_comp


_ENTRY_META_KEYS = frozenset(
    {
        "rune",
        "verify",
        "reason",
        "gallery_slug",
        "track",
        "tier",
        "tier2_desktop",
        "skip",
        "missing",
        "iframe",
        "official_demo",
    }
)


def _looks_like_entry_dict(value: dict[str, Any]) -> bool:
    if not value:
        return False
    if any(isinstance(v, dict) for v in value.values()):
        return False
    return any(k in _ENTRY_META_KEYS for k in value.keys())


def validate_manifest(
    manifest: dict[str, Any],
    *,
    strict_all_tier1: bool = False,
) -> None:
    """Verifies `manifest.json` preserves Tier-1 official components with zero Tier-2 exemptions."""
    seen_components: set[str] = set()
    for item in manifest.get("official", []):
        if not isinstance(item, dict):
            raise Tier2GovernanceError("Malformed official demo record in manifest.")
        comp = str(item.get("component", ""))
        demo = str(item.get("demo", ""))
        seen_components.add(canonical_component_slug(comp))
        for field in ("track", "tier", "skip", "tier2_desktop"):
            if is_tier2_marker(item.get(field)):
                raise Tier2GovernanceError(
                    f"Official Tier-1 manifest entry '{comp}/{demo}' cannot carry `{TIER2_TRACK}` exemption."
                )

    if strict_all_tier1:
        missing_tier1 = sorted(TIER1_OFFICIAL_COMPONENTS - seen_components)
        if missing_tier1:
            raise Tier2GovernanceError(
                f"Manifest is missing standard Tier-1 official components: {missing_tier1}"
            )


def validate_mapping(
    mapping: dict[str, Any],
    *,
    manifest: dict[str, Any] | None = None,
    ref_dir: Path | None = None,
) -> list[Tier2DesktopEntry]:
    """Validates dual-track governance and returns all declared `tier2-desktop` entries.

    Rejects any attempt to mark a standard Tier-1 component or Tier-1 official demo as
    `tier2-desktop`, or to use non-standard skip reasons on Tier-1 components.
    """
    official_components, official_demos_by_comp = _collect_official_index(manifest, ref_dir)
    tier2_entries: list[Tier2DesktopEntry] = []

    def _validate_tier2_entry(suite: str, demo: str, raw_entry: Any) -> Tier2DesktopEntry:
        if is_tier1_component(suite, official_components):
            raise Tier2GovernanceError(
                f"Standard Tier-1 component '{suite}' cannot be marked or grouped as `{TIER2_TRACK}`."
            )
        if isinstance(raw_entry, dict):
            if "official_demo" in raw_entry:
                raise Tier2GovernanceError(
                    f"Tier-2 entry '{suite}/{demo}' cannot override official Tier-1 demo '{raw_entry['official_demo']}'."
                )
            if "skip" in raw_entry or raw_entry.get("missing"):
                raise Tier2GovernanceError(
                    f"Tier-2 entry '{suite}/{demo}' cannot use Tier-1 `skip` or `missing` markers."
                )
            for key in ("track", "tier"):
                if key in raw_entry and not is_tier2_marker(raw_entry[key]):
                    raise Tier2GovernanceError(
                        f"Tier-2 entry '{suite}/{demo}' has invalid `{key}` value {raw_entry[key]!r}."
                    )
            gallery_slug = raw_entry.get("gallery_slug")
            if gallery_slug is not None:
                gs_str = str(gallery_slug).strip()
                if not gs_str:
                    raise Tier2GovernanceError(f"Tier-2 entry '{suite}/{demo}' has empty `gallery_slug`.")
                gs_canon = canonical_component_slug(gs_str)
                off_demos = (
                    official_demos_by_comp.get(gs_str, set())
                    | official_demos_by_comp.get(gs_canon, set())
                )
                if demo in off_demos:
                    raise Tier2GovernanceError(
                        f"Tier-2 entry '{suite}/{demo}' cannot claim official Tier-1 demo '{gs_str}/{demo}'."
                    )

        norm = normalize_map_entry(raw_entry, default_track=TIER2_TRACK)
        verify = str(norm.get("verify") or "headless+dx12").strip().lower()
        if verify not in ALLOWED_TIER2_VERIFY_MODES:
            raise Tier2GovernanceError(
                f"Tier-2 entry '{suite}/{demo}' has invalid `verify` mode '{verify}'; "
                f"expected one of {sorted(ALLOWED_TIER2_VERIFY_MODES)}."
            )
        rune_id_raw = norm.get("rune")
        rune_id = str(rune_id_raw).strip() if isinstance(rune_id_raw, str) and rune_id_raw.strip() else None
        if verify != "headless" and not rune_id:
            raise Tier2GovernanceError(
                f"Tier-2 entry '{suite}/{demo}' requires a non-empty `rune` demo ID (or `verify = \"headless\"`)."
            )
        gallery_slug_val = norm.get("gallery_slug")
        return Tier2DesktopEntry(
            suite=suite,
            demo=demo,
            rune=rune_id,
            gallery_slug=str(gallery_slug_val).strip() if gallery_slug_val else None,
            verify=verify,
            reason=str(norm.get("reason") or "desktop-only extension"),
        )

    for comp, comp_val in mapping.items():
        if comp == TIER2_SECTION:
            if not isinstance(comp_val, dict):
                raise Tier2GovernanceError(f"`[{TIER2_SECTION}]` must be a TOML table.")
            for sub_key, sub_val in comp_val.items():
                if isinstance(sub_val, dict) and not _looks_like_entry_dict(sub_val):
                    if is_tier1_component(sub_key, official_components):
                        raise Tier2GovernanceError(
                            f"Standard Tier-1 component '{sub_key}' cannot be declared under `[{TIER2_SECTION}.{sub_key}]`."
                        )
                    for d_key, d_val in sub_val.items():
                        tier2_entries.append(_validate_tier2_entry(sub_key, str(d_key), d_val))
                else:
                    if "/" in str(sub_key):
                        suite_name, demo_name = str(sub_key).split("/", 1)
                    else:
                        if is_tier1_component(str(sub_key), official_components):
                            raise Tier2GovernanceError(
                                f"Standard Tier-1 component '{sub_key}' cannot be declared under `[{TIER2_SECTION}]`."
                            )
                        suite_name, demo_name = TIER2_SECTION, str(sub_key)
                    tier2_entries.append(_validate_tier2_entry(suite_name, demo_name, sub_val))
            continue

        if not isinstance(comp_val, dict):
            raise Tier2GovernanceError(f"Mapping section `[{comp}]` must be a TOML table.")

        section_marked_tier2 = (
            is_tier2_marker(comp_val.get("track"))
            or is_tier2_marker(comp_val.get("tier"))
            or comp_val.get("tier2_desktop") is True
        )
        if section_marked_tier2:
            if is_tier1_component(comp, official_components):
                raise Tier2GovernanceError(
                    f"Standard Tier-1 component '{comp}' cannot be marked as `{TIER2_TRACK}`."
                )
            for d_key, d_val in comp_val.items():
                if d_key in {"track", "tier", "tier2_desktop", "reason", "verify"}:
                    continue
                tier2_entries.append(_validate_tier2_entry(comp, str(d_key), d_val))
            continue

        comp_is_tier1 = is_tier1_component(comp, official_components)
        off_demos_for_comp = (
            official_demos_by_comp.get(comp, set())
            | official_demos_by_comp.get(canonical_component_slug(comp), set())
        )
        for d_key, d_val in comp_val.items():
            if d_key in {"track", "tier", "tier2_desktop"} and is_tier2_marker(d_val):
                if comp_is_tier1:
                    raise Tier2GovernanceError(
                        f"Standard Tier-1 component '{comp}' cannot be marked as `{TIER2_TRACK}`."
                    )
                continue

            norm = normalize_map_entry(d_val)
            if norm["status"] == "tier2-desktop":
                if comp_is_tier1 or d_key in off_demos_for_comp:
                    raise Tier2GovernanceError(
                        f"Standard Tier-1 component/demo '{comp}/{d_key}' cannot be exempted as `{TIER2_TRACK}`."
                    )
                tier2_entries.append(_validate_tier2_entry(comp, str(d_key), d_val))
            elif norm["status"] == "skip":
                reason = str(norm.get("reason") or "").strip()
                if (
                    is_tier2_marker(reason)
                    or "desktop" in reason.lower()
                    or reason not in ALLOWED_TIER1_SKIP_REASONS
                ):
                    raise Tier2GovernanceError(
                        f"Tier-1 demo '{comp}/{d_key}' uses forbidden skip reason '{reason}'. "
                        f"Allowed Tier-1 skip reasons: {sorted(ALLOWED_TIER1_SKIP_REASONS)}."
                    )

    return tier2_entries


def extract_tier2_entries(
    mapping: dict[str, Any],
    *,
    manifest: dict[str, Any] | None = None,
    ref_dir: Path | None = None,
) -> list[Tier2DesktopEntry]:
    """Validates `mapping` and returns all declared `tier2-desktop` entries."""
    return validate_mapping(mapping, manifest=manifest, ref_dir=ref_dir)


def write_coverage_report(
    manifest: dict[str, Any],
    mapping: dict[str, dict[str, Any]],
    out_path: Path = COVERAGE_PATH,
) -> dict[str, Any]:
    """Generates `coverage.md` and returns aggregate Tier-1 P0/All stats and Tier-2 entries."""
    validate_manifest(manifest, strict_all_tier1=False)
    tier2_entries = validate_mapping(mapping, manifest=manifest)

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

    if tier2_entries:
        md += [
            "",
            "## Tier-2 Desktop Extensions (`tier2-desktop`)",
            "",
            f"- **Tier-2 Desktop Entries (`{len(tier2_entries)}`)**: Exempt from Web Playwright comparison (verified via headless `Runtime` + DX12 snapshots; excluded from Tier-1 official coverage metrics above).",
            "",
            "| Suite | Demo | Rune Demo | Gallery Slug | Verification | Reason |",
            "|---|---|---|---|---|---|",
        ]
        for t2 in tier2_entries:
            md.append(
                f"| `{t2.suite}` | `{t2.demo}` | `{t2.rune or '-'}` | `{t2.gallery_slug or '-'}` | `{t2.verify}` | {t2.reason} |"
            )

    out_path.write_text("\n".join(md) + "\n", encoding="utf-8")
    return {
        "p0": p0_agg,
        "all": all_agg,
        "rows": rows,
        "tier2": [asdict(e) for e in tier2_entries],
    }
