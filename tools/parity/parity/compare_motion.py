"""Temporal motion, easing-curve, rotation-speed, and Wave/Spin liveness comparator."""

from __future__ import annotations

from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw

from .compare_pixels import pixel_diff_energy
from .compare_tree import Finding
from .config import DEFAULT_SCALE, THRESHOLDS


def _time_to_95_pct(ts: list[float], vals: list[float]) -> float | None:
    if len(ts) < 2:
        return None
    v0, vend = vals[0], vals[-1]
    span = vend - v0
    if abs(span) < 1e-3:
        return None
    target = v0 + 0.95 * span
    for i in range(1, len(ts)):
        prev_v, cur_v = vals[i - 1], vals[i]
        crossed = (span > 0 and cur_v >= target) or (span < 0 and cur_v <= target)
        if crossed:
            dv = cur_v - prev_v
            frac = 1.0 if abs(dv) < 1e-6 else max(0.0, min(1.0, (target - prev_v) / dv))
            return ts[i - 1] + frac * (ts[i] - ts[i - 1])
    return ts[-1]


def _normalized_curve(ts: list[float], vals: list[float]) -> tuple[list[float], list[float]] | None:
    span = vals[-1] - vals[0]
    if abs(span) < 1e-3 or ts[-1] <= ts[0]:
        return None
    t_norm = [(t - ts[0]) / (ts[-1] - ts[0]) for t in ts]
    v_norm = [(v - vals[0]) / span for v in vals]
    return t_norm, v_norm


def _curve_rmse(c1: tuple[list[float], list[float]], c2: tuple[list[float], list[float]]) -> float:
    grid = np.linspace(0.0, 1.0, 25)
    y1 = np.interp(grid, c1[0], c1[1])
    y2 = np.interp(grid, c2[0], c2[1])
    return float(np.sqrt(np.mean(np.square(y1 - y2))))


def _extract_indicator_series(frames: list[dict[str, Any]], probes: list[dict[str, Any]]) -> tuple[list[float], list[float]] | None:
    ts: list[float] = []
    pos_vals: list[float] = []
    for f, p in zip(frames, probes):
        inds = [e for e in p.get("elements", []) if e.get("role") == "indicator"]
        if not inds:
            return None
        r = inds[0]["rect"]
        ts.append(float(f["t_ms"]))
        pos_vals.append(float(r[0]) + float(r[1]))
    return (ts, pos_vals) if abs(pos_vals[-1] - pos_vals[0]) >= 3.0 else None


def _extract_scroll_series(frames: list[dict[str, Any]], probes: list[dict[str, Any]], is_web: bool) -> tuple[list[float], list[float]] | None:
    ts: list[float] = [float(f["t_ms"]) for f in frames]
    if is_web:
        vals = [float(p.get("scrollTop", 0.0)) for p in probes]
        return (ts, vals) if abs(vals[-1] - vals[0]) >= 10.0 else None
    first_rects = {e["id"]: float(e["rect"][1]) for e in probes[0].get("elements", []) if e.get("role") != "indicator"}
    best_id: str | None = None
    best_span = 0.0
    for e in probes[-1].get("elements", []):
        eid = e["id"]
        if eid in first_rects and eid != "parity-root":
            span = abs(float(e["rect"][1]) - first_rects[eid])
            if span > best_span:
                best_span = span
                best_id = eid
    if not best_id or best_span < 10.0:
        return None
    vals = []
    for p in probes:
        match = next((float(e["rect"][1]) for e in p.get("elements", []) if e["id"] == best_id), None)
        vals.append(match if match is not None else (vals[-1] if vals else 0.0))
    return ts, vals


