import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Download Services, KDE Plugins & Themes (KDE Store)")
    modal: true
    width: 760
    height: 580
    anchors.centerIn: parent

    property var theme
    property var catalogItems: []
    property string activeCategory: "all"
    property string statusText: qsTr("Install Dolphin KIO Service Menus, KF6 Plugins, KDE Color Schemes & Icon Packs.")

    onOpened: refreshCatalog()

    function refreshCatalog() {
        try {
            catalogItems = JSON.parse(appBridge.fetch_store_catalog_json(activeCategory, queryField.text))
        } catch (e) {
            catalogItems = []
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            TextField {
                id: queryField
                Layout.fillWidth: true
                placeholderText: qsTr("Search KDE Store / Built-in Services & Plugins...")
                onAccepted: dlg.refreshCatalog()
            }

            Button {
                text: qsTr("Search / Refresh")
                highlighted: true
                onClicked: dlg.refreshCatalog()
            }
        }

        TabBar {
            Layout.fillWidth: true
            onCurrentIndexChanged: {
                var cats = ["all", "service", "plugin", "theme", "icons"]
                dlg.activeCategory = cats[currentIndex] || "all"
                dlg.refreshCatalog()
            }
            TabButton { text: qsTr("All Add-ons") }
            TabButton { text: qsTr("Service Menus") }
            TabButton { text: qsTr("KDE Plugins") }
            TabButton { text: qsTr("Color Schemes") }
            TabButton { text: qsTr("Icon Packs") }
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 8
            model: dlg.catalogItems
            ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

            delegate: Rectangle {
                width: ListView.view.width - 10
                height: 80
                radius: 8
                color: theme ? theme.sidebarColor : "#1e2027"
                border.color: theme ? theme.borderColor : "#353945"

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 12

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 3

                        RowLayout {
                            spacing: 8
                            Label {
                                text: modelData.name
                                font.bold: true
                                font.pixelSize: 13
                                color: theme ? theme.textPrimaryColor : "#eff1f5"
                            }
                            Rectangle {
                                color: theme ? theme.hoverColor : "#2f333f"
                                radius: 4
                                implicitWidth: catLbl.implicitWidth + 10
                                implicitHeight: 18
                                Label {
                                    id: catLbl
                                    anchors.centerIn: parent
                                    text: modelData.category.toUpperCase()
                                    font.pixelSize: 10
                                    color: theme ? theme.primaryColor : "#3daee9"
                                }
                            }
                            Label {
                                text: "v" + modelData.version + " • " + modelData.author
                                font.pixelSize: 11
                                color: theme ? theme.textSecondaryColor : "#9aa3b2"
                            }
                        }

                        Label {
                            text: modelData.description
                            font.pixelSize: 11
                            color: theme ? theme.textSecondaryColor : "#9aa3b2"
                            wrapMode: Text.WordWrap
                            maximumLineCount: 2
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }

                    Button {
                        text: modelData.installed ? qsTr("Reinstall") : qsTr("Install")
                        highlighted: !modelData.installed
                        onClicked: {
                            dlg.statusText = appBridge.install_store_package(
                                modelData.download_url,
                                modelData.category,
                                modelData.filename
                            )
                            dlg.refreshCatalog()
                        }
                    }
                }
            }
        }

        Label {
            text: dlg.statusText
            font.pixelSize: 11
            color: theme ? theme.primaryColor : "#3daee9"
            elide: Text.ElideRight
            Layout.fillWidth: true
        }

        RowLayout {
            Layout.fillWidth: true
            Item { Layout.fillWidth: true }
            Button {
                text: qsTr("Close")
                onClicked: dlg.accept()
            }
        }
    }
}
