//! KDE Color Schemes, Themes, Icon Packs, KIO Service Menus / Plugins scanner,
//! and KDE Store (OCS) / curated package downloader.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdeThemePreset {
    pub id: String,
    pub name: String,
    pub source: String, // "builtin" | "kde-colors" | "installed"
    pub bg_color: String,
    pub surface_color: String,
    pub sidebar_color: String,
    pub accent_color: String,
    pub text_color: String,
    pub folder_color: String,
    pub is_dark: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceMenuPlugin {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String, // "Built-in" | "KDE Service Menu" | "KF6 Plugin"
    pub exec_cmd: String,
    pub desktop_path: String,
    pub mime_filter: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreInstallableItem {
    pub id: String,
    pub name: String,
    pub category: String, // "service" | "theme" | "icons" | "plugin"
    pub version: String,
    pub author: String,
    pub description: String,
    pub download_url: String,
    pub filename: String,
    pub installed: bool,
}

pub fn builtin_theme_presets() -> Vec<KdeThemePreset> {
    vec![
        KdeThemePreset {
            id: "garuda-teal".to_string(),
            name: "Garuda / KaaL Teal Dark".to_string(),
            source: "builtin".to_string(),
            bg_color: "#052329".to_string(),
            surface_color: "#072f37".to_string(),
            sidebar_color: "#041c21".to_string(),
            accent_color: "#00d4b8".to_string(),
            text_color: "#d8f5f1".to_string(),
            folder_color: "#0e8a7d".to_string(),
            is_dark: true,
        },
        KdeThemePreset {
            id: "breeze-dark".to_string(),
            name: "KDE Breeze Dark".to_string(),
            source: "builtin".to_string(),
            bg_color: "#1c1e24".to_string(),
            surface_color: "#24272f".to_string(),
            sidebar_color: "#1e2027".to_string(),
            accent_color: "#3daee9".to_string(),
            text_color: "#eff1f5".to_string(),
            folder_color: "#3daee9".to_string(),
            is_dark: true,
        },
        KdeThemePreset {
            id: "catppuccin-mocha".to_string(),
            name: "Catppuccin Mocha".to_string(),
            source: "builtin".to_string(),
            bg_color: "#181825".to_string(),
            surface_color: "#1e1e2e".to_string(),
            sidebar_color: "#11111b".to_string(),
            accent_color: "#89b4fa".to_string(),
            text_color: "#cdd6f4".to_string(),
            folder_color: "#89dceb".to_string(),
            is_dark: true,
        },
        KdeThemePreset {
            id: "nord-frost".to_string(),
            name: "Nordic Frost".to_string(),
            source: "builtin".to_string(),
            bg_color: "#242933".to_string(),
            surface_color: "#2e3440".to_string(),
            sidebar_color: "#1f242d".to_string(),
            accent_color: "#88c0d0".to_string(),
            text_color: "#eceff4".to_string(),
            folder_color: "#5e81ac".to_string(),
            is_dark: true,
        },
        KdeThemePreset {
            id: "win11-dark".to_string(),
            name: "Windows 11 Mica Dark".to_string(),
            source: "builtin".to_string(),
            bg_color: "#191919".to_string(),
            surface_color: "#202020".to_string(),
            sidebar_color: "#151515".to_string(),
            accent_color: "#60cdff".to_string(),
            text_color: "#f3f3f3".to_string(),
            folder_color: "#f4b942".to_string(),
            is_dark: true,
        },
        KdeThemePreset {
            id: "fluent-light".to_string(),
            name: "Fluent Breeze Light".to_string(),
            source: "builtin".to_string(),
            bg_color: "#f3f5f8".to_string(),
            surface_color: "#ffffff".to_string(),
            sidebar_color: "#e9edf3".to_string(),
            accent_color: "#0078d7".to_string(),
            text_color: "#1f2328".to_string(),
            folder_color: "#f59e0b".to_string(),
            is_dark: false,
        },
    ]
}

pub fn scan_kde_color_schemes() -> Vec<KdeThemePreset> {
    let mut presets = builtin_theme_presets();
    let mut dirs = Vec::new();
    if let Some(home) = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()) {
        dirs.push(home.join(".local/share/color-schemes"));
    }
    dirs.push(PathBuf::from("/usr/share/color-schemes"));

    let mut seen = HashSet::new();
    for dir in dirs {
        if !dir.is_dir() {
            continue;
        }
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("colors") {
                    if let Some(parsed) = parse_kde_colors_file(&p) {
                        if seen.insert(parsed.name.clone()) {
                            presets.push(parsed);
                        }
                    }
                }
            }
        }
    }
    presets
}

