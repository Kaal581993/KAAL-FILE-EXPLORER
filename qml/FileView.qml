import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    color: theme ? theme.surfaceColor : "#ffffff"

    property int viewMode: 0 // 0 = grid, 1 = list, 2 = compact
    property int iconSize: 48
    property bool singleClickOpen: false
    property bool showCheckboxes: true
    property bool showItemCount: true
    property bool showTimestamps: true
    property bool showType: true
    property bool showRating: true
    property var modelRef: fileModel
    property var theme
    property var selectedPaths: []
    property int lastClickedIndex: -1

    property string focusedPath: ""
    property string focusedName: ""
    property bool focusedIsDir: false
    property string focusedIcon: ""
    property string focusedSizeText: ""
    property string focusedModifiedText: ""
    property string focusedCreatedText: ""
    property string focusedAccessedText: ""
    property string focusedFileTypeText: ""
    property int focusedRating: 0
    property string focusedPermissions: ""
    property string focusedMimeType: ""

    signal itemActivated(string path, bool isDir)
    signal selectionUpdated(var paths)
    signal contextMenuRequested(real x, real y, string path, string name, bool isDir)

    function isPathSelected(path) {
        return selectedPaths.indexOf(path) !== -1
    }

    function updateFocused(itemData) {
        focusedPath = itemData.path || ""
        focusedName = itemData.name || ""
        focusedIsDir = !!itemData.isDir
        focusedIcon = itemData.icon || ""
        focusedSizeText = itemData.sizeText || ""
        focusedModifiedText = itemData.modifiedText || ""
        focusedCreatedText = itemData.createdText || ""
        focusedAccessedText = itemData.accessedText || ""
        focusedFileTypeText = itemData.fileTypeText || ""
        focusedRating = itemData.rating || 0
        focusedPermissions = itemData.permissions || ""
        focusedMimeType = itemData.mimeType || ""
    }

    function toggleCheckbox(itemData, idx) {
        var next = selectedPaths.slice()
        var pos = next.indexOf(itemData.path)
        if (pos === -1) next.push(itemData.path)
        else next.splice(pos, 1)
        lastClickedIndex = idx
        updateFocused(itemData)
        selectedPaths = next
        selectionUpdated(selectedPaths)
    }

    function allVisiblePathsList() {
        if (modelRef === fileModel) {
            try {
                return JSON.parse(appBridge.get_filtered_paths_json())
            } catch (e) {}
        }
        var out = []
        for (var i = 0; i < gridView.count; i++) {
            var it = gridView.itemAtIndex(i)
            if (it && it.itemPath) out.push(it.itemPath)
        }
        return out
    }

    function handleSelect(itemData, idx, modifiers) {
        var next = []
        if ((modifiers & Qt.ShiftModifier) && lastClickedIndex >= 0) {
            var all = allVisiblePathsList()
            if (all.length > 0 && idx < all.length && lastClickedIndex < all.length) {
                var start = Math.min(lastClickedIndex, idx)
                var end = Math.max(lastClickedIndex, idx)
                for (var i = start; i <= end; i++) {
                    next.push(all[i])
                }
            } else {
                next = selectedPaths.slice()
                if (next.indexOf(itemData.path) === -1) next.push(itemData.path)
            }
        } else if (modifiers & Qt.ControlModifier) {
            next = selectedPaths.slice()
            var existing = next.indexOf(itemData.path)
            if (existing === -1) next.push(itemData.path)
            else next.splice(existing, 1)
            lastClickedIndex = idx
        } else {
            next = [itemData.path]
            lastClickedIndex = idx
        }
        updateFocused(itemData)
        selectedPaths = next
        selectionUpdated(selectedPaths)
    }

    function selectAllVisible() {
        selectedPaths = allVisiblePathsList()
        selectionUpdated(selectedPaths)
    }

    function invertSelectionVisible() {
        var all = allVisiblePathsList()
        var next = []
        for (var i = 0; i < all.length; i++) {
            if (selectedPaths.indexOf(all[i]) === -1) next.push(all[i])
        }
        selectedPaths = next
        selectionUpdated(selectedPaths)
    }

    function clearSelection() {
        selectedPaths = []
        focusedPath = ""
        lastClickedIndex = -1
        selectionUpdated([])
    }

    readonly property int extraMetaHeight: {
        var h = 24
        if (showItemCount) h += 14
        if (showTimestamps) h += 36
        if (showType) h += 13
        if (showRating) h += 18
        return h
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
        cellWidth: Math.max(128, root.iconSize + 92)
        cellHeight: Math.max(108, root.iconSize + 36 + root.extraMetaHeight)
        model: root.modelRef
        ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

        delegate: FileItemDelegate {
            width: gridView.cellWidth
            height: gridView.cellHeight
            viewMode: 0
            iconSize: root.iconSize
            singleClickOpen: root.singleClickOpen
            showCheckboxes: root.showCheckboxes
            showItemCount: root.showItemCount
            showTimestamps: root.showTimestamps
            showType: root.showType
            showRating: root.showRating
            theme: root.theme

            itemName: model.name
            itemPath: model.path
            itemIsDir: model.isDir
            itemIcon: model.icon
            itemSizeText: model.sizeText
            itemModifiedText: model.modifiedText
            itemCreatedText: model.createdText
            itemAccessedText: model.accessedText
            itemItemCountText: model.itemCountText
            itemRating: model.rating
            itemFolderColor: model.folderColor
            itemFileTypeText: model.fileTypeText
            itemPreviewImage: model.previewImage
            itemPermissions: model.permissions
            itemMimeType: model.mimeType
            selected: root.isPathSelected(model.path)

            onItemClicked: function(mods) {
                root.handleSelect(model, index, mods)
            }
            onCheckboxToggled: {
                root.toggleCheckbox(model, index)
            }
            onRatingSelected: function(r) {
                appBridge.set_item_rating(model.path, r)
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
            showCheckboxes: root.showCheckboxes
            showItemCount: root.showItemCount
            showTimestamps: root.showTimestamps
            showType: root.showType
            showRating: root.showRating
            theme: root.theme

            itemName: model.name
            itemPath: model.path
            itemIsDir: model.isDir
            itemIcon: model.icon
            itemSizeText: model.sizeText
            itemModifiedText: model.modifiedText
            itemCreatedText: model.createdText
            itemAccessedText: model.accessedText
            itemItemCountText: model.itemCountText
            itemRating: model.rating
            itemFolderColor: model.folderColor
            itemFileTypeText: model.fileTypeText
            itemPreviewImage: model.previewImage
            itemPermissions: model.permissions
            itemMimeType: model.mimeType
            selected: root.isPathSelected(model.path)

            onItemClicked: function(mods) {
                root.handleSelect(model, index, mods)
            }
            onCheckboxToggled: {
                root.toggleCheckbox(model, index)
            }
            onRatingSelected: function(r) {
                appBridge.set_item_rating(model.path, r)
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
