"""Unit tests for parity scenario synthesis and disabled-control filtering."""

from parity.rune_capture import normalize_rune_tree
from parity.scenarios import build_auto_interaction_scenarios


def test_auto_scenarios_skip_disabled_controls_on_web_or_rune() -> None:
    web_probe = {
        "elements": [
            {"role": "button", "name": "Primary Button", "text": "Primary Button", "disabled": True},
            {"role": "button", "name": "Enabled Button", "text": "Enabled Button", "disabled": False},
            {"role": "button", "name": "Half Disabled", "text": "Half Disabled", "disabled": False},
        ]
    }
    rune_probe = {
        "elements": [
            {"role": "button", "name": "Primary Button", "text": "Primary Button", "disabled": False},
            {"role": "button", "name": "Enabled Button", "text": "Enabled Button", "disabled": False},
            {"role": "button", "name": "Half Disabled", "text": "Half Disabled", "disabled": True},
        ]
    }

    scenarios = build_auto_interaction_scenarios(web_probe, rune_probe, max_controls=3)
    ctrl_scenarios = [sc for sc in scenarios if sc.name.startswith("auto_ctrl_")]
    assert len(ctrl_scenarios) == 1
    assert ctrl_scenarios[0].steps[0]["hover"] == {"role": "button", "text": "Enabled Button"}
    assert [sc.name for sc in scenarios] == ["auto_ctrl_0", "auto_tab_focus"]


def test_auto_scenarios_empty_when_all_shared_controls_disabled() -> None:
    web_probe = {
        "elements": [
            {"role": "button", "name": "Primary Button", "text": "Primary Button", "disabled": True},
        ]
    }
    rune_probe = {
        "elements": [
            {"role": "button", "name": "Primary Button", "text": "Primary Button", "disabled": True},
        ]
    }
    assert build_auto_interaction_scenarios(web_probe, rune_probe, max_controls=2) == []


def test_normalize_rune_tree_propagates_disabled_flag() -> None:
    raw = {
        "elements": [
            {"key": "parity-root", "role": "group", "rect": [0, 0, 720, 560], "path": "parity-root"},
            {"key": "btn-1", "role": "button", "label": "Primary", "rect": [10, 10, 80, 32], "path": "parity-root/btn-1"},
            {"key": "btn-2", "role": "button", "label": "Disabled", "rect": [100, 10, 80, 32], "path": "parity-root/btn-2", "disabled": True},
        ],
        "accessibility": {"key": "parity-root", "children": []},
    }
    norm = normalize_rune_tree(raw)
    by_id = {el["id"]: el for el in norm["elements"]}
    assert by_id["btn-1"]["disabled"] is False
    assert by_id["btn-2"]["disabled"] is True