fn rgb_str_to_hex(val: &str) -> Option<String> {
    let nums: Vec<u8> = val
        .split(',')
        .filter_map(|p| p.trim().parse::<u8>().ok())
        .collect();
    if nums.len() >= 3 {
        Some(format!("#{:02x}{:02x}{:02x}", nums[0], nums[1], nums[2]))
    } else if val.trim().starts_with('#') {
        Some(val.trim().to_string())
    } else {
        None
    }
}

fn is_hex_dark(hex: &str) -> bool {
    let h = hex.trim_start_matches('#');
    if h.len() < 6 {
        return true;
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(30) as f32;
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(30) as f32;
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(30) as f32;
    (0.299 * r + 0.587 * g + 0.114 * b) < 128.0
}

fn parse_kde_colors_file(path: &Path) -> Option<KdeThemePreset> {
    let content = std::fs::read_to_string(path).ok()?;
    let mut name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("KDE Theme")
        .to_string();
    let mut bg = "#1c1e24".to_string();
    let mut surface = "#24272f".to_string();
    let mut sidebar = "#1e2027".to_string();
    let mut accent = "#3daee9".to_string();
    let mut text = "#eff1f5".to_string();

    let mut section = String::new();
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            section = t[1..t.len() - 1].to_string();
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        if section == "General" && k == "Name" && !v.is_empty() {
            name = v.to_string();
        } else if section == "Colors:Window" && k == "BackgroundNormal" {
            if let Some(h) = rgb_str_to_hex(v) {
                bg = h.clone();
                sidebar = h;
            }
        } else if section == "Colors:View" && k == "BackgroundNormal" {
            if let Some(h) = rgb_str_to_hex(v) {
                surface = h;
            }
        } else if section == "Colors:View" && k == "ForegroundNormal" {
            if let Some(h) = rgb_str_to_hex(v) {
                text = h;
            }
        } else if section == "Colors:Selection" && k == "BackgroundNormal" {
            if let Some(h) = rgb_str_to_hex(v) {
                accent = h;
            }
        }
    }

    let is_dark = is_hex_dark(&bg);
    Some(KdeThemePreset {
        id: format!(
            "kde:{}",
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("scheme")
        ),
        name,
        source: "kde-colors".to_string(),
        bg_color: bg,
        surface_color: surface,
        sidebar_color: sidebar,
        accent_color: accent.clone(),
        text_color: text,
        folder_color: accent,
        is_dark,
    })
}

pub fn scan_installed_icon_themes() -> Vec<String> {
    let mut roots = Vec::new();
    if let Some(home) = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()) {
        roots.push(home.join(".local/share/icons"));
        roots.push(home.join(".icons"));
    }
    roots.push(PathBuf::from("/usr/share/icons"));

    let mut themes = Vec::new();
    let mut seen = HashSet::new();
    for root in roots {
        if let Ok(rd) = std::fs::read_dir(&root) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() && p.join("index.theme").is_file() {
                    if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                        if name != "default" && name != "hicolor" && seen.insert(name.to_string()) {
                            themes.push(name.to_string());
                        }
                    }
                }
            }
        }
    }
    themes.sort();
    themes
}

pub fn default_enabled_service_ids() -> Vec<String> {
    vec![
        "builtin:compress_zip".to_string(),
        "builtin:extract_archive".to_string(),
        "builtin:set_folder_color".to_string(),
        "builtin:assign_rating".to_string(),
        "builtin:mount_iso".to_string(),
        "builtin:run_terminal".to_string(),
        "builtin:checksums".to_string(),
        "builtin:share_airdrop".to_string(),
        "builtin:open_studio".to_string(),
    ]
}

