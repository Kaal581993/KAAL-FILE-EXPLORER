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

            SidebarItems {
                Layout.fillWidth: true
                Layout.topMargin: 8
                text: qsTr("Devices")
                theme: root.theme
            }

            Repeater {
                model: devicesModel
                delegate: DeviceItem {
                    Layout.fillWidth: true
                    name: model.name
                    mountPoint: model.mountPoint
                    totalSpace: model.totalSpace
                    availableSpace: model.availableSpace
                    spaceText: model.spaceText
                    isRemovable: model.isRemovable
                    isSdCard: model.isSdCard
                    active: root.currentPath === model.mountPoint
                    theme: root.theme
                    onClicked: root.pathClicked(model.mountPoint)
                }
            }

            SidebarItems {
                Layout.fillWidth: true
                Layout.topMargin: 8
                text: qsTr("Network & Locations")
                theme: root.theme
            }

            NetworkItem {
                Layout.fillWidth: true
                name: qsTr("LAN Airdrop")
                path: "network:///"
                iconSource: root.netIcon
                theme: root.theme
                onClicked: root.sharingRequested()
            }

            NetworkItem {
                Layout.fillWidth: true
                name: qsTr("Trash")
                path: "trash:///"
                iconSource: root.trashIcon
                theme: root.theme
                onClicked: root.pathClicked("trash:///")
            }

            SidebarItems {
                Layout.fillWidth: true
                Layout.topMargin: 8
                text: qsTr("Tags")
                theme: root.theme
            }

            TagItem {
                Layout.fillWidth: true
                name: qsTr("Projects")
                path: appBridge.home_path
                tagColor: "#3daee9"
                theme: root.theme
                onClicked: root.pathClicked(appBridge.home_path)
            }

            TagItem {
                Layout.fillWidth: true
                name: qsTr("Downloads")
                path: appBridge.downloads_path
                tagColor: "#43a047"
                theme: root.theme
                onClicked: root.pathClicked(appBridge.downloads_path)
            }

            Item { height: 12 }
        }
    }

    Rectangle {
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        width: 1
        color: theme ? theme.borderColor : "#dcdfe4"
    }

    ListModel {
        id: placesModel
    }

    Component.onCompleted: reloadPlaces()
}
