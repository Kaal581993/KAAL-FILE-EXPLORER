import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    color: theme ? theme.sidebarColor : "#eef0f4"

    property string currentPath: ""
    property var theme

    signal pathClicked(string path)
    signal sharingRequested()
    signal manageDrivesRequested()
    signal githubRequested()

    function reloadPlaces() {
        placesModel.clear()
        placesModel.append({ name: qsTr("Home"), path: appBridge.home_path, icon: appBridge.icon_for("home") })
        placesModel.append({ name: qsTr("Desktop"), path: appBridge.desktop_path, icon: appBridge.icon_for("desktop") })
        placesModel.append({ name: qsTr("Documents"), path: appBridge.documents_path, icon: appBridge.icon_for("documents") })
        placesModel.append({ name: qsTr("Downloads"), path: appBridge.downloads_path, icon: appBridge.icon_for("downloads") })
        placesModel.append({ name: qsTr("Music"), path: appBridge.music_path, icon: appBridge.icon_for("music") })
        placesModel.append({ name: qsTr("Pictures"), path: appBridge.pictures_path, icon: appBridge.icon_for("pictures") })
        placesModel.append({ name: qsTr("Videos"), path: appBridge.videos_path, icon: appBridge.icon_for("videos") })
        netIcon = appBridge.icon_for("network")
        trashIcon = appBridge.icon_for("trash")
    }

    property string netIcon: appBridge.icon_for("network")
    property string trashIcon: appBridge.icon_for("trash")

    Connections {
        target: appBridge
        function onAppearance_changed() {
            root.reloadPlaces()
        }
    }

    ScrollView {
        anchors.fill: parent
        contentWidth: availableWidth
        clip: true

        ColumnLayout {
            width: root.width
            spacing: 4

            Item { height: 4 }

            SidebarItems {
                Layout.fillWidth: true
                text: qsTr("Places")
                theme: root.theme
            }

            Repeater {
                model: placesModel
                delegate: PlaceItem {
                    Layout.fillWidth: true
                    name: model.name
                    path: model.path
                    iconSource: model.icon
                    active: root.currentPath === model.path
                    theme: root.theme
                    onClicked: root.pathClicked(model.path)
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.topMargin: 8
                Layout.rightMargin: 6
                SidebarItems {
                    Layout.fillWidth: true
                    text: qsTr("Drives & USB/SD")
                    theme: root.theme
                }
                ToolButton {
                    text: "⚙"
                    font.pixelSize: 12
                    implicitWidth: 24
                    implicitHeight: 22
                    onClicked: root.manageDrivesRequested()
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Open Drives, USB/SD & NTFS Recovery Manager")
                }
            }

            ListView {
                id: devicesListView
                Layout.fillWidth: true
                Layout.preferredHeight: contentHeight
                interactive: false
                clip: true
                model: devicesModel
                delegate: DeviceItem {
                    width: devicesListView.width
                    height: visible ? 50 : 0
                    visible: appBridge.auto_mount_removable || Boolean(model.isMounted)
                    name: model.name !== undefined ? model.name : ""
                    mountPoint: model.mountPoint !== undefined ? model.mountPoint : ""
                    devicePath: model.devicePath !== undefined ? model.devicePath : ""
                    fileSystem: model.fileSystem !== undefined ? model.fileSystem : ""
                    totalSpace: model.totalSpace !== undefined ? model.totalSpace : 0
                    availableSpace: model.availableSpace !== undefined ? model.availableSpace : 0
                    spaceText: model.spaceText !== undefined ? model.spaceText : ""
                    isRemovable: Boolean(model.isRemovable)
                    isSdCard: Boolean(model.isSdCard)
                    isMounted: Boolean(model.isMounted)
                    isNtfs: Boolean(model.isNtfs)
                    readOnly: Boolean(model.readOnly)
                    active: Boolean(model.isMounted) && root.currentPath === model.mountPoint
                    theme: root.theme
                    onClicked: {
                        if (Boolean(model.isMounted) && model.mountPoint && model.mountPoint.length > 0) {
                            root.pathClicked(model.mountPoint)
                        }
                    }
                    onMountRequested: {
                        appBridge.mount_drive(model.devicePath || "", model.fileSystem || "")
                    }
                    onUnmountRequested: {
                        appBridge.unmount_drive(model.devicePath || "", Boolean(model.isRemovable))
                    }
                }
            }

            SidebarItems {
                Layout.fillWidth: true
                Layout.topMargin: 8
                text: qsTr("Network & Locations")
                theme: root.theme
            }

            PlaceItem {
                Layout.fillWidth: true
                name: qsTr("LAN Airdrop")
                path: ""
                iconSource: root.netIcon
                active: false
                theme: root.theme
                onClicked: root.sharingRequested()
            }

            PlaceItem {
                Layout.fillWidth: true
                name: qsTr("Manage All Drives...")
                path: ""
                iconSource: appBridge.icon_for("drive-harddisk")
                active: false
                theme: root.theme
                onClicked: root.manageDrivesRequested()
            }

            PlaceItem {
                Layout.fillWidth: true
                name: appBridge.github_signed_in && appBridge.github_user.length > 0
                    ? ("GitHub (@" + appBridge.github_user + ")")
                    : qsTr("GitHub Sign-In & Ops")
                path: ""
                iconSource: root.netIcon
                active: false
                theme: root.theme
                onClicked: root.githubRequested()
            }

            PlaceItem {
                Layout.fillWidth: true
                name: qsTr("Root (/)")
                path: "/"
                iconSource: appBridge.icon_for("drive-harddisk")
                active: root.currentPath === "/"
                theme: root.theme
                onClicked: root.pathClicked("/")
            }

            PlaceItem {
                Layout.fillWidth: true
                name: qsTr("Trash")
                path: ""
                iconSource: root.trashIcon
                active: false
                theme: root.theme
                onClicked: {
                    if (appBridge.os_name === "linux") {
                        root.pathClicked(appBridge.home_path + "/.local/share/Trash/files")
                    }
                }
            }

            Item { Layout.fillHeight: true }
        }
    }

    ListModel { id: placesModel }

    Component.onCompleted: {
        reloadPlaces()
    }
}
