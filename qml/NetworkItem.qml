import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: networkItem
    height: 34

    property string name: ""
    property string path: ""
    property string iconSource: ""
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

            Image {
                source: networkItem.iconSource
                width: 18
                height: 18
                sourceSize: Qt.size(18, 18)
            }

            Label {
                text: networkItem.name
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
        onClicked: networkItem.clicked()
    }
}
