import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Preferences — KaaL File Explorer")
    modal: true
    width: 640
    height: 540
    anchors.centerIn: parent

    property var theme
    property bool toolSearch: true
    property bool toolCache: true
    property bool toolLargeFiles: true
    property bool toolUninstaller: true
    property bool toolStudio: true
    property bool toolSplitView: true
    property bool toolTerminal: true
    property bool toolPreferences: true

    onOpened: loadFromBridge()

    function loadFromBridge() {
        var idxTheme = 0
        if (appBridge.theme_mode === "light") idxTheme = 1
        else if (appBridge.theme_mode === "dark") idxTheme = 2
        else if (appBridge.theme_mode === "high_contrast") idxTheme = 3
        themeCombo.currentIndex = idxTheme

        iconPackCombo.currentIndex = appBridge.icon_pack_mode === "system" ? 0 : 1
        showExclusiveCb.checked = appBridge.show_exclusive_toolbar
        showHiddenCb.checked = appBridge.show_hidden
        singleClickCb.checked = appBridge.single_click_open
        confirmDeleteCb.checked = appBridge.confirm_delete
        sharingCb.checked = appBridge.sharing_enabled
        largeMinSpin.value = appBridge.large_file_min_mb
        iconSizeSpin.value = appBridge.icon_size

        var list = appBridge.exclusive_tools_csv.split(",")
        toolSearch = list.indexOf("search") !== -1
        toolCache = list.indexOf("cache") !== -1
        toolLargeFiles = list.indexOf("large_files") !== -1
        toolUninstaller = list.indexOf("uninstaller") !== -1
        toolStudio = list.indexOf("studio") !== -1
        toolSplitView = list.indexOf("split_view") !== -1
        toolTerminal = list.indexOf("terminal") !== -1
        toolPreferences = list.indexOf("preferences") !== -1
    }

    function applyChanges() {
        var themes = ["system", "light", "dark", "high_contrast"]
        var tools = []
        if (toolSearch) tools.push("search")
        if (toolCache) tools.push("cache")
        if (toolLargeFiles) tools.push("large_files")
        if (toolUninstaller) tools.push("uninstaller")
        if (toolStudio) tools.push("studio")
        if (toolSplitView) tools.push("split_view")
        if (toolTerminal) tools.push("terminal")
        if (toolPreferences) tools.push("preferences")

        var payload = JSON.stringify({
            theme_mode: themes[themeCombo.currentIndex] || "system",
            icon_pack_mode: iconPackCombo.currentIndex === 0 ? "system" : "kaal",
            show_exclusive_toolbar: showExclusiveCb.checked,
            exclusive_tools_csv: tools.join(","),
            show_hidden: showHiddenCb.checked,
            single_click_open: singleClickCb.checked,
            confirm_delete: confirmDeleteCb.checked,
            sharing_enabled: sharingCb.checked,
            large_file_min_mb: largeMinSpin.value,
            icon_size: iconSizeSpin.value
        })
        appBridge.set_preferences_json(payload)
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        TabBar {
            id: prefTabs
            Layout.fillWidth: true
            TabButton { text: qsTr("Appearance & System") }
            TabButton { text: qsTr("Exclusive Toolbar") }
            TabButton { text: qsTr("Behavior & Scanners") }
        }

        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: prefTabs.currentIndex

            // Tab 0: Appearance & System Theme / Icon Pack Adaptation
            ColumnLayout {
                spacing: 12

                GroupBox {
                    title: qsTr("System Theme & Icon Pack Integration")
                    Layout.fillWidth: true
                    GridLayout {
                        columns: 2
                        columnSpacing: 14
                        rowSpacing: 10
                        anchors.fill: parent

                        Label { text: qsTr("Color Theme:"); font.bold: true }
                        ComboBox {
                            id: themeCombo
                            Layout.fillWidth: true
                            model: [
                                qsTr("Adapt to System (" + appBridge.system_theme_detected + ")"),
                                qsTr("Light"),
                                qsTr("Dark"),
                                qsTr("High Contrast")
                            ]
                        }

                        Label { text: qsTr("Icon Pack:"); font.bold: true }
                        ComboBox {
                            id: iconPackCombo
                            Layout.fillWidth: true
                            model: [
                                qsTr("System Icon Pack (" + appBridge.system_icon_theme + ") + Gradient Fallback"),
                                qsTr("KaaL Finest Gradient Icon Pack")
                            ]
                        }

                        Label { text: qsTr("Icon Grid Size (px):"); font.bold: true }
                        SpinBox {
                            id: iconSizeSpin
                            from: 28
                            to: 96
                            stepSize: 4
                        }
                    }
                }

                RowLayout {
                    spacing: 10
                    Button {
                        text: qsTr("Re-detect OS Theme & Icons")
                        onClicked: {
                            appBridge.refresh_system_theme()
                            loadFromBridge()
                        }
                    }
                    Label {
                        text: qsTr("OS: ") + appBridge.os_name + " • " + qsTr("Active icon theme: ") + appBridge.system_icon_theme
                        font.pixelSize: 12
                        color: theme ? theme.textSecondaryColor : "#888888"
                        Layout.fillWidth: true
                    }
                }

                Item { Layout.fillHeight: true }
            }

            // Tab 1: Exclusive Toolbar Customization
            ColumnLayout {
                spacing: 10

                CheckBox {
                    id: showExclusiveCb
                    text: qsTr("Show Exclusive Feature Suite Toolbar")
                    font.bold: true
                }

                GroupBox {
                    title: qsTr("Select Buttons Displayed in Exclusive Toolbar")
                    Layout.fillWidth: true
                    enabled: showExclusiveCb.checked

                    GridLayout {
                        columns: 2
                        columnSpacing: 20
                        rowSpacing: 6
                        anchors.fill: parent

                        CheckBox { text: qsTr("Recursive File Search"); checked: dlg.toolSearch; onToggled: dlg.toolSearch = checked }
                        CheckBox { text: qsTr("Cache & Temp Cleaner"); checked: dlg.toolCache; onToggled: dlg.toolCache = checked }
                        CheckBox { text: qsTr("Large Files Scanner"); checked: dlg.toolLargeFiles; onToggled: dlg.toolLargeFiles = checked }
                        CheckBox { text: qsTr("Unused App Uninstaller"); checked: dlg.toolUninstaller; onToggled: dlg.toolUninstaller = checked }
                        CheckBox { text: qsTr("All-in-One Docs / Media Studio"); checked: dlg.toolStudio; onToggled: dlg.toolStudio = checked }
                        CheckBox { text: qsTr("Dolphin Dual-Pane Split View"); checked: dlg.toolSplitView; onToggled: dlg.toolSplitView = checked }
                        CheckBox { text: qsTr("Embedded Terminal Drawer"); checked: dlg.toolTerminal; onToggled: dlg.toolTerminal = checked }
                        CheckBox { text: qsTr("Preferences Quick Button"); checked: dlg.toolPreferences; onToggled: dlg.toolPreferences = checked }
                    }
                }

                Item { Layout.fillHeight: true }
            }

            // Tab 2: Behavior & Scanners
            ColumnLayout {
                spacing: 10

                CheckBox { id: showHiddenCb; text: qsTr("Show hidden files (dotfiles)") }
                CheckBox { id: singleClickCb; text: qsTr("Single-click to open files & folders (Dolphin style)") }
                CheckBox { id: confirmDeleteCb; text: qsTr("Always review / confirm before permanent deletion") }
                CheckBox { id: sharingCb; text: qsTr("Enable LAN Airdrop File Sharing (mDNS + Encrypted TCP)") }

                RowLayout {
                    spacing: 12
                    Label { text: qsTr("Large Files Scanner threshold (MB):") }
                    SpinBox {
                        id: largeMinSpin
                        from: 1
                        to: 10240
                        stepSize: 10
                    }
                }

                Item { Layout.fillHeight: true }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            Item { Layout.fillWidth: true }
            Button {
                text: qsTr("Cancel")
                onClicked: dlg.reject()
            }
            Button {
                text: qsTr("Apply")
                onClicked: dlg.applyChanges()
            }
            Button {
                text: qsTr("Save & Close")
                highlighted: true
                onClicked: {
                    dlg.applyChanges()
                    dlg.accept()
                }
            }
        }
    }
}
