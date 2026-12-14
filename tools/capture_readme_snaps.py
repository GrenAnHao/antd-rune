#!/usr/bin/env python3
"""Capture all 6 showcase PNGs and all 71 component DX12 snapshots for README.md."""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOG_A = ROOT / "examples/antd-gallery/src/catalog.rs"
CATALOG_B = ROOT / "examples/antd-gallery/src/catalog_more.rs"
SHOWCASE_DIR = ROOT / "docs/assets/showcase"
COMPONENT_DIR = ROOT / "docs/assets/components"

EXPECTED_COUNTS = {
    "general": 4,
    "layout": 7,
    "navigation": 7,
    "data-entry": 18,
    "data-display": 21,
    "feedback": 11,
    "other": 3,
}

ENTRY_RE = re.compile(
    r'ComponentMeta\s*\{\s*'
    r'slug:\s*"(?P<slug>[^"]+)",\s*'
    r'en:\s*"(?P<en>[^"]+)",\s*'
    r'zh:\s*"(?P<zh>[^"]+)",\s*'
    r'category:\s*"(?P<category>[^"]+)",\s*'
    r'version_tag:\s*(?:Some\("(?P<version>[^"]+)"\)|None),\s*'
    r'summary:\s*"(?P<summary>(?:[^"\\]|\\.)*)",',
    re.S,
)


def parse_catalog() -> list[dict[str, str]]:
    items: list[dict[str, str]] = []
    for path in (CATALOG_A, CATALOG_B):
        text = path.read_text(encoding="utf-8")
        for m in ENTRY_RE.finditer(text):
            items.append(
                {
                    "slug": m.group("slug"),
                    "en": m.group("en"),
                    "zh": m.group("zh"),
                    "category": m.group("category"),
                    "version": m.group("version") or "",
                    "summary": m.group("summary").replace('\\"', '"'),
                }
            )
    counts: dict[str, int] = {}
    for item in items:
        counts[item["category"]] = counts.get(item["category"], 0) + 1
    if len(items) != 71 or counts != EXPECTED_COUNTS:
        raise RuntimeError(f"Unexpected catalog counts: total={len(items)}, counts={counts}")
    return items


def optimize_and_verify(path: Path) -> tuple[int, int, int]:
    if not path.exists() or path.stat().st_size < 4096:
        raise RuntimeError(f"Snapshot missing or too small: {path}")
    try:
        from PIL import Image, ImageStat

        with Image.open(path) as img:
            rgb = img.convert("RGB")
            w, h = rgb.size
            stat = ImageStat.Stat(rgb)
            if sum(stat.stddev) < 1.0:
                raise RuntimeError(f"Blank image detected (stddev ~ 0): {path}")
            img.save(path, format="PNG", optimize=True)
        return path.stat().st_size, w, h
    except ImportError:
        return path.stat().st_size, 0, 0


def run_snap(exe: Path, args: list[str], out_path: Path) -> tuple[int, int, int]:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    cmd = [str(exe), *args, "--snap", str(out_path)]
    proc = subprocess.run(
        cmd,
        cwd=str(ROOT),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=90,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"Command failed ({proc.returncode}): {' '.join(cmd)}\n{proc.stderr[-800:]}")
    return optimize_and_verify(out_path)


def main() -> int:
    parser = argparse.ArgumentParser(description="Capture DX12 showcase and component snapshots.")
    parser.add_argument("--exe-dir", default=r"E:\cargo-target\test-quick", help="Directory with test-quick binaries")
    parser.add_argument("--only-showcase", action="store_true")
    parser.add_argument("--only-components", action="store_true")
    parser.add_argument("--slug", help="Capture only one component slug")
    parser.add_argument("--skip-existing", action="store_true")
    args = parser.parse_args()

    exe_dir = Path(args.exe_dir)
    gallery_exe = exe_dir / "antd-gallery.exe"
    pro_exe = exe_dir / "antd-pro.exe"
    if not gallery_exe.exists():
        print(f"Missing {gallery_exe}", file=sys.stderr)
        return 2
    if not args.only_components and not args.slug and not pro_exe.exists():
        print(f"Missing {pro_exe}", file=sys.stderr)
        return 2

    items = parse_catalog()
    t0 = time.time()
    captured = 0
    total_bytes = 0
    failures: list[tuple[str, str]] = []

    if not args.only_components and not args.slug:
        showcase_jobs = [
            ("overview-light.png", gallery_exe, ["--scene", "overview", "--size", "1440x900", "--scale", "1.5", "--settle", "--at", "0.25"]),
            ("overview-dark.png", gallery_exe, ["--scene", "dark", "--size", "1440x900", "--scale", "1.5", "--settle", "--at", "0.25"]),
            ("overview-mobile.png", gallery_exe, ["--scene", "overview", "--size", "480x820", "--scale", "1.5", "--settle", "--at", "0.25"]),
            ("spec-introduce.png", gallery_exe, ["--scene", "spec", "--size", "1440x900", "--scale", "1.5", "--settle", "--at", "0.25"]),
            ("pro-dashboard.png", pro_exe, ["--scene", "dashboard", "--size", "1440x900", "--scale", "1.5", "--settle", "--at", "0.25"]),
            ("pro-table.png", pro_exe, ["--scene", "table", "--size", "1440x900", "--scale", "1.5", "--settle", "--at", "0.25"]),
        ]
        for filename, exe, cli_args in showcase_jobs:
            out_path = SHOWCASE_DIR / filename
            if args.skip_existing and out_path.exists():
                continue
            try:
                sz, w, h = run_snap(exe, cli_args, out_path)
                captured += 1
                total_bytes += sz
                print(f"[showcase] {filename} -> {sz / 1024:.1f} KB ({w}x{h})", flush=True)
            except Exception as exc:
                failures.append((filename, str(exc)))
                print(f"[ERROR showcase] {filename}: {exc}", file=sys.stderr, flush=True)

    if not args.only_showcase:
        targets = [c for c in items if not args.slug or c["slug"] == args.slug]
        if args.slug and not targets:
            print(f"Unknown slug: {args.slug}", file=sys.stderr)
            return 2
        for idx, comp in enumerate(targets, 1):
            slug = comp["slug"]
            out_path = COMPONENT_DIR / f"{slug}.png"
            if args.skip_existing and out_path.exists():
                continue
            cli_args = ["--component", slug, "--size", "1280x800", "--scale", "1", "--settle", "--at", "0.25"]
            try:
                sz, w, h = run_snap(gallery_exe, cli_args, out_path)
                captured += 1
                total_bytes += sz
                print(f"[{idx:02d}/{len(targets):02d}] {slug}.png -> {sz / 1024:.1f} KB ({w}x{h})", flush=True)
            except Exception as exc:
                failures.append((slug, str(exc)))
                print(f"[ERROR {slug}] {exc}", file=sys.stderr, flush=True)

    elapsed = time.time() - t0
    print(f"\nDone in {elapsed:.1f}s: captured={captured}, total={total_bytes / (1024 * 1024):.2f} MB, failures={len(failures)}")
    if failures:
        for name, err in failures:
            print(f"  FAIL {name}: {err}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
