# KaaL File Explorer

[![Release v2.1.0](https://img.shields.io/github/v/release/Kaal581993/KAAL-FILE-EXPLORER?include_prereleases&style=flat-square&color=38bdf8)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.1.0)
[![CI](https://img.shields.io/github/actions/workflow/status/Kaal581993/KAAL-FILE-EXPLORER/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/actions/workflows/ci.yml)
[![Release Builds](https://img.shields.io/github/actions/workflow/status/Kaal581993/KAAL-FILE-EXPLORER/release.yml?style=flat-square&label=Release%20Builds)](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/actions/workflows/release.yml)
[![Platforms](https://img.shields.io/badge/platform-Linux%20Wayland%20%7C%20Windows%20%7C%20macOS-818cf8?style=flat-square)](#prebuilt-downloads--package-registries)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-34d399?style=flat-square)](LICENSE)

**Universal Cross-Platform File Explorer, System Utility Suite & All-in-One Media/Document Studio** — built in Rust and Qt 6 / QML with native Wayland rendering, KDE Dolphin productivity panels, Windows Explorer-style expandable ribbon & checkboxes, NTFS/USB/SD mount & recovery manager, KDE theme/service-menu integration, encrypted LAN Airdrop sharing, and zero-permission local system tools for **Linux, macOS, and Windows**.

> **Project Website:** [kaal581993.github.io/KAAL-FILE-EXPLORER](https://kaal581993.github.io/KAAL-FILE-EXPLORER/) • **Latest Release:** [`v2.1.0`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.1.0) (Arch `.pkg.tar.zst`, AppImage, `.deb`, `.tar.gz`, Windows `.zip`, macOS `.dmg`)

![KaaL File Explorer Launcher Icon](data/icons/hicolor/scalable/apps/kaaal-file-explorer.svg)

---

## What's New in v2.1.0

- **Auto GitHub Sign-In & Integrated Git / GitHub Operations (`--panel github`)**:
  - Automatically detects existing local GitHub credentials (`gh` CLI / `~/.config/gh/hosts.yml`, saved PAT, `GITHUB_TOKEN`, `git` identity & SSH keys), plus 1-click **Browser OAuth (`gh auth login -w`)** or **Token Sign-In** stored securely (`0600`).
  - Full in-app **Git Sync & GitHub Suite**: Stage & Commit, Pull (`--rebase`), Push (+ Tags), Switch/Create Branches, **Clone Any Repo / `owner/repo` into Active Folder**, Publish Active Folder as a New GitHub Repo, Inspect Releases / GitHub Actions CI Runs / Open Issues & PRs, Publish Tagged GitHub Releases, Create Issues, and Share Selected Files as GitHub Gists.
- **HDD / SSD / USB / SD Card Detection, Mount/Unmount & NTFS Auto-Recovery**:
  - Detects both **mounted and unmounted** partitions (`lsblk` + `sysinfo`) with Drive Kind tags (`NVMe`, `SATA`, `USB`, `SD`), read-only flags, SMART health hints, and one-click **Mount / Unmount / Safe Eject** from both the Sidebar and the dedicated **Drives & NTFS Manager (`--panel drives`)**.
  - Automatic **NTFS Dirty-Bit / Windows Hibernation recovery** (`ntfs-3g` / `ntfs3` / `pkexec ntfsfix -d`) plus an embedded & standalone **Auto Drive Detection Error & Recovery Script** ([`scripts/drive-health-recover.sh`](scripts/drive-health-recover.sh)).
- **Windows Explorer-Style Expandable Ribbon Toolbar & Multi-Toolbar Installer**:
  - Collapsible multi-tab command ribbon (**Home & Select**, **View & Icon Size**, **Drives & NTFS**, **Themes & Plugins**, **Suite & Tools**) paired with live **Folder Icon Resizing (`24px–160px`)** and quick size presets.
  - Dolphin-style two-pane **Configure Toolbars** builder (**Available actions ↔ Current actions**, filter bars, reorder, custom icon & custom label) plus **Toolbar Profile Manager / Multi-Toolbar Installer** (save, switch, import/export, or install curated toolbar bundles).
- **Rich Folder Cards, Item Counts, Timestamps, Ratings & Multi-Select Checkboxes**:
  - Windows Explorer-style **multi-select checkboxes** on hover/selection, **Select All (`Ctrl+A`)**, **Invert Selection**, and `Shift`/`Ctrl` range selection.
  - Folder cards display **item count (`N items`)**, **inline folder preview thumbnails**, **Created / Modified / Edited timestamps**, friendly **File Type** labels, interactive **5-star ratings (`0–5 ★`)**, and persistent **custom folder colors** (`.directory` + cross-OS JSON store).
- **KDE Themes, Live Folder Color & Theme Editor, Multiple Config Tabs & Download Services**:
  - Built-in **Theme & Folder Color Editor** (`--panel theme`) supporting live custom hex palettes, folder color swatches, KDE `.colors` scheme parsing, and 6 curated presets (**Garuda Teal**, **KDE Breeze Dark**, **Catppuccin Mocha**, **Nord Frost**, **Win11 Mica Dark**, **Fluent Light**).
  - Expanded **Preferences (`Ctrl+,`)** with **Interface**, **View & Cards**, **Context Menu / Services**, and **Trash & Safety** tabs — scanning real `kf6/kfileitemaction` & KIO Service Menus alongside built-in Compress/Extract, ISO Mount, and LAN Share actions.
  - **Download Services & KDE Plugins Manager** (`--panel services`) querying KDE Store (OCS `api.kde-look.org`) and curated plugin bundles for one-click service-menu, theme, and toolbar installation.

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
| *Detects orphaned packages (`pacman -Qdtq`), unused Flatpaks, Debian orphans, `.desktop` apps, macOS `.app`, & Windows `winget` entries with confirmation.* | *Configure Theme (`System`/`Light`/`Dark`/`High Contrast`), KDE `.colors`, Icon Pack (`System Native` vs `KaaL Gradient`), View Cards, Context Services, and Toolbars.* |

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
- **Adaptive Squircle App Launcher Icon**: SVG & multi-DPI PNG icon family (`kaaal-file-explorer.svg`, `kaaal-file-explorer-symbolic.svg`, plus `48x48`, `128x128`, `256x256`) stored in `data/icons/hicolor/`.
- **System Theme, KDE `.colors` & Custom Theme Editor**: Reads KDE (`kdeglobals` & `color-schemes/*.colors`), GTK (`gsettings` / `settings.ini`), Portal `color-scheme`, macOS `AppleInterfaceStyle`, and Windows `AppsUseLightTheme`, plus lets you customize hex colors and folder tint swatches live.

### 2. Drives Manager, NTFS Auto-Access & Recovery Script
- **Full Hardware & Partition Discovery**: Scans mounted and unmounted HDDs, NVMe SSDs, USB flash drives, and SD/MMC cards (`lsblk -J` + `sysinfo::Disks`).
- **One-Click Mount / Unmount / Safe Eject**: Uses `udisksctl` / `gio` on Linux, `diskutil` on macOS, and PowerShell/Win32 volume APIs on Windows.
- **NTFS & Dirty Volume Auto-Recovery**: Detects Windows hibernation / dirty-bit read-only NTFS mounts and runs **Fix NTFS & Mount** (`pkexec ntfsfix -d` + `udisksctl mount`) or executes the built-in **Auto Drive Error Script** ([`scripts/drive-health-recover.sh`](scripts/drive-health-recover.sh)).

### 3. Expandable Command Ribbon, Multi-Toolbar Builder & Customization
- **Windows Explorer-Style Command Ribbon**: Expand or collapse a 5-tab command strip (**Home & Select**, **View & Icon Size**, **Drives & NTFS**, **Themes & Plugins**, **Suite & Tools**) with instant presets (`24px`, `48px`, `72px`, `96px`, `128px`) and a live `24px–160px` folder icon resizer.
- **Dolphin-Style Dual-Pane Toolbar Builder**: Add, remove, reorder, filter, and customize action icons/labels across toolbar profiles, plus install/export/import multi-toolbar presets.
- **Configurable Exclusive Suite Actions**: Toggle Search (`Ctrl+Shift+F`), Cache Cleaner, Large Files, App Uninstaller, All-in-One Studio, Drives & NTFS Manager, Theme Editor, Toolbar Builder, Download Services, Split View (`F3`), Terminal (`Shift+F4`), and Inspector (`F11`).

### 4. Rich Cards, Checkboxes, 5-Star Ratings & Context Services
- **Folder Cards**: Optional inline folder preview thumbnails, `N items` counts, Created / Modified / Accessed-Edited timestamps, File Type label, 5-star ratings, and `.directory` / JSON custom folder colors.
- **Multi-Select Checkboxes**: Hover/selection checkboxes on cards & rows plus `Ctrl+A` Select All, Invert Selection, and `Shift+Click` range selection.
- **Archives, ISO Mounting & KDE Service Menus**: Native `.zip` compression, `.zip`/`.tar.*`/`.7z` extraction, ISO mounting (`udisksctl loop-setup`), and toggleable KIO / `kf6/kfileitemaction` service menus plus KDE Store OCS package browsing.

### 5. All-in-One Viewer & Editor Studio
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

### 6. LAN Airdrop & Hardware Monitoring
- **LAN File Sharing (`Ctrl+Shift+P`)**: mDNS peer discovery (`_kaal._tcp`), TCP/WebSocket transport, AES-256-GCM encryption, progress bars.
- **SD Card & Storage Health**: SMART health metrics, wear estimation, temperature, bad block diagnostics.

---

## Performance & Resource Footprint

Even though KaaL ships an All-in-One Document/Media Studio, Drives/NTFS Recovery Manager, Theme/Toolbar Builders, and LAN Airdrop engine in a stripped release binary, idle overhead stays near zero thanks to native Rust compilation and strict lazy initialization.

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
- **Large-Directory Performance Guardrails**: Folder item counting and inline thumbnail probing automatically throttle cleanly above `250` / `120` directory entries so `50,000+` file folders load instantaneously.
- **On-Demand Maintenance Scanners**: Cache cleaning (`scan_cache_locations`), recursive 50k+ search, large-file discovery, orphan package queries, and `lsblk` drive diagnostics execute only when explicitly opened.
- **Zero-Polling Async Networking**: When LAN Airdrop is enabled, mDNS discovery (`mdns-sd`) and the encrypted AES-256-GCM listener block in Tokio `epoll`/`kqueue` sockets (**0.25% idle CPU**); `--no-sharing` skips spawning network listeners altogether.

---

## Prebuilt Downloads & Package Registries

Automated multi-OS artifacts are published at [`v2.1.0`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.1.0) via [`.github/workflows/release.yml`](.github/workflows/release.yml):

| Platform | Artifact | Direct `v2.1.0` Download |
|---|---|---|
| **Arch Linux / Garuda / Manjaro** | Pacman package (`x86_64`) | [`kaaal-file-explorer-2.1.0-1-x86_64.pkg.tar.zst`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/kaaal-file-explorer-2.1.0-1-x86_64.pkg.tar.zst) |
| **Linux (x86_64)** | AppImage (Qt 6 bundled) | [`kaaal-file-explorer-2.1.0-x86_64.AppImage`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/kaaal-file-explorer-2.1.0-x86_64.AppImage) |
| **Ubuntu / Debian** | `.deb` package (`amd64`) | [`kaaal-file-explorer_2.1.0_amd64.deb`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/kaaal-file-explorer_2.1.0_amd64.deb) |
| **Linux (Portable)** | `.tar.gz` archive | [`kaaal-file-explorer-2.1.0-linux-x86_64.tar.gz`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/kaaal-file-explorer-2.1.0-linux-x86_64.tar.gz) |
| **Windows (x86_64)** | Standalone `.zip` (`windeployqt`) | [`kaaal-file-explorer-2.1.0-windows-x86_64.zip`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/kaaal-file-explorer-2.1.0-windows-x86_64.zip) |
| **macOS (arm64)** | `.dmg` bundle (`macdeployqt`) | [`kaaal-file-explorer-2.1.0-macos-arm64.dmg`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/kaaal-file-explorer-2.1.0-macos-arm64.dmg) |
| **Checksums** | SHA-256 verification file | [`SHA256SUMS.txt`](https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/SHA256SUMS.txt) |

- **Arch Linux (`[kaal]` Pacman Repo — Live)**:
  ```bash
  # Direct one-shot install (downloads locally so pacman uses LocalFileSigLevel):
  curl -fsSLO https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v2.1.0/kaaal-file-explorer-2.1.0-1-x86_64.pkg.tar.zst && sudo pacman -U ./kaaal-file-explorer-2.1.0-1-x86_64.pkg.tar.zst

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
- **Windows (WinGet & Local Manifests)**: Submitted to [`microsoft/winget-pkgs#503872`](https://github.com/microsoft/winget-pkgs/pull/503872)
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
  sudo pacman -S cmake ninja cargo rust pkg-config qt6-base qt6-declarative qt6-multimedia qt6-multimedia-ffmpeg qt6-svg qt6-webengine ffmpeg poppler librsvg openssl systemd ntfs-3g udisks2
  ```
- **Ubuntu / Debian**:
  ```bash
  sudo apt install build-essential cmake ninja-build cargo rustc pkg-config qt6-base-dev qt6-declarative-dev qt6-multimedia-dev qt6-svg-dev qt6-pdf-dev ffmpeg poppler-utils librsvg2-bin libssl-dev libudev-dev ntfs-3g udisks2
  ```
- **Fedora**:
  ```bash
  sudo dnf install gcc-c++ cmake ninja-build cargo rust pkg-config qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtmultimedia-devel qt6-qtsvg-devel qt6-qtwebengine-devel ffmpeg poppler-utils librsvg2-tools openssl-devel systemd-devel ntfs-3g udisks2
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

# Run standalone Drive / USB / SD / NTFS health & recovery script
./scripts/drive-health-recover.sh diagnose
./scripts/drive-health-recover.sh fix-ntfs /dev/nvme0n1p3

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
show_checkboxes = true
auto_mount_removable = true

[appearance]
theme = "system"         # system | light | dark | high-contrast
icon_pack = "system"     # system | kaal-gradient
icon_size = 72           # 24..160
show_preview = true
card_show_item_count = true
card_show_timestamps = true
card_show_type = true
card_show_rating = true
folder_thumbnails = true
toolbar_expanded = true
active_toolbar_profile = "Default"
custom_theme_enabled = false
selected_kde_scheme = ""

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

## Architecture

```text
kaaal-file-explorer/
├── src/
│   ├── main.rs            # CLI, Qt6/QML AppBridge, cross-platform platform detection
│   ├── lib.rs             # Shared library exports & unit tests
│   ├── core/              # AppConfig, ToolbarProfile, custom theme & service settings
│   ├── ffi.rs             # C++ / Rust QML resource & Qt bridge
│   ├── fs/
│   │   ├── mod.rs         # Directory traversal, batch rename, checksums, SD SMART monitor
│   │   └── drives.rs      # HDD/NVMe/USB/SD partition discovery, mount/unmount, NTFS recovery
│   ├── network/           # mDNS (_kaal._tcp) LAN discovery
│   ├── sharing/           # AES-256-GCM encrypted LAN file server & signaling
│   ├── tools/             # Cache cleaner, large files scanner, recursive search, cross-OS uninstaller
│   ├── studio/            # XLSX/ODF/DOCX/PPTX/EPUB/PDF/MD/Image/FFmpeg Video backend
│   └── utils/
│       ├── mod.rs         # System theme detection, OS icon resolver, ZIP/archive helpers
│       ├── kde_store.rs   # KDE .colors parser, Service Menu scanner, OCS store & toolbar bundles
│       └── metadata.rs    # 5-star ratings & custom folder colors (.directory + JSON store)
├── qml/
│   ├── main.qml           # Wayland-adaptive window, menus, tabs, split view, dialogs
│   ├── ExclusiveToolbar.qml     # Expandable Windows-style Command Ribbon + Icon Size controls
│   ├── FileItemDelegate.qml     # Checkboxes, item counts, preview grid, 3 timestamps, 5-star rating
│   ├── DrivesManagerDialog.qml  # HDD/USB/SD Mount, Unmount, Eject, NTFS Recovery & log console
│   ├── ThemeEditorDialog.qml    # KDE .colors, built-in presets, custom hex & folder color editor
│   ├── ToolbarConfigDialog.qml  # Dolphin dual-pane Action Builder & Multi-Toolbar Profile installer
│   ├── DownloadServicesDialog.qml # KDE Store OCS plugins, themes & curated bundle installer
│   ├── PreferencesDialog.qml    # Interface, View & Cards, Context Menu/Services, Trash tabs
│   ├── StudioWindow.qml   # All-in-One Studio (Spreadsheets, Docs, Slides, EPUB, PDF, Krita, Video)
│   └── ...
├── scripts/
│   ├── drive-health-recover.sh  # Auto Drive Detection, USB/SD & NTFS diagnostic/recovery script
│   └── benchmark.sh             # Cross-explorer cold load / 50k files / idle footprint benchmark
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
| Arch Linux / Shani OS | ✅ Verified | Native Qt6 Wayland, `pacman` (`Kaal581993/arch-repo`) + Flatpak + `.desktop` uninstaller + `ntfs-3g`/`udisks2` |
| Ubuntu / Debian | ✅ Supported | Native Qt6 Wayland/X11, `deborphan` / `apt` / `snap` / `.desktop` |
| Fedora | ✅ Supported | Native Qt6 Wayland/X11, `dnf` + Flatpak + `.desktop` |
| openSUSE / NixOS / Alpine | ✅ Supported | Dependency list & install paths integrated |
| macOS | ✅ Cross-OS Backend | `/Applications` scanner, Finder/open helpers, `diskutil` mount/eject, Cocoa theme detection |
| Windows | ✅ Cross-OS Backend | `winget` app detection, drive enumeration, `AppsUseLightTheme` detection, Windows Terminal |

---

## Verification & Testing

- **Unit Tests**: `cargo test --lib` validates default config serialization, KDE presets/service scanner, ZIP roundtrip compress/extract, folder color/rating metadata mapping, recursive file/content search, large file scanner, `.xlsx` / `.docx` / `.odt` / `.pptx` read-write roundtrips, `image` transformations/rotations, and Markdown HTML rendering.
- **QML Lint**: All QML components validated cleanly via Qt6 `/usr/bin/qmllint qml/*.qml`.
- **Wayland Operational Capture**: Screenshots and `docs/videos/workflow.mp4` captured live on KDE Plasma Wayland (`WAYLAND_DISPLAY=wayland-1`).

## License

MIT OR Apache-2.0
