import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Zero-shader Booster Command Palette (Ctrl+K).
// Strict performance profile: pure flat Rectangles, fast opacity transition,
// virtualized ListView delegates, and timer active ONLY while a scan is in flight.
Item {
    id: palette
    anchors.fill: parent
    z: 950
    visible: opacity > 0.01
    opacity: opened ? 1.0 : 0.0

    property bool opened: false
    property string activeMode: "auto" // auto | duplicates | caches | organize_ext | organize_date | organize_regex
    property int selectedIndex: 0

    required property var theme
    signal actionRequested(string actionId, string path)

    Behavior on opacity {
        NumberAnimation { duration: 90; easing.type: Easing.OutQuad }
    }

    function open(initialMode, initialQuery) {
        if (initialMode && initialMode.length > 0) {
            activeMode = initialMode
        } else {
            activeMode = "auto"
        }
        if (initialQuery !== undefined && initialQuery !== null) {
            queryInput.text = initialQuery
        }
        selectedIndex = 0
        opened = true
        queryInput.forceActiveFocus()
        queryInput.selectAll()
        triggerQueryNow()
    }

    function close() {
        opened = false
        debounceTimer.stop()
        appBridge.cancel_booster_scan()
    }

    function switchMode(newMode) {
        activeMode = newMode
        selectedIndex = 0
        triggerQueryNow()
        if (newMode === "organize_regex") {
            regexPatternInput.forceActiveFocus()
        } else {
            queryInput.forceActiveFocus()
        }
    }

    function triggerQueryNow() {
        debounceTimer.stop()
        appBridge.run_booster_query(
            queryInput.text,
            activeMode,
            regexPatternInput.text,
            regexReplaceInput.text
        )
    }

    function activateCurrent() {
        if (resultsList.count === 0) return
        var idx = Math.max(0, Math.min(selectedIndex, resultsList.count - 1))
        var aid = appBridge.get_booster_item_action(idx) || ""
        var itemPath = appBridge.get_booster_item_path(idx) || ""
        if (aid.indexOf("mode:") === 0) {
            switchMode(aid.substring(5))
            return
        }
        if (aid === "apply") {
            appBridge.apply_booster_plan()
            palette.triggerQueryNow()
            return
        }
        if (aid === "none") {
            return
        }
        if (aid.indexOf("action:") === 0) {
            close()
            palette.actionRequested(aid, itemPath)
            return
        }
        if (aid === "trash" && itemPath.length > 0) {
            appBridge.delete_items(itemPath, true)
            triggerQueryNow()
            return
        }
        if (itemPath.length > 0) {
            close()
            palette.actionRequested("open", itemPath)
        }
    }

    // Debounce typing so rapid keystrokes coalesce and cancel in-flight scans immediately.
    Timer {
        id: debounceTimer
        interval: 55
        repeat: false
        onTriggered: palette.triggerQueryNow()
    }

    // Runs ONLY while palette is visible AND Rust reports an active background scan (0% idle CPU).
    Timer {
        id: pollTimer
        interval: 45
        repeat: true
        running: palette.opened && appBridge.booster_scanning
        onTriggered: appBridge.poll_booster_state()
    }

    // Flat translucent scrim (no GaussianBlur / DropShadow shaders).
    Rectangle {
        anchors.fill: parent
        color: theme.isDark ? "#aa080a0e" : "#8822262c"

        MouseArea {
            anchors.fill: parent
            onClicked: palette.close()
        }
    }

    // Main flat dialog frame
    Rectangle {
        id: panel
        width: Math.min(760, parent.width - 48)
        height: Math.min(540, parent.height - 80)
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: Math.max(40, Math.floor(parent.height * 0.11))
        radius: 10
        color: theme.surfaceColor
        border.color: theme.borderColor
        border.width: 1
        clip: true

        // Absorb clicks so scrim MouseArea does not close when interacting inside.
        MouseArea { anchors.fill: parent }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 12
            spacing: 8

            // Header / Search bar
            Rectangle {
                Layout.fillWidth: true
                height: 44
                radius: 7
                color: theme.backgroundColor
                border.color: queryInput.activeFocus ? theme.primaryColor : theme.borderColor
                border.width: 1

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 10
                    anchors.rightMargin: 10
                    spacing: 8

                    Rectangle {
                        width: 24
                        height: 22
                        radius: 4
                        color: theme.primaryColor
                        Text {
                            anchors.centerIn: parent
                            text: "⌘K"
                            color: theme.selectedTextColor
                            font.pixelSize: 10
                            font.bold: true
                        }
                    }

                    TextInput {
                        id: queryInput
                        Layout.fillWidth: true
                        color: theme.textPrimaryColor
                        selectionColor: theme.primaryColor
                        selectedTextColor: theme.selectedTextColor
                        font.pixelSize: 14
                        verticalAlignment: TextInput.AlignVCenter
                        selectByMouse: true
                        clip: true

                        Text {
                            anchors.fill: parent
                            verticalAlignment: Text.AlignVCenter
                            visible: queryInput.text.length === 0
                            color: theme.textSecondaryColor
                            font.pixelSize: 13
                            elide: Text.ElideRight
                            text: qsTr("Try: pdf >10mb, rust modified:today, empty folders, dup, cache, >")
                        }

                        onTextChanged: {
                            if (palette.opened) {
                                palette.selectedIndex = 0
                                debounceTimer.restart()
                            }
                        }
                        Keys.onEscapePressed: palette.close()
                        Keys.onDownPressed: {
                            if (resultsList.count > 0) {
                                palette.selectedIndex = Math.min(resultsList.count - 1, palette.selectedIndex + 1)
                                resultsList.positionViewAtIndex(palette.selectedIndex, ListView.Contain)
                            }
                        }
                        Keys.onUpPressed: {
                            if (resultsList.count > 0) {
                                palette.selectedIndex = Math.max(0, palette.selectedIndex - 1)
                                resultsList.positionViewAtIndex(palette.selectedIndex, ListView.Contain)
                            }
                        }
                        Keys.onReturnPressed: palette.activateCurrent()
                        Keys.onEnterPressed: palette.activateCurrent()
                    }

                    Rectangle {
                        visible: appBridge.booster_scanning
                        width: 66
                        height: 22
                        radius: 4
                        color: theme.hoverColor
                        Text {
                            anchors.centerIn: parent
                            text: qsTr("Scanning")
                            color: theme.primaryColor
                            font.pixelSize: 10
                            font.bold: true
                        }
                    }

                    Text {
                        text: qsTr("ESC")
                        color: theme.textSecondaryColor
                        font.pixelSize: 10
                        font.bold: true
                    }
                }
            }

            // Mode filter chips (flat Rectangles, zero effects)
            RowLayout {
                Layout.fillWidth: true
                spacing: 6

                Repeater {
                    model: [
                        { id: "auto", label: "Auto / DSL" },
                        { id: "duplicates", label: "Duplicates" },
                        { id: "caches", label: "Caches" },
                        { id: "organize_ext", label: "Org: Ext" },
                        { id: "organize_date", label: "Org: Date" },
                        { id: "organize_regex", label: "Org: Regex" }
                    ]

                    Rectangle {
                        property bool active: palette.activeMode === modelData.id
                        height: 26
                        width: chipText.implicitWidth + 18
                        radius: 5
                        color: active ? theme.primaryColor : theme.backgroundColor
                        border.color: active ? theme.primaryColor : theme.borderColor
                        border.width: 1

                        Text {
                            id: chipText
                            anchors.centerIn: parent
                            text: modelData.label
                            font.pixelSize: 11
                            font.bold: active
                            color: active ? theme.selectedTextColor : theme.textPrimaryColor
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: palette.switchMode(modelData.id)
                        }
                    }
                }

                Item { Layout.fillWidth: true }
            }

            // Compiled DSL summary pill
            Rectangle {
                Layout.fillWidth: true
                height: 24
                radius: 4
                color: theme.backgroundColor
                visible: appBridge.booster_query_summary.length > 0

                Text {
                    anchors.fill: parent
                    anchors.leftMargin: 8
                    anchors.rightMargin: 8
                    verticalAlignment: Text.AlignVCenter
                    elide: Text.ElideRight
                    font.pixelSize: 11
                    color: theme.textSecondaryColor
                    text: appBridge.booster_query_summary
                }
            }

            // Regex Batch Rename controls (visible only in Organize Regex mode)
            RowLayout {
                Layout.fillWidth: true
                visible: palette.activeMode === "organize_regex"
                spacing: 6

                TextField {
                    id: regexPatternInput
                    Layout.fillWidth: true
                    placeholderText: qsTr("Regex pattern (e.g. ^IMG_(\\d+))")
                    font.pixelSize: 12
                    onTextChanged: if (palette.opened) debounceTimer.restart()
                    Keys.onEscapePressed: palette.close()
                }
                Text {
                    text: "->"
                    color: theme.textSecondaryColor
                    font.bold: true
                }
                TextField {
                    id: regexReplaceInput
                    Layout.fillWidth: true
                    placeholderText: qsTr("Replacement (e.g. Photo_$1)")
                    font.pixelSize: 12
                    onTextChanged: if (palette.opened) debounceTimer.restart()
                    Keys.onEscapePressed: palette.close()
                }
            }

            // Virtualized flat ListView
            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 6
                color: theme.backgroundColor
                border.color: theme.borderColor
                border.width: 1
                clip: true

                ListView {
                    id: resultsList
                    anchors.fill: parent
                    anchors.margins: 4
                    clip: true
                    cacheBuffer: 240
                    spacing: 2
                    boundsBehavior: Flickable.StopAtBounds
                    model: boosterModel
                    currentIndex: palette.selectedIndex

                    delegate: Rectangle {
                        id: rowItem
                        width: resultsList.width
                        height: 46
                        radius: 5
                        color: {
                            if (index === palette.selectedIndex) return theme.hoverColor
                            if (rowMouse.containsMouse) return theme.hoverColor
                            return "transparent"
                        }
                        border.color: index === palette.selectedIndex ? theme.primaryColor : "transparent"
                        border.width: index === palette.selectedIndex ? 1 : 0

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 8
                            anchors.rightMargin: 10
                            spacing: 8

                            Rectangle {
                                width: 48
                                height: 22
                                radius: 4
                                color: model.isConflict ? theme.warningColor : theme.surfaceColor
                                border.color: model.isConflict ? theme.warningColor : theme.borderColor
                                border.width: 1

                                Text {
                                    anchors.centerIn: parent
                                    text: model.badge
                                    font.pixelSize: 9
                                    font.bold: true
                                    color: model.isConflict ? "#111111" : theme.primaryColor
                                }
                            }

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 1

                                Text {
                                    Layout.fillWidth: true
                                    text: model.title
                                    color: theme.textPrimaryColor
                                    font.pixelSize: 12
                                    font.bold: index === palette.selectedIndex
                                    elide: Text.ElideMiddle
                                }

                                Text {
                                    Layout.fillWidth: true
                                    text: model.subtitle
                                    color: model.isConflict ? theme.warningColor : theme.textSecondaryColor
                                    font.pixelSize: 10
                                    elide: Text.ElideMiddle
                                }
                            }

                            Text {
                                text: model.sizeText
                                color: theme.textSecondaryColor
                                font.pixelSize: 11
                            }
                        }

                        MouseArea {
                            id: rowMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onEntered: palette.selectedIndex = index
                            onClicked: {
                                palette.selectedIndex = index
                                palette.activateCurrent()
                            }
                        }
                    }

                    Text {
                        anchors.centerIn: parent
                        visible: resultsList.count === 0 && !appBridge.booster_scanning
                        color: theme.textSecondaryColor
                        font.pixelSize: 12
                        text: qsTr("No matching items in current folder")
                    }
                }
            }

            // Footer: live telemetry + safe Apply / Undo controls
            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                Text {
                    Layout.fillWidth: true
                    text: appBridge.booster_status_text
                    color: theme.textSecondaryColor
                    font.pixelSize: 11
                    elide: Text.ElideRight
                }

                Button {
                    visible: appBridge.booster_can_undo
                    text: qsTr("Undo Last")
                    onClicked: {
                        appBridge.undo_booster_plan()
                        palette.triggerQueryNow()
                    }
                }

                Button {
                    visible: appBridge.booster_has_plan
                    highlighted: true
                    text: qsTr("Apply %1 Safe Move(s)").arg(appBridge.booster_plan_count)
                    onClicked: {
                        appBridge.apply_booster_plan()
                        palette.triggerQueryNow()
                    }
                }

                Button {
                    text: qsTr("Close")
                    onClicked: palette.close()
                }
            }
        }
    }
}
