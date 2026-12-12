import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Configure Toolbars & Multi-Toolbar Installer — KaaL File Explorer")
    modal: true
    width: 780
    height: 600
    anchors.centerIn: parent

    property var theme
    property var allCatalog: [
        { id: "new_folder", label: qsTr("New Folder") },
        { id: "new_file", label: qsTr("New Document") },
        { id: "cut", label: qsTr("Cut") },
        { id: "copy", label: qsTr("Copy") },
        { id: "paste", label: qsTr("Paste") },
        { id: "batch_rename", label: qsTr("Batch Rename") },
        { id: "compress", label: qsTr("Compress (.zip)") },
        { id: "extract", label: qsTr("Extract Archive") },
        { id: "checkboxes", label: qsTr("Toggle Checkboxes") },
        { id: "select_all", label: qsTr("Select All") },
        { id: "invert_selection", label: qsTr("Invert Selection") },
        { id: "search", label: qsTr("Recursive Search") },
        { id: "cache", label: qsTr("Cache Cleaner") },
        { id: "large_files", label: qsTr("Large Files") },
        { id: "uninstaller", label: qsTr("App Uninstaller") },
        { id: "studio", label: qsTr("All-in-One Studio") },
        { id: "split_view", label: qsTr("Split View (F3)") },
        { id: "inspector", label: qsTr("Inspector (F11)") },
        { id: "terminal", label: qsTr("Terminal (Shift+F4)") },
        { id: "drives", label: qsTr("Drives & NTFS Manager") },
        { id: "github", label: qsTr("GitHub Auto Sign-In & Ops") },
        { id: "themes", label: qsTr("Themes & Folder Color") },
        { id: "services", label: qsTr("Download Services & Plugins") },
        { id: "share_airdrop", label: qsTr("Share via LAN Airdrop") },
        { id: "mount_iso", label: qsTr("Mount ISO Image") },
        { id: "icon_resize", label: qsTr("Icon Resizer Quick Bar") },
        { id: "toolbar_cfg", label: qsTr("Configure Toolbars...") },
        { id: "preferences", label: qsTr("Preferences") }
    ]

    property var profilesList: []
    property string editingProfileName: ""
    property var currentToolIds: []
    property var customLabels: ({})
    property int selectedAvailIdx: -1
    property int selectedCurrIdx: -1

    onOpened: reloadAll()

    function reloadAll() {
        try {
            profilesList = JSON.parse(appBridge.get_toolbar_profiles_json())
        } catch (e) {
            profilesList = []
        }
        editingProfileName = appBridge.active_toolbar_profile || "KaaL Complete Suite"
        loadProfileIntoEditor(editingProfileName)
    }

    function loadProfileIntoEditor(name) {
        editingProfileName = name
        var found = null
        for (var i = 0; i < profilesList.length; i++) {
            if (profilesList[i].name === name) {
                found = profilesList[i]
                break
            }
        }
        if (found) {
            currentToolIds = found.tools ? found.tools.slice() : []
            customLabels = found.custom_labels || ({})
        } else {
            var csv = appBridge.exclusive_tools_csv || ""
            currentToolIds = csv.length > 0 ? csv.split(",") : ["search", "studio", "preferences"]
            customLabels = ({})
        }
        selectedAvailIdx = -1
        selectedCurrIdx = -1
    }

    function labelFor(id) {
        if (customLabels && customLabels[id]) return customLabels[id]
        for (var i = 0; i < allCatalog.length; i++) {
            if (allCatalog[i].id === id) return allCatalog[i].label
        }
        return id
    }

    function availableItems() {
        var f = availFilter.text.trim().toLowerCase()
        var out = []
        for (var i = 0; i < allCatalog.length; i++) {
            var item = allCatalog[i]
            if (currentToolIds.indexOf(item.id) !== -1) continue
            if (f.length === 0 || item.label.toLowerCase().indexOf(f) !== -1 || item.id.indexOf(f) !== -1) {
                out.push(item)
            }
        }
        return out
    }

    function currentItems() {
        var f = currFilter.text.trim().toLowerCase()
        var out = []
        for (var i = 0; i < currentToolIds.length; i++) {
            var id = currentToolIds[i]
            var lbl = labelFor(id)
            if (f.length === 0 || lbl.toLowerCase().indexOf(f) !== -1 || id.indexOf(f) !== -1) {
                out.push({ id: id, label: lbl, rawIndex: i })
            }
        }
        return out
    }

    function addSelected() {
        var avail = availableItems()
        if (selectedAvailIdx < 0 || selectedAvailIdx >= avail.length) return
        var copy = currentToolIds.slice()
        copy.push(avail[selectedAvailIdx].id)
        currentToolIds = copy
        selectedAvailIdx = -1
    }

    function removeSelected() {
        var curr = currentItems()
        if (selectedCurrIdx < 0 || selectedCurrIdx >= curr.length) return
        var rawIdx = curr[selectedCurrIdx].rawIndex
        var copy = currentToolIds.slice()
        copy.splice(rawIdx, 1)
        currentToolIds = copy
        selectedCurrIdx = -1
    }

    function moveSelected(delta) {
        var curr = currentItems()
        if (selectedCurrIdx < 0 || selectedCurrIdx >= curr.length) return
        var rawIdx = curr[selectedCurrIdx].rawIndex
        var nextIdx = rawIdx + delta
        if (nextIdx < 0 || nextIdx >= currentToolIds.length) return
        var copy = currentToolIds.slice()
        var tmp = copy[rawIdx]
        copy[rawIdx] = copy[nextIdx]
        copy[nextIdx] = tmp
        currentToolIds = copy
        selectedCurrIdx = nextIdx
    }

    function saveChanges() {
        appBridge.save_toolbar_profile(
            editingProfileName,
            currentToolIds.join(","),
            JSON.stringify(customLabels),
            true
        )
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        // Toolbar Profile & Bundle Installer Header
        GroupBox {
            title: qsTr("Toolbar Profiles & Multi-Toolbar Installer")
            Layout.fillWidth: true

            RowLayout {
                anchors.fill: parent
                spacing: 8

                Label { text: qsTr("Toolbar:") }
                ComboBox {
                    id: profileCombo
                    Layout.fillWidth: true
                    model: {
                        var names = []
                        for (var i = 0; i < dlg.profilesList.length; i++) names.push(dlg.profilesList[i].name)
                        return names
                    }
                    currentIndex: {
                        for (var i = 0; i < dlg.profilesList.length; i++) {
                            if (dlg.profilesList[i].name === dlg.editingProfileName) return i
                        }
                        return 0
                    }
                    onActivated: function(idx) {
                        if (idx >= 0 && idx < dlg.profilesList.length) {
                            dlg.loadProfileIntoEditor(dlg.profilesList[idx].name)
                        }
                    }
                }

                Button {
                    text: qsTr("+ New")
                    onClicked: newProfileDlg.open()
                }

                Button {
                    text: qsTr("Delete")
                    enabled: dlg.profilesList.length > 1
                    onClicked: {
                        appBridge.delete_toolbar_profile(dlg.editingProfileName)
                        dlg.reloadAll()
                    }
                }

                Button {
                    text: qsTr("Install / Export Bundle...")
                    onClicked: {
                        bundleArea.text = appBridge.export_toolbar_profile(dlg.editingProfileName)
                        bundleDlg.open()
                    }
                }
            }
        }

        // Dolphin Screenshot-3 Dual-Pane Actions Builder
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 10

            // Left Pane: Available Actions
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 6

                Label { text: qsTr("Available actions:"); font.bold: true }
                TextField {
                    id: availFilter
                    Layout.fillWidth: true
                    placeholderText: qsTr("Filter")
                }
                Frame {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    padding: 2
                    ListView {
                        anchors.fill: parent
                        clip: true
                        model: dlg.availableItems()
                        ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }
                        delegate: ItemDelegate {
                            width: ListView.view.width
                            height: 32
                            text: modelData.label
                            highlighted: dlg.selectedAvailIdx === index
                            onClicked: dlg.selectedAvailIdx = index
                            onDoubleClicked: {
                                dlg.selectedAvailIdx = index
                                dlg.addSelected()
                            }
                        }
                    }
                }
            }

            // Middle Directional Arrows
            ColumnLayout {
                Layout.alignment: Qt.AlignVCenter
                spacing: 8

                Button { text: "▲"; implicitWidth: 38; onClicked: dlg.moveSelected(-1) }
                RowLayout {
                    spacing: 6
                    Button { text: "◀"; implicitWidth: 38; onClicked: dlg.removeSelected() }
                    Button { text: "▶"; implicitWidth: 38; onClicked: dlg.addSelected() }
                }
                Button { text: "▼"; implicitWidth: 38; onClicked: dlg.moveSelected(1) }
            }

            // Right Pane: Current Actions
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 6

                Label { text: qsTr("Current actions:"); font.bold: true }
                TextField {
                    id: currFilter
                    Layout.fillWidth: true
                    placeholderText: qsTr("Filter")
                }
                Frame {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    padding: 2
                    ListView {
                        anchors.fill: parent
                        clip: true
                        model: dlg.currentItems()
                        ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }
                        delegate: ItemDelegate {
                            width: ListView.view.width
                            height: 32
                            text: modelData.label
                            highlighted: dlg.selectedCurrIdx === index
                            onClicked: dlg.selectedCurrIdx = index
                            onDoubleClicked: {
                                dlg.selectedCurrIdx = index
                                dlg.removeSelected()
                            }
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Button {
                        text: qsTr("Change Text...")
                        enabled: dlg.selectedCurrIdx >= 0
                        onClicked: {
                            var curr = dlg.currentItems()
                            if (dlg.selectedCurrIdx >= 0 && dlg.selectedCurrIdx < curr.length) {
                                renameLblInput.text = curr[dlg.selectedCurrIdx].label
                                renameLblDlg.open()
                            }
                        }
                    }
                    Button {
                        text: qsTr("Activate Profile")
                        highlighted: true
                        onClicked: dlg.saveChanges()
                    }
                }
            }
        }

        // Footer Buttons (Dolphin Style: Defaults | OK | Apply | Cancel)
        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Button {
                text: qsTr("Defaults")
                onClicked: {
                    dlg.currentToolIds = [
                        "search", "cache", "large_files", "uninstaller", "studio",
                        "split_view", "terminal", "drives", "themes", "services", "preferences"
                    ]
                    dlg.customLabels = ({})
                }
            }
            Item { Layout.fillWidth: true }
            Button {
                text: qsTr("OK")
                highlighted: true
                onClicked: {
                    dlg.saveChanges()
                    dlg.accept()
                }
            }
            Button {
                text: qsTr("Apply")
                onClicked: dlg.saveChanges()
            }
            Button {
                text: qsTr("Cancel")
                onClicked: dlg.reject()
            }
        }
    }

    Dialog {
        id: newProfileDlg
        title: qsTr("Create Toolbar Profile")
        modal: true
        anchors.centerIn: parent
        standardButtons: Dialog.Ok | Dialog.Cancel
        TextField {
            id: newProfileInput
            width: 300
            placeholderText: qsTr("e.g. Media Studio Bar")
        }
        onOpened: { newProfileInput.text = ""; newProfileInput.forceActiveFocus() }
        onAccepted: {
            var n = newProfileInput.text.trim()
            if (n.length > 0) {
                appBridge.save_toolbar_profile(n, dlg.currentToolIds.join(","), "{}", true)
                dlg.reloadAll()
            }
        }
    }

    Dialog {
        id: renameLblDlg
        title: qsTr("Customize Action Label")
        modal: true
        anchors.centerIn: parent
        standardButtons: Dialog.Ok | Dialog.Cancel
        TextField {
            id: renameLblInput
            width: 280
        }
        onAccepted: {
            var curr = dlg.currentItems()
            if (dlg.selectedCurrIdx >= 0 && dlg.selectedCurrIdx < curr.length) {
                var id = curr[dlg.selectedCurrIdx].id
                var copy = Object.assign({}, dlg.customLabels)
                copy[id] = renameLblInput.text.trim()
                dlg.customLabels = copy
            }
        }
    }

    Dialog {
        id: bundleDlg
        title: qsTr("Install or Export Toolbar Bundle (JSON)")
        modal: true
        width: 520
        height: 360
        anchors.centerIn: parent
        ColumnLayout {
            anchors.fill: parent
            spacing: 8
            Label {
                text: qsTr("Paste a ToolbarProfile JSON (or array of profiles) to install, or copy to share:")
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }
            ScrollView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                TextArea {
                    id: bundleArea
                    font.family: "monospace"
                    font.pixelSize: 11
                }
            }
            RowLayout {
                Layout.fillWidth: true
                Item { Layout.fillWidth: true }
                Button {
                    text: qsTr("Install Toolbar JSON")
                    highlighted: true
                    onClicked: {
                        appBridge.install_toolbar_bundle(bundleArea.text)
                        dlg.reloadAll()
                        bundleDlg.accept()
                    }
                }
                Button {
                    text: qsTr("Close")
                    onClicked: bundleDlg.close()
                }
            }
        }
    }
}
