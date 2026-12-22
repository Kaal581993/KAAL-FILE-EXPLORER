#!/bin/bash
# KaaL File Explorer - Universal Installer for Shani OS
# Supports: Arch, Ubuntu/Debian, Fedora, openSUSE, NixOS, Alpine

set -euo pipefail

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

# Configuration
APP_NAME="kaaal-file-explorer"
VERSION="2.5.0"
INSTALL_PREFIX="${INSTALL_PREFIX:-/usr/local}"
BUILD_TYPE="${BUILD_TYPE:-Release}"
BUILD_DIR="${BUILD_DIR:-build}"
JOBS="${JOBS:-$(nproc)}"
SKIP_BUILD="${SKIP_BUILD:-false}"
SKIP_DEPS="${SKIP_DEPS:-false}"
FORCE="${FORCE:-false}"

# Detect distribution
detect_distro() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        DISTRO_ID="${ID:-unknown}"
        DISTRO_VERSION="${VERSION_ID:-unknown}"
    else
        DISTRO_ID="unknown"
        DISTRO_VERSION="unknown"
    fi
}

# Logging functions
log_info() { echo -e "${BLUE}[INFO]${NC} $*"; }
log_success() { echo -e "${GREEN}[SUCCESS]${NC} $*"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $*"; }
log_error() { echo -e "${RED}[ERROR]${NC} $*"; }
log_step() { echo -e "${CYAN}[STEP]${NC} $*"; }

# Check if running as root for system install
check_root() {
    if [ "$INSTALL_PREFIX" = "/usr/local" ] || [ "$INSTALL_PREFIX" = "/usr" ]; then
        if [ "$EUID" -ne 0 ]; then
            log_warn "System-wide install ($INSTALL_PREFIX) requires root. Run with sudo or use INSTALL_PREFIX=~/.local."
            exit 1
        fi
    fi
}

# Install dependencies
install_deps() {
    if [ "$SKIP_DEPS" = "true" ]; then
        log_info "Skipping dependency installation (SKIP_DEPS=true)"
        return
    fi

    log_step "Installing build dependencies for $DISTRO_ID..."
    
    case "$DISTRO_ID" in
        arch|manjaro|endeavouros|garuda)
            sudo pacman -Sy --needed --noconfirm \
                cmake cargo rust pkg-config \
                qt6-base qt6-declarative qt6-svg qt6-multimedia qt6-multimedia-ffmpeg \
                qt6-webengine ffmpeg poppler \
                openssl systemd libxkbcommon wayland
            ;;
        ubuntu|debian|pop|linuxmint|elementary)
            sudo apt update
            sudo apt install -y \
                cmake cargo rustc pkg-config \
                qt6-base-dev qt6-declarative-dev \
                qt6-quick-controls2-dev qt6-svg-dev qt6-multimedia-dev qt6-pdf-dev \
                ffmpeg poppler-utils \
                libssl-dev libudev-dev libxkbcommon-dev wayland
            ;;
        fedora|rhel|centos|rocky|alma)
            sudo dnf install -y \
                cmake cargo rust pkg-config \
                qt6-qtbase-devel qt6-qtdeclarative-devel \
                qt6-qtquickcontrols2-devel qt6-qtsvg-devel qt6-qtmultimedia-devel qt6-qtpdf-devel \
                ffmpeg poppler-utils \
                openssl-devel systemd-devel libxkbcommon-devel wayland
            ;;
        opensuse*)
            sudo zypper install -y \
                cmake cargo rust pkg-config \
                qt6-base-devel qt6-declarative-devel \
                qt6-quickcontrols2-devel qt6-qtsvg-devel qt6-multimedia-devel qt6-pdf-devel \
                ffmpeg poppler-tools \
                libopenssl-devel systemd-devel libxkbcommon-devel wayland
            ;;
        nixos)
            log_warn "NixOS detected. Use nix-shell or flake for dependencies."
            log_info "Run: nix-shell -p cmake cargo rust qt6.qtbase qt6.qtdeclarative qt6.qtquickcontrols2 qt6.qtsvg openssl systemd libxkbcommon wayland"
            ;;
        alpine)
            sudo apk add \
                cmake cargo rust pkgconf \
                qt6-qtbase-dev qt6-qtdeclarative-dev \
                qt6-qtquickcontrols2-dev qt6-qtsvg-dev qt6-qtmultimedia-dev qt6-qtwebengine-dev \
                ffmpeg poppler-utils \
                openssl-dev udev libxkbcommon-dev wayland
            ;;
        *)
            log_warn "Unknown distribution: $DISTRO_ID"
            log_info "Please install manually: cmake, cargo, rust, pkg-config, qt6-base, qt6-declarative, qt6-quickcontrols2, qt6-svg, openssl, systemd"
            ;;
    esac
    
    log_success "Dependencies installed"
}

