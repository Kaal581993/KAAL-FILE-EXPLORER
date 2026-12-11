import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: root

    property string itemName: ""
    property string itemPath: ""
    property bool itemIsDir: false
    property string itemIcon: "qrc:/icons/text-x-generic.svg"
    property string itemSizeText: ""
    property string itemModifiedText: ""
    property string itemPermissions: ""
    property string itemMimeType: ""
    property int viewMode: 0
    property int iconSize: 44
    property bool singleClickOpen: false
    property bool selected: false
    property var theme

    signal itemClicked(int modifiers)
    signal itemDoubleClicked()
    signal itemRightClicked(real mx, real my)

    Rectangle {
        id: background
        anchors.fill: parent
        anchors.margins: viewMode === 0 ? 4 : 1
        color: root.selected
            ? (theme ? Qt.rgba(theme.selectedColor.r, theme.selectedColor.g, theme.selectedColor.b, 0.85) : "#3daee9")
            : (mouseArea.containsMouse ? (theme ? theme.hoverColor : "#e8eaef") : "transparent")
        border.color: root.selected ? (theme ? theme.primaryDarkColor : "#0078d7") : "transparent"
        border.width: root.selected ? 1 : 0
        radius: 6
    }

    // Grid View Layout (viewMode === 0)
    ColumnLayout {
        visible: viewMode === 0
        anchors.fill: parent
        anchors.margins: 8
        spacing: 5

        Image {
            source: root.itemIcon
            width: root.iconSize
            height: root.iconSize
            sourceSize: Qt.size(root.iconSize, root.iconSize)
            fillMode: Image.PreserveAspectFit
            Layout.alignment: Qt.AlignHCenter
        }

        Label {
            text: root.itemName
            font.pixelSize: 12
            font.bold: root.itemIsDir
            elide: Text.ElideMiddle
            horizontalAlignment: Text.AlignHCenter
            maximumLineCount: 2
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
            color: root.selected ? "#ffffff" : (theme ? theme.textPrimaryColor : "#232629")
        }

        Label {
            text: root.itemSizeText
            font.pixelSize: 10
            horizontalAlignment: Text.AlignHCenter
            Layout.fillWidth: true
            color: root.selected ? "#eef6ff" : (theme ? theme.textSecondaryColor : "#666666")
        }
    }

    // List / Compact View Layout (viewMode === 1 or 2)
    RowLayout {
        visible: viewMode !== 0
        anchors.fill: parent
        anchors.leftMargin: 10
        anchors.rightMargin: 12
        spacing: 10

        Image {
            source: root.itemIcon
            width: viewMode === 1 ? 22 : 18
            height: width
            sourceSize: Qt.size(width, width)
            fillMode: Image.PreserveAspectFit
        }

        Label {
            text: root.itemName
            font.pixelSize: viewMode === 2 ? 12 : 13
            font.bold: root.itemIsDir
            elide: Text.ElideRight
            Layout.fillWidth: true
            color: root.selected ? "#ffffff" : (theme ? theme.textPrimaryColor : "#232629")
        }

        Label {
            visible: viewMode === 1
            text: root.itemSizeText
            font.pixelSize: 11
            Layout.preferredWidth: 85
            horizontalAlignment: Text.AlignRight
            color: root.selected ? "#eef6ff" : (theme ? theme.textSecondaryColor : "#666666")
        }

        Label {
            visible: viewMode === 1
            text: root.itemModifiedText
            font.pixelSize: 11
            Layout.preferredWidth: 130
            horizontalAlignment: Text.AlignRight
            color: root.selected ? "#eef6ff" : (theme ? theme.textSecondaryColor : "#666666")
        }
    }

    MouseArea {
        id: mouseArea
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: function(mouse) {
            if (mouse.button === Qt.RightButton) {
                if (!root.selected) {
                    root.itemClicked(Qt.NoModifier)
                }
                var globalPos = mapToItem(null, mouse.x, mouse.y)
                root.itemRightClicked(globalPos.x, globalPos.y)
            } else {
                root.itemClicked(mouse.modifiers)
                if (root.singleClickOpen && !(mouse.modifiers & Qt.ControlModifier)) {
                    root.itemDoubleClicked()
                }
            }
        }
        onDoubleClicked: function(mouse) {
            if (mouse.button === Qt.LeftButton && !root.singleClickOpen) {
                root.itemDoubleClicked()
            }
        }
    }
}
