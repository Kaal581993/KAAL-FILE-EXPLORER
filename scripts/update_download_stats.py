#!/usr/bin/env python3
"""Sync live GitHub Releases download counts into docs/download-stats.json and README.md."""

from __future__ import annotations

import datetime as dt
import json
import os
import re
import subprocess
import urllib.request
from pathlib import Path

REPO = os.environ.get("GITHUB_REPOSITORY", "Kaal581993/KAAL-FILE-EXPLORER")
ROOT = Path(__file__).resolve().parent.parent
README_PATH = ROOT / "README.md"
STATS_JSON_PATH = ROOT / "docs" / "download-stats.json"

START_MARKER = "<!-- DOWNLOAD_COUNTER_START -->"
END_MARKER = "<!-- DOWNLOAD_COUNTER_END -->"

PLATFORM_LABELS = [
    (".pkg.tar.zst", "Arch Linux / Garuda / Manjaro"),
    (".AppImage", "Linux (x86_64 AppImage)"),
    ("_amd64.deb", "Ubuntu / Debian (.deb)"),
    ("-linux-x86_64.tar.gz", "Linux (Portable .tar.gz)"),
    ("-windows-x86_64.zip", "Windows (x86_64 Portable .zip)"),
    ("-macos-arm64.dmg", "macOS (Apple Silicon .dmg)"),
    ("SHA256SUMS.txt", "Checksums (SHA-256)"),
]


def label_for_asset(name: str) -> str:
    for suffix, label in PLATFORM_LABELS:
        if name.endswith(suffix):
            return label
    return "Release Asset"


def fetch_releases() -> list[dict]:
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    url = f"https://api.github.com/repos/{REPO}/releases?per_page=100"
    req = urllib.request.Request(
        url,
        headers={
            "Accept": "application/vnd.github+json",
            "User-Agent": "kaaal-download-counter/1.0",
            **({"Authorization": f"Bearer {token}"} if token else {}),
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            return json.loads(resp.read().decode("utf-8"))
    except Exception:
        out = subprocess.check_output(
            ["gh", "api", f"repos/{REPO}/releases?per_page=100"], text=True
        )
        return json.loads(out)


def build_stats(releases: list[dict]) -> dict:
    stable = [r for r in releases if not r.get("draft") and not r.get("prerelease")]
    latest = stable[0] if stable else (releases[0] if releases else {})
    latest_tag = latest.get("tag_name", "v0.0.0")
    latest_assets = []
    latest_total = 0
    for asset in latest.get("assets", []):
        cnt = int(asset.get("download_count", 0))
        latest_total += cnt
        latest_assets.append(
            {
                "name": asset["name"],
                "platform": label_for_asset(asset["name"]),
                "downloads": cnt,
                "url": asset["browser_download_url"],
                "size": int(asset.get("size", 0)),
            }
        )

    grand_total = sum(
        int(a.get("download_count", 0))
        for r in releases
        if not r.get("draft")
        for a in r.get("assets", [])
    )

    return {
        "repository": REPO,
        "latest_tag": latest_tag,
        "latest_published_at": latest.get("published_at", ""),
        "latest_release_downloads": latest_total,
        "total_downloads": grand_total,
        "release_count": len(stable),
        "updated_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "latest_assets": latest_assets,
    }


def render_markdown_block(stats: dict) -> str:
    tag = stats["latest_tag"]
    latest_total = stats["latest_release_downloads"]
    grand_total = stats["total_downloads"]
    updated = stats["updated_at"]

    lines = [
        START_MARKER,
        f"### Live Download Counter (`{tag}` & All Releases)",
        "",
        f"![Latest Release ({tag}) Downloads](https://img.shields.io/github/downloads/{REPO}/{tag}/total?style=flat-square&color=38bdf8&label=Latest%20%28{tag}%29%20Downloads) "
        f"![Total Downloads](https://img.shields.io/github/downloads/{REPO}/total?style=flat-square&color=10b981&label=Total%20Downloads) "
        f"![Synced Latest Count](https://img.shields.io/badge/Synced%20{tag}-{latest_total}%20downloads-818cf8?style=flat-square) "
        f"![Synced All-Time Count](https://img.shields.io/badge/All--Time-{grand_total}%20downloads-0e8a7d?style=flat-square)",
        "",
        f"| Platform | Artifact (`{tag}`) | Live Badge | Synced Count |",
        "|---|---|---|---|",
    ]

    for a in stats["latest_assets"]:
        name = a["name"]
        badge_url = (
            f"https://img.shields.io/github/downloads/{REPO}/{tag}/{name}"
            f"?style=flat-square&color=38bdf8&label=dl"
        )
        lines.append(
            f"| **{a['platform']}** | [`{name}`]({a['url']}) | ![{name}]({badge_url}) | **{a['downloads']}** |"
        )

    lines.extend(
        [
            "",
            f"> **Auto-updated counter:** Latest `{tag}` total: **`{latest_total}`** • All releases total: **`{grand_total}`** • Last synced: `{updated}` (GitHub API increments immediately on every asset download; Shields.io badges update live and [`.github/workflows/update-download-counter.yml`](.github/workflows/update-download-counter.yml) syncs this table hourly).",
            END_MARKER,
        ]
    )
    return "\n".join(lines)


def update_readme(stats: dict) -> bool:
    if not README_PATH.exists():
        return False
    original = README_PATH.read_text(encoding="utf-8")
    block = render_markdown_block(stats)
    if START_MARKER in original and END_MARKER in original:
        pattern = re.compile(
            re.escape(START_MARKER) + r".*?" + re.escape(END_MARKER),
            flags=re.DOTALL,
        )
        updated = pattern.sub(block, original, count=1)
    else:
        updated = original
    if updated != original:
        README_PATH.write_text(updated, encoding="utf-8")
        return True
    return False


def main() -> None:
    releases = fetch_releases()
    stats = build_stats(releases)
    STATS_JSON_PATH.parent.mkdir(parents=True, exist_ok=True)
    new_json = json.dumps(stats, indent=2) + "\n"
    changed_json = (
        not STATS_JSON_PATH.exists()
        or json.loads(STATS_JSON_PATH.read_text(encoding="utf-8")).get("total_downloads")
        != stats["total_downloads"]
        or json.loads(STATS_JSON_PATH.read_text(encoding="utf-8")).get(
            "latest_release_downloads"
        )
        != stats["latest_release_downloads"]
        or json.loads(STATS_JSON_PATH.read_text(encoding="utf-8")).get("latest_tag")
        != stats["latest_tag"]
    )
    if changed_json:
        STATS_JSON_PATH.write_text(new_json, encoding="utf-8")
    changed_readme = update_readme(stats)
    print(
        f"Stats synced: latest={stats['latest_tag']} ({stats['latest_release_downloads']}), "
        f"total={stats['total_downloads']}, json_changed={changed_json}, readme_changed={changed_readme}"
    )


if __name__ == "__main__":
    main()
