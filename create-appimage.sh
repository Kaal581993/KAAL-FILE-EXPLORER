#!/bin/bash
set -e

# Create AppImage for KaaL File Explorer
APP_NAME="kaaal-file-explorer"
VERSION="0.1.0"
ARCH=$(uname -m)

# Create AppDir structure
APPDIR="${APP_NAME}.AppDir"
rm -rf "${APPDIR}"
mkdir -p "${APPDIR}/usr/bin"
mkdir -p "${APPDIR}/usr/share/applications"
mkdir -p "${APPDIR}/usr/share/icons/hicolor/scalable/apps"
mkdir -p "${APPDIR}/usr/share/kaaal-file-explorer/qml"

# Copy binary
cp target/release/${APP_NAME} "${APPDIR}/usr/bin/"

# Copy QML files
cp -r qml/* "${APPDIR}/usr/share/kaaal-file-explorer/qml/"

# Copy desktop file
cp data/kaaal-file-explorer.desktop.in "${APPDIR}/${APP_NAME}.desktop"

# Copy icon
cp data/icons/hicolor/scalable/apps/kaaal-file-explorer.svg "${APPDIR}/${APP_NAME}.svg"

# Create AppRun script
cat > "${APPDIR}/AppRun" << 'APPEND'
#!/bin/bash
export QML2_IMPORT_PATH="${APPDIR}/usr/share/kaaal-file-explorer/qml:/usr/lib/qt6/qml:${QML2_IMPORT_PATH}"
export QT_QPA_PLATFORM="${QT_QPA_PLATFORM:-wayland;xcb}"
export LD_LIBRARY_PATH="${APPDIR}/usr/lib:${LD_LIBRARY_PATH}"

exec "${APPDIR}/usr/bin/kaaal-file-explorer" "$@"
APPEND

chmod +x "${APPDIR}/AppRun"

# Fix desktop file paths
sed -i 's|Exec=kaaal-file-explorer %U|Exec=kaaal-file-explorer %U|' "${APPDIR}/${APP_NAME}.desktop"
sed -i 's|Icon=kaaal-file-explorer|Icon=kaaal-file-explorer|' "${APPDIR}/${APP_NAME}.desktop"

# Download appimagetool if not present
if [ ! -f "appimagetool" ]; then
    wget -q "https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-${ARCH}.AppImage" -O appimagetool
    chmod +x appimagetool
fi

# Create AppImage
./appimagetool "${APPDIR}" "${APP_NAME}-${VERSION}-${ARCH}.AppImage"

echo "AppImage created: ${APP_NAME}-${VERSION}-${ARCH}.AppImage"
