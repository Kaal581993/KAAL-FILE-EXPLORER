import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Recursive File & Content Search")
    modal: true
    width: 780
    height: 540
    anchors.centerIn: parent

    property var theme
    signal openInStudioRequested(string path)

    onOpened: {
        searchRootField.text = appBridge.current_path
        queryField.forceActiveFocus()
    }

    function runSearch() {
        var filters = ["all", "folders", "documents", "images", "videos"]
        var tf = filters[typeCombo.currentIndex] || "all"
        appBridge.search_files(searchRootField.text, queryField.text, contentCb.checked, tf)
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
                placeholderText: qsTr("Search filename or inside text/code files...")
                onAccepted: dlg.runSearch()
            }

            ComboBox {
                id: typeCombo
                model: [qsTr("All Types"), qsTr("Folders"), qsTr("Documents"), qsTr("Images"), qsTr("Videos")]
            }

            Button {
                text: qsTr("Search")
                highlighted: true
                onClicked: dlg.runSearch()
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 10

            Label { text: qsTr("In folder:") }
            TextField {
                id: searchRootField
                Layout.fillWidth: true
                text: appBridge.current_path
            }
            CheckBox {
                id: contentCb
                text: qsTr("Search inside file text")
                checked: true
            }
        }

        Label {
            text: qsTr("Found %1 matching item(s)").arg(appBridge.search_count)
            font.pixelSize: 12
            color: theme ? theme.textSecondaryColor : "#888888"
        }

        ListView {
            id: hitList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 5
            model: searchModel
            ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }

            delegate: Rectangle {
                width: hitList.width - 10
                height: 58
                radius: 6
                color: theme ? theme.sidebarColor : "#202227"
                border.color: theme ? theme.borderColor : "#353945"

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 8
                    spacing: 10

                    Image {
                        source: model.icon
                        width: 24
                        height: 24
                        sourceSize: Qt.size(24, 24)
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2
                        RowLayout {
                            spacing: 8
                            Label { text: model.name; font.bold: true; font.pixelSize: 13 }
                            Label { text: model.sizeText; font.pixelSize: 11; color: theme ? theme.textSecondaryColor : "#888888" }
                        }
                        Label {
                            text: model.parentDir + "  —  " + model.matchContext
                            font.pixelSize: 11
                            color: theme ? theme.textSecondaryColor : "#888888"
                            elide: Text.ElideMiddle
                            Layout.fillWidth: true
                        }
                    }

                    Button {
                        text: qsTr("Go to Folder")
                        onClicked: {
                            appBridge.navigate_to(model.isDir ? model.path : model.parentDir)
                            dlg.accept()
                        }
                    }

                    Button {
                        visible: !model.isDir
                        text: qsTr("Open Studio")
                        onClicked: {
                            dlg.openInStudioRequested(model.path)
                            dlg.accept()
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Item { Layout.fillWidth: true }
            Button { text: qsTr("Close"); onClicked: dlg.close() }
        }
    }
}
