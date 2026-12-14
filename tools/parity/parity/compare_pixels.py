"""Vectorized sRGB/CIEDE2000 pixel comparison, text-AA masking, and triptych generation."""

from __future__ import annotations

import math
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw

from .config import DEFAULT_SCALE, THRESHOLDS


def hex8_to_rgba(hex_str: str) -> tuple[int, int, int, int]:
    s = (hex_str or "#00000000").lstrip("#")
    if len(s) == 6:
        s += "ff"
    if len(s) != 8:
        return (0, 0, 0, 0)
    return (int(s[0:2], 16), int(s[2:4], 16), int(s[4:6], 16), int(s[6:8], 16))


def srgb_to_lab_array(rgb: np.ndarray) -> np.ndarray:
    """Converts `(..., 3)` float sRGB in `[0, 1]` to CIE Lab (`D65`)."""
    lin = np.where(rgb <= 0.04045, rgb / 12.92, np.power((rgb + 0.055) / 1.055, 2.4))
    # sRGB D65 -> XYZ
    r, g, b = lin[..., 0], lin[..., 1], lin[..., 2]
    x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047
    y = (0.2126729 * r + 0.7151522 * g + 0.0721750 * b) / 1.00000
    z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883

    eps = 216.0 / 24389.0
    kap = 24389.0 / 27.0

    def f(t: np.ndarray) -> np.ndarray:
        return np.where(t > eps, np.cbrt(t), (kap * t + 16.0) / 116.0)

    fx, fy, fz = f(x), f(y), f(z)
    L = 116.0 * fy - 16.0
    a = 500.0 * (fx - fy)
    b_ch = 200.0 * (fy - fz)
    return np.stack([L, a, b_ch], axis=-1)


def ciede2000_array(lab1: np.ndarray, lab2: np.ndarray) -> np.ndarray:
    """Computes exact CIEDE2000 `ΔE_00` over vectorized `(..., 3)` Lab arrays."""
    L1, a1, b1 = lab1[..., 0], lab1[..., 1], lab1[..., 2]
    L2, a2, b2 = lab2[..., 0], lab2[..., 1], lab2[..., 2]

    C1 = np.hypot(a1, b1)
    C2 = np.hypot(a2, b2)
    C_bar = 0.5 * (C1 + C2)
    C_bar7 = np.power(C_bar, 7.0)
    G = 0.5 * (1.0 - np.sqrt(C_bar7 / (C_bar7 + 25.0**7)))

    ap1 = (1.0 + G) * a1
    ap2 = (1.0 + G) * a2
    Cp1 = np.hypot(ap1, b1)
    Cp2 = np.hypot(ap2, b2)

    hp1 = np.degrees(np.arctan2(b1, ap1)) % 360.0
    hp2 = np.degrees(np.arctan2(b2, ap2)) % 360.0
    hp1 = np.where((Cp1 == 0.0), 0.0, hp1)
    hp2 = np.where((Cp2 == 0.0), 0.0, hp2)

    dLp = L2 - L1
    dCp = Cp2 - Cp1

    dhp_raw = hp2 - hp1
    zero_cp = (Cp1 * Cp2) == 0.0
    dhp = np.where(
        zero_cp,
        0.0,
        np.where(
            np.abs(dhp_raw) <= 180.0,
            dhp_raw,
            np.where(dhp_raw > 180.0, dhp_raw - 360.0, dhp_raw + 360.0),
        ),
    )
    dHp = 2.0 * np.sqrt(Cp1 * Cp2) * np.sin(np.radians(0.5 * dhp))

    L_bar_p = 0.5 * (L1 + L2)
    C_bar_p = 0.5 * (Cp1 + Cp2)
    h_sum = hp1 + hp2
    h_bar_p = np.where(
        zero_cp,
        h_sum,
        np.where(
            np.abs(hp1 - hp2) <= 180.0,
            0.5 * h_sum,
            np.where(h_sum < 360.0, 0.5 * (h_sum + 360.0), 0.5 * (h_sum - 360.0)),
        ),
    )

    T = (
        1.0
        - 0.17 * np.cos(np.radians(h_bar_p - 30.0))
        + 0.24 * np.cos(np.radians(2.0 * h_bar_p))
        + 0.32 * np.cos(np.radians(3.0 * h_bar_p + 6.0))
        - 0.20 * np.cos(np.radians(4.0 * h_bar_p - 63.0))
    )
    d_theta = 30.0 * np.exp(-np.square((h_bar_p - 275.0) / 25.0))
    C_bar_p7 = np.power(C_bar_p, 7.0)
    RC = 2.0 * np.sqrt(C_bar_p7 / (C_bar_p7 + 25.0**7))

    L_bar_m50_sq = np.square(L_bar_p - 50.0)
    SL = 1.0 + (0.015 * L_bar_m50_sq) / np.sqrt(20.0 + L_bar_m50_sq)
    SC = 1.0 + 0.045 * C_bar_p
    SH = 1.0 + 0.015 * C_bar_p * T
    RT = -np.sin(np.radians(2.0 * d_theta)) * RC

    term_L = dLp / SL
    term_C = dCp / SC
    term_H = dHp / SH
    return np.sqrt(
        np.maximum(0.0, np.square(term_L) + np.square(term_C) + np.square(term_H) + RT * term_C * term_H)
    )


