import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Large Files Scanner")
    modal: true
    width: 760
    height: 540
    anchors.centerIn: parent

    property var theme

    onOpened: {
        scanRootField.text = appBridge.current_path
        minMbSpin.value = appBridge.large_file_min_mb
        appBridge.scan_large_files(scanRootField.text, minMbSpin.value)
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Label { text: qsTr("Folder:") }
            TextField {
                id: scanRootField
                Layout.fillWidth: true
                text: appBridge.current_path
            }
            Label { text: qsTr("Min MB:") }
            SpinBox {
                id: minMbSpin
                from: 1
                to: 10240
                value: 50
            }
            Button {
                text: qsTr("Scan")
                highlighted: true
                onClicked: appBridge.scan_large_files(scanRootField.text, minMbSpin.value)
            }
        }

        Label {
            text: qsTr("Found %1 file(s) >= %2 MB (sorted largest first)").arg(appBridge.large_files_count).arg(minMbSpin.value)
            font.pixelSize: 12
            color: theme ? theme.textSecondaryColor : "#888888"
        }

        ListView {
            id: lfList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: largeFilesModel
            ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

            delegate: Rectangle {
                width: lfList.width - 10
                height: 58
                radius: 6
                color: theme ? theme.sidebarColor : "#202227"
                border.color: theme ? theme.borderColor : "#353945"

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 10

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2
                        Label {
                            text: model.name
                            font.bold: true
                            font.pixelSize: 13
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        Label {
                            text: model.path + " • " + model.modifiedText
                            font.pixelSize: 11
                            color: theme ? theme.textSecondaryColor : "#888888"
                            elide: Text.ElideMiddle
                            Layout.fillWidth: true
                        }
                    }

                    Label {
                        text: model.sizeText
                        font.bold: true
                        font.pixelSize: 13
                        color: theme ? theme.warningColor : "#fb8c00"
                    }

                    Button {
                        text: qsTr("Reveal")
                        onClicked: {
                            appBridge.navigate_to(model.parentDir)
                            dlg.accept()
                        }
                    }

                    Button {
                        text: qsTr("Trash")
                        onClicked: {
                            appBridge.delete_item(model.path, true)
                            appBridge.scan_large_files(scanRootField.text, minMbSpin.value)
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Item { Layout.fillWidth: true }
            Button {
                text: qsTr("Close")
                onClicked: dlg.close()
            }
        }
    }
}
