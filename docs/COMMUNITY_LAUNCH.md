# Community Launch, Registry & Search Indexing Guide

Now that `v2.1.0` is published ([`releases/tag/v2.1.0`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.1.0)) and the GitHub Pages site is live ([`kaal581993.github.io/KAAL-FILE-EXPLORER`](https://kaal581993.github.io/KAAL-FILE-EXPLORER/)), this tracks every live & pending distribution channel.

---

## 1. Live Package Repositories & Active Pull Requests

- **Arch Linux Pacman Repository (Live)**: [`Kaal581993/arch-repo`](https://github.com/Kaal581993/arch-repo) (`kaaal-file-explorer-2.1.0-1-x86_64.pkg.tar.zst`)
  ```bash
  # Direct one-shot install:
  curl -fsSLO https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/kaaal-file-explorer-2.1.0-1-x86_64.pkg.tar.zst && sudo pacman -U ./kaaal-file-explorer-2.1.0-1-x86_64.pkg.tar.zst

  # Or subscribe to [kaal] in /etc/pacman.conf:
  printf '\n[kaal]\nSigLevel = Optional TrustAll\nServer = https://kaal581993.github.io/arch-repo/$arch\n' | sudo tee -a /etc/pacman.conf
  sudo pacman -Syu kaaal-file-explorer
  ```
- **AppImageHub (Merged)**: [`AppImage/appimage.github.io#13447`](https://github.com/AppImage/appimage.github.io/pull/13447) — Live in AppImageHub catalog.
- **Homebrew Tap (Live)**: [`Kaal581993/homebrew-tap`](https://github.com/Kaal581993/homebrew-tap)
  ```bash
  brew install --cask kaal581993/tap/kaaal-file-explorer
  ```
- **Scoop Bucket (Live)**: [`Kaal581993/scoop-bucket`](https://github.com/Kaal581993/scoop-bucket)
  ```powershell
  scoop bucket add kaal https://github.com/Kaal581993/scoop-bucket
  scoop install kaaal-file-explorer
  ```
- **WinGet (`microsoft/winget-pkgs`)**: PR [`microsoft/winget-pkgs#503872`](https://github.com/microsoft/winget-pkgs/pull/503872) — All 11 Azure Pipeline + CLA checks passed (`Validation-Completed`), awaiting maintainer merge.
- **Awesome Qt/QML (`mikalv/awesome-qt-qml`)**: PR [`mikalv/awesome-qt-qml#81`](https://github.com/mikalv/awesome-qt-qml/pull/81) open (replaces archived `JesseTG/awesome-qt`).

---

## 2. Remaining Registries Requiring External Accounts

- **crates.io (`kaaal-file-explorer`)**: Verify your email at [crates.io/settings/profile](https://crates.io/settings/profile) then run:
  ```bash
  cargo publish
  ```
- **Arch Linux AUR (`kaaal-file-explorer-bin` & `kaaal-file-explorer-git`)**: Wait for `aur.archlinux.org/register` to reopen from the upstream signup freeze, then push `packaging/aur/kaaal-file-explorer-{bin,git}/{PKGBUILD,.SRCINFO}` (`[kaal]` pacman repo already serves Arch/Garuda/CachyOS/Manjaro users immediately).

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
- **Title:** `Show HN: KaaL File Explorer v2.0 – Rust + Qt 6 file manager, NTFS/USB recovery, KDE themes, LAN Airdrop & Studio`
- **URL:** `https://github.com/Kaal581993/KAAL-FILE-EXPLORER`

### `r/rust`, `r/kde`, `r/linux`, and Lobsters
- **Title (`r/rust` / Lobsters):** `KaaL File Explorer v2.1.0 — Rust + Qt 6/QML file manager with HDD/USB/SD & NTFS recovery, 5-star ratings, KDE themes/plugins, LAN Airdrop & All-in-One Studio`
- **Title (`r/kde` / `r/linux`):** `KaaL File Explorer v2.1.0 — Wayland-native Rust + Qt 6 explorer with Dolphin Split View & Service Menus, NTFS recovery, KDE color editor, expandable ribbon & All-in-One Studio`
- Key highlights:
  - Drives & Storage: Detects mounted + unmounted HDD/NVMe/USB/SD drives, fixes dirty NTFS volumes (`ntfsfix`), plus bundled diagnostic/recovery script (`scripts/drive-health-recover.sh`).
  - Productivity & Customization: Multi-select checkboxes, 5-star ratings, item counts + Created/Modified/Edited details, KDE `.colors` + custom folder color editor, Dolphin-style dual-pane toolbar builder, expandable command ribbon, and KDE Store OCS plugin browser.
  - Performance (`./scripts/benchmark.sh` on KDE Plasma Wayland): `~0.25%` idle CPU, `1,507 ms` cold Home load, `2,612 ms` load+settle for `50,000` files, lazy-loaded `StudioWindow.qml`.
  - Prebuilt binaries live for Linux (`.AppImage`, Arch `.pkg.tar.zst` + `[kaal]` pacman repo, `.deb`, `.tar.gz`), Windows (`.zip`, Scoop), and macOS (`.dmg`, Homebrew tap).
