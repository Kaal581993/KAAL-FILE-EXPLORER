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
    property bool isSecondaryPane: false
    property var theme
    property var selectedPaths: []
    property int lastClickedIndex: -1
    property int focusedIndex: -1
    property string typeAheadBuffer: ""

    focus: true
    activeFocusOnTab: true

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
    signal paneFocused()

    onActiveFocusChanged: {
        if (activeFocus) paneFocused()
    }

    Timer {
        id: typeAheadTimer
        interval: 900
        onTriggered: root.typeAheadBuffer = ""
    }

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
        try {
            return JSON.parse(appBridge.get_pane_paths_json(root.isSecondaryPane))
        } catch (e) {}
        var out = []
        for (var i = 0; i < gridView.count; i++) {
            var it = gridView.itemAtIndex(i)
            if (it && it.itemPath) out.push(it.itemPath)
        }
        return out
    }

    function itemCount() {
        return root.viewMode === 0 ? gridView.count : listView.count
    }

    function gridColumns() {
        if (root.viewMode !== 0) return 1
        return Math.max(1, Math.floor(gridView.width / Math.max(1, gridView.cellWidth)))
    }

    function rowsPerPage() {
        if (root.viewMode === 0) {
            return Math.max(1, Math.floor(gridView.height / Math.max(1, gridView.cellHeight)))
        }
        var rowH = root.viewMode === 1 ? 44 : 32
        return Math.max(1, Math.floor(listView.height / rowH))
    }

    function ensureVisibleIndex(idx) {
        if (idx < 0) return
        if (root.viewMode === 0) {
            gridView.positionViewAtIndex(idx, GridView.Contain)
        } else {
            listView.positionViewAtIndex(idx, ListView.Contain)
        }
    }

    function fetchItemAt(idx) {
        try {
            var obj = JSON.parse(appBridge.get_pane_item_at_json(root.isSecondaryPane, idx))
            if (obj && obj.path) return obj
        } catch (e) {}
        return null
    }

    function moveCursorTo(nextIdx, modifiers) {
        var count = itemCount()
        if (count <= 0) return
        var target = Math.max(0, Math.min(count - 1, nextIdx))
        var itemData = fetchItemAt(target)
        if (!itemData) return

        var shift = (modifiers & Qt.ShiftModifier) !== 0
        var ctrl = (modifiers & Qt.ControlModifier) !== 0

        if (shift) {
            var anchor = lastClickedIndex >= 0 ? lastClickedIndex : (focusedIndex >= 0 ? focusedIndex : 0)
            if (lastClickedIndex < 0) lastClickedIndex = anchor
            var all = allVisiblePathsList()
            var next = []
            if (all.length > 0 && anchor < all.length && target < all.length) {
                var start = Math.min(anchor, target)
                var end = Math.max(anchor, target)
                for (var i = start; i <= end; i++) {
                    next.push(all[i])
                }
            } else {
                next = [itemData.path]
            }
            selectedPaths = next
            selectionUpdated(selectedPaths)
        } else if (!ctrl) {
            lastClickedIndex = target
            selectedPaths = [itemData.path]
            selectionUpdated(selectedPaths)
        }

        focusedIndex = target
        updateFocused(itemData)
        ensureVisibleIndex(target)
    }

    function toggleFocusedSelection() {
        var idx = focusedIndex >= 0 ? focusedIndex : 0
        var itemData = fetchItemAt(idx)
        if (!itemData) return
        focusedIndex = idx
        toggleCheckbox(itemData, idx)
        ensureVisibleIndex(idx)
    }

    function activateFocusedOrSelected() {
        if (focusedPath.length > 0) {
            itemActivated(focusedPath, focusedIsDir)
            return
        }
        if (selectedPaths.length > 0) {
            var idx = allVisiblePathsList().indexOf(selectedPaths[0])
            if (idx >= 0) {
                var it = fetchItemAt(idx)
                if (it) {
                    itemActivated(it.path, !!it.isDir)
                    return
                }
            }
            itemActivated(selectedPaths[0], false)
        }
    }

    function openContextMenuAtFocused() {
        if (focusedPath.length === 0 && itemCount() > 0) {
            moveCursorTo(0, Qt.NoModifier)
        }
        if (focusedPath.length === 0) return
        var view = root.viewMode === 0 ? gridView : listView
        var item = view.itemAtIndex(focusedIndex)
        var pos = item ? item.mapToItem(null, item.width * 0.5, item.height * 0.5) : root.mapToItem(null, root.width * 0.3, root.height * 0.3)
        contextMenuRequested(pos.x, pos.y, focusedPath, focusedName, focusedIsDir)
    }

    function handleSelect(itemData, idx, modifiers) {
        root.forceActiveFocus()
        focusedIndex = idx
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
        focusedName = ""
        focusedIsDir = false
        focusedIndex = -1
        lastClickedIndex = -1
        selectionUpdated([])
    }

    Keys.onPressed: function(event) {
        var count = itemCount()
        var mods = event.modifiers & (Qt.ShiftModifier | Qt.ControlModifier)
        var hasAlt = (event.modifiers & Qt.AltModifier) !== 0
        var hasCtrl = (event.modifiers & Qt.ControlModifier) !== 0
        var hasMeta = (event.modifiers & Qt.MetaModifier) !== 0

        if (event.key === Qt.Key_Left && !hasAlt) {
            if (count > 0) {
                var base = focusedIndex >= 0 ? focusedIndex : 0
                moveCursorTo(focusedIndex < 0 ? 0 : base - 1, mods)
            }
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_Right && !hasAlt) {
            if (count > 0) {
                var baseR = focusedIndex >= 0 ? focusedIndex : -1
                moveCursorTo(baseR + 1, mods)
            }
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_Up && !hasAlt) {
            if (count > 0) {
                var stepUp = gridColumns()
                var baseU = focusedIndex >= 0 ? focusedIndex : 0
                moveCursorTo(focusedIndex < 0 ? 0 : baseU - stepUp, mods)
            }
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_Down && !hasAlt) {
            if (count > 0) {
                var stepDn = gridColumns()
                var baseD = focusedIndex >= 0 ? focusedIndex : -stepDn
                moveCursorTo(focusedIndex < 0 ? 0 : baseD + stepDn, mods)
            }
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_Home && !hasAlt) {
            if (count > 0) moveCursorTo(0, mods)
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_End && !hasAlt) {
            if (count > 0) moveCursorTo(count - 1, mods)
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_PageUp && !hasAlt) {
            if (count > 0) {
                var jumpU = gridColumns() * rowsPerPage()
                var curU = focusedIndex >= 0 ? focusedIndex : 0
                moveCursorTo(curU - jumpU, mods)
            }
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_PageDown && !hasAlt) {
            if (count > 0) {
                var jumpD = gridColumns() * rowsPerPage()
                var curD = focusedIndex >= 0 ? focusedIndex : 0
                moveCursorTo(curD + jumpD, mods)
            }
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_Space && !hasAlt) {
            if (count > 0) toggleFocusedSelection()
            event.accepted = true
            return
        }
        if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && !hasAlt) {
            activateFocusedOrSelected()
            event.accepted = true
            return
        }
        if (event.key === Qt.Key_Menu || (event.key === Qt.Key_F10 && (event.modifiers & Qt.ShiftModifier))) {
            openContextMenuAtFocused()
            event.accepted = true
            return
        }
        if (!hasCtrl && !hasAlt && !hasMeta && event.text && event.text.length === 1) {
            var code = event.text.charCodeAt(0)
            if (code >= 32 && code !== 127) {
                typeAheadBuffer += event.text
                typeAheadTimer.restart()
                var startIdx = typeAheadBuffer.length === 1 && focusedIndex >= 0 ? focusedIndex + 1 : Math.max(0, focusedIndex)
                var hit = appBridge.find_pane_index_by_prefix(root.isSecondaryPane, typeAheadBuffer, startIdx)
                if (hit >= 0) {
                    moveCursorTo(hit, Qt.NoModifier)
                }
                event.accepted = true
                return
            }
        }
    }

    // Click empty background to focus view and clear selection
    MouseArea {
        anchors.fill: parent
        z: -1
        onClicked: {
            root.forceActiveFocus()
            root.clearSelection()
        }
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
            focused: root.activeFocus && root.focusedIndex === index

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
            focused: root.activeFocus && root.focusedIndex === index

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