pub fn scan_service_menus_and_plugins(
    enabled_list: &[String],
    disabled_list: &[String],
) -> Vec<ServiceMenuPlugin> {
    let is_enabled = |id: &str| -> bool {
        if disabled_list.iter().any(|x| x == id) {
            return false;
        }
        if enabled_list.is_empty() {
            return true;
        }
        enabled_list.iter().any(|x| x == id) || !id.starts_with("builtin:")
    };

    let mut items = vec![
        ServiceMenuPlugin {
            id: "builtin:compress_zip".to_string(),
            name: "'Compress' to ZIP Archive".to_string(),
            description: "Compress selected files or folders into a .zip archive".to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:compress_zip".to_string(),
            desktop_path: String::new(),
            mime_filter: "*".to_string(),
            enabled: is_enabled("builtin:compress_zip"),
        },
        ServiceMenuPlugin {
            id: "builtin:extract_archive".to_string(),
            name: "'Extract' Archive Here".to_string(),
            description: "Extract .zip / .tar.gz / .tar.xz archives into a subfolder".to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:extract_archive".to_string(),
            desktop_path: String::new(),
            mime_filter: "archive".to_string(),
            enabled: is_enabled("builtin:extract_archive"),
        },
        ServiceMenuPlugin {
            id: "builtin:assign_rating".to_string(),
            name: "Assign 5-Star Rating & Tags".to_string(),
            description:
                "Rate files & folders 1–5 stars (persisted cross-filesystem including NTFS)"
                    .to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:assign_rating".to_string(),
            desktop_path: String::new(),
            mime_filter: "*".to_string(),
            enabled: is_enabled("builtin:assign_rating"),
        },
        ServiceMenuPlugin {
            id: "builtin:set_folder_color".to_string(),
            name: "Set Folder Color & Custom Icon".to_string(),
            description: "Customize folder tint/icon (.directory + KaaL metadata)".to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:set_folder_color".to_string(),
            desktop_path: String::new(),
            mime_filter: "inode/directory".to_string(),
            enabled: is_enabled("builtin:set_folder_color"),
        },
        ServiceMenuPlugin {
            id: "builtin:mount_iso".to_string(),
            name: "Mount / Unmount ISO & Disk Images".to_string(),
            description: "Loop-mount .iso/.img files via udisksctl without root".to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:mount_iso".to_string(),
            desktop_path: String::new(),
            mime_filter: "iso".to_string(),
            enabled: is_enabled("builtin:mount_iso"),
        },
        ServiceMenuPlugin {
            id: "builtin:run_terminal".to_string(),
            name: "Run in Konsole / Terminal Here".to_string(),
            description: "Open external terminal anchored to folder".to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:run_terminal".to_string(),
            desktop_path: String::new(),
            mime_filter: "*".to_string(),
            enabled: is_enabled("builtin:run_terminal"),
        },
        ServiceMenuPlugin {
            id: "builtin:checksums".to_string(),
            name: "Inspect & Compute MD5 / SHA-256".to_string(),
            description: "Open Dolphin-style metadata and cryptographic checksum inspector"
                .to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:checksums".to_string(),
            desktop_path: String::new(),
            mime_filter: "*".to_string(),
            enabled: is_enabled("builtin:checksums"),
        },
        ServiceMenuPlugin {
            id: "builtin:share_airdrop".to_string(),
            name: "Share via LAN Airdrop / LocalSend".to_string(),
            description: "Encrypted mDNS peer-to-peer transfer over local Wi-Fi/LAN".to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:share_airdrop".to_string(),
            desktop_path: String::new(),
            mime_filter: "*".to_string(),
            enabled: is_enabled("builtin:share_airdrop"),
        },
        ServiceMenuPlugin {
            id: "builtin:open_studio".to_string(),
            name: "Open in All-in-One Studio".to_string(),
            description: "Edit XLSX, DOCX, PPTX, PDF, EPUB, Images, or Video natively".to_string(),
            category: "Built-in".to_string(),
            exec_cmd: "kaal:open_studio".to_string(),
            desktop_path: String::new(),
            mime_filter: "*".to_string(),
            enabled: is_enabled("builtin:open_studio"),
        },
    ];

    // Scan Linux KDE Service Menus (KF6 + KF5)
    let mut service_dirs = Vec::new();
    if let Some(home) = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()) {
        service_dirs.push(home.join(".local/share/kio/servicemenus"));
        service_dirs.push(home.join(".local/share/kservices5/ServiceMenus"));
    }
    service_dirs.push(PathBuf::from("/usr/share/kio/servicemenus"));
    service_dirs.push(PathBuf::from("/usr/share/kservices5/ServiceMenus"));

    let mut seen_ids = HashSet::new();
    for dir in service_dirs {
        if !dir.is_dir() {
            continue;
        }
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("desktop") {
                    for mut svc in parse_desktop_service_menu(&p) {
                        if seen_ids.insert(svc.id.clone()) {
                            svc.enabled = !disabled_list.iter().any(|d| d == &svc.id);
                            items.push(svc);
                        }
                    }
                }
            }
        }
    }

    // Also scan native KF6 kfileitemaction plugins so users see installed Dolphin plugins
    for plugin_dir in [
        "/usr/lib/qt6/plugins/kf6/kfileitemaction",
        "/usr/lib64/qt6/plugins/kf6/kfileitemaction",
        "/usr/lib/x86_64-linux-gnu/qt6/plugins/kf6/kfileitemaction",
    ] {
        let pd = Path::new(plugin_dir);
        if pd.is_dir() {
            if let Ok(rd) = std::fs::read_dir(pd) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    if p.extension().and_then(|e| e.to_str()) == Some("so") {
                        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("plugin");
                        let id = format!("kf6:{}", stem);
                        if seen_ids.insert(id.clone()) {
                            items.push(ServiceMenuPlugin {
                                id: id.clone(),
                                name: format!("KF6 Plugin: {}", stem),
                                description: format!(
                                    "Detected system KDE FileItemAction plugin ({})",
                                    p.display()
                                ),
                                category: "KF6 Plugin".to_string(),
                                exec_cmd: String::new(),
                                desktop_path: p.to_string_lossy().to_string(),
                                mime_filter: "*".to_string(),
                                enabled: !disabled_list.iter().any(|d| d == &id),
                            });
                        }
                    }
                }
            }
        }
    }

    items
}

