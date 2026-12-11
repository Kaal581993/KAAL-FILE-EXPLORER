import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    implicitHeight: 38
    color: theme ? theme.sidebarColor : "#1e2027"

    property var theme
    property string toolsCsv: ""
    property bool splitViewActive: false
    property bool inspectorActive: false
    property bool terminalActive: false

    signal searchClicked()
    signal cacheCleanerClicked()
    signal largeFilesClicked()
    signal uninstallerClicked()
    signal studioClicked()
    signal splitViewClicked()
    signal inspectorClicked()
    signal terminalClicked()
    signal preferencesClicked()

    function hasTool(name) {
        if (!toolsCsv || toolsCsv.length === 0) return true
        return toolsCsv.split(",").indexOf(name) !== -1
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 10
        anchors.rightMargin: 10
        spacing: 6

        Label {
            text: qsTr("SUITE")
            font.pixelSize: 10
            font.bold: true
            font.letterSpacing: 1
            color: theme ? theme.primaryColor : "#3daee9"
            Layout.rightMargin: 4
        }

        ToolButton {
            visible: hasTool("search")
            icon.source: "qrc:/icons/search.svg"
            text: qsTr("Search")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            onClicked: root.searchClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Deep Recursive File & Content Search (Ctrl+Shift+F)")
        }

        ToolButton {
            visible: hasTool("cache")
            icon.source: "qrc:/icons/cleaner.svg"
            text: qsTr("Cache Cleaner")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            onClicked: root.cacheCleanerClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Scan & Review Cache / Temp Files Before Cleaning")
        }

        ToolButton {
            visible: hasTool("large_files")
            icon.source: "qrc:/icons/large-files.svg"
            text: qsTr("Large Files")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            onClicked: root.largeFilesClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Scan Large Files Across Disk")
        }

        ToolButton {
            visible: hasTool("uninstaller")
            icon.source: "qrc:/icons/uninstaller.svg"
            text: qsTr("App Uninstaller")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            onClicked: root.uninstallerClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Scan Unused Orphans & Apps to Uninstall")
        }

        ToolButton {
            visible: hasTool("studio")
            icon.source: "qrc:/icons/studio.svg"
            text: qsTr("All-in-One Studio")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            onClicked: root.studioClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Open Built-in Docs / Sheet / Slides / PDF / EPUB / Krita Image / Video Editor")
        }

        ToolButton {
            visible: hasTool("split_view")
            icon.source: "qrc:/icons/split-view.svg"
            text: qsTr("Split View")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            checkable: true
            checked: root.splitViewActive
            onClicked: root.splitViewClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Toggle Dolphin Dual-Pane Split View (F3)")
        }

        ToolButton {
            visible: hasTool("terminal")
            icon.source: "qrc:/icons/terminal.svg"
            text: qsTr("Terminal")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            checkable: true
            checked: root.terminalActive
            onClicked: root.terminalClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Toggle Embedded Quick Terminal Drawer (Shift+F4)")
        }

        ToolButton {
            icon.source: "qrc:/icons/inspector.svg"
            text: qsTr("Inspector")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            checkable: true
            checked: root.inspectorActive
            onClicked: root.inspectorClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Toggle Dolphin Info & Checksum Preview Dock (F11)")
        }

        Item { Layout.fillWidth: true }

        ToolButton {
            visible: hasTool("preferences")
            icon.source: "qrc:/icons/settings.svg"
            text: qsTr("Preferences")
            display: AbstractButton.TextBesideIcon
            font.pixelSize: 12
            implicitHeight: 28
            onClicked: root.preferencesClicked()
            ToolTip.visible: hovered
            ToolTip.text: qsTr("Configure Appearance, System Icon Pack & Exclusive Toolbar")
        }
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: 1
        color: theme ? theme.borderColor : "#353945"
    }
}
