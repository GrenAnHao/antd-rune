"""Tests for Rune script compilation and capture timestamp ordering."""

from parity.rune_capture import _compile_script, normalize_rune_tree


def test_compile_script_advances_clock_across_captures() -> None:
    raw_tree = {
        "elements": [
            {"key": "parity-root", "role": "group", "rect": [0, 0, 720, 560], "path": "parity-root"},
            {
                "key": "spin-doc-sw",
                "role": "switch",
                "label": "Loading state",
                "rect": [129, 134, 44, 22],
                "path": "parity-root/spin-doc-sw",
            },
        ],
        "accessibility": {"key": "parity-root", "children": []},
    }
    norm = normalize_rune_tree(raw_tree)
    steps = [
        {"capture": "before"},
        {"click": {"role": "switch", "index": 0}},
        {"capture": {"name": "loading_on", "at_ms": [0, 150, 350]}},
        {"click": {"role": "switch", "index": 0}},
        {"capture": {"name": "loading_off", "at_ms": [0, 100, 350]}},
    ]

    events, caps = _compile_script(steps, raw_tree, norm)
    assert len(events) == 2
    assert len(caps) == 3

    before_t = caps[0][2]
    click1_t = events[0]["t"]
    loading_on_end_t = caps[1][2] + max(caps[1][4]) / 1000.0
    click2_t = events[1]["t"]
    loading_off_end_t = caps[2][2] + max(caps[2][4]) / 1000.0

    assert before_t < click1_t < loading_on_end_t < click2_t < loading_off_end_t
