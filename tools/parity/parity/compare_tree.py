"""Structural, style, typography, shadow, and focus-state comparator (primary verdict)."""

from __future__ import annotations

import math
from dataclasses import asdict, dataclass
from typing import Any

from .compare_pixels import color_delta_e, hex8_to_rgba
from .config import THRESHOLDS
from .scenarios import normalize_role

IMPORTANT_ROLES = {
    "button",
    "link",
    "tab",
    "checkbox",
    "radio",
    "switch",
    "menuitem",
    "text-input",
    "option",
    "slider",
    "dialog",
    "tooltip",
    "indicator",
    "spin",
    "wave",
}


@dataclass
class Finding:
    component: str
    demo: str
    scenario: str
    step: str
    category: str
    severity_rank: int
    element: str
    message: str
    expected: Any = None
    actual: Any = None

    def to_dict(self) -> dict[str, Any]:
        return asdict(self)


def _norm_text(s: str | None) -> str:
    return " ".join((s or "").split()).strip()


def _is_transparent(hex8: str) -> bool:
    return hex8_to_rgba(hex8)[3] == 0


def _meaningful_elements(probe: dict[str, Any]) -> list[dict[str, Any]]:
    out: list[dict[str, Any]] = []
    for el in probe.get("elements", []):
        if el.get("id") in {"parity-root", "antd-app-root"}:
            continue
        role = normalize_role(el.get("role"))
        txt = _norm_text(el.get("name") or el.get("text"))
        has_ink = (
            not _is_transparent(el.get("fill", "#00000000"))
            or any(float(bw) > 0 for bw in (el.get("borderWidths") or []))
            and not _is_transparent(el.get("borderColor", "#00000000"))
            or bool(el.get("shadows"))
            or bool(el.get("focusVisible"))
        )
        if role in IMPORTANT_ROLES or txt or has_ink:
            cp = dict(el)
            cp["role"] = role
            cp["_norm_text"] = txt
            out.append(cp)
    return out


def _effective_radius(el: dict[str, Any]) -> float:
    r = float(el.get("radius", 0.0))
    rect = el.get("rect") or [0.0, 0.0, 0.0, 0.0]
    cap = min(float(rect[2]), float(rect[3])) * 0.5
    return min(r, cap) if cap > 0 else r


def _pair_elements(
    web_els: list[dict[str, Any]],
    rune_els: list[dict[str, Any]],
) -> tuple[list[tuple[dict[str, Any], dict[str, Any]]], list[dict[str, Any]], list[dict[str, Any]]]:
    """Pairs elements by `(role, text, order)`, then nearest-neighbor for decorative elements."""
    pairs: list[tuple[dict[str, Any], dict[str, Any]]] = []
    used_w: set[int] = set()
    used_r: set[int] = set()

    # Pass 1: exact (role, normalized text) in order
    rune_buckets: dict[tuple[str, str], list[int]] = {}
    for j, re_el in enumerate(rune_els):
        key = (re_el["role"], re_el["_norm_text"])
        if key[1]:
            rune_buckets.setdefault(key, []).append(j)

    for i, we in enumerate(web_els):
        if not we["_norm_text"]:
            continue
        bucket = rune_buckets.get((we["role"], we["_norm_text"]), [])
        avail = [j for j in bucket if j not in used_r]
        if avail:
            j = avail[0]
            pairs.append((we, rune_els[j]))
            used_w.add(i)
            used_r.add(j)

    # Pass 2: cross-role text match (e.g. web span vs Rune text) when text matches cleanly
    text_buckets: dict[str, list[int]] = {}
    for j, re_el in enumerate(rune_els):
        if j not in used_r and re_el["_norm_text"]:
            text_buckets.setdefault(re_el["_norm_text"], []).append(j)
    for i, we in enumerate(web_els):
        if i in used_w or not we["_norm_text"]:
            continue
        avail = [j for j in text_buckets.get(we["_norm_text"], []) if j not in used_r]
        if avail:
            wr = we["rect"]
            j = min(
                avail,
                key=lambda jj: math.hypot(
                    (rune_els[jj]["rect"][0] - wr[0]),
                    (rune_els[jj]["rect"][1] - wr[1]),
                ),
            )
            pairs.append((we, rune_els[j]))
            used_w.add(i)
            used_r.add(j)

    # Pass 3: unlabeled decorative/indicator/icon nearest-neighbor within same role
    for i, we in enumerate(web_els):
        if i in used_w or we["_norm_text"]:
            continue
        wr = we["rect"]
        wcx, wcy = wr[0] + wr[2] * 0.5, wr[1] + wr[3] * 0.5
        best_j: int | None = None
        best_dist = 48.0
        for j, re_el in enumerate(rune_els):
            if j in used_r or re_el["_norm_text"]:
                continue
            if re_el["role"] != we["role"]:
                continue
            rr = re_el["rect"]
            rcx, rcy = rr[0] + rr[2] * 0.5, rr[1] + rr[3] * 0.5
            dist = math.hypot(rcx - wcx, rcy - wcy)
            if dist < best_dist:
                best_dist = dist
                best_j = j
        if best_j is not None:
            pairs.append((we, rune_els[best_j]))
            used_w.add(i)
            used_r.add(best_j)

    unmatched_w = [we for i, we in enumerate(web_els) if i not in used_w]
    unmatched_r = [re_el for j, re_el in enumerate(rune_els) if j not in used_r]
    return pairs, unmatched_w, unmatched_r


