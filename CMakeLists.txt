cmake_minimum_required(VERSION 3.20)
project(kaaal-file-explorer
    VERSION 2.5.0
    LANGUAGES CXX
    DESCRIPTION "Universal Linux File Explorer with LAN Airdrop"
)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Enable AUTOMOC for Qt metatypes
set(CMAKE_AUTOMOC ON)
set(CMAKE_AUTORCC ON)
set(CMAKE_AUTOUIC ON)

# Find Qt6
find_package(Qt6 6.5 REQUIRED COMPONENTS Core Gui Qml Quick Network)

# Build type
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release)
endif()

# Output directories
set(CMAKE_RUNTIME_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/bin)
set(CMAKE_LIBRARY_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib)
set(CMAKE_ARCHIVE_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/lib)

# Options
option(BUILD_TESTS "Build tests" ON)
option(ENABLE_LTO "Enable Link Time Optimization" ON)
option(ENABLE_SANITIZERS "Enable sanitizers (debug only)" OFF)

# Compiler flags
if(CMAKE_BUILD_TYPE STREQUAL "Release")
    if(ENABLE_LTO)
        set(CMAKE_INTERPROCEDURAL_OPTIMIZATION TRUE)
    endif()
    add_compile_options(-O3 -DNDEBUG)
else()
    add_compile_options(-O0 -g)
    if(ENABLE_SANITIZERS)
        add_compile_options(-fsanitize=address -fsanitize=undefined)
        add_link_options(-fsanitize=address -fsanitize=undefined)
    endif()
endif()

# Warning flags
add_compile_options(
    -Wall -Wextra -Wpedantic
    -Wno-unused-parameter
    -Wno-deprecated-declarations
)

# Find Rust library
find_library(KAAL_CORE_LIB
    NAMES kaaal_file_explorer
    PATHS ${CMAKE_SOURCE_DIR}/target/release
    PATH_SUFFIXES ""
    NO_DEFAULT_PATH
)

if(NOT KAAL_CORE_LIB)
    message(WARNING "Rust library not found. Run 'cargo build --release --lib' first.")
endif()

# Create imported target for Rust library
add_library(kaaal_core SHARED IMPORTED)
set_target_properties(kaaal_core PROPERTIES
    IMPORTED_LOCATION ${KAAL_CORE_LIB}
    INTERFACE_INCLUDE_DIRECTORIES "${CMAKE_SOURCE_DIR}/src"
)

# Qt6 QML module
qt6_add_qml_module(kaaal_qml
    URI KaaL
    VERSION 2.0
    QML_FILES
        qml/main.qml
        qml/FileView.qml
        qml/FileItemDelegate.qml
        qml/Sidebar.qml
        qml/SharingPanel.qml
        qml/TitleBar.qml
        qml/LocationBar.qml
        qml/SearchBar.qml
        qml/StatusBar.qml
        qml/SidebarItems.qml
        qml/PlaceItem.qml
        qml/DeviceItem.qml
        qml/NetworkItem.qml
        qml/TagItem.qml
        qml/ThemeHelper.qml
        qml/ExclusiveToolbar.qml
        qml/PreferencesDialog.qml
        qml/CacheCleanerDialog.qml
        qml/LargeFilesDialog.qml
        qml/AppUninstallerDialog.qml
        qml/FileSearchDialog.qml
        qml/StudioWindow.qml
        qml/InspectorPanel.qml
        qml/TerminalDrawer.qml
        qml/BatchRenameDialog.qml
        qml/DrivesManagerDialog.qml
        qml/ToolbarConfigDialog.qml
        qml/DownloadServicesDialog.qml
        qml/ThemeEditorDialog.qml
        qml/GitHubDialog.qml
        qml/BoosterPalette.qml
    RESOURCES
        qml/icons/app-icon.svg
        qml/icons/application-pdf.svg
        qml/icons/application-x-executable.svg
        qml/icons/audio-x-generic.svg
        qml/icons/back.svg
        qml/icons/chevron-right.svg
        qml/icons/close.svg
        qml/icons/computer.svg
        qml/icons/desktop.svg
        qml/icons/documents.svg
        qml/icons/downloads.svg
        qml/icons/drive-harddisk.svg
        qml/icons/drive-removable.svg
        qml/icons/edit-path.svg
        qml/icons/folder.svg
        qml/icons/forward.svg
        qml/icons/home.svg
        qml/icons/image-x-generic.svg
        qml/icons/kaaal-file-explorer.svg
        qml/icons/maximize.svg
        qml/icons/minimize.svg
        qml/icons/music.svg
        qml/icons/network.svg
        qml/icons/package-x-generic.svg
        qml/icons/phone.svg
        qml/icons/pictures.svg
        qml/icons/refresh.svg
        qml/icons/restore.svg
        qml/icons/sd-card.svg
        qml/icons/search.svg
        qml/icons/settings.svg
        qml/icons/share.svg
        qml/icons/tablet.svg
        qml/icons/text-x-generic.svg
        qml/icons/trash.svg
        qml/icons/up.svg
        qml/icons/videos.svg
        qml/icons/video-x-generic.svg
        qml/icons/view-compact.svg
        qml/icons/view-grid.svg
        qml/icons/view-list.svg
    PLUGIN_TARGET kaal_qml_plugin
    OUTPUT_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/qml
)