def color_delta_e(hex1: str, hex2: str) -> float:
    """Returns CIEDE2000 ΔE between two `#rrggbbaa` colors (alpha-premultiplied on white if partial)."""
    r1, g1, b1, a1 = [c / 255.0 for c in hex8_to_rgba(hex1)]
    r2, g2, b2, a2 = [c / 255.0 for c in hex8_to_rgba(hex2)]
    if abs(a1 - a2) > 0.20:
        # Blend onto white so alpha mismatch (e.g. transparent vs opaque) scores accurately.
        r1, g1, b1 = r1 * a1 + (1.0 - a1), g1 * a1 + (1.0 - a1), b1 * a1 + (1.0 - a1)
        r2, g2, b2 = r2 * a2 + (1.0 - a2), g2 * a2 + (1.0 - a2), b2 * a2 + (1.0 - a2)
    arr = np.array([[r1, g1, b1], [r2, g2, b2]], dtype=np.float64)
    lab = srgb_to_lab_array(arr)
    return float(ciede2000_array(lab[0:1], lab[1:2])[0])


def _text_aa_mask(
    height: int,
    width: int,
    probes: list[dict[str, Any]],
    scale: int = DEFAULT_SCALE,
) -> np.ndarray:
    """Returns boolean mask (`True` = evaluated, `False` = masked 1px-padded text AA bbox)."""
    keep = np.ones((height, width), dtype=bool)
    pad = max(1, scale)
    for pr in probes:
        for el in pr.get("elements", []):
            txt = (el.get("text") or "").strip()
            if not txt:
                continue
            r = el.get("absRect") or el.get("rect")
            if not r or len(r) != 4:
                continue
            x0 = max(0, int(math.floor(float(r[0]) * scale)) - pad)
            y0 = max(0, int(math.floor(float(r[1]) * scale)) - pad)
            x1 = min(width, int(math.ceil((float(r[0]) + float(r[2])) * scale)) + pad)
            y1 = min(height, int(math.ceil((float(r[1]) + float(r[3])) * scale)) + pad)
            if x1 > x0 and y1 > y0:
                keep[y0:y1, x0:x1] = False
    return keep


def _heatmap_image(delta_e: np.ndarray) -> Image.Image:
    norm = np.clip(delta_e / 25.0, 0.0, 1.0)
    r = np.clip(norm * 2.0 * 255.0, 0, 255).astype(np.uint8)
    g = np.clip((1.0 - np.abs(norm - 0.5) * 2.0) * 220.0, 0, 255).astype(np.uint8)
    b = np.where(norm < 0.08, 32, 0).astype(np.uint8)
    rgb = np.stack([r, g, b], axis=-1)
    return Image.fromarray(rgb, mode="RGB")