# Build the project
build_project() {
    if [ "$SKIP_BUILD" = "true" ]; then
        log_info "Skipping build (SKIP_BUILD=true)"
        return
    fi
    
    log_step "Building KaaL File Explorer (Rust + qmetaobject)..."
    
    # Build Rust binary with embedded QML resources
    cargo build --release --bin kaaal-file-explorer
    
    log_success "Build complete"
}

# Install files
install_files() {
    log_step "Installing to $INSTALL_PREFIX..."
    
    # Install binary
    install -Dm755 "target/release/kaaal-file-explorer" "$INSTALL_PREFIX/bin/kaaal-file-explorer-bin"
    
    # Install wrapper script
    install -Dm755 "kaaal-file-explorer.sh" "$INSTALL_PREFIX/bin/kaaal-file-explorer"
    
    # Install QML files
    install -dm755 "$INSTALL_PREFIX/share/kaaal-file-explorer/qml"
    cp -r qml/* "$INSTALL_PREFIX/share/kaaal-file-explorer/qml/"
    
    # Install desktop files
    install -dm755 "$INSTALL_PREFIX/share/applications"
    install -m644 data/kaaal-file-explorer.desktop.in "$INSTALL_PREFIX/share/applications/kaaal-file-explorer.desktop"
    install -m644 data/kaaal-file-chooser.desktop.in "$INSTALL_PREFIX/share/applications/kaaal-file-chooser.desktop"
    
    # Fix desktop file paths
    sed -i "s|Exec=kaaal-file-explorer %U|Exec=$INSTALL_PREFIX/bin/kaaal-file-explorer %U|" "$INSTALL_PREFIX/share/applications/kaaal-file-explorer.desktop"
    sed -i "s|Exec=kaaal-file-explorer --new-window|Exec=$INSTALL_PREFIX/bin/kaaal-file-explorer --new-window|" "$INSTALL_PREFIX/share/applications/kaaal-file-explorer.desktop"
    sed -i "s|Exec=kaaal-file-explorer --chooser %U|Exec=$INSTALL_PREFIX/bin/kaaal-file-explorer --chooser %U|" "$INSTALL_PREFIX/share/applications/kaaal-file-chooser.desktop"
    
    # Install icons
    install -dm755 "$INSTALL_PREFIX/share/icons/hicolor"
    cp -r data/icons/hicolor/* "$INSTALL_PREFIX/share/icons/hicolor/"
    
    # Install MIME types
    install -dm755 "$INSTALL_PREFIX/share/mime/packages"
    install -m644 data/kaaal-file-explorer.xml "$INSTALL_PREFIX/share/mime/packages/kaaal-file-explorer.xml"
    
    # Install D-Bus service
    install -dm755 "$INSTALL_PREFIX/share/dbus-1/services"
    install -m644 data/org.shani.FileManager.service "$INSTALL_PREFIX/share/dbus-1/services/org.shani.FileManager.service"
    sed -i "s|Exec=/usr/local/bin/kaaal-file-explorer|Exec=$INSTALL_PREFIX/bin/kaaal-file-explorer|" "$INSTALL_PREFIX/share/dbus-1/services/org.shani.FileManager.service"
    
    # Install systemd user services
    install -dm755 "$INSTALL_PREFIX/lib/systemd/user"
    install -m644 data/kaaal-file-explorer.service "$INSTALL_PREFIX/lib/systemd/user/kaaal-file-explorer.service"
    sed -i "s|ExecStart=/usr/local/bin/kaaal-file-explorer|ExecStart=$INSTALL_PREFIX/bin/kaaal-file-explorer|" "$INSTALL_PREFIX/lib/systemd/user/kaaal-file-explorer.service"
    install -m644 data/kaaal-file-explorer-updater.service "$INSTALL_PREFIX/lib/systemd/user/kaaal-file-explorer-updater.service"
    sed -i "s|ExecStart=/usr/local/bin/kaaal-file-explorer|ExecStart=$INSTALL_PREFIX/bin/kaaal-file-explorer|" "$INSTALL_PREFIX/lib/systemd/user/kaaal-file-explorer-updater.service"
    
    # Install Shani OS integration files
    if [ -d "/usr/share/shani-shell" ] || [ -d "$INSTALL_PREFIX/share/shani-shell" ]; then
        log_info "Installing Shani OS integration..."
        install -dm755 "$INSTALL_PREFIX/share/shani-shell/Modules/Files"
    fi
    
    log_success "Files installed"
}

# Post-install hooks
post_install() {
    log_step "Running post-install hooks..."
    
    # Update desktop database
    if command -v update-desktop-database &> /dev/null; then
        update-desktop-database "$INSTALL_PREFIX/share/applications" 2>/dev/null || true
    fi
    
    # Update MIME database
    if command -v update-mime-database &> /dev/null; then
        update-mime-database "$INSTALL_PREFIX/share/mime" 2>/dev/null || true
    fi
    
    # Update icon cache
    if command -v gtk-update-icon-cache &> /dev/null; then
        gtk-update-icon-cache -f "$INSTALL_PREFIX/share/icons/hicolor" 2>/dev/null || true
    fi
    
    # Reload systemd user daemon
    if command -v systemctl &> /dev/null; then
        systemctl --user daemon-reload 2>/dev/null || true
    fi
    
    log_success "Post-install complete"
}

# Create AppImage
create_appimage() {
    log_step "Creating AppImage..."
    
    local APPDIR="${APP_NAME}.AppDir"
    rm -rf "$APPDIR"
    mkdir -p "$APPDIR/usr/bin"
    mkdir -p "$APPDIR/usr/share/applications"
    mkdir -p "$APPDIR/usr/share/icons/hicolor/scalable/apps"
    mkdir -p "$APPDIR/usr/share/kaaal-file-explorer/qml"
    
    # Copy binary
    cp "target/release/kaaal-file-explorer" "$APPDIR/usr/bin/kaaal-file-explorer"
    
    # Copy QML files
    cp -r qml/* "$APPDIR/usr/share/kaaal-file-explorer/qml/"
    
    # Copy desktop file
    cp data/kaaal-file-explorer.desktop.in "$APPDIR/kaaal-file-explorer.desktop"
    
    # Copy icon
    cp data/icons/hicolor/scalable/apps/kaaal-file-explorer.svg "$APPDIR/kaaal-file-explorer.svg"
    
    # Create AppRun
    cat > "$APPDIR/AppRun" << 'EOF'
#!/bin/bash
export QML2_IMPORT_PATH="${APPDIR}/usr/share/kaaal-file-explorer/qml:/usr/lib/qt6/qml:${QML2_IMPORT_PATH}"
export QT_QPA_PLATFORM="${QT_QPA_PLATFORM:-wayland;xcb}"
export LD_LIBRARY_PATH="${APPDIR}/usr/lib:${LD_LIBRARY_PATH}"

exec "${APPDIR}/usr/bin/kaaal-file-explorer" "$@"
EOF
    chmod +x "$APPDIR/AppRun"
    
    # Download appimagetool
    if [ ! -f "appimagetool" ]; then
        ARCH=$(uname -m)
        wget -q "https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-${ARCH}.AppImage" -O appimagetool
        chmod +x appimagetool
    fi
    
    # Create AppImage
    ./appimagetool "$APPDIR" "${APP_NAME}-${VERSION}-$(uname -m).AppImage"
    
    log_success "AppImage created: ${APP_NAME}-${VERSION}-$(uname -m).AppImage"
}

# Uninstall
uninstall() {
    log_step "Uninstalling KaaL File Explorer..."
    
    rm -f "$INSTALL_PREFIX/bin/kaaal-file-explorer"
    rm -f "$INSTALL_PREFIX/bin/kaaal-file-explorer-bin"
    rm -rf "$INSTALL_PREFIX/share/kaaal-file-explorer"
    rm -f "$INSTALL_PREFIX/share/applications/kaaal-file-explorer.desktop"
    rm -f "$INSTALL_PREFIX/share/applications/kaaal-file-chooser.desktop"
    rm -f "$INSTALL_PREFIX/share/dbus-1/services/org.shani.FileManager.service"
    rm -f "$INSTALL_PREFIX/lib/systemd/user/kaaal-file-explorer.service"
    rm -f "$INSTALL_PREFIX/share/mime/packages/kaaal-file-explorer.xml"
    
    # Remove icons
    find "$INSTALL_PREFIX/share/icons/hicolor" -name "*kaaal*" -delete 2>/dev/null || true
    
    post_install
    
    log_success "Uninstalled"
}

# Show help
show_help() {
    cat << EOF
KaaL File Explorer Installer for Shani OS

Usage: $0 [OPTIONS] [COMMAND]

Commands:
    install       Build and install (default)
    uninstall     Remove installed files
    build         Only build, don't install
    appimage      Create AppImage
    deps          Install dependencies only

Options:
    --prefix PATH     Install prefix (default: /usr/local)
    --build-type TYPE Build type: Release, Debug (default: Release)
    --jobs N          Parallel jobs (default: nproc)
    --skip-build      Skip building, use existing artifacts
    --skip-deps       Skip dependency installation
    --force           Force overwrite existing files
    -h, --help        Show this help

Environment variables:
    INSTALL_PREFIX    Installation prefix
    BUILD_TYPE        Build type (Release/Debug)
    BUILD_DIR         Build directory
    JOBS              Parallel jobs
    SKIP_BUILD        Skip build step
    SKIP_DEPS         Skip dependency installation

Examples:
    # System-wide install (requires sudo)
    sudo ./installer.sh

    # User install
    INSTALL_PREFIX=~/.local ./installer.sh --skip-deps

    # Create AppImage
    ./installer.sh appimage

    # Build only
    ./installer.sh build

    # Uninstall
    sudo ./installer.sh uninstall
EOF
}

# Main
main() {
    local command="${1:-install}"
    
    case "$command" in
        -h|--help|help)
            show_help
            exit 0
            ;;
        install)
            detect_distro
            check_root
            install_deps
            build_project
            install_files
            post_install
            log_success "KaaL File Explorer installed successfully!"
            log_info "Run 'kaaal-file-explorer' to start"
            ;;
        uninstall)
            detect_distro
            check_root
            uninstall
            ;;
        build)
            detect_distro
            install_deps
            build_project
            ;;
        appimage)
            detect_distro
            install_deps
            build_project
            create_appimage
            ;;
        deps)
            detect_distro
            install_deps
            ;;
        *)
            log_error "Unknown command: $command"
            show_help
            exit 1
            ;;
    esac
}

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --prefix)
            INSTALL_PREFIX="$2"
            shift 2
            ;;
        --build-type)
            BUILD_TYPE="$2"
            shift 2
            ;;
        --jobs)
            JOBS="$2"
            shift 2
            ;;
        --skip-build)
            SKIP_BUILD="true"
            shift
            ;;
        --skip-deps)
            SKIP_DEPS="true"
            shift
            ;;
        --force)
            FORCE="true"
            shift
            ;;
        -h|--help)
            show_help
            exit 0
            ;;
        *)
            break
            ;;
    esac
done

main "$@"
