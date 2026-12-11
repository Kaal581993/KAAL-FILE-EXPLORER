import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    color: theme ? theme.sidebarColor : "#16181d"

    property var theme
    property string currentPath: ""

    signal closeRequested()

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        height: 1
        color: theme ? theme.borderColor : "#353945"
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 8
        spacing: 6

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Image {
                source: "qrc:/icons/terminal.svg"
                width: 18
                height: 18
                sourceSize: Qt.size(18, 18)
            }

            Label {
                text: qsTr("Embedded Terminal — ") + root.currentPath
                font.bold: true
                font.pixelSize: 12
                elide: Text.ElideMiddle
                Layout.fillWidth: true
            }

            Button {
                text: qsTr("External Terminal (F4)")
                font.pixelSize: 11
                onClicked: appBridge.open_terminal(root.currentPath)
            }

            Button {
                text: qsTr("Clear")
                font.pixelSize: 11
                onClicked: outputArea.text = ""
            }

            ToolButton {
                icon.source: "qrc:/icons/close.svg"
                implicitWidth: 24
                implicitHeight: 24
                onClicked: root.closeRequested()
            }
        }

        ScrollView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            TextArea {
                id: outputArea
                readOnly: true
                selectByMouse: true
                font.family: "monospace"
                font.pixelSize: 12
                text: qsTr("Ready in ") + root.currentPath
                wrapMode: TextEdit.Wrap
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 6

            Label {
                text: "$"
                font.bold: true
                font.family: "monospace"
                color: theme ? theme.primaryColor : "#3daee9"
            }

            TextField {
                id: cmdField
                Layout.fillWidth: true
                font.family: "monospace"
                font.pixelSize: 12
                placeholderText: qsTr("Type shell command (e.g. ls -la, git status, df -h)...")
                onAccepted: runCmd()
            }

            Button {
                text: qsTr("Run")
                highlighted: true
                onClicked: runCmd()
            }
        }
    }

    function runCmd() {
        var c = cmdField.text.trim()
        if (!c) return
        var res = appBridge.run_terminal_cmd(c)
        outputArea.text = outputArea.text + "\n\n$ " + c + "\n" + res
        cmdField.text = ""
        outputArea.cursorPosition = outputArea.text.length
        appBridge.refresh()
    }
}
