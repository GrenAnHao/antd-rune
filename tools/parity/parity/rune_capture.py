"""Headless Rune capture (`--scene isolate`, `--script`, `--snap`, `--tree`, `--tree-at`, `--out`)."""

from __future__ import annotations

import json
import re
import subprocess
from pathlib import Path
from typing import Any

from .config import DEFAULT_SCALE, DEFAULT_VIEWPORT, find_gallery_exe
from .scenarios import normalize_role


def _hex8(val: str | None) -> str:
    if not val:
        return "#00000000"
    s = str(val).strip().lower()
    if s.startswith("#") and len(s) == 9:
        return s
    if s.startswith("#") and len(s) == 7:
        return s + "ff"
    return s


def _flatten_a11y(node: dict[str, Any], out: list[dict[str, Any]]) -> None:
    if not isinstance(node, dict):
        return
    out.append(node)
    for ch in node.get("children") or []:
        _flatten_a11y(ch, out)


def normalize_rune_tree(raw: dict[str, Any]) -> dict[str, Any]:
    """Converts Rune `--tree` JSON into the canonical `ProbePayload` schema."""
    elements_raw = raw.get("elements") or []
    a11y_nodes: list[dict[str, Any]] = []
    _flatten_a11y(raw.get("accessibility") or {}, a11y_nodes)

    a11y_by_key: dict[str, dict[str, Any]] = {}
    for nd in a11y_nodes:
        k = nd.get("key")
        if k:
            a11y_by_key[k] = nd

    root_el = next((e for e in elements_raw if e.get("key") == "parity-root"), None)
    if root_el is None and elements_raw:
        root_el = elements_raw[0]
    root_rect = [float(v) for v in (root_el.get("rect") if root_el else [0.0, 0.0, 720.0, 560.0])]
    rx, ry = root_rect[0], root_rect[1]

    # Collect text descendants per keyed path prefix so buttons/links carry combined accessible text.
    descendant_texts: dict[str, list[str]] = {}
    for el in elements_raw:
        txt = (el.get("text") or "").strip()
        if not txt:
            continue
        p = str(el.get("path") or "")
        parts = p.split("/")
        for i in range(1, len(parts)):
            prefix = "/".join(parts[:i])
            descendant_texts.setdefault(prefix, []).append(txt)

    norm_els: list[dict[str, Any]] = []
    for idx, el in enumerate(elements_raw):
        rect = [float(v) for v in (el.get("rect") or [0.0, 0.0, 0.0, 0.0])]
        if rect[2] <= 0.1 or rect[3] <= 0.1:
            continue
        path = str(el.get("path") or "")
        key = el.get("key") or f"el-{idx}"
        if key == "antd-app-root":
            continue

        a11y = a11y_by_key.get(key, {})
        raw_role = str(el.get("role") or a11y.get("role") or "group")
        if str(key).endswith("/ink") or "/ink/" in str(key):
            role = "indicator"
        elif "wave" in str(key).lower():
            role = "wave"
        else:
            role = normalize_role(raw_role)

        direct_text = (el.get("text") or "").strip()
        joined_text = direct_text or " ".join(descendant_texts.get(path, []))
        label = (el.get("label") or a11y.get("name") or joined_text).strip()
        border_color = _hex8(el.get("borderColor"))
        has_border = border_color != "#00000000" and not border_color.endswith("00")
        b_widths = [1.0, 1.0, 1.0, 1.0] if has_border else [0.0, 0.0, 0.0, 0.0]

        ts = el.get("textStyle") or {}
        shadows = [
            {
                "x": float(sh.get("x", 0.0)),
                "y": float(sh.get("y", 0.0)),
                "blur": float(sh.get("blur", 0.0)),
                "spread": float(sh.get("spread", 0.0)),
                "color": _hex8(sh.get("color")),
                "inset": bool(sh.get("inset", False)),
            }
            for sh in (el.get("shadows") or [])
        ]

        is_portal = "parity-root" not in path
        norm_els.append(
            {
                "id": str(key),
                "tag": raw_role,
                "role": role,
                "name": label,
                "text": joined_text,
                "rect": [
                    round(rect[0] - rx, 2),
                    round(rect[1] - ry, 2),
                    round(rect[2], 2),
                    round(rect[3], 2),
                ],
                "absRect": [round(v, 2) for v in rect],
                "fill": _hex8(el.get("fill")),
                "backgroundImage": "",
                "borderColor": border_color,
                "borderWidths": b_widths,
                "radius": float(el.get("radius", 0.0)),
                "shadows": shadows,
                "color": _hex8(el.get("color")),
                "fontFamily": str(ts.get("family", "")),
                "fontSize": float(ts.get("size", 14.0)),
                "fontWeight": float(ts.get("weight", 400.0)),
                "lineHeight": float(ts.get("lineHeight", 22.0)),
                "opacity": float(el.get("opacity", 1.0)) * float(el.get("layerOpacity", 1.0)),
                "cursor": "pointer" if role in {"button", "link", "tab", "checkbox", "radio", "switch", "menuitem"} else "auto",
                "focusVisible": bool(el.get("focusVisible", False)),
                "focused": bool(el.get("focused", False)),
                "outline": "",
                "isPortal": is_portal,
                "disabled": bool(el.get("disabled", False) or a11y.get("disabled", False)),
                "a11yActions": a11y.get("actions") or [],
            }
        )

    return {
        "rootRect": [round(v, 2) for v in root_rect],
        "t": float(raw.get("t", 0.0)),
        "elements": norm_els,
    }


