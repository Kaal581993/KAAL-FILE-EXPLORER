//! Cross-platform system theme & icon pack detection and resolution

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct SystemAppearance {
    pub theme_mode: String,      // "dark" | "light" | "high_contrast"
    pub icon_theme_name: String, // e.g. "breeze-dark", "Papirus", "Adwaita"
}

pub struct IconResolver {
    pub icon_theme: String,
    pub is_dark: bool,
    search_roots: Vec<PathBuf>,
    cache: HashMap<String, String>,
}

impl IconResolver {
    pub fn new() -> Self {
        let info = detect_system_appearance();
        let search_roots =
            build_icon_search_roots(&info.icon_theme_name, info.theme_mode == "dark");
        Self {
            icon_theme: info.icon_theme_name,
            is_dark: info.theme_mode == "dark",
            search_roots,
            cache: HashMap::with_capacity(64),
        }
    }

    pub fn refresh(&mut self) {
        let info = detect_system_appearance();
        self.icon_theme = info.icon_theme_name;
        self.is_dark = info.theme_mode == "dark";
        self.search_roots = build_icon_search_roots(&self.icon_theme, self.is_dark);
        self.cache.clear();
    }

    /// Resolve an icon key using either the system icon pack ("system") or built-in KaaL gradient SVGs ("kaal").
    /// Uses direct `&str` cache lookup with zero allocation on cache hits (key cleared on theme refresh).
    pub fn resolve(&mut self, key: &str, mode: &str) -> String {
        if mode != "system" {
            return map_key_to_qrc(key);
        }

        if let Some(hit) = self.cache.get(key) {
            return hit.clone();
        }

        let candidates = map_key_to_xdg_names(key);
        let found = find_xdg_icon(&self.search_roots, &candidates)
            .map(|p| format!("file://{}", p.to_string_lossy()))
            .unwrap_or_else(|| map_key_to_qrc(key));

        self.cache.insert(key.to_string(), found.clone());
        found
    }
}

pub fn detect_system_appearance() -> SystemAppearance {
    #[cfg(target_os = "linux")]
    {
        detect_linux_appearance()
    }
    #[cfg(target_os = "macos")]
    {
        let dark = Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .to_lowercase()
                    .contains("dark")
            })
            .unwrap_or(false);
        SystemAppearance {
            theme_mode: if dark { "dark" } else { "light" }.to_string(),
            icon_theme_name: "macOS-System".to_string(),
        }
    }
    #[cfg(target_os = "windows")]
    {
        let dark = Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains("0x0"))
            .unwrap_or(false);
        SystemAppearance {
            theme_mode: if dark { "dark" } else { "light" }.to_string(),
            icon_theme_name: "Windows-System".to_string(),
        }
    }
}

