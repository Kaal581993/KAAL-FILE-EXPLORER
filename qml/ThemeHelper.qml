import QtQuick

QtObject {
    id: themeHelper

    property SystemPalette sysPalette: SystemPalette {
        colorGroup: SystemPalette.Active
    }

    property string themeMode: "system" // "system" | "light" | "dark" | "high_contrast"
    property string systemDetected: "dark"

    readonly property bool paletteDark: (0.299 * sysPalette.window.r + 0.587 * sysPalette.window.g + 0.114 * sysPalette.window.b) < 0.5
    readonly property bool isHighContrast: themeMode === "high_contrast"
    readonly property bool isDark: {
        if (themeMode === "dark" || themeMode === "high_contrast") return true
        if (themeMode === "light") return false
        return paletteDark || systemDetected === "dark"
    }

    readonly property color windowColor: isHighContrast ? "#000000" : sysPalette.window
    readonly property color baseColor: sysPalette.base
    readonly property color alternateBaseColor: sysPalette.alternateBase
    readonly property color textColor: sysPalette.text
    readonly property color windowTextColor: sysPalette.windowText
    readonly property color buttonColor: sysPalette.button
    readonly property color buttonTextColor: sysPalette.buttonText
    readonly property color highlightColor: sysPalette.highlight
    readonly property color highlightedTextColor: sysPalette.highlightedText

    readonly property color backgroundColor: isHighContrast ? "#000000" : (isDark ? "#1c1e24" : "#f5f6f8")
    readonly property color surfaceColor: isHighContrast ? "#0a0a0c" : (isDark ? "#24272f" : "#ffffff")
    readonly property color sidebarColor: isHighContrast ? "#050507" : (isDark ? "#1e2027" : "#eef0f4")
    readonly property color primaryColor: isHighContrast ? "#38bdf8" : "#3daee9"
    readonly property color primaryDarkColor: "#0078d7"
    readonly property color textPrimaryColor: isHighContrast ? "#ffffff" : (isDark ? "#eff1f5" : "#232629")
    readonly property color textSecondaryColor: isHighContrast ? "#d4d4d8" : (isDark ? "#9aa3b2" : "#60666d")
    readonly property color borderColor: isHighContrast ? "#52525b" : (isDark ? "#353945" : "#dcdfe4")
    readonly property color hoverColor: isHighContrast ? "#1e293b" : (isDark ? "#2f333f" : "#e5e8ed")
    readonly property color selectedColor: "#3daee9"
    readonly property color selectedTextColor: "#ffffff"
    readonly property color errorColor: "#e53935"
    readonly property color warningColor: "#fb8c00"
    readonly property color successColor: "#43a047"
}