def _halo_ring_softness(shot_before: Path, shot_wave: Path, btn_rect: list[float], scale: int = DEFAULT_SCALE) -> float | None:
    """Measures whether a button's active wave halo in the `[3..8]px` outer band is diffused (`blur > 0`) vs hard-edged."""
    if not shot_before.exists() or not shot_wave.exists():
        return None
    ia = np.asarray(Image.open(shot_before).convert("RGB"), dtype=np.float32)
    ib = np.asarray(Image.open(shot_wave).convert("RGB"), dtype=np.float32)
    h = min(ia.shape[0], ib.shape[0])
    w = min(ia.shape[1], ib.shape[1])
    diff = np.mean(np.abs(ib[:h, :w] - ia[:h, :w]), axis=-1)

    bx0 = int(round(btn_rect[0] * scale))
    by0 = int(round(btn_rect[1] * scale))
    bx1 = int(round((btn_rect[0] + btn_rect[2]) * scale))

    outer = diff[max(0, by0 - 8 * scale):max(0, by0), max(0, bx0):min(w, bx1)]
    if outer.size == 0 or float(np.max(outer)) < 2.0:
        return None
    row_means = np.mean(outer, axis=1)
    diffs = np.abs(np.diff(row_means))
    return float(np.max(diffs)) / max(1e-3, float(np.max(row_means)))


def _find_spinner_roi(probe: dict[str, Any]) -> list[float]:
    els = probe.get("elements", [])
    root_w = float((probe.get("rootRect") or [0, 0, 720, 560])[2])
    cands = [
        e["absRect"]
        for e in els
        if e.get("id") != "parity-root"
        and 8.0 <= float(e["absRect"][2]) <= 64.0
        and 8.0 <= float(e["absRect"][3]) <= 64.0
        and float(e["absRect"][2]) < root_w * 0.5
        and e.get("role") in {"spin", "indicator", "icon", "group", "img"}
    ]
    if cands:
        # Prefer square or compact spinner box closest to 16-48px.
        return min(cands, key=lambda r: (abs(r[2] - r[3]), abs(r[2] - 24.0)))
    return [24.0, 24.0, 20.0, 20.0]


def _measure_rotation_speed_deg_s(
    frames: list[dict[str, Any]],
    roi: list[float],
    scale: int = DEFAULT_SCALE,
) -> tuple[float | None, list[float]]:
    """Measures clockwise angular velocity (deg/s) inside `roi` using normalized ink cross-correlation."""
    speeds: list[float] = []
    cx = (roi[0] + roi[2] * 0.5) * scale
    cy = (roi[1] + roi[3] * 0.5) * scale
    half = max(12, int(round((max(roi[2], roi[3]) * 0.5 + 10.0) * scale)))

    def _crop_ink(shot: Path) -> Image.Image | None:
        if not shot.exists():
            return None
        im = Image.open(shot).convert("RGB")
        x0 = max(0, int(round(cx)) - half)
        y0 = max(0, int(round(cy)) - half)
        x1 = min(im.width, int(round(cx)) + half)
        y1 = min(im.height, int(round(cy)) + half)
        if x1 - x0 < 8 or y1 - y0 < 8:
            return None
        arr = np.asarray(im.crop((x0, y0, x1, y1)), dtype=np.float32)
        ink = np.clip(255.0 - np.min(arr, axis=-1), 0.0, 255.0)
        if float(np.max(ink)) < 10.0:
            return None
        return Image.fromarray(ink.astype(np.uint8), mode="L")

    # Mask corners outside inscribed circle so rectangular crop corners don't bias rotation peak.
    for fa, fb in zip(frames, frames[1:]):
        dt_ms = float(fb["t_ms"]) - float(fa["t_ms"])
        if dt_ms <= 0.0 or dt_ms > 150.0:
            continue
        ia = _crop_ink(Path(fa["shot"]))
        ib = _crop_ink(Path(fb["shot"]))
        if ia is None or ib is None or ia.size != ib.size:
            continue
        w, h = ia.size
        yy, xx = np.ogrid[:h, :w]
        disk = ((xx - w * 0.5) ** 2 + (yy - h * 0.5) ** 2) <= (min(w, h) * 0.48) ** 2
        b_arr = np.asarray(ib, dtype=np.float32)[disk]
        b0 = b_arr - float(np.mean(b_arr))
        b_norm = float(np.sqrt(np.sum(b0 * b0)))
        if b_norm < 1e-3:
            continue

        best_deg = 0.0
        best_corr = -1e9
        for deg in range(-45, 76):
            rot = ia.rotate(-deg, resample=Image.Resampling.BILINEAR)
            a_arr = np.asarray(rot, dtype=np.float32)[disk]
            a0 = a_arr - float(np.mean(a_arr))
            denom = float(np.sqrt(np.sum(a0 * a0))) * b_norm
            if denom < 1e-3:
                continue
            corr = float(np.sum(a0 * b0)) / denom
            if corr > best_corr:
                best_corr = corr
                best_deg = float(deg)
        speeds.append(best_deg / (dt_ms / 1000.0))

    if not speeds:
        return None, []
    return round(float(np.median(speeds)), 1), [round(s, 1) for s in speeds]


