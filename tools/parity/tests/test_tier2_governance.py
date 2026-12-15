"""Unit tests for strict Tier-1 vs `tier2-desktop` dual-track parity governance."""

from __future__ import annotations

import json
import tomllib
from pathlib import Path
from typing import Any

import pytest

from parity import baselines, cli
from parity.baselines import check_against_baseline, save_baseline
from parity.config import is_tier1_component
from parity.manifest import (
    Tier2GovernanceError,
    extract_tier2_entries,
    normalize_map_entry,
    validate_manifest,
    validate_mapping,
    write_coverage_report,
)


def _sample_manifest() -> dict[str, Any]:
    return {
        "official_version": "6.7.3",
        "p0_components": ["button"],
        "official_total": 4,
        "official_visible": 4,
        "rune_total": 3,
        "official": [
            {"component": "button", "demo": "basic", "title": "Basic", "iframe_height": None, "version": None, "debug": False},
            {"component": "button", "demo": "loading", "title": "Loading", "iframe_height": None, "version": None, "debug": False},
            {"component": "button", "demo": "_semantic", "title": "Semantic", "iframe_height": None, "version": None, "debug": False},
            {"component": "config-provider", "demo": "theme", "title": "Theme", "iframe_height": None, "version": None, "debug": False},
        ],
        "rune": [
            {"slug": "button", "id": "button-sugar", "title": "Basic"},
            {"slug": "button", "id": "button-loading", "title": "Loading"},
            {"slug": "config-provider", "id": "cfg-ide-dense", "title": "IDE Dense"},
        ],
    }


def _sample_tier1_mapping() -> dict[str, Any]:
    return {
        "button": {
            "basic": "button-sugar",
            "loading": {"missing": True},
            "_semantic": {"skip": "no-css-class-model"},
        },
        "config-provider": {
            "theme": {"missing": True},
        },
    }


def test_real_repo_mapping_manifest_and_baselines_pass_governance():
    entries = cli.validate_parity_governance()
    assert isinstance(entries, list)
    assert is_tier1_component("button")
    assert is_tier1_component("qrcode")
    assert is_tier1_component("Date_Picker")
    assert not is_tier1_component("desktop-density")
    assert not is_tier1_component("command-palette")


def test_valid_tier2_desktop_entries_and_coverage_isolation(tmp_path: Path):
    man = _sample_manifest()
    base_mapping = _sample_tier1_mapping()
    cov_base = write_coverage_report(man, base_mapping, out_path=tmp_path / "cov_base.md")

    mapping_with_tier2 = {
        **_sample_tier1_mapping(),
        "tier2-desktop": {
            "desktop-density": {
                "ide-dense": {
                    "rune": "cfg-ide-dense",
                    "gallery_slug": "config-provider",
                    "verify": "headless+dx12",
                    "reason": "IdeDense 24px desktop density profile showcase",
                },
            },
            "command-palette": {
                "basic": "cmd-palette-basic",
            },
            "dock-layout/split": {
                "verify": "headless",
                "reason": "Future Tier-2 antd-desktop widget",
            },
        },
        "status-bar": {
            "track": "tier2-desktop",
            "basic": {"rune": "status-bar-basic", "verify": "dx12"},
        },
    }

    entries = extract_tier2_entries(mapping_with_tier2, manifest=man)
    assert [(e.suite, e.demo, e.rune, e.gallery_slug, e.verify) for e in entries] == [
        ("desktop-density", "ide-dense", "cfg-ide-dense", "config-provider", "headless+dx12"),
        ("command-palette", "basic", "cmd-palette-basic", None, "headless+dx12"),
        ("dock-layout", "split", None, None, "headless"),
        ("status-bar", "basic", "status-bar-basic", None, "dx12"),
    ]

    cov_path = tmp_path / "coverage.md"
    cov_with_t2 = write_coverage_report(man, mapping_with_tier2, out_path=cov_path)

    # Tier-1 P0 and All coverage metrics must be 100% unchanged by Tier-2 entries.
    assert cov_with_t2["p0"] == cov_base["p0"]
    assert cov_with_t2["all"] == cov_base["all"]
    assert len(cov_with_t2["tier2"]) == 4

    md_text = cov_path.read_text(encoding="utf-8")
    assert "## Tier-2 Desktop Extensions (`tier2-desktop`)" in md_text
    assert "`desktop-density` | `ide-dense` | `cfg-ide-dense` | `config-provider` | `headless+dx12`" in md_text
    assert "`command-palette` | `basic` | `cmd-palette-basic`" in md_text


