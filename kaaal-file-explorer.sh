#!/bin/bash
# KaaL File Explorer - Wayland & X11 Launcher Wrapper

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PREFIX_DIR="$(dirname "$SCRIPT_DIR")"

export QML2_IMPORT_PATH="${PREFIX_DIR}/share/kaaal-file-explorer/qml:/usr/local/share/kaaal-file-explorer/qml:/usr/share/kaaal-file-explorer/qml:/usr/lib/qt6/qml:${QML2_IMPORT_PATH:-}"
export QT_QPA_PLATFORM="${QT_QPA_PLATFORM:-wayland;xcb}"

# Shani shell integration (when running under Shani/Niri)
export NIRI_SOCKET="${NIRI_SOCKET:-/run/user/$(id -u)/niri.sock}"
export SHANI_SHELL_SOCKET="${SHANI_SHELL_SOCKET:-/run/user/$(id -u)/shani-shell.sock}"

# Preserve desktop environment for KDE/GNOME/Shani portals
export XDG_CURRENT_DESKTOP="${XDG_CURRENT_DESKTOP:-KDE}"
export XDG_SESSION_DESKTOP="${XDG_SESSION_DESKTOP:-KDE}"

if [ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ]; then
    export DBUS_SESSION_BUS_ADDRESS
fi

exec -a kaaal-file-explorer "${SCRIPT_DIR}/kaaal-file-explorer-bin" "$@"
