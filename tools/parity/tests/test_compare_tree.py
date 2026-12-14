"""Synthetic unit tests for structural, style, shadow, and sticky-focus tree comparison."""

from parity.compare_tree import compare_trees


def _btn(
    *,
    fill: str = "#1677ffff",
    rect: list[float] | None = None,
    radius: float = 6.0,
    focus_visible: bool = False,
) -> dict:
    return {
        "id": "btn-1",
        "tag": "button",
        "role": "button",
        "name": "Primary",
        "text": "Primary",
        "rect": rect or [24.0, 24.0, 110.0, 32.0],
        "absRect": rect or [24.0, 24.0, 110.0, 32.0],
        "fill": fill,
        "backgroundImage": "",
        "borderColor": "#00000000",
        "borderWidths": [0.0, 0.0, 0.0, 0.0],
        "radius": radius,
        "shadows": [],
        "color": "#ffffffff",
        "fontFamily": "Microsoft YaHei",
        "fontSize": 14.0,
        "fontWeight": 400.0,
        "lineHeight": 22.0,
        "opacity": 1.0,
        "cursor": "pointer",
        "focusVisible": focus_visible,
        "focused": False,
        "outline": "",
        "isPortal": False,
    }


def test_matching_trees_pass_with_zero_findings():
    web = {"elements": [_btn()]}
    rune = {"elements": [_btn(fill="#1778ffff", rect=[24.5, 24.5, 110.4, 32.0])]}
    res = compare_trees(web, rune, component="button", demo="basic", scenario="static", step="static")
    assert res["findings"] == []


def test_sticky_mouse_focus_triggers_extra_element_finding():
    web = {"elements": [_btn(focus_visible=False)]}
    rune = {"elements": [_btn(focus_visible=True)]}
    res = compare_trees(web, rune, component="button", demo="basic", scenario="click", step="after_click")
    cats = [f.category for f in res["findings"]]
    assert "extra-element" in cats


def test_color_and_geometry_drift_trigger_exact_categories():
    web = {"elements": [_btn(fill="#1677ffff", rect=[24.0, 24.0, 110.0, 32.0])]}
    rune = {"elements": [_btn(fill="#ff4d4fff", rect=[32.0, 24.0, 116.0, 32.0])]}
    res = compare_trees(web, rune, component="button", demo="basic", scenario="static", step="static")
    cats = {f.category for f in res["findings"]}
    assert "color" in cats
    assert "layout-major" in cats
