import QtQuick
import QtQuick.Controls

Item {
    id: sectionHeader
    implicitHeight: 28

    property string text: ""
    property var theme

    Label {
        anchors.verticalCenter: parent.verticalCenter
        anchors.left: parent.left
        anchors.leftMargin: 12
        text: sectionHeader.text.toUpperCase()
        font.pixelSize: 10
        font.bold: true
        font.letterSpacing: 0.6
        color: theme ? theme.textSecondaryColor : "#888888"
    }
}
