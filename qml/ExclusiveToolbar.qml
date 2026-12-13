import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    implicitHeight: expanded ? 106 : 40
    color: theme ? theme.sidebarColor : "#1e2027"

    property var theme
    property string toolsCsv: ""
    property bool expanded: appBridge.toolbar_expanded
    property string activeProfileName: appBridge.active_toolbar_profile
    property bool splitViewActive: false
    property bool inspectorActive: false
    property bool terminalActive: false
    property int currentViewMode: 0
    property int currentIconSize: 48
    property bool showCheckboxes: true
    property int selectedCount: 0

    // Tool action signals
    signal searchClicked()
    signal cacheCleanerClicked()
    signal largeFilesClicked()
    signal uninstallerClicked()
    signal studioClicked()
    signal splitViewClicked()
    signal inspectorClicked()
    signal terminalClicked()
    signal preferencesClicked()

    // v2.0.0 Ribbon & Toolbar signals
    signal newFolderClicked()
    signal newFileClicked()
    signal cutClicked()
    signal copyClicked()
    signal pasteClicked()
    signal batchRenameClicked()
    signal compressClicked()
    signal extractClicked()
    signal toggleCheckboxesClicked()
    signal selectAllClicked()
    signal invertSelectionClicked()
    signal viewModeSelected(int mode)
    signal iconSizePresetClicked(int size)
    signal drivesManagerClicked()
    signal runDriveScriptClicked()
    signal mountIsoClicked()
    signal themeEditorClicked()
    signal downloadServicesClicked()
    signal toolbarConfigClicked()
    signal shareAirdropClicked()
    signal githubClicked()
    signal gitPullClicked()
    signal gitPushClicked()

    function hasTool(name) {
        if (!toolsCsv || toolsCsv.length === 0) return true
        return toolsCsv.split(",").indexOf(name) !== -1
    }

    Behavior on implicitHeight {
        NumberAnimation { duration: 140; easing.type: Easing.OutCubic }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // Compact Top Strip (always visible): Profile + Active Toolbar Actions + Ribbon Expander
        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            Layout.leftMargin: 8
            Layout.rightMargin: 8
            spacing: 4

            ToolButton {
                text: root.expanded ? qsTr("⌃ Ribbon") : qsTr("⌄ Ribbon")
                font.pixelSize: 11
                font.bold: true
                implicitHeight: 28
                onClicked: appBridge.set_preferences_json(JSON.stringify({ toolbar_expanded: !root.expanded }))
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Expand or Collapse Windows Explorer-Style Command Ribbon Panel")
            }

            Rectangle {
                width: 1
                height: 20
                color: theme ? theme.borderColor : "#353945"
            }

            Flickable {
                id: stripFlick
                Layout.fillWidth: true
                Layout.preferredHeight: 34
                clip: true
                contentWidth: stripRow.implicitWidth
                contentHeight: height
                flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds

                WheelHandler {
                    onWheel: function(event) {
                        var delta = event.angleDelta.y !== 0 ? event.angleDelta.y : event.angleDelta.x
                        var maxX = Math.max(0, stripFlick.contentWidth - stripFlick.width)
                        stripFlick.contentX = Math.max(0, Math.min(maxX, stripFlick.contentX - delta * 0.6))
                        event.accepted = true
                    }
                }

                RowLayout {
                    id: stripRow
                    spacing: 4
                    height: 34

                    ToolButton { visible: hasTool("new_folder"); text: qsTr("+ Folder"); font.pixelSize: 11; implicitHeight: 28; onClicked: root.newFolderClicked() }
                    ToolButton { visible: hasTool("new_file"); text: qsTr("+ File"); font.pixelSize: 11; implicitHeight: 28; onClicked: root.newFileClicked() }
                    ToolButton { visible: hasTool("cut"); text: qsTr("Cut"); font.pixelSize: 11; implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.cutClicked() }
                    ToolButton { visible: hasTool("copy"); text: qsTr("Copy"); font.pixelSize: 11; implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.copyClicked() }
                    ToolButton { visible: hasTool("paste"); text: qsTr("Paste"); font.pixelSize: 11; implicitHeight: 28; enabled: appBridge.clipboard_count > 0; onClicked: root.pasteClicked() }
                    ToolButton { visible: hasTool("batch_rename"); text: qsTr("Rename"); font.pixelSize: 11; implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.batchRenameClicked() }
                    ToolButton { visible: hasTool("compress"); text: qsTr("Zip"); font.pixelSize: 11; implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.compressClicked() }
                    ToolButton { visible: hasTool("extract"); text: qsTr("Extract"); font.pixelSize: 11; implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.extractClicked() }
                    ToolButton { visible: hasTool("checkboxes"); text: qsTr("☑ Multi"); font.pixelSize: 11; implicitHeight: 28; checkable: true; checked: root.showCheckboxes; onClicked: root.toggleCheckboxesClicked() }
                    ToolButton { visible: hasTool("select_all"); text: qsTr("Select All"); font.pixelSize: 11; implicitHeight: 28; onClicked: root.selectAllClicked() }
                    ToolButton { visible: hasTool("invert_selection"); text: qsTr("Invert"); font.pixelSize: 11; implicitHeight: 28; onClicked: root.invertSelectionClicked() }

                    ToolButton {
                        visible: hasTool("search")
                        icon.source: "qrc:/icons/search.svg"
                        text: qsTr("Search")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.searchClicked()
                    }
                    ToolButton {
                        visible: hasTool("cache")
                        icon.source: "qrc:/icons/cleaner.svg"
                        text: qsTr("Cleaner")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.cacheCleanerClicked()
                    }
                    ToolButton {
                        visible: hasTool("large_files")
                        icon.source: "qrc:/icons/large-files.svg"
                        text: qsTr("Large Files")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.largeFilesClicked()
                    }
                    ToolButton {
                        visible: hasTool("uninstaller")
                        icon.source: "qrc:/icons/uninstaller.svg"
                        text: qsTr("Apps")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.uninstallerClicked()
                    }
                    ToolButton {
                        visible: hasTool("studio")
                        icon.source: "qrc:/icons/studio.svg"
                        text: qsTr("Studio")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.studioClicked()
                    }
                    ToolButton {
                        visible: hasTool("split_view")
                        icon.source: "qrc:/icons/split-view.svg"
                        text: qsTr("Split")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        checkable: true
                        checked: root.splitViewActive
                        onClicked: root.splitViewClicked()
                    }
                    ToolButton {
                        visible: hasTool("terminal")
                        icon.source: "qrc:/icons/terminal.svg"
                        text: qsTr("Terminal")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        checkable: true
                        checked: root.terminalActive
                        onClicked: root.terminalClicked()
                    }
                    ToolButton {
                        visible: hasTool("inspector")
                        icon.source: "qrc:/icons/inspector.svg"
                        text: qsTr("Inspector")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        checkable: true
                        checked: root.inspectorActive
                        onClicked: root.inspectorClicked()
                    }
                    ToolButton {
                        visible: hasTool("drives")
                        icon.source: "qrc:/icons/drive-removable.svg"
                        text: qsTr("Drives & NTFS")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.drivesManagerClicked()
                    }
                    ToolButton {
                        visible: hasTool("themes")
                        text: qsTr("Themes & Colors")
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.themeEditorClicked()
                    }
                    ToolButton {
                        visible: hasTool("services")
                        text: qsTr("Plugins/Store")
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.downloadServicesClicked()
                    }
                    ToolButton {
                        visible: hasTool("github")
                        text: appBridge.github_signed_in && appBridge.github_user.length > 0
                            ? ("GitHub @" + appBridge.github_user)
                            : qsTr("GitHub Sign-In")
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.githubClicked()
                        ToolTip.visible: hovered
                        ToolTip.text: qsTr("Auto GitHub Sign-In, Clone, Commit, Pull/Push & Releases")
                    }
                    ToolButton {
                        visible: hasTool("share_airdrop")
                        icon.source: "qrc:/icons/share.svg"
                        text: qsTr("Airdrop")
                        display: AbstractButton.TextBesideIcon
                        font.pixelSize: 11
                        implicitHeight: 28
                        onClicked: root.shareAirdropClicked()
                    }
                }
            }

            ToolButton {
                text: qsTr("Toolbars...")
                font.pixelSize: 11
                implicitHeight: 28
                onClicked: root.toolbarConfigClicked()
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Configure Toolbars & Switch/Install Toolbar Profiles")
            }

            ToolButton {
                visible: hasTool("preferences")
                icon.source: "qrc:/icons/settings.svg"
                text: qsTr("Prefs")
                display: AbstractButton.TextBesideIcon
                font.pixelSize: 11
                implicitHeight: 28
                onClicked: root.preferencesClicked()
            }
        }

        // Expanded Windows Explorer-Style Command Ribbon Panel
        Rectangle {
            visible: root.expanded
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: theme ? theme.surfaceColor : "#24272f"

            Rectangle {
                anchors.left: parent.left; anchors.right: parent.right; anchors.top: parent.top
                height: 1; color: theme ? theme.borderColor : "#353945"
            }

            ColumnLayout {
                anchors.fill: parent
                anchors.leftMargin: 10
                anchors.rightMargin: 10
                anchors.topMargin: 2
                anchors.bottomMargin: 4
                spacing: 4

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8

                    TabBar {
                        id: ribbonTabs
                        Layout.fillWidth: true
                        implicitHeight: 26
                        TabButton { text: qsTr("Home & Select"); height: 26; font.pixelSize: 11 }
                        TabButton { text: qsTr("View & Icon Size"); height: 26; font.pixelSize: 11 }
                        TabButton { text: qsTr("Drives & NTFS"); height: 26; font.pixelSize: 11 }
                        TabButton { text: qsTr("Themes & Plugins"); height: 26; font.pixelSize: 11 }
                        TabButton { text: qsTr("Suite & Tools"); height: 26; font.pixelSize: 11 }
                    }

                    Label {
                        text: qsTr("Profile: %1").arg(root.activeProfileName)
                        font.pixelSize: 10
                        color: theme ? theme.primaryColor : "#3daee9"
                    }
                }

                StackLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    currentIndex: ribbonTabs.currentIndex

                    // Tab 0: Home & Multi-Select
                    RowLayout {
                        spacing: 6
                        Button { text: qsTr("New Folder"); implicitHeight: 28; onClicked: root.newFolderClicked() }
                        Button { text: qsTr("New File"); implicitHeight: 28; onClicked: root.newFileClicked() }
                        Button { text: qsTr("Cut"); implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.cutClicked() }
                        Button { text: qsTr("Copy"); implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.copyClicked() }
                        Button { text: qsTr("Paste"); implicitHeight: 28; enabled: appBridge.clipboard_count > 0; onClicked: root.pasteClicked() }
                        Button { text: qsTr("Compress (.zip)"); implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.compressClicked() }
                        Button { text: qsTr("Extract"); implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.extractClicked() }
                        Button { text: qsTr("Batch Rename"); implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.batchRenameClicked() }
                        Button { text: qsTr("Checkboxes"); implicitHeight: 28; checkable: true; checked: root.showCheckboxes; onClicked: root.toggleCheckboxesClicked() }
                        Button { text: qsTr("Select All"); implicitHeight: 28; onClicked: root.selectAllClicked() }
                        Button { text: qsTr("Invert"); implicitHeight: 28; onClicked: root.invertSelectionClicked() }
                        Item { Layout.fillWidth: true }
                    }

                    // Tab 1: View & Folder Icon Resizer
                    RowLayout {
                        spacing: 6
                        Label { text: qsTr("Icon Size:"); font.pixelSize: 11 }
                        Button { text: "32px"; implicitHeight: 26; highlighted: root.currentIconSize <= 36; onClicked: root.iconSizePresetClicked(32) }
                        Button { text: "48px"; implicitHeight: 26; highlighted: root.currentIconSize > 36 && root.currentIconSize <= 56; onClicked: root.iconSizePresetClicked(48) }
                        Button { text: "72px"; implicitHeight: 26; highlighted: root.currentIconSize > 56 && root.currentIconSize <= 80; onClicked: root.iconSizePresetClicked(72) }
                        Button { text: "96px"; implicitHeight: 26; highlighted: root.currentIconSize > 80 && root.currentIconSize <= 112; onClicked: root.iconSizePresetClicked(96) }
                        Button { text: "128px"; implicitHeight: 26; highlighted: root.currentIconSize > 112; onClicked: root.iconSizePresetClicked(128) }
                        Rectangle { width: 1; height: 20; color: theme ? theme.borderColor : "#353945" }
                        Button { text: qsTr("Grid"); implicitHeight: 26; checkable: true; checked: root.currentViewMode === 0; onClicked: root.viewModeSelected(0) }
                        Button { text: qsTr("List"); implicitHeight: 26; checkable: true; checked: root.currentViewMode === 1; onClicked: root.viewModeSelected(1) }
                        Button { text: qsTr("Compact"); implicitHeight: 26; checkable: true; checked: root.currentViewMode === 2; onClicked: root.viewModeSelected(2) }
                        Button { text: qsTr("Split (F3)"); implicitHeight: 26; checkable: true; checked: root.splitViewActive; onClicked: root.splitViewClicked() }
                        Button { text: qsTr("Inspector (F11)"); implicitHeight: 26; checkable: true; checked: root.inspectorActive; onClicked: root.inspectorClicked() }
                        Item { Layout.fillWidth: true }
                    }

                    // Tab 2: Drives, USB/SD & NTFS Recovery
                    RowLayout {
                        spacing: 8
                        Button { text: qsTr("Open Drives & NTFS Manager..."); highlighted: true; implicitHeight: 28; onClicked: root.drivesManagerClicked() }
                        Button { text: qsTr("Refresh Partitions"); implicitHeight: 28; onClicked: appBridge.refresh_devices() }
                        Button { text: qsTr("Run Auto Drive Error Script"); implicitHeight: 28; onClicked: root.runDriveScriptClicked() }
                        Button { text: qsTr("Mount Selected ISO"); implicitHeight: 28; enabled: root.selectedCount > 0; onClicked: root.mountIsoClicked() }
                        Item { Layout.fillWidth: true }
                    }

                    // Tab 3: Themes, Folder Colors, KDE Plugins & Toolbars
                    RowLayout {
                        spacing: 6
                        Button { text: qsTr("Theme & Folder Color Editor..."); highlighted: true; implicitHeight: 28; onClicked: root.themeEditorClicked() }
                        Button { text: qsTr("Garuda Teal"); implicitHeight: 28; onClicked: appBridge.apply_kde_theme("garuda-teal") }
                        Button { text: qsTr("Breeze Dark"); implicitHeight: 28; onClicked: appBridge.apply_kde_theme("breeze-dark") }
                        Button { text: qsTr("Catppuccin"); implicitHeight: 28; onClicked: appBridge.apply_kde_theme("catppuccin-mocha") }
                        Button { text: qsTr("System Theme"); implicitHeight: 28; onClicked: appBridge.apply_kde_theme("system") }
                        Button { text: qsTr("Download Services & KDE Plugins..."); implicitHeight: 28; onClicked: root.downloadServicesClicked() }
                        Button { text: qsTr("Configure Toolbars..."); implicitHeight: 28; onClicked: root.toolbarConfigClicked() }
                        Item { Layout.fillWidth: true }
                    }

                    // Tab 4: Complete Suite
                    RowLayout {
                        spacing: 6
                        Button { text: qsTr("Recursive Search"); implicitHeight: 28; onClicked: root.searchClicked() }
                        Button { text: qsTr("Cache Cleaner"); implicitHeight: 28; onClicked: root.cacheCleanerClicked() }
                        Button { text: qsTr("Large Files"); implicitHeight: 28; onClicked: root.largeFilesClicked() }
                        Button { text: qsTr("App Uninstaller"); implicitHeight: 28; onClicked: root.uninstallerClicked() }
                        Button { text: qsTr("All-in-One Studio"); implicitHeight: 28; onClicked: root.studioClicked() }
                        Button { text: qsTr("Terminal Drawer"); implicitHeight: 28; checkable: true; checked: root.terminalActive; onClicked: root.terminalClicked() }
                        Button { text: qsTr("LAN Airdrop"); implicitHeight: 28; onClicked: root.shareAirdropClicked() }
                        Button { text: appBridge.github_signed_in ? ("GitHub @" + (appBridge.github_user || "User")) : qsTr("GitHub Sign-In..."); highlighted: true; implicitHeight: 28; onClicked: root.githubClicked() }
                        Button { text: qsTr("Git Pull"); implicitHeight: 28; onClicked: root.gitPullClicked() }
                        Button { text: qsTr("Git Push"); implicitHeight: 28; onClicked: root.gitPushClicked() }
                        Item { Layout.fillWidth: true }
                    }
                }
            }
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
