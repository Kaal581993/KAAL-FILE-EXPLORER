---
name: release-distribution
description: Automates cross-platform package manifests (AUR, Flathub, WinGet, Homebrew), GitHub Pages SEO/JSON-LD schema, and developer directory outreach for KaaL File Explorer.
---
# Release Distribution & Visibility Workflow

## Phase 1: Inspect & Extract Truth
1. Read `Cargo.toml`, `installer.sh`, and `scripts/benchmark.sh` to lock in the exact version string, license (`MIT OR Apache-2.0`), dependencies, and verified benchmark numbers.
2. Query live GitHub release assets and checksums using `gh release view --json assets,tagName` (if authenticated) so download URLs and SHA-256 hashes are 100% accurate.

## Phase 2: Technical SEO & Structured Data (`docs/` + `README.md`)
1. Inject `SoftwareApplication` JSON-LD structured data into the GitHub Pages `index.html` specifying `operatingSystem` (`Linux, Windows, macOS`), `applicationCategory` (`UtilitiesApplication`), `softwareVersion`, `license`, and direct `downloadUrl` links.
2. Generate or update `sitemap.xml` and `robots.txt` in the GitHub Pages root so search crawlers index release notes and benchmark tables cleanly.
3. Update `README.md` with semantic search headings (`Cross-Platform Rust + Qt 6 File Manager`, `KDE Dolphin & Double Commander Alternative`) and a concise feature/throughput comparison matrix.

## Phase 3: Official Package Registry Manifests (`packaging/`)
1. **AUR (`packaging/aur/`)**:
   - Create `PKGBUILD` + `.SRCINFO` for `kaaal-file-explorer-bin` (repacking the release `.pkg.tar.zst` or `AppImage` with `.desktop` and icon placement) and `kaaal-file-explorer` (compiling from source).
2. **Flathub (`packaging/flathub/`)**:
   - Create `io.github.kaal581993.KaalFileExplorer.yml` using the KDE/Qt6 runtime, `--filesystem=host`, `--socket=wayland`, `--socket=fallback-x11`, and a valid `io.github.kaal581993.KaalFileExplorer.metainfo.xml` with screenshots and release tags.
3. **WinGet (`packaging/winget/`)**:
   - Generate multi-file manifests (`Kaal581993.KaaLFileExplorer.yaml`, `.installer.yaml`, `.locale.en-US.yaml`) targeting the Windows `x86_64` `.zip` portable archive.
4. **Homebrew Cask (`packaging/homebrew/`)**:
   - Generate `kaaal-file-explorer.rb` formatted for `homebrew-cask` PRs (`url`, `sha256`, `livecheck`, `app`, and `zap` stanzas).

## Phase 4: Curated Directory & Community Launch Kit (`docs/OUTREACH_KIT.md`)
1. Generate ready-to-paste PR entries (respecting each repo's alphabetical/formatting rules) for `awesome-rust`, `awesome-linux`, `awesome-qt`, and `awesome-wayland`.
2. Draft technical, benchmark-first launch posts for `r/rust`, `r/linux`, and `r/kde` focusing on Greedy Low-TBW CoW copy (`0.00 MB` SSD writes) and 50,000-file load latency (`1.91s`).