def resolve_rune_locator(
    raw_tree: dict[str, Any],
    norm_probe: dict[str, Any],
    spec: dict[str, Any] | str,
) -> tuple[str | None, tuple[float, float] | None]:
    """Resolves a scenario locator against Rune `--tree`, returning `(key, center_xy)`."""
    if spec == "scroller" or (isinstance(spec, dict) and spec.get("target") == "scroller"):
        a11y_nodes: list[dict[str, Any]] = []
        _flatten_a11y(raw_tree.get("accessibility") or {}, a11y_nodes)
        for nd in a11y_nodes:
            actions = nd.get("actions") or []
            k = nd.get("key")
            if "set-scroll-offset" in actions and k and k != "antd-app-root":
                b = nd.get("bounds") or [0, 0, 100, 100]
                return (str(k), (float(b[0]) + float(b[2]) * 0.5, float(b[1]) + float(b[3]) * 0.5))
        return ("parity-root", (200.0, 200.0))
    if isinstance(spec, str):
        spec = {"text": spec}

    idx = int(spec.get("index", 0))
    if spec.get("rune_key"):
        rk = str(spec["rune_key"])
        for el in norm_probe["elements"]:
            if el["id"] == rk:
                r = el["absRect"]
                return (rk, (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5))
        return (rk, None)

    want_role = normalize_role(spec.get("role")) if spec.get("role") else None
    want_text = str(spec.get("text", "")).strip()
    matches: list[dict[str, Any]] = []
    for el in norm_probe["elements"]:
        role_ok = True if not want_role else (el["role"] == want_role or (want_role == "button" and el["role"] == "interactive"))
        if not role_ok:
            continue
        el_name = (el.get("name") or "").strip()
        el_text = (el.get("text") or "").strip()
        if want_text:
            if el_name == want_text or el_text == want_text or want_text in el_name or want_text in el_text:
                matches.append(el)
        elif el["id"] and not el["id"].startswith("el-"):
            matches.append(el)

    # Prefer keyed interactive controls over child text labels when both match.
    keyed = [m for m in matches if not m["id"].startswith("el-")]
    pool = keyed if keyed else matches
    if len(pool) > idx:
        chosen = pool[idx]
        r = chosen["absRect"]
        key = chosen["id"] if not chosen["id"].startswith("el-") else None
        return (key, (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5))
    return (None, None)


def _pos_fields(key: str | None, xy: tuple[float, float] | None) -> dict[str, Any]:
    if key:
        return {"key": key}
    if xy:
        return {"x": round(xy[0], 1), "y": round(xy[1], 1)}
    return {}


