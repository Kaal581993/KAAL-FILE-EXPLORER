import QtQuick

QtObject {
    id: themeHelper

    property SystemPalette sysPalette: SystemPalette {
        colorGroup: SystemPalette.Active
    }

    property string themeMode: "system" // "system" | "light" | "dark" | "high_contrast"
    property string systemDetected: "dark"

    // v2.0.0 Custom / KDE Color Scheme Overrides
    property bool customThemeEnabled: false
    property string customBgColor: "#052329"
    property string customSurfaceColor: "#072f37"
    property string customSidebarColor: "#041c21"
    property string customAccentColor: "#00d4b8"
    property string customTextColor: "#d8f5f1"
    property string customFolderColor: "#0e8a7d"

    readonly property color parsedCustomBg: customBgColor
    readonly property bool customIsDark: (0.299 * parsedCustomBg.r + 0.587 * parsedCustomBg.g + 0.114 * parsedCustomBg.b) < 0.5

    readonly property bool paletteDark: (0.299 * sysPalette.window.r + 0.587 * sysPalette.window.g + 0.114 * sysPalette.window.b) < 0.5
    readonly property bool isHighContrast: !customThemeEnabled && themeMode === "high_contrast"
    readonly property bool isDark: {
        if (customThemeEnabled) return customIsDark
        if (themeMode === "dark" || themeMode === "high_contrast") return true
        if (themeMode === "light") return false
        return paletteDark || systemDetected === "dark"
    }

    readonly property color windowColor: customThemeEnabled ? customBgColor : (isHighContrast ? "#000000" : sysPalette.window)
    readonly property color baseColor: customThemeEnabled ? customSurfaceColor : sysPalette.base
    readonly property color alternateBaseColor: sysPalette.alternateBase
    readonly property color textColor: customThemeEnabled ? customTextColor : sysPalette.text
    readonly property color windowTextColor: customThemeEnabled ? customTextColor : sysPalette.windowText
    readonly property color buttonColor: sysPalette.button
    readonly property color buttonTextColor: sysPalette.buttonText
    readonly property color highlightColor: customThemeEnabled ? customAccentColor : sysPalette.highlight
    readonly property color highlightedTextColor: sysPalette.highlightedText

    readonly property color backgroundColor: customThemeEnabled ? customBgColor : (isHighContrast ? "#000000" : (isDark ? "#1c1e24" : "#f5f6f8"))
    readonly property color surfaceColor: customThemeEnabled ? customSurfaceColor : (isHighContrast ? "#0a0a0c" : (isDark ? "#24272f" : "#ffffff"))
    readonly property color sidebarColor: customThemeEnabled ? customSidebarColor : (isHighContrast ? "#050507" : (isDark ? "#1e2027" : "#eef0f4"))
    readonly property color primaryColor: customThemeEnabled ? customAccentColor : (isHighContrast ? "#38bdf8" : "#3daee9")
    readonly property color primaryDarkColor: customThemeEnabled ? Qt.darker(customAccentColor, 1.25) : "#0078d7"
    readonly property color textPrimaryColor: customThemeEnabled ? customTextColor : (isHighContrast ? "#ffffff" : (isDark ? "#eff1f5" : "#232629"))
    readonly property color textSecondaryColor: customThemeEnabled ? Qt.rgba(textPrimaryColor.r, textPrimaryColor.g, textPrimaryColor.b, 0.72) : (isHighContrast ? "#d4d4d8" : (isDark ? "#9aa3b2" : "#60666d"))
    readonly property color borderColor: customThemeEnabled ? Qt.rgba(primaryColor.r, primaryColor.g, primaryColor.b, 0.28) : (isHighContrast ? "#52525b" : (isDark ? "#353945" : "#dcdfe4"))
    readonly property color hoverColor: customThemeEnabled ? Qt.lighter(surfaceColor, isDark ? 1.18 : 0.94) : (isHighContrast ? "#1e293b" : (isDark ? "#2f333f" : "#e5e8ed"))
    readonly property color selectedColor: customThemeEnabled ? customAccentColor : "#3daee9"
    readonly property color selectedTextColor: "#ffffff"
    readonly property color folderColor: customThemeEnabled ? customFolderColor : primaryColor
    readonly property color errorColor: "#e53935"
    readonly property color warningColor: "#fb8c00"
    readonly property color successColor: "#43a047"
}
