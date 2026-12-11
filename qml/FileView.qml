import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    color: theme ? theme.surfaceColor : "#ffffff"

    property int viewMode: 0 // 0 = grid, 1 = list, 2 = compact
    property int iconSize: 44
    property bool singleClickOpen: false
    property var modelRef: fileModel
    property var theme
    property var selectedPaths: []
    property string focusedPath: ""
    property string focusedName: ""
    property bool focusedIsDir: false
    property string focusedIcon: ""
    property string focusedSizeText: ""
    property string focusedModifiedText: ""
    property string focusedPermissions: ""
    property string focusedMimeType: ""

    signal itemActivated(string path, bool isDir)
    signal selectionUpdated(var paths)
    signal contextMenuRequested(real x, real y, string path, string name, bool isDir)

    function isPathSelected(path) {
        return selectedPaths.indexOf(path) !== -1
    }

    function handleSelect(itemData, modifiers) {
        var next = []
        if (modifiers & Qt.ControlModifier) {
            next = selectedPaths.slice()
            var idx = next.indexOf(itemData.path)
            if (idx === -1) next.push(itemData.path)
            else next.splice(idx, 1)
        } else {
            next = [itemData.path]
        }
        focusedPath = itemData.path
        focusedName = itemData.name
        focusedIsDir = itemData.isDir
        focusedIcon = itemData.icon
        focusedSizeText = itemData.sizeText
        focusedModifiedText = itemData.modifiedText
        focusedPermissions = itemData.permissions
        focusedMimeType = itemData.mimeType
        selectedPaths = next
        selectionUpdated(selectedPaths)
    }

    function clearSelection() {
        selectedPaths = []
        focusedPath = ""
        selectionUpdated([])
    }

    // Empty state
    ColumnLayout {
        anchors.centerIn: parent
        visible: modelRef === fileModel && appBridge.item_count === 0
        spacing: 8

        Image {
            source: "qrc:/icons/folder.svg"
            width: 48
            height: 48
            sourceSize: Qt.size(48, 48)
            opacity: 0.35
            Layout.alignment: Qt.AlignHCenter
        }

        Label {
            text: appBridge.filter_text.length > 0 ? qsTr("No matching files") : qsTr("This folder is empty")
            font.pixelSize: 14
            color: theme ? theme.textSecondaryColor : "#777777"
            Layout.alignment: Qt.AlignHCenter
        }
    }

    // Grid View (viewMode === 0)
    GridView {
        id: gridView
        anchors.fill: parent
        anchors.margins: 8
        visible: root.viewMode === 0
        clip: true
        cellWidth: Math.max(108, root.iconSize + 86)
        cellHeight: Math.max(96, root.iconSize + 68)
        model: root.modelRef
        ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

        delegate: FileItemDelegate {
            width: gridView.cellWidth
            height: gridView.cellHeight
            viewMode: 0
            iconSize: root.iconSize
            singleClickOpen: root.singleClickOpen
            theme: root.theme
            itemName: model.name
            itemPath: model.path
            itemIsDir: model.isDir
            itemIcon: model.icon
            itemSizeText: model.sizeText
            itemModifiedText: model.modifiedText
            itemPermissions: model.permissions
            itemMimeType: model.mimeType
            selected: root.isPathSelected(model.path)

            onItemClicked: function(mods) {
                root.handleSelect(model, mods)
            }
            onItemDoubleClicked: {
                root.itemActivated(model.path, model.isDir)
            }
            onItemRightClicked: function(mx, my) {
                root.contextMenuRequested(mx, my, model.path, model.name, model.isDir)
            }
        }
    }

    // List & Compact View (viewMode === 1 or 2)
    ListView {
        id: listView
        anchors.fill: parent
        anchors.margins: 4
        visible: root.viewMode !== 0
        clip: true
        model: root.modelRef
        spacing: 2
        ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

        delegate: FileItemDelegate {
            width: listView.width - 10
            height: root.viewMode === 1 ? 42 : 30
            viewMode: root.viewMode
            iconSize: root.iconSize
            singleClickOpen: root.singleClickOpen
            theme: root.theme
            itemName: model.name
            itemPath: model.path
            itemIsDir: model.isDir
            itemIcon: model.icon
            itemSizeText: model.sizeText
            itemModifiedText: model.modifiedText
            itemPermissions: model.permissions
            itemMimeType: model.mimeType
            selected: root.isPathSelected(model.path)

            onItemClicked: function(mods) {
                root.handleSelect(model, mods)
            }
            onItemDoubleClicked: {
                root.itemActivated(model.path, model.isDir)
            }
            onItemRightClicked: function(mx, my) {
                root.contextMenuRequested(mx, my, model.path, model.name, model.isDir)
            }
        }
    }
}