@pytest.mark.parametrize(
    "bad_mapping",
    [
        # 1. Wholesale Tier-1 component marked as tier2-desktop
        {"button": {"track": "tier2-desktop", "basic": "button-sugar"}},
        {"config-provider": {"tier": "tier2-desktop", "theme": "cfg-nested"}},
        {"select": {"tier2_desktop": True, "basic": "sel-single"}},
        # 2. Tier-1 component placed under [tier2-desktop.<tier1>]
        {"tier2-desktop": {"button": {"basic": "button-sugar"}}},
        {"tier2-desktop": {"config-provider": {"ide-dense": {"rune": "cfg-ide-dense"}}}},
        # 3. Case / underscore / alias spoofing under [tier2-desktop.*]
        {"tier2-desktop": {"Button": {"basic": "button-sugar"}}},
        {"tier2-desktop": {"Date_Picker": {"basic": "dp-basic"}}},
        {"tier2-desktop": {"qrcode": {"basic": "qr-basic"}}},
        # 4. Flat [tier2-desktop] key referencing a Tier-1 component/demo
        {"tier2-desktop": {"button/basic": {"rune": "button-sugar"}}},
        {"tier2-desktop": {"config-provider/theme": {"rune": "cfg-nested"}}},
        {"tier2-desktop": {"button": "button-sugar"}},
        # 5. Official Tier-1 demo exempted inside its Tier-1 table
        {"button": {"loading": {"skip": "tier2-desktop"}}},
        {"button": {"loading": {"track": "tier2-desktop", "rune": "button-loading"}}},
        {"button": {"loading": {"tier": "tier2-desktop"}}},
        {"button": {"loading": {"tier2_desktop": True}}},
        {"button": {"loading": {"skip": "desktop-only"}}},
        {"button": {"loading": {"skip": "tier2"}}},
        # 6. Mixing a tier2-desktop entry inside a Tier-1 component table
        {"config-provider": {"ide-dense": {"track": "tier2-desktop", "rune": "cfg-ide-dense"}}},
        # 7. Claiming an official demo from inside a non-Tier-1 Tier-2 suite
        {"tier2-desktop": {"desktop-density": {"theme": {"rune": "cfg-nested", "gallery_slug": "config-provider"}}}},
        {"tier2-desktop": {"desktop-density": {"x": {"rune": "cfg-ide-dense", "official_demo": "config-provider/theme"}}}},
        # 8. Invalid verify mode or missing rune for dx12 entry
        {"tier2-desktop": {"desktop-density": {"ide-dense": {"rune": "cfg-ide-dense", "verify": "playwright"}}}},
        {"tier2-desktop": {"desktop-density": {"ide-dense": {"verify": "headless+dx12"}}}},
    ],
)
def test_rejects_tier1_spoofing_and_invalid_tier2_entries(bad_mapping: dict[str, Any]):
    man = _sample_manifest()
    with pytest.raises(Tier2GovernanceError):
        validate_mapping(bad_mapping, manifest=man)
    with pytest.raises(Tier2GovernanceError):
        write_coverage_report(man, bad_mapping)


def test_validate_manifest_rejects_tier2_marker_on_official_demo():
    bad_man = _sample_manifest()
    bad_man["official"][0]["skip"] = "tier2-desktop"
    with pytest.raises(Tier2GovernanceError):
        validate_manifest(bad_man)


def test_normalize_map_entry_handles_tier2_dict():
    norm = normalize_map_entry({"rune": "cfg-ide-dense", "track": "tier2-desktop", "verify": "headless+dx12"})
    assert norm["status"] == "tier2-desktop"
    assert norm["rune"] == "cfg-ide-dense"
    assert norm["verify"] == "headless+dx12"


