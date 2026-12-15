# Root Cause Analysis (RCA): Application Not Opening / Running Headless Ghost Processes

**Date:** 2026-12-15  
**Affected Component:** KaaL File Explorer (`kaaal-file-explorer`)  
**Fixed Version:** `v2.2.1`

---

## 1. Incident Summary

Launching **KaaL File Explorer** from the desktop launcher (`plasmashell`) or shell appeared to do nothing (no window opened), while leaving multiple headless background ("ghost") processes running indefinitely on the system:

- **Observed ghost processes (`ps aux`):**
  - PID `8333` — `/usr/local/bin/kaaal-file-explorer-bin` (started `18:39`, `1586` open FDs)
  - PID `8475` — `/usr/local/bin/kaaal-file-explorer-bin` (started `18:39`, `1608` open FDs)
  - PID `14881` — `/usr/local/bin/kaaal-file-explorer-bin` (started `19:08`, `1980` open FDs)
- All three processes were blocked in `poll_schedule_timeout` inside the Qt event loop with zero visible windows.

---

## 2. Timeline & Evidence (`journalctl --user` & System State)

1. **Stale System Binary & Desktop/Service Files (`Dec 11 00:23`)**
   - `/usr/local/bin/kaaal-file-explorer-bin` (`2,018,192` bytes, `v0.1.0`) and `/usr/local/bin/kaaal-file-explorer` were installed on `Dec 11 00:23` alongside `/usr/local/share/applications/kaaal-file-explorer.desktop` and `/usr/local/lib/systemd/user/kaaal-file-explorer.service`.
   - Later development updated the repository and local build to `v2.2.0` (`target/release/kaaal-file-explorer`, `8,741,920` bytes, `Dec 13 02:05`), which was never reinstalled to `/usr/local/bin` or `~/.local/bin`.

2. **Launch Attempts on `Dec 15` (`18:39:09`, `18:39:23`, `19:08:35`)**
   ```text
   plasmashell[1789]: Cannot activate "kaaal-file-explorer" doesn't have enough '.' for a well-formed service name
   kaaal-file-explorer[14881]: INFO kaaal_file_explorer: Starting KaaL File Explorer v0.1.0
   kaaal-file-explorer[14881]: INFO kaaal_file_explorer: Configuration loaded
   kaaal-file-explorer-bin[14881]: QQmlApplicationEngine failed to load component
   kaaal-file-explorer-bin[14881]: qrc:/main.qml: No such file or directory
   kaaal-file-explorer[14881]: INFO kaaal_file_explorer: QML loaded successfully, starting event loop
   ```

3. **Shutdown & File Descriptor Inspection**
   - `ls -l /proc/8333/fd` (and `8475`, `14881`, plus `target/release/kaaal-file-explorer` `v2.2.0` at `1921` FDs) revealed thousands of leaked open file descriptors pointing to `/proc/<pid>/stat`.
   - `journalctl` from `Dec 13` showed shutdown errors (`qrc:/main.qml:...: TypeError: Cannot read property '...' of null`) when closing the `v2.2.0` binary.
   - `systemctl --user status kaaal-file-explorer` reported:
     `ReadWritePaths= path is not absolute, ignoring: ~/.config/kaal`
     `ReadWritePaths= path is not absolute, ignoring: ~/.local/share/kaaal-file-explorer`

---

## 3. Root Causes

### Root Cause 1 (Primary): Stale `v0.1.0` Install Failing QML Load & Entering Event Loop Headless
- `/usr/local/bin/kaaal-file-explorer-bin` (`v0.1.0`) failed to resolve `qrc:/main.qml` (`qrc:/main.qml: No such file or directory`).
- That `v0.1.0` build did **not** verify that `QQmlApplicationEngine` actually instantiated a root window before calling `engine.exec()`. It logged `"QML loaded successfully, starting event loop"` unconditionally and entered `engine.exec()` with zero windows, creating a headless ghost process on every launch attempt.

### Root Cause 2: Massive `/proc/<pid>/stat` File Descriptor Leak (`src/fs/mod.rs`)
- `SdHealthMonitor` (`src/fs/mod.rs`) stored an unused `system: sysinfo::System` field initialized with `System::new_all()` at startup and refreshed via `self.system.refresh_all()` in `scan_devices()`.
- In `sysinfo` `0.30`, `System::new_all()` / `refresh_all()` opens and retains `/proc/<pid>/stat` file descriptors for every running process on the host (~`1,600–1,980` open FDs per instance), even though `self.system` was never read anywhere in the codebase. This affected both `v0.1.0` and `v2.2.0`.

### Root Cause 3: Broken Desktop Entry & Systemd/D-Bus Service Configuration
- The installed `/usr/local/share/applications/kaaal-file-explorer.desktop` and `/usr/local/share/applications/kaaal-file-chooser.desktop` (and `/usr/share/applications/kaaal-file-explorer.desktop`) set `DBusActivatable=true` without a reverse-DNS desktop ID or D-Bus `org.freedesktop.Application` handler, causing `plasmashell` to emit:
  `Cannot activate "kaaal-file-explorer" doesn't have enough '.' for a well-formed service name`
  before falling back to `Exec`.