fn parse_desktop_service_menu(path: &Path) -> Vec<ServiceMenuPlugin> {
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut actions = Vec::new();
    let mut current_section = String::new();
    let mut name = String::new();
    let mut exec_cmd = String::new();
    let mut mime = "*".to_string();
    let file_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("svc");

    let flush = |sec: &str, nm: &str, ex: &str, mm: &str, out: &mut Vec<ServiceMenuPlugin>| {
        if !nm.is_empty() && !ex.is_empty() {
            let id = format!("kio:{}:{}", file_stem, sec);
            out.push(ServiceMenuPlugin {
                id,
                name: nm.to_string(),
                description: format!("KDE Service Menu action ({})", ex),
                category: "KDE Service Menu".to_string(),
                exec_cmd: ex.to_string(),
                desktop_path: path.to_string_lossy().to_string(),
                mime_filter: mm.to_string(),
                enabled: true,
            });
        }
    };

    for line in content.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            if current_section.starts_with("Desktop Action") {
                flush(&current_section, &name, &exec_cmd, &mime, &mut actions);
            }
            current_section = t[1..t.len() - 1].to_string();
            name.clear();
            exec_cmd.clear();
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        if current_section == "Desktop Entry" && k == "MimeType" && !v.is_empty() {
            mime = v.to_string();
        } else if current_section.starts_with("Desktop Action") {
            if k == "Name" {
                name = v.to_string();
            } else if k == "Exec" {
                exec_cmd = v.to_string();
            }
        }
    }
    if current_section.starts_with("Desktop Action") {
        flush(&current_section, &name, &exec_cmd, &mime, &mut actions);
    }
    actions
}

