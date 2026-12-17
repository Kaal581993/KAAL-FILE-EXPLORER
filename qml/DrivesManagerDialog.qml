import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Drives, USB / SD Storage & NTFS Recovery Manager")
    modal: true
    width: 820
    height: 620
    anchors.centerIn: parent

    property var theme
    property var drivesList: []
    property string filterKind: "all" // "all" | "removable" | "ntfs" | "unmounted"
    property string logOutput: qsTr("Click 'Refresh' or 'Run Auto Error Script' to inspect HDD/NVMe/USB/SD partitions & NTFS state.")

    signal navigateToPath(string path)

    onOpened: refreshList()

    function refreshList() {
        appBridge.refresh_devices()
        try {
            drivesList = JSON.parse(appBridge.get_drives_json())
        } catch (e) {
            drivesList = []
        }
    }

    function filteredDrives() {
        var out = []
        for (var i = 0; i < drivesList.length; i++) {
            var d = drivesList[i]
            if (filterKind === "removable" && !(d.is_removable || d.is_sd_card || d.drive_kind === "usb" || d.drive_kind === "sd")) continue
            if (filterKind === "ntfs" && !d.is_ntfs) continue
            if (filterKind === "unmounted" && d.is_mounted) continue
            out.push(d)
        }
        return out
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        // Top Control Bar
        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Button {
                text: qsTr("Refresh Drives")
                highlighted: true
                onClicked: dlg.refreshList()
            }

            TabBar {
                id: kindTabs
                Layout.fillWidth: true
                onCurrentIndexChanged: {
                    var modes = ["all", "removable", "ntfs", "unmounted"]
                    dlg.filterKind = modes[currentIndex] || "all"
                }
                TabButton { text: qsTr("All Drives") }
                TabButton { text: qsTr("USB & SD Cards") }
                TabButton { text: qsTr("NTFS / Windows") }
                TabButton { text: qsTr("Unmounted") }
            }

            Button {
                text: qsTr("Run Auto Error Script")
                onClicked: {
                    dlg.logOutput = appBridge.run_drive_error_script("", "diagnose")
                    dlg.refreshList()
                }
            }
        }

        // Partition List
        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: dlg.filteredDrives()
            ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

            delegate: Rectangle {
                width: ListView.view.width - 10
                height: modelData.diagnostic_hint && modelData.diagnostic_hint.length > 0 ? 86 : 68
                radius: 8
                color: theme ? theme.sidebarColor : "#1e2027"
                border.color: modelData.is_ntfs && modelData.read_only
                    ? "#fb8c00"
                    : (theme ? theme.borderColor : "#353945")

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 10

                    Image {
                        source: appBridge.icon_for(
                            modelData.is_sd_card ? "sd-card"
                            : (modelData.is_removable ? "drive-removable" : "drive-harddisk")
                        )
                        width: 28
                        height: 28
                        sourceSize: Qt.size(28, 28)
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 3

                        RowLayout {
                            spacing: 8
                            Label {
                                text: modelData.name
                                font.bold: true
                                font.pixelSize: 13
                                color: theme ? theme.textPrimaryColor : "#eff1f5"
                            }
                            Rectangle {
                                color: modelData.is_ntfs ? "#0ea5e9" : (theme ? theme.hoverColor : "#2f333f")
                                radius: 4
                                implicitWidth: fsLbl.implicitWidth + 10
                                implicitHeight: 18
                                Label {
                                    id: fsLbl
                                    anchors.centerIn: parent
                                    text: (modelData.fs_type || "raw").toUpperCase()
                                    font.pixelSize: 10
                                    font.bold: true
                                    color: modelData.is_ntfs ? "#ffffff" : (theme ? theme.textPrimaryColor : "#eff1f5")
                                }
                            }
                            Rectangle {
                                visible: modelData.drive_kind.length > 0
                                color: theme ? theme.hoverColor : "#2f333f"
                                radius: 4
                                implicitWidth: kindLbl.implicitWidth + 10
                                implicitHeight: 18
                                Label {
                                    id: kindLbl
                                    anchors.centerIn: parent
                                    text: modelData.drive_kind.toUpperCase()
                                    font.pixelSize: 10
                                    color: theme ? theme.primaryColor : "#3daee9"
                                }
                            }
                            Label {
                                visible: modelData.read_only
                                text: qsTr("READ-ONLY")
                                font.pixelSize: 10
                                font.bold: true
                                color: "#fb8c00"
                            }
                        }

                        Label {
                            text: modelData.device_path
                                + (modelData.is_mounted ? ("  →  " + modelData.mount_point) : qsTr("  (Unmounted)"))
                                + "  •  " + modelData.space_text
                                + (modelData.model.length > 0 ? ("  •  " + modelData.model) : "")
                            font.pixelSize: 11
                            color: theme ? theme.textSecondaryColor : "#9aa3b2"
                            elide: Text.ElideMiddle
                            Layout.fillWidth: true
                        }

                        Label {
                            visible: modelData.diagnostic_hint && modelData.diagnostic_hint.length > 0
                            text: "⚠ " + modelData.diagnostic_hint
                            font.pixelSize: 11
                            color: "#fbbf24"
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }

                    RowLayout {
                        spacing: 6

                        Button {
                            visible: modelData.is_mounted
                            text: qsTr("Open")
                            onClicked: {
                                dlg.navigateToPath(modelData.mount_point)
                                dlg.accept()
                            }
                        }

                        Button {
                            visible: !modelData.is_mounted
                            text: qsTr("Mount")
                            highlighted: true
                            onClicked: {
                                dlg.logOutput = appBridge.mount_drive(modelData.device_path, modelData.fs_type)
                                dlg.refreshList()
                            }
                        }

                        Button {
                            visible: modelData.is_ntfs && (!modelData.is_mounted || modelData.read_only)
                            text: qsTr("Fix NTFS & Mount")
                            onClicked: {
                                dlg.logOutput = appBridge.fix_ntfs_and_mount(modelData.device_path)
                                dlg.refreshList()
                            }
                        }

                        Button {
                            visible: modelData.is_mounted && modelData.mount_point !== "/"
                            text: qsTr("Unmount")
                            onClicked: {
                                dlg.logOutput = appBridge.unmount_drive(modelData.device_path, false)
                                dlg.refreshList()
                            }
                        }

                        Button {
                            visible: modelData.is_mounted && modelData.is_removable
                            text: qsTr("Eject")
                            onClicked: {
                                dlg.logOutput = appBridge.unmount_drive(modelData.device_path, true)
                                dlg.refreshList()
                            }
                        }

                        Button {
                            text: qsTr("Diagnose")
                            onClicked: {
                                dlg.logOutput = appBridge.run_drive_error_script(modelData.device_path, "diagnose")
                            }
                        }
                    }
                }
            }
        }

        // Script Output Console
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 165
            radius: 6
            color: theme ? theme.sidebarColor : "#12151c"
            border.color: theme ? theme.borderColor : "#353945"

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 8
                spacing: 4

                Label {
                    text: qsTr("Auto Drive Detection & NTFS Recovery Log (scripts/drive-health-recover.sh)")
                    font.pixelSize: 11
                    font.bold: true
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    color: theme ? theme.textSecondaryColor : "#9aa3b2"
                }

                ScrollView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    TextArea {
                        readOnly: true
                        selectByMouse: true
                        text: dlg.logOutput
                        font.family: "monospace"
                        font.pixelSize: 11
                        wrapMode: TextEdit.Wrap
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            CheckBox {
                Layout.fillWidth: true
                text: qsTr("Auto-detect & show unmounted HDD/USB/SD partitions in Sidebar")
                checked: appBridge.auto_mount_removable
                onToggled: appBridge.set_preferences_json(JSON.stringify({ auto_mount_removable: checked }))
                contentItem: Text {
                    text: parent.text
                    font: parent.font
                    color: theme ? theme.textPrimaryColor : "#eff1f5"
                    wrapMode: Text.WordWrap
                    verticalAlignment: Text.AlignVCenter
                    leftPadding: parent.indicator.width + parent.spacing
                }
            }
            Button {
                text: qsTr("Close")
                onClicked: dlg.close()
            }
        }
    }
}