def test_run_parity_skips_web_playwright_for_tier2_desktop(tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    man_path = tmp_path / "manifest.json"
    map_path = tmp_path / "mapping.toml"
    cov_path = tmp_path / "coverage.md"
    reports_root = tmp_path / "reports"
    baselines_dir = tmp_path / "baselines"

    man = _sample_manifest()
    man_path.write_text(json.dumps(man), encoding="utf-8")
    map_path.write_text(
        """
[button]
"basic" = "button-sugar"
"loading" = { missing = true }
"_semantic" = { skip = "no-css-class-model" }

[config-provider]
"theme" = { missing = true }

[tier2-desktop.desktop-density]
"ide-dense" = { rune = "cfg-ide-dense", gallery_slug = "config-provider", verify = "headless+dx12", reason = "IdeDense showcase" }

[tier2-desktop.future-widget]
"headless-only" = { verify = "headless", reason = "Pure headless contract" }
""".strip()
        + "\n",
        encoding="utf-8",
    )

    monkeypatch.setattr(cli, "MANIFEST_PATH", man_path)
    monkeypatch.setattr(cli, "MAPPING_PATH", map_path)
    monkeypatch.setattr(cli, "REPORTS_ROOT", reports_root)
    monkeypatch.setattr(cli, "BASELINES_DIR", baselines_dir)
    monkeypatch.setattr(cli, "write_coverage_report", lambda m, mp: write_coverage_report(m, mp, out_path=cov_path))

    class ForbiddenWebSession:
        def __enter__(self):
            raise AssertionError("WebHarnessSession must NOT be opened for Tier-2-only runs")

        def __exit__(self, *args):
            return False

    rune_calls: list[tuple[str, str]] = []

    def fake_rune_capture(slug: str, demo_id: str, steps: list[dict[str, Any]], out_dir: Path, **_kwargs):
        rune_calls.append((slug, demo_id))
        return {"demo": f"{slug}/{demo_id}", "errors": [], "captures": {"static": {"shot": "a.png", "probe": "a.json"}}}

    monkeypatch.setattr(cli, "WebHarnessSession", ForbiddenWebSession)
    monkeypatch.setattr(cli, "run_rune_scenario", fake_rune_capture)

    res = cli.run_parity(["tier2-desktop"], static_only=True)
    assert res["finding_count"] == 0
    assert rune_calls == [("config-provider", "cfg-ide-dense")]
    assert res["metrics"]["desktop-density"]["track"] == "tier2-desktop"
    assert res["metrics"]["desktop-density"]["web_skipped"] is True
    assert res["metrics"]["future-widget"]["track"] == "tier2-desktop"
    assert res["metrics"]["future-widget"]["web_skipped"] is True

    # Ensure `parity baseline --component tier2-desktop` and `parity check` pass cleanly.
    assert cli.main(["baseline", "--component", "tier2-desktop"]) == 0
    assert (baselines_dir / "desktop-density.json").exists()
    assert cli.main(["check"]) == 0
    assert cli.main(["check", "--component", "desktop-density"]) == 0
    assert cli.main(["check", "--component", "tier2-desktop"]) == 0


def test_run_parity_mixed_tier1_and_tier2_skips_web_only_for_tier2(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
):
    man_path = tmp_path / "manifest.json"
    map_path = tmp_path / "mapping.toml"
    cov_path = tmp_path / "coverage.md"
    reports_root = tmp_path / "reports"
    baselines_dir = tmp_path / "baselines"

    man = _sample_manifest()
    man_path.write_text(json.dumps(man), encoding="utf-8")
    map_path.write_text(
        """
[button]
"basic" = "button-sugar"

[tier2-desktop.desktop-density]
"ide-dense" = { rune = "cfg-ide-dense", gallery_slug = "config-provider", verify = "headless+dx12" }
""".strip()
        + "\n",
        encoding="utf-8",
    )

    monkeypatch.setattr(cli, "MANIFEST_PATH", man_path)
    monkeypatch.setattr(cli, "MAPPING_PATH", map_path)
    monkeypatch.setattr(cli, "REPORTS_ROOT", reports_root)
    monkeypatch.setattr(cli, "BASELINES_DIR", baselines_dir)
    monkeypatch.setattr(cli, "write_coverage_report", lambda m, mp: write_coverage_report(m, mp, out_path=cov_path))

    web_calls: list[str] = []
    rune_calls: list[tuple[str, str]] = []

    class RecordingWebSession:
        def __enter__(self):
            return self

        def __exit__(self, *args):
            return False

        def run_scenario(self, target: str, _steps: list[dict[str, Any]], out_dir: Path, **_kwargs):
            web_calls.append(target)
            out_dir.mkdir(parents=True, exist_ok=True)
            shot = out_dir / "static.png"
            probe = out_dir / "static.probe.json"
            from PIL import Image

            Image.new("RGB", (40, 40), (255, 255, 255)).save(shot)
            probe.write_text(json.dumps({"elements": []}), encoding="utf-8")
            return {"errors": [], "captures": {"static": {"shot": str(shot), "probe": str(probe)}}}

    def fake_rune_capture(slug: str, demo_id: str, _steps: list[dict[str, Any]], out_dir: Path, **_kwargs):
        rune_calls.append((slug, demo_id))
        out_dir.mkdir(parents=True, exist_ok=True)
        shot = out_dir / "static.png"
        probe = out_dir / "static.probe.json"
        from PIL import Image

        Image.new("RGB", (40, 40), (255, 255, 255)).save(shot)
        probe.write_text(json.dumps({"elements": []}), encoding="utf-8")
        return {"demo": f"{slug}/{demo_id}", "errors": [], "captures": {"static": {"shot": str(shot), "probe": str(probe)}}}

    monkeypatch.setattr(cli, "WebHarnessSession", RecordingWebSession)
    monkeypatch.setattr(cli, "run_rune_scenario", fake_rune_capture)

    res = cli.run_parity(["button", "desktop-density"], static_only=True, with_auto=False)
    assert res["finding_count"] == 0
    assert web_calls == ["button/basic"]
    assert rune_calls == [("button", "button-sugar"), ("config-provider", "cfg-ide-dense")]
    assert res["metrics"]["desktop-density"]["web_skipped"] is True
    assert "web_skipped" not in res["metrics"]["button"]


def test_cli_manifest_and_check_reject_tier1_spoofing_and_baseline_tampering(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
):
    man_path = tmp_path / "manifest.json"
    map_path = tmp_path / "mapping.toml"
    cov_path = tmp_path / "coverage.md"
    reports_root = tmp_path / "reports"
    baselines_dir = tmp_path / "baselines"

    man = _sample_manifest()
    man_path.write_text(json.dumps(man), encoding="utf-8")
    monkeypatch.setattr(cli, "MANIFEST_PATH", man_path)
    monkeypatch.setattr(cli, "MAPPING_PATH", map_path)
    monkeypatch.setattr(cli, "REPORTS_ROOT", reports_root)
    monkeypatch.setattr(cli, "BASELINES_DIR", baselines_dir)
    monkeypatch.setattr(cli, "build_manifest", lambda write=True: man)
    monkeypatch.setattr(cli, "write_coverage_report", lambda m, mp: write_coverage_report(m, mp, out_path=cov_path))

    # 1. Valid mapping with Tier-2 entry passes `parity manifest`.
    map_path.write_text(
        """
[button]
"basic" = "button-sugar"
"loading" = { missing = true }

[tier2-desktop.desktop-density]
"ide-dense" = { rune = "cfg-ide-dense", gallery_slug = "config-provider", verify = "headless+dx12" }
""".strip()
        + "\n",
        encoding="utf-8",
    )
    assert cli.main(["manifest"]) == 0
    assert "## Tier-2 Desktop Extensions (`tier2-desktop`)" in cov_path.read_text(encoding="utf-8")

    # 2. Spoofed Tier-1 demo inside mapping.toml fails `parity manifest` and `parity check`.
    map_path.write_text(
        """
[button]
"basic" = "button-sugar"
"loading" = { skip = "tier2-desktop" }
""".strip()
        + "\n",
        encoding="utf-8",
    )
    assert cli.main(["manifest"]) == 1
    assert "GOVERNANCE ERROR" in capsys.readouterr().err
    assert cli.main(["check"]) == 1
    assert "GOVERNANCE ERROR" in capsys.readouterr().err

    # 3. Restore valid mapping, but tamper baseline for Tier-1 `button` with `tier2-desktop`.
    map_path.write_text('[button]\n"basic" = "button-sugar"\n', encoding="utf-8")
    save_baseline(
        {
            "component": "button",
            "mapped_demos": 1,
            "missing_demos": 0,
            "passed_scenarios": 1,
            "total_scenarios": 1,
            "findings": [],
        },
        baselines_dir=baselines_dir,
    )
    bad_summary = {
        "component": "button",
        "track": "tier2-desktop",
        "mapped_demos": 1,
        "missing_demos": 0,
        "passed_scenarios": 1,
        "total_scenarios": 1,
        "total_findings": 0,
        "findings_by_category": {},
    }
    with pytest.raises(Tier2GovernanceError):
        check_against_baseline(bad_summary, baselines_dir=baselines_dir)

    (baselines_dir / "button.json").write_text(json.dumps(bad_summary), encoding="utf-8")
    assert cli.main(["check"]) == 1
    assert "GOVERNANCE ERROR" in capsys.readouterr().err


def test_mapping_toml_in_repo_is_valid_toml_and_clean():
    raw = tomllib.loads((Path(__file__).resolve().parents[1] / "mapping.toml").read_text(encoding="utf-8"))
    entries = validate_mapping(raw)
    assert isinstance(entries, list)