- `data/kaaal-file-explorer.service` (and `/usr/local/lib/systemd/user/kaaal-file-explorer.service`) specified `Type=dbus` and `BusName=org.shani.FileManager`, even though the binary never acquires `org.shani.FileManager` on the session D-Bus, causing systemd activation to hang waiting for the bus name and restart on timeout.
- `data/kaaal-file-explorer.service` also used non-absolute `~` paths in `ReadWritePaths=~/.config/kaal ~/.local/share/kaaal-file-explorer` (ignored by systemd) alongside `ProtectHome=read-only` (which conflicts with a file manager writing in `$HOME`) and hardcoded `XDG_CURRENT_DESKTOP=shani`.

### Root Cause 4: QML Engine Drop Order on Exit (`src/main.rs`) & Loader Cleanup (`qml/main.qml`)
- In `src/main.rs`, `engine = QmlEngine::new()` was declared *before* `bridge` and the 9 `SimpleListModel` instances. Because Rust drops locals in reverse declaration order, `bridge` and all models were destroyed *before* `engine`, causing QML teardown to dereference destroyed `appBridge`/model context objects (`TypeError: Cannot read property '...' of null`).
- In `qml/main.qml`, closing the main `ApplicationWindow` while `studioLoader` held an inactive/hidden `StudioWindow` did not explicitly deactivate `studioLoader`.

---

## 4. Remediation & Fixes Applied

1. **Terminated existing ghost processes:** Stopped PIDs `8333`, `8475`, and `14881`.
2. **Eliminated `/proc/<pid>/stat` FD leak (`src/fs/mod.rs`):** Removed the unused `sysinfo::System` field, `System::new_all()`, and `self.system.refresh_all()` from `SdHealthMonitor`, leaving only `sysinfo::Disks`.
3. **Fixed shutdown drop order (`src/main.rs`):** Moved `QmlEngine::new()` initialization after `bridge` and all list models so `engine` is dropped first on exit while QML context properties remain valid. Also preserved the `ping()` instantiation check so failed QML loads always abort instead of running headless.
4. **Added window-close Studio cleanup (`qml/main.qml`):** Added `onClosing` handler on `ApplicationWindow` to deactivate `studioLoader` when `StudioWindow` is not visible.
5. **Fixed systemd user unit & installer (`data/kaaal-file-explorer.service`, `installer.sh`, `create-appimage.sh`):**
   - Changed service `Type=dbus` + `BusName=org.shani.FileManager` to `Type=simple`.
   - Replaced `QT_QPA_PLATFORM=wayland` with `wayland;xcb` and removed hardcoded `XDG_CURRENT_DESKTOP=shani` / `ProtectHome=read-only` / invalid `~` `ReadWritePaths`.
   - Updated `installer.sh` to patch `ExecStart` in `kaaal-file-explorer.service` for the target `$INSTALL_PREFIX` and synced version metadata to `2.2.1` (`Cargo.toml`, `CMakeLists.txt`, `installer.sh`, `create-appimage.sh`).
6. **Updated local user-prefix installation (`~/.local`):** Installed the rebuilt `v2.2.1` binary, wrapper (`kaaal-file-explorer`), QML assets, icons, desktop files (without `DBusActivatable=true`), and systemd user unit into `~/.local/` (which precedes `/usr/local` in `PATH` and `XDG_DATA_DIRS`).

---

## 5. Verification

- `cargo test --lib`: `12 passed; 0 failed` (`0.01s`).
- `cargo build --release --bin kaaal-file-explorer`: Compiled cleanly as `kaaal-file-explorer v2.2.1`.
- Runtime FD check on `v2.2.1` (`./target/release/kaaal-file-explorer` and `/home/kaal/.local/bin/kaaal-file-explorer`): Open file descriptors dropped from `1,921` (`v2.2.0`) / `1,586–1,980` (`v0.1.0`) to **`42`** (eliminating ~1,880 leaked `/proc/<pid>/stat` FDs).
- Launch & desktop integration: `QML loaded and window instantiated, starting event loop` with sharing servers (`0.0.0.0:8765`, `0.0.0.0:8766`) and mDNS active; KDE desktop cache refreshed via `kbuildsycoca6`.
- System-wide `/usr/local` note: `/usr/local/bin/kaaal-file-explorer-bin` and `/usr/local/lib/systemd/user/kaaal-file-explorer.service` are owned by `root` (and `sudo` required an interactive password), so `~/.local` (`~/.local/bin/kaaal-file-explorer` and `~/.local/share/applications/kaaal-file-explorer.desktop`, which take precedence in `PATH` and `XDG_DATA_DIRS`) was updated immediately. Run `sudo ./installer.sh --skip-deps --skip-build install` if you also want to overwrite `/usr/local`.
