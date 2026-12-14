"""Synthetic unit tests for temporal motion, instant-cut detection, Spin rotation, and Wave softness."""

import math
from pathlib import Path

from PIL import Image, ImageDraw

from parity.compare_motion import _measure_rotation_speed_deg_s, compare_motion_step


def _make_solid(path: Path, rgb: tuple[int, int, int]) -> str:
    Image.new("RGB", (120, 80), rgb).save(path)
    return str(path)


def test_instant_scroll_cut_is_flagged_against_smooth_scroll(tmp_path: Path):
    s0 = _make_solid(tmp_path / "s0.png", (255, 255, 255))
    s1 = _make_solid(tmp_path / "s1.png", (240, 240, 240))
    times = [0, 60, 150, 300, 450, 700]
    web_scrolls = [0, 40, 350, 820, 1000, 1000]
    rune_y = [24, -976, -976, -976, -976, -976]  # instant snap!

    w_frames = [{"t_ms": t, "shot": s0 if i == 0 else s1} for i, t in enumerate(times)]
    r_frames = [{"t_ms": t, "shot": s0 if i == 0 else s1} for i, t in enumerate(times)]
    w_probes = [{"scrollTop": sc, "elements": []} for sc in web_scrolls]
    r_probes = [{"elements": [{"id": "sec1", "role": "group", "rect": [24.0, ry, 200.0, 100.0]}]} for ry in rune_y]

    res = compare_motion_step(
        w_frames,
        r_frames,
        component="anchor",
        demo="basic",
        scenario="two_way_glide",
        step="glide",
        web_probes=w_probes,
        rune_probes=r_probes,
    )
    cats = [f.category for f in res["findings"]]
    assert "motion" in cats


def test_instant_indicator_snap_is_flagged(tmp_path: Path):
    s0 = _make_solid(tmp_path / "i0.png", (255, 255, 255))
    times = [0, 80, 160, 300]
    w_x = [24.0, 42.0, 76.0, 96.0]
    r_x = [24.0, 96.0, 96.0, 96.0]

    w_frames = [{"t_ms": t, "shot": s0} for t in times]
    r_frames = [{"t_ms": t, "shot": s0} for t in times]
    w_probes = [{"scrollTop": 0.0, "elements": [{"id": "ink", "role": "indicator", "rect": [x, 40.0, 40.0, 2.0]}]} for x in w_x]
    r_probes = [{"elements": [{"id": "ink", "role": "indicator", "rect": [x, 40.0, 40.0, 2.0]}]} for x in r_x]

    res = compare_motion_step(
        w_frames,
        r_frames,
        component="anchor",
        demo="horizontal",
        scenario="ink_slide",
        step="ink_slide",
        web_probes=w_probes,
        rune_probes=r_probes,
    )
    assert any(f.category == "motion" and f.element == "indicator_slide" for f in res["findings"])


def _draw_four_dot_frame(path: Path, deg_cw: float) -> str:
    im = Image.new("RGB", (160, 160), (255, 255, 255))
    draw = ImageDraw.Draw(im)
    cx, cy, rad, r_dot = 68.0, 68.0, 16.0, 5.0
    for k in range(4):
        ang = math.radians(deg_cw + k * 90.0 - 90.0)
        x = cx + rad * math.cos(ang)
        y = cy + rad * math.sin(ang)
        draw.ellipse((x - r_dot, y - r_dot, x + r_dot, y + r_dot), fill=(22, 119, 255))
    im.save(path)
    return str(path)


def test_rotation_speed_comparator_measures_300_deg_s_and_flags_static(tmp_path: Path):
    times = [0, 100, 200, 300]
    w_frames = [{"t_ms": t, "shot": _draw_four_dot_frame(tmp_path / f"w_{t}.png", t * 0.3)} for t in times]
    r_static = [{"t_ms": t, "shot": _draw_four_dot_frame(tmp_path / f"r_{t}.png", 0.0)} for t in times]
    probes = [
        {"rootRect": [0, 0, 80, 80], "elements": [{"id": "sp", "role": "spin", "rect": [24, 24, 20, 20], "absRect": [24, 24, 20, 20]}]}
    ] * len(times)

    w_deg, _ = _measure_rotation_speed_deg_s(w_frames, [24.0, 24.0, 20.0, 20.0], scale=2)
    assert w_deg is not None and abs(w_deg - 300.0) <= 10.0

    res = compare_motion_step(
        w_frames,
        r_static,
        component="spin",
        demo="basic",
        scenario="spin_motion",
        step="spin_rotate",
        web_probes=probes,
        rune_probes=probes,
    )
    assert any(f.category == "motion" and f.element == "spin_rotation_speed" for f in res["findings"])
