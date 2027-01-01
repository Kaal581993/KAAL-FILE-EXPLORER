# KaaL File Explorer

[![Release v2.5.0](https://img.shields.io/github/v/release/Kaal581993/KAAL-FILE-EXPLORER?style=flat-square&color=38bdf8)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/latest)
[![Latest Release Downloads](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/latest/total?style=flat-square&color=0ea5e9&label=Latest%20Downloads)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/latest)
[![Total Downloads](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/total?style=flat-square&color=10b981&label=Total%20Downloads)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/Kaal581993/KAAL-FILE-EXPLORER/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/actions/workflows/ci.yml)
[![Release Builds](https://img.shields.io/github/actions/workflow/status/Kaal581993/KAAL-FILE-EXPLORER/release.yml?style=flat-square&label=Release%20Builds)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/actions/workflows/release.yml)
[![Platforms](https://img.shields.io/badge/platform-Linux%20Wayland%20%7C%20Windows%20%7C%20macOS-818cf8?style=flat-square)](#prebuilt-downloads--package-registries)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-34d399?style=flat-square)](LICENSE)

## Cross-Platform Rust + Qt 6 File Manager (KDE Dolphin & Double Commander Alternative)

**Universal Cross-Platform File Explorer, System Utility Suite & All-in-One Media/Document Studio** — built in Rust and Qt 6 / QML with native Wayland rendering, a **Greedy Low-TBW High-Throughput I/O Engine** (CoW reflink copy, solid multi-threaded `.tar.zst`, entropy-adaptive `.zip`, sparse hole punching), standard keyboard controls with Preferences **Key Bindings Configurator**, SHA-256-verified **Auto-Updater & Background Daemon**, **Audio/Video Noise Cancellation** (`afftdn`/`anlmdn`/Hybrid), **Audacity-grade Audio Studio**, **Nonlinear Video Editor**, **OBS Studio Capture & Audio Mixer**, KDE Dolphin productivity panels, NTFS/USB/SD mount & recovery manager, auto GitHub sign-in & Git operations, and encrypted LAN Airdrop sharing for **Linux, macOS, and Windows**.

> **Project Website:** [kaal581993.github.io/KAAL-FILE-EXPLORER](https://kaal581993.github.io/KAAL-FILE-EXPLORER/) • **Latest Release:** [`v2.5.0`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.5.0) (Arch `.pkg.tar.zst`, AppImage, `.deb`, `.tar.gz`, Windows `.zip`, macOS `.dmg`)

![KaaL File Explorer Launcher Icon](data/icons/hicolor/scalable/apps/kaaal-file-explorer.svg)

---

## What's New in v2.5.0 & v2.x Highlights

### v2.5.0 — Zero-Shader Booster Command Palette (`Ctrl+K`)
- **Instant Smart Search & Filter DSL**: Zero-LLM Rust predicate compiler supporting `"pdf >10mb"`, `"rust modified:today"`, `"empty folders"`, `"dup"`, `"cache"`, `"org date"`, and `>` quick commands.
- **3-Stage XXH3 Duplicate & Heavy Cache Scanner**: `ignore` + `xxhash-rust` (`size -> 4KB partial XXH3 -> full streaming XXH3`) on bounded threads with instant lock-free `CancelToken` abort and zero double-counting of nested `node_modules` / `target` / `.cache`.
- **Safe Batch Rename & Auto-Organize Preview**: Conflict-checked preview grouped by extension, `YYYY-MM` date, or compiled `regex::Regex` rules exposed via `SimpleListModel` (`QAbstractListModel`) with one-click Undo.
- **Zero-Shader Flat QML UI**: Pure flat `Rectangle`s, 90 ms opacity transition, virtualized `ListView`, and polling timer active **only** while scanning (`0%` idle CPU when closed/idle).

### v2.4.0 — Explorer Studio: Noise Cancellation, Audacity Audio, Video Editor & OBS Capture
- **Audio & Video Noise Cancellation**: Spectral FFT (`afftdn`), Non-Local Means (`anlmdn`), and Hybrid denoise presets for both audio tracks and video streams.
- **Audacity-Grade Audio Studio & Nonlinear Video Editor**: Waveform/effect chain controls, timeline editing, FFmpeg storyboard filmstrip, trim/rotate/mute/export, and wrapped dialogs that stay cleanly within viewport bounds.
- **OBS-Style Capture & Mixer**: Scene switching, screen/audio capture controls, and multi-source mixer directly inside Explorer Studio.

### v2.3.0 — Full Keyboard Controls, Key Bindings Configurator & Auto-Updater
- **Standard Keyboard Navigation**: `Backspace`/history navigation, arrow-key movement, `Shift+Arrow` multi-selection, type-ahead/shortcuts, and full customization in Preferences (**Key Bindings Configurator**).
- **SHA-256 Auto-Updater & Background Daemon**: Checks stable GitHub Releases on your configured schedule (`--update-daemon`) and verifies release checksums before updating.

### v2.2.1 — Stability & Zero-Leak Fixes
- Fixed `/proc/<pid>/stat` file-descriptor leak (`1,921` → `42` FDs), QML engine shutdown drop order, and systemd unit compatibility (see [`RCA.md`](RCA.md)).

### v2.2.0 — Greedy Algorithms & Low-TBW High-Throughput Engine

- **Zero-TBW Same-FS CoW Reflink Copy (`FICLONE`) + Identical-Sync Fingerprint Skip**:
  - Same-filesystem batch copies greedily use Copy-on-Write (`FICLONE` on Btrfs/XFS/APFS) in **0.00 MB physical SSD TBW** (`87 ms` for `401 files / 114.1 MB`, **1,311.9 MB/s** effective throughput).
  - Re-copying / syncing identical files skips disk writes completely (`size + mtime + head/tail CRC32C` check) in **66 ms** (**401/401 skipped, 0.00 MB physical SSD TBW — 100% TBW saved**).
- **Zero-Fill Sparse Hole Punching & Single-Allocation `copy_file_range`**:
  - Cross-filesystem copies greedily probe buffers for zero-blocks (`0x00`) and punch sparse holes rather than flushing redundant sectors (`64 ms`, **1,783.3 MB/s** effective, **63.9 MB** sparse writes eliminated).
- **Greedy Solid Multi-Threaded `.tar.zst` + Shannon-Entropy Adaptive `.zip`**:
  - Files are greedily sorted by `(extension, size)` for maximum Lempel-Ziv dictionary reuse, then compressed with parallel `zstdmt` (`29 ms`, **1,728.7 MB/s**, **3.6% ratio**, **96.4% fewer SSD writes**) or single-pass adaptive `.zip` that skips deflate (`Stored`) on incompressible/already-compressed media headers (`62 ms`, **80 files deflate-skipped**, **10.0 MB TBW saved**).
- **Bounded Greedy Min-Heap Top-$K$ Large-File Scanner & `getdents64` Traversal**:
  - Scans massive folder trees in $O(N \log K)$ space without sorting or buffering rejected paths (**0 ms / < 1 ms** for 402 files $\ge 1$ MB), while directory listing uses `DirEntry::file_type()` + pre-cached natural sort keys to load **50,000 files in 1,909 ms** (faster than KDE Dolphin's `2,010 ms`).
- **Zero-TBW Atomic `write_if_changed` & Sidebar/Ribbon Wayland Polish**:
  - Config/metadata (`config.toml`, folder colors, ratings) hash existing disk contents first so unmodified saves write **0 bytes** to NAND flash; fixed Btrfs `MOUNTPOINTS` resolution for System Root (`/`), QML `driveModel` binding in the Sidebar, and `Flickable` toolbar strip clipping.

### Earlier v2.x Highlights
- **Auto GitHub Sign-In & Git/GitHub Suite (`--panel github`)**: Auto-detects `gh` CLI, PAT tokens, SSH keys, and `git` identity; commits, pulls (`--rebase`), pushes (+ tags), clones repos, publishes releases/Gists, and inspects Actions CI.
- **HDD / SSD / USB / SD Detection, Mount/Unmount & NTFS Recovery (`--panel drives`)**: Surfaces mounted and unmounted partitions with `udisksctl`, `ntfsfix -d` hibernation/dirty-bit recovery, and [`scripts/drive-health-recover.sh`](scripts/drive-health-recover.sh).
- **Expandable Ribbon, Multi-Toolbar Builder & KDE Theme/Plugin Studio**: Collapsible 5-tab ribbon, `24px–160px` icon resizer, Dolphin dual-pane Action Builder, 6 theme presets + hex/folder swatches, KIO/KF6 service menus, and KDE Store OCS browser.

---

## Feature & Throughput Comparison Matrix

| Capability | KaaL File Explorer (`v2.5.0`) | KDE Dolphin | Double Commander |
|---|---|---|---|
| **Core Stack** | Rust + Qt 6 / QML (Wayland-first) | C++ + Qt 6 / KF6 | Free Pascal + Qt / GTK |
| **50,000-File Cold Load** | **1,909 ms** (measured) | 2,010 ms (measured) | Varies by widget set |
| **Same-FS Copy (TBW)** | Greedy CoW `FICLONE` (**0.00 MB SSD writes**) | Standard KIO copy | Standard OS copy |
| **Adaptive Compression** | Solid `.tar.zst` + entropy-skip `.zip` | Ark integration | Built-in archive plugins |
| **Dual-Pane Split & Terminal** | Built-in (`F3`, `F11`, `Shift+F4`) | Built-in (`F3`, `F11`, `F4`) | Built-in dual-pane |
| **Key Bindings Configurator** | Preferences GUI + standard nav | Built-in | Built-in |
| **Auto-Updater (SHA-256)** | Built-in + `--update-daemon` | Distro package manager | Manual / distro |
| **All-in-One Studio** | Docs, PDF, EPUB, Image, Audio/Video Noise Cancel, OBS Capture | External apps | External apps |
| **LAN Airdrop Sharing** | Built-in mDNS + AES-256-GCM P2P | External (KDE Connect) | Not built-in |
| **Platforms** | Linux, Windows, macOS | Linux (primary), Win/macOS | Linux, Windows, macOS |

---

## Live Continuous Operational Walkthrough

### v2.5.0 — Booster Command Palette (`Ctrl+K`) & Noise Cancel / OBS Studio

![KaaL File Explorer v2.5.0 Booster & Studio Walkthrough Preview](docs/videos/booster-studio-v250-preview.webp)

> **Live Wayland Capture (`v2.5.0`):** [Watch / Download `docs/videos/booster-studio-v250.mp4`](docs/videos/booster-studio-v250.mp4)
> Showcases the zero-shader Booster Command Palette (`Ctrl+K` smart search DSL, `ignore` + `xxhash-rust` 3-stage XXH3 duplicate/cache scanner, safe auto-organize preview with Undo), Audio/Video Noise Cancellation & OBS Capture Studio (`v2.4.0`), and Preferences Key Bindings Configurator & Auto-Updater (`v2.3.0`).

### v2.2.0 — End-to-End Real-Time Wayland Capture

![KaaL File Explorer Live Workflow Preview](docs/videos/workflow-preview.webp)

> **Continuous Live Wayland Capture (1280×846 @ 30fps — no screenshot slideshows):** [Watch / Download `docs/videos/workflow.mp4`](docs/videos/workflow.mp4)
> Demonstrates live command ribbon expansion & icon scaling, multi-select checkboxes (`Ctrl+A`), right-click Greedy lossless compression (`0 ms` / TBW savings toast), 3-pane Dolphin Split View + SHA-256 Inspector + Embedded Terminal, Drives & NTFS Recovery script execution, live Theme switching, and LAN Airdrop peer discovery.

---

## Performance Benchmarks (`v2.2.0`)

Measured live on `Garuda Linux` (`Linux 7.3.6-zen1-2-zen`, `Intel Core i7-10510U @ 1.80GHz`, 8 threads, KDE Plasma Wayland `wayland-1`) using [`scripts/benchmark.sh`](scripts/benchmark.sh) and `kaaal-file-explorer --bench-io`:

### 1. Greedy High-Volume Copy, Lossless Compression & Low-TBW Engine (`--bench-io`)

| Workload (`401 files`, `114.1 MB` / `50.1 MB` mixed corpus) | Elapsed | Throughput / Ratio | Physical SSD Writes / TBW Impact |
|---|---|---|---|
| **1. Same-FS CoW Reflink Batch Copy** (`FICLONE`) | **87 ms** | **1,311.9 MB/s** | **0.00 MB TBW** (401 zero-write reflinks) |
| **2. Greedy Identical-Sync Re-Run** | **66 ms** | `401 / 401` skipped | **0.00 MB TBW (100% TBW saved)** |
| **3. Cross-FS Greedy Copy + Sparse Zero Skip** | **64 ms** | **1,783.3 MB/s** | **50.2 MB** written (**63.9 MB** sparse zeros skipped) |
| **4. Greedy Adaptive `.zip`** (entropy-skip deflate) | **62 ms** | `50.1 MB -> 40.1 MB` (`80.0%`) | **80** media files deflate-skipped (**10.0 MB** TBW saved) |
| **5. Greedy Solid `.tar.zst`** (multi-threaded) | **29 ms** | **1,728.7 MB/s** (`3.6%` ratio) | `50.1 MB -> 1.8 MB` (**96.4% fewer writes**) |
| **6. Greedy Min-Heap Top-$K$ Scan** (`402 files`) | **0 ms** (`< 1 ms`) | Top-5 $\ge 1$ MB | Bounded $O(K)$ heap (largest: `64.0 MB`) |

### 2. GUI Cold Launch, 50,000-File Directory Load & Footprint (`./scripts/benchmark.sh`)

| Configuration / Target | QML Ready | Cold Load + Settle | Idle RSS RAM |
|---|---|---|---|
| **KaaL Explorer** (Home, `--no-sharing`, Lazy Studio) | **1,308 ms** | 2,312 ms | 277.0 MB |
| **KaaL Explorer** (Home + LAN Airdrop mDNS/TLS) | **1,005 ms** | **1,807 ms** | 240.2 MB |
| **KaaL Explorer** (**50,000 files** directory) | **1,206 ms** | **1,909 ms** | 309.2 MB |
| KDE Dolphin (Home, C++ native baseline) | n/a | 1,910 ms | 109.2 MB |
| KDE Dolphin (**50,000 files** directory) | n/a | 2,010 ms | 160.8 MB |

> Reproduce both suites on your own machine:
> ```bash
> ./scripts/benchmark.sh && ./target/release/kaaal-file-explorer --bench-io
> ```

---

## Operational Screenshots (`v2.5.0`, `v2.4.0`, `v2.3.0` & `v2.2.0`)

### New in `v2.5.0` / `v2.4.0` / `v2.3.0` Screenshots

| Feature | Screenshot | Highlights |
|---|---|---|
| **v2.5.0 — Booster Smart Search (`Ctrl+K`)** | ![Booster Command Palette Smart Search](docs/screenshots/booster-search.png) | *Zero-shader flat QML palette with zero-LLM Rust filter DSL (`"pdf >10mb"`, `"rust modified:today"`, `"empty folders"`, `>` commands).* |
| **v2.5.0 — XXH3 Duplicates & Caches** | ![Booster Duplicates and Caches Scanner](docs/screenshots/booster-duplicates-caches.png) | *`ignore` + `xxhash-rust` 3-stage XXH3 duplicate detection and deduplicated nested cache scan (`node_modules` / `target` / `.cache`) with lock-free abort.* |
| **v2.5.0 — Safe Auto-Organize & Batch Rename** | ![Booster Auto-Organize Preview](docs/screenshots/booster-organize.png) | *Conflict-checked rename/organize preview grouped by extension, `YYYY-MM` date, or regex with one-click Undo.* |
| **v2.4.0 — Noise Cancel & OBS Capture Studio** | ![Studio Noise Cancellation and OBS Capture](docs/screenshots/studio-noise-cancel-obs.png) | *FFT (`afftdn`), Non-Local Means (`anlmdn`), and Hybrid audio/video noise cancellation paired with Audacity-grade DSP and OBS-style capture & mixer.* |
| **v2.3.0 — Key Bindings & Auto-Updater** | ![Preferences Key Bindings and Auto-Updater](docs/screenshots/preferences-keybindings-updater.png) | *Preferences Key Bindings Configurator for standard keyboard navigation and SHA-256-verified GitHub Releases auto-updater (`--update-daemon`).* |

### Core Explorer, Dolphin Suite, Drives, GitHub & Customization

| Main Workspace, Expandable Ribbon & Drives Sidebar | Dolphin Dual-Pane Split View, Inspector & Embedded Terminal |
|---|---|
| ![Main Window](docs/screenshots/main-window.png) | ![Split View, Inspector & Terminal](docs/screenshots/split-inspector-terminal.png) |
| *5-tab Command Ribbon, live `Btrfs`/`NTFS` partition sizes in Sidebar, card timestamps/ratings, and zoom slider.* | *Synchronized Dual-Pane Split View (`F3`), Metadata/SHA-256 Inspector (`F11`), and Embedded Terminal (`Shift+F4`).* |

| Drives, USB/SD & NTFS Auto-Recovery Manager | Auto GitHub Sign-In & Git Operations Suite |
|---|---|
| ![Drives & NTFS Manager](docs/screenshots/drives-manager.png) | ![GitHub Integration](docs/screenshots/github-manager.png) |
| *Mounted/unmounted partition detection, dirty NTFS recovery (`ntfsfix -d`), and live diagnostic console.* | *Auto-detected `@Kaal581993` auth, staged/unstaged Git ops, clone, releases, CI runs, issues & Gists.* |

| KDE Themes & Folder Color Editor | Multi-Toolbar Builder & Profile Installer |
|---|---|
| ![Theme & Color Editor](docs/screenshots/theme-editor.png) | ![Toolbar Configurator](docs/screenshots/toolbar-config.png) |
| *Live palette switching, KDE `.colors` scheme support, custom hex colors, and 5-star folder tint swatches.* | *Dolphin-style Available ↔ Current dual-pane action editor and switchable/exportable toolbar profiles.* |

| Download Services & KDE Store Plugins | Encrypted LAN File Sharing (Airdrop) |
|---|---|
| ![Download Services](docs/screenshots/download-services.png) | ![Sharing Panel](docs/screenshots/sharing-panel.png) |
| *KDE Store (`api.kde-look.org`) OCS package search and curated toolbar/service bundles.* | *mDNS (`_kaal._tcp`) LAN peer discovery and AES-256-GCM encrypted P2P transfers.* |

### System Maintenance & Search

| Recursive File & Content Search | Cache & Temp Cleaner |
|---|---|
| ![File Search](docs/screenshots/file-search.png) | ![Cache Cleaner](docs/screenshots/cache-cleaner.png) |
| *Instant filename + UTF-8 content search (`"greedy"` inside `src/`) with type filters.* | *Scans user/system caches and previews exact sizes before reviewable confirmation.* |

| Greedy Min-Heap Large Files Scanner | Cross-OS Unused App Uninstaller & Preferences |
|---|---|
| ![Large Files Scanner](docs/screenshots/large-files.png) | ![Unused App Uninstaller](docs/screenshots/app-uninstaller.png) |
| *Zero-sort $O(N \log K)$ top-$K$ discovery of heavy files above configurable MB threshold.* | *Detects orphaned `pacman`, Flatpak, `.deb`, macOS `.app`, & Windows `winget` entries.* |

| Multi-Tab Preferences (`Ctrl+,`) | |
|---|---|
| ![Preferences Pane](docs/screenshots/preferences.png) | |
| *Configure System/Light/Dark/HC themes, KDE `.colors`, KIO/KF6 Context Services, Card details & Trash safety.* | |

### All-in-One Studio (`xlsx`/`docx`/`pptx`/`epub`/`pdf`/`md`/Krita Image/Video)

| Spreadsheet Studio (`.xlsx`/`.xls`/`.ods`/`.csv`/`.tsv`) | Document Writer (`.docx`/`.doc`/`.odt`/`.rtf`) |
|---|---|
| ![Spreadsheet Studio](docs/screenshots/studio-spreadsheet.png) | ![Document Writer](docs/screenshots/studio-document.png) |
| *Multi-sheet editable grid with Add Row / Add Column and native OOXML/ODS/CSV export.* | *Native DOCX & ODT parser/writer (with LibreOffice `.doc` bridge), word counter, and reader mode.* |

| Presentation Deck Editor (`.pptx`/`.ppt`/`.odp`) | EPUB E-Book Reader & Editor (`.epub`) |
|---|---|
| ![Presentation Studio](docs/screenshots/studio-presentation.png) | ![EPUB Studio](docs/screenshots/studio-epub.png) |
| *Slide navigator, inline title & body editing, slide creation, and PPTX/ODP archive serialization.* | *Chapter spine browser, formatted HTML reader, and raw text chapter editing saved back to `.epub`.* |

| PDF Viewer & Text Extractor (`.pdf`) | Markdown Live Split Preview (`.md`/`.txt`/Code) |
|---|---|
| ![PDF Studio](docs/screenshots/studio-pdf.png) | ![Markdown Studio](docs/screenshots/studio-markdown.png) |
| *Rendered PDF page view (`QtQuick.Pdf`) paired with copyable `pdftotext` extraction side-panel.* | *Live HTML preview rendered alongside a syntax-clean code/markdown editor.* |

| Krita-Style Image Viewer & Layered Editor | Video Player & FFmpeg Editor |
|---|---|
| ![Krita Image Studio](docs/screenshots/studio-krita-image.png) | ![Video Studio](docs/screenshots/studio-video.png) |
| *Brush/Eraser/Highlighter tools, opacity/color swatches, Brightness/Contrast/Blur, rotate/flip & composite PNG export.* | *Qt6 Multimedia playback, FFmpeg clickable 6-frame storyboard filmstrip, In/Out trim, rotate, mute & snapshot PNG.* |

---

## Prebuilt Downloads & Package Registries

Automated multi-OS artifacts are published at [`v2.5.0`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.5.0) via [`.github/workflows/release.yml`](.github/workflows/release.yml):

<!-- DOWNLOAD_COUNTER_START -->
### Live Download Counter (`v2.5.0` & All Releases)

![Latest Release (v2.5.0) Downloads](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/v2.5.0/total?style=flat-square&color=38bdf8&label=Latest%20%28v2.5.0%29%20Downloads) ![Total Downloads](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/total?style=flat-square&color=10b981&label=Total%20Downloads) ![Synced Latest Count](https://img.shields.io/badge/Synced%20v2.5.0-43%20downloads-818cf8?style=flat-square) ![Synced All-Time Count](https://img.shields.io/badge/All--Time-220%20downloads-0e8a7d?style=flat-square)

| Platform | Artifact (`v2.5.0`) | Live Badge | Synced Count |
|---|---|---|---|
| **Arch Linux / Garuda / Manjaro** | [`kaaal-file-explorer-2.5.0-1-x86_64.pkg.tar.zst`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.5.0/kaaal-file-explorer-2.5.0-1-x86_64.pkg.tar.zst) | ![kaaal-file-explorer-2.5.0-1-x86_64.pkg.tar.zst](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/v2.5.0/kaaal-file-explorer-2.5.0-1-x86_64.pkg.tar.zst?style=flat-square&color=38bdf8&label=dl) | **3** |
| **Linux (Portable .tar.gz)** | [`kaaal-file-explorer-2.5.0-linux-x86_64.tar.gz`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.5.0/kaaal-file-explorer-2.5.0-linux-x86_64.tar.gz) | ![kaaal-file-explorer-2.5.0-linux-x86_64.tar.gz](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/v2.5.0/kaaal-file-explorer-2.5.0-linux-x86_64.tar.gz?style=flat-square&color=38bdf8&label=dl) | **5** |
| **macOS (Apple Silicon .dmg)** | [`kaaal-file-explorer-2.5.0-macos-arm64.dmg`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.5.0/kaaal-file-explorer-2.5.0-macos-arm64.dmg) | ![kaaal-file-explorer-2.5.0-macos-arm64.dmg](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/v2.5.0/kaaal-file-explorer-2.5.0-macos-arm64.dmg?style=flat-square&color=38bdf8&label=dl) | **3** |
| **Windows (x86_64 Portable .zip)** | [`kaaal-file-explorer-2.5.0-windows-x86_64.zip`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.5.0/kaaal-file-explorer-2.5.0-windows-x86_64.zip) | ![kaaal-file-explorer-2.5.0-windows-x86_64.zip](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/v2.5.0/kaaal-file-explorer-2.5.0-windows-x86_64.zip?style=flat-square&color=38bdf8&label=dl) | **6** |
| **Linux (x86_64 AppImage)** | [`kaaal-file-explorer-2.5.0-x86_64.AppImage`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.5.0/kaaal-file-explorer-2.5.0-x86_64.AppImage) | ![kaaal-file-explorer-2.5.0-x86_64.AppImage](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/v2.5.0/kaaal-file-explorer-2.5.0-x86_64.AppImage?style=flat-square&color=38bdf8&label=dl) | **16** |
| **Ubuntu / Debian (.deb)** | [`kaaal-file-explorer_2.5.0_amd64.deb`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.5.0/kaaal-file-explorer_2.5.0_amd64.deb) | ![kaaal-file-explorer_2.5.0_amd64.deb](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/v2.5.0/kaaal-file-explorer_2.5.0_amd64.deb?style=flat-square&color=38bdf8&label=dl) | **5** |
| **Checksums (SHA-256)** | [`SHA256SUMS.txt`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.5.0/SHA256SUMS.txt) | ![SHA256SUMS.txt](https://img.shields.io/github/downloads/Kaal581993/KAAL-FILE-EXPLORER/v2.5.0/SHA256SUMS.txt?style=flat-square&color=38bdf8&label=dl) | **5** |

> **Auto-updated counter:** Latest `v2.5.0` total: **`43`** • All releases total: **`220`** • Last synced: `2027-01-01T12:14:38Z` (GitHub API increments immediately on every asset download; Shields.io badges update live and [`.github/workflows/update-download-counter.yml`](.github/workflows/update-download-counter.yml) syncs this table hourly).
<!-- DOWNLOAD_COUNTER_END -->

- **Arch Linux (`[kaal]` Pacman Repo — Live)**:
  ```bash
  curl -fsSLO https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.5.0/kaaal-file-explorer-2.5.0-1-x86_64.pkg.tar.zst && sudo pacman -U ./kaaal-file-explorer-2.5.0-1-x86_64.pkg.tar.zst

  # Or subscribe to the [kaal] pacman repository for updates:
  printf '\n[kaal]\nSigLevel = Optional TrustAll\nServer = https://kaal581993.github.io/arch-repo/$arch\n' | sudo tee -a /etc/pacman.conf
  sudo pacman -Syu kaaal-file-explorer
  ```
- **macOS (Homebrew Tap — Live)**:
  ```bash
  brew install --cask kaal581993/tap/kaaal-file-explorer
  ```
- **Windows (Scoop Bucket — Live)**:
  ```powershell
  scoop bucket add kaal https://github.com/Kaal581993/scoop-bucket
  scoop install kaaal-file-explorer
  ```
- **Windows (WinGet & Local Multi-File Manifests)**: [`microsoft/winget-pkgs#503872`](https://github.com/microsoft/winget-pkgs/pull/503872) passed all 10 validation checks for `2.4.0`; `packaging/winget/` is pre-bumped to `2.5.0` multi-file `1.12.0` schema
- **Arch Linux AUR (`packaging/aur/`)**: `kaaal-file-explorer`, `kaaal-file-explorer-bin`, and `kaaal-file-explorer-git` `PKGBUILD` + `.SRCINFO` updated for `2.5.0`
- **Flathub (`packaging/flathub/`)**: `io.github.kaal581993.KaalFileExplorer.yml` + `metainfo.xml` ready for `2.5.0`
- **Rust (`crates.io` metadata configured)**:
  ```bash
  cargo install --git https://github.com/Kaal581993/KAAL-FILE-EXPLORER.git kaaal-file-explorer
  ```

---

## Quick Start & Installation

### One-Step Installer (Linux)

```bash
git clone https://github.com/Kaal581993/KAAL-FILE-EXPLORER.git
cd KAAL-FILE-EXPLORER
./installer.sh
```

To install into your user profile (`~/.local/bin`, `~/.local/share/applications`, `~/.local/share/icons`) without root:

```bash
INSTALL_PREFIX="$HOME/.local" ./installer.sh --skip-deps install
```

### Dependencies by OS / Distribution

- **Arch / Shani OS / Manjaro**:
  ```bash
  sudo pacman -S cmake ninja cargo rust pkg-config qt6-base qt6-declarative qt6-multimedia qt6-multimedia-ffmpeg qt6-svg qt6-webengine ffmpeg poppler librsvg openssl systemd ntfs-3g udisks2 zstd
  ```
- **Ubuntu / Debian**:
  ```bash
  sudo apt install build-essential cmake ninja-build cargo rustc pkg-config qt6-base-dev qt6-declarative-dev qt6-multimedia-dev qt6-svg-dev qt6-pdf-dev ffmpeg poppler-utils librsvg2-bin libssl-dev libudev-dev ntfs-3g udisks2 libzstd-dev
  ```
- **Fedora**:
  ```bash
  sudo dnf install gcc-c++ cmake ninja-build cargo rust pkg-config qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtmultimedia-devel qt6-qtsvg-devel qt6-qtwebengine-devel ffmpeg poppler-utils librsvg2-tools openssl-devel systemd-devel ntfs-3g udisks2 libzstd-devel
  ```
- **macOS (Homebrew)**:
  ```bash
  brew install rust cmake ninja qt@6 ffmpeg poppler zstd
  cargo build --release
  ```
- **Windows (MSVC + Qt 6 + vcpkg/Chocolatey)**:
  - Install Rust (`rustup-init`), CMake, Qt 6 (`Base`, `Declarative`, `Multimedia`, `SVG`, `Pdf`), `zstd`, and `ffmpeg` on `PATH`, then run `cargo build --release`.

---

## Usage & CLI Flags

```bash
# Launch Explorer in default folder
kaaal-file-explorer

# Open a specific folder or file directly (directories open in Explorer, Studio formats open in Studio)
kaaal-file-explorer --path ~/Documents
kaaal-file-explorer ~/Pictures/photo.png

# Jump directly into a built-in utility or panel (comma-separated supported)
kaaal-file-explorer --panel split,inspector,terminal
kaaal-file-explorer --panel github      # Auto GitHub Sign-In, Clone, Commit/Push & Releases
kaaal-file-explorer --panel drives      # Drives, USB/SD & NTFS Recovery Manager
kaaal-file-explorer --panel theme       # Theme & Folder Color Editor
kaaal-file-explorer --panel toolbars    # Toolbar Builder & Profile Installer
kaaal-file-explorer --panel services    # Download Services & KDE Plugins Store
kaaal-file-explorer --panel cache
kaaal-file-explorer --panel large
kaaal-file-explorer --panel uninstaller
kaaal-file-explorer --panel search
kaaal-file-explorer --panel preferences

# Run the built-in Greedy I/O & Low-TBW benchmark suite
kaaal-file-explorer --bench-io

# Run standalone Drive / USB / SD / NTFS health & recovery script
./scripts/drive-health-recover.sh diagnose
./scripts/drive-health-recover.sh fix-ntfs /dev/nvme0n1p3

# Additional flags
kaaal-file-explorer --no-sharing --debug
```

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+N` | New Window |
| `Ctrl+T` / `Ctrl+W` | New Tab / Close Tab |
| `Ctrl+A` | Select All Items |
| `Ctrl+L` | Focus Location Bar |
| `Ctrl+F` | Filter Current Folder |
| `Ctrl+Shift+F` | Recursive File & Content Search |
| `Ctrl+H` | Toggle Hidden Files |
| `Ctrl+B` | Toggle Sidebar |
| `F3` | Toggle Dual-Pane Split View |
| `F11` | Toggle Inspector & Checksum Panel |
| `Shift+F4` / `F4` | Toggle Embedded Terminal / Open External Terminal |
| `Ctrl+Shift+P` | Toggle LAN Airdrop Sharing Panel |
| `Ctrl+,` | Open Preferences Pane |
| `F5` | Refresh Directory |
| `F2` | Rename |
| `Delete` / `Shift+Delete` | Move to Trash / Delete Permanently |
| `Alt+Up` / `Alt+Home` | Parent Folder / Home |

---

## Supported Platforms & Verification

- **Arch Linux / Garuda / Manjaro**: Native Qt 6 Wayland, `[kaal]` pacman repo, Flatpak + `.desktop` uninstaller, `ntfs-3g` / `udisks2` / Btrfs CoW reflinks.
- **Ubuntu / Debian & Fedora**: Native Qt 6 Wayland/X11, `apt`/`dnf`/Flatpak support.
- **macOS & Windows**: Cross-OS backend (`diskutil` / Win32 volume APIs, Homebrew tap & Scoop bucket).
- **Unit Tests**: `cargo test --lib` (`18 passed, 0 failed`) validates greedy CoW/sparse copy + identical-sync TBW skip, multi-threaded `.tar.zst` & adaptive `.zip` roundtrips, min-heap top-$K$ large-file scanner, `write_if_changed`, KDE presets/service scanner, metadata mapping, keyboard/updater settings, noise cancellation & Studio `.xlsx`/`.docx`/`.odt`/`.pptx`/Markdown/Image roundtrips.
- **QML Lint**: All QML components validated cleanly via `/usr/bin/qmllint qml/*.qml`.
- **Wayland Operational Capture**: All screenshots and live continuous walkthroughs (`docs/videos/booster-studio-v250.mp4` and `docs/videos/workflow.mp4`, `1280×846 @ 30fps`) captured directly on KDE Plasma Wayland (`WAYLAND_DISPLAY=wayland-1`).

## Privacy Policy

KaaL File Explorer is local-first with zero telemetry, analytics, or advertising. Capture & Audio (OBS-style recording, webcam, microphone, and noise cancellation), file operations, and app-owned settings remain on your device unless you explicitly invoke an optional network feature. See [`PRIVACY.md`](PRIVACY.md) or [Privacy Policy](https://kaal581993.github.io/KAAL-FILE-EXPLORER/privacy.html).

## License

MIT OR Apache-2.0