pub fn execute_service_action(exec_cmd: &str, target_paths: &[String]) -> Result<String> {
    if exec_cmd.is_empty() || target_paths.is_empty() {
        return Err(anyhow::anyhow!("No command or target selected"));
    }
    let first = &target_paths[0];
    let quoted_all = target_paths
        .iter()
        .map(|p| format!("'{}'", p.replace('\'', "'\\''")))
        .collect::<Vec<_>>()
        .join(" ");
    let quoted_one = format!("'{}'", first.replace('\'', "'\\''"));

    let mut cmd_str = exec_cmd
        .replace("%F", &quoted_all)
        .replace("%U", &quoted_all)
        .replace("%f", &quoted_one)
        .replace("%u", &quoted_one);

    if !exec_cmd.contains("%f")
        && !exec_cmd.contains("%F")
        && !exec_cmd.contains("%u")
        && !exec_cmd.contains("%U")
    {
        cmd_str = format!("{} {}", cmd_str, quoted_one);
    }

    #[cfg(unix)]
    {
        Command::new("sh").args(["-c", &cmd_str]).spawn()?;
    }
    #[cfg(windows)]
    {
        Command::new("cmd").args(["/C", &cmd_str]).spawn()?;
    }
    Ok(format!("Launched service action: {}", cmd_str))
}

pub fn fetch_kde_store_catalog(category: &str, query: &str) -> Vec<StoreInstallableItem> {
    let mut results = curated_store_catalog(category, query);

    // Query live KDE Store OCS v1 JSON API (non-fatal if offline)
    let cat_id = match category {
        "theme" => "112",   // Plasma Color Schemes
        "icons" => "132",   // Full Icon Themes
        "service" => "102", // Dolphin Service Menus
        _ => "102",
    };
    let encoded_q = query.trim().replace(' ', "+");
    let url = format!(
        "https://api.kde-look.org/ocs/v1/content/data?categories={}&search={}&pagesize=15&format=json",
        cat_id, encoded_q
    );

    if let Ok(out) = Command::new("curl")
        .args(["-fsSL", "--max-time", "5", &url])
        .output()
    {
        if out.status.success() {
            if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&out.stdout) {
                if let Some(arr) = val.get("data").and_then(|d| d.as_array()) {
                    for entry in arr {
                        let id = entry.get("id").and_then(|v| v.as_str()).unwrap_or("");
                        let name = entry.get("name").and_then(|v| v.as_str()).unwrap_or("");
                        let author = entry
                            .get("personid")
                            .and_then(|v| v.as_str())
                            .unwrap_or("KDE Store");
                        let version = entry
                            .get("version")
                            .and_then(|v| v.as_str())
                            .unwrap_or("1.0");
                        let desc = entry
                            .get("description")
                            .and_then(|v| v.as_str())
                            .unwrap_or("KDE Store Package")
                            .chars()
                            .take(140)
                            .collect::<String>();
                        let dl = entry
                            .get("downloadlink1")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        let fname = entry
                            .get("downloadname1")
                            .and_then(|v| v.as_str())
                            .unwrap_or("package.tar.gz");
                        if !id.is_empty() && !name.is_empty() && !dl.is_empty() {
                            results.push(StoreInstallableItem {
                                id: format!("ocs:{}", id),
                                name: name.to_string(),
                                category: category.to_string(),
                                version: version.to_string(),
                                author: author.to_string(),
                                description: desc.replace(['\n', '\r'], " "),
                                download_url: dl.to_string(),
                                filename: fname.to_string(),
                                installed: false,
                            });
                        }
                    }
                }
            }
        }
    }

    results
}

