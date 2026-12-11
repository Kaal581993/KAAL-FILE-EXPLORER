import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: deviceItem
    height: 44

    property string name: ""
    property string mountPoint: ""
    property real totalSpace: 0
    property real availableSpace: 0
    property string spaceText: ""
    property bool isRemovable: false
    property bool isSdCard: false
    property bool active: false
    property var theme

    signal clicked()

    property string iconKey: isSdCard ? "sd-card" : (isRemovable ? "drive-removable" : "drive-harddisk")

    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: 6
        anchors.rightMargin: 6
        radius: 6
        color: active
            ? (theme ? Qt.rgba(theme.primaryColor.r, theme.primaryColor.g, theme.primaryColor.b, 0.2) : "#d9eefc")
            : (mouseArea.containsMouse ? (theme ? theme.hoverColor : "#e5e8ed") : "transparent")

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 10
            anchors.rightMargin: 10
            spacing: 8

            Image {
                source: appBridge.icon_for(deviceItem.iconKey) + (appBridge.icon_pack_mode === "system" ? "" : "")
                width: 18
                height: 18
                sourceSize: Qt.size(18, 18)
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2

                Label {
                    text: deviceItem.mountPoint === "/" ? qsTr("System Root (/)") : deviceItem.mountPoint
                    font.pixelSize: 12
                    font.bold: deviceItem.active
                    color: theme ? theme.textPrimaryColor : "#232629"
                    elide: Text.ElideMiddle
                    Layout.fillWidth: true
                }

                ProgressBar {
                    Layout.fillWidth: true
                    implicitHeight: 4
                    value: deviceItem.totalSpace > 0 ? Math.max(0, Math.min(1, 1 - (deviceItem.availableSpace / deviceItem.totalSpace))) : 0
                }
            }
        }
    }

    MouseArea {
        id: mouseArea
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: deviceItem.clicked()
    }
}