def _find_alert_roi(probe: dict[str, Any]) -> list[float]:
    for e in probe.get("elements", []):
        if e.get("role") == "alert" or "Alert message title" in (e.get("text") or ""):
            r = e["absRect"]
            if float(r[2]) >= 120.0 and float(r[3]) >= 40.0:
                return r
    return [16.0, 16.0, 680.0, 110.0]


def _measure_fade_series(frames: list[dict[str, Any]], roi: list[float], scale: int = DEFAULT_SCALE) -> list[float]:
    vals: list[float] = []
    for f in frames:
        p = Path(f["shot"])
        if not p.exists():
            continue
        im = Image.open(p).convert("RGB")
        x0 = max(0, int(round(roi[0] * scale)))
        y0 = max(0, int(round(roi[1] * scale)))
        x1 = min(im.width, int(round((roi[0] + roi[2]) * scale)))
        y1 = min(im.height, int(round((roi[1] + roi[3]) * scale)))
        arr = np.asarray(im.crop((x0, y0, max(x0 + 4, x1), max(y0 + 4, y1))), dtype=np.float32)
        vals.append(float(np.mean(255.0 - arr)))
    return vals


def write_side_by_side_filmstrip(
    web_frames: list[dict[str, Any]],
    rune_frames: list[dict[str, Any]],
    out_png: Path,
    out_webp: Path,
    *,
    web_roi: list[float],
    rune_roi: list[float],
    scale: int = DEFAULT_SCALE,
) -> None:
    """Writes a 2-row comparison filmstrip PNG and an animated side-by-side `.webp` recording."""
    n = min(len(web_frames), len(rune_frames))
    if n == 0:
        return
    out_png.parent.mkdir(parents=True, exist_ok=True)
    small = web_roi[2] <= 80.0 and web_roi[3] <= 80.0
    pad = 16.0 if small else 12.0
    zoom = 2 if small else 1

    def _crop_box(im: Image.Image, roi: list[float]) -> tuple[int, int, int, int]:
        x0 = max(0, int(round((roi[0] - pad) * scale)))
        y0 = max(0, int(round((roi[1] - pad) * scale)))
        x1 = min(im.width, int(round((roi[0] + roi[2] + pad) * scale)))
        y1 = min(im.height, int(round((roi[1] + roi[3] + pad) * scale)))
        return (x0, y0, max(x0 + 16, x1), max(y0 + 16, y1))

    w0 = Image.open(web_frames[0]["shot"]).convert("RGB")
    r0 = Image.open(rune_frames[0]["shot"]).convert("RGB")
    wb = _crop_box(w0, web_roi)
    rb = _crop_box(r0, rune_roi)
    cw = max((wb[2] - wb[0]) * zoom, (rb[2] - rb[0]) * zoom)
    ch = max((wb[3] - wb[1]) * zoom, (rb[3] - rb[1]) * zoom)

    def _tile(shot: Path, box: tuple[int, int, int, int]) -> Image.Image:
        crop = Image.open(shot).convert("RGB").crop(box)
        if zoom > 1:
            crop = crop.resize((crop.width * zoom, crop.height * zoom), Image.Resampling.BICUBIC)
        canvas = Image.new("RGB", (cw, ch), (255, 255, 255))
        canvas.paste(crop, ((cw - crop.width) // 2, (ch - crop.height) // 2))
        return canvas

    hdr_h = 24
    lbl_w = 136
    gap = 4
    strip = Image.new("RGB", (lbl_w + n * (cw + gap), hdr_h + 2 * (ch + gap)), (245, 247, 250))
    draw = ImageDraw.Draw(strip)
    draw.text((8, hdr_h + ch // 2 - 6), "Official antd@6.7.3", fill=(31, 35, 41))
    draw.text((8, hdr_h + ch + gap + ch // 2 - 6), "antd-rune (DX12)", fill=(22, 119, 255))

    webp_frames: list[Image.Image] = []
    durations: list[int] = []
    for idx in range(n):
        wf = web_frames[idx]
        rf = rune_frames[idx]
        t_ms = int(round(float(wf["t_ms"])))
        wt = _tile(Path(wf["shot"]), wb)
        rt = _tile(Path(rf["shot"]), rb)
        x = lbl_w + idx * (cw + gap)
        draw.text((x + 4, 4), f"{t_ms}ms", fill=(31, 35, 41))
        strip.paste(wt, (x, hdr_h))
        strip.paste(rt, (x, hdr_h + ch + gap))

        # Side-by-side animated frame
        anim_w = max(240, 2 * cw + gap * 3)
        anim_h = ch + 28
        frame_im = Image.new("RGB", (anim_w, anim_h), (255, 255, 255))
        fd = ImageDraw.Draw(frame_im)
        fd.text((8, 4), f"Official ({t_ms}ms)", fill=(31, 35, 41))
        fd.text((cw + gap * 2 + 8, 4), f"antd-rune ({t_ms}ms)", fill=(22, 119, 255))
        frame_im.paste(wt, (gap, 22))
        frame_im.paste(rt, (cw + gap * 2, 22))
        webp_frames.append(frame_im)
        if idx + 1 < n:
            durations.append(max(80, int(round(float(web_frames[idx + 1]["t_ms"]) - t_ms))))
        else:
            durations.append(400)

    strip.save(out_png)
    if webp_frames:
        webp_frames[0].save(
            out_webp,
            format="WEBP",
            save_all=True,
            append_images=webp_frames[1:],
            duration=durations,
            loop=0,
        )


def compare_motion_step(
    web_frames: list[dict[str, Any]],
    rune_frames: list[dict[str, Any]],
    *,
    component: str,
    demo: str,
    scenario: str,
    step: str,
    web_probes: list[dict[str, Any]],
    rune_probes: list[dict[str, Any]],
    scale: int = DEFAULT_SCALE,
    filmstrip_dir: Path | None = None,
) -> dict[str, Any]:
    """Compares scroll, indicator-slide, rotation speed, fade curves, and Wave softness."""
    findings: list[Finding] = []
    metrics: dict[str, Any] = {}

    # 1. Scroll animation trajectory comparison (e.g. Anchor click -> smooth scroll)
    w_scroll = _extract_scroll_series(web_frames, web_probes, is_web=True)
    r_scroll = _extract_scroll_series(rune_frames, rune_probes, is_web=False)
    if w_scroll is not None:
        if r_scroll is None:
            findings.append(
                Finding(
                    component, demo, scenario, step, "motion", 5, "scroll_container",
                    "Official demo scrolled cleanly while antd-rune showed zero scroll movement",
                )
            )
        else:
            w_t95 = _time_to_95_pct(*w_scroll)
            r_t95 = _time_to_95_pct(*r_scroll)
            r_early = abs((r_scroll[1][1] - r_scroll[1][0]) / (r_scroll[1][-1] - r_scroll[1][0])) if len(r_scroll[1]) > 1 else 1.0
            w_early = abs((w_scroll[1][1] - w_scroll[1][0]) / (w_scroll[1][-1] - w_scroll[1][0])) if len(w_scroll[1]) > 1 else 1.0
            wc = _normalized_curve(*w_scroll)
            rc = _normalized_curve(*r_scroll)
            rmse = _curve_rmse(wc, rc) if (wc and rc) else 0.0
            metrics["scroll_t95_web_ms"] = round(w_t95 or 0.0, 1)
            metrics["scroll_t95_rune_ms"] = round(r_t95 or 0.0, 1)
            metrics["scroll_rmse"] = round(rmse, 4)

            if r_early >= 0.85 and w_early <= 0.40:
                findings.append(
                    Finding(
                        component, demo, scenario, step, "motion", 5, "scroll_glide",
                        f"Instant scroll cut detected (rune early={r_early:.0%} vs web early={w_early:.0%})",
                        expected=f"eased ~{w_t95:.0f}ms", actual=f"snap ~{r_t95:.0f}ms",
                    )
                )
            elif w_t95 and r_t95:
                rel = abs(r_t95 - w_t95) / max(1.0, w_t95)
                if rel > THRESHOLDS.motion_duration_pct or rmse > THRESHOLDS.motion_curve_rmse:
                    findings.append(
                        Finding(
                            component, demo, scenario, step, "motion", 5, "scroll_glide",
                            f"Scroll animation timing/curve mismatch: web t95={w_t95:.0f}ms vs rune t95={r_t95:.0f}ms, RMSE={rmse:.3f}",
                            expected=round(w_t95, 1), actual=round(r_t95, 1),
                        )
                    )

    # 2. Indicator slide comparison (Anchor ink / Tabs ink bar)
    w_ind = _extract_indicator_series(web_frames, web_probes)
    r_ind = _extract_indicator_series(rune_frames, rune_probes)
    if w_ind is not None and r_ind is not None:
        w_t95 = _time_to_95_pct(*w_ind)
        r_t95 = _time_to_95_pct(*r_ind)
        wc = _normalized_curve(*w_ind)
        rc = _normalized_curve(*r_ind)
        rmse = _curve_rmse(wc, rc) if (wc and rc) else 0.0
        r_early = abs((r_ind[1][1] - r_ind[1][0]) / (r_ind[1][-1] - r_ind[1][0])) if len(r_ind[1]) > 1 else 1.0
        w_early = abs((w_ind[1][1] - w_ind[1][0]) / (w_ind[1][-1] - w_ind[1][0])) if len(w_ind[1]) > 1 else 1.0
        metrics["ink_t95_web_ms"] = round(w_t95 or 0.0, 1)
        metrics["ink_t95_rune_ms"] = round(r_t95 or 0.0, 1)
        metrics["ink_rmse"] = round(rmse, 4)
        if r_early >= 0.85 and w_early <= 0.45:
            findings.append(
                Finding(
                    component, demo, scenario, step, "motion", 5, "indicator_slide",
                    f"Indicator ink snapped instead of sliding (rune early={r_early:.0%} vs web early={w_early:.0%})",
                    expected=f"slide ~{w_t95:.0f}ms", actual="instant cut",
                )
            )
        elif w_t95 and r_t95:
            rel = abs(r_t95 - w_t95) / max(1.0, w_t95)
            if rel > THRESHOLDS.motion_duration_pct or rmse > THRESHOLDS.motion_curve_rmse:
                findings.append(
                    Finding(
                        component, demo, scenario, step, "motion", 5, "indicator_slide",
                        f"Indicator slide curve differs: web t95={w_t95:.0f}ms vs rune t95={r_t95:.0f}ms, RMSE={rmse:.3f}",
                        expected=round(w_t95, 1), actual=round(r_t95, 1),
                    )
                )

    # 3. Spin angular velocity, nested fade trajectory, and multi-frame filmstrip recording
    if component == "spin" and len(web_frames) >= 2 and len(rune_frames) >= 2:
        w_roi = _find_alert_roi(web_probes[0]) if step in ("loading_on", "loading_off") else _find_spinner_roi(web_probes[0])
        r_roi = _find_alert_roi(rune_probes[0]) if step in ("loading_on", "loading_off") else _find_spinner_roi(rune_probes[0])
        if filmstrip_dir is not None:
            write_side_by_side_filmstrip(
                web_frames,
                rune_frames,
                filmstrip_dir / f"{step}_filmstrip.png",
                filmstrip_dir / f"{step}_side_by_side.webp",
                web_roi=w_roi,
                rune_roi=r_roi,
                scale=scale,
            )

        if "rotate" in step:
            w_deg_s, _ = _measure_rotation_speed_deg_s(web_frames, w_roi, scale=scale)
            r_deg_s, _ = _measure_rotation_speed_deg_s(rune_frames, r_roi, scale=scale)
            metrics["rotation_deg_s_web"] = w_deg_s
            metrics["rotation_deg_s_rune"] = r_deg_s
            if w_deg_s is not None and abs(w_deg_s) >= 60.0:
                mismatch = (
                    r_deg_s is None
                    or r_deg_s < 30.0
                    or abs(r_deg_s - w_deg_s) / max(1.0, abs(w_deg_s)) > 0.18
                )
                if mismatch:
                    findings.append(
                        Finding(
                            component, demo, scenario, step, "motion", 5, "spin_rotation_speed",
                            f"Spin rotation speed mismatch: web={w_deg_s} deg/s vs rune={r_deg_s} deg/s",
                            expected=w_deg_s, actual=r_deg_s,
                        )
                    )

        if step in ("loading_on", "loading_off"):
            w_fade = _measure_fade_series(web_frames, w_roi, scale=scale)
            r_fade = _measure_fade_series(rune_frames, r_roi, scale=scale)
            metrics["fade_curve_web"] = [round(v, 2) for v in w_fade]
            metrics["fade_curve_rune"] = [round(v, 2) for v in r_fade]
            if len(w_fade) >= 2 and len(r_fade) >= 2:
                w_ts = [float(f["t_ms"]) for f in web_frames[: len(w_fade)]]
                r_ts = [float(f["t_ms"]) for f in rune_frames[: len(r_fade)]]
                wc = _normalized_curve(w_ts, w_fade)
                rc = _normalized_curve(r_ts, r_fade)
                w_span = w_fade[-1] - w_fade[0]
                r_span = r_fade[-1] - r_fade[0]
                if wc and rc and abs(w_span) > 0.5:
                    rmse = _curve_rmse(wc, rc)
                    metrics["fade_rmse"] = round(rmse, 4)
                    if (w_span * r_span <= 0) or rmse > 0.25:
                        findings.append(
                            Finding(
                                component, demo, scenario, step, "motion", 5, "spin_fade_speed",
                                f"Spin nested fade trajectory mismatch: web span={w_span:.2f}, rune span={r_span:.2f}, RMSE={rmse:.3f}",
                                expected=metrics["fade_curve_web"], actual=metrics["fade_curve_rune"],
                            )
                        )

    # 4. Pixel-diff liveness & Wave softness check
    if len(web_frames) >= 2 and len(rune_frames) >= 2:
        w_shot0 = Path(web_frames[0]["shot"])
        r_shot0 = Path(rune_frames[0]["shot"])
        w_energies = [pixel_diff_energy(w_shot0, Path(f["shot"])) for f in web_frames[1:]]
        r_energies = [pixel_diff_energy(r_shot0, Path(f["shot"])) for f in rune_frames[1:]]
        metrics["web_max_pixel_energy"] = round(max(w_energies), 5)
        metrics["rune_max_pixel_energy"] = round(max(r_energies), 5)
        if max(w_energies) > 0.002 and max(r_energies) < 0.0002:
            findings.append(
                Finding(
                    component, demo, scenario, step, "motion", 5, "liveness",
                    f"Official side shows visual animation (energy={max(w_energies):.4f}) while antd-rune is static ({max(r_energies):.5f})",
                    expected=max(w_energies), actual=max(r_energies),
                )
            )
        if component == "button" and "wave" in step:
            btn = next((e for e in rune_probes[0].get("elements", []) if e.get("role") == "button"), None)
            w_btn = next((e for e in web_probes[0].get("elements", []) if e.get("role") == "button"), None)
            if btn and w_btn and len(rune_frames) > 1 and len(web_frames) > 1:
                w_step = _halo_ring_softness(Path(web_frames[0]["shot"]), Path(web_frames[1]["shot"]), w_btn["absRect"], scale)
                r_step = _halo_ring_softness(Path(rune_frames[0]["shot"]), Path(rune_frames[1]["shot"]), btn["absRect"], scale)
                if r_step is not None:
                    metrics["wave_edge_step_rune"] = round(r_step, 3)
                    metrics["wave_edge_step_web"] = round(w_step, 3) if w_step is not None else None
                    if r_step >= 0.72 and (w_step is None or w_step < 0.55):
                        findings.append(
                            Finding(
                                component, demo, scenario, step, "motion", 5, "wave",
                                f"Button Wave halo edge is hard/non-diffused (step={r_step:.2f} vs web={w_step})",
                                expected="soft diffused Gaussian blur > 0", actual=f"hard edge step={r_step:.2f}",
                            )
                        )

    return {"metrics": metrics, "findings": findings}
