import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("Batch Rename (Dolphin Multi-Rename)")
    modal: true
    width: 560
    height: 420
    anchors.centerIn: parent

    property var selectedPaths: []
    property string resultText: ""

    onOpened: {
        resultText = ""
        findField.text = ""
        replaceField.text = ""
        prefixField.text = ""
        startSpin.value = 1
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        Label {
            text: qsTr("Renaming %1 selected item(s)").arg(dlg.selectedPaths.length)
            font.bold: true
        }

        GridLayout {
            columns: 2
            columnSpacing: 12
            rowSpacing: 8
            Layout.fillWidth: true

            Label { text: qsTr("Find in name:") }
            TextField { id: findField; Layout.fillWidth: true; placeholderText: qsTr("Optional substring to replace") }

            Label { text: qsTr("Replace with:") }
            TextField { id: replaceField; Layout.fillWidth: true; placeholderText: qsTr("Replacement text") }

            Label { text: qsTr("Prefix + Counter:") }
            TextField { id: prefixField; Layout.fillWidth: true; placeholderText: qsTr("e.g. photo -> photo_001_name") }

            Label { text: qsTr("Start counter at:") }
            SpinBox { id: startSpin; from: 0; to: 9999; value: 1 }
        }

        Label {
            text: qsTr("Selected items:")
            font.pixelSize: 12
            font.bold: true
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            model: dlg.selectedPaths
            delegate: Label {
                text: "• " + modelData
                font.pixelSize: 11
                wrapMode: Text.WrapAnywhere
                width: ListView.view.width
            }
        }

        Label {
            visible: dlg.resultText.length > 0
            text: dlg.resultText
            font.bold: true
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }

        RowLayout {
            Layout.fillWidth: true
            Item { Layout.fillWidth: true }
            Button { text: qsTr("Cancel"); onClicked: dlg.reject() }
            Button {
                text: qsTr("Apply Batch Rename")
                highlighted: true
                enabled: dlg.selectedPaths.length > 0
                onClicked: {
                    var entries = []
                    for (var i = 0; i < dlg.selectedPaths.length; i++) {
                        var p = dlg.selectedPaths[i]
                        var parts = p.split("/")
                        entries.push({ path: p, name: parts[parts.length - 1] || p })
                    }
                    dlg.resultText = appBridge.batch_rename(
                        JSON.stringify(entries),
                        findField.text,
                        replaceField.text,
                        prefixField.text,
                        startSpin.value
                    )
                    dlg.accept()
                }
            }
        }
    }
}