# Main executable
add_executable(kaaal-file-explorer
    src/main.cpp
)

target_link_libraries(kaaal-file-explorer PRIVATE
    Qt6::Core
    Qt6::Gui
    Qt6::Qml
    Qt6::Quick
    Qt6::Network
    kaaal_core
)

# Ensure Qt include directories are available for moc
target_include_directories(kaaal-file-explorer PRIVATE
    ${Qt6Core_INCLUDE_DIRS}
    ${Qt6Gui_INCLUDE_DIRS}
    ${Qt6Qml_INCLUDE_DIRS}
    ${Qt6Quick_INCLUDE_DIRS}
)

# Dependencies
add_dependencies(kaaal-file-explorer kaaal_qml)

# Install
install(TARGETS kaaal-file-explorer
    RUNTIME DESTINATION bin
)

install(TARGETS kaal_qml_plugin
    LIBRARY DESTINATION lib/qt6/qml/KaaL
)

install(FILES
    ${CMAKE_SOURCE_DIR}/target/release/libkaaal_file_explorer.so
    DESTINATION lib
)

# Desktop file
configure_file(
    ${CMAKE_SOURCE_DIR}/data/kaaal-file-explorer.desktop.in
    ${CMAKE_BINARY_DIR}/kaaal-file-explorer.desktop
    @ONLY
)

install(FILES ${CMAKE_BINARY_DIR}/kaaal-file-explorer.desktop
    DESTINATION share/applications
)

# Icons
install(DIRECTORY ${CMAKE_SOURCE_DIR}/data/icons/
    DESTINATION share/icons/hicolor
    FILES_MATCHING PATTERN "*.svg" PATTERN "*.png"
)

# MIME types
install(FILES ${CMAKE_SOURCE_DIR}/data/kaaal-file-explorer.xml
    DESTINATION share/mime/packages
)

# Tests
# if(BUILD_TESTS)
#     enable_testing()
#     add_subdirectory(tests)
# endif()

# Packaging (CPack)
set(CPACK_PACKAGE_NAME "kaaal-file-explorer")
set(CPACK_PACKAGE_VERSION ${PROJECT_VERSION})
set(CPACK_PACKAGE_DESCRIPTION_SUMMARY "Universal Linux File Explorer with LAN Airdrop")
set(CPACK_PACKAGE_VENDOR "KaaL Project")
set(CPACK_PACKAGE_CONTACT "https://github.com/Kaal581993/KAAL-FILE-EXPLORER")
set(CPACK_RESOURCE_FILE_LICENSE "${CMAKE_SOURCE_DIR}/LICENSE")
set(CPACK_PACKAGE_FILE_NAME "${CPACK_PACKAGE_NAME}-${CPACK_PACKAGE_VERSION}-${CMAKE_SYSTEM_PROCESSOR}")

include(CPack)
