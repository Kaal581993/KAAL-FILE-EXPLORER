import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: root
    height: 36

    property var window
    property var theme
    property bool maximized: window ? (window.visibility === Window.Maximized) : false

    signal menuRequested()

    Rectangle {
        anchors.fill: parent
        color: theme ? theme.surfaceColor : "#ffffff"

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.LeftButton
            onPressed: {
                if (root.window && root.window.startSystemMove) {
                    root.window.startSystemMove()
                }
            }
            onDoubleClicked: {
                if (!root.window) return
                if (root.maximized) root.window.showNormal()
                else root.window.showMaximized()
            }
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 10
            anchors.rightMargin: 4
            spacing: 6

            Image {
                source: "qrc:/icons/app-icon.svg"
                width: 20
                height: 20
                sourceSize: Qt.size(20, 20)
            }

            Label {
                text: root.window ? root.window.title : qsTr("KaaL File Explorer")
                font.pixelSize: 12
                font.bold: true
                color: theme ? theme.textPrimaryColor : "#333333"
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            RowLayout {
                spacing: 0

                ToolButton {
                    icon.source: "qrc:/icons/minimize.svg"
                    icon.color: theme ? theme.textPrimaryColor : "#333333"
                    implicitWidth: 32
                    implicitHeight: 32
                    onClicked: if (root.window) root.window.showMinimized()
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Minimize")
                }
                ToolButton {
                    icon.source: root.maximized ? "qrc:/icons/restore.svg" : "qrc:/icons/maximize.svg"
                    icon.color: theme ? theme.textPrimaryColor : "#333333"
                    implicitWidth: 32
                    implicitHeight: 32
                    onClicked: {
                        if (!root.window) return
                        if (root.maximized) root.window.showNormal()
                        else root.window.showMaximized()
                    }
                    ToolTip.visible: hovered
                    ToolTip.text: root.maximized ? qsTr("Restore") : qsTr("Maximize")
                }
                ToolButton {
                    icon.source: "qrc:/icons/close.svg"
                    icon.color: theme ? theme.textPrimaryColor : "#333333"
                    implicitWidth: 32
                    implicitHeight: 32
                    onClicked: if (root.window) root.window.close()
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Close")
                }
            }
        }

        Rectangle {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            height: 1
            color: theme ? theme.borderColor : "#e0e0e0"
        }
    }
}
