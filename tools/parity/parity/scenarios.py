"""Shared role+text scenario DSL and automatic interaction scenario synthesis."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Any

import yaml

from .config import DEFAULT_VIEWPORT, SCENARIOS_DIR

INTERACTIVE_ROLES = {"button", "link", "tab", "checkbox", "radio", "switch"}
ANIMATED_CLICK_ROLES = {"button", "link", "tab", "switch"}


@dataclass
class Scenario:
    name: str
    steps: list[dict[str, Any]]
    viewport: tuple[int, int] = DEFAULT_VIEWPORT
    source: str = "yaml"


def normalize_role(raw: str | None) -> str:
    r = (raw or "").strip().lower()
    mapping = {
        "textbox": "text-input",
        "text-input": "text-input",
        "searchbox": "text-input",
        "a": "link",
        "link": "link",
        "button": "button",
        "tab": "tab",
        "checkbox": "checkbox",
        "radio": "radio",
        "switch": "switch",
        "menuitem": "menuitem",
        "menuitemcheckbox": "menuitem",
        "menuitemradio": "menuitem",
        "option": "option",
        "slider": "slider",
        "dialog": "dialog",
        "tooltip": "tooltip",
        "progressbar": "spin",
        "spin": "spin",
        "indicator": "indicator",
        "wave": "wave",
        "icon": "icon",
        "label": "text",
        "text": "text",
        "navigation": "navigation",
    }
    return mapping.get(r, r or "group")


def load_component_yaml(component: str, scenarios_dir: Path = SCENARIOS_DIR) -> dict[str, Any]:
    path = scenarios_dir / f"{component}.yaml"
    if not path.exists():
        return {}
    data = yaml.safe_load(path.read_text(encoding="utf-8"))
    return data if isinstance(data, dict) else {}


def _parse_scenario_list(raw_list: Any, default_prefix: str = "curated") -> list[Scenario]:
    if not isinstance(raw_list, list):
        return []
    # Either a direct list of steps (`- capture: static ...`) or a list of named `{name, viewport?, steps}` blocks.
    if raw_list and all(isinstance(x, dict) and "steps" in x for x in raw_list):
        out: list[Scenario] = []
        for idx, blk in enumerate(raw_list):
            vp = blk.get("viewport")
            vp_t = (int(vp[0]), int(vp[1])) if isinstance(vp, (list, tuple)) and len(vp) == 2 else DEFAULT_VIEWPORT
            out.append(Scenario(name=str(blk.get("name", f"{default_prefix}_{idx}")), steps=list(blk["steps"]), viewport=vp_t))
        return out
    return [Scenario(name=default_prefix, steps=raw_list)]


def get_scenarios_for_demo(
    component: str,
    official_demo: str,
    rune_demo: str,
    *,
    static_only: bool = False,
    scenarios_dir: Path = SCENARIOS_DIR,
) -> list[Scenario]:
    """Returns `[static]` plus any curated YAML scenarios for `component/official_demo`."""
    scenarios: list[Scenario] = [Scenario(name="static", steps=[{"capture": "static"}], source="auto")]
    if static_only:
        return scenarios

    yml = load_component_yaml(component, scenarios_dir)
    for key in (f"{component}/{official_demo}", official_demo, rune_demo):
        if key in yml:
            scenarios.extend(_parse_scenario_list(yml[key], default_prefix=key.replace("/", "_")))
    return scenarios


def build_auto_interaction_scenarios(
    web_probe: dict[str, Any],
    rune_probe: dict[str, Any],
    max_controls: int = 2,
) -> list[Scenario]:
    """Synthesizes shared hover + press + Tab focus checks for enabled controls present on both sides."""
    disabled_pairs: set[tuple[str, str]] = set()
    for probe in (web_probe, rune_probe):
        for el in probe.get("elements", []):
            if el.get("disabled"):
                r = normalize_role(el.get("role"))
                txt = (el.get("name") or el.get("text") or "").strip()
                if r and txt:
                    disabled_pairs.add((r, txt))

    web_controls: list[tuple[str, str]] = []
    for el in web_probe.get("elements", []):
        if el.get("disabled"):
            continue
        r = normalize_role(el.get("role"))
        txt = (el.get("name") or el.get("text") or "").strip()
        if r in INTERACTIVE_ROLES and txt and len(txt) <= 40:
            pair = (r, txt)
            if pair not in disabled_pairs and pair not in web_controls:
                web_controls.append(pair)

    rune_pairs = {
        (normalize_role(el.get("role")), (el.get("name") or el.get("text") or "").strip())
        for el in rune_probe.get("elements", [])
        if not el.get("disabled")
    }
    shared = [p for p in web_controls if p in rune_pairs][:max_controls]

    out: list[Scenario] = []
    for idx, (role, txt) in enumerate(shared):
        loc = {"role": role, "text": txt}
        steps: list[dict[str, Any]] = [
            {"hover": loc},
            {"capture": f"auto_hover_{idx}"},
            {"click": loc},
        ]
        if role in ANIMATED_CLICK_ROLES:
            steps.append({"capture": {"name": f"auto_press_{idx}", "at_ms": [0, 100, 300]}})
        else:
            steps.append({"capture": f"auto_press_{idx}"})
        out.append(Scenario(name=f"auto_ctrl_{idx}", steps=steps, source="auto"))

    if shared:
        out.append(
            Scenario(
                name="auto_tab_focus",
                steps=[{"key": "Tab"}, {"capture": "after_tab"}],
                source="auto",
            )
        )
    return out
