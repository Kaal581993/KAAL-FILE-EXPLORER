import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: deviceItem
    height: 50

    property string name: ""
    property string mountPoint: ""
    property string devicePath: ""
    property string fileSystem: ""
    property real totalSpace: 0
    property real availableSpace: 0
    property string spaceText: ""
    property bool isRemovable: false
    property bool isSdCard: false
    property bool isMounted: true
    property bool isNtfs: false
    property bool readOnly: false
    property bool active: false
    property var theme

    signal clicked()
    signal mountRequested()
    signal unmountRequested()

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
            anchors.leftMargin: 8
            anchors.rightMargin: 6
            spacing: 6

            Image {
                source: appBridge.icon_for(deviceItem.iconKey)
                width: 18
                height: 18
                sourceSize: Qt.size(18, 18)
                opacity: deviceItem.isMounted ? 1.0 : 0.65
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    Label {
                        text: deviceItem.mountPoint === "/"
                            ? qsTr("System Root (/)")
                            : (deviceItem.name.length > 0 ? deviceItem.name : deviceItem.devicePath)
                        font.pixelSize: 11
                        font.bold: deviceItem.active
                        color: theme ? theme.textPrimaryColor : "#232629"
                        elide: Text.ElideMiddle
                        Layout.fillWidth: true
                    }
                    Label {
                        visible: deviceItem.isNtfs
                        text: deviceItem.readOnly ? "NTFS(RO)" : "NTFS"
                        font.pixelSize: 9
                        font.bold: true
                        color: deviceItem.readOnly ? "#fb8c00" : (theme ? theme.primaryColor : "#3daee9")
                    }
                }

                ProgressBar {
                    visible: deviceItem.isMounted && deviceItem.totalSpace > 0
                    Layout.fillWidth: true
                    implicitHeight: 4
                    value: deviceItem.totalSpace > 0 ? Math.max(0, Math.min(1, 1 - (deviceItem.availableSpace / deviceItem.totalSpace))) : 0
                }

                Label {
                    visible: deviceItem.isMounted && deviceItem.spaceText.length > 0
                    text: deviceItem.spaceText
                    font.pixelSize: 9
                    color: theme ? theme.textSecondaryColor : "#888888"
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }

                Label {
                    visible: !deviceItem.isMounted
                    text: deviceItem.spaceText.length > 0
                        ? deviceItem.spaceText
                        : qsTr("Unmounted • %1").arg(deviceItem.fileSystem.toUpperCase())
                    font.pixelSize: 9
                    color: theme ? theme.textSecondaryColor : "#888888"
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }

            ToolButton {
                visible: !deviceItem.isMounted
                text: qsTr("Mount")
                font.pixelSize: 10
                implicitHeight: 22
                implicitWidth: 48
                onClicked: deviceItem.mountRequested()
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Mount %1").arg(deviceItem.devicePath)
            }

            ToolButton {
                visible: deviceItem.isMounted && deviceItem.mountPoint !== "/" && (deviceItem.isRemovable || deviceItem.isSdCard || deviceItem.isNtfs)
                text: "⏏"
                font.pixelSize: 11
                implicitHeight: 22
                implicitWidth: 24
                onClicked: deviceItem.unmountRequested()
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Unmount / Eject %1").arg(deviceItem.devicePath)
            }
        }
    }

    MouseArea {
        id: mouseArea
        anchors.fill: parent
        anchors.rightMargin: (!deviceItem.isMounted || (deviceItem.isMounted && deviceItem.mountPoint !== "/" && (deviceItem.isRemovable || deviceItem.isSdCard || deviceItem.isNtfs))) ? 50 : 0
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: {
            if (deviceItem.isMounted) deviceItem.clicked()
            else deviceItem.mountRequested()
        }
    }
}
