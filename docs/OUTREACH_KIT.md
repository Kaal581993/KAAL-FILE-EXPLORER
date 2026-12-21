# Outreach & Curated Directory Launch Kit (`v2.4.0`)

Ready-to-paste PR entries and benchmark-first community launch posts for **KaaL File Explorer**.

---

## 1. Curated Awesome-List PR Entries

### `awesome-rust` (`Applications` / `File managers`)
```markdown
* [kaaal-file-explorer](https://github.com/Kaal581993/KAAL-FILE-EXPLORER) - Cross-platform Rust + Qt 6/QML file explorer featuring Greedy Low-TBW CoW copy (`0.00 MB` SSD writes), 50k-file load in `1.91s`, encrypted LAN Airdrop, and integrated audio/video noise cancellation & OBS capture studio.
```

### `awesome-linux` (`File Managers`)
```markdown
- [KaaL File Explorer](https://github.com/Kaal581993/KAAL-FILE-EXPLORER) - Native Wayland/X11 Rust + Qt 6 file manager with Btrfs/XFS CoW copy, NTFS dirty-bit recovery (`ntfsfix`), dual-pane split view, keybindings configurator, auto-updater daemon, and built-in media/document studio.
```

### `awesome-qt` / `awesome-qt-qml` (`Software`)
*(Open PR: [`mikalv/awesome-qt-qml#81`](https://github.com/mikalv/awesome-qt-qml/pull/81))*
```markdown
* [KaaL File Explorer](https://github.com/Kaal581993/KAAL-FILE-EXPLORER) - Cross-platform Rust + Qt 6/QML file manager, NTFS/USB recovery utility, and lazy-loaded media/document/OBS studio with customizable shortcuts and adaptive KDE themes.
```

### `awesome-wayland` (`File Managers`)
```markdown
- [KaaL File Explorer](https://github.com/Kaal581993/KAAL-FILE-EXPLORER) - Wayland-first Rust + Qt 6/QML file manager with Greedy Low-TBW I/O engine (`FICLONE`, solid `.tar.zst`), dual-pane split view, SHA-256 inspector, terminal drawer, and built-in audio/video studio.
```

---

## 2. Community Launch Posts (Benchmark-First)

### `r/rust`
**Title:** `KaaL File Explorer v2.4.0 (Rust + Qt 6/QML): 0.00 MB TBW CoW batch copy, 50k files in 1.91s, full keyboard navigation, auto-updater daemon & FFmpeg audio/video noise cancellation`

```markdown
I've been building **KaaL File Explorer** in Rust + Qt 6/QML (`qmetaobject`), focused on low SSD wear (TBW), fast large-directory loading, and replacing a stack of desktop utilities in one native binary.

**Reproducible benchmarks (`./scripts/benchmark.sh` & `--bench-io` on Linux 7.3.6-zen, i7-10510U):**
- Same-FS CoW reflink batch copy (401 files / 114.1 MB): **87 ms** (`1,311.9 MB/s`, **0.00 MB physical SSD TBW**)
- Identical-sync skip re-run: **66 ms** (`401/401` skipped, **0.00 MB TBW**)
- Cross-FS copy + sparse zero-block hole skipping: **64 ms** (`1,783.3 MB/s`, `63.9 MB` sparse saved)
- Greedy solid multi-threaded `.tar.zst`: **29 ms** (`1,728.7 MB/s`, `50.1 MB -> 1.8 MB`, `96.4%` fewer writes)
- 50,000-file directory cold load + settle: **1.91s** (vs Dolphin `2.01s` on the same machine)

**What's new in v2.4.0:**
- Full standard keyboard controls (arrow keys, `Shift+Arrows`, `Ctrl+Arrows`, `Space`, `Backspace`, `F2`, `Delete`/`Shift+Delete`, type-ahead) + Preferences Key Bindings Configurator
- SHA-256-verified GitHub Releases auto-updater + headless `--update-daemon` mode
- All-in-One Studio upgraded with FFT/NLM/Hybrid Audio & Video Noise Cancellation, Audacity-grade DSP/EQ/waveform, nonlinear video editing, and OBS-style screen capture & audio mixer

Repo: https://github.com/Kaal581993/KAAL-FILE-EXPLORER
Latest Release: https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.4.0
```

### `r/linux`
**Title:** `KaaL File Explorer v2.4.0: Wayland-native Rust + Qt 6 alternative to Dolphin with 0-TBW CoW copy, NTFS recovery, keyboard controls, and built-in Noise Cancel + OBS Capture Studio`

```markdown
Sharing **KaaL File Explorer v2.4.0** (MIT OR Apache-2.0) — built for Linux Wayland/X11 (plus Windows & macOS builds).

Highlights:
- **Greedy Low-TBW I/O:** `FICLONE` reflinks (`0.00 MB` SSD writes at `1,312 MB/s`), identical-sync skipping, sparse hole punching, entropy-adaptive `.zip`, and solid `.tar.zst` (`1,729 MB/s`)
- **Speed:** Opens a 50,000-file directory in **1.91s**
- **Built-in Utilities:** Unmounted USB/SD/HDD & NTFS `ntfsfix` recovery, cache cleaner, min-heap large-file scanner, SHA-256 inspector, embedded terminal, encrypted LAN Airdrop, auto GitHub ops, and Studio (Audio/Video Noise Cancellation, nonlinear video editor, OBS capture/mixer)
- **Install:** Arch `.pkg.tar.zst` / `[kaal]` pacman repo, AppImage, `.deb`, portable `.tar.gz`, source `./installer.sh`

Downloads & benchmarks: https://kaal581993.github.io/KAAL-FILE-EXPLORER/
```

### `r/kde`
**Title:** `Built a KDE-friendly Rust + Qt 6 file explorer with .colors theme support, KIO service menus, dual-pane split view, 50k files in 1.91s, and a built-in Noise Cancel + OBS Studio`

```markdown
If you love KDE Dolphin's layout, `.colors` schemes, and KIO service menus but want to try a Rust + Qt 6/QML alternative with built-in Low-TBW CoW copy (`0.00 MB` SSD writes), check out **KaaL File Explorer v2.4.0**.

It supports adaptive Plasma themes & icon packs, dual-pane split view (`F3`), Inspector (`F11`), embedded terminal (`Shift+F4`), folder color tags & 5-star ratings, customizable key bindings in Preferences, SHA-256 auto-updater daemon, and an integrated Studio (Docs/PDF/EPUB/Images + Audio/Video Noise Cancellation + OBS-style capture & mixer).

Benchmarks (same KDE Plasma Wayland machine):
- 50,000-file directory load: **1,909 ms** (Dolphin baseline: `2,010 ms`)
- Same-FS CoW batch copy (114.1 MB): **87 ms / 0.00 MB TBW**

GitHub: https://github.com/Kaal581993/KAAL-FILE-EXPLORER
```
