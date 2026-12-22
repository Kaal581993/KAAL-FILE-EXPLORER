import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import QtCore

ApplicationWindow {
    id: root
    visible: true
    width: 1280
    height: 820
    minimumWidth: 880
    minimumHeight: 560
    title: appBridge.current_path + " — " + qsTr("KaaL File Explorer")

    readonly property bool isWayland: Qt.platform.pluginName.indexOf("wayland") !== -1
    readonly property bool useNativeDecorations: (Qt.platform.os === "linux" && isWayland)

    flags: useNativeDecorations ? Qt.Window : (Qt.Window | Qt.FramelessWindowHint)
    color: themeHelper.backgroundColor

    onClosing: {
        if (!studioLoader.item || !studioLoader.item.visible) {
            studioLoader.active = false
        }
    }

    property bool sidebarCollapsed: false
    property int viewMode: 0 // 0 = grid, 1 = list, 2 = compact
    property bool sharingPanelVisible: false
    property bool splitViewEnabled: false
    property bool inspectorVisible: false
    property bool terminalVisible: false
    property var selectedFiles: []
    property string contextTargetPath: ""
    property string contextTargetName: ""
    property bool contextTargetIsDir: false
    property var tabs: [{ path: appBridge.current_path, label: tabLabel(appBridge.current_path) }]
    property var customServiceActions: []
    property bool secondaryPaneActive: false
    property var keyMap: ({})
    property var pendingDeletePaths: []
    property bool pendingDeleteUseTrash: true

    function reloadKeybindings() {
        try {
            keyMap = JSON.parse(appBridge.keybindings_json || appBridge.get_keybindings_json())
        } catch (e) {
            keyMap = {}
        }
    }

    function kb(actionId, fallback) {
        if (keyMap && keyMap[actionId] !== undefined) return keyMap[actionId]
        return fallback
    }

    function activeFileView() {
        return (splitViewEnabled && secondaryPaneActive) ? secondaryFileView : fileView
    }

    function isTextInputFocused() {
        var f = activeFocusItem
        if (!f) return false
        return f.cursorPosition !== undefined || f.echoMode !== undefined
    }

    function noModalDialogOpen() {
        return !preferencesDialog.opened && !renameDialog.opened && !newFolderDialog.opened
            && !newFileDialog.opened && !batchRenameDialog.opened && !githubDialog.opened
            && !themeEditorDialog.opened && !shortcutsDialog.opened && !aboutDialog.opened
            && !drivesManagerDialog.opened && !fileSearchDialog.opened && !cacheCleanerDialog.opened
            && !largeFilesDialog.opened && !appUninstallerDialog.opened
            && !downloadServicesDialog.opened && !toolbarConfigDialog.opened
            && !confirmDeleteDialog.opened && !boosterPalette.opened
    }

    function canRunViewShortcut() {
        return noModalDialogOpen() && !isTextInputFocused() && !locationBar.editing
    }

    function nextTab() {
        if (tabs.length <= 1) return
        var nextIdx = (tabBar.currentIndex + 1) % tabs.length
        tabBar.currentIndex = nextIdx
        appBridge.navigate_to(tabs[nextIdx].path)
    }

    function prevTab() {
        if (tabs.length <= 1) return
        var prevIdx = (tabBar.currentIndex - 1 + tabs.length) % tabs.length
        tabBar.currentIndex = prevIdx
        appBridge.navigate_to(tabs[prevIdx].path)
    }

    function renameSelectedOrFocused() {
        var view = activeFileView()
        if (selectedFiles.length > 1) {
            batchRenameDialog.open()
            return
        }
        var targetPath = selectedFiles.length === 1 ? selectedFiles[0] : view.focusedPath
        if (!targetPath || targetPath.length === 0) return
        var parts = targetPath.split("/")
        var name = parts.length > 0 ? parts[parts.length - 1] : ""
        contextTargetPath = targetPath
        contextTargetName = name
        renameInput.text = name
        renameDialog.open()
    }

    function requestDeleteSelected(useTrash) {
        var view = activeFileView()
        var targets = selectedFiles.length > 0 ? selectedFiles.slice() : (view.focusedPath.length > 0 ? [view.focusedPath] : [])
        if (targets.length === 0) return
        if (!useTrash || appBridge.confirm_delete) {
            pendingDeletePaths = targets
            pendingDeleteUseTrash = useTrash
            confirmDeleteDialog.open()
        } else {
            appBridge.delete_items(targets.join("\n"), true)
            view.clearSelection()
        }
    }

    function duplicateSelected() {
        var view = activeFileView()
        var targets = selectedFiles.length > 0 ? selectedFiles : (view.focusedPath.length > 0 ? [view.focusedPath] : [])
        for (var i = 0; i < targets.length; i++) {
            appBridge.duplicate_item(targets[i])
        }
    }

    function formatShortcutsText() {
        var rows = [
            [kb("go_back", "Backspace") + " / Alt+Left", qsTr("Go Back / Previous Directory")],
            [kb("go_forward", "Alt+Right"), qsTr("Go Forward")],
            [kb("go_up", "Alt+Up"), qsTr("Go to Parent Directory")],
            [kb("go_home", "Alt+Home"), qsTr("Go Home")],
            [kb("focus_location", "Ctrl+L"), qsTr("Focus Location Bar")],
            [kb("refresh", "F5"), qsTr("Reload Directory")],
            ["Arrow Keys / Home / End / PgUp / PgDn", qsTr("Move Selection")],
            ["Shift + Arrow Keys / Home / End", qsTr("Contiguous Multi-Selection")],
            ["Ctrl + Arrow Keys + Space", qsTr("Move Focus & Toggle Multi-Selection")],
            ["Type characters", qsTr("Type-ahead Quick Jump")],
            [kb("open_selected", "Return"), qsTr("Open Folder or File")],
            [kb("rename_item", "F2"), qsTr("Rename / Batch Rename")],
            [kb("delete_trash", "Delete"), qsTr("Move Selected to Trash")],
            [kb("delete_permanent", "Shift+Delete"), qsTr("Delete Selected Permanently")],
            [kb("duplicate_item", "Ctrl+D"), qsTr("Duplicate Selected")],
            [kb("select_all", "Ctrl+A") + " / " + kb("invert_selection", "Ctrl+I"), qsTr("Select All / Invert Selection")],
            [kb("clear_selection", "Escape"), qsTr("Clear Selection")],
            [kb("cut", "Ctrl+X") + " / " + kb("copy", "Ctrl+C") + " / " + kb("paste", "Ctrl+V"), qsTr("Cut / Copy / Paste")],
            [kb("filter_folder", "Ctrl+F") + " / " + kb("recursive_search", "Ctrl+Shift+F"), qsTr("Quick Filter / Recursive Search")],
            [kb("toggle_hidden", "Ctrl+H"), qsTr("Toggle Hidden Files")],
            [kb("new_tab", "Ctrl+T") + " / " + kb("close_tab", "Ctrl+W"), qsTr("New Tab / Close Tab")],
            [kb("next_tab", "Ctrl+Tab") + " / " + kb("prev_tab", "Ctrl+Shift+Tab"), qsTr("Next / Previous Tab")],
            [kb("view_grid", "Ctrl+1") + " / " + kb("view_list", "Ctrl+2") + " / " + kb("view_compact", "Ctrl+3"), qsTr("Grid / List / Compact View")],
            [kb("toggle_split_view", "F3") + " / " + kb("switch_pane", "F6"), qsTr("Split View / Switch Active Pane")],
            [kb("toggle_inspector", "F11"), qsTr("Inspector / Properties Panel")],
            [kb("toggle_terminal", "Shift+F4") + " / " + kb("open_external_terminal", "F4"), qsTr("Embedded / External Terminal")],
            [kb("toggle_sidebar", "Ctrl+B") + " / " + kb("toggle_sharing", "Ctrl+Shift+P"), qsTr("Toggle Sidebar / LAN Airdrop")],
            [kb("open_studio", "F12") + " / " + kb("open_preferences", "Ctrl+,"), qsTr("All-in-One Studio / Preferences")],
            [kb("open_booster", "Ctrl+K"), qsTr("Booster Command Palette (DSL Search, Dup/Cache Cleaner, Auto-Organize)")]
        ]
        var lines = []
        for (var i = 0; i < rows.length; i++) {
            lines.push(rows[i][0] + "   —   " + rows[i][1])
        }
        return lines.join("\n")
    }

    function ping() {
        return true
    }

    function reloadCustomServices() {
        try {
            var all = JSON.parse(appBridge.list_services_json())
            var out = []
            for (var i = 0; i < all.length; i++) {
                if (all[i].enabled && all[i].category === "KDE Service Menu" && all[i].exec_cmd.length > 0) {
                    out.push(all[i])
                }
            }
            customServiceActions = out
        } catch (e) {
            customServiceActions = []
        }
    }

    function isArchivePath(p) {
        var low = (p || "").toLowerCase()
        return low.endsWith(".zip") || low.endsWith(".tar.gz") || low.endsWith(".tgz")
            || low.endsWith(".tar.xz") || low.endsWith(".tar.zst") || low.endsWith(".tar.bz2")
    }

    function isIsoPath(p) {
        var low = (p || "").toLowerCase()
        return low.endsWith(".iso") || low.endsWith(".img")
    }

    function isStudioFormat(path) {
        var low = (path || "").toLowerCase()
        var exts = [
            ".txt", ".md", ".markdown", ".json", ".toml", ".yaml", ".yml", ".xml", ".html", ".css",
            ".rs", ".py", ".js", ".ts", ".sh", ".c", ".cpp", ".h", ".qml", ".log", ".ini", ".conf",
            ".xlsx", ".xls", ".ods", ".csv", ".tsv",
            ".docx", ".doc", ".odt", ".rtf",
            ".pptx", ".ppt", ".odp",
            ".epub", ".pdf",
            ".png", ".jpg", ".jpeg", ".webp", ".bmp", ".gif", ".tiff",
            ".mp4", ".mkv", ".webm", ".avi", ".mov", ".m4v",
            ".mp3", ".wav", ".flac", ".ogg", ".opus", ".m4a", ".aac", ".wma", ".aiff", ".alac"
        ]
        for (var i = 0; i < exts.length; i++) {
            if (low.endsWith(exts[i])) return true
        }
        return false
    }

    property string pendingStudioPath: ""
    property bool pendingStudioShow: false

    function openStudioFile(path) {
        if (path && path.length > 0) {
            pendingStudioPath = path
            pendingStudioShow = false
        } else {
            pendingStudioPath = ""
            pendingStudioShow = true
        }
        if (!studioLoader.active) {
            studioLoader.active = true
        }
        if (studioLoader.item) {
            studioLoader.item.theme = themeHelper
            if (pendingStudioPath.length > 0) {
                var target = pendingStudioPath
                pendingStudioPath = ""
                studioLoader.item.openFile(target)
            } else if (pendingStudioShow) {
                pendingStudioShow = false
                studioLoader.item.show()
                studioLoader.item.raise()
            }
        }
    }

    function openSelectedOrStudio(path) {
        if (isStudioFormat(path)) {
            root.openStudioFile(path)
        } else {
            appBridge.open_item(path)
        }
    }

    function tabLabel(path) {
        if (!path || path === "/") return "/"
        var parts = path.split("/")
        for (var i = parts.length - 1; i >= 0; i--) {
            if (parts[i].length > 0) return parts[i]
        }
        return path
    }

    function syncActiveTabPath(path) {
        if (tabBar.currentIndex >= 0 && tabBar.currentIndex < tabs.length) {
            var copy = tabs.slice()
            copy[tabBar.currentIndex] = { path: path, label: tabLabel(path) }
            tabs = copy
        }
    }

    function addTab(path) {
        var target = path || appBridge.current_path
        var copy = tabs.slice()
        copy.push({ path: target, label: tabLabel(target) })
        tabs = copy
        tabBar.currentIndex = tabs.length - 1
        appBridge.navigate_to(target)
    }

    function closeTab(index) {
        if (tabs.length <= 1) return
        var copy = tabs.slice()
        copy.splice(index, 1)
        tabs = copy
        var nextIdx = Math.min(index, tabs.length - 1)
        tabBar.currentIndex = nextIdx
        appBridge.navigate_to(tabs[nextIdx].path)
    }

    function navigateTo(path) {
        fileView.clearSelection()
        appBridge.navigate_to(path)
        syncActiveTabPath(appBridge.current_path)
    }

    function shareSelected() {
        sharingPanelVisible = true
        appBridge.refresh_peers()
    }

    Component.onCompleted: {
        reloadKeybindings()
        reloadCustomServices()
        Qt.callLater(function() { fileView.forceActiveFocus() })
        if (appBridge.studio_open_request_path && appBridge.studio_open_request_path.length > 0) {
            root.openStudioFile(appBridge.studio_open_request_path)
        }
        var sp = (appBridge.startup_panel || "").toLowerCase()
        if (sp.length > 0) {
            var parts = sp.split(",")
            for (var i = 0; i < parts.length; i++) {
                var token = parts[i].trim()
                if (token === "split") root.splitViewEnabled = true
                else if (token === "inspector") root.inspectorVisible = true
                else if (token === "terminal") root.terminalVisible = true
                else if (token === "sharing") root.sharingPanelVisible = true
                else if (token === "cache") Qt.callLater(function() { cacheCleanerDialog.open(); appBridge.scan_cache() })
                else if (token === "large") Qt.callLater(function() { largeFilesDialog.open() })
                else if (token === "uninstaller") Qt.callLater(function() { appUninstallerDialog.open(); appBridge.scan_unused_apps() })
                else if (token === "search") Qt.callLater(function() { fileSearchDialog.open() })
                else if (token === "preferences") Qt.callLater(function() { preferencesDialog.open() })
                else if (token === "drives") Qt.callLater(function() { drivesManagerDialog.open() })
                else if (token === "themes") Qt.callLater(function() { themeEditorDialog.open() })
                else if (token === "services") Qt.callLater(function() { downloadServicesDialog.open() })
                else if (token === "toolbars") Qt.callLater(function() { toolbarConfigDialog.open() })
                else if (token === "github") Qt.callLater(function() { githubDialog.open() })
                else if (token === "keybindings") Qt.callLater(function() { preferencesDialog.activeCategory = 7; preferencesDialog.open() })
                else if (token === "updates") Qt.callLater(function() { preferencesDialog.activeCategory = 8; preferencesDialog.open() })
                else if (token === "booster") Qt.callLater(function() { boosterPalette.open("auto") })
                else if (token.indexOf("booster:") === 0) {
                    var bArgs = token.substring(8)
                    Qt.callLater(function(argStr) {
                        var colon = argStr.indexOf(":")
                        if (colon === -1) {
                            boosterPalette.open(argStr)
                        } else {
                            boosterPalette.open(argStr.substring(0, colon), argStr.substring(colon + 1))
                        }
                    }.bind(null, bArgs))
                }
                else if (token === "obs") Qt.callLater(function() {
                    root.openStudioFile("")
                    Qt.callLater(function() { if (studioLoader.item && studioLoader.item.enterObsMode) studioLoader.item.enterObsMode() })
                })
            }
        }
    }

    ThemeHelper {
        id: themeHelper
        themeMode: appBridge.theme_mode
        systemDetected: appBridge.system_theme_detected
        customThemeEnabled: appBridge.custom_theme_enabled
        customBgColor: appBridge.custom_bg_color
        customSurfaceColor: appBridge.custom_surface_color
        customSidebarColor: appBridge.custom_sidebar_color
        customAccentColor: appBridge.custom_accent_color
        customTextColor: appBridge.custom_text_color
        customFolderColor: appBridge.custom_folder_color
    }

    Settings {
        id: appSettings
        location: "file://" + appBridge.home_path + "/.config/kaal/window.conf"
        category: "Window"
        property alias width: root.width
        property alias height: root.height
        property alias sidebarCollapsed: root.sidebarCollapsed
        property alias viewMode: root.viewMode
    }

    Connections {
        target: appBridge
        function onCurrent_path_changed() {
            syncActiveTabPath(appBridge.current_path)
        }
        function onStudio_requested() {
            if (appBridge.studio_open_request_path && appBridge.studio_open_request_path.length > 0) {
                root.openStudioFile(appBridge.studio_open_request_path)
            }
        }
        function onTools_changed() {
            root.reloadCustomServices()
        }
        function onKeybindings_changed() {
            root.reloadKeybindings()
        }
    }

    Timer {
        id: updatePollTimer
        interval: (appBridge.update_checking || appBridge.update_installing) ? 1000 : 30000
        running: true
        repeat: true
        onTriggered: appBridge.poll_update_state()
    }

    // Customizable Global & View-Safe Keyboard Shortcuts
    Shortcut { sequence: root.kb("go_back", "Backspace"); enabled: root.canRunViewShortcut(); onActivated: { if (root.splitViewEnabled && root.secondaryPaneActive) { secondaryFileView.clearSelection(); appBridge.go_up_secondary() } else { fileView.clearSelection(); appBridge.go_back_or_up() } } }
    Shortcut { sequence: root.kb("go_forward", "Alt+Right"); enabled: root.canRunViewShortcut() && appBridge.can_go_forward; onActivated: appBridge.go_forward() }
    Shortcut { sequence: root.kb("go_up", "Alt+Up"); enabled: root.canRunViewShortcut(); onActivated: { if (root.splitViewEnabled && root.secondaryPaneActive) appBridge.go_up_secondary(); else appBridge.go_up() } }
    Shortcut { sequence: root.kb("go_home", "Alt+Home"); enabled: root.canRunViewShortcut(); onActivated: appBridge.go_home() }
    Shortcut { sequence: root.kb("focus_location", "Ctrl+L"); enabled: root.noModalDialogOpen(); onActivated: locationBar.startEditing() }
    Shortcut { sequence: root.kb("refresh", "F5"); enabled: root.noModalDialogOpen(); onActivated: appBridge.refresh() }
    Shortcut { sequence: root.kb("rename_item", "F2"); enabled: root.canRunViewShortcut(); onActivated: root.renameSelectedOrFocused() }
    Shortcut { sequence: root.kb("delete_trash", "Delete"); enabled: root.canRunViewShortcut(); onActivated: root.requestDeleteSelected(true) }
    Shortcut { sequence: root.kb("delete_permanent", "Shift+Delete"); enabled: root.canRunViewShortcut(); onActivated: root.requestDeleteSelected(false) }
    Shortcut { sequence: root.kb("duplicate_item", "Ctrl+D"); enabled: root.canRunViewShortcut(); onActivated: root.duplicateSelected() }
    Shortcut { sequence: root.kb("new_folder", "Ctrl+Shift+N"); enabled: root.noModalDialogOpen(); onActivated: newFolderDialog.open() }
    Shortcut { sequence: root.kb("new_file", "Ctrl+Alt+N"); enabled: root.noModalDialogOpen(); onActivated: newFileDialog.open() }
    Shortcut { sequence: root.kb("select_all", "Ctrl+A"); enabled: root.canRunViewShortcut(); onActivated: root.activeFileView().selectAllVisible() }
    Shortcut { sequence: root.kb("invert_selection", "Ctrl+I"); enabled: root.canRunViewShortcut(); onActivated: root.activeFileView().invertSelectionVisible() }
    Shortcut { sequence: root.kb("clear_selection", "Escape"); enabled: root.canRunViewShortcut(); onActivated: root.activeFileView().clearSelection() }
    Shortcut { sequence: root.kb("cut", "Ctrl+X"); enabled: root.canRunViewShortcut() && root.selectedFiles.length > 0; onActivated: appBridge.set_clipboard(root.selectedFiles.join("\n"), "cut") }
    Shortcut { sequence: root.kb("copy", "Ctrl+C"); enabled: root.canRunViewShortcut() && root.selectedFiles.length > 0; onActivated: appBridge.set_clipboard(root.selectedFiles.join("\n"), "copy") }
    Shortcut { sequence: root.kb("paste", "Ctrl+V"); enabled: root.canRunViewShortcut() && appBridge.clipboard_count > 0; onActivated: appBridge.paste_clipboard() }
    Shortcut { sequence: root.kb("compress_zip", "Ctrl+Shift+Z"); enabled: root.canRunViewShortcut() && root.selectedFiles.length > 0; onActivated: appBridge.compress_items_optimal(root.selectedFiles.join("\n"), "", "zip") }
    Shortcut { sequence: root.kb("filter_folder", "Ctrl+F"); enabled: root.noModalDialogOpen(); onActivated: searchBar.open() }
    Shortcut { sequence: root.kb("recursive_search", "Ctrl+Shift+F"); enabled: root.noModalDialogOpen(); onActivated: fileSearchDialog.open() }
    Shortcut { sequence: root.kb("toggle_hidden", "Ctrl+H"); enabled: root.noModalDialogOpen(); onActivated: appBridge.set_show_hidden(!appBridge.show_hidden) }
    Shortcut { sequence: root.kb("new_tab", "Ctrl+T"); enabled: root.noModalDialogOpen(); onActivated: root.addTab(appBridge.current_path) }
    Shortcut { sequence: root.kb("close_tab", "Ctrl+W"); enabled: root.noModalDialogOpen() && root.tabs.length > 1; onActivated: root.closeTab(tabBar.currentIndex) }
    Shortcut { sequence: root.kb("next_tab", "Ctrl+Tab"); enabled: root.noModalDialogOpen() && root.tabs.length > 1; onActivated: root.nextTab() }
    Shortcut { sequence: root.kb("prev_tab", "Ctrl+Shift+Tab"); enabled: root.noModalDialogOpen() && root.tabs.length > 1; onActivated: root.prevTab() }
    Shortcut { sequence: root.kb("view_grid", "Ctrl+1"); enabled: root.canRunViewShortcut(); onActivated: root.viewMode = 0 }
    Shortcut { sequence: root.kb("view_list", "Ctrl+2"); enabled: root.canRunViewShortcut(); onActivated: root.viewMode = 1 }
    Shortcut { sequence: root.kb("view_compact", "Ctrl+3"); enabled: root.canRunViewShortcut(); onActivated: root.viewMode = 2 }
    Shortcut { sequence: root.kb("toggle_split_view", "F3"); enabled: root.noModalDialogOpen(); onActivated: root.splitViewEnabled = !root.splitViewEnabled }
    Shortcut { sequence: root.kb("switch_pane", "F6"); enabled: root.noModalDialogOpen() && root.splitViewEnabled; onActivated: { if (root.secondaryPaneActive) fileView.forceActiveFocus(); else secondaryFileView.forceActiveFocus() } }
    Shortcut { sequence: root.kb("toggle_inspector", "F11"); enabled: root.noModalDialogOpen(); onActivated: root.inspectorVisible = !root.inspectorVisible }
    Shortcut { sequence: "Alt+Return"; enabled: root.canRunViewShortcut(); onActivated: root.inspectorVisible = !root.inspectorVisible }
    Shortcut { sequence: root.kb("toggle_sidebar", "Ctrl+B"); enabled: root.noModalDialogOpen(); onActivated: root.sidebarCollapsed = !root.sidebarCollapsed }
    Shortcut { sequence: root.kb("toggle_terminal", "Shift+F4"); enabled: root.noModalDialogOpen(); onActivated: root.terminalVisible = !root.terminalVisible }
    Shortcut { sequence: root.kb("open_external_terminal", "F4"); enabled: root.noModalDialogOpen(); onActivated: appBridge.open_terminal(appBridge.current_path) }
    Shortcut { sequence: root.kb("toggle_sharing", "Ctrl+Shift+P"); enabled: root.noModalDialogOpen(); onActivated: root.sharingPanelVisible = !root.sharingPanelVisible }
    Shortcut { sequence: root.kb("open_preferences", "Ctrl+,"); enabled: root.noModalDialogOpen(); onActivated: preferencesDialog.open() }
    Shortcut { sequence: root.kb("open_studio", "F12"); enabled: root.noModalDialogOpen(); onActivated: { if (root.selectedFiles.length > 0) root.openStudioFile(root.selectedFiles[0]); else root.openStudioFile("") } }
    Shortcut { sequence: root.kb("open_booster", "Ctrl+K"); enabled: root.noModalDialogOpen(); onActivated: boosterPalette.open("auto") }

    // Custom Title Bar only on non-Wayland platforms
    TitleBar {
        id: titleBar
        visible: !root.useNativeDecorations
        height: root.useNativeDecorations ? 0 : 36
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        window: root
        theme: themeHelper
    }

    menuBar: MenuBar {
        Menu {
            title: qsTr("&File")
            Action {
                text: qsTr("&New Window")
                shortcut: StandardKey.New
                onTriggered: appBridge.launch_new_window()
            }
            Action {
                text: qsTr("New &Tab")
                onTriggered: root.addTab(appBridge.current_path)
            }
            Action {
                text: qsTr("New &Folder...")
                onTriggered: newFolderDialog.open()
            }
            MenuItem {
                text: qsTr("New &Document...")
                onTriggered: newFileDialog.open()
            }
            Action {
                text: qsTr("&Open Folder...")
                shortcut: StandardKey.Open
                onTriggered: openFolderDialog.open()
            }
            MenuItem {
                text: qsTr("Open in All-in-One &Studio...")
                onTriggered: {
                    if (root.selectedFiles.length > 0) root.openStudioFile(root.selectedFiles[0])
                    else root.openStudioFile("")
                }
            }
            MenuSeparator {}
            Action {
                text: qsTr("&Share via LAN Airdrop")
                shortcut: "Ctrl+Shift+S"
                onTriggered: root.shareSelected()
            }
            MenuSeparator {}
            Action {
                text: qsTr("&Quit")
                shortcut: StandardKey.Quit
                onTriggered: root.close()
            }
        }

        Menu {
            title: qsTr("&Edit")
            Action {
                text: qsTr("Select &All")
                onTriggered: root.activeFileView().selectAllVisible()
            }
            MenuItem {
                text: qsTr("&Invert Selection")
                onTriggered: root.activeFileView().invertSelectionVisible()
            }
            MenuItem {
                text: qsTr("Show Multi-Select &Checkboxes")
                checkable: true
                checked: appBridge.show_checkboxes
                onToggled: appBridge.set_preferences_json(JSON.stringify({ show_checkboxes: checked }))
            }
            MenuSeparator {}
            Action {
                text: qsTr("Cu&t")
                enabled: root.selectedFiles.length > 0
                onTriggered: appBridge.set_clipboard(root.selectedFiles.join("\n"), "cut")
            }
            Action {
                text: qsTr("&Copy")
                enabled: root.selectedFiles.length > 0
                onTriggered: appBridge.set_clipboard(root.selectedFiles.join("\n"), "copy")
            }
            Action {
                text: qsTr("&Paste")
                enabled: appBridge.clipboard_count > 0
                onTriggered: appBridge.paste_clipboard()
            }
            MenuItem {
                text: qsTr("&Batch Rename...")
                enabled: root.selectedFiles.length > 0
                onTriggered: batchRenameDialog.open()
            }
            MenuItem {
                text: qsTr("Compress Selected (.&zip)")
                enabled: root.selectedFiles.length > 0
                onTriggered: appBridge.compress_items(root.selectedFiles.join("\n"), "")
            }
            MenuSeparator {}
            Action {
                text: qsTr("&Filter Current Folder")
                onTriggered: searchBar.open()
            }
            Action {
                text: qsTr("Recursive &File Search...")
                onTriggered: fileSearchDialog.open()
            }
            MenuSeparator {}
            Action {
                text: qsTr("&Preferences / Configure...")
                onTriggered: preferencesDialog.open()
            }
        }

        Menu {
            title: qsTr("&View")
            Action {
                text: qsTr("&Reload")
                onTriggered: appBridge.refresh()
            }
            Action {
                text: qsTr("Show &Hidden Files")
                checkable: true
                checked: appBridge.show_hidden
                onToggled: appBridge.set_show_hidden(checked)
            }
            MenuItem {
                text: qsTr("Expand Command &Ribbon Panel")
                checkable: true
                checked: appBridge.toolbar_expanded
                onToggled: appBridge.set_preferences_json(JSON.stringify({ toolbar_expanded: checked }))
            }
            MenuSeparator {}
            Menu {
                title: qsTr("Layout")
                MenuItem { text: qsTr("&Icons (Grid)"); checkable: true; checked: root.viewMode === 0; onTriggered: root.viewMode = 0 }
                MenuItem { text: qsTr("&List"); checkable: true; checked: root.viewMode === 1; onTriggered: root.viewMode = 1 }
                MenuItem { text: qsTr("&Compact"); checkable: true; checked: root.viewMode === 2; onTriggered: root.viewMode = 2 }
            }
            Menu {
                title: qsTr("Sort By")
                MenuItem { text: qsTr("Name"); checkable: true; checked: appBridge.sort_field === "name"; onTriggered: appBridge.set_sort("name", appBridge.sort_order, appBridge.dirs_first) }
                MenuItem { text: qsTr("Size"); checkable: true; checked: appBridge.sort_field === "size"; onTriggered: appBridge.set_sort("size", appBridge.sort_order, appBridge.dirs_first) }
                MenuItem { text: qsTr("Modified Date"); checkable: true; checked: appBridge.sort_field === "modified"; onTriggered: appBridge.set_sort("modified", appBridge.sort_order, appBridge.dirs_first) }
                MenuItem { text: qsTr("Type"); checkable: true; checked: appBridge.sort_field === "type"; onTriggered: appBridge.set_sort("type", appBridge.sort_order, appBridge.dirs_first) }
                MenuSeparator {}
                MenuItem { text: qsTr("Descending Order"); checkable: true; checked: appBridge.sort_order === "descending"; onTriggered: appBridge.set_sort(appBridge.sort_field, checked ? "descending" : "ascending", appBridge.dirs_first) }
                MenuItem { text: qsTr("Folders First"); checkable: true; checked: appBridge.dirs_first; onTriggered: appBridge.set_sort(appBridge.sort_field, appBridge.sort_order, checked) }
            }
            MenuSeparator {}
            Action {
                text: qsTr("Split View (&Dual Pane)")
                checkable: true
                checked: root.splitViewEnabled
                onTriggered: root.splitViewEnabled = !root.splitViewEnabled
            }
            Action {
                text: qsTr("&Inspector / Info Panel")
                checkable: true
                checked: root.inspectorVisible
                onTriggered: root.inspectorVisible = !root.inspectorVisible
            }
            Action {
                text: qsTr("Toggle &Sidebar")
                onTriggered: root.sidebarCollapsed = !root.sidebarCollapsed
            }
            Action {
                text: qsTr("Toggle &Sharing Panel")
                onTriggered: root.sharingPanelVisible = !root.sharingPanelVisible
            }
            MenuSeparator {}
            MenuItem {
                text: qsTr("Theme & Folder Color &Editor...")
                onTriggered: themeEditorDialog.open()
            }
            MenuItem {
                text: qsTr("Configure &Toolbars & Profiles...")
                onTriggered: toolbarConfigDialog.open()
            }
        }

        Menu {
            title: qsTr("&Go")
            Action { text: qsTr("&Back"); shortcut: StandardKey.Back; enabled: appBridge.can_go_back; onTriggered: appBridge.go_back() }
            Action { text: qsTr("&Forward"); shortcut: StandardKey.Forward; enabled: appBridge.can_go_forward; onTriggered: appBridge.go_forward() }
            Action { text: qsTr("&Up"); onTriggered: appBridge.go_up() }
            Action { text: qsTr("&Home"); onTriggered: appBridge.go_home() }
            MenuSeparator {}
            Action { text: qsTr("&Location Bar"); onTriggered: locationBar.startEditing() }
        }

        Menu {
            title: qsTr("&Tools")
            MenuItem { text: qsTr("&Drives, USB/SD & NTFS Recovery Manager..."); onTriggered: drivesManagerDialog.open() }
            MenuItem { text: qsTr("&GitHub Auto Sign-In, Clone & Ops..."); onTriggered: githubDialog.open() }
            MenuItem { text: qsTr("&Download Services, KDE Plugins & Themes..."); onTriggered: downloadServicesDialog.open() }
            MenuItem { text: qsTr("Theme & Folder Color &Editor..."); onTriggered: themeEditorDialog.open() }
            MenuItem { text: qsTr("Configure &Toolbars & Profiles..."); onTriggered: toolbarConfigDialog.open() }
            MenuSeparator {}
            MenuItem { text: qsTr("Recursive &File Search..."); onTriggered: fileSearchDialog.open() }
            MenuItem { text: qsTr("&Cache & Temp Cleaner..."); onTriggered: cacheCleanerDialog.open() }
            MenuItem { text: qsTr("&Large Files Scanner..."); onTriggered: largeFilesDialog.open() }
            MenuItem { text: qsTr("&Unused App Uninstaller..."); onTriggered: appUninstallerDialog.open() }
            MenuItem {
                text: qsTr("All-in-One &Studio (Docs / Audio / Video / OBS)...")
                onTriggered: {
                    if (root.selectedFiles.length > 0) root.openStudioFile(root.selectedFiles[0])
                    else root.openStudioFile("")
                }
            }
            MenuItem {
                text: qsTr("OBS Capture, Screen Recorder & Audio &Mixer...")
                onTriggered: {
                    if (!studioLoader.active) studioLoader.active = true
                    if (studioLoader.item) {
                        studioLoader.item.theme = themeHelper
                        studioLoader.item.enterObsMode()
                    }
                }
            }
            MenuSeparator {}
            Action {
                text: qsTr("Toggle Embedded &Terminal")
                onTriggered: root.terminalVisible = !root.terminalVisible
            }
            Action { text: qsTr("Open External Terminal"); onTriggered: appBridge.open_terminal(appBridge.current_path) }
            MenuItem { text: qsTr("Run Auto Drive &Error Diagnostic Script..."); onTriggered: { drivesManagerDialog.open(); drivesManagerDialog.logOutput = appBridge.run_drive_error_script("", "diagnose") } }
        }

        Menu {
            title: qsTr("&Help")
            MenuItem { text: qsTr("&Keyboard Shortcuts"); onTriggered: shortcutsDialog.open() }
            MenuItem { text: qsTr("Check for &Updates..."); onTriggered: { preferencesDialog.activeCategory = 8; preferencesDialog.open(); appBridge.check_for_updates(true) } }
            MenuItem { text: qsTr("&About KaaL File Explorer"); onTriggered: aboutDialog.open() }
        }
    }

    ColumnLayout {
        anchors.top: root.useNativeDecorations ? parent.top : titleBar.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        spacing: 0

        // Main Workspace
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 0

            Sidebar {
                id: sidebar
                Layout.preferredWidth: root.sidebarCollapsed ? 0 : 235
                Layout.minimumWidth: root.sidebarCollapsed ? 0 : 185
                Layout.maximumWidth: root.sidebarCollapsed ? 0 : 300
                Layout.fillHeight: true
                visible: !root.sidebarCollapsed
                currentPath: appBridge.current_path
                theme: themeHelper
                onPathClicked: function(path) { root.navigateTo(path) }
                onSharingRequested: root.shareSelected()
                onManageDrivesRequested: drivesManagerDialog.open()
                onGithubRequested: githubDialog.open()
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                // Primary Navigation Toolbar
                Rectangle {
                    Layout.fillWidth: true
                    height: 46
                    color: themeHelper.surfaceColor

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 8
                        anchors.rightMargin: 8
                        spacing: 4

                        ToolButton {
                            icon.source: "qrc:/icons/back.svg"
                            enabled: appBridge.can_go_back
                            onClicked: appBridge.go_back()
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Back")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/forward.svg"
                            enabled: appBridge.can_go_forward
                            onClicked: appBridge.go_forward()
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Forward")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/up.svg"
                            onClicked: appBridge.go_up()
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Up")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/home.svg"
                            onClicked: appBridge.go_home()
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Home")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/refresh.svg"
                            onClicked: appBridge.refresh()
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Refresh")
                        }

                        LocationBar {
                            id: locationBar
                            Layout.fillWidth: true
                            Layout.leftMargin: 6
                            Layout.rightMargin: 6
                            currentPath: appBridge.current_path
                            theme: themeHelper
                            onPathEntered: function(path) { root.navigateTo(path) }
                        }

                        ToolButton {
                            icon.source: "qrc:/icons/search.svg"
                            checked: searchBar.visible
                            onClicked: searchBar.visible ? searchBar.close() : searchBar.open()
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Quick Filter (Ctrl+F)")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/view-grid.svg"
                            checkable: true
                            checked: root.viewMode === 0
                            onClicked: root.viewMode = 0
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Grid View")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/view-list.svg"
                            checkable: true
                            checked: root.viewMode === 1
                            onClicked: root.viewMode = 1
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("List View")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/view-compact.svg"
                            checkable: true
                            checked: root.viewMode === 2
                            onClicked: root.viewMode = 2
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Compact View")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/share.svg"
                            checkable: true
                            checked: root.sharingPanelVisible
                            onClicked: root.sharingPanelVisible = !root.sharingPanelVisible
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("LAN Airdrop Sharing")
                        }
                        ToolButton {
                            icon.source: "qrc:/icons/settings.svg"
                            onClicked: preferencesDialog.open()
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("Configure KaaL File Explorer")
                        }
                    }

                    Rectangle {
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        height: 1
                        color: themeHelper.borderColor
                    }
                }

                // Expandable Windows-Explorer-Style Ribbon & Customizable Profile Toolbar
                ExclusiveToolbar {
                    id: exclusiveToolbar
                    Layout.fillWidth: true
                    visible: appBridge.show_exclusive_toolbar
                    theme: themeHelper
                    toolsCsv: appBridge.exclusive_tools_csv
                    splitViewActive: root.splitViewEnabled
                    inspectorActive: root.inspectorVisible
                    terminalActive: root.terminalVisible
                    currentViewMode: root.viewMode
                    currentIconSize: appBridge.icon_size
                    showCheckboxes: appBridge.show_checkboxes
                    selectedCount: root.selectedFiles.length

                    onSearchClicked: fileSearchDialog.open()
                    onCacheCleanerClicked: cacheCleanerDialog.open()
                    onLargeFilesClicked: largeFilesDialog.open()
                    onUninstallerClicked: appUninstallerDialog.open()
                    onStudioClicked: {
                        if (root.selectedFiles.length > 0) root.openStudioFile(root.selectedFiles[0])
                        else root.openStudioFile("")
                    }
                    onSplitViewClicked: root.splitViewEnabled = !root.splitViewEnabled
                    onInspectorClicked: root.inspectorVisible = !root.inspectorVisible
                    onTerminalClicked: root.terminalVisible = !root.terminalVisible
                    onPreferencesClicked: preferencesDialog.open()

                    onNewFolderClicked: newFolderDialog.open()
                    onNewFileClicked: newFileDialog.open()
                    onCutClicked: appBridge.set_clipboard(root.selectedFiles.join("\n"), "cut")
                    onCopyClicked: appBridge.set_clipboard(root.selectedFiles.join("\n"), "copy")
                    onPasteClicked: appBridge.paste_clipboard()
                    onBatchRenameClicked: batchRenameDialog.open()
                    onCompressClicked: appBridge.compress_items(root.selectedFiles.join("\n"), "")
                    onExtractClicked: {
                        if (root.selectedFiles.length > 0) appBridge.extract_archive(root.selectedFiles[0])
                    }
                    onToggleCheckboxesClicked: appBridge.set_preferences_json(JSON.stringify({ show_checkboxes: !appBridge.show_checkboxes }))
                    onSelectAllClicked: fileView.selectAllVisible()
                    onInvertSelectionClicked: fileView.invertSelectionVisible()
                    onViewModeSelected: function(m) { root.viewMode = m }
                    onIconSizePresetClicked: function(sz) { appBridge.set_preferences_json(JSON.stringify({ icon_size: sz })) }
                    onDrivesManagerClicked: drivesManagerDialog.open()
                    onRunDriveScriptClicked: {
                        drivesManagerDialog.open()
                        drivesManagerDialog.logOutput = appBridge.run_drive_error_script("", "diagnose")
                    }
                    onMountIsoClicked: {
                        if (root.selectedFiles.length > 0) appBridge.mount_iso_file(root.selectedFiles[0])
                    }
                    onThemeEditorClicked: themeEditorDialog.open()
                    onDownloadServicesClicked: downloadServicesDialog.open()
                    onToolbarConfigClicked: toolbarConfigDialog.open()
                    onShareAirdropClicked: root.shareSelected()
                    onGithubClicked: githubDialog.open()
                    onGitPullClicked: {
                        var target = root.selectedFiles.length > 0 ? root.selectedFiles[0] : appBridge.current_path
                        appBridge.github_pull(appBridge.current_path)
                    }
                    onGitPushClicked: {
                        appBridge.github_push(appBridge.current_path, false)
                    }
                }

                // Search Bar
                SearchBar {
                    id: searchBar
                    Layout.fillWidth: true
                    theme: themeHelper
                    onSearchChanged: function(text) { appBridge.set_filter(text) }
                    onClosed: {
                        appBridge.set_filter("")
                        fileView.forceActiveFocus()
                    }
                }

                // Auto-Updater Notification Banner
                Rectangle {
                    Layout.fillWidth: true
                    height: visible ? 38 : 0
                    visible: appBridge.update_available || appBridge.update_restart_required
                    color: Qt.rgba(themeHelper.primaryColor.r, themeHelper.primaryColor.g, themeHelper.primaryColor.b, 0.16)

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        spacing: 8

                        Label {
                            Layout.fillWidth: true
                            font.pixelSize: 12
                            font.bold: true
                            color: themeHelper.textPrimaryColor
                            text: appBridge.update_restart_required
                                ? qsTr("KaaL File Explorer v%1 installed. Restart to apply.").arg(appBridge.update_latest_version)
                                : qsTr("New stable release v%1 is available (current: v%2).").arg(appBridge.update_latest_version).arg(appBridge.app_version)
                        }
                        Button {
                            visible: !appBridge.update_restart_required
                            enabled: !appBridge.update_installing
                            text: appBridge.update_installing ? qsTr("Installing...") : qsTr("Update Now")
                            highlighted: true
                            onClicked: appBridge.install_available_update()
                        }
                        Button {
                            visible: appBridge.update_restart_required
                            text: qsTr("Restart Now")
                            highlighted: true
                            onClicked: appBridge.restart_application()
                        }
                        Button {
                            visible: !appBridge.update_restart_required && !appBridge.update_installing
                            text: qsTr("Details")
                            onClicked: {
                                preferencesDialog.activeCategory = 8
                                preferencesDialog.open()
                            }
                        }
                        Button {
                            visible: !appBridge.update_restart_required && !appBridge.update_installing
                            text: qsTr("Skip")
                            onClicked: appBridge.skip_update_version(appBridge.update_latest_version)
                        }
                    }

                    Rectangle {
                        anchors.left: parent.left; anchors.right: parent.right; anchors.bottom: parent.bottom
                        height: 1; color: themeHelper.borderColor
                    }
                }

                // Tab Bar
                Rectangle {
                    Layout.fillWidth: true
                    height: 32
                    visible: root.tabs.length > 1
                    color: themeHelper.sidebarColor

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 6
                        anchors.rightMargin: 6
                        spacing: 4

                        TabBar {
                            id: tabBar
                            Layout.fillWidth: true
                            Layout.fillHeight: true

                            Repeater {
                                model: root.tabs
                                TabButton {
                                    text: modelData.label
                                    height: 30
                                    onClicked: {
                                        if (appBridge.current_path !== modelData.path) {
                                            appBridge.navigate_to(modelData.path)
                                        }
                                    }
                                    ToolButton {
                                        anchors.right: parent.right
                                        anchors.verticalCenter: parent.verticalCenter
                                        width: 20
                                        height: 20
                                        visible: root.tabs.length > 1
                                        icon.source: "qrc:/icons/close.svg"
                                        onClicked: root.closeTab(index)
                                    }
                                }
                            }
                        }

                        ToolButton {
                            text: "+"
                            implicitWidth: 28
                            implicitHeight: 28
                            onClicked: root.addTab(appBridge.current_path)
                            ToolTip.visible: hovered
                            ToolTip.text: qsTr("New Tab (Ctrl+T)")
                        }
                    }

                    Rectangle {
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        height: 1
                        color: themeHelper.borderColor
                    }
                }

                // Central Content: Split/File Views + Bottom Drawers + Right Inspector
                RowLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 0

                    SplitView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        orientation: Qt.Vertical

                        // Horizontal Dolphin Split View (Primary + Optional Secondary Pane)
                        SplitView {
                            SplitView.fillWidth: true
                            SplitView.fillHeight: true
                            SplitView.minimumHeight: 220
                            orientation: Qt.Horizontal

                            FileView {
                                id: fileView
                                isSecondaryPane: false
                                SplitView.fillWidth: true
                                SplitView.fillHeight: true
                                SplitView.minimumWidth: 260
                                modelRef: fileModel
                                viewMode: root.viewMode
                                iconSize: appBridge.icon_size
                                singleClickOpen: appBridge.single_click_open
                                showCheckboxes: appBridge.show_checkboxes
                                showItemCount: appBridge.card_show_item_count
                                showTimestamps: appBridge.card_show_timestamps
                                showType: appBridge.card_show_type
                                showRating: appBridge.card_show_rating
                                theme: themeHelper

                                onPaneFocused: root.secondaryPaneActive = false

                                onItemActivated: function(path, isDir) {
                                    if (isDir) root.navigateTo(path)
                                    else root.openSelectedOrStudio(path)
                                }

                                onSelectionUpdated: function(paths) {
                                    root.selectedFiles = paths
                                }

                                onContextMenuRequested: function(mx, my, path, name, isDir) {
                                    root.contextTargetPath = path
                                    root.contextTargetName = name
                                    root.contextTargetIsDir = isDir
                                    contextMenu.popup(mx, my)
                                }
                            }

                            // Secondary Dolphin Split Pane
                            ColumnLayout {
                                visible: root.splitViewEnabled
                                SplitView.preferredWidth: root.splitViewEnabled ? Math.max(320, parent.width * 0.45) : 0
                                SplitView.fillHeight: true
                                spacing: 0

                                Rectangle {
                                    Layout.fillWidth: true
                                    height: 36
                                    color: themeHelper.sidebarColor
                                    RowLayout {
                                        anchors.fill: parent
                                        anchors.leftMargin: 8
                                        anchors.rightMargin: 8
                                        spacing: 6
                                        Label { text: qsTr("Pane 2:"); font.bold: true; font.pixelSize: 11; color: themeHelper.primaryColor }
                                        LocationBar {
                                            Layout.fillWidth: true
                                            currentPath: appBridge.secondary_path
                                            theme: themeHelper
                                            onPathEntered: function(p) { appBridge.navigate_secondary(p) }
                                        }
                                        ToolButton {
                                            icon.source: "qrc:/icons/close.svg"
                                            implicitWidth: 24
                                            implicitHeight: 24
                                            onClicked: root.splitViewEnabled = false
                                        }
                                    }
                                    Rectangle {
                                        anchors.left: parent.left; anchors.right: parent.right; anchors.bottom: parent.bottom
                                        height: 1; color: themeHelper.borderColor
                                    }
                                }

                                FileView {
                                    id: secondaryFileView
                                    isSecondaryPane: true
                                    Layout.fillWidth: true
                                    Layout.fillHeight: true
                                    modelRef: secondaryFileModel
                                    viewMode: root.viewMode
                                    iconSize: appBridge.icon_size
                                    singleClickOpen: appBridge.single_click_open
                                    showCheckboxes: appBridge.show_checkboxes
                                    showItemCount: appBridge.card_show_item_count
                                    showTimestamps: appBridge.card_show_timestamps
                                    showType: appBridge.card_show_type
                                    showRating: appBridge.card_show_rating
                                    theme: themeHelper

                                    onPaneFocused: root.secondaryPaneActive = true

                                    onItemActivated: function(path, isDir) {
                                        if (isDir) appBridge.navigate_secondary(path)
                                        else root.openSelectedOrStudio(path)
                                    }
                                    onSelectionUpdated: function(paths) {
                                        root.selectedFiles = paths
                                    }
                                    onContextMenuRequested: function(mx, my, path, name, isDir) {
                                        root.contextTargetPath = path
                                        root.contextTargetName = name
                                        root.contextTargetIsDir = isDir
                                        contextMenu.popup(mx, my)
                                    }
                                }
                            }
                        }

                        // Embedded Terminal Drawer (Shift+F4)
                        TerminalDrawer {
                            id: terminalDrawer
                            visible: root.terminalVisible
                            SplitView.fillWidth: true
                            SplitView.preferredHeight: root.terminalVisible ? 190 : 0
                            SplitView.minimumHeight: root.terminalVisible ? 130 : 0
                            theme: themeHelper
                            currentPath: appBridge.current_path
                            onCloseRequested: root.terminalVisible = false
                        }

                        // LAN Airdrop Sharing Panel (Ctrl+Shift+P)
                        SharingPanel {
                            id: sharingPanel
                            visible: root.sharingPanelVisible
                            SplitView.fillWidth: true
                            SplitView.preferredHeight: root.sharingPanelVisible ? 220 : 0
                            SplitView.minimumHeight: root.sharingPanelVisible ? 140 : 0
                            theme: themeHelper
                            selectedFiles: root.selectedFiles
                            onSendRequested: function(peerId, files) {
                                appBridge.send_files_to_peer(peerId, files.join("\n"))
                            }
                            onCloseRequested: root.sharingPanelVisible = false
                        }
                    }

                    // Dolphin Information / Preview Inspector Dock (F11)
                    InspectorPanel {
                        id: inspectorPanel
                        visible: root.inspectorVisible
                        Layout.preferredWidth: root.inspectorVisible ? 275 : 0
                        Layout.fillHeight: true
                        theme: themeHelper
                        itemPath: fileView.focusedPath
                        itemName: fileView.focusedName
                        itemIsDir: fileView.focusedIsDir
                        itemIcon: fileView.focusedIcon
                        itemSizeText: fileView.focusedSizeText
                        itemModifiedText: fileView.focusedModifiedText
                        itemCreatedText: fileView.focusedCreatedText
                        itemAccessedText: fileView.focusedAccessedText
                        itemFileTypeText: fileView.focusedFileTypeText
                        itemRating: fileView.focusedRating
                        itemPermissions: fileView.focusedPermissions
                        itemMimeType: fileView.focusedMimeType
                        onOpenInStudio: function(p) { root.openStudioFile(p) }
                        onCloseRequested: root.inspectorVisible = false
                    }
                }
            }
        }

        // Status Bar with Folder Icon Resizer Slider (24..160px)
        StatusBar {
            Layout.fillWidth: true
            theme: themeHelper
            itemCount: appBridge.item_count
            selectedCount: root.selectedFiles.length
            totalSizeText: appBridge.total_size_text
            freeSpaceText: appBridge.free_space_text
            statusMessage: appBridge.status_message
            sharingEnabled: appBridge.sharing_enabled
            connectedPeers: appBridge.connected_peers
            iconSize: appBridge.icon_size
            onIconSizeUpdated: function(sz) {
                appBridge.set_preferences_json(JSON.stringify({ icon_size: sz }))
            }
        }
    }

    // Dynamic Context Menu (Built-in + KDE Service Menus + Ratings + Folder Colors)
    Menu {
        id: contextMenu

        MenuItem {
            visible: !root.contextTargetIsDir
            text: qsTr("Open in All-in-One Studio")
            onTriggered: root.openStudioFile(root.contextTargetPath)
        }
        MenuItem {
            text: root.contextTargetIsDir ? qsTr("Open Folder") : qsTr("Open with System App")
            onTriggered: appBridge.open_item(root.contextTargetPath)
        }
        MenuItem {
            text: qsTr("Open in New Tab")
            visible: root.contextTargetIsDir
            onTriggered: root.addTab(root.contextTargetPath)
        }
        MenuItem {
            text: qsTr("Run in External Terminal Here")
            onTriggered: appBridge.open_terminal(root.contextTargetIsDir ? root.contextTargetPath : appBridge.current_path)
        }
        MenuSeparator {}
        MenuItem {
            visible: root.splitViewEnabled
            text: qsTr("Copy to Other Pane")
            onTriggered: appBridge.transfer_to_pane(root.selectedFiles.join("\n"), appBridge.secondary_path, false)
        }
        MenuItem {
            visible: root.splitViewEnabled
            text: qsTr("Move to Other Pane")
            onTriggered: appBridge.transfer_to_pane(root.selectedFiles.join("\n"), appBridge.secondary_path, true)
        }
        MenuItem {
            text: qsTr("Cut")
            onTriggered: appBridge.set_clipboard(root.selectedFiles.join("\n"), "cut")
        }
        MenuItem {
            text: qsTr("Copy")
            onTriggered: appBridge.set_clipboard(root.selectedFiles.join("\n"), "copy")
        }
        MenuItem {
            text: qsTr("Paste")
            enabled: appBridge.clipboard_count > 0
            onTriggered: appBridge.paste_clipboard()
        }
        MenuItem {
            text: qsTr("Duplicate")
            onTriggered: appBridge.duplicate_item(root.contextTargetPath)
        }
        MenuSeparator {}
        MenuItem {
            text: qsTr("'Compress' Selected to .zip (Greedy Adaptive)")
            onTriggered: appBridge.compress_items_optimal(root.selectedFiles.join("\n"), "", "zip")
        }
        MenuItem {
            text: qsTr("'Compress' Optimal Lossless (.tar.zst, Lowest TBW)")
            onTriggered: appBridge.compress_items_optimal(root.selectedFiles.join("\n"), "", "zst")
        }
        MenuItem {
            visible: root.isArchivePath(root.contextTargetPath)
            text: qsTr("'Extract' Archive Here")
            onTriggered: appBridge.extract_archive(root.contextTargetPath)
        }
        MenuItem {
            visible: root.isIsoPath(root.contextTargetPath)
            text: qsTr("Mount ISO Image (udisksctl)")
            onTriggered: appBridge.mount_iso_file(root.contextTargetPath)
        }
        Menu {
            title: qsTr("Assign 5-Star Rating")
            MenuItem { text: qsTr("Clear Rating (☆☆☆☆☆)"); onTriggered: appBridge.set_item_rating(root.contextTargetPath, 0) }
            MenuItem { text: "★☆☆☆☆ (1)"; onTriggered: appBridge.set_item_rating(root.contextTargetPath, 1) }
            MenuItem { text: "★★☆☆☆ (2)"; onTriggered: appBridge.set_item_rating(root.contextTargetPath, 2) }
            MenuItem { text: "★★★☆☆ (3)"; onTriggered: appBridge.set_item_rating(root.contextTargetPath, 3) }
            MenuItem { text: "★★★★☆ (4)"; onTriggered: appBridge.set_item_rating(root.contextTargetPath, 4) }
            MenuItem { text: "★★★★★ (5)"; onTriggered: appBridge.set_item_rating(root.contextTargetPath, 5) }
        }
        Menu {
            title: qsTr("Set Folder Color & Icon")
            visible: root.contextTargetIsDir
            MenuItem { text: qsTr("Reset Default"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "", "") }
            MenuItem { text: qsTr("Garuda Teal (#0e8a7d)"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "#0e8a7d", "") }
            MenuItem { text: qsTr("Cyan (#38bdf8)"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "#38bdf8", "") }
            MenuItem { text: qsTr("Green (#10b981)"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "#10b981", "") }
            MenuItem { text: qsTr("Amber (#f59e0b)"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "#f59e0b", "") }
            MenuItem { text: qsTr("Orange (#f97316)"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "#f97316", "") }
            MenuItem { text: qsTr("Red (#ef4444)"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "#ef4444", "") }
            MenuItem { text: qsTr("Violet (#a855f7)"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "#a855f7", "") }
            MenuItem { text: qsTr("Pink (#ec4899)"); onTriggered: appBridge.set_folder_style(root.contextTargetPath, "#ec4899", "") }
        }
        Menu {
            title: qsTr("KDE Service Menus")
            visible: root.customServiceActions.length > 0
            Repeater {
                model: root.customServiceActions
                MenuItem {
                    text: modelData.name
                    onTriggered: appBridge.run_service_action(modelData.exec_cmd, root.selectedFiles.join("\n"))
                }
            }
            MenuSeparator {}
            MenuItem {
                text: qsTr("Download Services & Plugins...")
                onTriggered: downloadServicesDialog.open()
            }
        }
        MenuSeparator {}
        MenuItem {
            text: qsTr("Rename...")
            onTriggered: {
                renameInput.text = root.contextTargetName
                renameDialog.open()
            }
        }
        MenuItem {
            text: qsTr("Batch Rename...")
            onTriggered: batchRenameDialog.open()
        }
        MenuItem {
            text: qsTr("Move to Trash")
            onTriggered: appBridge.delete_item(root.contextTargetPath, true)
        }
        MenuItem {
            text: qsTr("Delete Permanently")
            onTriggered: appBridge.delete_item(root.contextTargetPath, false)
        }
        MenuSeparator {}
        MenuItem {
            text: qsTr("Inspect / Checksums (F11)")
            onTriggered: root.inspectorVisible = true
        }
        Menu {
            title: qsTr("GitHub & Git Operations")
            MenuItem {
                text: qsTr("Open GitHub Manager & Auto Sign-In...")
                onTriggered: githubDialog.open()
            }
            MenuItem {
                text: qsTr("Git Pull (Active Folder / Repo)")
                onTriggered: appBridge.github_pull(root.contextTargetIsDir ? root.contextTargetPath : appBridge.current_path)
            }
            MenuItem {
                text: qsTr("Git Push (Active Folder / Repo)")
                onTriggered: appBridge.github_push(root.contextTargetIsDir ? root.contextTargetPath : appBridge.current_path, false)
            }
            MenuItem {
                visible: !root.contextTargetIsDir
                text: qsTr("Share Selected as GitHub Gist")
                onTriggered: appBridge.github_create_gist(root.selectedFiles.join("\n"), "Shared from KaaL File Explorer", false)
            }
        }
        MenuItem {
            text: qsTr("Share via LAN Airdrop")
            onTriggered: root.shareSelected()
        }
    }

    // Lazy-loaded All-in-One Studio Window
    Loader {
        id: studioLoader
        active: false
        source: "qrc:/StudioWindow.qml"
        onLoaded: {
            item.theme = themeHelper
            if (root.pendingStudioPath.length > 0) {
                var target = root.pendingStudioPath
                root.pendingStudioPath = ""
                item.openFile(target)
            } else if (root.pendingStudioShow) {
                root.pendingStudioShow = false
                item.show()
                item.raise()
            }
        }
    }

    // Feature Suite Dialogs
    PreferencesDialog {
        id: preferencesDialog
        theme: themeHelper
        onOpenThemeEditorRequested: themeEditorDialog.open()
        onOpenDownloadServicesRequested: downloadServicesDialog.open()
        onOpenShortcutsRequested: shortcutsDialog.open()
        onOpenToolbarConfigRequested: toolbarConfigDialog.open()
        onOpenDrivesManagerRequested: drivesManagerDialog.open()
    }

    GitHubDialog {
        id: githubDialog
        theme: themeHelper
        selectedPathsText: root.selectedFiles.join("\n")
    }

    DrivesManagerDialog {
        id: drivesManagerDialog
        theme: themeHelper
        onNavigateToPath: function(path) { root.navigateTo(path) }
    }

    ToolbarConfigDialog {
        id: toolbarConfigDialog
        theme: themeHelper
    }

    DownloadServicesDialog {
        id: downloadServicesDialog
        theme: themeHelper
    }

    ThemeEditorDialog {
        id: themeEditorDialog
        theme: themeHelper
        onOpenDownloadStoreRequested: downloadServicesDialog.open()
    }

    CacheCleanerDialog {
        id: cacheCleanerDialog
        theme: themeHelper
    }

    LargeFilesDialog {
        id: largeFilesDialog
        theme: themeHelper
    }

    AppUninstallerDialog {
        id: appUninstallerDialog
        theme: themeHelper
    }

    FileSearchDialog {
        id: fileSearchDialog
        theme: themeHelper
        onOpenInStudioRequested: function(path) { root.openStudioFile(path) }
    }

    BatchRenameDialog {
        id: batchRenameDialog
        selectedPaths: root.selectedFiles
    }

    FolderDialog {
        id: openFolderDialog
        title: qsTr("Open Folder")
        currentFolder: "file://" + appBridge.current_path
        onAccepted: root.navigateTo(selectedFolder.toString())
    }

    Dialog {
        id: newFolderDialog
        title: qsTr("Create New Folder")
        modal: true
        anchors.centerIn: parent
        standardButtons: Dialog.Ok | Dialog.Cancel
        TextField {
            id: newFolderInput
            width: 320
            placeholderText: qsTr("Folder name")
            onAccepted: newFolderDialog.accept()
        }
        onOpened: { newFolderInput.text = ""; newFolderInput.forceActiveFocus() }
        onAccepted: appBridge.create_folder(newFolderInput.text)
    }

    Dialog {
        id: newFileDialog
        title: qsTr("Create New File (TXT / MD / Code)")
        modal: true
        anchors.centerIn: parent
        standardButtons: Dialog.Ok | Dialog.Cancel
        TextField {
            id: newFileInput
            width: 320
            placeholderText: qsTr("notes.md")
            onAccepted: newFileDialog.accept()
        }
        onOpened: { newFileInput.text = ""; newFileInput.forceActiveFocus() }
        onAccepted: {
            if (appBridge.create_file(newFileInput.text)) {
                root.openStudioFile(appBridge.current_path + "/" + newFileInput.text)
            }
        }
    }

    Dialog {
        id: renameDialog
        title: qsTr("Rename Item")
        modal: true
        anchors.centerIn: parent
        standardButtons: Dialog.Ok | Dialog.Cancel
        TextField {
            id: renameInput
            width: 320
            onAccepted: renameDialog.accept()
        }
        onOpened: renameInput.forceActiveFocus()
        onAccepted: appBridge.rename_item(root.contextTargetPath, renameInput.text)
    }

    Dialog {
        id: confirmDeleteDialog
        title: root.pendingDeleteUseTrash ? qsTr("Move to Trash") : qsTr("Delete Permanently")
        modal: true
        width: 440
        anchors.centerIn: parent
        standardButtons: Dialog.Yes | Dialog.No
        Label {
            width: confirmDeleteDialog.availableWidth
            text: root.pendingDeleteUseTrash
                ? qsTr("Move %1 selected item(s) to Trash?").arg(root.pendingDeletePaths.length)
                : qsTr("Permanently delete %1 selected item(s)? This cannot be undone.").arg(root.pendingDeletePaths.length)
            wrapMode: Text.WordWrap
        }
        onAccepted: {
            appBridge.delete_items(root.pendingDeletePaths.join("\n"), root.pendingDeleteUseTrash)
            root.activeFileView().clearSelection()
            root.pendingDeletePaths = []
        }
    }

    Dialog {
        id: shortcutsDialog
        title: qsTr("Keyboard Shortcuts")
        modal: true
        width: 560
        height: 520
        anchors.centerIn: parent
        standardButtons: Dialog.Close

        ColumnLayout {
            anchors.fill: parent
            spacing: 8
            ScrollView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                contentWidth: availableWidth
                Label {
                    width: parent.width
                    text: root.formatShortcutsText()
                    font.pixelSize: 12
                    wrapMode: Text.WordWrap
                }
            }
            Button {
                text: qsTr("Customize Key Bindings in Preferences...")
                onClicked: {
                    shortcutsDialog.close()
                    preferencesDialog.activeCategory = 7
                    preferencesDialog.open()
                }
            }
        }
    }

    Dialog {
        id: aboutDialog
        title: qsTr("About KaaL File Explorer")
        modal: true
        width: 540
        anchors.centerIn: parent
        standardButtons: Dialog.Close

        ColumnLayout {
            width: aboutDialog.availableWidth
            spacing: 8
            Label {
                text: qsTr("KaaL File Explorer v") + appBridge.app_version
                font.bold: true
                font.pixelSize: 15
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
            }
            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: qsTr("Universal Cross-Platform File Explorer & Utility Suite\n• HDD / NVMe / USB / SD Mount, Unmount, Eject & NTFS Auto-Recovery\n• Multi-Select Checkboxes, 5-Star Ratings, Item Counts & Created/Modified/Edited Details\n• KDE Color Schemes (.colors), Live Folder Color & Theme Editor\n• Windows Explorer Command Ribbon Expander, Dual-Pane Toolbar Builder & Profiles\n• KDE Service Menus & Plugins Store, Encrypted LAN Airdrop & All-in-One Studio (Audio/Video Noise Cancel + OBS Capture)")
            }
        }
    }

    BoosterPalette {
        id: boosterPalette
        theme: themeHelper
        onActionRequested: function(actionId, itemPath) {
            if (actionId === "action:split_view") root.splitViewEnabled = !root.splitViewEnabled
            else if (actionId === "action:inspector") root.inspectorVisible = !root.inspectorVisible
            else if (actionId === "action:terminal") root.terminalVisible = !root.terminalVisible
            else if (actionId === "action:drives") drivesManagerDialog.open()
            else if (actionId === "action:studio") root.openStudioFile(root.selectedFiles.length > 0 ? root.selectedFiles[0] : "")
            else if (actionId === "action:preferences") preferencesDialog.open()
            else if (actionId === "open" && itemPath && itemPath.length > 0) appBridge.open_item(itemPath)
        }
    }
}
