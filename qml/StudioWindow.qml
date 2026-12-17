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
    property string studioKind: "text" // text | markdown | spreadsheet | document | presentation | epub | pdf | image | video | audio | obs
    property string prevStudioKind: "text"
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
    property bool videoFlipH: false
    property bool videoFlipV: false
    property real videoSpeed: 1.0
    property bool videoReverse: false
    property string videoResolution: "source"
    property int videoFps: 0
    property string videoCropAspect: "source"
    property real videoBrightness: 0.0
    property real videoContrast: 1.0
    property real videoSaturation: 1.0
    property real videoGamma: 1.0
    property bool videoDenoise: false
    property bool videoSharpen: false
    property bool videoGrayscale: false
    property bool videoSepia: false
    property bool videoVignette: false
    property real videoFadeIn: 0.0
    property real videoFadeOut: 0.0
    property string videoOverlayText: ""
    property string videoOverlayPos: "bottom-left"
    property bool videoChromaEnabled: false
    property string videoChromaColor: "0x00ff00"
    property real videoChromaSim: 0.18
    property string videoChromaBgPath: ""
    property string videoMixAudioPath: ""
    property real videoMixAudioVol: 0.5
    property bool videoReplaceAudio: false
    property var videoConcatPaths: []
    property string videoExportPreset: "mp4_h264"
    property int videoCrf: 23
    property string videoPreviewFrame: ""
    property var videoStrip: []
    property bool videoUseNativeSink: false

    // Shared Audio Noise Cancellation & Audacity DSP state (used by Audio, Video & OBS)
    property string ncMode: "hybrid" // off | afftdn | anlmdn | hybrid
    property real ncReductionDb: 16.0
    property real ncNoiseFloorDb: -28.0
    property int ncVoiceHz: 80
    property bool ncDeclick: true
    property bool ncDeclip: false
    property bool ncGateEnabled: false
    property real ncGateDb: -42.0
    property bool ncCompressor: false
    property bool ncLimiter: true
    property bool ncLoudnorm: false
    property real ncLoudnormLufs: -14.0
    property bool ncTrimSilence: false
    property real ncGainDb: 0.0
    property real ncEqBassDb: 0.0
    property real ncEqMidDb: 0.0
    property real ncEqTrebleDb: 0.0
    property real ncFadeInSec: 0.0
    property real ncFadeOutSec: 0.0

    // Audio Studio state
    property string audioWaveformPng: ""
    property string audioAnalysisSummary: ""
    property real audioSpeed: 1.0
    property bool audioReverse: false
    property string audioExportFormat: "wav"

    // OBS Studio state
    property var obsDevices: []
    property var obsScenes: []
    property int obsSelectedSceneIdx: 0
    property string obsCaptureMode: "record_video" // record_video | record_audio | stream_rtmp
    property string obsOutputFolder: appBridge ? appBridge.videos_path : ""
    property string obsStreamUrl: ""
    property int obsFps: 30
    property int obsBitrateKbps: 4500
    property string obsPreset: "veryfast"
    property bool obsIncludeDisplay: true
    property bool obsIncludeWebcam: false
    property string obsWebcamDevice: ""
    property int obsWebcamPipWidth: 320
    property bool obsIncludeMic: true
    property string obsMicDevice: "default"
    property real obsMicVolume: 1.0
    property bool obsMicMuted: false
    property bool obsIncludeDesktopAudio: true
    property string obsDesktopDevice: ""
    property real obsDesktopVolume: 0.85
    property bool obsDesktopMuted: false
    property string obsOverlayText: ""

    function currentAudioDsp() {
        return {
            noise_cancel_mode: ncMode,
            noise_reduction_db: ncReductionDb,
            noise_floor_db: ncNoiseFloorDb,
            voice_isolation_hz: ncVoiceHz,
            declick: ncDeclick,
            declip: ncDeclip,
            noise_gate_enabled: ncGateEnabled,
            noise_gate_threshold_db: ncGateDb,
            compressor_enabled: ncCompressor,
            limiter_enabled: ncLimiter,
            loudnorm_enabled: ncLoudnorm,
            loudnorm_lufs: ncLoudnormLufs,
            trim_silence: ncTrimSilence,
            gain_db: ncGainDb,
            eq_bass_db: ncEqBassDb,
            eq_mid_db: ncEqMidDb,
            eq_treble_db: ncEqTrebleDb,
            fade_in_sec: ncFadeInSec,
            fade_out_sec: ncFadeOutSec
        }
    }

    function enterObsMode() {
        if (studioKind !== "obs") {
            prevStudioKind = studioKind
        }
        studioKind = "obs"
        fileTitle = qsTr("OBS Capture & Audio Mixer")
        refreshObsDevicesAndScenes()
        show()
        raise()
        requestActivate()
    }

    function refreshObsDevicesAndScenes() {
        try {
            obsDevices = JSON.parse(appBridge.obs_list_devices_json())
        } catch (e) { obsDevices = [] }
        try {
            obsScenes = JSON.parse(appBridge.obs_load_scenes_json())
        } catch (e) { obsScenes = [] }
        for (var i = 0; i < obsDevices.length; i++) {
            var d = obsDevices[i]
            if (d.kind === "mic" && (obsMicDevice === "default" || obsMicDevice.length === 0)) obsMicDevice = d.id
            if (d.kind === "desktop" && obsDesktopDevice.length === 0) obsDesktopDevice = d.id
            if (d.kind === "webcam" && obsWebcamDevice.length === 0) obsWebcamDevice = d.id
        }
    }

    function obsComboList(kind) {
        var out = []
        for (var i = 0; i < obsDevices.length; i++) {
            if (obsDevices[i].kind === kind) out.push(obsDevices[i])
        }
        return out
    }

    function applyObsScene(idx) {
        if (idx < 0 || idx >= obsScenes.length) return
        obsSelectedSceneIdx = idx
        var sc = obsScenes[idx]
        var hasDisp = false, hasCam = false, hasMic = false, hasDesk = false, txt = ""
        for (var i = 0; i < sc.sources.length; i++) {
            var s = sc.sources[i]
            if (!s.visible) continue
            if (s.kind === "display") hasDisp = true
            else if (s.kind === "webcam") hasCam = true
            else if (s.kind === "mic") { hasMic = !s.muted; obsMicVolume = s.volume }
            else if (s.kind === "desktop_audio") { hasDesk = !s.muted; obsDesktopVolume = s.volume }
            else if (s.kind === "text") txt = s.text_value || ""
        }
        obsIncludeDisplay = hasDisp
        obsIncludeWebcam = hasCam
        obsIncludeMic = hasMic
        obsIncludeDesktopAudio = hasDesk
        obsOverlayText = txt
    }

    function startObsCapture() {
        var now = new Date()
        var ts = now.getFullYear().toString()
            + ("0" + (now.getMonth() + 1)).slice(-2)
            + ("0" + now.getDate()).slice(-2) + "-"
            + ("0" + now.getHours()).slice(-2)
            + ("0" + now.getMinutes()).slice(-2)
            + ("0" + now.getSeconds()).slice(-2)
        var folder = obsOutputFolder.length > 0 ? obsOutputFolder : appBridge.videos_path
        var ext = obsCaptureMode === "record_audio" ? ".wav" : ".mkv"
        var outFile = folder + "/KaaL-OBS-" + ts + ext
        var req = JSON.stringify({
            mode: obsCaptureMode,
            output_path: outFile,
            stream_url: obsStreamUrl,
            display_input: "",
            capture_width: 0,
            capture_height: 0,
            capture_x: 0,
            capture_y: 0,
            fps: obsFps,
            video_bitrate_kbps: obsBitrateKbps,
            encoder_preset: obsPreset,
            include_display: obsIncludeDisplay,
            include_webcam: obsIncludeWebcam,
            webcam_device: obsWebcamDevice,
            webcam_pip_width: obsWebcamPipWidth,
            include_mic: obsIncludeMic && !obsMicMuted,
            mic_device: obsMicDevice,
            mic_volume: obsMicMuted ? 0.0 : obsMicVolume,
            include_desktop_audio: obsIncludeDesktopAudio && !obsDesktopMuted,
            desktop_device: obsDesktopDevice,
            desktop_volume: obsDesktopMuted ? 0.0 : obsDesktopVolume,
            overlay_text: obsOverlayText,
            overlay_image: "",
            audio_dsp: currentAudioDsp()
        })
        statusBanner = appBridge.obs_start_capture(req)
    }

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
            } else if (studioKind === "audio") {
                mediaPlayer.source = fileUrl
                refreshAudioAnalysis(path)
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
        videoFlipH = false
        videoFlipV = false
        videoSpeed = 1.0
        videoReverse = false
        videoResolution = "source"
        videoFps = 0
        videoCropAspect = "source"
        videoBrightness = 0.0
        videoContrast = 1.0
        videoSaturation = 1.0
        videoGamma = 1.0
        videoDenoise = false
        videoSharpen = false
        videoGrayscale = false
        videoSepia = false
        videoVignette = false
        videoFadeIn = 0.0
        videoFadeOut = 0.0
        videoOverlayText = ""
        videoChromaEnabled = false
        videoChromaBgPath = ""
        videoMixAudioPath = ""
        videoConcatPaths = []
        audioWaveformPng = ""
        audioAnalysisSummary = ""
        audioSpeed = 1.0
        audioReverse = false
    }

    function refreshAudioAnalysis(path) {
        try {
            var res = JSON.parse(appBridge.analyze_audio(path))
            audioWaveformPng = res.waveform_png || ""
            audioAnalysisSummary = res.summary || ""
        } catch (e) {
            audioWaveformPng = ""
            audioAnalysisSummary = ""
        }
    }

    function exportAudio(previewOnly) {
        if (!filePath || filePath.length === 0) return
        var outPath = ""
        if (previewOnly) {
            outPath = appBridge.temp_preview_path("wav")
        } else {
            var dot = filePath.lastIndexOf(".")
            var base = dot > 0 ? filePath.substring(0, dot) : filePath
            outPath = base + "_denoised." + audioExportFormat
        }
        var req = JSON.stringify({
            src_path: filePath,
            dest_path: outPath,
            start_sec: trimStartSec,
            end_sec: trimEndSec,
            speed: audioSpeed,
            reverse: audioReverse,
            output_format: audioExportFormat,
            preview_only: previewOnly,
            dsp: currentAudioDsp()
        })
        statusBanner = appBridge.save_audio_edit(req)
        if (previewOnly) {
            mediaPlayer.stop()
            mediaPlayer.source = "file://" + outPath
            mediaPlayer.play()
        } else {
            refreshAudioAnalysis(outPath)
        }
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

        if (studioKind === "audio") {
            exportAudio(false)
            return
        }

        if (studioKind === "obs") {
            if (appBridge.obs_active) statusBanner = appBridge.obs_stop_capture()
            else startObsCapture()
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

    function exportVideo(snapshotOnly, previewOnly) {
        var outPath = filePath
        var pOnly = !!previewOnly
        if (snapshotOnly) {
            outPath = filePath + ".snapshot.png"
        } else if (pOnly) {
            outPath = appBridge.temp_preview_path("mp4")
        } else {
            var dot = filePath.lastIndexOf(".")
            var base = dot > 0 ? filePath.substring(0, dot) : filePath
            var extMap = {
                "mp4_h264": ".mp4",
                "mp4_h265": ".mp4",
                "webm_vp9": ".webm",
                "gif": ".gif",
                "audio_wav": ".wav",
                "audio_mp3": ".mp3"
            }
            var ext = extMap[videoExportPreset] || (dot > 0 ? filePath.substring(dot) : ".mp4")
            outPath = base + "_edited" + ext
        }
        var req = JSON.stringify({
            src_path: filePath,
            dest_path: outPath,
            start_sec: trimStartSec,
            end_sec: trimEndSec,
            mute: videoMute,
            rotate_deg: videoRotate,
            flip_h: videoFlipH,
            flip_v: videoFlipV,
            snapshot_only: !!snapshotOnly,
            speed: videoSpeed,
            reverse: videoReverse,
            resolution: videoResolution,
            target_fps: videoFps,
            crop_aspect: videoCropAspect,
            brightness: videoBrightness,
            contrast: videoContrast,
            saturation: videoSaturation,
            gamma: videoGamma,
            video_denoise: videoDenoise,
            sharpen: videoSharpen,
            grayscale: videoGrayscale,
            sepia: videoSepia,
            vignette: videoVignette,
            fade_in_sec: videoFadeIn,
            fade_out_sec: videoFadeOut,
            overlay_text: videoOverlayText,
            overlay_pos: videoOverlayPos,
            chroma_enabled: videoChromaEnabled,
            chroma_color: videoChromaColor,
            chroma_similarity: videoChromaSim,
            chroma_bg_path: videoChromaBgPath,
            mix_audio_path: videoMixAudioPath,
            mix_audio_volume: videoMixAudioVol,
            replace_audio: videoReplaceAudio,
            concat_paths: videoConcatPaths,
            export_preset: videoExportPreset,
            crf: videoCrf,
            preview_only: pOnly,
            audio_dsp: currentAudioDsp()
        })
        statusBanner = appBridge.save_video_edit_v2(req)
        if (pOnly) {
            mediaPlayer.stop()
            mediaPlayer.source = "file://" + outPath
            mediaPlayer.play()
        }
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

    FileDialog {
        id: pickMixAudioDialog
        title: qsTr("Select Background Audio / Voiceover Track")
        currentFolder: "file://" + appBridge.current_path
        onAccepted: {
            var s = selectedFile.toString()
            if (s.indexOf("file://") === 0) s = s.substring(7)
            studio.videoMixAudioPath = s
        }
    }

    FileDialog {
        id: pickChromaBgDialog
        title: qsTr("Select Chroma Key Replacement Background")
        currentFolder: "file://" + appBridge.current_path
        onAccepted: {
            var s = selectedFile.toString()
            if (s.indexOf("file://") === 0) s = s.substring(7)
            studio.videoChromaBgPath = s
        }
    }

    FileDialog {
        id: pickConcatClipDialog
        title: qsTr("Append Video Clip to Timeline")
        currentFolder: "file://" + appBridge.current_path
        onAccepted: {
            var s = selectedFile.toString()
            if (s.indexOf("file://") === 0) s = s.substring(7)
            var copy = studio.videoConcatPaths.slice()
            copy.push(s)
            studio.videoConcatPaths = copy
        }
    }

    Timer {
        id: obsPollTimer
        interval: 1000
        running: studio.visible && studio.studioKind === "obs"
        repeat: true
        onTriggered: appBridge.obs_poll_status()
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
                    text: studioKind === "obs" ? qsTr("Back to File") : qsTr("OBS Capture & Mixer")
                    highlighted: studioKind === "obs"
                    onClicked: {
                        if (studioKind === "obs") {
                            if (filePath.length > 0) studio.openFile(filePath)
                            else studioKind = prevStudioKind || "text"
                        } else {
                            studio.enterObsMode()
                        }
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
                    visible: studioKind !== "pdf" && studioKind !== "video" && studioKind !== "audio" && studioKind !== "obs"
                    text: qsTr("Save Changes")
                    highlighted: true
                    onClicked: studio.saveCurrent()
                }

                Button {
                    visible: studioKind === "audio"
                    text: qsTr("Export Audio")
                    highlighted: true
                    onClicked: studio.exportAudio(false)
                }

                Button {
                    visible: studioKind === "video"
                    text: qsTr("Export Video")
                    highlighted: true
                    onClicked: studio.exportVideo(false, false)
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
            height: statusBanner.length > 0 ? Math.max(30, statusLbl.implicitHeight + 10) : 0
            visible: statusBanner.length > 0
            color: theme ? theme.hoverColor : "#2b303c"
            Label {
                id: statusLbl
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 12
                verticalAlignment: Text.AlignVCenter
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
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

            // Shared MediaPlayer for Video & Audio Studio
            MediaPlayer {
                id: mediaPlayer
                loops: studio.studioKind === "video" ? MediaPlayer.Infinite : 1
                onErrorOccurred: function(error, errorString) {
                    studio.statusBanner = "Media error: " + errorString
                }
                audioOutput: AudioOutput {
                    id: audioOut
                    volume: studio.studioKind === "audio" ? audioVolSlider.value : volSlider.value
                    muted: studio.videoMute
                }
                videoOutput: videoOut
            }

            // Reusable Audacity-Grade Noise Cancellation & Audio DSP Component
            component AudioDspPanel: ScrollView {
                id: dspRoot
                property var studioRef
                property bool showPreviewBtn: true
                signal previewClicked()
                clip: true
                contentWidth: availableWidth

                ColumnLayout {
                    width: dspRoot.availableWidth
                    spacing: 8

                    Label {
                        text: qsTr("Audio Noise Cancellation & Audacity DSP")
                        font.bold: true
                        font.pixelSize: 12
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }

                    Label { text: qsTr("Noise Cancel Engine:"); font.pixelSize: 11 }
                    ComboBox {
                        Layout.fillWidth: true
                        model: [
                            qsTr("Off (Bypass)"),
                            qsTr("FFT Spectral Denoise (Audacity)"),
                            qsTr("Non-Local Means (Broadband)"),
                            qsTr("Hybrid Voice + Spectral (Best)")
                        ]
                        currentIndex: {
                            var m = studioRef ? studioRef.ncMode : "hybrid"
                            if (m === "off") return 0
                            if (m === "afftdn") return 1
                            if (m === "anlmdn") return 2
                            return 3
                        }
                        onActivated: {
                            var modes = ["off", "afftdn", "anlmdn", "hybrid"]
                            if (studioRef) studioRef.ncMode = modes[currentIndex] || "hybrid"
                        }
                    }

                    Label {
                        text: qsTr("Noise Reduction: %1 dB").arg(studioRef ? studioRef.ncReductionDb.toFixed(0) : "16")
                        font.pixelSize: 11
                    }
                    Slider {
                        Layout.fillWidth: true
                        from: 1; to: 40; stepSize: 1
                        value: studioRef ? studioRef.ncReductionDb : 16
                        onMoved: if (studioRef) studioRef.ncReductionDb = value
                    }

                    Label {
                        text: qsTr("Noise Floor: %1 dB").arg(studioRef ? studioRef.ncNoiseFloorDb.toFixed(0) : "-28")
                        font.pixelSize: 11
                    }
                    Slider {
                        Layout.fillWidth: true
                        from: -80; to: -20; stepSize: 2
                        value: studioRef ? studioRef.ncNoiseFloorDb : -28
                        onMoved: if (studioRef) studioRef.ncNoiseFloorDb = value
                    }

                    Label { text: qsTr("Hum & Rumble Cut (High-Pass):"); font.pixelSize: 11 }
                    ComboBox {
                        Layout.fillWidth: true
                        model: [qsTr("Off"), qsTr("80 Hz (Voice Isolation)"), qsTr("120 Hz (Strong Hum Cut)")]
                        currentIndex: {
                            var hz = studioRef ? studioRef.ncVoiceHz : 80
                            if (hz === 0) return 0
                            if (hz >= 120) return 2
                            return 1
                        }
                        onActivated: {
                            var vals = [0, 80, 120]
                            if (studioRef) studioRef.ncVoiceHz = vals[currentIndex]
                        }
                    }

                    GridLayout {
                        columns: 2
                        Layout.fillWidth: true
                        columnSpacing: 6
                        rowSpacing: 4
                        CheckBox { text: qsTr("De-Click"); checked: studioRef ? studioRef.ncDeclick : true; onToggled: if (studioRef) studioRef.ncDeclick = checked }
                        CheckBox { text: qsTr("De-Clip"); checked: studioRef ? studioRef.ncDeclip : false; onToggled: if (studioRef) studioRef.ncDeclip = checked }
                        CheckBox { text: qsTr("Noise Gate"); checked: studioRef ? studioRef.ncGateEnabled : false; onToggled: if (studioRef) studioRef.ncGateEnabled = checked }
                        CheckBox { text: qsTr("Compressor"); checked: studioRef ? studioRef.ncCompressor : false; onToggled: if (studioRef) studioRef.ncCompressor = checked }
                        CheckBox { text: qsTr("Limiter (-1dB)"); checked: studioRef ? studioRef.ncLimiter : true; onToggled: if (studioRef) studioRef.ncLimiter = checked }
                        CheckBox { text: qsTr("Normalize -14 LUFS"); checked: studioRef ? studioRef.ncLoudnorm : false; onToggled: if (studioRef) studioRef.ncLoudnorm = checked }
                        CheckBox { text: qsTr("Trim Silence"); checked: studioRef ? studioRef.ncTrimSilence : false; onToggled: if (studioRef) studioRef.ncTrimSilence = checked }
                    }

                    Label { text: qsTr("3-Band EQ (Bass / Mid / Treble) & Gain"); font.bold: true; font.pixelSize: 11 }
                    Label { text: qsTr("Bass (100Hz): %1 dB").arg(studioRef ? studioRef.ncEqBassDb.toFixed(1) : "0"); font.pixelSize: 10 }
                    Slider { Layout.fillWidth: true; from: -12; to: 12; stepSize: 0.5; value: studioRef ? studioRef.ncEqBassDb : 0; onMoved: if (studioRef) studioRef.ncEqBassDb = value }
                    Label { text: qsTr("Mid (1kHz): %1 dB").arg(studioRef ? studioRef.ncEqMidDb.toFixed(1) : "0"); font.pixelSize: 10 }
                    Slider { Layout.fillWidth: true; from: -12; to: 12; stepSize: 0.5; value: studioRef ? studioRef.ncEqMidDb : 0; onMoved: if (studioRef) studioRef.ncEqMidDb = value }
                    Label { text: qsTr("Treble (8kHz): %1 dB").arg(studioRef ? studioRef.ncEqTrebleDb.toFixed(1) : "0"); font.pixelSize: 10 }
                    Slider { Layout.fillWidth: true; from: -12; to: 12; stepSize: 0.5; value: studioRef ? studioRef.ncEqTrebleDb : 0; onMoved: if (studioRef) studioRef.ncEqTrebleDb = value }
                    Label { text: qsTr("Master Gain: %1 dB").arg(studioRef ? studioRef.ncGainDb.toFixed(1) : "0"); font.pixelSize: 10 }
                    Slider { Layout.fillWidth: true; from: -24; to: 24; stepSize: 0.5; value: studioRef ? studioRef.ncGainDb : 0; onMoved: if (studioRef) studioRef.ncGainDb = value }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        Label { text: qsTr("Fade In/Out (s):"); font.pixelSize: 10 }
                        SpinBox { from: 0; to: 15; value: studioRef ? Math.round(studioRef.ncFadeInSec) : 0; onValueModified: if (studioRef) studioRef.ncFadeInSec = value }
                        SpinBox { from: 0; to: 15; value: studioRef ? Math.round(studioRef.ncFadeOutSec) : 0; onValueModified: if (studioRef) studioRef.ncFadeOutSec = value }
                    }

                    Button {
                        visible: dspRoot.showPreviewBtn
                        Layout.fillWidth: true
                        highlighted: true
                        text: qsTr("Audition / Preview Noise Cancellation")
                        onClicked: dspRoot.previewClicked()
                    }
                }
            }

            // =================================================================
            // 8. IN-BUILT NONLINEAR VIDEO EDITOR (Premiere / Kdenlive + Audio Noise Cancel)
            // =================================================================
            SplitView {
                anchors.fill: parent
                visible: studioKind === "video"

                ColumnLayout {
                    SplitView.fillWidth: true
                    SplitView.fillHeight: true
                    spacing: 8

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Layout.margins: 10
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
                                    text: "In: " + studio.trimStartSec.toFixed(1) + "s  •  Out: " + studio.trimEndSec.toFixed(1) + "s  •  " + studio.videoSpeed.toFixed(2) + "x  •  NC: " + studio.ncMode.toUpperCase()
                                    font.pixelSize: 11
                                    color: "#e2e8f0"
                                }
                            }
                        }
                    }

                    // Timeline Storyboard Filmstrip
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.leftMargin: 10
                        Layout.rightMargin: 10
                        spacing: 6
                        visible: studio.videoStrip.length > 0
                        Repeater {
                            model: studio.videoStrip
                            Rectangle {
                                Layout.fillWidth: true
                                Layout.preferredHeight: 56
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
                        Layout.leftMargin: 10
                        Layout.rightMargin: 10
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

                    // Transport Bar
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.leftMargin: 10
                        Layout.rightMargin: 10
                        Layout.bottomMargin: 10
                        spacing: 6

                        Button {
                            text: mediaPlayer.playbackState === MediaPlayer.PlayingState ? qsTr("Pause") : qsTr("Play")
                            highlighted: true
                            onClicked: {
                                if (mediaPlayer.playbackState === MediaPlayer.PlayingState) mediaPlayer.pause()
                                else mediaPlayer.play()
                            }
                        }
                        Button { text: qsTr("Stop"); onClicked: mediaPlayer.stop() }
                        Label { text: qsTr("Vol:") }
                        Slider {
                            id: volSlider
                            Layout.preferredWidth: 80
                            from: 0.0; to: 1.0; value: 0.85
                        }
                        Button {
                            text: qsTr("Set In (%1s)").arg(studio.trimStartSec.toFixed(1))
                            onClicked: studio.trimStartSec = mediaPlayer.position / 1000.0
                        }
                        Button {
                            text: qsTr("Set Out (%1s)").arg(studio.trimEndSec.toFixed(1))
                            onClicked: studio.trimEndSec = mediaPlayer.position / 1000.0
                        }
                        CheckBox {
                            text: qsTr("Mute")
                            checked: studio.videoMute
                            onToggled: studio.videoMute = checked
                        }
                        Item { Layout.fillWidth: true }
                        Button {
                            text: studio.videoUseNativeSink ? qsTr("Live Sink") : qsTr("Frame Preview")
                            onClicked: studio.videoUseNativeSink = !studio.videoUseNativeSink
                        }
                        Button {
                            text: qsTr("Snapshot PNG")
                            onClicked: {
                                studio.trimStartSec = mediaPlayer.position / 1000.0
                                studio.exportVideo(true, false)
                            }
                        }
                    }
                }

                // Right Nonlinear Video & Audio DSP Inspector Sidebar
                Frame {
                    SplitView.preferredWidth: 325
                    SplitView.minimumWidth: 270
                    SplitView.fillHeight: true
                    padding: 8

                    ColumnLayout {
                        anchors.fill: parent
                        spacing: 8

                        TabBar {
                            id: videoEditTabs
                            Layout.fillWidth: true
                            TabButton { text: qsTr("Cut/Size"); font.pixelSize: 11 }
                            TabButton { text: qsTr("Color/FX"); font.pixelSize: 11 }
                            TabButton { text: qsTr("Noise/Audio"); font.pixelSize: 11 }
                            TabButton { text: qsTr("Export"); font.pixelSize: 11 }
                        }

                        StackLayout {
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            currentIndex: videoEditTabs.currentIndex

                            // Tab 0: Cut, Speed, Geometry & Transform
                            ScrollView {
                                clip: true
                                contentWidth: availableWidth
                                ColumnLayout {
                                    width: parent.width
                                    spacing: 8
                                    Label { text: qsTr("Timeline Speed: %1x").arg(studio.videoSpeed.toFixed(2)); font.pixelSize: 11 }
                                    Slider { Layout.fillWidth: true; from: 0.25; to: 4.0; stepSize: 0.25; value: studio.videoSpeed; onMoved: studio.videoSpeed = value }

                                    RowLayout {
                                        Layout.fillWidth: true
                                        Button { text: qsTr("Rot %1°").arg(studio.videoRotate); onClicked: studio.videoRotate = (studio.videoRotate + 90) % 360 }
                                        CheckBox { text: qsTr("Flip H"); checked: studio.videoFlipH; onToggled: studio.videoFlipH = checked }
                                        CheckBox { text: qsTr("Flip V"); checked: studio.videoFlipV; onToggled: studio.videoFlipV = checked }
                                    }
                                    CheckBox { text: qsTr("Reverse Video & Audio"); checked: studio.videoReverse; onToggled: studio.videoReverse = checked }

                                    Label { text: qsTr("Aspect Crop:"); font.pixelSize: 11 }
                                    ComboBox {
                                        Layout.fillWidth: true
                                        model: ["source", "16:9", "9:16", "1:1", "4:3"]
                                        onActivated: studio.videoCropAspect = model[currentIndex]
                                    }

                                    Label { text: qsTr("Target Resolution:"); font.pixelSize: 11 }
                                    ComboBox {
                                        Layout.fillWidth: true
                                        model: ["source", "2160p", "1080p", "720p", "480p"]
                                        onActivated: studio.videoResolution = model[currentIndex]
                                    }

                                    Label { text: qsTr("Target FPS (0 = Source):"); font.pixelSize: 11 }
                                    ComboBox {
                                        Layout.fillWidth: true
                                        model: ["0 (Source)", "24", "30", "60"]
                                        onActivated: studio.videoFps = parseInt(model[currentIndex]) || 0
                                    }

                                    RowLayout {
                                        Layout.fillWidth: true
                                        Label { text: qsTr("Video Fade In/Out (s):"); font.pixelSize: 11 }
                                        SpinBox { from: 0; to: 10; value: Math.round(studio.videoFadeIn); onValueModified: studio.videoFadeIn = value }
                                        SpinBox { from: 0; to: 10; value: Math.round(studio.videoFadeOut); onValueModified: studio.videoFadeOut = value }
                                    }
                                }
                            }

                            // Tab 1: Color Grading, FX, Watermark & Chroma Key
                            ScrollView {
                                clip: true
                                contentWidth: availableWidth
                                ColumnLayout {
                                    width: parent.width
                                    spacing: 6
                                    Label { text: qsTr("Brightness: %1").arg(studio.videoBrightness.toFixed(2)); font.pixelSize: 11 }
                                    Slider { Layout.fillWidth: true; from: -0.5; to: 0.5; stepSize: 0.05; value: studio.videoBrightness; onMoved: studio.videoBrightness = value }
                                    Label { text: qsTr("Contrast: %1").arg(studio.videoContrast.toFixed(2)); font.pixelSize: 11 }
                                    Slider { Layout.fillWidth: true; from: 0.5; to: 2.0; stepSize: 0.05; value: studio.videoContrast; onMoved: studio.videoContrast = value }
                                    Label { text: qsTr("Saturation: %1").arg(studio.videoSaturation.toFixed(2)); font.pixelSize: 11 }
                                    Slider { Layout.fillWidth: true; from: 0.0; to: 2.5; stepSize: 0.05; value: studio.videoSaturation; onMoved: studio.videoSaturation = value }
                                    Label { text: qsTr("Gamma: %1").arg(studio.videoGamma.toFixed(2)); font.pixelSize: 11 }
                                    Slider { Layout.fillWidth: true; from: 0.5; to: 2.0; stepSize: 0.05; value: studio.videoGamma; onMoved: studio.videoGamma = value }

                                    GridLayout {
                                        columns: 2
                                        Layout.fillWidth: true
                                        CheckBox { text: qsTr("Video Denoise"); checked: studio.videoDenoise; onToggled: studio.videoDenoise = checked }
                                        CheckBox { text: qsTr("Sharpen"); checked: studio.videoSharpen; onToggled: studio.videoSharpen = checked }
                                        CheckBox { text: qsTr("Grayscale"); checked: studio.videoGrayscale; onToggled: studio.videoGrayscale = checked }
                                        CheckBox { text: qsTr("Sepia"); checked: studio.videoSepia; onToggled: studio.videoSepia = checked }
                                        CheckBox { text: qsTr("Vignette"); checked: studio.videoVignette; onToggled: studio.videoVignette = checked }
                                    }

                                    Label { text: qsTr("Text Watermark / Lower-Third:"); font.bold: true; font.pixelSize: 11 }
                                    TextField {
                                        Layout.fillWidth: true
                                        placeholderText: qsTr("Optional overlay text...")
                                        text: studio.videoOverlayText
                                        onTextChanged: studio.videoOverlayText = text
                                    }
                                    ComboBox {
                                        Layout.fillWidth: true
                                        model: ["bottom-left", "bottom-center", "top-left", "center"]
                                        onActivated: studio.videoOverlayPos = model[currentIndex]
                                    }

                                    CheckBox { text: qsTr("Green-Screen Chroma Key"); checked: studio.videoChromaEnabled; onToggled: studio.videoChromaEnabled = checked }
                                    RowLayout {
                                        visible: studio.videoChromaEnabled
                                        Layout.fillWidth: true
                                        TextField { Layout.fillWidth: true; text: studio.videoChromaBgPath; placeholderText: qsTr("Background image/video...") }
                                        Button { text: qsTr("Browse"); onClicked: pickChromaBgDialog.open() }
                                    }
                                }
                            }

                            // Tab 2: Video Audio Noise Cancellation + Music Mix
                            ColumnLayout {
                                spacing: 8
                                AudioDspPanel {
                                    Layout.fillWidth: true
                                    Layout.fillHeight: true
                                    studioRef: studio
                                    onPreviewClicked: studio.exportVideo(false, true)
                                }
                                Frame {
                                    Layout.fillWidth: true
                                    padding: 6
                                    ColumnLayout {
                                        width: parent.width
                                        spacing: 4
                                        Label { text: qsTr("Background Music / Voiceover Track"); font.bold: true; font.pixelSize: 11 }
                                        RowLayout {
                                            Layout.fillWidth: true
                                            TextField { Layout.fillWidth: true; readOnly: true; text: studio.videoMixAudioPath; placeholderText: qsTr("None") }
                                            Button { text: qsTr("Pick"); onClicked: pickMixAudioDialog.open() }
                                            Button { text: qsTr("X"); visible: studio.videoMixAudioPath.length > 0; onClicked: studio.videoMixAudioPath = "" }
                                        }
                                        RowLayout {
                                            Layout.fillWidth: true
                                            visible: studio.videoMixAudioPath.length > 0
                                            Label { text: qsTr("Vol:"); font.pixelSize: 10 }
                                            Slider { Layout.fillWidth: true; from: 0.0; to: 1.5; value: studio.videoMixAudioVol; onMoved: studio.videoMixAudioVol = value }
                                            CheckBox { text: qsTr("Replace"); checked: studio.videoReplaceAudio; onToggled: studio.videoReplaceAudio = checked }
                                        }
                                    }
                                }
                            }

                            // Tab 3: Multi-Clip Concat & Export Preset
                            ScrollView {
                                clip: true
                                contentWidth: availableWidth
                                ColumnLayout {
                                    width: parent.width
                                    spacing: 8
                                    Label { text: qsTr("Export Codec & Format:"); font.bold: true; font.pixelSize: 11 }
                                    ComboBox {
                                        Layout.fillWidth: true
                                        model: [
                                            qsTr("MP4 (H.264 / AAC)"),
                                            qsTr("MP4 (H.265 HEVC)"),
                                            qsTr("WebM (VP9 / Opus)"),
                                            qsTr("Animated GIF"),
                                            qsTr("Extract Denoised Audio (.wav)"),
                                            qsTr("Extract Denoised Audio (.mp3)")
                                        ]
                                        onActivated: {
                                            var keys = ["mp4_h264", "mp4_h265", "webm_vp9", "gif", "audio_wav", "audio_mp3"]
                                            studio.videoExportPreset = keys[currentIndex] || "mp4_h264"
                                        }
                                    }
                                    Label { text: qsTr("Quality (CRF %1 — lower is sharper):").arg(studio.videoCrf); font.pixelSize: 11 }
                                    Slider { Layout.fillWidth: true; from: 15; to: 32; stepSize: 1; value: studio.videoCrf; onMoved: studio.videoCrf = Math.round(value) }

                                    Label { text: qsTr("Multi-Clip Timeline Merge (%1 extra clip(s)):").arg(studio.videoConcatPaths.length); font.bold: true; font.pixelSize: 11; wrapMode: Text.WordWrap; Layout.fillWidth: true }
                                    RowLayout {
                                        Layout.fillWidth: true
                                        Button { text: qsTr("+ Append Clip"); onClicked: pickConcatClipDialog.open() }
                                        Button { text: qsTr("Clear"); visible: studio.videoConcatPaths.length > 0; onClicked: studio.videoConcatPaths = [] }
                                    }
                                    Button {
                                        Layout.fillWidth: true
                                        text: qsTr("Preview 8s Edit")
                                        onClicked: studio.exportVideo(false, true)
                                    }
                                    Button {
                                        Layout.fillWidth: true
                                        highlighted: true
                                        text: qsTr("Render & Export Final")
                                        onClicked: studio.exportVideo(false, false)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // =================================================================
            // 9. AUDACITY-GRADE AUDIO STUDIO (Waveform + Noise Cancel + EQ/Mastering)
            // =================================================================
            SplitView {
                anchors.fill: parent
                visible: studioKind === "audio"

                ColumnLayout {
                    SplitView.fillWidth: true
                    SplitView.fillHeight: true
                    spacing: 10

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Layout.margins: 12
                        color: "#091318"
                        radius: 8
                        border.color: theme ? theme.borderColor : "#263238"
                        clip: true

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 12
                            spacing: 10

                            Label {
                                text: studio.audioAnalysisSummary.length > 0 ? studio.audioAnalysisSummary : qsTr("Audio Waveform & Spectral Mastering")
                                font.bold: true
                                font.pixelSize: 12
                                color: "#d8f5f1"
                                wrapMode: Text.WordWrap
                                Layout.fillWidth: true
                            }

                            Image {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                source: studio.audioWaveformPng.length > 0 ? ("file://" + studio.audioWaveformPng) : ""
                                fillMode: Image.PreserveAspectFit
                            }

                            Label {
                                text: qsTr("Active DSP: Noise Cancel=%1 (%2 dB)  •  Hum Cut=%3 Hz  •  In=%4s  Out=%5s")
                                    .arg(studio.ncMode.toUpperCase())
                                    .arg(studio.ncReductionDb.toFixed(0))
                                    .arg(studio.ncVoiceHz)
                                    .arg(studio.trimStartSec.toFixed(1))
                                    .arg(studio.trimEndSec.toFixed(1))
                                font.pixelSize: 11
                                color: "#7dd3fc"
                                wrapMode: Text.WordWrap
                                Layout.fillWidth: true
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.leftMargin: 12
                        Layout.rightMargin: 12
                        spacing: 10
                        Label { text: studio.formatMs(mediaPlayer.position); font.family: "monospace"; font.pixelSize: 12 }
                        Slider {
                            Layout.fillWidth: true
                            from: 0; to: Math.max(1, mediaPlayer.duration)
                            value: mediaPlayer.position
                            onMoved: mediaPlayer.setPosition(Math.floor(value))
                        }
                        Label { text: studio.formatMs(mediaPlayer.duration); font.family: "monospace"; font.pixelSize: 12 }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.leftMargin: 12
                        Layout.rightMargin: 12
                        Layout.bottomMargin: 12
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
                        Label { text: qsTr("Vol:") }
                        Slider { id: audioVolSlider; Layout.preferredWidth: 85; from: 0.0; to: 1.0; value: 0.9 }
                        Button { text: qsTr("Set In (%1s)").arg(studio.trimStartSec.toFixed(1)); onClicked: studio.trimStartSec = mediaPlayer.position / 1000.0 }
                        Button { text: qsTr("Set Out (%1s)").arg(studio.trimEndSec.toFixed(1)); onClicked: studio.trimEndSec = mediaPlayer.position / 1000.0 }
                        Label { text: qsTr("Tempo:") }
                        ComboBox {
                            model: ["0.5x", "0.75x", "1.0x", "1.25x", "1.5x", "2.0x"]
                            currentIndex: 2
                            onActivated: {
                                var r = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0]
                                studio.audioSpeed = r[currentIndex] || 1.0
                                mediaPlayer.playbackRate = studio.audioSpeed
                            }
                        }
                        CheckBox { text: qsTr("Reverse"); checked: studio.audioReverse; onToggled: studio.audioReverse = checked }
                        Item { Layout.fillWidth: true }
                        ComboBox {
                            model: ["wav", "flac", "mp3", "ogg", "m4a"]
                            onActivated: studio.audioExportFormat = model[currentIndex]
                        }
                        Button { text: qsTr("Refresh Waveform"); onClicked: studio.refreshAudioAnalysis(studio.filePath) }
                    }
                }

                Frame {
                    SplitView.preferredWidth: 325
                    SplitView.minimumWidth: 270
                    SplitView.fillHeight: true
                    padding: 8
                    AudioDspPanel {
                        anchors.fill: parent
                        studioRef: studio
                        onPreviewClicked: studio.exportAudio(true)
                    }
                }
            }

            // =================================================================
            // 10. OBS STUDIO CAPTURE, SCENES, AUDIO MIXER & STREAMING
            // =================================================================
            RowLayout {
                anchors.fill: parent
                anchors.margins: 10
                spacing: 10
                visible: studioKind === "obs"

                // Left: Scenes & Sources
                Frame {
                    Layout.preferredWidth: 260
                    Layout.fillHeight: true
                    padding: 8
                    ColumnLayout {
                        anchors.fill: parent
                        spacing: 8
                        Label { text: qsTr("OBS Scenes"); font.bold: true; font.pixelSize: 13 }
                        ListView {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 170
                            clip: true
                            model: studio.obsScenes
                            delegate: Rectangle {
                                width: ListView.view.width
                                height: 32
                                radius: 5
                                color: studio.obsSelectedSceneIdx === index
                                    ? (theme ? Qt.rgba(theme.primaryColor.r, theme.primaryColor.g, theme.primaryColor.b, 0.25) : "#20404a")
                                    : "transparent"
                                Label {
                                    anchors.fill: parent
                                    anchors.leftMargin: 8
                                    anchors.rightMargin: 8
                                    verticalAlignment: Text.AlignVCenter
                                    text: modelData.name
                                    elide: Text.ElideRight
                                    font.bold: studio.obsSelectedSceneIdx === index
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    onClicked: studio.applyObsScene(index)
                                }
                            }
                        }

                        Label { text: qsTr("Active Scene Sources"); font.bold: true; font.pixelSize: 12 }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 4
                            CheckBox { text: qsTr("Display Screen Capture"); checked: studio.obsIncludeDisplay; onToggled: studio.obsIncludeDisplay = checked }
                            CheckBox { text: qsTr("Webcam Picture-in-Picture"); checked: studio.obsIncludeWebcam; onToggled: studio.obsIncludeWebcam = checked }
                            CheckBox { text: qsTr("Microphone (Live Denoised)"); checked: studio.obsIncludeMic; onToggled: studio.obsIncludeMic = checked }
                            CheckBox { text: qsTr("Desktop Audio Monitor"); checked: studio.obsIncludeDesktopAudio; onToggled: studio.obsIncludeDesktopAudio = checked }
                        }

                        Label { text: qsTr("Lower-Third Text Overlay:"); font.pixelSize: 11 }
                        TextField {
                            Layout.fillWidth: true
                            placeholderText: qsTr("Optional stream/recording banner...")
                            text: studio.obsOverlayText
                            onTextChanged: studio.obsOverlayText = text
                        }
                        Item { Layout.fillHeight: true }
                    }
                }

                // Center: Preview Canvas & Capture Output Controls
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 10

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 8
                        color: "#0b1018"
                        border.color: appBridge.obs_active ? "#ef4444" : (theme ? theme.borderColor : "#353945")
                        border.width: appBridge.obs_active ? 2 : 1

                        ColumnLayout {
                            anchors.centerIn: parent
                            width: parent.width - 48
                            spacing: 10

                            Label {
                                Layout.alignment: Qt.AlignHCenter
                                text: appBridge.obs_active
                                    ? qsTr("● REC / LIVE  (%1s)").arg(appBridge.obs_elapsed_secs)
                                    : qsTr("OBS Studio Scene Canvas Ready")
                                font.bold: true
                                font.pixelSize: 18
                                color: appBridge.obs_active ? "#ef4444" : "#38bdf8"
                            }

                            Label {
                                Layout.fillWidth: true
                                horizontalAlignment: Text.AlignHCenter
                                wrapMode: Text.WordWrap
                                color: "#cbd5e1"
                                font.pixelSize: 12
                                text: qsTr("Sources: %1%2%3%4  |  Live Noise Cancel: %5 (%6 dB)")
                                    .arg(studio.obsIncludeDisplay ? "Display " : "")
                                    .arg(studio.obsIncludeWebcam ? "+ Webcam PiP " : "")
                                    .arg(studio.obsIncludeMic ? "+ Mic " : "")
                                    .arg(studio.obsIncludeDesktopAudio ? "+ Desktop Audio" : "")
                                    .arg(studio.ncMode.toUpperCase())
                                    .arg(studio.ncReductionDb.toFixed(0))
                            }

                            Label {
                                Layout.fillWidth: true
                                horizontalAlignment: Text.AlignHCenter
                                wrapMode: Text.WordWrap
                                color: "#94a3b8"
                                font.pixelSize: 11
                                text: appBridge.obs_status_text
                            }
                        }
                    }

                    Frame {
                        Layout.fillWidth: true
                        padding: 10
                        GridLayout {
                            columns: 2
                            columnSpacing: 10
                            rowSpacing: 8
                            width: parent.width

                            Label { text: qsTr("Capture Mode:") }
                            ComboBox {
                                Layout.fillWidth: true
                                model: [qsTr("Record Screen + Audio (.mkv)"), qsTr("Record Audio Podcast (.wav)"), qsTr("Live RTMP Stream")]
                                onActivated: {
                                    var m = ["record_video", "record_audio", "stream_rtmp"]
                                    studio.obsCaptureMode = m[currentIndex] || "record_video"
                                }
                            }

                            Label { text: studio.obsCaptureMode === "stream_rtmp" ? qsTr("RTMP Stream URL:") : qsTr("Save Folder:") }
                            TextField {
                                Layout.fillWidth: true
                                text: studio.obsCaptureMode === "stream_rtmp" ? studio.obsStreamUrl : studio.obsOutputFolder
                                placeholderText: studio.obsCaptureMode === "stream_rtmp" ? "rtmp://live.twitch.tv/app/<stream-key>" : ""
                                onTextChanged: {
                                    if (studio.obsCaptureMode === "stream_rtmp") studio.obsStreamUrl = text
                                    else studio.obsOutputFolder = text
                                }
                            }

                            Label { text: qsTr("FPS / Bitrate / Preset:") }
                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 6
                                ComboBox {
                                    model: ["30 FPS", "60 FPS"]
                                    onActivated: studio.obsFps = currentIndex === 1 ? 60 : 30
                                }
                                SpinBox {
                                    from: 1000; to: 25000; stepSize: 500
                                    value: studio.obsBitrateKbps
                                    onValueModified: studio.obsBitrateKbps = value
                                }
                                ComboBox {
                                    model: ["ultrafast", "veryfast", "medium"]
                                    currentIndex: 1
                                    onActivated: studio.obsPreset = model[currentIndex]
                                }
                            }

                            Label { text: qsTr("Webcam Device:") }
                            ComboBox {
                                Layout.fillWidth: true
                                model: studio.obsComboList("webcam")
                                textRole: "name"
                                onActivated: if (currentIndex >= 0) studio.obsWebcamDevice = model[currentIndex].id
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8
                        Button {
                            text: appBridge.obs_active ? qsTr("Stop Capture") : qsTr("Start Recording / Stream")
                            highlighted: true
                            onClicked: {
                                if (appBridge.obs_active) studio.statusBanner = appBridge.obs_stop_capture()
                                else studio.startObsCapture()
                            }
                        }
                        Button {
                            text: qsTr("Take Screenshot")
                            onClicked: {
                                var folder = studio.obsOutputFolder.length > 0 ? studio.obsOutputFolder : appBridge.pictures_path
                                studio.statusBanner = appBridge.obs_take_screenshot("", folder + "/KaaL-Snap-" + Date.now() + ".png")
                            }
                        }
                        Button {
                            text: qsTr("Refresh Devices")
                            onClicked: studio.refreshObsDevicesAndScenes()
                        }
                        Item { Layout.fillWidth: true }
                        Button {
                            visible: appBridge.obs_last_output.length > 0
                            text: qsTr("Edit Last Recording")
                            onClicked: studio.openFile(appBridge.obs_last_output)
                        }
                    }
                }

                // Right: OBS Audio Mixer & Live Noise Suppression
                Frame {
                    Layout.preferredWidth: 315
                    Layout.fillHeight: true
                    padding: 8
                    ColumnLayout {
                        anchors.fill: parent
                        spacing: 8
                        Label { text: qsTr("OBS Audio Mixer"); font.bold: true; font.pixelSize: 13 }

                        Label { text: qsTr("Microphone Input:"); font.pixelSize: 11 }
                        ComboBox {
                            Layout.fillWidth: true
                            model: studio.obsComboList("mic")
                            textRole: "name"
                            onActivated: if (currentIndex >= 0) studio.obsMicDevice = model[currentIndex].id
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            Slider { Layout.fillWidth: true; from: 0.0; to: 1.5; value: studio.obsMicVolume; onMoved: studio.obsMicVolume = value }
                            CheckBox { text: qsTr("Mute"); checked: studio.obsMicMuted; onToggled: studio.obsMicMuted = checked }
                        }

                        Label { text: qsTr("Desktop Audio Source:"); font.pixelSize: 11 }
                        ComboBox {
                            Layout.fillWidth: true
                            model: studio.obsComboList("desktop")
                            textRole: "name"
                            onActivated: if (currentIndex >= 0) studio.obsDesktopDevice = model[currentIndex].id
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            Slider { Layout.fillWidth: true; from: 0.0; to: 1.5; value: studio.obsDesktopVolume; onMoved: studio.obsDesktopVolume = value }
                            CheckBox { text: qsTr("Mute"); checked: studio.obsDesktopMuted; onToggled: studio.obsDesktopMuted = checked }
                        }

                        AudioDspPanel {
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            studioRef: studio
                            showPreviewBtn: false
                        }
                    }
                }
            }
        }
    }
}
