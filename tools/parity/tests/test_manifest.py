"""Unit tests for official manifest parsing and mapping normalization."""

from pathlib import Path

from parity.manifest import classify_default_skip, normalize_map_entry, parse_official_demos


def test_parse_official_demos_extracts_iframe_and_debug():
    demos = parse_official_demos()
    assert len(demos) >= 900
    anchor_basic = next(d for d in demos if d.component == "anchor" and d.demo == "basic")
    assert anchor_basic.iframe_height == 200
    assert not anchor_basic.debug
    debug_demos = [d for d in demos if d.component == "anchor" and d.debug]
    assert any(d.demo == "legacy-anchor" for d in debug_demos)


def test_classify_skip_keeps_linear_gradient_and_skips_semantic():
    assert classify_default_skip("button", "_semantic") == "no-css-class-model"
    assert classify_default_skip("button", "style-class") == "no-css-class-model"
    assert classify_default_skip("button", "linear-gradient") is None


def test_normalize_map_entry_variants():
    assert normalize_map_entry("button-sugar") == {"status": "mapped", "rune": "button-sugar"}
    assert normalize_map_entry({"rune": "anchor-vert", "iframe": 200}) == {
        "status": "mapped",
        "rune": "anchor-vert",
        "iframe": 200,
    }
    assert normalize_map_entry({"skip": "no-css-class-model"}) == {
        "status": "skip",
        "reason": "no-css-class-model",
    }
    assert normalize_map_entry({"missing": True}) == {"status": "missing"}