def _compile_script(
    steps: list[dict[str, Any]],
    raw_tree: dict[str, Any],
    norm_probe: dict[str, Any],
) -> tuple[list[dict[str, Any]], list[tuple[str, bool, float, list[int] | None]]]:
    """Compiles scenario DSL steps into Rune `--script` events and capture plan."""
    events: list[dict[str, Any]] = []
    captures: list[tuple[str, bool, float, float, list[int] | None]] = []
    cur_t = 0.04
    pre_action_t = 0.02

    for step in steps:
        if "capture" in step:
            cap = step["capture"]
            if isinstance(cap, str):
                cap_t = cur_t if not events else cur_t + 0.12
                captures.append((cap, False, cap_t, pre_action_t, None))
                cur_t = max(cur_t, cap_t + 0.04)
            else:
                name = str(cap["name"])
                at_ms = sorted({int(x) for x in cap.get("at_ms", [0])})
                captures.append((name, True, cur_t, pre_action_t, at_ms))
                if at_ms:
                    cur_t += max(at_ms) / 1000.0 + 0.04
            continue

        pre_action_t = max(0.0, cur_t - 0.005)
        if "hover" in step:
            key, xy = resolve_rune_locator(raw_tree, norm_probe, step["hover"])
            if not key and not xy:
                raise LookupError(f"Rune locator not found for hover: {step['hover']}")
            ev = {"t": round(cur_t, 4), "type": "move", **_pos_fields(key, xy)}
            events.append(ev)
            cur_t += 0.08
        elif "click" in step or "press" in step:
            loc = step.get("click") or step.get("press")
            key, xy = resolve_rune_locator(raw_tree, norm_probe, loc)
            if not key and not xy:
                raise LookupError(f"Rune locator not found for click: {loc}")
            hold = 0.02
            ev = {"t": round(cur_t, 4), "type": "click", "hold": hold, **_pos_fields(key, xy)}
            events.append(ev)
            cur_t += hold + 0.002
        elif "drag" in step:
            d = step["drag"]
            key, xy = resolve_rune_locator(raw_tree, norm_probe, d["target"])
            if not key and not xy:
                raise LookupError(f"Rune locator not found for drag: {d['target']}")
            dur = float(d.get("dur_ms", 240)) / 1000.0
            ev = {
                "t": round(cur_t, 4),
                "type": "drag",
                "dx": float(d.get("dx", 0.0)),
                "dy": float(d.get("dy", 0.0)),
                "dur": dur,
                **_pos_fields(key, xy),
            }
            if d.get("cancel_escape"):
                # Send Escape right before drag finishes (`t + dur`) to cancel drag!
                events.append(ev)
                events.append({"t": round(cur_t + dur * 0.85, 4), "type": "key", "name": "Escape"})
                cur_t += dur + 0.08
            else:
                events.append(ev)
                cur_t += dur + 0.08
        elif "wheel" in step:
            w = step["wheel"]
            key, xy = resolve_rune_locator(raw_tree, norm_probe, w["target"])
            if not key and not xy:
                raise LookupError(f"Rune locator not found for wheel: {w['target']}")
            ev = {
                "t": round(cur_t, 4),
                "type": "wheel",
                "dx": float(w.get("dx", 0.0)),
                "dy": float(w.get("dy", 0.0)),
                **_pos_fields(key, xy),
            }
            events.append(ev)
            cur_t += 0.25
        elif "type" in step:
            t = step["type"]
            key, xy = resolve_rune_locator(raw_tree, norm_probe, t["target"])
            if not key and not xy:
                raise LookupError(f"Rune locator not found for type: {t['target']}")
            events.append({"t": round(cur_t, 4), "type": "click", "hold": 0.02, **_pos_fields(key, xy)})
            cur_t += 0.05
            events.append({"t": round(cur_t, 4), "type": "type", "text": str(t["text"]), "every": 0.02})
            cur_t += 0.02 * max(1, len(str(t["text"]))) + 0.06
        elif "key" in step:
            events.append({"t": round(cur_t, 4), "type": "key", "name": str(step["key"])})
            cur_t += 0.08

    return events, captures


