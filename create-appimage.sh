#!/bin/bash
set -euo pipefail

# Build portable AppImage for KaaL File Explorer
APP_NAME="kaaal-file-explorer"
VERSION="${VERSION:-2.2.1}"
ARCH="${ARCH:-$(uname -m)}"
BUNDLE_QT="${BUNDLE_QT:-false}"

if [ ! -f "target/release/${APP_NAME}" ]; then
    echo "Release binary missing; building..."
    cargo build --release --bin "${APP_NAME}"
fi

APPDIR="${APP_NAME}.AppDir"
rm -rf "${APPDIR}"
mkdir -p "${APPDIR}/usr/bin"
mkdir -p "${APPDIR}/usr/share/applications"
mkdir -p "${APPDIR}/usr/share/icons/hicolor/scalable/apps"
mkdir -p "${APPDIR}/usr/share/icons/hicolor/48x48/apps"
mkdir -p "${APPDIR}/usr/share/icons/hicolor/128x128/apps"
mkdir -p "${APPDIR}/usr/share/icons/hicolor/256x256/apps"
mkdir -p "${APPDIR}/usr/share/kaaal-file-explorer/qml"

cp "target/release/${APP_NAME}" "${APPDIR}/usr/bin/"
cp -r qml/* "${APPDIR}/usr/share/kaaal-file-explorer/qml/"
cp data/kaaal-file-explorer.desktop.in "${APPDIR}/${APP_NAME}.desktop"
cp data/kaaal-file-explorer.desktop.in "${APPDIR}/usr/share/applications/${APP_NAME}.desktop"
cp data/icons/hicolor/scalable/apps/kaaal-file-explorer.svg "${APPDIR}/${APP_NAME}.svg"
cp data/icons/hicolor/256x256/apps/kaaal-file-explorer.png "${APPDIR}/.DirIcon"
cp data/icons/hicolor/scalable/apps/kaaal-file-explorer*.svg "${APPDIR}/usr/share/icons/hicolor/scalable/apps/"
for sz in 48x48 128x128 256x256; do
    cp "data/icons/hicolor/${sz}/apps/kaaal-file-explorer.png" "${APPDIR}/usr/share/icons/hicolor/${sz}/apps/"
done

sed -i 's|Exec=kaaal-file-explorer %U|Exec=kaaal-file-explorer %U|' "${APPDIR}/${APP_NAME}.desktop"
sed -i 's|Icon=kaaal-file-explorer|Icon=kaaal-file-explorer|' "${APPDIR}/${APP_NAME}.desktop"

if [ "${BUNDLE_QT}" = "true" ]; then
    LINUXDEPLOY="linuxdeploy-${ARCH}.AppImage"
    PLUGIN_QT="linuxdeploy-plugin-qt-${ARCH}.AppImage"
    if [ ! -x "${LINUXDEPLOY}" ]; then
        wget -q "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/${LINUXDEPLOY}" -O "${LINUXDEPLOY}"
        chmod +x "${LINUXDEPLOY}"
    fi
    if [ ! -x "${PLUGIN_QT}" ]; then
        wget -q "https://github.com/linuxdeploy/linuxdeploy-plugin-qt/releases/download/continuous/${PLUGIN_QT}" -O "${PLUGIN_QT}"
        chmod +x "${PLUGIN_QT}"
    fi
    export APPIMAGE_EXTRACT_AND_RUN=1
    export QML_SOURCES_PATHS="${PWD}/qml"
    export OUTPUT="${APP_NAME}-${VERSION}-${ARCH}.AppImage"
    ./"${LINUXDEPLOY}" --appimage-extract-and-run --appdir "${APPDIR}" --plugin qt --output appimage
else
    cat > "${APPDIR}/AppRun" << 'APPEND'
#!/bin/bash
HERE="$(dirname "$(readlink -f "$0")")"
export QML2_IMPORT_PATH="${HERE}/usr/share/kaaal-file-explorer/qml:/usr/lib/qt6/qml:${QML2_IMPORT_PATH:-}"
export QT_QPA_PLATFORM="${QT_QPA_PLATFORM:-wayland;xcb}"
export LD_LIBRARY_PATH="${HERE}/usr/lib:${LD_LIBRARY_PATH:-}"
exec "${HERE}/usr/bin/kaaal-file-explorer" "$@"
APPEND
    chmod +x "${APPDIR}/AppRun"

    if [ ! -x "appimagetool" ]; then
        wget -q "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-${ARCH}.AppImage" -O appimagetool
        chmod +x appimagetool
    fi
    ARCH="${ARCH}" ./appimagetool --appimage-extract-and-run "${APPDIR}" "${APP_NAME}-${VERSION}-${ARCH}.AppImage"
fi

echo "AppImage created: ${APP_NAME}-${VERSION}-${ARCH}.AppImage"
