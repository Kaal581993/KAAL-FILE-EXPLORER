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
    property string itemCreatedText: ""
    property string itemAccessedText: ""
    property string itemItemCountText: ""
    property int itemRating: 0
    property string itemFolderColor: ""
    property string itemFileTypeText: ""
    property string itemPreviewImage: ""
    property string itemPermissions: ""
    property string itemMimeType: ""

    property int viewMode: 0
    property int iconSize: 48
    property bool singleClickOpen: false
    property bool selected: false
    property bool focused: false
    property bool showCheckboxes: true
    property bool showItemCount: true
    property bool showTimestamps: true
    property bool showType: true
    property bool showRating: true
    property var theme

    signal itemClicked(int modifiers)
    signal itemDoubleClicked()
    signal itemRightClicked(real mx, real my)
    signal checkboxToggled()
    signal ratingSelected(int rating)

    readonly property color effectivePrimary: theme ? theme.primaryColor : "#3daee9"
    readonly property color effectiveFolderTint: itemFolderColor.length > 0
        ? itemFolderColor
        : (theme && theme.customThemeEnabled ? theme.folderColor : "transparent")

    Rectangle {
        id: background
        anchors.fill: parent
        anchors.margins: viewMode === 0 ? 4 : 1
        color: root.selected
            ? (theme ? Qt.rgba(theme.selectedColor.r, theme.selectedColor.g, theme.selectedColor.b, 0.28) : "#3daee9")
            : (mouseArea.containsMouse ? (theme ? theme.hoverColor : "#e8eaef") : "transparent")
        border.color: root.selected
            ? root.effectivePrimary
            : (root.focused ? Qt.rgba(root.effectivePrimary.r, root.effectivePrimary.g, root.effectivePrimary.b, 0.78) : "transparent")
        border.width: root.selected ? (root.focused ? 2 : 1.5) : (root.focused ? 1.2 : 0)
        radius: 6
    }

    // Main item mouse area (underneath checkbox & star buttons)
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
                if (root.singleClickOpen && !(mouse.modifiers & Qt.ControlModifier) && !(mouse.modifiers & Qt.ShiftModifier)) {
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

    // Windows Explorer-style Multi-Select Checkbox (Grid View)
    Rectangle {
        visible: root.viewMode === 0 && root.showCheckboxes && (root.selected || mouseArea.containsMouse || cbMouse.containsMouse)
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.margins: 8
        width: 18
        height: 18
        radius: 4
        z: 5
        color: root.selected ? root.effectivePrimary : (theme ? theme.surfaceColor : "#ffffff")
        border.color: root.selected ? root.effectivePrimary : (theme ? theme.textSecondaryColor : "#888888")
        border.width: 1.5

        Label {
            anchors.centerIn: parent
            text: root.selected ? "✓" : ""
            font.pixelSize: 11
            font.bold: true
            color: "#ffffff"
        }

        MouseArea {
            id: cbMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.checkboxToggled()
        }
    }

    // Grid View Layout (viewMode === 0)
    ColumnLayout {
        visible: viewMode === 0
        anchors.fill: parent
        anchors.margins: 7
        spacing: 2

        Item {
            Layout.alignment: Qt.AlignHCenter
            Layout.preferredWidth: root.iconSize + 10
            Layout.preferredHeight: root.iconSize + 4

            // Optional custom folder color underline / halo
            Rectangle {
                visible: root.itemIsDir && root.effectiveFolderTint !== "transparent"
                anchors.centerIn: parent
                width: root.iconSize + 6
                height: root.iconSize * 0.78
                radius: 6
                color: Qt.rgba(effectiveFolderTint.r, effectiveFolderTint.g, effectiveFolderTint.b, 0.24)
                border.color: effectiveFolderTint
                border.width: 1.5
            }

            Image {
                anchors.centerIn: parent
                source: root.itemIcon
                width: root.iconSize
                height: root.iconSize
                sourceSize: Qt.size(root.iconSize, root.iconSize)
                fillMode: Image.PreserveAspectFit
                asynchronous: true
            }

            // Dolphin-style Folder Inline Preview Thumbnail
            Rectangle {
                visible: root.itemIsDir && root.itemPreviewImage.length > 0
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                width: Math.max(18, Math.round(root.iconSize * 0.48))
                height: Math.max(14, Math.round(root.iconSize * 0.38))
                radius: 3
                color: theme ? theme.surfaceColor : "#222222"
                border.color: root.effectivePrimary
                border.width: 1
                clip: true

                Image {
                    anchors.fill: parent
                    anchors.margins: 1
                    source: root.itemPreviewImage
                    fillMode: Image.PreserveAspectCrop
                    sourceSize: Qt.size(64, 64)
                    asynchronous: true
                }
            }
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
            color: root.selected ? root.effectivePrimary : (theme ? theme.textPrimaryColor : "#232629")
        }

        Label {
            visible: root.showItemCount
            text: root.itemIsDir
                ? (root.itemItemCountText.length > 0 ? root.itemItemCountText : qsTr("Folder"))
                : root.itemSizeText
            font.pixelSize: 10
            horizontalAlignment: Text.AlignHCenter
            Layout.fillWidth: true
            elide: Text.ElideRight
            color: theme ? theme.textSecondaryColor : "#666666"
        }

        Column {
            visible: root.showTimestamps
            Layout.fillWidth: true
            spacing: 0

            Label {
                visible: root.itemCreatedText.length > 0
                width: parent.width
                text: qsTr("C: %1").arg(root.itemCreatedText)
                font.pixelSize: 9
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
                color: theme ? theme.textSecondaryColor : "#777777"
            }
            Label {
                visible: root.itemModifiedText.length > 0
                width: parent.width
                text: qsTr("M: %1").arg(root.itemModifiedText)
                font.pixelSize: 9
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
                color: theme ? theme.textSecondaryColor : "#777777"
            }
            Label {
                visible: root.itemAccessedText.length > 0
                width: parent.width
                text: qsTr("E: %1").arg(root.itemAccessedText)
                font.pixelSize: 9
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
                color: theme ? theme.textSecondaryColor : "#777777"
            }
        }

        Label {
            visible: root.showType && root.itemFileTypeText.length > 0
            text: root.itemFileTypeText
            font.pixelSize: 9
            horizontalAlignment: Text.AlignHCenter
            Layout.fillWidth: true
            elide: Text.ElideRight
            color: theme ? theme.textSecondaryColor : "#888888"
        }

        // Interactive 5-Star Rating Bar (Dolphin Screenshot 1 style)
        Row {
            visible: root.showRating
            Layout.alignment: Qt.AlignHCenter
            spacing: 1
            z: 5

            Repeater {
                model: 5
                delegate: Item {
                    width: 13
                    height: 14
                    readonly property int starValue: index + 1
                    Label {
                        anchors.centerIn: parent
                        text: starValue <= root.itemRating ? "★" : "☆"
                        font.pixelSize: 12
                        color: starValue <= root.itemRating
                            ? root.effectivePrimary
                            : (starHover.containsMouse ? root.effectivePrimary : (theme ? theme.textSecondaryColor : "#777777"))
                    }
                    MouseArea {
                        id: starHover
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            var nextRating = (root.itemRating === starValue) ? 0 : starValue
                            root.ratingSelected(nextRating)
                        }
                    }
                }
            }
        }

        Item { Layout.fillHeight: true }
    }

    // List / Compact View Layout (viewMode === 1 or 2)
    RowLayout {
        visible: viewMode !== 0
        anchors.fill: parent
        anchors.leftMargin: 8
        anchors.rightMargin: 10
        spacing: 8

        // Multi-Select Checkbox in List / Compact
        Rectangle {
            visible: root.showCheckboxes
            width: 16
            height: 16
            radius: 3
            z: 5
            color: root.selected ? root.effectivePrimary : "transparent"
            border.color: root.selected ? root.effectivePrimary : (theme ? theme.textSecondaryColor : "#888888")
            border.width: 1.3
            Label {
                anchors.centerIn: parent
                text: root.selected ? "✓" : ""
                font.pixelSize: 10
                font.bold: true
                color: "#ffffff"
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: root.checkboxToggled()
            }
        }

        Rectangle {
            visible: root.itemIsDir && root.itemFolderColor.length > 0
            width: 6
            height: 16
            radius: 3
            color: root.itemFolderColor
        }

        Image {
            source: root.itemIcon
            width: viewMode === 1 ? 22 : 18
            height: width
            sourceSize: Qt.size(width, width)
            fillMode: Image.PreserveAspectFit
            asynchronous: true
        }

        Label {
            text: root.itemName
            font.pixelSize: viewMode === 2 ? 12 : 13
            font.bold: root.itemIsDir
            elide: Text.ElideRight
            Layout.fillWidth: true
            color: root.selected ? root.effectivePrimary : (theme ? theme.textPrimaryColor : "#232629")
        }

        // Inline 5-Star Rating (List View)
        Row {
            visible: viewMode === 1 && root.showRating
            spacing: 0
            z: 5
            Repeater {
                model: 5
                delegate: Item {
                    width: 12
                    height: 16
                    readonly property int starValue: index + 1
                    Label {
                        anchors.centerIn: parent
                        text: starValue <= root.itemRating ? "★" : "☆"
                        font.pixelSize: 11
                        color: starValue <= root.itemRating ? root.effectivePrimary : (theme ? theme.textSecondaryColor : "#777777")
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            var nextRating = (root.itemRating === starValue) ? 0 : starValue
                            root.ratingSelected(nextRating)
                        }
                    }
                }
            }
        }

        Label {
            visible: viewMode === 1 && root.showType
            text: root.itemFileTypeText
            font.pixelSize: 11
            Layout.preferredWidth: 96
            elide: Text.ElideRight
            horizontalAlignment: Text.AlignRight
            color: theme ? theme.textSecondaryColor : "#666666"
        }

        Label {
            visible: viewMode === 1
            text: root.itemSizeText
            font.pixelSize: 11
            Layout.preferredWidth: 85
            horizontalAlignment: Text.AlignRight
            color: theme ? theme.textSecondaryColor : "#666666"
        }

        Label {
            visible: viewMode === 1 && root.showTimestamps
            text: root.itemModifiedText
            font.pixelSize: 11
            Layout.preferredWidth: 112
            horizontalAlignment: Text.AlignRight
            color: theme ? theme.textSecondaryColor : "#666666"
        }

        Label {
            visible: viewMode === 1 && root.showTimestamps
            text: root.itemCreatedText
            font.pixelSize: 11
            Layout.preferredWidth: 112
            horizontalAlignment: Text.AlignRight
            color: theme ? theme.textSecondaryColor : "#666666"
        }
    }
}
