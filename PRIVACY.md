# Privacy Policy — KaaL File Explorer

**Effective Date:** January 1, 2027
**Publisher:** Viral Prajapati (Knowledge Access Autonomous Labs)
**Product:** KaaL File Explorer (Linux, Windows, macOS)
**Repository:** https://github.com/Kaal581993/KAAL-FILE-EXPLORER
**Canonical Web URL:** https://kaal581993.github.io/KAAL-FILE-EXPLORER/privacy.html

## 1. Overview

KaaL File Explorer is a local-first, open-source (`MIT OR Apache-2.0`) desktop file manager, utility suite, and media/document studio. **We do not operate tracking servers, collect telemetry or analytics, display ads, sell personal data, or transmit your files or recordings to the developer.**

All file management, search, duplicate detection, document editing, image editing, audio/video noise cancellation, and recording operations execute locally on your device unless you explicitly invoke an external network feature described below.

## 2. Capture & Audio Data (Explorer Studio & OBS-Style Capture)

When you explicitly use Explorer Studio's Capture, Audio, Video, or OBS-style Mixer features, KaaL File Explorer may access:

- **Microphone & desktop audio inputs** (for recording, live monitoring, noise cancellation, EQ/DSP, and audio editing)
- **Screen/display capture** (for screenshots and screen recording)
- **Webcam/camera devices** (for optional picture-in-picture capture when enabled)

**How this data is handled:**
- Devices are accessed **only** when you click to refresh devices, preview/audition, capture a screenshot, record, or stream.
- Noise cancellation (`afftdn`, `anlmdn`, Hybrid via FFmpeg) and all audio/video DSP run **locally on your computer**.
- Recordings and screenshots are saved **only** to the local save folder you configure (for example, your `Videos` folder). Nothing is uploaded to the developer or any third party.
- If you explicitly choose to stream to a user-provided destination URL (such as an RTMP server), audio/video is sent directly from your device to that destination and is governed by that destination's privacy policy.

## 3. Local Persistence (App-Owned Data Stored on Your Device)

To remember your settings and workflow preferences, KaaL File Explorer stores app-owned files locally inside your OS user configuration/data directories (such as `~/.config/kaal/` and `~/.local/share/kaaal-file-explorer/` on Linux, `%APPDATA%` on Windows, and `~/Library/Application Support/` on macOS):

- General preferences, theme/color scheme overrides, icon pack choice, and toolbar profiles
- Custom keyboard shortcuts (`Key Bindings Configurator`)
- Folder color tags, star ratings, and local item metadata
- OBS-style scene presets and audio/video DSP defaults
- Auto-updater state (last checked version, skipped version, and check interval)
- Optional local diagnostics/logs when run with `--debug`

You may inspect, export, or delete this local data at any time by removing the application configuration directory or uninstalling KaaL File Explorer.

## 4. Local File Access & Document/Media Processing

- File Explorer operations (browsing, copying, compressing, Booster `Ctrl+K` DSL search, XXH3 duplicate detection, cache scanning, batch rename/auto-organize, and document/PDF/EPUB/spreadsheet/image/video editing) process your files **strictly locally** on your machine.
- Drive/USB/SD/NTFS utilities invoke local OS tools (e.g., `udisksctl`, `ntfsfix`) only at your explicit action.

## 5. Optional Network & Account Features

Network communication occurs only for the optional features below:

- **LAN Airdrop Sharing (local network only):** When enabled (disable via Preferences or `--no-sharing`), KaaL File Explorer advertises and discovers peers on your **local area network** using mDNS (`_kaal._tcp`) and transfers user-selected files directly peer-to-peer using **AES-256-GCM** encryption. No file or peer data is routed through developer servers.
- **GitHub Integration (user-initiated):** If you sign in or run Git/GitHub actions, KaaL File Explorer reads local `gh` CLI credentials, SSH keys, or a user-supplied Personal Access Token strictly to send requests directly to `github.com` / `api.github.com` on your behalf. Credentials are never sent to any developer server.
- **Auto-Updater (optional):** When enabled in Preferences (`Updates & Daemon`), KaaL File Explorer requests `https://api.github.com/repos/Kaal581993/KAAL-FILE-EXPLORER/releases/latest` (and `SHA256SUMS.txt` when installing updates) to check for and verify stable releases. GitHub receives standard HTTP request metadata (such as IP address and User-Agent) under GitHub's Privacy Statement. You can disable automatic checks and the background daemon in Preferences.
- **KDE Store / Download Services (user-initiated):** When you browse or search the KDE Store panel, requests are sent directly to `https://api.kde-look.org` under that service's privacy policy.

## 6. Children's Privacy

KaaL File Explorer does not knowingly collect personal information from children or any other users.

## 7. Security

LAN peer-to-peer transfers use AES-256-GCM encryption. Update downloads are verified against SHA-256 checksums before installation. Local files and credentials remain protected by your operating system's user account permissions.

## 8. Changes to This Policy

Material updates to this privacy policy will be published at this URL and committed to the public repository with an updated effective date.

## 9. Contact

If you have questions about this privacy policy or data handling in KaaL File Explorer, please contact:

- **GitHub Issues:** https://github.com/Kaal581993/KAAL-FILE-EXPLORER/issues
- **Email:** viral.prajapati.nmims@gmail.com