fn curated_store_catalog(category: &str, query: &str) -> Vec<StoreInstallableItem> {
    let q = query.trim().to_lowercase();
    let local_services_dir = directories::UserDirs::new()
        .map(|u| u.home_dir().join(".local/share/kio/servicemenus"))
        .unwrap_or_default();
    let local_colors_dir = directories::UserDirs::new()
        .map(|u| u.home_dir().join(".local/share/color-schemes"))
        .unwrap_or_default();

    let all = vec![
        StoreInstallableItem {
            id: "kaal-svc:mount-iso".to_string(),
            name: "Mount / Unmount ISO Service Menu (.desktop)".to_string(),
            category: "service".to_string(),
            version: "2.0.0".to_string(),
            author: "KaaL Project".to_string(),
            description: "Adds native KDE/Dolphin right-click Mount & Unmount ISO actions via udisksctl loop-setup.".to_string(),
            download_url: "kaal-builtin://servicemenu/mount-iso".to_string(),
            filename: "kaal-mount-iso.desktop".to_string(),
            installed: local_services_dir.join("kaal-mount-iso.desktop").exists(),
        },
        StoreInstallableItem {
            id: "kaal-svc:hash-verify".to_string(),
            name: "SHA-256 & MD5 Quick Verify Service Menu".to_string(),
            category: "service".to_string(),
            version: "2.0.0".to_string(),
            author: "KaaL Project".to_string(),
            description: "Installs KF6 KIO Service Menu for instant SHA-256/MD5 checksum verification in Dolphin & KaaL.".to_string(),
            download_url: "kaal-builtin://servicemenu/hash-verify".to_string(),
            filename: "kaal-checksums.desktop".to_string(),
            installed: local_services_dir.join("kaal-checksums.desktop").exists(),
        },
        StoreInstallableItem {
            id: "kaal-svc:clamscan".to_string(),
            name: "Virus Scan (ClamAV / ClamTK) Service Menu".to_string(),
            category: "service".to_string(),
            version: "2.0.0".to_string(),
            author: "KaaL Project".to_string(),
            description: "Right-click any file or USB drive folder to scan with clamscan/clamtk.".to_string(),
            download_url: "kaal-builtin://servicemenu/clamscan".to_string(),
            filename: "kaal-virus-scan.desktop".to_string(),
            installed: local_services_dir.join("kaal-virus-scan.desktop").exists(),
        },
        StoreInstallableItem {
            id: "kaal-svc:media-convert".to_string(),
            name: "FFmpeg Media Convert (MP4/WebP/MP3) Service Menu".to_string(),
            category: "service".to_string(),
            version: "2.0.0".to_string(),
            author: "KaaL Project".to_string(),
            description: "Quick right-click media transcode and audio extraction menu backed by ffmpeg.".to_string(),
            download_url: "kaal-builtin://servicemenu/media-convert".to_string(),
            filename: "kaal-media-convert.desktop".to_string(),
            installed: local_services_dir.join("kaal-media-convert.desktop").exists(),
        },
        StoreInstallableItem {
            id: "kaal-theme:garuda-teal".to_string(),
            name: "Garuda Dragon Teal KDE Color Scheme (.colors)".to_string(),
            category: "theme".to_string(),
            version: "2.0.0".to_string(),
            author: "KaaL Project".to_string(),
            description: "Installs Garuda-inspired Deep Teal KDE .colors file into ~/.local/share/color-schemes.".to_string(),
            download_url: "kaal-builtin://theme/garuda-teal".to_string(),
            filename: "KaalGarudaTeal.colors".to_string(),
            installed: local_colors_dir.join("KaalGarudaTeal.colors").exists(),
        },
        StoreInstallableItem {
            id: "kaal-theme:catppuccin-mocha".to_string(),
            name: "Catppuccin Mocha KDE Color Scheme (.colors)".to_string(),
            category: "theme".to_string(),
            version: "2.0.0".to_string(),
            author: "KaaL Project".to_string(),
            description: "Installs soothing pastel Catppuccin Mocha scheme to KDE color-schemes.".to_string(),
            download_url: "kaal-builtin://theme/catppuccin-mocha".to_string(),
            filename: "KaalCatppuccinMocha.colors".to_string(),
            installed: local_colors_dir.join("KaalCatppuccinMocha.colors").exists(),
        },
        StoreInstallableItem {
            id: "kaal-pkg:kde-plugins".to_string(),
            name: "Install Dolphin KF6 Plugins (kio-extras + dolphin-plugins)".to_string(),
            category: "plugin".to_string(),
            version: "System".to_string(),
            author: "Arch / Debian / Fedora Repo".to_string(),
            description: "Installs system KDE File Explorer plugins (git, mountiso, Dropbox, Nextcloud, thumbnails via kio-extras).".to_string(),
            download_url: "kaal-builtin://plugin/dolphin-plugins".to_string(),
            filename: "dolphin-plugins".to_string(),
            installed: Path::new("/usr/lib/qt6/plugins/kf6/kfileitemaction/mountisoaction.so").exists(),
        },
    ];

    all.into_iter()
        .filter(|i| {
            (category == "all" || i.category == category)
                && (q.is_empty()
                    || i.name.to_lowercase().contains(&q)
                    || i.description.to_lowercase().contains(&q))
        })
        .collect()
}

