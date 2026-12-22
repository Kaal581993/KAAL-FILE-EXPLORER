import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Configure — KaaL File Explorer")
    modal: true
    width: 780
    height: 600
    anchors.centerIn: parent

    property var theme
    property int activeCategory: 0
    property var categories: [
        { idx: 0, title: qsTr("Interface"), icon: "qrc:/icons/folder.svg" },
        { idx: 1, title: qsTr("View & Details"), icon: "qrc:/icons/view-grid.svg" },
        { idx: 2, title: qsTr("Themes & Colors"), icon: "qrc:/icons/studio.svg" },
        { idx: 3, title: qsTr("Context Menu"), icon: "qrc:/icons/settings.svg" },
        { idx: 4, title: qsTr("Toolbars"), icon: "qrc:/icons/split-view.svg" },
        { idx: 5, title: qsTr("Drives & NTFS"), icon: "qrc:/icons/drive-removable.svg" },
        { idx: 6, title: qsTr("Trash & Safety"), icon: "qrc:/icons/trash.svg" },
        { idx: 7, title: qsTr("Key Bindings"), icon: "qrc:/icons/settings.svg" },
        { idx: 8, title: qsTr("Updates & Daemon"), icon: "qrc:/icons/refresh.svg" }
    ]

    property var servicesList: []
    property var kbDraft: ({})
    property var kbDefaults: ({})
    property string recordingActionId: ""
    property int kbRevision: 0
    property var kbCatalog: [
        { id: "go_back", group: "Navigation", label: qsTr("Go Back / Previous Directory") },
        { id: "go_forward", group: "Navigation", label: qsTr("Go Forward") },
        { id: "go_up", group: "Navigation", label: qsTr("Go to Parent Directory") },
        { id: "go_home", group: "Navigation", label: qsTr("Go Home") },
        { id: "focus_location", group: "Navigation", label: qsTr("Focus Location Bar") },
        { id: "refresh", group: "Navigation", label: qsTr("Reload Directory") },
        { id: "open_selected", group: "Selection & Files", label: qsTr("Open Selected Folder / File") },
        { id: "rename_item", group: "Selection & Files", label: qsTr("Rename / Batch Rename") },
        { id: "delete_trash", group: "Selection & Files", label: qsTr("Move Selected to Trash") },
        { id: "delete_permanent", group: "Selection & Files", label: qsTr("Delete Permanently") },
        { id: "duplicate_item", group: "Selection & Files", label: qsTr("Duplicate Selected") },
        { id: "new_folder", group: "Selection & Files", label: qsTr("Create New Folder") },
        { id: "new_file", group: "Selection & Files", label: qsTr("Create New File") },
        { id: "select_all", group: "Selection & Files", label: qsTr("Select All Items") },
        { id: "invert_selection", group: "Selection & Files", label: qsTr("Invert Selection") },
        { id: "clear_selection", group: "Selection & Files", label: qsTr("Clear Selection") },
        { id: "cut", group: "Clipboard", label: qsTr("Cut Selected") },
        { id: "copy", group: "Clipboard", label: qsTr("Copy Selected") },
        { id: "paste", group: "Clipboard", label: qsTr("Paste Clipboard") },
        { id: "compress_zip", group: "Clipboard", label: qsTr("Compress Selected (.zip)") },
        { id: "filter_folder", group: "Search & View", label: qsTr("Quick Filter Current Folder") },
        { id: "recursive_search", group: "Search & View", label: qsTr("Recursive File Search") },
        { id: "toggle_hidden", group: "Search & View", label: qsTr("Show / Hide Dotfiles") },
        { id: "view_grid", group: "Search & View", label: qsTr("Grid View") },
        { id: "view_list", group: "Search & View", label: qsTr("List View") },
        { id: "view_compact", group: "Search & View", label: qsTr("Compact View") },
        { id: "new_tab", group: "Tabs & Panes", label: qsTr("New Tab") },
        { id: "close_tab", group: "Tabs & Panes", label: qsTr("Close Active Tab") },
        { id: "next_tab", group: "Tabs & Panes", label: qsTr("Next Tab") },
        { id: "prev_tab", group: "Tabs & Panes", label: qsTr("Previous Tab") },
        { id: "toggle_split_view", group: "Tabs & Panes", label: qsTr("Toggle Split View (Dual Pane)") },
        { id: "switch_pane", group: "Tabs & Panes", label: qsTr("Switch Active Pane") },
        { id: "toggle_inspector", group: "Tools & Panels", label: qsTr("Toggle Inspector Panel") },
        { id: "toggle_sidebar", group: "Tools & Panels", label: qsTr("Toggle Sidebar") },
        { id: "toggle_terminal", group: "Tools & Panels", label: qsTr("Toggle Embedded Terminal") },
        { id: "open_external_terminal", group: "Tools & Panels", label: qsTr("Open External Terminal") },
        { id: "toggle_sharing", group: "Tools & Panels", label: qsTr("Toggle LAN Airdrop Panel") },
        { id: "open_studio", group: "Tools & Panels", label: qsTr("Open All-in-One Studio") },
        { id: "open_booster", group: "Tools & Panels", label: qsTr("Open Booster Command Palette") },
        { id: "open_preferences", group: "Tools & Panels", label: qsTr("Open Preferences") }
    ]

    signal openThemeEditorRequested()
    signal openDownloadServicesRequested()
    signal openShortcutsRequested()
    signal openToolbarConfigRequested()
    signal openDrivesManagerRequested()

    onOpened: loadFromBridge()

    function filteredCategories() {
        var q = railSearch.text.trim().toLowerCase()
        if (q.length === 0) return categories
        var out = []
        for (var i = 0; i < categories.length; i++) {
            if (categories[i].title.toLowerCase().indexOf(q) !== -1) out.push(categories[i])
        }
        return out
    }

    function reloadServices() {
        try {
            servicesList = JSON.parse(appBridge.list_services_json())
        } catch (e) {
            servicesList = []
        }
    }

    function filteredServices() {
        var q = svcSearch.text.trim().toLowerCase()
        if (q.length === 0) return servicesList
        var out = []
        for (var i = 0; i < servicesList.length; i++) {
            var s = servicesList[i]
            if (s.name.toLowerCase().indexOf(q) !== -1
                || s.description.toLowerCase().indexOf(q) !== -1
                || s.category.toLowerCase().indexOf(q) !== -1) {
                out.push(s)
            }
        }
        return out
    }

    function reloadKeybindings() {
        try {
            kbDraft = JSON.parse(appBridge.get_keybindings_json())
            kbDefaults = JSON.parse(appBridge.get_default_keybindings_json())
        } catch (e) {
            kbDraft = {}
            kbDefaults = {}
        }
        recordingActionId = ""
        kbRevision += 1
    }

    function filteredKeyBindings() {
        var rev = kbRevision // reactive dependency
        var q = kbSearch.text.trim().toLowerCase()
        var out = []
        for (var i = 0; i < kbCatalog.length; i++) {
            var item = kbCatalog[i]
            var seq = kbDraft[item.id] !== undefined ? kbDraft[item.id] : (kbDefaults[item.id] || "")
            if (q.length === 0
                || item.label.toLowerCase().indexOf(q) !== -1
                || item.group.toLowerCase().indexOf(q) !== -1
                || seq.toLowerCase().indexOf(q) !== -1) {
                out.push({ id: item.id, group: item.group, label: item.label, seq: seq, rev: rev })
            }
        }
        return out
    }

    function findConflictMessage() {
        var rev = kbRevision
        var seen = {}
        var conflicts = []
        for (var i = 0; i < kbCatalog.length; i++) {
            var item = kbCatalog[i]
            var seq = kbDraft[item.id] !== undefined ? kbDraft[item.id] : ""
            if (seq.length === 0) continue
            if (seen[seq]) {
                conflicts.push(seq + " (" + seen[seq] + " & " + item.label + ")")
            } else {
                seen[seq] = item.label
            }
        }
        return conflicts.length > 0 ? qsTr("Duplicate shortcuts: ") + conflicts.join(", ") : ""
    }

    function eventToShortcutString(event) {
        var k = event.key
        if (k === Qt.Key_Control || k === Qt.Key_Shift || k === Qt.Key_Alt || k === Qt.Key_Meta || k === Qt.Key_AltGr) {
            return ""
        }
        var parts = []
        if (event.modifiers & Qt.ControlModifier) parts.push("Ctrl")
        if (event.modifiers & Qt.ShiftModifier) parts.push("Shift")
        if (event.modifiers & Qt.AltModifier) parts.push("Alt")
        if (event.modifiers & Qt.MetaModifier) parts.push("Meta")

        var keyName = ""
        if (k === Qt.Key_Backspace) keyName = "Backspace"
        else if (k === Qt.Key_Delete) keyName = "Delete"
        else if (k === Qt.Key_Return || k === Qt.Key_Enter) keyName = "Return"
        else if (k === Qt.Key_Escape) keyName = "Escape"
        else if (k === Qt.Key_Tab || k === Qt.Key_Backtab) keyName = "Tab"
        else if (k === Qt.Key_Space) keyName = "Space"
        else if (k === Qt.Key_Home) keyName = "Home"
        else if (k === Qt.Key_End) keyName = "End"
        else if (k === Qt.Key_PageUp) keyName = "PageUp"
        else if (k === Qt.Key_PageDown) keyName = "PageDown"
        else if (k === Qt.Key_Left) keyName = "Left"
        else if (k === Qt.Key_Right) keyName = "Right"
        else if (k === Qt.Key_Up) keyName = "Up"
        else if (k === Qt.Key_Down) keyName = "Down"
        else if (k === Qt.Key_Insert) keyName = "Insert"
        else if (k >= Qt.Key_F1 && k <= Qt.Key_F12) keyName = "F" + (k - Qt.Key_F1 + 1)
        else if (k >= Qt.Key_0 && k <= Qt.Key_9) keyName = String.fromCharCode(k)
        else if (k >= Qt.Key_A && k <= Qt.Key_Z) keyName = String.fromCharCode(k)
        else if (k === Qt.Key_Comma) keyName = ","
        else if (k === Qt.Key_Period) keyName = "."
        else if (k === Qt.Key_Slash) keyName = "/"
        else if (event.text && event.text.length === 1 && event.text.charCodeAt(0) > 32) keyName = event.text.toUpperCase()

        if (keyName.length === 0) return ""
        parts.push(keyName)
        return parts.join("+")
    }

    function loadFromBridge() {
        var idxTheme = 0
        if (appBridge.theme_mode === "light") idxTheme = 1
        else if (appBridge.theme_mode === "dark") idxTheme = 2
        else if (appBridge.theme_mode === "high_contrast") idxTheme = 3
        themeCombo.currentIndex = idxTheme

        iconPackCombo.currentIndex = appBridge.icon_pack_mode === "system" ? 0 : 1
        iconSizeSpin.value = appBridge.icon_size
        showHiddenCb.checked = appBridge.show_hidden
        singleClickCb.checked = appBridge.single_click_open
        showCheckboxesCb.checked = appBridge.show_checkboxes

        cardItemCountCb.checked = appBridge.card_show_item_count
        cardTimestampsCb.checked = appBridge.card_show_timestamps
        cardTypeCb.checked = appBridge.card_show_type
        cardRatingCb.checked = appBridge.card_show_rating
        folderThumbsCb.checked = appBridge.folder_thumbnails

        showExclusiveCb.checked = appBridge.show_exclusive_toolbar
        toolbarExpandedCb.checked = appBridge.toolbar_expanded

        autoMountCb.checked = appBridge.auto_mount_removable
        confirmDeleteCb.checked = appBridge.confirm_delete
        sharingCb.checked = appBridge.sharing_enabled
        largeMinSpin.value = appBridge.large_file_min_mb

        autoCheckUpdatesCb.checked = appBridge.auto_check_updates
        updateDaemonCb.checked = appBridge.update_daemon_enabled
        autoUpdateCb.checked = appBridge.auto_update_enabled
        var hrs = appBridge.update_check_interval_hours
        var ivals = [1, 6, 12, 24, 168]
        var ivIdx = ivals.indexOf(hrs)
        updateIntervalCombo.currentIndex = ivIdx >= 0 ? ivIdx : 1

        reloadServices()
        reloadKeybindings()
    }

    function applyChanges() {
        var themes = ["system", "light", "dark", "high_contrast"]
        var ivals = [1, 6, 12, 24, 168]
        var payload = JSON.stringify({
            theme_mode: themes[themeCombo.currentIndex] || "system",
            icon_pack_mode: iconPackCombo.currentIndex === 0 ? "system" : "kaal",
            icon_size: iconSizeSpin.value,
            show_hidden: showHiddenCb.checked,
            single_click_open: singleClickCb.checked,
            show_checkboxes: showCheckboxesCb.checked,
            card_show_item_count: cardItemCountCb.checked,
            card_show_timestamps: cardTimestampsCb.checked,
            card_show_type: cardTypeCb.checked,
            card_show_rating: cardRatingCb.checked,
            folder_thumbnails: folderThumbsCb.checked,
            show_exclusive_toolbar: showExclusiveCb.checked,
            toolbar_expanded: toolbarExpandedCb.checked,
            auto_mount_removable: autoMountCb.checked,
            confirm_delete: confirmDeleteCb.checked,
            sharing_enabled: sharingCb.checked,
            large_file_min_mb: largeMinSpin.value,
            auto_check_updates: autoCheckUpdatesCb.checked,
            update_daemon_enabled: updateDaemonCb.checked,
            auto_update_enabled: autoUpdateCb.checked,
            update_check_interval_hours: ivals[updateIntervalCombo.currentIndex] || 6
        })
        appBridge.set_preferences_json(payload)
        appBridge.set_keybindings_json(JSON.stringify(kbDraft))
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12

            // Dolphin Screenshot-2 Left Navigation Rail
            ColumnLayout {
                Layout.preferredWidth: 175
                Layout.fillHeight: true
                spacing: 8

                TextField {
                    id: railSearch
                    Layout.fillWidth: true
                    placeholderText: qsTr("Search...")
                }

                Frame {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    padding: 4
                    ListView {
                        anchors.fill: parent
                        clip: true
                        spacing: 4
                        model: dlg.filteredCategories()
                        delegate: Rectangle {
                            width: ListView.view.width
                            height: 58
                            radius: 6
                            color: dlg.activeCategory === modelData.idx
                                ? (theme ? Qt.rgba(theme.primaryColor.r, theme.primaryColor.g, theme.primaryColor.b, 0.25) : "#20404a")
                                : "transparent"
                            border.color: dlg.activeCategory === modelData.idx ? (theme ? theme.primaryColor : "#3daee9") : "transparent"

                            ColumnLayout {
                                anchors.centerIn: parent
                                spacing: 4
                                Image {
                                    source: modelData.icon
                                    width: 24
                                    height: 24
                                    sourceSize: Qt.size(24, 24)
                                    Layout.alignment: Qt.AlignHCenter
                                }
                                Label {
                                    text: modelData.title
                                    font.pixelSize: 11
                                    font.bold: dlg.activeCategory === modelData.idx
                                    Layout.alignment: Qt.AlignHCenter
                                }
                            }

                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: dlg.activeCategory = modelData.idx
                            }
                        }
                    }
                }
            }

            // Right Configuration Stack
            StackLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                currentIndex: dlg.activeCategory

                // 0: Interface
                ColumnLayout {
                    spacing: 10
                    Label { text: qsTr("Interface & System Adaptation"); font.bold: true; font.pixelSize: 15 }
                    GroupBox {
                        title: qsTr("System Theme, Icon Pack & Selection")
                        Layout.fillWidth: true
                        GridLayout {
                            columns: 2
                            columnSpacing: 14
                            rowSpacing: 10
                            anchors.fill: parent

                            Label { text: qsTr("Base Color Theme:") }
                            ComboBox {
                                id: themeCombo
                                Layout.fillWidth: true
                                model: [
                                    qsTr("Adapt to System (") + appBridge.system_theme_detected + ")",
                                    qsTr("Light"),
                                    qsTr("Dark"),
                                    qsTr("High Contrast")
                                ]
                            }

                            Label { text: qsTr("Icon Pack:") }
                            ComboBox {
                                id: iconPackCombo
                                Layout.fillWidth: true
                                model: [
                                    qsTr("System Icon Pack (") + appBridge.system_icon_theme + ") + Gradient",
                                    qsTr("KaaL Gradient Icon Pack")
                                ]
                            }

                            Label { text: qsTr("Folder Icon Size (px):") }
                            SpinBox {
                                id: iconSizeSpin
                                from: 24
                                to: 160
                                stepSize: 4
                            }
                        }
                    }
                    CheckBox { id: showCheckboxesCb; Layout.fillWidth: true; text: qsTr("Show multi-select checkboxes on files & folders (Windows Explorer style)"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                    CheckBox { id: singleClickCb; Layout.fillWidth: true; text: qsTr("Single-click to open items (Dolphin style)"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                    CheckBox { id: showHiddenCb; Layout.fillWidth: true; text: qsTr("Show hidden dotfiles by default"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                    Button {
                        text: qsTr("Re-detect OS Theme & Icon Pack")
                        onClicked: {
                            appBridge.refresh_system_theme()
                            dlg.loadFromBridge()
                        }
                    }
                    Item { Layout.fillHeight: true }
                }

                // 1: View & Folder Card Details
                ColumnLayout {
                    spacing: 10
                    Label { text: qsTr("View Style & Folder Card Details"); font.bold: true; font.pixelSize: 15 }
                    GroupBox {
                        title: qsTr("Information Shown Under Folders & Files (Dolphin Style)")
                        Layout.fillWidth: true
                        ColumnLayout {
                            anchors.fill: parent
                            spacing: 6
                            CheckBox { id: cardItemCountCb; Layout.fillWidth: true; text: qsTr("Show folder item counts (e.g. '12 items') & file sizes"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                            CheckBox { id: cardTimestampsCb; Layout.fillWidth: true; text: qsTr("Show Created, Modified & Edited/Accessed timestamps on cards"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                            CheckBox { id: cardTypeCb; Layout.fillWidth: true; text: qsTr("Show File Type label ('Folder', 'PDF Document', 'PNG Image')"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                            CheckBox { id: cardRatingCb; Layout.fillWidth: true; text: qsTr("Show interactive 5-star Ratings (★) below cards & in Inspector"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                            CheckBox { id: folderThumbsCb; Layout.fillWidth: true; text: qsTr("Show miniature folder content preview thumbnails on folder icons"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                        }
                    }
                    Item { Layout.fillHeight: true }
                }

                // 2: Themes & Folder Colors
                ColumnLayout {
                    spacing: 10
                    Label { text: qsTr("KDE Color Schemes & Folder Color Editor"); font.bold: true; font.pixelSize: 15 }
                    Label {
                        text: appBridge.custom_theme_enabled
                            ? qsTr("Active Scheme: %1  |  Folder Tint: %2").arg(appBridge.selected_kde_scheme).arg(appBridge.custom_folder_color)
                            : qsTr("Currently using adaptive OS / Base theme.")
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }
                    RowLayout {
                        spacing: 8
                        Button {
                            text: qsTr("Open Theme & Folder Color Editor...")
                            highlighted: true
                            onClicked: dlg.openThemeEditorRequested()
                        }
                        Button {
                            text: qsTr("Download KDE Themes...")
                            onClicked: dlg.openDownloadServicesRequested()
                        }
                    }
                    Item { Layout.fillHeight: true }
                }

                // 3: Context Menu (Dolphin Screenshot 2 faithful layout!)
                ColumnLayout {
                    spacing: 8
                    Label { text: qsTr("Context Menu"); font.bold: true; font.pixelSize: 15 }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8
                        TextField {
                            id: svcSearch
                            Layout.fillWidth: true
                            placeholderText: qsTr("Search...")
                        }
                        Button {
                            text: qsTr("Download Services...")
                            onClicked: dlg.openDownloadServicesRequested()
                        }
                        Button {
                            text: qsTr("Shortcuts...")
                            onClicked: dlg.openShortcutsRequested()
                        }
                    }

                    Frame {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        padding: 4
                        ListView {
                            anchors.fill: parent
                            clip: true
                            spacing: 2
                            model: dlg.filteredServices()
                            ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }
                            delegate: RowLayout {
                                width: ListView.view.width - 10
                                height: 34
                                spacing: 6
                                CheckBox {
                                    checked: modelData.enabled
                                    text: modelData.name
                                    font.pixelSize: 12
                                    Layout.fillWidth: true
                                    onToggled: {
                                        appBridge.set_service_enabled(modelData.id, checked)
                                        dlg.reloadServices()
                                    }
                                    ToolTip.visible: hovered
                                    ToolTip.text: (modelData.desktop_path && modelData.desktop_path.length > 0)
                                        ? modelData.desktop_path
                                        : modelData.description
                                }
                                Label {
                                    text: modelData.category
                                    font.pixelSize: 10
                                    color: theme ? theme.textSecondaryColor : "#888888"
                                }
                            }
                        }
                    }
                }

                // 4: Toolbars & Ribbon Expander
                ColumnLayout {
                    spacing: 10
                    Label { text: qsTr("Toolbars, Ribbon Panel & Multi-Toolbar Installer"); font.bold: true; font.pixelSize: 15 }
                    CheckBox { id: showExclusiveCb; Layout.fillWidth: true; text: qsTr("Show Command & Suite Toolbar"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                    CheckBox { id: toolbarExpandedCb; Layout.fillWidth: true; text: qsTr("Expand Windows Explorer-style multi-tab Ribbon Panel"); contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing } }
                    Label {
                        text: qsTr("Active Toolbar Profile: %1").arg(appBridge.active_toolbar_profile)
                        color: theme ? theme.primaryColor : "#3daee9"
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }
                    Button {
                        text: qsTr("Configure Toolbars & Install Toolbar Profiles...")
                        highlighted: true
                        onClicked: dlg.openToolbarConfigRequested()
                    }
                    Item { Layout.fillHeight: true }
                }

                // 5: Drives & NTFS
                ColumnLayout {
                    spacing: 10
                    Label { text: qsTr("HDD, USB, SD Card & NTFS Storage Options"); font.bold: true; font.pixelSize: 15 }
                    CheckBox {
                        id: autoMountCb
                        Layout.fillWidth: true
                        text: qsTr("Show unmounted HDD / USB / SD partitions in Sidebar for one-click Mount")
                        contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing }
                    }
                    Label {
                        text: qsTr("Includes automatic NTFS dirty-bit / Windows hibernation detection, ntfs-3g/ntfs3 fallback, safe eject, and diagnostic recovery script.")
                        wrapMode: Text.WordWrap
                        color: theme ? theme.textSecondaryColor : "#9aa3b2"
                        Layout.fillWidth: true
                    }
                    Button {
                        text: qsTr("Open Drives, USB/SD & NTFS Recovery Manager...")
                        highlighted: true
                        onClicked: dlg.openDrivesManagerRequested()
                    }
                    Item { Layout.fillHeight: true }
                }

                // 6: Trash & Safety
                ColumnLayout {
                    spacing: 10
                    Label { text: qsTr("Trash, Safety & LAN Airdrop"); font.bold: true; font.pixelSize: 15 }
                    CheckBox { id: confirmDeleteCb; text: qsTr("Confirm before permanent deletion") }
                    CheckBox { id: sharingCb; text: qsTr("Enable encrypted LAN Airdrop File Sharing (mDNS + TCP)") }
                    RowLayout {
                        spacing: 10
                        Label { text: qsTr("Large Files threshold (MB):") }
                        SpinBox { id: largeMinSpin; from: 1; to: 10240; stepSize: 10 }
                    }
                    Item { Layout.fillHeight: true }
                }

                // 7: Key Bindings Configurator
                ColumnLayout {
                    spacing: 8
                    Label { text: qsTr("Key Bindings Configurator"); font.bold: true; font.pixelSize: 15 }
                    Label {
                        text: qsTr("Built-in view keys: Arrow keys move selection, Shift+Arrows extend multi-selection, Ctrl+Arrows move focus, Space toggles selection, Type-ahead jumps to items.")
                        wrapMode: Text.WordWrap
                        font.pixelSize: 11
                        color: theme ? theme.textSecondaryColor : "#888888"
                        Layout.fillWidth: true
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8
                        TextField {
                            id: kbSearch
                            Layout.fillWidth: true
                            placeholderText: qsTr("Filter actions or shortcuts...")
                        }
                        Button {
                            text: qsTr("Reset All")
                            onClicked: {
                                kbDraft = JSON.parse(appBridge.reset_keybindings_defaults())
                                recordingActionId = ""
                                kbRevision += 1
                            }
                        }
                    }

                    // Key Capture Banner
                    Rectangle {
                        Layout.fillWidth: true
                        height: visible ? 36 : 0
                        visible: dlg.recordingActionId.length > 0
                        radius: 6
                        color: theme ? Qt.rgba(theme.primaryColor.r, theme.primaryColor.g, theme.primaryColor.b, 0.2) : "#20404a"
                        border.color: theme ? theme.primaryColor : "#3daee9"

                        Item {
                            id: keyCaptureTarget
                            anchors.fill: parent
                            focus: dlg.recordingActionId.length > 0
                            Keys.onPressed: function(event) {
                                if (dlg.recordingActionId.length === 0) return
                                var seq = dlg.eventToShortcutString(event)
                                if (seq.length > 0) {
                                    var copy = Object.assign({}, dlg.kbDraft)
                                    copy[dlg.recordingActionId] = seq
                                    dlg.kbDraft = copy
                                    dlg.recordingActionId = ""
                                    dlg.kbRevision += 1
                                }
                                event.accepted = true
                            }
                        }

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            Label {
                                Layout.fillWidth: true
                                font.bold: true
                                font.pixelSize: 12
                                text: qsTr("Press the new key combination now for '%1'...").arg(dlg.recordingActionId)
                            }
                            Button {
                                text: qsTr("Cancel")
                                onClicked: dlg.recordingActionId = ""
                            }
                        }
                    }

                    Label {
                        visible: dlg.findConflictMessage().length > 0
                        text: dlg.findConflictMessage()
                        color: "#f59e0b"
                        font.pixelSize: 11
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }

                    Frame {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        padding: 4
                        ListView {
                            anchors.fill: parent
                            clip: true
                            spacing: 4
                            model: dlg.filteredKeyBindings()
                            ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }
                            delegate: RowLayout {
                                width: ListView.view.width - 10
                                height: 34
                                spacing: 8

                                Label {
                                    text: modelData.group
                                    font.pixelSize: 10
                                    Layout.preferredWidth: 105
                                    elide: Text.ElideRight
                                    color: theme ? theme.textSecondaryColor : "#888888"
                                }
                                Label {
                                    text: modelData.label
                                    font.pixelSize: 12
                                    Layout.fillWidth: true
                                    elide: Text.ElideRight
                                }
                                Button {
                                    text: dlg.recordingActionId === modelData.id ? qsTr("Press key...") : (modelData.seq.length > 0 ? modelData.seq : qsTr("(None)"))
                                    highlighted: dlg.recordingActionId === modelData.id
                                    Layout.preferredWidth: 125
                                    onClicked: {
                                        dlg.recordingActionId = (dlg.recordingActionId === modelData.id) ? "" : modelData.id
                                        if (dlg.recordingActionId.length > 0) keyCaptureTarget.forceActiveFocus()
                                    }
                                }
                                Button {
                                    text: qsTr("Reset")
                                    enabled: modelData.seq !== (dlg.kbDefaults[modelData.id] || "")
                                    onClicked: {
                                        var copy = Object.assign({}, dlg.kbDraft)
                                        copy[modelData.id] = dlg.kbDefaults[modelData.id] || ""
                                        dlg.kbDraft = copy
                                        dlg.kbRevision += 1
                                    }
                                }
                            }
                        }
                    }
                }

                // 8: Updates & Background Checker Daemon
                ColumnLayout {
                    spacing: 10
                    Label { text: qsTr("Auto-Updater & Background Update Daemon"); font.bold: true; font.pixelSize: 15 }

                    GroupBox {
                        title: qsTr("Release Status (GitHub Stable Channel)")
                        Layout.fillWidth: true
                        ColumnLayout {
                            anchors.fill: parent
                            spacing: 6
                            Label {
                                text: qsTr("Installed Version: v%1   |   Latest Stable: v%2").arg(appBridge.app_version).arg(appBridge.update_latest_version || appBridge.app_version)
                                font.bold: true
                            }
                            Label {
                                text: appBridge.update_status_message
                                wrapMode: Text.WordWrap
                                Layout.fillWidth: true
                                color: appBridge.update_available ? (theme ? theme.primaryColor : "#3daee9") : (theme ? theme.textSecondaryColor : "#888888")
                            }
                            RowLayout {
                                spacing: 8
                                Button {
                                    text: appBridge.update_checking ? qsTr("Checking...") : qsTr("Check Now")
                                    enabled: !appBridge.update_checking && !appBridge.update_installing
                                    onClicked: appBridge.check_for_updates(true)
                                }
                                Button {
                                    text: appBridge.update_installing ? qsTr("Installing...") : qsTr("Download & Install Update")
                                    highlighted: appBridge.update_available
                                    enabled: appBridge.update_available && !appBridge.update_installing && !appBridge.update_checking
                                    onClicked: appBridge.install_available_update()
                                }
                                Button {
                                    visible: appBridge.update_restart_required
                                    text: qsTr("Restart Now")
                                    highlighted: true
                                    onClicked: appBridge.restart_application()
                                }
                            }
                        }
                    }

                    GroupBox {
                        title: qsTr("Background Checker Daemon & Schedule")
                        Layout.fillWidth: true
                        ColumnLayout {
                            anchors.fill: parent
                            spacing: 8
                            CheckBox {
                                id: autoCheckUpdatesCb
                                Layout.fillWidth: true
                                text: qsTr("Automatically check for new stable GitHub releases")
                                contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing }
                            }
                            CheckBox {
                                id: updateDaemonCb
                                Layout.fillWidth: true
                                text: qsTr("Run background update checker daemon (in-app & systemd user unit)")
                                contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing }
                            }
                            CheckBox {
                                id: autoUpdateCb
                                Layout.fillWidth: true
                                text: qsTr("Automatically download and install stable updates (SHA-256 verified)")
                                contentItem: Text { text: parent.text; font: parent.font; color: theme ? theme.textPrimaryColor : "#eff1f5"; wrapMode: Text.WordWrap; verticalAlignment: Text.AlignVCenter; leftPadding: parent.indicator.width + parent.spacing }
                            }
                            RowLayout {
                                spacing: 10
                                Label { text: qsTr("Check interval:") }
                                ComboBox {
                                    id: updateIntervalCombo
                                    model: [qsTr("Every 1 hour"), qsTr("Every 6 hours"), qsTr("Every 12 hours"), qsTr("Every 24 hours"), qsTr("Weekly (168 hours)")]
                                }
                            }
                        }
                    }

                    Frame {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        visible: appBridge.update_release_notes.length > 0
                        ScrollView {
                            anchors.fill: parent
                            TextArea {
                                readOnly: true
                                wrapMode: TextArea.Wrap
                                text: appBridge.update_release_notes
                            }
                        }
                    }
                    Item { Layout.fillHeight: appBridge.update_release_notes.length === 0 }
                }
            }
        }

        // Dolphin Screenshot-2 Footer: Defaults | OK | Apply | Cancel
        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Button {
                text: qsTr("Defaults")
                onClicked: {
                    if (dlg.activeCategory === 3) {
                        appBridge.reset_services_defaults()
                        dlg.reloadServices()
                    } else if (dlg.activeCategory === 7) {
                        dlg.kbDraft = JSON.parse(appBridge.reset_keybindings_defaults())
                        dlg.recordingActionId = ""
                        dlg.kbRevision += 1
                    } else if (dlg.activeCategory === 8) {
                        autoCheckUpdatesCb.checked = true
                        updateDaemonCb.checked = true
                        autoUpdateCb.checked = false
                        updateIntervalCombo.currentIndex = 1
                    } else {
                        themeCombo.currentIndex = 0
                        iconPackCombo.currentIndex = 0
                        iconSizeSpin.value = 48
                        showCheckboxesCb.checked = true
                        cardItemCountCb.checked = true
                        cardTimestampsCb.checked = true
                        cardTypeCb.checked = true
                        cardRatingCb.checked = true
                        folderThumbsCb.checked = true
                        showExclusiveCb.checked = true
                        autoMountCb.checked = true
                        confirmDeleteCb.checked = true
                    }
                }
            }
            Item { Layout.fillWidth: true }
            Button {
                text: qsTr("OK")
                highlighted: true
                onClicked: {
                    dlg.applyChanges()
                    dlg.accept()
                }
            }
            Button {
                text: qsTr("Apply")
                onClicked: dlg.applyChanges()
            }
            Button {
                text: qsTr("Cancel")
                onClicked: dlg.reject()
            }
        }
    }
}