#[cfg(target_os = "linux")]
fn detect_linux_appearance() -> SystemAppearance {
    let mut theme_mode = "light".to_string();
    let mut icon_theme = String::new();

    if let Some(home) = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()) {
        let kdeglobals = home.join(".config/kdeglobals");
        if let Ok(content) = std::fs::read_to_string(&kdeglobals) {
            let mut section = String::new();
            for line in content.lines() {
                let line = line.trim();
                if line.starts_with('[') && line.ends_with(']') {
                    section = line[1..line.len() - 1].to_string();
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    let k = k.trim();
                    let v = v.trim();
                    if section == "Icons" && k == "Theme" && !v.is_empty() {
                        icon_theme = v.to_string();
                    } else if section == "General" && k == "ColorScheme" {
                        let low = v.to_lowercase();
                        if low.contains("highcontrast") || low.contains("high-contrast") {
                            theme_mode = "high_contrast".to_string();
                        } else if low.contains("dark")
                            || low.contains("noir")
                            || low.contains("kaal")
                            || low.contains("shani")
                        {
                            theme_mode = "dark".to_string();
                        }
                    } else if section == "Colors:Window" && k == "BackgroundNormal" {
                        // Parse RGB e.g. "30,31,34"
                        let nums: Vec<f32> = v
                            .split(',')
                            .filter_map(|p| p.trim().parse::<f32>().ok())
                            .collect();
                        if nums.len() >= 3 {
                            let lum = (0.299 * nums[0] + 0.587 * nums[1] + 0.114 * nums[2]) / 255.0;
                            theme_mode = if lum < 0.5 { "dark" } else { "light" }.to_string();
                        }
                    }
                }
            }
        }

        if icon_theme.is_empty() {
            let gtk3 = home.join(".config/gtk-3.0/settings.ini");
            if let Ok(content) = std::fs::read_to_string(&gtk3) {
                for line in content.lines() {
                    if let Some((k, v)) = line.trim().split_once('=') {
                        if k.trim() == "gtk-icon-theme-name" && !v.trim().is_empty() {
                            icon_theme = v.trim().to_string();
                        } else if k.trim() == "gtk-application-prefer-dark-theme"
                            && (v.trim() == "1" || v.trim().eq_ignore_ascii_case("true"))
                        {
                            theme_mode = "dark".to_string();
                        }
                    }
                }
            }
        }
    }

    if icon_theme.is_empty() {
        if let Ok(out) = Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "icon-theme"])
            .output()
        {
            let s = String::from_utf8_lossy(&out.stdout)
                .trim()
                .trim_matches('\'')
                .to_string();
            if !s.is_empty() {
                icon_theme = s;
            }
        }
    }

    if icon_theme.is_empty() {
        icon_theme = if theme_mode == "dark" {
            "breeze-dark".to_string()
        } else {
            "breeze".to_string()
        };
    }

    SystemAppearance {
        theme_mode,
        icon_theme_name: icon_theme,
    }
}

fn build_icon_search_roots(theme_name: &str, is_dark: bool) -> Vec<PathBuf> {
    let mut theme_dirs = Vec::new();
    let mut base_dirs = Vec::new();

    if let Some(home) = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()) {
        base_dirs.push(home.join(".local/share/icons"));
        base_dirs.push(home.join(".icons"));
    }
    base_dirs.push(PathBuf::from("/usr/local/share/icons"));
    base_dirs.push(PathBuf::from("/usr/share/icons"));

    let mut themes = Vec::new();
    if !theme_name.is_empty() {
        themes.push(theme_name.to_string());
    }
    if is_dark {
        for t in [
            "breeze-dark",
            "Papirus-Dark",
            "Adwaita",
            "breeze",
            "hicolor",
        ] {
            if !themes.iter().any(|x| x == t) {
                themes.push(t.to_string());
            }
        }
    } else {
        for t in ["breeze", "Papirus", "Adwaita", "hicolor"] {
            if !themes.iter().any(|x| x == t) {
                themes.push(t.to_string());
            }
        }
    }

    for theme in themes {
        for base in &base_dirs {
            let p = base.join(&theme);
            if p.is_dir() {
                theme_dirs.push(p);
            }
        }
    }
    theme_dirs
}

fn find_xdg_icon(roots: &[PathBuf], names: &[&str]) -> Option<PathBuf> {
    const SUBDIRS: &[&str] = &[
        "places/64",
        "places/48",
        "places/32",
        "places/24",
        "places/22",
        "places/16",
        "mimetypes/64",
        "mimetypes/48",
        "mimetypes/32",
        "mimetypes/24",
        "mimetypes/22",
        "mimetypes/16",
        "devices/64",
        "devices/48",
        "devices/32",
        "devices/24",
        "devices/22",
        "actions/32",
        "actions/24",
        "actions/22",
        "actions/16",
        "apps/64",
        "apps/48",
        "apps/32",
        "scalable/places",
        "scalable/mimetypes",
        "scalable/devices",
        "scalable/actions",
        "scalable/apps",
        "64x64/places",
        "64x64/mimetypes",
        "64x64/apps",
        "48x48/places",
        "48x48/mimetypes",
        "48x48/apps",
        "32x32/actions",
        "24x24/actions",
    ];

    for root in roots {
        for name in names {
            for sub in SUBDIRS {
                for ext in ["svg", "png"] {
                    let cand = root.join(sub).join(format!("{}.{}", name, ext));
                    if cand.is_file() {
                        return Some(cand);
                    }
                }
            }
        }
    }
    None
}

