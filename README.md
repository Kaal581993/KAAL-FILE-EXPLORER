# KaaL File Explorer

[![Release v0.1.1](https://img.shields.io/github/v/release/Kaal581993/KAAL-FILE-EXPLORER?include_prereleases&style=flat-square&color=38bdf8)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v0.1.1)
[![CI](https://img.shields.io/github/actions/workflow/status/Kaal581993/KAAL-FILE-EXPLORER/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/actions/workflows/ci.yml)
[![Release Builds](https://img.shields.io/github/actions/workflow/status/Kaal581993/KAAL-FILE-EXPLORER/release.yml?style=flat-square&label=Release%20Builds)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/actions/workflows/release.yml)
[![Platforms](https://img.shields.io/badge/platform-Linux%20Wayland%20%7C%20Windows%20%7C%20macOS-818cf8?style=flat-square)](#prebuilt-downloads--package-registries)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-34d399?style=flat-square)](LICENSE)

**Universal Cross-Platform File Explorer, System Utility Suite & All-in-One Media/Document Studio** — built in Rust and Qt 6 / QML with native Wayland rendering, KDE Dolphin productivity panels, encrypted LAN Airdrop sharing, system-adaptive theming/icons, and zero-permission local system tools for **Linux, macOS, and Windows**.

> **Project Website:** [kaal581993.github.io/KAAL-FILE-EXPLORER](https://kaal581993.github.io/KAAL-FILE-EXPLORER/) • **Latest Release:** [`v0.1.1`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v0.1.1) (Arch `.pkg.tar.zst`, AppImage, `.deb`, `.tar.gz`, Windows `.zip`, macOS `.dmg`)

![KaaL File Explorer Launcher Icon](data/icons/hicolor/scalable/apps/kaaal-file-explorer.svg)

---

## Operational Workflow Preview

### End-to-End Video Walkthrough

![KaaL File Explorer Workflow Preview](docs/videos/workflow-preview.webp)

> **Full HD Walkthrough Recording (1280×820 @ 30fps):** [Watch / Download `docs/videos/workflow.mp4`](docs/videos/workflow.mp4)

---

## Operational Screenshots

### Core Explorer, Dolphin Suite & LAN Airdrop

| Main Workspace & Exclusive Suite Toolbar | Dolphin Dual-Pane Split View, Inspector & Embedded Terminal |
|---|---|
| ![Main Window](docs/screenshots/main-window.png) | ![Split View, Inspector & Terminal](docs/screenshots/split-inspector-terminal.png) |
| *Breadcrumb bar, Exclusive Suite Toolbar, system-adaptive palette, Places & Devices sidebar, Zoom slider.* | *Synchronized Dual-Pane Split View (`F3`), Metadata/SHA-256 Inspector (`F11`), and Embedded Terminal (`Shift+F4`).* |

| Encrypted LAN File Sharing (Airdrop) | Recursive File & Content Search |
|---|---|
| ![Sharing Panel](docs/screenshots/sharing-panel.png) | ![File Search](docs/screenshots/file-search.png) |
| *mDNS (`_kaal._tcp`) LAN peer discovery and AES-256-GCM encrypted P2P transfers.* | *Instant filename + UTF-8 content substring search with type filters (`All`, `Documents`, `Images`, `Videos`, `Code`).* |

### System Maintenance & Customization

| Cache & Temp Cleaner (Review Before Delete) | Large Files Scanner |
|---|---|
| ![Cache Cleaner](docs/screenshots/cache-cleaner.png) | ![Large Files Scanner](docs/screenshots/large-files.png) |
| *Scans user/system cache locations (`109 locations • 80.9 GB`), lets you check/uncheck entries and confirm before deletion.* | *Recursively discovers heavy files above a configurable MB threshold, sorted descending with reveal & safe Trash actions.* |

| Unused App Uninstaller (Cross-OS) | Preferences & Exclusive Toolbar Configurator |
|---|---|
| ![Unused App Uninstaller](docs/screenshots/app-uninstaller.png) | ![Preferences Pane](docs/screenshots/preferences.png) |
| *Detects orphaned packages (`pacman -Qdtq`), unused Flatpaks, Debian orphans, `.desktop` apps, macOS `.app`, & Windows `winget` entries with confirmation.* | *Configure Theme (`System`/`Light`/`Dark`/`High Contrast`), Icon Pack (`System Native` vs `KaaL Gradient`), Exclusive Toolbar buttons, and scanner defaults.* |

### All-in-One Studio (`xlsx`/`docx`/`pptx`/`epub`/`pdf`/`md`/Krita Image/Video)

| Spreadsheet Studio (`.xlsx`/`.xls`/`.ods`/`.csv`/`.tsv`) | Document Writer (`.docx`/`.doc`/`.odt`/`.rtf`) |
|---|---|
| ![Spreadsheet Studio](docs/screenshots/studio-spreadsheet.png) | ![Document Writer](docs/screenshots/studio-document.png) |
| *Multi-sheet editable grid with Add Row / Add Column, formula/value editing, and native OOXML/ODS/CSV export.* | *Native DOCX & ODT parser/writer (with LibreOffice `.doc` bridge), word counter, and dark/light reader mode.* |

| Presentation Deck Editor (`.pptx`/`.ppt`/`.odp`) | EPUB E-Book Reader & Editor (`.epub`) |
|---|---|
| ![Presentation Studio](docs/screenshots/studio-presentation.png) | ![EPUB Studio](docs/screenshots/studio-epub.png) |
| *Slide navigator, inline title & body editing, slide creation, and PPTX/ODP archive serialization.* | *Chapter spine browser, formatted HTML reader, and raw text chapter editing saved back to `.epub`.* |

| PDF Viewer & Text Extractor (`.pdf`) | Markdown Live Split Preview (`.md`/`.txt`/Code) |
|---|---|
| ![PDF Studio](docs/screenshots/studio-pdf.png) | ![Markdown Studio](docs/screenshots/studio-markdown.png) |
| *Rendered PDF page view (`QtQuick.Pdf`) paired with copyable `pdftotext` extraction side-panel.* | *Live HTML preview rendered alongside a syntax-clean code/markdown editor.* |

| Krita-Style Image Viewer & Layered Editor (`.png`/`.jpg`/`.webp`/`.bmp`/`.gif`) | Video Player & FFmpeg Editor (`.mp4`/`.mkv`/`.webm`/`.avi`/`.mov`) |
|---|---|
| ![Krita Image Studio](docs/screenshots/studio-krita-image.png) | ![Video Studio](docs/screenshots/studio-video.png) |
| *Brush/Eraser/Highlighter tools, brush size/opacity/color swatches, Brightness/Contrast/Blur sliders, 90° rotate, flip, grayscale, invert, & composite PNG export.* | *Qt6 Multimedia playback (`QMediaPlayer` + PipeWire/PulseAudio), FFmpeg live frame preview & clickable 6-frame storyboard filmstrip, In/Out trim, mute, rotate, & snapshot PNG.* |

---

## Complete Feature Set

### 1. Native Wayland & Cross-Platform Explorer
- **Wayland First-Class Fix**: Automatically selects Qt's Wayland shell decorations cleanly on Wayland (`useNativeDecorations`) instead of `FramelessWindowHint`, eliminating invisible/ghost-window hangs on KDE Plasma / Hyprland / GNOME Wayland. Falls back smoothly to X11, macOS, and Windows.
- **Adaptive Squircle App Launcher Icon**: New SVG & multi-DPI PNG icon family (`kaaal-file-explorer.svg`, `kaaal-file-explorer-symbolic.svg`, plus `48x48`, `128x128`, `256x256`) stored in `data/icons/hicolor/`.
- **System Theme & Icon Pack Adaptation**: Automatically reads KDE (`kdeglobals`), GTK (`gsettings` / `settings.ini`), Portal `color-scheme`, macOS `AppleInterfaceStyle`, and Windows `AppsUseLightTheme`, plus resolves system icon packs via `IconResolver` or KaaL's built-in gradient SVG set.

### 2. Exclusive Suite Toolbar & Preferences Pane
- Toggle the top **Exclusive Toolbar** on or off and customize every button individually inside **Preferences (`Ctrl+,`)**:
  - **Search** (`Ctrl+Shift+F`) — Recursive filename & content search
  - **Cache Cleaner** — Scan, inspect paths & sizes, check/uncheck targets, confirm deletion
  - **Large Files** — Threshold-based scanner (MB), descending sort, Reveal / Move to Trash
  - **App Uninstaller** — Cross-OS orphaned & unused app detector with mandatory confirmation
  - **All-in-One Studio** — Launch built-in Document / Spreadsheet / Presentation / E-Book / PDF / Image / Video workspace
  - **Split View (`F3`)**, **Terminal (`Shift+F4`)**, and **Inspector (`F11`)**

### 3. Dolphin-Inspired Productivity Features
- **Dual-Pane Split View (`F3`)**: Independent secondary browser pane synced with quick transfer and navigation.
- **Information & Checksum Inspector (`F11`)**: Live thumbnail preview, MIME details, permissions, and one-click MD5 / SHA-256 computation.
- **Embedded Terminal Drawer (`Shift+F4`)**: Built-in command runner anchored to the active folder (`F4` opens external terminal such as Konsole, Kitty, Ghostty, Alacritty, GNOME Terminal, macOS Terminal, or Windows Terminal).
- **Status Bar Zoom Slider**: Smoothly scales grid icon sizes from `24px` to `128px`.
- **Sort & Organization**: Sort by Name, Size, Modified Date, or Type (Ascending/Descending, Folders First) plus **Batch Rename** with pattern find/replace and auto-numbering.

### 4. All-in-One Viewer & Editor Studio
| Format Category | Supported Extensions | Capabilities |
|---|---|---|
| **Spreadsheets** | `.xlsx`, `.xls`, `.ods`, `.csv`, `.tsv` | Multi-sheet viewer/editor, add rows/columns, native save (`xlsx`/`ods`/`csv`/`tsv`) |
| **Documents** | `.docx`, `.doc`, `.odt`, `.rtf` | Full text extraction & OOXML/ODT save + optional LibreOffice `.doc` bridge |
| **Presentations** | `.pptx`, `.ppt`, `.odp` | Slide sidebar, title & body editing, add slide, native `.pptx`/`.odp` export |
| **E-Books** | `.epub` | Chapter spine TOC, HTML reader + editable chapter view & `.epub` repackaging |
| **PDF** | `.pdf` | Native Qt `PdfDocument` page viewer + `pdftotext` side inspector |
| **Text & Markdown** | `.md`, `.markdown`, `.txt`, `.json`, `.toml`, `.rs`, `.py`, etc. | Split live Markdown HTML renderer & code/text editor |
| **Krita-Style Image Editor** | `.png`, `.jpg`, `.jpeg`, `.webp`, `.bmp`, `.gif`, `.tiff` | Brush/Eraser/Highlighter canvas strokes layered over original image, Brightness/Contrast/Gaussian Blur sliders, Rotate/Flip, Grayscale/Invert, composited export |
| **Video Player & Editor** | `.mp4`, `.mkv`, `.webm`, `.avi`, `.mov`, `.m4v` | Playback + transport scrubber, 6-frame storyboard filmstrip, In/Out Trim markers, Rotate 90°, Mute audio toggle, Snapshot PNG, FFmpeg export |

### 5. LAN Airdrop & Hardware Monitoring
- **LAN File Sharing (`Ctrl+Shift+P`)**: mDNS peer discovery (`_kaal._tcp`), TCP/WebSocket transport, AES-256-GCM encryption, progress bars.
- **SD Card & Storage Health**: SMART health metrics, wear estimation, temperature, bad block diagnostics.

---

## Performance & Resource Footprint

Even though KaaL ships an All-in-One Document/Media Studio and LAN Airdrop engine in a **7.3 MB** stripped release binary, idle overhead stays near zero thanks to native Rust compilation and strict lazy initialization.

### Reproducible Hardware Benchmark (Wayland)

Measured live on `Garuda Linux` (`Linux 7.3.6-zen1-2-zen`, `Intel Core i7-10510U @ 1.80GHz`, 8 threads, KDE Plasma Wayland `wayland-1`) using [`scripts/benchmark.sh`](scripts/benchmark.sh):

| Configuration / Target | QML Ready | Cold Load + Settle | Idle RSS RAM | Idle CPU (4s avg) |
|---|---|---|---|---|
| **KaaL Explorer** (Home, `--no-sharing`, Lazy Studio) | **1,205 ms** | **1,507 ms** | 194.9 MB | 0.25%–1.50% |
| **KaaL Explorer** (Home + LAN Airdrop mDNS/TLS) | **1,208 ms** | **1,509 ms** | 194.3 MB | **0.25%** |
| **KaaL Explorer** (**50,000 files** directory) | **2,311 ms** | **2,612 ms** | 238.0 MB | **0.25%** |
| KDE Dolphin (Home, C++ native baseline) | n/a | 2,013 ms | 134.7 MB | 0.00% |
| KDE Dolphin (**50,000 files** directory) | n/a | 2,621 ms | 201.4 MB | 0.25% |

> Reproduce on your own machine (and compare against local Nautilus, Thunar, Double Commander, or Windows Explorer):
> ```bash
> ./scripts/benchmark.sh
> ```

### Lazy-Loading Architecture

- **Deferred Studio & Media Pipelines**: [`StudioWindow.qml`](qml/StudioWindow.qml) is wrapped in a QML `Loader` (`active: false` in [`main.qml`](qml/main.qml)) so `QtMultimedia` / FFmpeg codecs, `QtQuick.Pdf`, `image` buffers, and OOXML/ODF/EPUB parsers allocate **zero RAM and zero CPU cycles** until a user opens a file in Studio.
- **On-Demand Maintenance Scanners**: Cache cleaning (`scan_cache_locations`), recursive 50k+ search, large-file discovery, and orphan package queries execute only when explicitly triggered from the Exclusive Toolbar or `--panel`.
- **Zero-Polling Async Networking**: When LAN Airdrop is enabled, mDNS discovery (`mdns-sd`) and the encrypted AES-256-GCM listener block in Tokio `epoll`/`kqueue` sockets (**0.25% idle CPU**); `--no-sharing` skips spawning network listeners altogether.

---

## Prebuilt Downloads & Package Registries

Automated multi-OS artifacts are published at [`v0.1.1`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v0.1.1) via [`.github/workflows/release.yml`](.github/workflows/release.yml):

| Platform | Artifact | Direct `v0.1.1` Download |
|---|---|---|
| **Arch Linux / Garuda / Manjaro** | Pacman package (`x86_64`) | [`kaaal-file-explorer-0.1.1-1-x86_64.pkg.tar.zst`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v0.1.1/kaaal-file-explorer-0.1.1-1-x86_64.pkg.tar.zst) |
| **Linux (x86_64)** | AppImage (Qt 6 bundled) | [`kaaal-file-explorer-0.1.1-x86_64.AppImage`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v0.1.1/kaaal-file-explorer-0.1.1-x86_64.AppImage) |
| **Ubuntu / Debian** | `.deb` package (`amd64`) | [`kaaal-file-explorer_0.1.1_amd64.deb`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v0.1.1/kaaal-file-explorer_0.1.1_amd64.deb) |
| **Linux (Portable)** | `.tar.gz` archive | [`kaaal-file-explorer-0.1.1-linux-x86_64.tar.gz`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v0.1.1/kaaal-file-explorer-0.1.1-linux-x86_64.tar.gz) |
| **Windows (x86_64)** | Standalone `.zip` (`windeployqt`) | [`kaaal-file-explorer-0.1.1-windows-x86_64.zip`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v0.1.1/kaaal-file-explorer-0.1.1-windows-x86_64.zip) |
| **macOS (arm64)** | `.dmg` bundle (`macdeployqt`) | [`kaaal-file-explorer-0.1.1-macos-arm64.dmg`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v0.1.1/kaaal-file-explorer-0.1.1-macos-arm64.dmg) |
| **Checksums** | SHA-256 verification file | [`SHA256SUMS.txt`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v0.1.1/SHA256SUMS.txt) |

- **Arch Linux (`[kaal]` Pacman Repo — Live)**:
  ```bash
  # Direct one-shot install (downloads locally so pacman uses LocalFileSigLevel):
  curl -fsSLO https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v0.1.1/kaaal-file-explorer-0.1.1-1-x86_64.pkg.tar.zst && sudo pacman -U ./kaaal-file-explorer-0.1.1-1-x86_64.pkg.tar.zst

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
- **Windows (WinGet & Local Manifests)**: Submitted to [`microsoft/winget-pkgs#503872`](https://github.com/microsoft/winget-pkgs/pull/503872) (`packaging/winget/manifests/k/Kaal581993/KaaLFileExplorer/0.1.1/`)
- **Arch Linux AUR (`packaging/aur/`)**: `kaaal-file-explorer-bin` & `kaaal-file-explorer-git` `PKGBUILD` + `.SRCINFO` ready
- **Rust (`crates.io` metadata configured)**:
  ```bash
  # Requires system Qt 6 development libraries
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
  sudo pacman -S cmake ninja cargo rust pkg-config qt6-base qt6-declarative qt6-multimedia qt6-multimedia-ffmpeg qt6-svg qt6-webengine ffmpeg poppler librsvg openssl systemd
  ```
- **Ubuntu / Debian**:
  ```bash
  sudo apt install build-essential cmake ninja-build cargo rustc pkg-config qt6-base-dev qt6-declarative-dev qt6-multimedia-dev qt6-svg-dev qt6-pdf-dev ffmpeg poppler-utils librsvg2-bin libssl-dev libudev-dev
  ```
- **Fedora**:
  ```bash
  sudo dnf install gcc-c++ cmake ninja-build cargo rust pkg-config qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtmultimedia-devel qt6-qtsvg-devel qt6-qtwebengine-devel ffmpeg poppler-utils librsvg2-tools openssl-devel systemd-devel
  ```
- **macOS (Homebrew)**:
  ```bash
  brew install rust cmake ninja qt@6 ffmpeg poppler
  cargo build --release
  ```
- **Windows (MSVC + Qt 6 + vcpkg/Chocolatey)**:
  - Install Rust (`rustup-init`), CMake, Qt 6 (`Base`, `Declarative`, `Multimedia`, `SVG`, `Pdf`), and `ffmpeg` on `PATH`, then run `cargo build --release`.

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
kaaal-file-explorer --panel cache
kaaal-file-explorer --panel large
kaaal-file-explorer --panel uninstaller
kaaal-file-explorer --panel search
kaaal-file-explorer --panel preferences

# Additional flags
kaaal-file-explorer --no-sharing --debug
```

### Wayland / KDE / Desktop Integration

```bash
# Set as default directory handler
xdg-mime default kaaal-file-explorer.desktop inode/directory

# Launch via desktop entry
gtk-launch kaaal-file-explorer
```

---

## Configuration (`~/.config/kaal/file-explorer/config.toml`)

```toml
[general]
start_path = "~"
show_hidden_files = false
single_click_open = false
confirm_delete = true

[appearance]
theme = "system"         # system | light | dark | high-contrast
icon_pack = "system"     # system | kaal-gradient
icon_size = 48
show_preview = true

[toolbar]
enabled = true
show_search = true
show_cache_cleaner = true
show_large_files = true
show_app_uninstaller = true
show_studio = true
show_split_view = true
show_terminal = true
show_inspector = true

[tools]
large_file_min_mb = 50
search_max_results = 300
confirm_cache_delete = true
confirm_app_uninstall = true
```

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+N` | New Window |
| `Ctrl+T` / `Ctrl+W` | New Tab / Close Tab |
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

## Architecture

```text
kaaal-file-explorer/
├── src/
│   ├── main.rs            # CLI, Qt6/QML AppBridge, cross-platform platform detection
│   ├── lib.rs             # Shared AppConfig (theme, icon_pack, toolbar, tools)
│   ├── ffi.rs             # C++ / Rust QML resource & Qt bridge
│   ├── fs/                # Directory traversal, batch rename, checksums, SD card SMART monitor
│   ├── network/           # mDNS (_kaal._tcp) LAN discovery
│   ├── sharing/           # AES-256-GCM encrypted LAN file server & signaling
│   ├── tools/             # Cache cleaner, large files scanner, recursive search, cross-OS uninstaller
│   ├── studio/            # XLSX/ODF/DOCX/PPTX/EPUB/PDF/MD/Image/FFmpeg Video backend
│   └── utils/             # System theme detection & OS icon resolver
├── qml/
│   ├── main.qml           # Wayland-adaptive window, menus, tabs, split view, dialogs
│   ├── ExclusiveToolbar.qml
│   ├── StudioWindow.qml   # All-in-One Studio (Spreadsheets, Docs, Slides, EPUB, PDF, Krita, Video)
│   ├── CacheCleanerDialog.qml
│   ├── LargeFilesDialog.qml
│   ├── AppUninstallerDialog.qml
│   ├── FileSearchDialog.qml
│   ├── PreferencesDialog.qml
│   ├── InspectorPanel.qml
│   ├── TerminalDrawer.qml
│   └── ...
├── data/icons/hicolor/    # Adaptive squircle SVG + symbolic + PNG icons (48, 128, 256)
├── docs/
│   ├── screenshots/       # Verified operational Wayland captures (16 screens)
│   └── videos/            # workflow.mp4 (1280x820@30fps) & workflow-preview.webp
├── installer.sh           # Multi-distro installer (Arch, Ubuntu, Debian, Fedora, openSUSE, Alpine)
├── Cargo.toml
└── CMakeLists.txt
```

---

## Supported Platforms

| Platform | Status | Notes |
|---|---|---|
| Arch Linux / Shani OS | ✅ Verified | Native Qt6 Wayland, `pacman` (`Kaal581993/arch-repo`) + Flatpak + `.desktop` uninstaller |
| Ubuntu / Debian | ✅ Supported | Native Qt6 Wayland/X11, `deborphan` / `apt` / `snap` / `.desktop` |
| Fedora | ✅ Supported | Native Qt6 Wayland/X11, `dnf` + Flatpak + `.desktop` |
| openSUSE / NixOS / Alpine | ✅ Supported | Dependency list & install paths integrated |
| macOS | ✅ Cross-OS Backend | `/Applications` scanner, Finder/open helpers, Cocoa theme detection |
| Windows | ✅ Cross-OS Backend | `winget` app detection, `AppsUseLightTheme` detection, Windows Terminal |

---

## Verification & Testing

- **Unit Tests**: `cargo test --lib` validates default config serialization, recursive file/content search, large file scanner, `.xlsx` / `.docx` / `.odt` / `.pptx` read-write roundtrips, `image` transformations/rotations, and Markdown HTML rendering.
- **QML Lint**: All QML components validated cleanly via Qt6 `qmllint`.
- **Wayland Operational Capture**: All 16 screenshots and `docs/videos/workflow.mp4` were captured live on KDE Plasma Wayland (`WAYLAND_DISPLAY=wayland-1`, Qt 6.12.1).

## License

MIT OR Apache-2.0
