# Community Launch, Registry & Search Indexing Guide

Now that `v0.1.0` is published ([`releases/tag/v0.1.0`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v0.1.0)) and the GitHub Pages site is live ([`kaal581993.github.io/KAAL-FILE-EXPLORER`](https://kaal581993.github.io/KAAL-FILE-EXPLORER/)), this checklist orders every upstream submission accurately by eligibility rules and authentication requirements.

---

## 1. Upstream Package Registries

- **WinGet (`microsoft/winget-pkgs`)** — Eligible immediately (no star threshold):
  - Multi-file `1.12.0` manifests verified with `v0.1.0` SHA-256 are ready at `packaging/winget/manifests/k/Kaal581993/KaaLFileExplorer/0.1.0/`.
- **Arch Linux AUR (`kaaal-file-explorer-bin` & `kaaal-file-explorer-git`)** — Eligible immediately (requires AUR SSH key):
  - Ready with `.SRCINFO` in `packaging/aur/kaaal-file-explorer-bin/` and `packaging/aur/kaaal-file-explorer-git/`.
  - Push once your AUR SSH key is added to `~/.ssh/`:
    ```bash
    git clone ssh://aur@aur.archlinux.org/kaaal-file-explorer-bin.git /tmp/aur-bin
    cp packaging/aur/kaaal-file-explorer-bin/{PKGBUILD,.SRCINFO} /tmp/aur-bin/
    cd /tmp/aur-bin && git add PKGBUILD .SRCINFO && git commit -m "Initial upload v0.1.0" && git push
    ```
- **crates.io (`kaaal-file-explorer`)** — Eligible immediately (`cargo publish --dry-run` verified):
  - Run `cargo login <CRATES_IO_TOKEN>` then:
    ```bash
    cargo publish
    ```
- **Personal Homebrew Tap & Scoop Bucket** — Recommended immediately (official `Homebrew/homebrew-cask` & `ScoopInstaller/Extras` require >=75 GitHub stars):
  - Create `Kaal581993/homebrew-tap` containing `Casks/kaaal-file-explorer.rb` -> `brew install --cask kaal581993/tap/kaaal-file-explorer`
  - Create `Kaal581993/scoop-bucket` containing `bucket/kaaal-file-explorer.json` -> `scoop bucket add kaal https://github.com/Kaal581993/scoop-bucket && scoop install kaaal-file-explorer`

---

## 2. Curated Lists & Search Engine Indexing

- **Google / Bing Indexing (GitHub Pages)**:
  - Static landing page + OpenGraph + Schema.org `SoftwareApplication` JSON-LD + `sitemap.xml` are live at `https://kaal581993.github.io/KAAL-FILE-EXPLORER/`.
  - Submit `https://kaal581993.github.io/KAAL-FILE-EXPLORER/sitemap.xml` in [Google Search Console](https://search.google.com/search-console) and [Bing Webmaster Tools](https://www.bing.com/webmasters) for fast crawling.
- **Awesome Lists Status**:
  - `natpen/awesome-wayland` and `JesseTG/awesome-qt` are **archived (read-only)** on GitHub.
  - `rcalixte/awesome-wayland` restricts entries strictly to Wayland-protocol-specific tools (excluding cross-platform Qt/GTK desktop applications).
  - **`awesome-rust` (`rust-unofficial/awesome-rust`)** — Submit **after** reaching **>50 GitHub stars or >2,000 crates.io downloads** (per `CONTRIBUTING.md`):
    ```markdown
    - [Kaal581993/KAAL-FILE-EXPLORER](https://github.com/Kaal581993/KAAL-FILE-EXPLORER) [[kaaal-file-explorer](https://crates.io/crates/kaaal-file-explorer)] - Cross-platform Rust + Qt 6/QML file explorer featuring native Wayland rendering, Dolphin-inspired split view, encrypted LAN Airdrop, and All-in-One Studio.
    ```

---

## 3. Targeted Launch Posts (Ready-to-Paste)

### Hacker News (`Show HN`)
- **Title:** `Show HN: KaaL File Explorer – Native Rust + Qt 6 file manager, LAN Airdrop, and Studio (7.3 MB)`
- **URL:** `https://github.com/Kaal581993/KAAL-FILE-EXPLORER`

### `r/rust`, `r/kde`, `r/linux`, and Lobsters
- **Title (`r/rust` / Lobsters):** `KaaL File Explorer v0.1.0 — 7.3 MB Rust + Qt 6/QML file manager, LAN Airdrop & All-in-One Studio (~0.25% idle CPU, 50k files in 2.6s)`
- **Title (`r/kde` / `r/linux`):** `KaaL File Explorer v0.1.0 — Wayland-native Rust + Qt 6 explorer with Dolphin Split View, SHA-256 Inspector, Cache Cleaner & All-in-One Studio`
- Key metrics from `./scripts/benchmark.sh` on KDE Plasma Wayland (`Intel Core i7-10510U`):
  - `7.3 MB` stripped LTO binary (`0.25%` idle CPU; `StudioWindow.qml` + `QtMultimedia`/FFmpeg/`QtQuick.Pdf` lazy-loaded behind a QML `Loader`).
  - `1,507 ms` cold Home load vs KDE Dolphin `2,013 ms`.
  - `2,612 ms` load+settle for `50,000` files vs KDE Dolphin `2,621 ms`.
  - Prebuilt binaries live for Linux (`.AppImage`, `.deb`, `.tar.gz`), Windows (`.zip`), and macOS (`.dmg`).
