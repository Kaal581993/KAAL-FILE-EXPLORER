# Community Launch, Registry & Search Indexing Guide

Now that `v0.1.0` is published ([`releases/tag/v0.1.0`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v0.1.0)) and the GitHub Pages site is live ([`kaal581993.github.io/KAAL-FILE-EXPLORER`](https://kaal581993.github.io/KAAL-FILE-EXPLORER/)), this tracks every live & pending distribution channel.

---

## 1. Live Package Repositories & Active Pull Requests

- **Homebrew Tap (Live)**: `Kaal581993/homebrew-tap`
  ```bash
  brew install --cask kaal581993/tap/kaaal-file-explorer
  ```
- **Scoop Bucket (Live)**: `Kaal581993/scoop-bucket`
  ```powershell
  scoop bucket add kaal https://github.com/Kaal581993/scoop-bucket
  scoop install kaaal-file-explorer
  ```
- **WinGet (`microsoft/winget-pkgs`)**: PR submitted — [`microsoft/winget-pkgs#503872`](https://github.com/microsoft/winget-pkgs/pull/503872) (`Kaal581993.KaaLFileExplorer` v0.1.0).
- **AppImageHub (`AppImage/appimage.github.io`)**: PR submitted — [`AppImage/appimage.github.io#13447`](https://github.com/AppImage/appimage.github.io/pull/13447).
- **Awesome Qt/QML (`mikalv/awesome-qt-qml`)**: PR submitted — [`mikalv/awesome-qt-qml#81`](https://github.com/mikalv/awesome-qt-qml/pull/81) (replaces archived `JesseTG/awesome-qt`).

---

## 2. Remaining Registries Requiring Local Tokens/Keys

- **crates.io (`kaaal-file-explorer`)** — `cargo publish --dry-run` verified cleanly (108 files):
  ```bash
  cargo login <CRATES_IO_TOKEN>
  cargo publish
  ```
- **Arch Linux AUR (`kaaal-file-explorer-bin` & `kaaal-file-explorer-git`)** — Ready with `.SRCINFO` in `packaging/aur/`:
  ```bash
  git clone ssh://aur@aur.archlinux.org/kaaal-file-explorer-bin.git /tmp/aur-bin
  cp packaging/aur/kaaal-file-explorer-bin/{PKGBUILD,.SRCINFO} /tmp/aur-bin/
  cd /tmp/aur-bin && git add PKGBUILD .SRCINFO && git commit -m "Initial upload v0.1.0" && git push
  ```

---

## 3. Search Engine Indexing & Awesome Lists Notes

- **Google / Bing Indexing (GitHub Pages)**:
  - Submit `https://kaal581993.github.io/KAAL-FILE-EXPLORER/sitemap.xml` in [Google Search Console](https://search.google.com/search-console) and [Bing Webmaster Tools](https://www.bing.com/webmasters).
- **Archived / Scope-Restricted Lists**:
  - `natpen/awesome-wayland` and `JesseTG/awesome-qt` are **archived (read-only)** on GitHub.
  - `rcalixte/awesome-wayland` restricts entries strictly to Wayland-protocol-specific tools (excluding cross-platform Qt/GTK apps).
  - **`awesome-rust` (`rust-unofficial/awesome-rust`)** accepts PRs once the project passes **50 GitHub stars or 2,000 crates.io downloads**.

---

## 4. Targeted Launch Posts (Ready-to-Paste)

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
  - Prebuilt binaries live for Linux (`.AppImage`, `.deb`, `.tar.gz`), Windows (`.zip`), and macOS (`.dmg`), plus `brew install --cask kaal581993/tap/kaaal-file-explorer` and `scoop install kaaal-file-explorer`.