def compare_screenshots(
    web_png: Path,
    rune_png: Path,
    triptych_out: Path | None = None,
    *,
    web_probe: dict[str, Any] | None = None,
    rune_probe: dict[str, Any] | None = None,
    scale: int = DEFAULT_SCALE,
) -> dict[str, Any]:
    """Compares two PNGs with CIEDE2000 + text-AA masking and saves `Official | Rune | Heatmap`."""
    img_w = Image.open(web_png).convert("RGB")
    img_r = Image.open(rune_png).convert("RGB")
    w = min(img_w.width, img_r.width)
    h = min(img_w.height, img_r.height)
    cw = img_w.crop((0, 0, w, h))
    cr = img_r.crop((0, 0, w, h))

    arr_w = np.asarray(cw, dtype=np.float32) / 255.0
    arr_r = np.asarray(cr, dtype=np.float32) / 255.0
    de = ciede2000_array(srgb_to_lab_array(arr_w), srgb_to_lab_array(arr_r))

    probes = [p for p in (web_probe, rune_probe) if p]
    mask = _text_aa_mask(h, w, probes, scale=scale) if probes else np.ones((h, w), dtype=bool)
    evaluated = de[mask] if np.any(mask) else de.reshape(-1)
    pct_gt8 = float(np.mean(evaluated > 8.0) * 100.0)
    mean_de = float(np.mean(evaluated))
    max_de = float(np.max(evaluated))

    if triptych_out is not None:
        triptych_out.parent.mkdir(parents=True, exist_ok=True)
        heat = _heatmap_image(de)
        bar_h = 34
        gap = 8
        canvas = Image.new("RGB", (w * 3 + gap * 2, h + bar_h), (245, 245, 245))
        draw = ImageDraw.Draw(canvas)
        draw.text((10, 9), "Official antd@6.7.3", fill=(20, 20, 20))
        draw.text((w + gap + 10, 9), "antd-rune (DX12)", fill=(20, 20, 20))
        draw.text((w * 2 + gap * 2 + 10, 9), f"CIEDE2000 Heatmap (dE>8: {pct_gt8:.2f}%)", fill=(20, 20, 20))
        canvas.paste(cw, (0, bar_h))
        canvas.paste(cr, (w + gap, bar_h))
        canvas.paste(heat, (w * 2 + gap * 2, bar_h))
        canvas.save(triptych_out)

    passed = pct_gt8 <= THRESHOLDS.pixel_gt8_pct
    return {
        "passed": passed,
        "pct_delta_e_gt_8": round(pct_gt8, 3),
        "mean_delta_e": round(mean_de, 3),
        "max_delta_e": round(max_de, 3),
        "triptych": str(triptych_out) if triptych_out else None,
        "size_mismatch": (img_w.size != img_r.size),
    }


def pixel_diff_energy(png_a: Path, png_b: Path, region_px: tuple[int, int, int, int] | None = None) -> float:
    """Mean normalized L1 RGB difference in `[0, 1]` between two PNGs (optionally cropped)."""
    ia = Image.open(png_a).convert("RGB")
    ib = Image.open(png_b).convert("RGB")
    w = min(ia.width, ib.width)
    h = min(ia.height, ib.height)
    ia = ia.crop((0, 0, w, h))
    ib = ib.crop((0, 0, w, h))
    if region_px is not None:
        x0, y0, x1, y1 = (
            max(0, region_px[0]),
            max(0, region_px[1]),
            min(w, region_px[2]),
            min(h, region_px[3]),
        )
        if x1 > x0 and y1 > y0:
            ia = ia.crop((x0, y0, x1, y1))
            ib = ib.crop((x0, y0, x1, y1))
    aa = np.asarray(ia, dtype=np.float32) / 255.0
    ab = np.asarray(ib, dtype=np.float32) / 255.0
    return float(np.mean(np.abs(aa - ab)))
