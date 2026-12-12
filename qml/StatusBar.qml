import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: root
    implicitHeight: 28

    property var theme
    property int itemCount: 0
    property int selectedCount: 0
    property string totalSizeText: "0 B"
    property string freeSpaceText: ""
    property string statusMessage: ""
    property bool sharingEnabled: true
    property int connectedPeers: 0
    property int iconSize: 48

    signal iconSizeUpdated(int size)

    Rectangle {
        anchors.fill: parent
        color: theme ? theme.sidebarColor : "#f0f2f5"

        Rectangle {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            height: 1
            color: theme ? theme.borderColor : "#dddddd"
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12
            spacing: 12

            Label {
                text: qsTr("%1 items").arg(root.itemCount)
                font.pixelSize: 11
                color: theme ? theme.textSecondaryColor : "#666666"
            }

            Label {
                visible: root.selectedCount > 0
                text: qsTr("%1 selected").arg(root.selectedCount)
                font.pixelSize: 11
                font.bold: true
                color: theme ? theme.primaryColor : "#0078d7"
            }

            Label {
                visible: root.statusMessage.length > 0
                text: root.statusMessage
                font.pixelSize: 11
                color: theme ? theme.textPrimaryColor : "#333333"
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            Item {
                Layout.fillWidth: root.statusMessage.length === 0
            }

            RowLayout {
                spacing: 4
                Label {
                    text: qsTr("Icon Size (%1px)").arg(root.iconSize)
                    font.pixelSize: 10
                    color: theme ? theme.textSecondaryColor : "#666666"
                }
                Slider {
                    Layout.preferredWidth: 96
                    implicitHeight: 18
                    from: 24
                    to: 160
                    stepSize: 4
                    value: root.iconSize
                    onMoved: root.iconSizeUpdated(Math.round(value))
                }
            }

            Label {
                text: qsTr("Size: %1").arg(root.totalSizeText)
                font.pixelSize: 11
                color: theme ? theme.textSecondaryColor : "#666666"
            }

            Label {
                visible: root.freeSpaceText.length > 0
                text: qsTr("Free: %1").arg(root.freeSpaceText)
                font.pixelSize: 11
                color: theme ? theme.textSecondaryColor : "#666666"
            }

            RowLayout {
                spacing: 5
                Rectangle {
                    width: 8
                    height: 8
                    radius: 4
                    color: root.sharingEnabled
                        ? (root.connectedPeers > 0 ? "#43a047" : "#fb8c00")
                        : "#9e9e9e"
                }
                Label {
                    text: root.sharingEnabled
                        ? (root.connectedPeers > 0 ? qsTr("Airdrop: %1 peers").arg(root.connectedPeers) : qsTr("Airdrop Ready"))
                        : qsTr("Airdrop Off")
                    font.pixelSize: 11
                    color: theme ? theme.textSecondaryColor : "#666666"
                }
            }
        }
    }
}
