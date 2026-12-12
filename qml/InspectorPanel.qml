import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    color: theme ? theme.sidebarColor : "#1e2027"

    property var theme
    property string itemPath: ""
    property string itemName: ""
    property bool itemIsDir: false
    property string itemIcon: ""
    property string itemSizeText: ""
    property string itemModifiedText: ""
    property string itemCreatedText: ""
    property string itemAccessedText: ""
    property string itemFileTypeText: ""
    property int itemRating: 0
    property string itemPermissions: ""
    property string itemMimeType: ""
    property string checksumResult: ""
    property string previewSnippet: ""

    signal openInStudio(string path)
    signal closeRequested()

    onItemPathChanged: {
        checksumResult = ""
        if (itemPath && !itemIsDir) {
            if (isImage()) {
                previewSnippet = ""
            } else {
                previewSnippet = appBridge.read_preview_snippet(itemPath)
            }
        } else {
            previewSnippet = ""
        }
    }

    function isImage() {
        var low = (itemPath || "").toLowerCase()
        return low.endsWith(".png") || low.endsWith(".jpg") || low.endsWith(".jpeg") || low.endsWith(".webp") || low.endsWith(".gif") || low.endsWith(".svg")
    }

    Rectangle {
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 1
        color: theme ? theme.borderColor : "#353945"
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            Label {
                text: qsTr("INFORMATION")
                font.pixelSize: 11
                font.bold: true
                font.letterSpacing: 0.8
                color: theme ? theme.textSecondaryColor : "#888888"
                Layout.fillWidth: true
            }
            ToolButton {
                icon.source: "qrc:/icons/close.svg"
                implicitWidth: 24
                implicitHeight: 24
                onClicked: root.closeRequested()
            }
        }

        Rectangle {
            Layout.fillWidth: true
            height: 150
            radius: 8
            color: theme ? theme.surfaceColor : "#24272f"
            border.color: theme ? theme.borderColor : "#353945"

            Image {
                anchors.fill: parent
                anchors.margins: 8
                source: root.itemPath.length === 0 ? "qrc:/icons/app-icon.svg" : (root.isImage() ? ("file://" + root.itemPath) : root.itemIcon)
                fillMode: Image.PreserveAspectFit
                asynchronous: true
            }
        }

        Label {
            text: root.itemName.length > 0 ? root.itemName : qsTr("No item selected")
            font.bold: true
            font.pixelSize: 14
            wrapMode: Text.WrapAnywhere
            Layout.fillWidth: true
            color: theme ? theme.textPrimaryColor : "#eff1f5"
        }

        // Interactive Star Rating
        RowLayout {
            visible: root.itemPath.length > 0
            spacing: 4
            Label {
                text: qsTr("Rating:")
                font.pixelSize: 11
                color: theme ? theme.textSecondaryColor : "#888888"
            }
            Repeater {
                model: 5
                delegate: Item {
                    width: 16
                    height: 18
                    readonly property int sv: index + 1
                    Label {
                        anchors.centerIn: parent
                        text: sv <= root.itemRating ? "★" : "☆"
                        font.pixelSize: 14
                        color: sv <= root.itemRating ? (theme ? theme.primaryColor : "#3daee9") : (theme ? theme.textSecondaryColor : "#888888")
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            var nxt = root.itemRating === sv ? 0 : sv
                            root.itemRating = nxt
                            appBridge.set_item_rating(root.itemPath, nxt)
                        }
                    }
                }
            }
        }

        GridLayout {
            columns: 2
            columnSpacing: 10
            rowSpacing: 4
            Layout.fillWidth: true
            visible: root.itemPath.length > 0

            Label { text: qsTr("Type:"); font.pixelSize: 11; color: theme ? theme.textSecondaryColor : "#888888" }
            Label { text: root.itemFileTypeText || root.itemMimeType || (root.itemIsDir ? "Folder" : "File"); font.pixelSize: 11; elide: Text.ElideRight; Layout.fillWidth: true }

            Label { text: qsTr("Size / Items:"); font.pixelSize: 11; color: theme ? theme.textSecondaryColor : "#888888" }
            Label { text: root.itemSizeText; font.pixelSize: 11 }

            Label { text: qsTr("Created:"); font.pixelSize: 11; color: theme ? theme.textSecondaryColor : "#888888" }
            Label { text: root.itemCreatedText || "-"; font.pixelSize: 11 }

            Label { text: qsTr("Modified:"); font.pixelSize: 11; color: theme ? theme.textSecondaryColor : "#888888" }
            Label { text: root.itemModifiedText || "-"; font.pixelSize: 11 }

            Label { text: qsTr("Edited / Acc:"); font.pixelSize: 11; color: theme ? theme.textSecondaryColor : "#888888" }
            Label { text: root.itemAccessedText || "-"; font.pixelSize: 11 }

            Label { text: qsTr("Perms:"); font.pixelSize: 11; color: theme ? theme.textSecondaryColor : "#888888" }
            Label { text: root.itemPermissions || "-"; font.pixelSize: 11 }
        }

        Button {
            Layout.fillWidth: true
            visible: root.itemPath.length > 0 && !root.itemIsDir
            text: qsTr("Open in All-in-One Studio")
            highlighted: true
            onClicked: root.openInStudio(root.itemPath)
        }

        Button {
            Layout.fillWidth: true
            visible: root.itemPath.length > 0 && !root.itemIsDir
            text: qsTr("Compute MD5 & SHA-256")
            onClicked: root.checksumResult = appBridge.compute_checksums(root.itemPath)
        }

        TextArea {
            visible: root.checksumResult.length > 0
            Layout.fillWidth: true
            Layout.preferredHeight: 66
            readOnly: true
            selectByMouse: true
            text: root.checksumResult
            font.pixelSize: 10
            font.family: "monospace"
            wrapMode: TextEdit.WrapAnywhere
        }

        ScrollView {
            visible: root.previewSnippet.length > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            TextArea {
                readOnly: true
                text: root.previewSnippet
                font.pixelSize: 11
                font.family: "monospace"
                wrapMode: TextEdit.Wrap
            }
        }

        Item {
            visible: root.previewSnippet.length === 0
            Layout.fillHeight: true
        }
    }
}