pub fn install_store_item(download_url: &str, category: &str, filename: &str) -> Result<String> {
    let home = directories::UserDirs::new()
        .map(|u| u.home_dir().to_path_buf())
        .ok_or_else(|| anyhow::anyhow!("Cannot resolve home directory"))?;

    if let Some(builtin) = download_url.strip_prefix("kaal-builtin://") {
        return install_builtin_bundle(&home, builtin);
    }

    // Real remote archive or .colors / .desktop file from KDE Store (OCS)
    let tmp_dir = std::env::temp_dir().join("kaal_store_dl");
    std::fs::create_dir_all(&tmp_dir)?;
    let safe_name = crate::utils::sanitize_filename(filename);
    let dest_file = tmp_dir.join(if safe_name.is_empty() {
        "kde_pkg.tar.gz"
    } else {
        &safe_name
    });

    let out = Command::new("curl")
        .args(["-fsSL", "-o"])
        .arg(&dest_file)
        .arg(download_url)
        .output()?;
    if !out.status.success() {
        return Err(anyhow::anyhow!(
            "Download failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    let target_dir = match category {
        "theme" => home.join(".local/share/color-schemes"),
        "icons" => home.join(".local/share/icons"),
        _ => home.join(".local/share/kio/servicemenus"),
    };
    std::fs::create_dir_all(&target_dir)?;

    let low = dest_file.to_string_lossy().to_lowercase();
    if low.ends_with(".colors") || low.ends_with(".desktop") {
        let final_p = target_dir.join(dest_file.file_name().unwrap());
        std::fs::copy(&dest_file, &final_p)?;
        return Ok(format!("Installed to {}", final_p.display()));
    } else if low.ends_with(".zip") {
        let _ = Command::new("unzip")
            .args(["-o"])
            .arg(&dest_file)
            .arg("-d")
            .arg(&target_dir)
            .output()?;
        return Ok(format!("Extracted archive to {}", target_dir.display()));
    } else {
        let _ = Command::new("tar")
            .args(["-xf"])
            .arg(&dest_file)
            .arg("-C")
            .arg(&target_dir)
            .output()?;
        return Ok(format!("Extracted package to {}", target_dir.display()));
    }
}

fn install_builtin_bundle(home: &Path, spec: &str) -> Result<String> {
    let svc_dir = home.join(".local/share/kio/servicemenus");
    let color_dir = home.join(".local/share/color-schemes");

    match spec {
        "servicemenu/mount-iso" => {
            std::fs::create_dir_all(&svc_dir)?;
            let p = svc_dir.join("kaal-mount-iso.desktop");
            let content = "[Desktop Entry]\nType=Service\nMimeType=application/x-cd-image;application/x-raw-disk-image;\nActions=MountISO;\n\n[Desktop Action MountISO]\nName=Mount ISO Image (udisksctl)\nIcon=media-optical\nExec=udisksctl loop-setup -f %f\n";
            std::fs::write(&p, content)?;
            Ok(format!("Installed {}", p.display()))
        }
        "servicemenu/hash-verify" => {
            std::fs::create_dir_all(&svc_dir)?;
            let p = svc_dir.join("kaal-checksums.desktop");
            let content = "[Desktop Entry]\nType=Service\nMimeType=application/octet-stream;\nActions=Sha256Sum;\n\n[Desktop Action Sha256Sum]\nName=Copy SHA-256 Checksum\nIcon=document-encrypt\nExec=sh -c 'sha256sum %f | tee \"%f.sha256\"'\n";
            std::fs::write(&p, content)?;
            Ok(format!("Installed {}", p.display()))
        }
        "servicemenu/clamscan" => {
            std::fs::create_dir_all(&svc_dir)?;
            let p = svc_dir.join("kaal-virus-scan.desktop");
            let content = "[Desktop Entry]\nType=Service\nMimeType=application/octet-stream;inode/directory;\nActions=ScanClam;\n\n[Desktop Action ScanClam]\nName=Scan for Viruses (ClamTK / ClamAV)\nIcon=security-high\nExec=sh -c 'command -v clamtk >/dev/null && clamtk %F || konsole -e clamscan -r %F'\n";
            std::fs::write(&p, content)?;
            Ok(format!("Installed {}", p.display()))
        }
        "servicemenu/media-convert" => {
            std::fs::create_dir_all(&svc_dir)?;
            let p = svc_dir.join("kaal-media-convert.desktop");
            let content = "[Desktop Entry]\nType=Service\nMimeType=video/*;audio/*;\nActions=ExtractMp3;\n\n[Desktop Action ExtractMp3]\nName=Extract Audio (.mp3 via FFmpeg)\nIcon=audio-x-generic\nExec=sh -c 'ffmpeg -y -i %f -vn -ab 192k \"%f.mp3\"'\n";
            std::fs::write(&p, content)?;
            Ok(format!("Installed {}", p.display()))
        }
        "theme/garuda-teal" => {
            std::fs::create_dir_all(&color_dir)?;
            let p = color_dir.join("KaalGarudaTeal.colors");
            let content = "[General]\nColorScheme=KaalGarudaTeal\nName=Kaal Garuda Teal\n\n[Colors:Window]\nBackgroundNormal=5,35,41\nForegroundNormal=216,245,241\n\n[Colors:View]\nBackgroundNormal=7,47,55\nForegroundNormal=216,245,241\n\n[Colors:Selection]\nBackgroundNormal=0,212,184\nForegroundNormal=4,28,33\n";
            std::fs::write(&p, content)?;
            Ok(format!("Installed KDE Color Scheme {}", p.display()))
        }
        "theme/catppuccin-mocha" => {
            std::fs::create_dir_all(&color_dir)?;
            let p = color_dir.join("KaalCatppuccinMocha.colors");
            let content = "[General]\nColorScheme=KaalCatppuccinMocha\nName=Kaal Catppuccin Mocha\n\n[Colors:Window]\nBackgroundNormal=24,24,37\nForegroundNormal=205,214,244\n\n[Colors:View]\nBackgroundNormal=30,30,46\nForegroundNormal=205,214,244\n\n[Colors:Selection]\nBackgroundNormal=137,180,250\nForegroundNormal=17,17,27\n";
            std::fs::write(&p, content)?;
            Ok(format!("Installed KDE Color Scheme {}", p.display()))
        }
        "plugin/dolphin-plugins" => {
            #[cfg(target_os = "linux")]
            {
                let cmd = if Path::new("/usr/bin/pacman").exists() {
                    "pkexec pacman -S --noconfirm --needed dolphin-plugins kio-extras ffmpegthumbs kdegraphics-thumbnailers"
                } else if Path::new("/usr/bin/apt-get").exists() {
                    "pkexec apt-get install -y dolphin-plugins kio-extras ffmpegthumbs"
                } else if Path::new("/usr/bin/dnf").exists() {
                    "pkexec dnf install -y dolphin-plugins kio-extras ffmpegthumbs"
                } else {
                    return Err(anyhow::anyhow!(
                        "Install dolphin-plugins and kio-extras using your distro package manager."
                    ));
                };
                let out = Command::new("sh").args(["-c", cmd]).output()?;
                if out.status.success() {
                    return Ok(
                        "Installed system KDE Dolphin plugins (dolphin-plugins + kio-extras)!"
                            .to_string(),
                    );
                }
                return Err(anyhow::anyhow!(
                    "Plugin install exited: {}",
                    String::from_utf8_lossy(&out.stderr)
                ));
            }
            #[cfg(not(target_os = "linux"))]
            {
                Err(anyhow::anyhow!("KDE KF6 plugins are Linux-only."))
            }
        }
        _ => Err(anyhow::anyhow!("Unknown built-in store spec: {}", spec)),
    }
}
