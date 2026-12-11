import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    color: theme ? theme.backgroundColor : "#f5f6f8"

    property var theme
    property var selectedFiles: []

    signal sendRequested(string peerId, var files)
    signal closeRequested()

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        height: 1
        color: theme ? theme.borderColor : "#dddddd"
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // Header
        Rectangle {
            Layout.fillWidth: true
            height: 40
            color: theme ? theme.sidebarColor : "#eef0f4"

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 8
                spacing: 8

                Image {
                    source: "qrc:/icons/share.svg"
                    width: 18
                    height: 18
                    sourceSize: Qt.size(18, 18)
                }

                Label {
                    text: qsTr("LAN File Sharing (Airdrop)")
                    font.bold: true
                    font.pixelSize: 13
                    color: theme ? theme.textPrimaryColor : "#232629"
                }

                Label {
                    text: qsTr("(%1 selected)").arg(root.selectedFiles.length)
                    font.pixelSize: 11
                    color: theme ? theme.textSecondaryColor : "#666666"
                }

                Item { Layout.fillWidth: true }

                Switch {
                    checked: appBridge.sharing_enabled
                    onToggled: appBridge.set_sharing_enabled(checked)
                }

                ToolButton {
                    icon.source: "qrc:/icons/refresh.svg"
                    icon.color: theme ? theme.textPrimaryColor : "#333333"
                    onClicked: appBridge.refresh_peers()
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Scan LAN Peers")
                }

                ToolButton {
                    icon.source: "qrc:/icons/close.svg"
                    icon.color: theme ? theme.textPrimaryColor : "#333333"
                    onClicked: root.closeRequested()
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Hide Sharing Panel")
                }
            }

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 1
                color: theme ? theme.borderColor : "#dddddd"
            }
        }

        // Peer List
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            Label {
                anchors.centerIn: parent
                visible: appBridge.peer_count === 0
                text: appBridge.sharing_enabled
                    ? qsTr("Listening for nearby KaaL devices on LAN (mDNS _kaal._tcp)...")
                    : qsTr("LAN Sharing is disabled. Toggle the switch above to discover nearby devices.")
                font.pixelSize: 12
                color: theme ? theme.textSecondaryColor : "#666666"
            }

            ListView {
                anchors.fill: parent
                anchors.margins: 8
                model: peersModel
                spacing: 6
                clip: true

                delegate: Rectangle {
                    width: ListView.view.width
                    height: 50
                    radius: 6
                    color: theme ? theme.surfaceColor : "#ffffff"
                    border.color: theme ? theme.borderColor : "#dddddd"

                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: 10
                        spacing: 10

                        Image {
                            source: model.deviceType === "mobile" ? "qrc:/icons/phone.svg"
                                : (model.deviceType === "tablet" ? "qrc:/icons/tablet.svg" : "qrc:/icons/computer.svg")
                            width: 24
                            height: 24
                            sourceSize: Qt.size(24, 24)
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Label {
                                text: model.name
                                font.bold: true
                                font.pixelSize: 13
                                color: theme ? theme.textPrimaryColor : "#232629"
                            }
                            Label {
                                text: model.ip + ":" + model.port + " (" + model.status + ")"
                                font.pixelSize: 11
                                color: theme ? theme.textSecondaryColor : "#666666"
                            }
                        }

                        Button {
                            text: qsTr("Send Selected")
                            enabled: root.selectedFiles.length > 0 && appBridge.sharing_enabled
                            onClicked: root.sendRequested(model.peerId, root.selectedFiles)
                        }
                    }
                }
            }
        }
    }
}
