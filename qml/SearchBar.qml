import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: root
    implicitHeight: 40
    visible: false

    property var theme
    property alias filterText: searchField.text

    signal searchChanged(string text)
    signal closed()

    Rectangle {
        anchors.fill: parent
        color: theme ? theme.surfaceColor : "#ffffff"

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 10
            anchors.rightMargin: 10
            spacing: 8

            Image {
                source: "qrc:/icons/search.svg"
                width: 16
                height: 16
                sourceSize: Qt.size(16, 16)
            }

            TextField {
                id: searchField
                Layout.fillWidth: true
                placeholderText: qsTr("Filter files in current folder...")
                font.pixelSize: 13
                selectByMouse: true
                onTextChanged: root.searchChanged(text)
                Keys.onEscapePressed: root.close()
            }

            ToolButton {
                icon.source: "qrc:/icons/close.svg"
                icon.color: theme ? theme.textPrimaryColor : "#333333"
                onClicked: root.close()
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Close search")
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

    function close() {
        visible = false
        searchField.text = ""
        root.closed()
    }

    function open() {
        visible = true
        searchField.forceActiveFocus()
    }
}
