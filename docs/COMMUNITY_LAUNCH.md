# Community Launch & Package Registry Submission Kit

This guide provides ready-to-submit snippets for curated lists, package registries, and launch posts once `v0.1.0` CI release artifacts are built.

---

## 1. Curated GitHub Lists (PR Snippets)

### `awesome-rust` (`Applications -> File managers`)
```markdown
- [KaaL File Explorer](https://github.com/Kaal581993/KAAL-FILE-EXPLORER) - Cross-platform Rust + Qt 6/QML file explorer featuring native Wayland rendering, Dolphin-inspired split view/terminal/inspector, encrypted LAN Airdrop, system cleaners, and an All-in-One Studio.
```

### `awesome-qt` (`Applications / Utilities`)
```markdown
- [KaaL File Explorer](https://github.com/Kaal581993/KAAL-FILE-EXPLORER) - Hardware-accelerated Qt 6 / QML desktop file manager backed by Rust (`qmetaobject`, `tokio`, `ring`, `QtMultimedia`, `QtQuick.Pdf`) for Linux Wayland, macOS, and Windows.
```

### `awesome-wayland` (`File Managers`)
```markdown
- [KaaL File Explorer](https://github.com/Kaal581993/KAAL-FILE-EXPLORER) - Wayland-native Rust + Qt 6/QML file explorer with adaptive system icons, split pane, embedded terminal, encrypted LAN sharing, and built-in document/media studio.
```

---

## 2. Targeted Launch Posts

### `r/rust` & Lobsters
**Title:** `Show r/rust: KaaL File Explorer — a 7.3 MB Rust + Qt 6/QML file manager, LAN Airdrop & All-in-One Studio (~0.25% idle CPU, 50k files in 2.6s)`

Key talking points:
- Built in Rust (`qmetaobject` + `tokio` + `aes-gcm` + `mdns-sd` + `image`) with embedded Qt 6/QML UI (`7.3 MB` stripped LTO binary, zero Electron/Chromium).
- **Lazy-loaded QML architecture**: `StudioWindow.qml` (`QtMultimedia`/FFmpeg + `QtQuick.Pdf`) stays unloaded behind a QML `Loader` until opened; Tokio mDNS/TLS listeners park on kernel epoll/kqueue (`0.25%` idle CPU).
- Real Wayland benchmarks on Linux (`i7-10510U`, 50,000 files): `2,612 ms` load+settle vs KDE Dolphin `2,621 ms`, `1,507 ms` Home cold start vs Dolphin `2,013 ms`.
- Video walkthrough: `docs/videos/workflow.mp4`

### `r/kde` & `r/linux`
**Title:** `KaaL File Explorer v0.1.0 — Wayland-native Rust + Qt6 explorer with Dolphin Split View, Inspector/Checksums, Cache Cleaner & All-in-One Studio`

Key talking points:
- Native Plasma Wayland shell integration (auto-disables `FramelessWindowHint` on Wayland compositors so windows render natively without ghost/headless state).
- Respects `kdeglobals` / GTK theme & system icon packs automatically (`Breeze`, `Papirus`, `Adwaita`, or built-in KaaL gradient SVGs).
- Includes Dolphin's Dual-Pane Split View (`F3`), Metadata + MD5/SHA-256 Inspector (`F11`), Embedded Terminal (`Shift+F4`), Cache Cleaner with review-before-delete, Large Files Scanner, Orphan/App Uninstaller (`pacman -Qdtq`/Flatpak/`deborphan`), and All-in-One Docs/PDF/EPUB/Krita-Image/FFmpeg-Video Studio.

### Hacker News (`Show HN`)
**Title:** `Show HN: KaaL File Explorer – Native Rust + Qt 6 file manager, LAN Airdrop, and Studio (7.3 MB binary)`

---

## 3. Package Registry Publishing Commands

- **AUR (`kaaal-file-explorer-bin` & `kaaal-file-explorer-git`)**:
  Push `packaging/aur/kaaal-file-explorer-{bin,git}/{PKGBUILD,.SRCINFO}` after updating `sha256sums` from `SHA256SUMS.txt` attached to the `v0.1.0` GitHub Release.
- **WinGet**: Update `InstallerSha256` in `packaging/winget/Kaal581993.KaaLFileExplorer.yaml` from the Windows zip release and open a PR to `microsoft/winget-pkgs` (`manifests/k/Kaal581993/KaaLFileExplorer/0.1.0/`).
- **Scoop**: Update `hash` in `packaging/scoop/kaaal-file-explorer.json` and submit to your bucket / `ScoopInstaller/Extras`.
- **Homebrew**: Tap/PR `packaging/homebrew/kaaal-file-explorer.rb` to `homebrew-cask`.
- **crates.io**:
  ```bash
  cargo publish --dry-run
  cargo publish
  ```
