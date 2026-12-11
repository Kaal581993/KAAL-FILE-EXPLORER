import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: tagItem
    height: 32

    property string name: ""
    property string path: ""
    property string tagColor: "#0078d7"
    property var theme

    signal clicked()

    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: 6
        anchors.rightMargin: 6
        radius: 6
        color: mouseArea.containsMouse ? (theme ? theme.hoverColor : "#e5e8ed") : "transparent"

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 10
            anchors.rightMargin: 10
            spacing: 10

            Rectangle {
                width: 10
                height: 10
                radius: 5
                color: tagItem.tagColor
            }

            Label {
                text: tagItem.name
                font.pixelSize: 13
                color: theme ? theme.textPrimaryColor : "#232629"
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }
    }

    MouseArea {
        id: mouseArea
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: tagItem.clicked()
    }
}
