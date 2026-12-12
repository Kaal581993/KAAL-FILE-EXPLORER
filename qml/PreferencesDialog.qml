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
        { idx: 6, title: qsTr("Trash & Safety"), icon: "qrc:/icons/trash.svg" }
    ]

    property var servicesList: []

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

        reloadServices()
    }

    function applyChanges() {
        var themes = ["system", "light", "dark", "high_contrast"]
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
            large_file_min_mb: largeMinSpin.value
        })
        appBridge.set_preferences_json(payload)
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
                    CheckBox { id: showCheckboxesCb; text: qsTr("Show multi-select checkboxes on files & folders (Windows Explorer style)") }
                    CheckBox { id: singleClickCb; text: qsTr("Single-click to open items (Dolphin style)") }
                    CheckBox { id: showHiddenCb; text: qsTr("Show hidden dotfiles by default") }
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
                            CheckBox { id: cardItemCountCb; text: qsTr("Show folder item counts (e.g. '12 items') & file sizes") }
                            CheckBox { id: cardTimestampsCb; text: qsTr("Show Created, Modified & Edited/Accessed timestamps on cards") }
                            CheckBox { id: cardTypeCb; text: qsTr("Show File Type label ('Folder', 'PDF Document', 'PNG Image')") }
                            CheckBox { id: cardRatingCb; text: qsTr("Show interactive 5-star Ratings (★) below cards & in Inspector") }
                            CheckBox { id: folderThumbsCb; text: qsTr("Show miniature folder content preview thumbnails on folder icons") }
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
                    CheckBox { id: showExclusiveCb; text: qsTr("Show Command & Suite Toolbar") }
                    CheckBox { id: toolbarExpandedCb; text: qsTr("Expand Windows Explorer-style multi-tab Ribbon Panel") }
                    Label {
                        text: qsTr("Active Toolbar Profile: %1").arg(appBridge.active_toolbar_profile)
                        color: theme ? theme.primaryColor : "#3daee9"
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
                        text: qsTr("Show unmounted HDD / USB / SD partitions in Sidebar for one-click Mount")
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