def run_rune_scenario(
    slug: str,
    demo_id: str,
    steps: list[dict[str, Any]],
    out_dir: Path,
    *,
    viewport: tuple[int, int] = DEFAULT_VIEWPORT,
    scale: int = DEFAULT_SCALE,
    dark: bool = False,
    compact: bool = False,
    exe: Path | None = None,
) -> dict[str, Any]:
    """Runs Pass 1 (`--tree`) and Pass 2 (`--script` + `--tree` / `--snap` / `--out`) on Rune."""
    exe = exe or find_gallery_exe()
    if not exe.exists():
        raise FileNotFoundError(f"Missing Rune gallery executable: {exe}")

    out_dir.mkdir(parents=True, exist_ok=True)
    extra: list[str] = ["--demo", f"{slug}/{demo_id}"]
    if dark:
        extra.append("--dark")
    if compact:
        extra.append("--compact")

    size_arg = f"{viewport[0]}x{viewport[1]}"
    t0_raw_path = out_dir / "_t0.raw.json"
    static_png = out_dir / "static.png"
    static_probe_path = out_dir / "static.probe.json"

    # Static-only fast path: single process renders settled snap + tree.
    is_static_only = steps == [{"capture": "static"}]
    cmd0 = [
        str(exe),
        "--scene",
        "isolate",
        "--size",
        size_arg,
        "--scale",
        str(scale),
        "--settle",
        "--snap",
        str(static_png),
        "--tree",
        str(t0_raw_path),
        "--",
        *extra,
    ]
    subprocess.run(cmd0, capture_output=True, check=True)
    raw0 = json.loads(t0_raw_path.read_text(encoding="utf-8"))
    norm0 = normalize_rune_tree(raw0)
    static_probe_path.write_text(json.dumps(norm0, indent=2, ensure_ascii=False), encoding="utf-8")

    if is_static_only:
        return {
            "demo": f"{slug}/{demo_id}",
            "errors": list(raw0.get("warnings") or []),
            "captures": {"static": {"shot": str(static_png), "probe": str(static_probe_path)}},
        }

    events, cap_specs = _compile_script(steps, raw0, norm0)
    script_path = out_dir / "_script.json"
    script_path.write_text(json.dumps(events, indent=2, ensure_ascii=False), encoding="utf-8")

    # Collect all `--tree-at` timestamps across captures.
    tree_times: list[float] = []
    time_map: list[tuple[str, int | None, int]] = []
    max_t = 0.2
    for cap_name, is_timed, base_t, pre_t, at_ms_list in cap_specs:
        if not is_timed:
            idx = len(tree_times)
            tree_times.append(round(base_t, 4))
            time_map.append((cap_name, None, idx))
            max_t = max(max_t, base_t + 0.05)
        else:
            for t_ms in at_ms_list or [0]:
                # Sample `t_ms == 0` just before trigger release so instant-cut vs smooth glide compares `0 -> span`.
                t_sec = round(pre_t if t_ms == 0 else (base_t + t_ms / 1000.0), 4)
                idx = len(tree_times)
                tree_times.append(t_sec)
                time_map.append((cap_name, t_ms, idx))
                max_t = max(max_t, t_sec + 0.05)

    # Run ONE Pass-2 process dumping 60fps PNGs + exact `--tree-at` snapshots!
    frames_dir = out_dir / "_frames"
    frames_dir.mkdir(parents=True, exist_ok=True)
    tree_base = out_dir / "_tree_at.json"
    n_frames = max(2, int(round(max_t * 60.0)) + 2)
    cmd2 = [
        str(exe),
        "--scene",
        "isolate",
        "--size",
        size_arg,
        "--scale",
        str(scale),
        "--script",
        str(script_path),
        "--fps",
        "60",
        "--frames",
        str(n_frames),
        "--out",
        str(frames_dir),
        "--tree",
        str(tree_base),
        "--tree-at",
        ",".join(f"{t:.4f}" for t in tree_times),
        "--",
        *extra,
    ]
    subprocess.run(cmd2, capture_output=True, check=True)

    dumped_pngs = sorted(frames_dir.glob("*.png"))
    captures: dict[str, Any] = {}
    warnings: list[str] = list(raw0.get("warnings") or [])

    def _pick_frame_png(target_t: float) -> Path | None:
        if not dumped_pngs:
            return None
        # Rune --out writes zero-based or one-based frame_NNNN.png at `idx / 60.0`.
        frame_idx = min(len(dumped_pngs) - 1, max(0, int(round(target_t * 60.0))))
        return dumped_pngs[frame_idx]

    for cap_name, t_ms, idx in time_map:
        src_tree = out_dir / f"_tree_at.{idx}.json"
        if not src_tree.exists():
            src_tree = tree_base
        raw_t = json.loads(src_tree.read_text(encoding="utf-8"))
        norm_t = normalize_rune_tree(raw_t)
        warnings.extend(raw_t.get("warnings") or [])

        t_sec = tree_times[idx]
        src_png = _pick_frame_png(t_sec)
        if t_ms is None:
            dst_probe = out_dir / f"{cap_name}.probe.json"
            dst_png = out_dir / f"{cap_name}.png"
            dst_probe.write_text(json.dumps(norm_t, indent=2, ensure_ascii=False), encoding="utf-8")
            if src_png and src_png.exists():
                dst_png.write_bytes(src_png.read_bytes())
            elif cap_name == "static" and static_png.exists():
                dst_png.write_bytes(static_png.read_bytes())
            captures[cap_name] = {"shot": str(dst_png), "probe": str(dst_probe)}
        else:
            dst_probe = out_dir / f"{cap_name}@{t_ms}ms.probe.json"
            dst_png = out_dir / f"{cap_name}@{t_ms}ms.png"
            dst_probe.write_text(json.dumps(norm_t, indent=2, ensure_ascii=False), encoding="utf-8")
            if src_png and src_png.exists():
                dst_png.write_bytes(src_png.read_bytes())
            captures.setdefault(cap_name, {"frames": []})["frames"].append(
                {"t_ms": t_ms, "shot": str(dst_png), "probe": str(dst_probe)}
            )

    return {"demo": f"{slug}/{demo_id}", "errors": sorted(set(warnings)), "captures": captures}
