import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: root
    implicitHeight: 34

    property string currentPath: ""
    property var theme
    property bool editing: false

    signal pathEntered(string path)

    onCurrentPathChanged: updatePath(currentPath)

    Rectangle {
        anchors.fill: parent
        color: editing ? (theme ? theme.surfaceColor : "#ffffff") : (theme ? theme.backgroundColor : "#f5f5f5")
        border.color: editing ? (theme ? theme.primaryDarkColor : "#0078d7") : (theme ? theme.borderColor : "#dddddd")
        border.width: editing ? 2 : 1
        radius: 6

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 6
            anchors.rightMargin: 4
            spacing: 2
            visible: !editing

            ListView {
                id: breadcrumbs
                Layout.fillWidth: true
                Layout.fillHeight: true
                orientation: ListView.Horizontal
                model: pathModel
                clip: true
                spacing: 2

                delegate: Item {
                    width: rowContent.implicitWidth + 8
                    height: breadcrumbs.height

                    Rectangle {
                        anchors.fill: parent
                        anchors.topMargin: 3
                        anchors.bottomMargin: 3
                        radius: 4
                        color: crumbMouse.containsMouse ? (theme ? theme.hoverColor : "#e8e8e8") : "transparent"
                    }

                    RowLayout {
                        id: rowContent
                        anchors.centerIn: parent
                        spacing: 4

                        Label {
                            text: model.name
                            font.pixelSize: 12
                            font.bold: model.isLast
                            color: model.isLast ? (theme ? theme.textPrimaryColor : "#222222") : (theme ? theme.textSecondaryColor : "#666666")
                        }
                        Image {
                            source: "qrc:/icons/chevron-right.svg"
                            width: 12
                            height: 12
                            sourceSize: Qt.size(12, 12)
                            visible: !model.isLast
                            opacity: 0.6
                        }
                    }

                    MouseArea {
                        id: crumbMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (!model.isLast) {
                                root.pathEntered(model.path)
                            }
                        }
                    }
                }
            }

            ToolButton {
                icon.source: "qrc:/icons/edit-path.svg"
                icon.color: theme ? theme.textSecondaryColor : "#666666"
                implicitWidth: 28
                implicitHeight: 28
                onClicked: startEditing()
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Edit path (Ctrl+L)")
            }
        }

        TextField {
            id: editor
            anchors.fill: parent
            anchors.margins: 2
            visible: editing
            text: root.currentPath
            font.pixelSize: 12
            selectByMouse: true
            color: theme ? theme.textPrimaryColor : "#222222"
            background: Item {}
            onAccepted: {
                editing = false
                root.pathEntered(text)
            }
            onActiveFocusChanged: {
                if (!activeFocus) editing = false
            }
            Keys.onEscapePressed: editing = false
        }
    }

    ListModel {
        id: pathModel
    }

    function startEditing() {
        editor.text = currentPath
        editing = true
        editor.forceActiveFocus()
        editor.selectAll()
    }

    function updatePath(path) {
        pathModel.clear()
        if (!path || path.length === 0) return

        pathModel.append({
            name: "/",
            path: "/",
            isLast: path === "/"
        })

        if (path === "/") return

        var parts = path.split("/")
        var current = ""
        var nonEmpty = []
        for (var i = 0; i < parts.length; i++) {
            if (parts[i] !== "") nonEmpty.push(parts[i])
        }
        for (var j = 0; j < nonEmpty.length; j++) {
            current += "/" + nonEmpty[j]
            pathModel.append({
                name: nonEmpty[j],
                path: current,
                isLast: j === nonEmpty.length - 1
            })
        }
        breadcrumbs.positionViewAtEnd()
    }

    Component.onCompleted: updatePath(currentPath)
}
