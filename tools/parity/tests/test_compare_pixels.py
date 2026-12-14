"""Synthetic unit tests for CIEDE2000 pixel diff and text-AA masking."""

from pathlib import Path

from PIL import Image

from parity.compare_pixels import color_delta_e, compare_screenshots


def test_ciede2000_exact_match_and_distinct_colors():
    assert color_delta_e("#1677ffff", "#1677ffff") < 1e-6
    assert color_delta_e("#1677ffff", "#ff4d4fff") > 30.0


def test_text_aa_masking_ignores_differences_inside_text_bbox(tmp_path: Path):
    img_a = Image.new("RGB", (200, 100), (255, 255, 255))
    img_b = Image.new("RGB", (200, 100), (255, 255, 255))
    # Draw simulated text rasterization mismatch strictly inside [20..80, 20..40].
    for y in range(22, 38):
        for x in range(22, 78):
            img_b.putpixel((x, y), (0, 0, 0))
    pa, pb = tmp_path / "a.png", tmp_path / "b.png"
    img_a.save(pa)
    img_b.save(pb)

    probe = {"elements": [{"role": "text", "text": "Hello", "absRect": [10.0, 10.0, 30.0, 10.0]}]}
    # scale=2 -> [20..80, 20..40]
    res = compare_screenshots(pa, pb, tmp_path / "trip.png", web_probe=probe, rune_probe=probe, scale=2)
    assert res["passed"]
    assert res["pct_delta_e_gt_8"] == 0.0
