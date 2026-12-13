# Community Launch, Registry & Search Indexing Guide

Now that `v2.2.0` is published ([`releases/tag/v2.2.0`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.2.0)) and the GitHub Pages site is live ([`kaal581993.github.io/KAAL-FILE-EXPLORER`](https://kaal581993.github.io/KAAL-FILE-EXPLORER/)), this tracks every live & pending distribution channel.

---

## 1. Live Package Repositories & Active Pull Requests

- **Arch Linux Pacman Repository (Live)**: [`Kaal581993/arch-repo`](https://github.com/Kaal581993/arch-repo) (`kaaal-file-explorer-2.2.0-1-x86_64.pkg.tar.zst`)
  ```bash
  # Direct one-shot install:
  curl -fsSLO https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.2.0/kaaal-file-explorer-2.2.0-1-x86_64.pkg.tar.zst && sudo pacman -U ./kaaal-file-explorer-2.2.0-1-x86_64.pkg.tar.zst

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
- **Title:** `Show HN: KaaL File Explorer v2.2 – Rust + Qt 6 file manager, Greedy Zero-TBW CoW I/O, NTFS recovery & Studio`
- **URL:** `https://github.com/Kaal581993/KAAL-FILE-EXPLORER`

### `r/rust`, `r/kde`, `r/linux`, and Lobsters
- **Title (`r/rust` / Lobsters):** `KaaL File Explorer v2.2.0 — Rust + Qt 6/QML file manager with Greedy Zero-TBW CoW copy (1.3 GB/s), solid .tar.zst (1.7 GB/s), NTFS recovery, GitHub ops & Studio`
- **Title (`r/kde` / `r/linux`):** `KaaL File Explorer v2.2.0 — Wayland-native Rust + Qt 6 explorer loading 50k files in 1.91s, CoW zero-TBW copy, Dolphin Split View, NTFS recovery, KDE color editor & Studio`
- Key highlights:
  - Greedy Low-TBW I/O (`--bench-io`): Zero-write Same-FS `FICLONE` CoW copy (`87 ms`, `1,311.9 MB/s`), Identical-Sync fingerprint skip (`66 ms`, `100% TBW saved`), sparse zero-hole punching (`64 ms`, `1,783.3 MB/s`), parallel solid `.tar.zst` (`29 ms`, `1,728.7 MB/s`, `3.6%` ratio, `96.4%` fewer writes), entropy-adaptive `.zip` (`62 ms`), and bounded $O(K)$ min-heap large-file scanner (`< 1 ms`).
  - Hardware & GitHub: Mounted/unmounted HDD/NVMe/USB/SD detection, `ntfsfix -d` recovery + `scripts/drive-health-recover.sh`, and Auto GitHub Sign-In + Git/Releases/Gists integration.
  - Wayland Performance (`./scripts/benchmark.sh`): `50,000` files loaded & settled in **`1,909 ms`** (faster than Dolphin's `2,010 ms`), lazy-loaded `StudioWindow.qml`.
  - Prebuilt binaries live for Linux (`.AppImage`, Arch `.pkg.tar.zst` + `[kaal]` pacman repo, `.deb`, `.tar.gz`), Windows (`.zip`, Scoop), and macOS (`.dmg`, Homebrew tap).