fn map_key_to_xdg_names(key: &str) -> Vec<&'static str> {
    match key {
        "folder" => vec!["folder", "inode-directory"],
        "x-office-spreadsheet" => vec![
            "application-vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "application-vnd.ms-excel",
            "x-office-spreadsheet",
            "text-csv",
        ],
        "x-office-document" => vec![
            "application-vnd.openxmlformats-officedocument.wordprocessingml.document",
            "application-msword",
            "x-office-document",
            "application-rtf",
        ],
        "x-office-presentation" => vec![
            "application-vnd.openxmlformats-officedocument.presentationml.presentation",
            "application-vnd.ms-powerpoint",
            "x-office-presentation",
        ],
        "application-epub+zip" => vec![
            "application-epub+zip",
            "application-x-mobipocket-ebook",
            "text-x-generic",
        ],
        "text-markdown" => vec![
            "text-markdown",
            "text-x-markdown",
            "text-plain",
            "text-x-generic",
        ],
        "application-pdf" => vec!["application-pdf"],
        "image-x-generic" => vec!["image-x-generic", "image-png", "image-jpeg"],
        "video-x-generic" => vec!["video-x-generic", "video-mp4"],
        "audio-x-generic" => vec!["audio-x-generic", "audio-mpeg"],
        "package-x-generic" => vec![
            "package-x-generic",
            "application-zip",
            "application-x-archive",
        ],
        "application-x-executable" => vec!["application-x-executable", "application-x-shellscript"],
        "home" => vec!["user-home", "go-home"],
        "desktop" => vec!["user-desktop", "desktop"],
        "documents" => vec!["folder-documents", "folder-text"],
        "downloads" => vec!["folder-downloads", "folder-download"],
        "music" => vec!["folder-music", "folder-sound"],
        "pictures" => vec!["folder-pictures", "folder-images"],
        "videos" => vec!["folder-videos", "folder-video"],
        "trash" => vec!["user-trash", "trash-empty"],
        "network" => vec!["network-workgroup", "folder-network"],
        "drive-harddisk" => vec!["drive-harddisk"],
        "drive-removable" => vec!["drive-removable-media", "drive-removable-media-usb"],
        "sd-card" => vec!["media-flash-sd-mmc", "media-flash"],
        _ => vec!["text-x-generic", "text-plain"],
    }
}

fn map_key_to_qrc(key: &str) -> String {
    match key {
        "folder" => "qrc:/icons/folder.svg".to_string(),
        "x-office-spreadsheet" => "qrc:/icons/spreadsheet.svg".to_string(),
        "x-office-document" => "qrc:/icons/document.svg".to_string(),
        "x-office-presentation" => "qrc:/icons/presentation.svg".to_string(),
        "application-epub+zip" => "qrc:/icons/epub.svg".to_string(),
        "text-markdown" => "qrc:/icons/markdown.svg".to_string(),
        "application-pdf" => "qrc:/icons/application-pdf.svg".to_string(),
        "image-x-generic" => "qrc:/icons/image-x-generic.svg".to_string(),
        "video-x-generic" => "qrc:/icons/video-x-generic.svg".to_string(),
        "audio-x-generic" => "qrc:/icons/audio-x-generic.svg".to_string(),
        "package-x-generic" => "qrc:/icons/package-x-generic.svg".to_string(),
        "application-x-executable" => "qrc:/icons/application-x-executable.svg".to_string(),
        "home" => "qrc:/icons/home.svg".to_string(),
        "desktop" => "qrc:/icons/desktop.svg".to_string(),
        "documents" => "qrc:/icons/documents.svg".to_string(),
        "downloads" => "qrc:/icons/downloads.svg".to_string(),
        "music" => "qrc:/icons/music.svg".to_string(),
        "pictures" => "qrc:/icons/pictures.svg".to_string(),
        "videos" => "qrc:/icons/videos.svg".to_string(),
        "trash" => "qrc:/icons/trash.svg".to_string(),
        "network" => "qrc:/icons/network.svg".to_string(),
        "drive-harddisk" => "qrc:/icons/drive-harddisk.svg".to_string(),
        "drive-removable" => "qrc:/icons/drive-removable.svg".to_string(),
        "sd-card" => "qrc:/icons/sd-card.svg".to_string(),
        _ => "qrc:/icons/text-x-generic.svg".to_string(),
    }
}
