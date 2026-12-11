import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import QtQuick.Pdf
import QtMultimedia

Window {
    id: studio
    width: 1140
    height: 760
    minimumWidth: 860
    minimumHeight: 560
    title: (fileTitle.length > 0 ? fileTitle + " — " : "") + qsTr("KaaL All-in-One Studio")
    color: theme ? theme.backgroundColor : "#1c1e24"

    property var theme
    property string filePath: ""
    property string fileTitle: ""
    property string studioKind: "text" // text | markdown | spreadsheet | document | presentation | epub | pdf | image | video
    property string metaText: ""
    property string statusBanner: ""
    property bool showMarkdownPreview: true
    property bool epubEditMode: false
    property bool pdfShowText: false
    property bool updatingUi: false

    // Document / Text state
    property string editorText: ""
    property string htmlPreview: ""

    // Spreadsheet state
    property var sheetsData: []
    property int currentSheetIndex: 0

    // Presentation state
    property var slidesData: []
    property int currentSlideIndex: 0

    // EPUB state
    property var chaptersData: []
    property int currentChapterIndex: 0

    // Image Studio (Krita-like) state
    property string brushTool: "brush" // pan | brush | highlighter | eraser | line | rect | circle
    property color brushColor: "#38bdf8"
    property int brushSize: 6
    property real brushOpacity: 1.0
    property int imgBrightness: 0
    property real imgContrast: 0.0
    property real imgBlur: 0.0
    property int imgRotate: 0
    property bool imgFlipH: false
    property bool imgFlipV: false
    property bool imgGrayscale: false
    property bool imgInvert: false
    property real imgZoom: 1.0
    property bool imgShowGrid: false
    property var strokeHistory: []

    // Video Studio state
    property real trimStartSec: 0.0
    property real trimEndSec: 0.0
    property bool videoMute: false
    property int videoRotate: 0
    property string videoPreviewFrame: ""
    property var videoStrip: []
    property bool videoUseNativeSink: false

    function openFile(path) {
        if (!path || path.length === 0) return
        filePath = path
        statusBanner = ""
        resetImageTools()
        resetVideoTools()

        var rawJson = appBridge.open_studio(path)
        if (!rawJson) return
        try {
            var data = JSON.parse(rawJson)
            studioKind = data.kind || "text"
            fileTitle = data.title || path
            metaText = data.meta || ""
            if (data.error && data.error.length > 0) {
                statusBanner = data.error
            }
            editorText = data.text_content || ""
            htmlPreview = data.html_preview || ""
            sheetsData = data.sheets || []
            currentSheetIndex = 0
            slidesData = data.slides || []
            currentSlideIndex = 0
            chaptersData = data.chapters || []
            currentChapterIndex = 0

            var fileUrl = (path.startsWith("/") ? "file://" : "file:///") + path.replace(/\\/g, "/")
            if (studioKind === "pdf") {
                pdfDoc.source = fileUrl
            } else if (studioKind === "video") {
                mediaPlayer.source = fileUrl
                videoPreviewFrame = appBridge.preview_video_frame(path, 0.5)
                try {
                    videoStrip = JSON.parse(appBridge.preview_video_strip(path, 3.0))
                } catch (err) {
                    videoStrip = []
                }
                mediaPlayer.play()
            } else {
                mediaPlayer.stop()
            }
            syncActiveSlide()
            syncActiveChapter()
        } catch (e) {
            statusBanner = "Parse error: " + e
        }

        show()
        raise()
        requestActivate()
    }

    function resetImageTools() {
        imgBrightness = 0
        imgContrast = 0.0
        imgBlur = 0.0
        imgRotate = 0
        imgFlipH = false
        imgFlipV = false
        imgGrayscale = false
        imgInvert = false
        imgZoom = 1.0
        strokeHistory = []
        if (paintCanvas && paintCanvas.available) {
            var ctx = paintCanvas.getContext("2d")
            if (ctx) {
                ctx.clearRect(0, 0, paintCanvas.width, paintCanvas.height)
                paintCanvas.requestPaint()
            }
        }
    }

    function resetVideoTools() {
        trimStartSec = 0.0
        trimEndSec = 0.0
        videoMute = false
        videoRotate = 0
    }

    function syncActiveSlide() {
        if (slidesData.length > 0 && currentSlideIndex >= 0 && currentSlideIndex < slidesData.length) {
            updatingUi = true
            slideTitleField.text = slidesData[currentSlideIndex].title || ""
            slideBodyArea.text = slidesData[currentSlideIndex].body || ""
            updatingUi = false
        }
    }

    function commitActiveSlide() {
        if (updatingUi) return
        if (slidesData.length > 0 && currentSlideIndex >= 0 && currentSlideIndex < slidesData.length) {
            var copy = slidesData.slice()
            copy[currentSlideIndex].title = slideTitleField.text
            copy[currentSlideIndex].body = slideBodyArea.text
            slidesData = copy
        }
    }

    function syncActiveChapter() {
        if (chaptersData.length > 0 && currentChapterIndex >= 0 && currentChapterIndex < chaptersData.length) {
            updatingUi = true
            epubEditorArea.text = chaptersData[currentChapterIndex].text || ""
            updatingUi = false
        }
    }

    function commitActiveChapter() {
        if (updatingUi) return
        if (chaptersData.length > 0 && currentChapterIndex >= 0 && currentChapterIndex < chaptersData.length) {
            var copy = chaptersData.slice()
            copy[currentChapterIndex].text = epubEditorArea.text
            chaptersData = copy
        }
    }

    function saveCurrent() {
        if (studioKind === "image") {
            var ov = appBridge.temp_overlay_path()
            paintCanvas.save(ov)
            var req = JSON.stringify({
                src_path: filePath,
                dest_path: filePath,
                overlay_png: ov,
                brightness: imgBrightness,
                contrast: imgContrast,
                blur_sigma: imgBlur,
                rotate_deg: imgRotate,
                flip_h: imgFlipH,
                flip_v: imgFlipV,
                grayscale: imgGrayscale,
                invert: imgInvert
            })
            statusBanner = appBridge.save_image_edit(req)
            // Reload image clean after composite
            resetImageTools()
            previewImage.source = ""
            previewImage.source = "file://" + filePath
            return
        }

        if (studioKind === "video") {
            exportVideo(false)
            return
        }

        if (studioKind === "pdf") {
            statusBanner = qsTr("PDF opened natively. Use 'Export Copy' or text extraction.")
            return
        }

        if (studioKind === "presentation") commitActiveSlide()
        if (studioKind === "epub") commitActiveChapter()

        var payload = JSON.stringify({
            kind: studioKind,
            title: fileTitle,
            path: filePath,
            text_content: (studioKind === "text" || studioKind === "markdown") ? codeEditor.text : (studioKind === "document" ? docEditor.text : editorText),
            html_preview: htmlPreview,
            sheets: sheetsData,
            slides: slidesData,
            chapters: chaptersData,
            meta: metaText,
            error: ""
        })
        statusBanner = appBridge.save_studio(filePath, payload)
    }

    function exportVideo(snapshotOnly) {
        var outPath = filePath
        if (snapshotOnly) {
            outPath = filePath + ".snapshot.png"
        } else {
            var dot = filePath.lastIndexOf(".")
            var base = dot > 0 ? filePath.substring(0, dot) : filePath
            var ext = dot > 0 ? filePath.substring(dot) : ".mp4"
            outPath = base + "_edited" + ext
        }
        var req = JSON.stringify({
            src_path: filePath,
            dest_path: outPath,
            start_sec: trimStartSec,
            end_sec: trimEndSec,
            mute: videoMute,
            rotate_deg: videoRotate,
            snapshot_only: snapshotOnly
        })
        statusBanner = appBridge.save_video_edit(req)
    }

    function formatMs(ms) {
        var total = Math.floor((ms || 0) / 1000)
        var m = Math.floor(total / 60)
        var s = total % 60
        return (m < 10 ? "0" : "") + m + ":" + (s < 10 ? "0" : "") + s
    }

    onClosing: mediaPlayer.stop()

    FileDialog {
        id: openAnyDialog
        title: qsTr("Open File in Studio")
        currentFolder: "file://" + appBridge.current_path
        onAccepted: {
            var s = selectedFile.toString()
            if (s.indexOf("file://") === 0) s = s.substring(7)
            studio.openFile(s)
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // Top Studio Header Toolbar
        Rectangle {
            Layout.fillWidth: true
            height: 48
            color: theme ? theme.sidebarColor : "#1e2027"

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 12
                spacing: 8

                Image {
                    source: "qrc:/icons/studio.svg"
                    width: 22
                    height: 22
                    sourceSize: Qt.size(22, 22)
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0
                    Label {
                        text: fileTitle.length > 0 ? fileTitle : qsTr("All-in-One Studio")
                        font.bold: true
                        font.pixelSize: 13
                        color: theme ? theme.textPrimaryColor : "#eff1f5"
                        elide: Text.ElideRight
                    }
                    Label {
                        text: studioKind.toUpperCase() + (metaText.length > 0 ? "  •  " + metaText : "")
                        font.pixelSize: 11
                        color: theme ? theme.textSecondaryColor : "#9aa3b2"
                    }
                }

                Button {
                    text: qsTr("Open File...")
                    onClicked: openAnyDialog.open()
                }

                Button {
                    visible: studioKind === "markdown"
                    text: showMarkdownPreview ? qsTr("Hide Preview") : qsTr("Live Preview")
                    checkable: true
                    checked: showMarkdownPreview
                    onClicked: showMarkdownPreview = !showMarkdownPreview
                }

                Button {
                    visible: studioKind === "pdf"
                    text: pdfShowText ? qsTr("PDF Page View") : qsTr("Extracted Text")
                    onClicked: pdfShowText = !pdfShowText
                }

                Button {
                    visible: studioKind !== "pdf" && studioKind !== "video"
                    text: qsTr("Save Changes")
                    highlighted: true
                    onClicked: studio.saveCurrent()
                }

                Button {
                    visible: studioKind === "video"
                    text: qsTr("Export Video")
                    highlighted: true
                    onClicked: studio.exportVideo(false)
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

        // Status Feedback Banner
        Rectangle {
            Layout.fillWidth: true
            height: statusBanner.length > 0 ? 30 : 0
            visible: statusBanner.length > 0
            color: theme ? theme.hoverColor : "#2b303c"
            Label {
                anchors.centerIn: parent
                text: statusBanner
                font.pixelSize: 12
                font.bold: true
                color: theme ? theme.primaryColor : "#38bdf8"
            }
        }

        // Main Studio Content Switcher
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            // =================================================================
            // 1. TXT / CODE / MARKDOWN EDITOR + LIVE SPLIT PREVIEW
            // =================================================================
            SplitView {
                anchors.fill: parent
                visible: studioKind === "text" || studioKind === "markdown"

                ScrollView {
                    SplitView.fillWidth: true
                    SplitView.fillHeight: true
                    TextArea {
                        id: codeEditor
                        text: studio.editorText
                        font.family: "monospace"
                        font.pixelSize: 13
                        selectByMouse: true
                        wrapMode: TextEdit.Wrap
                        onTextChanged: {
                            if (studioKind === "markdown" && showMarkdownPreview) {
                                studio.htmlPreview = appBridge.render_markdown(text)
                            }
                        }
                    }
                }

                ScrollView {
                    visible: studioKind === "markdown" && showMarkdownPreview
                    SplitView.preferredWidth: studio.width * 0.45
                    SplitView.fillHeight: true
                    TextArea {
                        readOnly: true
                        textFormat: TextEdit.RichText
                        text: studio.htmlPreview
                        wrapMode: TextEdit.Wrap
                    }
                }
            }

            // =================================================================
            // 2. DOCUMENT VIEWER & EDITOR (DOCX / DOC / ODT / RTF)
            // =================================================================
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 8
                visible: studioKind === "document"

                RowLayout {
                    Layout.fillWidth: true
                    Label {
                        text: qsTr("Document Editor (DOCX / DOC / ODT / RTF) — Edit paragraphs directly and click Save Changes")
                        font.pixelSize: 12
                        color: theme ? theme.textSecondaryColor : "#9aa3b2"
                        Layout.fillWidth: true
                    }
                    Button {
                        text: qsTr("Insert Heading")
                        onClicked: docEditor.insert(docEditor.cursorPosition, "\nSECTION TITLE\n")
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: 8
                    color: theme ? theme.surfaceColor : "#ffffff"
                    border.color: theme ? theme.borderColor : "#353945"

                    ScrollView {
                        anchors.fill: parent
                        anchors.margins: 12
                        TextArea {
                            id: docEditor
                            text: studio.editorText
                            font.pixelSize: 14
                            wrapMode: TextEdit.Wrap
                            selectByMouse: true
                        }
                    }
                }
            }

            // =================================================================
            // 3. SPREADSHEET VIEWER & EDITOR (XLSX / XLS / ODS / CSV / TSV)
            // =================================================================
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 10
                spacing: 8
                visible: studioKind === "spreadsheet"

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6

                    Repeater {
                        model: studio.sheetsData
                        Button {
                            text: modelData.name || ("Sheet " + (index + 1))
                            highlighted: index === studio.currentSheetIndex
                            onClicked: studio.currentSheetIndex = index
                        }
                    }

                    Item { Layout.fillWidth: true }

                    Button {
                        text: qsTr("+ Row")
                        onClicked: {
                            if (studio.sheetsData.length === 0) return
                            var copy = JSON.parse(JSON.stringify(studio.sheetsData))
                            var sh = copy[studio.currentSheetIndex]
                            var cols = (sh.rows.length > 0 && sh.rows[0].length > 0) ? sh.rows[0].length : 5
                            var emptyRow = []
                            for (var c = 0; c < cols; c++) emptyRow.push("")
                            sh.rows.push(emptyRow)
                            studio.sheetsData = copy
                        }
                    }
                    Button {
                        text: qsTr("+ Column")
                        onClicked: {
                            if (studio.sheetsData.length === 0) return
                            var copy = JSON.parse(JSON.stringify(studio.sheetsData))
                            var sh = copy[studio.currentSheetIndex]
                            for (var r = 0; r < sh.rows.length; r++) {
                                sh.rows[r].push("")
                            }
                            studio.sheetsData = copy
                        }
                    }
                }

                Flickable {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    contentWidth: sheetColumn.implicitWidth
                    contentHeight: sheetColumn.implicitHeight
                    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                    ScrollBar.horizontal: ScrollBar { policy: ScrollBar.AsNeeded }

                    Column {
                        id: sheetColumn
                        spacing: 2

                        Repeater {
                            model: (studio.sheetsData.length > 0 && studio.sheetsData[studio.currentSheetIndex])
                                ? studio.sheetsData[studio.currentSheetIndex].rows
                                : []

                            Row {
                                id: sheetRow
                                spacing: 2
                                property int rowIndex: index

                                Label {
                                    width: 38
                                    height: 30
                                    text: "" + (sheetRow.rowIndex + 1)
                                    horizontalAlignment: Text.AlignHCenter
                                    verticalAlignment: Text.AlignVCenter
                                    font.pixelSize: 11
                                    color: theme ? theme.textSecondaryColor : "#888888"
                                }

                                Repeater {
                                    model: modelData
                                    TextField {
                                        width: 175
                                        height: 30
                                        font.pixelSize: 12
                                        text: modelData
                                        selectByMouse: true
                                        onEditingFinished: {
                                            var copy = JSON.parse(JSON.stringify(studio.sheetsData))
                                            copy[studio.currentSheetIndex].rows[sheetRow.rowIndex][index] = text
                                            studio.sheetsData = copy
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // =================================================================
            // 4. PRESENTATION DECK VIEWER & EDITOR (PPTX / PPT / ODP)
            // =================================================================
            RowLayout {
                anchors.fill: parent
                anchors.margins: 10
                spacing: 10
                visible: studioKind === "presentation"

                // Slide list sidebar
                ColumnLayout {
                    Layout.preferredWidth: 220
                    Layout.fillHeight: true
                    spacing: 6

                    RowLayout {
                        Layout.fillWidth: true
                        Label { text: qsTr("Slides"); font.bold: true; Layout.fillWidth: true }
                        Button {
                            text: "+ Slide"
                            onClicked: {
                                studio.commitActiveSlide()
                                var copy = studio.slidesData.slice()
                                copy.push({ index: copy.length + 1, title: "New Slide " + (copy.length + 1), body: "" })
                                studio.slidesData = copy
                                studio.currentSlideIndex = copy.length - 1
                                studio.syncActiveSlide()
                            }
                        }
                    }

                    ListView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true
                        spacing: 6
                        model: studio.slidesData
                        delegate: Rectangle {
                            width: ListView.view.width
                            height: 60
                            radius: 6
                            color: index === studio.currentSlideIndex ? (theme ? theme.hoverColor : "#2f333f") : (theme ? theme.sidebarColor : "#1e2027")
                            border.color: index === studio.currentSlideIndex ? (theme ? theme.primaryColor : "#3daee9") : (theme ? theme.borderColor : "#353945")

                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: 8
                                spacing: 2
                                Label { text: qsTr("Slide ") + (index + 1); font.pixelSize: 10; color: theme ? theme.primaryColor : "#3daee9" }
                                Label { text: modelData.title || qsTr("Untitled"); font.bold: true; font.pixelSize: 12; elide: Text.ElideRight; Layout.fillWidth: true }
                            }
                            MouseArea {
                                anchors.fill: parent
                                onClicked: {
                                    studio.commitActiveSlide()
                                    studio.currentSlideIndex = index
                                    studio.syncActiveSlide()
                                }
                            }
                        }
                    }
                }

                // Active slide stage & editor
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 10

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 230
                        radius: 10
                        color: "#111827"
                        border.color: theme ? theme.primaryColor : "#3daee9"

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 24
                            spacing: 12
                            Label {
                                text: slideTitleField.text
                                font.pixelSize: 22
                                font.bold: true
                                color: "#f8fafc"
                                wrapMode: Text.Wrap
                                Layout.fillWidth: true
                            }
                            Label {
                                text: slideBodyArea.text
                                font.pixelSize: 14
                                color: "#cbd5e1"
                                wrapMode: Text.Wrap
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                            }
                        }
                    }

                    Label { text: qsTr("Slide Title:"); font.bold: true; font.pixelSize: 12 }
                    TextField { id: slideTitleField; Layout.fillWidth: true; onTextChanged: studio.commitActiveSlide() }
                    Label { text: qsTr("Slide Content / Notes:"); font.bold: true; font.pixelSize: 12 }
                    ScrollView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        TextArea {
                            id: slideBodyArea
                            wrapMode: TextEdit.Wrap
                            selectByMouse: true
                            onTextChanged: studio.commitActiveSlide()
                        }
                    }
                }
            }

            // =================================================================
            // 5. EPUB READER & CHAPTER EDITOR
            // =================================================================
            RowLayout {
                anchors.fill: parent
                anchors.margins: 10
                spacing: 10
                visible: studioKind === "epub"

                ListView {
                    Layout.preferredWidth: 276
                    Layout.fillHeight: true
                    clip: true
                    spacing: 4
                    model: studio.chaptersData
                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 44
                        radius: 6
                        color: index === studio.currentChapterIndex ? (theme ? theme.hoverColor : "#2f333f") : (theme ? theme.sidebarColor : "#1e2027")
                        border.color: index === studio.currentChapterIndex ? (theme ? theme.primaryColor : "#3daee9") : "transparent"
                        Label {
                            anchors.fill: parent
                            anchors.margins: 8
                            verticalAlignment: Text.AlignVCenter
                            text: (index + 1) + ". " + (modelData.title || "Chapter")
                            elide: Text.ElideRight
                            font.pixelSize: 12
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                studio.commitActiveChapter()
                                studio.currentChapterIndex = index
                                studio.syncActiveChapter()
                            }
                        }
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 8

                    RowLayout {
                        Layout.fillWidth: true
                        Label {
                            text: (studio.chaptersData[studio.currentChapterIndex] ? studio.chaptersData[studio.currentChapterIndex].title : "")
                            font.bold: true
                            font.pixelSize: 15
                            Layout.fillWidth: true
                        }
                        Button {
                            text: studio.epubEditMode ? qsTr("Reader Mode") : qsTr("Edit Chapter Text")
                            onClicked: studio.epubEditMode = !studio.epubEditMode
                        }
                    }

                    ScrollView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        TextArea {
                            id: epubEditorArea
                            readOnly: !studio.epubEditMode
                            wrapMode: TextEdit.Wrap
                            font.pixelSize: 14
                            selectByMouse: true
                            onTextChanged: studio.commitActiveChapter()
                        }
                    }
                }
            }

            // =================================================================
            // 6. PDF VIEWER (Native QtQuick.Pdf + Extracted Text)
            // =================================================================
            Item {
                anchors.fill: parent
                visible: studioKind === "pdf"

                PdfDocument {
                    id: pdfDoc
                }

                PdfMultiPageView {
                    anchors.fill: parent
                    visible: !studio.pdfShowText
                    document: pdfDoc
                }

                ScrollView {
                    anchors.fill: parent
                    anchors.margins: 12
                    visible: studio.pdfShowText
                    TextArea {
                        readOnly: true
                        text: studio.editorText.length > 0 ? studio.editorText : qsTr("No selectable text extracted (or pdftotext unavailable).")
                        wrapMode: TextEdit.Wrap
                        font.pixelSize: 13
                        selectByMouse: true
                    }
                }
            }

            // =================================================================
            // 7. KRITA-STYLE IMAGE VIEWER & LAYERED BRUSH EDITOR
            // =================================================================
            RowLayout {
                anchors.fill: parent
                spacing: 0
                visible: studioKind === "image"

                // Left Krita-style Tool Palette
                Rectangle {
                    Layout.preferredWidth: 278
                    Layout.fillHeight: true
                    color: theme ? theme.sidebarColor : "#1e2027"

                    ScrollView {
                        anchors.fill: parent
                        anchors.margins: 10

                        ColumnLayout {
                            width: 250
                            spacing: 8

                            Label { text: qsTr("BRUSH & DRAWING TOOLS"); font.pixelSize: 10; font.bold: true; color: theme ? theme.primaryColor : "#38bdf8" }

                            GridLayout {
                                columns: 2
                                columnSpacing: 6
                                rowSpacing: 6
                                Layout.fillWidth: true

                                Button { text: qsTr("View/Pan"); highlighted: studio.brushTool === "pan"; onClicked: studio.brushTool = "pan"; Layout.fillWidth: true }
                                Button { text: qsTr("Brush"); highlighted: studio.brushTool === "brush"; onClicked: studio.brushTool = "brush"; Layout.fillWidth: true }
                                Button { text: qsTr("Highlight"); highlighted: studio.brushTool === "highlighter"; onClicked: studio.brushTool = "highlighter"; Layout.fillWidth: true }
                                Button { text: qsTr("Eraser"); highlighted: studio.brushTool === "eraser"; onClicked: studio.brushTool = "eraser"; Layout.fillWidth: true }
                                Button { text: qsTr("Line"); highlighted: studio.brushTool === "line"; onClicked: studio.brushTool = "line"; Layout.fillWidth: true }
                                Button { text: qsTr("Rectangle"); highlighted: studio.brushTool === "rect"; onClicked: studio.brushTool = "rect"; Layout.fillWidth: true }
                                Button { text: qsTr("Circle"); highlighted: studio.brushTool === "circle"; onClicked: studio.brushTool = "circle"; Layout.fillWidth: true }
                                Button {
                                    text: qsTr("Clear Paint")
                                    onClicked: {
                                        var ctx = paintCanvas.getContext("2d")
                                        ctx.clearRect(0, 0, paintCanvas.width, paintCanvas.height)
                                        paintCanvas.requestPaint()
                                    }
                                    Layout.fillWidth: true
                                }
                            }

                            Label { text: qsTr("Color Swatches"); font.pixelSize: 11; font.bold: true }
                            Flow {
                                Layout.fillWidth: true
                                spacing: 6
                                Repeater {
                                    model: ["#38bdf8", "#ef4444", "#22c55e", "#f59e0b", "#a855f7", "#ffffff", "#000000", "#ec4899"]
                                    Rectangle {
                                        width: 22; height: 22; radius: 11
                                        color: modelData
                                        border.width: studio.brushColor == modelData ? 3 : 1
                                        border.color: studio.brushColor == modelData ? "#3daee9" : "#64748b"
                                        MouseArea { anchors.fill: parent; onClicked: studio.brushColor = modelData }
                                    }
                                }
                            }

                            Label { text: qsTr("Brush Size: %1 px").arg(studio.brushSize); font.pixelSize: 11 }
                            Slider { from: 1; to: 48; stepSize: 1; value: studio.brushSize; onMoved: studio.brushSize = value; Layout.fillWidth: true }

                            Label { text: qsTr("TRANSFORM & FILTERS"); font.pixelSize: 10; font.bold: true; color: theme ? theme.primaryColor : "#38bdf8"; Layout.topMargin: 6 }

                            RowLayout {
                                Layout.fillWidth: true
                                Button { text: qsTr("Rot 90°"); onClicked: studio.imgRotate = (studio.imgRotate + 90) % 360; Layout.fillWidth: true }
                                Button { text: qsTr("Flip H"); highlighted: studio.imgFlipH; onClicked: studio.imgFlipH = !studio.imgFlipH; Layout.fillWidth: true }
                                Button { text: qsTr("Flip V"); highlighted: studio.imgFlipV; onClicked: studio.imgFlipV = !studio.imgFlipV; Layout.fillWidth: true }
                            }

                            CheckBox { text: qsTr("Grayscale"); checked: studio.imgGrayscale; onToggled: studio.imgGrayscale = checked }
                            CheckBox { text: qsTr("Invert Colors"); checked: studio.imgInvert; onToggled: studio.imgInvert = checked }
                            CheckBox { text: qsTr("Pixel Grid Overlay"); checked: studio.imgShowGrid; onToggled: studio.imgShowGrid = checked }

                            Label { text: qsTr("Brightness: %1").arg(studio.imgBrightness); font.pixelSize: 11 }
                            Slider { from: -80; to: 80; stepSize: 5; value: studio.imgBrightness; onMoved: studio.imgBrightness = value; Layout.fillWidth: true }

                            Label { text: qsTr("Contrast: %1").arg(Math.round(studio.imgContrast)); font.pixelSize: 11 }
                            Slider { from: -50; to: 80; stepSize: 5; value: studio.imgContrast; onMoved: studio.imgContrast = value; Layout.fillWidth: true }

                            Label { text: qsTr("Blur Sigma: %1").arg(studio.imgBlur.toFixed(1)); font.pixelSize: 11 }
                            Slider { from: 0; to: 12; stepSize: 0.5; value: studio.imgBlur; onMoved: studio.imgBlur = value; Layout.fillWidth: true }

                            RowLayout {
                                Layout.fillWidth: true
                                Button { text: qsTr("Zoom -"); onClicked: studio.imgZoom = Math.max(0.25, studio.imgZoom - 0.25); Layout.fillWidth: true }
                                Button { text: qsTr("100%"); onClicked: studio.imgZoom = 1.0; Layout.fillWidth: true }
                                Button { text: qsTr("Zoom +"); onClicked: studio.imgZoom = Math.min(4.0, studio.imgZoom + 0.25); Layout.fillWidth: true }
                            }
                        }
                    }
                }

                // Image Artboard + Paint Canvas
                Flickable {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    contentWidth: Math.max(width, artboard.width * studio.imgZoom)
                    contentHeight: Math.max(height, artboard.height * studio.imgZoom)
                    interactive: studio.brushTool === "pan"

                    Item {
                        id: artboard
                        anchors.centerIn: parent
                        width: Math.max(420, previewImage.implicitWidth > 0 ? Math.min(820, previewImage.implicitWidth) : 640)
                        height: Math.max(300, previewImage.implicitHeight > 0 ? Math.min(580, previewImage.implicitHeight) : 440)
                        scale: studio.imgZoom
                        rotation: studio.imgRotate

                        Image {
                            id: previewImage
                            anchors.fill: parent
                            source: (studio.studioKind === "image" && studio.filePath.length > 0) ? ("file://" + studio.filePath) : ""
                            fillMode: Image.PreserveAspectFit
                            mirror: studio.imgFlipH
                            mirrorVertically: studio.imgFlipV
                            opacity: Math.max(0.3, Math.min(1.0, 1.0 + studio.imgBrightness / 200.0))
                        }

                        // Subtle grid overlay when enabled
                        Canvas {
                            anchors.fill: parent
                            visible: studio.imgShowGrid
                            onPaint: {
                                var ctx = getContext("2d")
                                ctx.clearRect(0, 0, width, height)
                                ctx.strokeStyle = "rgba(255,255,255,0.18)"
                                ctx.lineWidth = 1
                                for (var x = 0; x < width; x += 32) {
                                    ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, height); ctx.stroke()
                                }
                                for (var y = 0; y < height; y += 32) {
                                    ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(width, y); ctx.stroke()
                                }
                            }
                        }

                        Canvas {
                            id: paintCanvas
                            anchors.fill: parent
                            property real lastX: 0
                            property real lastY: 0
                            property real startX: 0
                            property real startY: 0

                            MouseArea {
                                anchors.fill: parent
                                enabled: studio.brushTool !== "pan"
                                onPressed: function(mouse) {
                                    paintCanvas.lastX = mouse.x
                                    paintCanvas.lastY = mouse.y
                                    paintCanvas.startX = mouse.x
                                    paintCanvas.startY = mouse.y
                                }
                                onPositionChanged: function(mouse) {
                                    if (!pressed) return
                                    if (studio.brushTool === "brush" || studio.brushTool === "highlighter" || studio.brushTool === "eraser") {
                                        var ctx = paintCanvas.getContext("2d")
                                        if (studio.brushTool === "eraser") {
                                            ctx.globalCompositeOperation = "destination-out"
                                            ctx.strokeStyle = "rgba(0,0,0,1)"
                                        } else {
                                            ctx.globalCompositeOperation = "source-over"
                                            ctx.globalAlpha = studio.brushTool === "highlighter" ? 0.35 : studio.brushOpacity
                                            ctx.strokeStyle = studio.brushColor
                                        }
                                        ctx.lineWidth = studio.brushSize
                                        ctx.lineCap = "round"
                                        ctx.lineJoin = "round"
                                        ctx.beginPath()
                                        ctx.moveTo(paintCanvas.lastX, paintCanvas.lastY)
                                        ctx.lineTo(mouse.x, mouse.y)
                                        ctx.stroke()
                                        ctx.globalAlpha = 1.0
                                        ctx.globalCompositeOperation = "source-over"
                                        paintCanvas.lastX = mouse.x
                                        paintCanvas.lastY = mouse.y
                                        paintCanvas.requestPaint()
                                    }
                                }
                                onReleased: function(mouse) {
                                    var ctx = paintCanvas.getContext("2d")
                                    ctx.strokeStyle = studio.brushColor
                                    ctx.lineWidth = studio.brushSize
                                    ctx.lineCap = "round"
                                    if (studio.brushTool === "line") {
                                        ctx.beginPath()
                                        ctx.moveTo(paintCanvas.startX, paintCanvas.startY)
                                        ctx.lineTo(mouse.x, mouse.y)
                                        ctx.stroke()
                                        paintCanvas.requestPaint()
                                    } else if (studio.brushTool === "rect") {
                                        ctx.strokeRect(
                                            Math.min(paintCanvas.startX, mouse.x),
                                            Math.min(paintCanvas.startY, mouse.y),
                                            Math.abs(mouse.x - paintCanvas.startX),
                                            Math.abs(mouse.y - paintCanvas.startY)
                                        )
                                        paintCanvas.requestPaint()
                                    } else if (studio.brushTool === "circle") {
                                        var rx = Math.abs(mouse.x - paintCanvas.startX) / 2
                                        var ry = Math.abs(mouse.y - paintCanvas.startY) / 2
                                        var cx = Math.min(paintCanvas.startX, mouse.x) + rx
                                        var cy = Math.min(paintCanvas.startY, mouse.y) + ry
                                        var r = Math.max(rx, ry)
                                        ctx.beginPath()
                                        ctx.arc(cx, cy, r, 0, Math.PI * 2)
                                        ctx.stroke()
                                        paintCanvas.requestPaint()
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // =================================================================
            // 8. IN-BUILT VIDEO PLAYER & EDITOR (QtMultimedia + FFmpeg)
            // =================================================================
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 10
                visible: studioKind === "video"

                MediaPlayer {
                    id: mediaPlayer
                    loops: MediaPlayer.Infinite
                    onErrorOccurred: function(error, errorString) {
                        studio.statusBanner = "Video error: " + errorString
                    }
                    audioOutput: AudioOutput {
                        id: audioOut
                        volume: volSlider.value
                        muted: studio.videoMute
                    }
                    videoOutput: videoOut
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    color: "#090b10"
                    radius: 8
                    clip: true

                    Image {
                        id: videoFallbackImage
                        anchors.fill: parent
                        anchors.margins: 8
                        visible: !studio.videoUseNativeSink && studio.videoPreviewFrame.length > 0
                        source: studio.videoPreviewFrame.length > 0 ? ("file://" + studio.videoPreviewFrame) : ""
                        fillMode: Image.PreserveAspectFit
                        rotation: studio.videoRotate
                    }

                    VideoOutput {
                        id: videoOut
                        anchors.fill: parent
                        anchors.margins: 6
                        visible: studio.videoUseNativeSink || studio.videoPreviewFrame.length === 0
                        fillMode: VideoOutput.PreserveAspectFit
                    }

                    Rectangle {
                        anchors.top: parent.top
                        anchors.right: parent.right
                        anchors.margins: 12
                        width: overlayRow.implicitWidth + 16
                        height: 28
                        radius: 6
                        color: "#cc0f172a"
                        border.color: theme ? theme.borderColor : "#353945"
                        Row {
                            id: overlayRow
                            anchors.centerIn: parent
                            spacing: 10
                            Label {
                                text: "In: " + studio.trimStartSec.toFixed(1) + "s  •  Out: " + studio.trimEndSec.toFixed(1) + "s  •  Rot: " + studio.videoRotate + "°"
                                font.pixelSize: 11
                                color: "#e2e8f0"
                            }
                        }
                    }
                }

                // Timeline Storyboard Filmstrip
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    visible: studio.videoStrip.length > 0
                    Repeater {
                        model: studio.videoStrip
                        Rectangle {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 62
                            radius: 5
                            color: "#0b1120"
                            border.color: theme ? theme.borderColor : "#334155"
                            clip: true
                            Image {
                                anchors.fill: parent
                                anchors.margins: 2
                                source: "file://" + modelData
                                fillMode: Image.PreserveAspectCrop
                            }
                            MouseArea {
                                anchors.fill: parent
                                onClicked: {
                                    studio.videoPreviewFrame = modelData
                                    var targetMs = Math.floor((index + 0.5) / Math.max(1, studio.videoStrip.length) * Math.max(1000, mediaPlayer.duration))
                                    mediaPlayer.setPosition(targetMs)
                                }
                            }
                        }
                    }
                }

                // Timeline Scrubber
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    Label { text: studio.formatMs(mediaPlayer.position); font.family: "monospace"; font.pixelSize: 12 }
                    Slider {
                        Layout.fillWidth: true
                        from: 0
                        to: Math.max(1, mediaPlayer.duration)
                        value: mediaPlayer.position
                        onMoved: {
                            mediaPlayer.setPosition(Math.floor(value))
                            studio.videoPreviewFrame = appBridge.preview_video_frame(studio.filePath, value / 1000.0)
                        }
                    }
                    Label { text: studio.formatMs(mediaPlayer.duration); font.family: "monospace"; font.pixelSize: 12 }
                }

                // Transport + Video Editor Bar
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8

                    Button {
                        text: mediaPlayer.playbackState === MediaPlayer.PlayingState ? qsTr("Pause") : qsTr("Play")
                        highlighted: true
                        onClicked: {
                            if (mediaPlayer.playbackState === MediaPlayer.PlayingState) mediaPlayer.pause()
                            else mediaPlayer.play()
                        }
                    }
                    Button { text: qsTr("Stop"); onClicked: mediaPlayer.stop() }

                    Label { text: qsTr("Speed:") }
                    ComboBox {
                        model: ["0.5x", "1.0x", "1.5x", "2.0x"]
                        currentIndex: 1
                        onActivated: {
                            var rates = [0.5, 1.0, 1.5, 2.0]
                            mediaPlayer.playbackRate = rates[currentIndex] || 1.0
                        }
                    }

                    Label { text: qsTr("Vol:") }
                    Slider {
                        id: volSlider
                        Layout.preferredWidth: 90
                        from: 0.0
                        to: 1.0
                        value: 0.85
                    }

                    Item { Layout.fillWidth: true }

                    Button {
                        text: qsTr("Set In (%1s)").arg(studio.trimStartSec.toFixed(1))
                        onClicked: studio.trimStartSec = mediaPlayer.position / 1000.0
                    }
                    Button {
                        text: qsTr("Set Out (%1s)").arg(studio.trimEndSec.toFixed(1))
                        onClicked: studio.trimEndSec = mediaPlayer.position / 1000.0
                    }
                    Button {
                        text: qsTr("Rot %1°").arg(studio.videoRotate)
                        onClicked: studio.videoRotate = (studio.videoRotate + 90) % 360
                    }
                    CheckBox {
                        text: qsTr("Mute")
                        checked: studio.videoMute
                        onToggled: studio.videoMute = checked
                    }
                    Button {
                        text: studio.videoUseNativeSink ? qsTr("Live Sink") : qsTr("Frame Preview")
                        onClicked: studio.videoUseNativeSink = !studio.videoUseNativeSink
                    }
                    Button {
                        text: qsTr("Snapshot PNG")
                        onClicked: {
                            studio.trimStartSec = mediaPlayer.position / 1000.0
                            studio.exportVideo(true)
                        }
                    }
                }
            }
        }
    }
}
