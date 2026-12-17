import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Unused App & Package Uninstaller")
    modal: true
    width: 760
    height: 540
    anchors.centerIn: parent

    property var theme
    property bool unusedOnly: false
    property string lastResult: ""
    property string pendingAppId: ""
    property string pendingSource: ""
    property string pendingName: ""

    onOpened: {
        lastResult = ""
        appBridge.scan_unused_apps()
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            spacing: 10

            Image {
                source: "qrc:/icons/uninstaller.svg"
                width: 24
                height: 24
                sourceSize: Qt.size(24, 24)
            }

            Label {
                text: qsTr("Detected %1 app / package entries").arg(appBridge.apps_count)
                font.bold: true
                Layout.fillWidth: true
            }

            CheckBox {
                text: qsTr("Show Unused / Orphaned Only")
                checked: dlg.unusedOnly
                onToggled: dlg.unusedOnly = checked
            }

            Button {
                text: qsTr("Rescan")
                onClicked: appBridge.scan_unused_apps()
            }
        }

        ListView {
            id: appList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: appsModel
            ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

            delegate: Rectangle {
                width: appList.width - 10
                visible: !dlg.unusedOnly || model.isUnused
                height: visible ? 64 : 0
                radius: 6
                color: theme ? theme.sidebarColor : "#202227"
                border.color: model.isUnused
                    ? (theme ? theme.warningColor : "#fb8c00")
                    : (theme ? theme.borderColor : "#353945")

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 10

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
                                text: model.category
                                font.pixelSize: 11
                                color: model.isUnused
                                    ? (theme ? theme.warningColor : "#fb8c00")
                                    : (theme ? theme.primaryColor : "#3daee9")
                            }
                            Label {
                                text: model.sizeText
                                font.pixelSize: 11
                                color: theme ? theme.textSecondaryColor : "#888888"
                            }
                        }
                        Label {
                            text: model.description
                            font.pixelSize: 11
                            color: theme ? theme.textSecondaryColor : "#888888"
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                    }

                    Button {
                        text: qsTr("Uninstall")
                        onClicked: {
                            dlg.pendingAppId = model.appId
                            dlg.pendingSource = model.source
                            dlg.pendingName = model.name
                            confirmUninstall.open()
                        }
                    }
                }
            }
        }

        Label {
            visible: dlg.lastResult.length > 0
            text: dlg.lastResult
            font.pixelSize: 12
            color: theme ? theme.primaryColor : "#3daee9"
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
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

    Dialog {
        id: confirmUninstall
        title: qsTr("Confirm Uninstall")
        modal: true
        width: 420
        anchors.centerIn: parent
        standardButtons: Dialog.Yes | Dialog.No
        Label {
            width: confirmUninstall.availableWidth
            wrapMode: Text.WordWrap
            text: qsTr("Uninstall '%1' (%2)?").arg(dlg.pendingName).arg(dlg.pendingSource)
        }
        onAccepted: {
            dlg.lastResult = appBridge.uninstall_app(dlg.pendingAppId, dlg.pendingSource)
        }
    }
}
