import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Cache & Temporary Files Cleaner")
    modal: true
    width: 720
    height: 520
    anchors.centerIn: parent

    property var theme
    property var checkedPaths: []
    property string lastResult: ""

    onOpened: {
        checkedPaths = []
        lastResult = ""
        appBridge.scan_cache()
    }

    function isChecked(p) {
        return checkedPaths.indexOf(p) !== -1
    }

    function togglePath(p) {
        var copy = checkedPaths.slice()
        var i = copy.indexOf(p)
        if (i === -1) copy.push(p)
        else copy.splice(i, 1)
        checkedPaths = copy
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Image {
                source: "qrc:/icons/cleaner.svg"
                width: 24
                height: 24
                sourceSize: Qt.size(24, 24)
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1
                Label {
                    text: qsTr("Review cache & temp locations before deleting")
                    font.bold: true
                    font.pixelSize: 13
                }
                Label {
                    text: qsTr("Found %1 location(s) • Total %2 • Selected: %3")
                        .arg(appBridge.cache_count)
                        .arg(appBridge.cache_total_text)
                        .arg(dlg.checkedPaths.length)
                    font.pixelSize: 11
                    color: theme ? theme.textSecondaryColor : "#888888"
                }
            }

            Button {
                text: qsTr("Rescan")
                onClicked: {
                    dlg.checkedPaths = []
                    appBridge.scan_cache()
                }
            }
        }

        ListView {
            id: cacheList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: cacheModel
            ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

            delegate: Rectangle {
                width: cacheList.width - 10
                height: 62
                radius: 6
                color: theme ? theme.sidebarColor : "#202227"
                border.color: dlg.isChecked(model.path)
                    ? (theme ? theme.primaryColor : "#3daee9")
                    : (theme ? theme.borderColor : "#353945")

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 10

                    CheckBox {
                        checked: dlg.isChecked(model.path)
                        onToggled: dlg.togglePath(model.path)
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2
                        RowLayout {
                            spacing: 8
                            Label {
                                text: model.name
                                font.bold: true
                                font.pixelSize: 13
                            }
                            Label {
                                text: "[" + model.category + "]"
                                font.pixelSize: 11
                                color: theme ? theme.primaryColor : "#3daee9"
                            }
                        }
                        Label {
                            text: model.path + " — " + model.recommendation
                            font.pixelSize: 11
                            color: theme ? theme.textSecondaryColor : "#888888"
                            wrapMode: Text.Wrap
                            Layout.fillWidth: true
                        }
                    }

                    ColumnLayout {
                        spacing: 2
                        Label {
                            text: model.sizeText
                            font.bold: true
                            font.pixelSize: 13
                            Layout.alignment: Qt.AlignRight
                        }
                        Label {
                            text: model.itemCount + qsTr(" files")
                            font.pixelSize: 11
                            color: theme ? theme.textSecondaryColor : "#888888"
                            Layout.alignment: Qt.AlignRight
                        }
                    }

                    Button {
                        text: qsTr("Inspect")
                        onClicked: {
                            appBridge.navigate_to(model.path)
                            dlg.accept()
                        }
                    }
                }
            }
        }

        Label {
            visible: dlg.lastResult.length > 0
            text: dlg.lastResult
            font.bold: true
            color: theme ? theme.successColor : "#43a047"
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            Button {
                text: qsTr("Clear Selection")
                onClicked: dlg.checkedPaths = []
            }
            Item { Layout.fillWidth: true }
            Button {
                text: qsTr("Clean Selected (%1)").arg(dlg.checkedPaths.length)
                enabled: dlg.checkedPaths.length > 0
                highlighted: true
                onClicked: confirmCleanDialog.open()
            }
            Button {
                text: qsTr("Close")
                onClicked: dlg.close()
            }
        }
    }

    Dialog {
        id: confirmCleanDialog
        title: qsTr("Confirm Cache Cleanup")
        modal: true
        width: 420
        anchors.centerIn: parent
        standardButtons: Dialog.Yes | Dialog.No
        Label {
            width: confirmCleanDialog.availableWidth
            wrapMode: Text.WordWrap
            text: qsTr("Delete the %1 reviewed cache item(s) permanently?").arg(dlg.checkedPaths.length)
        }
        onAccepted: {
            dlg.lastResult = appBridge.delete_cache_items(dlg.checkedPaths.join("\n"))
            dlg.checkedPaths = []
        }
    }
}