def compare_trees(
    web_probe: dict[str, Any],
    rune_probe: dict[str, Any],
    *,
    component: str,
    demo: str,
    scenario: str,
    step: str,
    expect_focus_ring: bool = False,
) -> dict[str, Any]:
    """Compares normalized web and Rune probes and emits categorized `Finding` objects."""
    web_els = _meaningful_elements(web_probe)
    rune_els = _meaningful_elements(rune_probe)
    pairs, missing_w, extra_r = _pair_elements(web_els, rune_els)
    findings: list[Finding] = []
    worst: dict[str, float] = {"max_color_de": 0.0, "max_size_diff": 0.0, "max_pos_diff": 0.0}

    for we, re_el in pairs:
        el_label = f"{we['role']}:{we['_norm_text'] or we['id']}"
        wr, rr = we["rect"], re_el["rect"]

        # 1. Size & relative position
        dw = abs(float(rr[2]) - float(wr[2]))
        dh = abs(float(rr[3]) - float(wr[3]))
        dx = abs(float(rr[0]) - float(wr[0]))
        dy = abs(float(rr[1]) - float(wr[1]))
        worst["max_size_diff"] = max(worst["max_size_diff"], dw, dh)
        worst["max_pos_diff"] = max(worst["max_pos_diff"], dx, dy)
        if max(dw, dh) > THRESHOLDS.size_px:
            cat = "layout-major" if max(dw, dh) >= 4.0 else "layout-minor"
            sev = 3 if cat == "layout-major" else 6
            findings.append(
                Finding(
                    component, demo, scenario, step, cat, sev, el_label,
                    f"Element size differs by dw={dw:.1f}px dh={dh:.1f}px (limit ±{THRESHOLDS.size_px}px)",
                    expected=[wr[2], wr[3]], actual=[rr[2], rr[3]],
                )
            )
        if max(dx, dy) > THRESHOLDS.pos_px:
            cat = "layout-major" if max(dx, dy) >= 4.0 else "layout-minor"
            sev = 3 if cat == "layout-major" else 6
            findings.append(
                Finding(
                    component, demo, scenario, step, cat, sev, el_label,
                    f"Relative position differs by dx={dx:.1f}px dy={dy:.1f}px (limit ±{THRESHOLDS.pos_px}px)",
                    expected=[wr[0], wr[1]], actual=[rr[0], rr[1]],
                )
            )

        # 2. Fill, border & text colors (skip background color if gradient image used on web)
        has_gradient = "gradient" in (we.get("backgroundImage") or "").lower()
        wf, rf = we.get("fill", "#00000000"), re_el.get("fill", "#00000000")
        if not has_gradient and (not _is_transparent(wf) or not _is_transparent(rf)):
            de = color_delta_e(wf, rf)
            worst["max_color_de"] = max(worst["max_color_de"], de)
            if de > THRESHOLDS.color_delta_e:
                findings.append(
                    Finding(
                        component, demo, scenario, step, "color", 4, el_label,
                        f"Fill color ΔE={de:.2f} exceeds {THRESHOLDS.color_delta_e}",
                        expected=wf, actual=rf,
                    )
                )

        wb_on = any(float(x) > 0 for x in (we.get("borderWidths") or [])) and not _is_transparent(we.get("borderColor", "#00000000"))
        rb_on = any(float(x) > 0 for x in (re_el.get("borderWidths") or [])) and not _is_transparent(re_el.get("borderColor", "#00000000"))
        if wb_on or rb_on:
            de_b = color_delta_e(we.get("borderColor", "#00000000"), re_el.get("borderColor", "#00000000"))
            worst["max_color_de"] = max(worst["max_color_de"], de_b)
            if de_b > THRESHOLDS.color_delta_e:
                findings.append(
                    Finding(
                        component, demo, scenario, step, "color", 4, el_label,
                        f"Border color ΔE={de_b:.2f} exceeds {THRESHOLDS.color_delta_e}",
                        expected=we.get("borderColor"), actual=re_el.get("borderColor"),
                    )
                )

        if we["_norm_text"] and re_el["_norm_text"] and we["role"] == "text" and re_el["role"] == "text":
            de_t = color_delta_e(we.get("color", "#000000ff"), re_el.get("color", "#000000ff"))
            worst["max_color_de"] = max(worst["max_color_de"], de_t)
            if de_t > THRESHOLDS.color_delta_e:
                findings.append(
                    Finding(
                        component, demo, scenario, step, "color", 4, el_label,
                        f"Text color ΔE={de_t:.2f} exceeds {THRESHOLDS.color_delta_e}",
                        expected=we.get("color"), actual=re_el.get("color"),
                    )
                )

        # 3. Radius
        if abs(_effective_radius(we) - _effective_radius(re_el)) > THRESHOLDS.radius_px:
            findings.append(
                Finding(
                    component, demo, scenario, step, "layout-minor", 6, el_label,
                    f"Border radius differs: web={_effective_radius(we):.1f} vs rune={_effective_radius(re_el):.1f}",
                    expected=_effective_radius(we), actual=_effective_radius(re_el),
                )
            )

        # 4. Typography on leaf text
        if we["role"] == "text" and re_el["role"] == "text" and we["_norm_text"]:
            wfs, rfs = float(we.get("fontSize", 14)), float(re_el.get("fontSize", 14))
            wfw, rfw = float(we.get("fontWeight", 400)), float(re_el.get("fontWeight", 400))
            wlh, rlh = float(we.get("lineHeight", 22)), float(re_el.get("lineHeight", 22))
            if abs(wfs - rfs) > 0.25 or abs(wfw - rfw) > 50 or abs(wlh - rlh) > THRESHOLDS.line_height_px:
                findings.append(
                    Finding(
                        component, demo, scenario, step, "typography", 4, el_label,
                        f"Typography mismatch: web({wfs}px/{wfw}/lh={wlh}) vs rune({rfs}px/{rfw}/lh={rlh})",
                        expected={"size": wfs, "weight": wfw, "lh": wlh},
                        actual={"size": rfs, "weight": rfw, "lh": rlh},
                    )
                )

        # 5. Shadows
        w_sh = [s for s in (we.get("shadows") or []) if not _is_transparent(s.get("color", "#00000000"))]
        r_sh = [s for s in (re_el.get("shadows") or []) if not _is_transparent(s.get("color", "#00000000"))]
        if len(w_sh) != len(r_sh):
            findings.append(
                Finding(
                    component, demo, scenario, step, "color", 4, el_label,
                    f"Box shadow layer count mismatch: web={len(w_sh)} vs rune={len(r_sh)}",
                    expected=len(w_sh), actual=len(r_sh),
                )
            )
        else:
            for ws, rs in zip(w_sh, r_sh):
                if (
                    abs(float(ws["x"]) - float(rs["x"])) > THRESHOLDS.shadow_px
                    or abs(float(ws["y"]) - float(rs["y"])) > THRESHOLDS.shadow_px
                    or abs(float(ws["blur"]) - float(rs["blur"])) > THRESHOLDS.shadow_px
                    or color_delta_e(ws["color"], rs["color"]) > THRESHOLDS.shadow_color_delta_e
                ):
                    findings.append(
                        Finding(
                            component, demo, scenario, step, "color", 4, el_label,
                            f"Shadow mismatch: web={ws} vs rune={rs}",
                            expected=ws, actual=rs,
                        )
                    )
                    break

        # 6. Focus-visible parity (sticky mouse focus vs missing Tab focus)
        wfv = bool(we.get("focusVisible"))
        rfv = bool(re_el.get("focusVisible"))
        if rfv and not wfv and not expect_focus_ring:
            findings.append(
                Finding(
                    component, demo, scenario, step, "extra-element", 2, el_label,
                    "Sticky focus ring (`focusVisible=true`) left after pointer click while web has none",
                    expected=False, actual=True,
                )
            )
        elif wfv and not rfv and expect_focus_ring:
            findings.append(
                Finding(
                    component, demo, scenario, step, "missing-element", 2, el_label,
                    "Keyboard navigation expected focus ring (`focusVisible=true`) on focused control",
                    expected=True, actual=False,
                )
            )

    # Presence findings on unpaired important controls/indicators/popups
    for we in missing_w:
        if we["role"] in IMPORTANT_ROLES or (we["role"] == "text" and we["_norm_text"]):
            el_label = f"{we['role']}:{we['_norm_text'] or we['id']}"
            findings.append(
                Finding(
                    component, demo, scenario, step, "missing-element", 2, el_label,
                    f"Official element `{el_label}` is missing or unmapped in antd-rune",
                    expected=we["rect"], actual=None,
                )
            )

    for re_el in extra_r:
        if re_el.get("focusVisible") and not expect_focus_ring:
            el_label = f"{re_el['role']}:{re_el['_norm_text'] or re_el['id']}"
            findings.append(
                Finding(
                    component, demo, scenario, step, "extra-element", 2, el_label,
                    "Sticky focus ring (`focusVisible=true`) detected in antd-rune",
                    expected=None, actual=re_el["rect"],
                )
            )
        elif re_el["role"] in IMPORTANT_ROLES or (re_el["role"] == "text" and re_el["_norm_text"]):
            el_label = f"{re_el['role']}:{re_el['_norm_text'] or re_el['id']}"
            findings.append(
                Finding(
                    component, demo, scenario, step, "extra-element", 2, el_label,
                    f"Extra element `{el_label}` in antd-rune not present on official web side",
                    expected=None, actual=re_el["rect"],
                )
            )

    return {
        "matched_count": len(pairs),
        "missing_count": len(missing_w),
        "extra_count": len(extra_r),
        "worst": {k: round(v, 3) for k, v in worst.items()},
        "findings": findings,
    }
