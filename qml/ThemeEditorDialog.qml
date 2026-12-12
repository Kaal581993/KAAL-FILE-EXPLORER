import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("KDE Themes, Color Scheme & Folder Color Editor")
    modal: true
    width: 780
    height: 580
    anchors.centerIn: parent

    property var theme
    property var presetsList: []
    signal openDownloadStoreRequested()

    onOpened: loadEditor()

    function loadEditor() {
        try {
            presetsList = JSON.parse(appBridge.list_kde_themes_json())
        } catch (e) {
            presetsList = []
        }
        bgField.text = appBridge.custom_bg_color
        surfField.text = appBridge.custom_surface_color
        sideField.text = appBridge.custom_sidebar_color
        accField.text = appBridge.custom_accent_color
        txtField.text = appBridge.custom_text_color
        fldField.text = appBridge.custom_folder_color
    }

    function applyCustom() {
        appBridge.set_preferences_json(JSON.stringify({
            custom_theme_enabled: true,
            selected_kde_scheme: "Custom",
            custom_bg_color: bgField.text.trim(),
            custom_surface_color: surfField.text.trim(),
            custom_sidebar_color: sideField.text.trim(),
            custom_accent_color: accField.text.trim(),
            custom_text_color: txtField.text.trim(),
            custom_folder_color: fldField.text.trim()
        }))
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12

            // Left: KDE Color Schemes & Built-in Presets
            ColumnLayout {
                Layout.preferredWidth: 300
                Layout.fillHeight: true
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    Label {
                        text: qsTr("KDE & KaaL Themes")
                        font.bold: true
                        Layout.fillWidth: true
                    }
                    Button {
                        text: qsTr("Get More...")
                        onClicked: dlg.openDownloadStoreRequested()
                    }
                }

                Frame {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    padding: 4
                    ListView {
                        anchors.fill: parent
                        clip: true
                        spacing: 4
                        model: dlg.presetsList
                        ScrollBar.vertical: ScrollBar { width: 8; policy: ScrollBar.AsNeeded }
                        delegate: Rectangle {
                            width: ListView.view.width - 8
                            height: 46
                            radius: 6
                            color: (appBridge.custom_theme_enabled && appBridge.selected_kde_scheme === modelData.name)
                                ? (theme ? Qt.rgba(theme.primaryColor.r, theme.primaryColor.g, theme.primaryColor.b, 0.25) : "#20404a")
                                : (theme ? theme.sidebarColor : "#1e2027")
                            border.color: theme ? theme.borderColor : "#353945"

                            RowLayout {
                                anchors.fill: parent
                                anchors.margins: 8
                                spacing: 8

                                Rectangle {
                                    width: 24
                                    height: 24
                                    radius: 4
                                    color: modelData.bg_color
                                    border.color: modelData.accent_color
                                    border.width: 2
                                    Rectangle {
                                        anchors.centerIn: parent
                                        width: 10
                                        height: 10
                                        radius: 5
                                        color: modelData.accent_color
                                    }
                                }

                                ColumnLayout {
                                    Layout.fillWidth: true
                                    spacing: 1
                                    Label {
                                        text: modelData.name
                                        font.bold: true
                                        font.pixelSize: 12
                                        elide: Text.ElideRight
                                        Layout.fillWidth: true
                                    }
                                    Label {
                                        text: modelData.source
                                        font.pixelSize: 10
                                        color: theme ? theme.textSecondaryColor : "#888888"
                                    }
                                }
                            }

                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    appBridge.apply_kde_theme(modelData.id)
                                    dlg.loadEditor()
                                }
                            }
                        }
                    }
                }

                Button {
                    Layout.fillWidth: true
                    text: qsTr("Reset to Adaptive System Theme")
                    onClicked: {
                        appBridge.apply_kde_theme("system")
                        dlg.loadEditor()
                    }
                }
            }

            // Right: Live Color & Folder Theme Editor
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 10

                GroupBox {
                    title: qsTr("Custom Theme & Folder Color Editor")
                    Layout.fillWidth: true

                    GridLayout {
                        columns: 3
                        columnSpacing: 10
                        rowSpacing: 8
                        anchors.fill: parent

                        Label { text: qsTr("Window Background:") }
                        TextField { id: bgField; Layout.fillWidth: true }
                        Rectangle { width: 28; height: 24; radius: 4; color: bgField.text; border.color: "#777777" }

                        Label { text: qsTr("File View Surface:") }
                        TextField { id: surfField; Layout.fillWidth: true }
                        Rectangle { width: 28; height: 24; radius: 4; color: surfField.text; border.color: "#777777" }

                        Label { text: qsTr("Sidebar / Toolbars:") }
                        TextField { id: sideField; Layout.fillWidth: true }
                        Rectangle { width: 28; height: 24; radius: 4; color: sideField.text; border.color: "#777777" }

                        Label { text: qsTr("Accent & Ratings:") }
                        TextField { id: accField; Layout.fillWidth: true }
                        Rectangle { width: 28; height: 24; radius: 4; color: accField.text; border.color: "#777777" }

                        Label { text: qsTr("Primary Text:") }
                        TextField { id: txtField; Layout.fillWidth: true }
                        Rectangle { width: 28; height: 24; radius: 4; color: txtField.text; border.color: "#777777" }

                        Label { text: qsTr("Default Folder Tint:") }
                        TextField { id: fldField; Layout.fillWidth: true }
                        Rectangle { width: 28; height: 24; radius: 4; color: fldField.text; border.color: "#777777" }
                    }
                }

                // Quick Folder Tint Swatches
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Label { text: qsTr("Folder Swatches:"); font.pixelSize: 12 }
                    Repeater {
                        model: ["#0e8a7d", "#3daee9", "#10b981", "#f59e0b", "#f97316", "#ef4444", "#a855f7", "#ec4899", "#64748b"]
                        delegate: Rectangle {
                            width: 24
                            height: 24
                            radius: 12
                            color: modelData
                            border.color: fldField.text.toLowerCase() === modelData ? "#ffffff" : "transparent"
                            border.width: 2
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: fldField.text = modelData
                            }
                        }
                    }
                }

                // Live Preview Card
                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: 8
                    color: surfField.text
                    border.color: accField.text

                    ColumnLayout {
                        anchors.centerIn: parent
                        spacing: 4
                        Rectangle {
                            width: 64
                            height: 50
                            radius: 6
                            color: fldField.text
                            Layout.alignment: Qt.AlignHCenter
                            Label {
                                anchors.centerIn: parent
                                text: "📁"
                                font.pixelSize: 28
                            }
                        }
                        Label {
                            text: qsTr("Projects Folder")
                            font.bold: true
                            color: txtField.text
                            Layout.alignment: Qt.AlignHCenter
                        }
                        Label {
                            text: "12 items • 01/11/25 19:29\n★★★★★"
                            horizontalAlignment: Text.AlignHCenter
                            font.pixelSize: 11
                            color: accField.text
                            Layout.alignment: Qt.AlignHCenter
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            Item { Layout.fillWidth: true }
            Button {
                text: qsTr("Apply Custom Colors")
                highlighted: true
                onClicked: dlg.applyCustom()
            }
            Button {
                text: qsTr("Done")
                onClicked: {
                    dlg.applyCustom()
                    dlg.accept()
                }
            }
            Button {
                text: qsTr("Cancel")
                onClicked: dlg.reject()
            }
        }
    }
}
