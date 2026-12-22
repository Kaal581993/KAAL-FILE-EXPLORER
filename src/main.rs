//! KaaL File Explorer - Universal Cross-Platform File Explorer with LAN Airdrop,
//! Dolphin Tools, System Cleaners, and All-in-One Viewer & Editor Studio.
//!
//! Uses qmetaobject 0.2 for Qt6/QML integration on Wayland, X11, macOS & Windows.

mod booster;
mod core;
mod fs;
mod network;
mod sharing;
mod studio;
mod tools;
mod utils;

use anyhow::Result;
use clap::Parser;
use core::{AppConfig, AppState, SortField, SortOrder, Theme};
use qmetaobject::prelude::*;
use qmetaobject::{QObjectPinned, SimpleListItem, SimpleListModel};
use serde::Deserialize;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::RwLock;
use tracing::{error, info, warn};
use utils::system_theme::{detect_system_appearance, IconResolver};

qrc!(qml_resources,
    "qml" as "/" {
        "main.qml",
        "FileView.qml",
        "FileItemDelegate.qml",
        "Sidebar.qml",
        "SharingPanel.qml",
        "TitleBar.qml",
        "LocationBar.qml",
        "SearchBar.qml",
        "StatusBar.qml",
        "SidebarItems.qml",
        "PlaceItem.qml",
        "DeviceItem.qml",
        "NetworkItem.qml",
        "TagItem.qml",
        "ThemeHelper.qml",
        "ExclusiveToolbar.qml",
        "PreferencesDialog.qml",
        "CacheCleanerDialog.qml",
        "LargeFilesDialog.qml",
        "AppUninstallerDialog.qml",
        "FileSearchDialog.qml",
        "StudioWindow.qml",
        "InspectorPanel.qml",
        "TerminalDrawer.qml",
        "BatchRenameDialog.qml",
        "DrivesManagerDialog.qml",
        "ToolbarConfigDialog.qml",
        "DownloadServicesDialog.qml",
        "ThemeEditorDialog.qml",
        "GitHubDialog.qml",
        "BoosterPalette.qml",
        "icons/app-icon.svg",
        "icons/application-pdf.svg",
        "icons/application-x-executable.svg",
        "icons/audio-x-generic.svg",
        "icons/back.svg",
        "icons/chevron-right.svg",
        "icons/cleaner.svg",
        "icons/close.svg",
        "icons/computer.svg",
        "icons/desktop.svg",
        "icons/document.svg",
        "icons/documents.svg",
        "icons/downloads.svg",
        "icons/drive-harddisk.svg",
        "icons/drive-removable.svg",
        "icons/edit-path.svg",
        "icons/epub.svg",
        "icons/folder.svg",
        "icons/forward.svg",
        "icons/home.svg",
        "icons/image-x-generic.svg",
        "icons/inspector.svg",
        "icons/kaaal-file-explorer.svg",
        "icons/large-files.svg",
        "icons/markdown.svg",
        "icons/maximize.svg",
        "icons/minimize.svg",
        "icons/music.svg",
        "icons/network.svg",
        "icons/package-x-generic.svg",
        "icons/phone.svg",
        "icons/pictures.svg",
        "icons/presentation.svg",
        "icons/refresh.svg",
        "icons/restore.svg",
        "icons/sd-card.svg",
        "icons/search.svg",
        "icons/settings.svg",
        "icons/share.svg",
        "icons/split-view.svg",
        "icons/spreadsheet.svg",
        "icons/studio.svg",
        "icons/tablet.svg",
        "icons/terminal.svg",
        "icons/text-x-generic.svg",
        "icons/trash.svg",
        "icons/uninstaller.svg",
        "icons/up.svg",
        "icons/videos.svg",
        "icons/video-x-generic.svg",
        "icons/view-compact.svg",
        "icons/view-grid.svg",
        "icons/view-list.svg",
    }
);

#[derive(Parser, Debug)]
#[command(
    name = "kaaal-file-explorer",
    version,
    about = "Universal Cross-Platform File Explorer with LAN Airdrop & All-in-One Studio"
)]
struct Args {
    /// Start in specific directory
    #[arg(short, long)]
    path: Option<String>,

    /// Optional directory, file, or file:// URI positional argument
    #[arg(value_name = "PATH")]
    target: Option<String>,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,

    /// Disable LAN sharing
    #[arg(long)]
    no_sharing: bool,

    /// Open a new window
    #[arg(long)]
    new_window: bool,

    /// File chooser mode
    #[arg(long)]
    chooser: bool,

    /// Custom config file
    #[arg(short, long)]
    config: Option<String>,

    /// Open initial panel or dialog (split, inspector, terminal, sharing, cache, large, uninstaller, search, preferences)
    #[arg(long)]
    panel: Option<String>,

    /// Run reproducible high-volume copy, low-TBW & optimal compression benchmark and exit
    #[arg(long)]
    bench_io: bool,

    /// Check GitHub Releases for a newer stable version and exit
    #[arg(long)]
    check_updates: bool,

    /// Download and install a newer stable release if available (use with --check-updates)
    #[arg(long)]
    apply_update: bool,

    /// Run headless background update checker / auto-updater daemon
    #[arg(long)]
    update_daemon: bool,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct FileListItem {
    pub name: QString,
    pub path: QString,
    pub isDir: bool,
    pub isSymlink: bool,
    pub size: i64,
    pub modified: i64,
    pub mimeType: QString,
    pub icon: QString,
    pub sizeText: QString,
    pub modifiedText: QString,
    pub createdText: QString,
    pub accessedText: QString,
    pub itemCountText: QString,
    pub rating: i32,
    pub folderColor: QString,
    pub fileTypeText: QString,
    pub previewImage: QString,
    pub permissions: QString,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct DeviceListItem {
    pub name: QString,
    pub label: QString,
    pub mountPoint: QString,
    pub devicePath: QString,
    pub totalSpace: f64,
    pub availableSpace: f64,
    pub spaceText: QString,
    pub fileSystem: QString,
    pub driveKind: QString,
    pub isRemovable: bool,
    pub isSdCard: bool,
    pub isMounted: bool,
    pub isNtfs: bool,
    pub readOnly: bool,
    pub driveModel: QString,
    pub healthStatus: QString,
    pub diagnosticHint: QString,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct PeerListItem {
    pub peerId: QString,
    pub name: QString,
    pub ip: QString,
    pub port: i32,
    pub deviceType: QString,
    pub status: QString,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct TransferListItem {
    pub transferId: QString,
    pub peerName: QString,
    pub direction: QString,
    pub status: QString,
    pub progress: f64,
    pub sizeText: QString,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct CacheListItem {
    pub name: QString,
    pub path: QString,
    pub category: QString,
    pub sizeBytes: i64,
    pub sizeText: QString,
    pub itemCount: i32,
    pub recommendation: QString,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct LargeFileListItem {
    pub name: QString,
    pub path: QString,
    pub parentDir: QString,
    pub extension: QString,
    pub sizeBytes: i64,
    pub sizeText: QString,
    pub modifiedText: QString,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct AppListItem {
    pub appId: QString,
    pub name: QString,
    pub source: QString,
    pub category: QString,
    pub sizeText: QString,
    pub description: QString,
    pub uninstallHint: QString,
    pub isUnused: bool,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct SearchListItem {
    pub name: QString,
    pub path: QString,
    pub parentDir: QString,
    pub isDir: bool,
    pub sizeText: QString,
    pub matchContext: QString,
    pub icon: QString,
}

#[allow(non_snake_case)]
#[derive(SimpleListItem, Default, Clone)]
pub struct BoosterListItem {
    pub kind: QString,
    pub badge: QString,
    pub title: QString,
    pub subtitle: QString,
    pub path: QString,
    pub targetPath: QString,
    pub sizeText: QString,
    pub actionId: QString,
    pub groupLabel: QString,
    pub sizeBytes: i64,
    pub isConflict: bool,
}

#[derive(Deserialize)]
struct PreferencesUpdate {
    theme_mode: Option<String>,
    icon_pack_mode: Option<String>,
    show_exclusive_toolbar: Option<bool>,
    exclusive_tools_csv: Option<String>,
    show_hidden: Option<bool>,
    single_click_open: Option<bool>,
    confirm_delete: Option<bool>,
    sharing_enabled: Option<bool>,
    large_file_min_mb: Option<i32>,
    icon_size: Option<i32>,
    sort_field: Option<String>,
    sort_order: Option<String>,
    dirs_first: Option<bool>,
    show_checkboxes: Option<bool>,
    auto_mount_removable: Option<bool>,
    card_show_item_count: Option<bool>,
    card_show_timestamps: Option<bool>,
    card_show_type: Option<bool>,
    card_show_rating: Option<bool>,
    folder_thumbnails: Option<bool>,
    toolbar_expanded: Option<bool>,
    active_toolbar_profile: Option<String>,
    custom_theme_enabled: Option<bool>,
    selected_kde_scheme: Option<String>,
    custom_bg_color: Option<String>,
    custom_surface_color: Option<String>,
    custom_sidebar_color: Option<String>,
    custom_accent_color: Option<String>,
    custom_text_color: Option<String>,
    custom_folder_color: Option<String>,
    auto_check_updates: Option<bool>,
    auto_update_enabled: Option<bool>,
    update_daemon_enabled: Option<bool>,
    update_check_interval_hours: Option<i32>,
}

#[derive(Deserialize)]
struct ImageEditRequest {
    src_path: String,
    dest_path: String,
    overlay_png: Option<String>,
    brightness: i32,
    contrast: f32,
    blur_sigma: f32,
    rotate_deg: i32,
    flip_h: bool,
    flip_v: bool,
    grayscale: bool,
    invert: bool,
}

#[derive(Deserialize)]
struct VideoEditRequest {
    src_path: String,
    dest_path: String,
    start_sec: f64,
    end_sec: f64,
    mute: bool,
    rotate_deg: i32,
    snapshot_only: bool,
}

#[derive(Deserialize)]
struct BatchRenameEntry {
    path: String,
    name: String,
}

#[derive(QObject, Default)]
struct AppBridge {
    base: qt_base_class!(trait QObject),

    current_path: qt_property!(QString; NOTIFY current_path_changed),
    secondary_path: qt_property!(QString; NOTIFY secondary_path_changed),
    show_hidden: qt_property!(bool; NOTIFY show_hidden_changed),
    filter_text: qt_property!(QString; NOTIFY filter_text_changed),
    item_count: qt_property!(i32; NOTIFY stats_changed),
    total_size_text: qt_property!(QString; NOTIFY stats_changed),
    free_space_text: qt_property!(QString; NOTIFY stats_changed),
    can_go_back: qt_property!(bool; NOTIFY history_changed),
    can_go_forward: qt_property!(bool; NOTIFY history_changed),
    sharing_enabled: qt_property!(bool; NOTIFY sharing_changed),
    connected_peers: qt_property!(i32; NOTIFY sharing_changed),
    peer_count: qt_property!(i32; NOTIFY peers_changed),
    clipboard_count: qt_property!(i32; NOTIFY clipboard_changed),
    clipboard_mode: qt_property!(QString; NOTIFY clipboard_changed),
    status_message: qt_property!(QString; NOTIFY status_message_changed),

    // Adaptive System Theme & Icon Pack + Preferences
    theme_mode: qt_property!(QString; NOTIFY appearance_changed),
    system_theme_detected: qt_property!(QString; NOTIFY appearance_changed),
    icon_pack_mode: qt_property!(QString; NOTIFY appearance_changed),
    system_icon_theme: qt_property!(QString; NOTIFY appearance_changed),
    show_exclusive_toolbar: qt_property!(bool; NOTIFY appearance_changed),
    exclusive_tools_csv: qt_property!(QString; NOTIFY appearance_changed),
    icon_size: qt_property!(i32; NOTIFY appearance_changed),
    single_click_open: qt_property!(bool; NOTIFY appearance_changed),
    confirm_delete: qt_property!(bool; NOTIFY appearance_changed),
    large_file_min_mb: qt_property!(i32; NOTIFY appearance_changed),
    sort_field: qt_property!(QString; NOTIFY sort_changed),
    sort_order: qt_property!(QString; NOTIFY sort_changed),
    dirs_first: qt_property!(bool; NOTIFY sort_changed),

    // v2.0.0 Explorer Card Metadata, Checkboxes, Ribbon & Theme Editor properties
    show_checkboxes: qt_property!(bool; NOTIFY appearance_changed),
    auto_mount_removable: qt_property!(bool; NOTIFY appearance_changed),
    card_show_item_count: qt_property!(bool; NOTIFY appearance_changed),
    card_show_timestamps: qt_property!(bool; NOTIFY appearance_changed),
    card_show_type: qt_property!(bool; NOTIFY appearance_changed),
    card_show_rating: qt_property!(bool; NOTIFY appearance_changed),
    folder_thumbnails: qt_property!(bool; NOTIFY appearance_changed),
    toolbar_expanded: qt_property!(bool; NOTIFY appearance_changed),
    active_toolbar_profile: qt_property!(QString; NOTIFY appearance_changed),
    custom_theme_enabled: qt_property!(bool; NOTIFY appearance_changed),
    selected_kde_scheme: qt_property!(QString; NOTIFY appearance_changed),
    custom_bg_color: qt_property!(QString; NOTIFY appearance_changed),
    custom_surface_color: qt_property!(QString; NOTIFY appearance_changed),
    custom_sidebar_color: qt_property!(QString; NOTIFY appearance_changed),
    custom_accent_color: qt_property!(QString; NOTIFY appearance_changed),
    custom_text_color: qt_property!(QString; NOTIFY appearance_changed),
    custom_folder_color: qt_property!(QString; NOTIFY appearance_changed),
    app_version: qt_property!(QString; CONST),
    github_signed_in: qt_property!(bool; NOTIFY github_changed),
    github_user: qt_property!(QString; NOTIFY github_changed),
    github_auth_source: qt_property!(QString; NOTIFY github_changed),
    keybindings_json: qt_property!(QString; NOTIFY keybindings_changed),
    auto_check_updates: qt_property!(bool; NOTIFY update_changed),
    auto_update_enabled: qt_property!(bool; NOTIFY update_changed),
    update_daemon_enabled: qt_property!(bool; NOTIFY update_changed),
    update_check_interval_hours: qt_property!(i32; NOTIFY update_changed),
    update_available: qt_property!(bool; NOTIFY update_changed),
    update_latest_version: qt_property!(QString; NOTIFY update_changed),
    update_release_url: qt_property!(QString; NOTIFY update_changed),
    update_release_notes: qt_property!(QString; NOTIFY update_changed),
    update_status_message: qt_property!(QString; NOTIFY update_changed),
    update_restart_required: qt_property!(bool; NOTIFY update_changed),
    update_checking: qt_property!(bool; NOTIFY update_changed),
    update_installing: qt_property!(bool; NOTIFY update_changed),
    obs_active: qt_property!(bool; NOTIFY obs_changed),
    obs_status_text: qt_property!(QString; NOTIFY obs_changed),
    obs_last_output: qt_property!(QString; NOTIFY obs_changed),
    obs_elapsed_secs: qt_property!(i32; NOTIFY obs_changed),
    booster_scanning: qt_property!(bool; NOTIFY booster_changed),
    booster_status_text: qt_property!(QString; NOTIFY booster_changed),
    booster_query_summary: qt_property!(QString; NOTIFY booster_changed),
    booster_has_plan: qt_property!(bool; NOTIFY booster_changed),
    booster_plan_count: qt_property!(i32; NOTIFY booster_changed),
    booster_can_undo: qt_property!(bool; NOTIFY booster_changed),

    // Tool summary counters
    cache_total_text: qt_property!(QString; NOTIFY tools_changed),
    cache_count: qt_property!(i32; NOTIFY tools_changed),
    large_files_count: qt_property!(i32; NOTIFY tools_changed),
    apps_count: qt_property!(i32; NOTIFY tools_changed),
    search_count: qt_property!(i32; NOTIFY tools_changed),
    studio_open_request_path: qt_property!(QString; NOTIFY studio_requested),
    startup_panel: qt_property!(QString; CONST),

    home_path: qt_property!(QString; CONST),
    desktop_path: qt_property!(QString; CONST),
    documents_path: qt_property!(QString; CONST),
    downloads_path: qt_property!(QString; CONST),
    music_path: qt_property!(QString; CONST),
    pictures_path: qt_property!(QString; CONST),
    videos_path: qt_property!(QString; CONST),
    os_name: qt_property!(QString; CONST),

    current_path_changed: qt_signal!(),
    secondary_path_changed: qt_signal!(),
    show_hidden_changed: qt_signal!(),
    filter_text_changed: qt_signal!(),
    stats_changed: qt_signal!(),
    history_changed: qt_signal!(),
    sharing_changed: qt_signal!(),
    peers_changed: qt_signal!(),
    clipboard_changed: qt_signal!(),
    status_message_changed: qt_signal!(),
    appearance_changed: qt_signal!(),
    sort_changed: qt_signal!(),
    tools_changed: qt_signal!(),
    studio_requested: qt_signal!(),
    github_changed: qt_signal!(),
    keybindings_changed: qt_signal!(),
    update_changed: qt_signal!(),
    obs_changed: qt_signal!(),
    booster_changed: qt_signal!(),

    navigate_to: qt_method!(
        fn navigate_to(&mut self, path: QString) {
            let target = path.to_string();
            self.navigate_internal(&target, true);
        }
    ),

    navigate_secondary: qt_method!(
        fn navigate_secondary(&mut self, path: QString) {
            let target = path.to_string();
            self.load_secondary_directory(&target);
        }
    ),

    go_back: qt_method!(
        fn go_back(&mut self) {
            if self.history_index > 0 {
                self.history_index -= 1;
                let target = self.history[self.history_index].clone();
                self.navigate_internal(&target, false);
            }
        }
    ),

    go_forward: qt_method!(
        fn go_forward(&mut self) {
            if self.history_index + 1 < self.history.len() {
                self.history_index += 1;
                let target = self.history[self.history_index].clone();
                self.navigate_internal(&target, false);
            }
        }
    ),

    go_up: qt_method!(
        fn go_up(&mut self) {
            let cur = PathBuf::from(self.current_path.to_string());
            if let Some(parent) = cur.parent() {
                let p = parent.to_string_lossy().to_string();
                if !p.is_empty() {
                    self.navigate_internal(&p, true);
                }
            }
        }
    ),

    go_back_or_up: qt_method!(
        fn go_back_or_up(&mut self) {
            if self.history_index > 0 {
                self.history_index -= 1;
                let target = self.history[self.history_index].clone();
                self.navigate_internal(&target, false);
            } else {
                let cur = PathBuf::from(self.current_path.to_string());
                if let Some(parent) = cur.parent() {
                    let p = parent.to_string_lossy().to_string();
                    if !p.is_empty() {
                        self.navigate_internal(&p, true);
                    }
                }
            }
        }
    ),

    go_up_secondary: qt_method!(
        fn go_up_secondary(&mut self) {
            let cur = PathBuf::from(self.secondary_path.to_string());
            if let Some(parent) = cur.parent() {
                let p = parent.to_string_lossy().to_string();
                if !p.is_empty() {
                    self.load_secondary_directory(&p);
                }
            }
        }
    ),

    go_home: qt_method!(
        fn go_home(&mut self) {
            let home = self.home_path.to_string();
            self.navigate_internal(&home, true);
        }
    ),

    refresh: qt_method!(
        fn refresh(&mut self) {
            let cur = self.current_path.to_string();
            self.load_directory(&cur);
            let sec = self.secondary_path.to_string();
            if !sec.is_empty() {
                self.load_secondary_directory(&sec);
            }
            self.refresh_devices();
            self.refresh_peers();
        }
    ),

    set_show_hidden: qt_method!(
        fn set_show_hidden(&mut self, show: bool) {
            if self.show_hidden != show {
                self.show_hidden = show;
                self.show_hidden_changed();
                self.app_config.general.show_hidden_files = show;
                self.persist_config();
                let cur = self.current_path.to_string();
                self.load_directory(&cur);
            }
        }
    ),

    set_filter: qt_method!(
        fn set_filter(&mut self, filter: QString) {
            self.filter_text = filter;
            self.filter_text_changed();
            self.apply_filter();
        }
    ),

    set_sort: qt_method!(
        fn set_sort(&mut self, field: QString, order: QString, dirs_first: bool) {
            self.sort_field = field;
            self.sort_order = order;
            self.dirs_first = dirs_first;
            self.sort_changed();
            self.sync_sort_to_config();
            self.persist_config();
            let cur = self.current_path.to_string();
            self.load_directory(&cur);
        }
    ),

    icon_for: qt_method!(
        fn icon_for(&mut self, key: QString) -> QString {
            let k = key.to_string();
            let mode = self.icon_pack_mode.to_string();
            if let Some(resolver) = &self.icon_resolver {
                resolver.borrow_mut().resolve(&k, &mode).into()
            } else {
                format!("qrc:/icons/{}.svg", k).into()
            }
        }
    ),

    refresh_system_theme: qt_method!(
        fn refresh_system_theme(&mut self) {
            let info = detect_system_appearance();
            self.system_theme_detected = info.theme_mode.into();
            self.system_icon_theme = info.icon_theme_name.into();
            if let Some(resolver) = &self.icon_resolver {
                resolver.borrow_mut().refresh();
            }
            self.appearance_changed();
            let cur = self.current_path.to_string();
            self.load_directory(&cur);
        }
    ),

    set_preferences_json: qt_method!(
        fn set_preferences_json(&mut self, json: QString) -> bool {
            let Ok(upd) = serde_json::from_str::<PreferencesUpdate>(&json.to_string()) else {
                self.set_status("Invalid preferences payload");
                return false;
            };
            if let Some(tm) = upd.theme_mode {
                self.app_config.appearance.theme = match tm.as_str() {
                    "light" => Theme::Light,
                    "dark" => Theme::Dark,
                    "high_contrast" => Theme::HighContrast,
                    _ => Theme::System,
                };
                self.theme_mode = tm.into();
            }
            if let Some(ip) = upd.icon_pack_mode {
                self.app_config.appearance.icon_pack = ip.clone();
                self.icon_pack_mode = ip.into();
            }
            if let Some(st) = upd.show_exclusive_toolbar {
                self.app_config.appearance.show_exclusive_toolbar = st;
                self.show_exclusive_toolbar = st;
            }
            if let Some(csv) = upd.exclusive_tools_csv {
                let list: Vec<String> = csv
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                self.app_config.appearance.exclusive_tools = list;
                self.exclusive_tools_csv = csv.into();
            }
            if let Some(sh) = upd.show_hidden {
                self.app_config.general.show_hidden_files = sh;
                self.show_hidden = sh;
                self.show_hidden_changed();
            }
            if let Some(sc) = upd.single_click_open {
                self.app_config.general.single_click_open = sc;
                self.single_click_open = sc;
            }
            if let Some(cd) = upd.confirm_delete {
                self.app_config.general.confirm_delete = cd;
                self.confirm_delete = cd;
            }
            if let Some(se) = upd.sharing_enabled {
                self.set_sharing_enabled(se);
                self.app_config.sharing.enabled = se;
            }
            if let Some(mb) = upd.large_file_min_mb {
                let clamped = mb.max(1);
                self.app_config.tools.large_file_min_mb = clamped as u64;
                self.large_file_min_mb = clamped;
            }
            if let Some(isz) = upd.icon_size {
                let clamped = isz.clamp(24, 160);
                self.app_config.appearance.icon_size = clamped as u32;
                self.icon_size = clamped;
            }
            if let Some(sf) = upd.sort_field {
                self.sort_field = sf.into();
            }
            if let Some(so) = upd.sort_order {
                self.sort_order = so.into();
            }
            if let Some(df) = upd.dirs_first {
                self.dirs_first = df;
            }
            if let Some(v) = upd.show_checkboxes {
                self.app_config.general.show_checkboxes = v;
                self.show_checkboxes = v;
            }
            if let Some(v) = upd.auto_mount_removable {
                self.app_config.general.auto_mount_removable = v;
                self.auto_mount_removable = v;
            }
            if let Some(v) = upd.card_show_item_count {
                self.app_config.appearance.card_show_item_count = v;
                self.card_show_item_count = v;
            }
            if let Some(v) = upd.card_show_timestamps {
                self.app_config.appearance.card_show_timestamps = v;
                self.card_show_timestamps = v;
            }
            if let Some(v) = upd.card_show_type {
                self.app_config.appearance.card_show_type = v;
                self.card_show_type = v;
            }
            if let Some(v) = upd.card_show_rating {
                self.app_config.appearance.card_show_rating = v;
                self.card_show_rating = v;
            }
            if let Some(v) = upd.folder_thumbnails {
                self.app_config.appearance.folder_thumbnails = v;
                self.folder_thumbnails = v;
            }
            if let Some(v) = upd.toolbar_expanded {
                self.app_config.appearance.toolbar_expanded = v;
                self.toolbar_expanded = v;
            }
            if let Some(v) = upd.active_toolbar_profile {
                self.app_config.appearance.active_toolbar_profile = v.clone();
                if let Some(prof) = self
                    .app_config
                    .appearance
                    .toolbar_profiles
                    .iter()
                    .find(|p| p.name == v)
                {
                    self.app_config.appearance.exclusive_tools = prof.tools.clone();
                    self.exclusive_tools_csv = prof.tools.join(",").into();
                }
                self.active_toolbar_profile = v.into();
            }
            if let Some(v) = upd.custom_theme_enabled {
                self.app_config.appearance.custom_theme_enabled = v;
                self.custom_theme_enabled = v;
            }
            if let Some(v) = upd.selected_kde_scheme {
                self.app_config.appearance.selected_kde_scheme = v.clone();
                self.selected_kde_scheme = v.into();
            }
            if let Some(v) = upd.custom_bg_color {
                self.app_config.appearance.custom_bg_color = v.clone();
                self.custom_bg_color = v.into();
            }
            if let Some(v) = upd.custom_surface_color {
                self.app_config.appearance.custom_surface_color = v.clone();
                self.custom_surface_color = v.into();
            }
            if let Some(v) = upd.custom_sidebar_color {
                self.app_config.appearance.custom_sidebar_color = v.clone();
                self.custom_sidebar_color = v.into();
            }
            if let Some(v) = upd.custom_accent_color {
                self.app_config.appearance.custom_accent_color = v.clone();
                self.custom_accent_color = v.into();
            }
            if let Some(v) = upd.custom_text_color {
                self.app_config.appearance.custom_text_color = v.clone();
                self.custom_text_color = v.into();
            }
            if let Some(v) = upd.custom_folder_color {
                self.app_config.appearance.custom_folder_color = v.clone();
                self.custom_folder_color = v.into();
            }
            if let Some(v) = upd.auto_check_updates {
                self.app_config.update.auto_check_updates = v;
                self.auto_check_updates = v;
            }
            if let Some(v) = upd.auto_update_enabled {
                self.app_config.update.auto_update_enabled = v;
                self.auto_update_enabled = v;
            }
            if let Some(v) = upd.update_check_interval_hours {
                let hrs = v.clamp(1, 720) as u32;
                self.app_config.update.update_check_interval_hours = hrs;
                self.update_check_interval_hours = hrs as i32;
            }
            if let Some(v) = upd.update_daemon_enabled {
                let changed = self.app_config.update.update_daemon_enabled != v;
                self.app_config.update.update_daemon_enabled = v;
                self.update_daemon_enabled = v;
                if changed {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = utils::updater::sync_systemd_updater_unit(v, &exe);
                    }
                }
            }
            self.sync_sort_to_config();
            self.persist_config();
            self.appearance_changed();
            self.sort_changed();
            self.update_changed();
            let cur = self.current_path.to_string();
            self.load_directory(&cur);
            let sec = self.secondary_path.to_string();
            if !sec.is_empty() {
                self.load_secondary_directory(&sec);
            }
            self.set_status("Preferences saved");
            true
        }
    ),

    open_item: qt_method!(
        fn open_item(&mut self, path: QString) {
            let p = path.to_string();
            let pb = PathBuf::from(&p);
            if pb.is_dir() {
                self.navigate_internal(&p, true);
            } else {
                open_with_os(&p).unwrap_or_else(|e| {
                    self.set_status(&format!("Failed to open {}: {}", p, e));
                });
            }
        }
    ),

    request_open_in_studio: qt_method!(
        fn request_open_in_studio(&mut self, path: QString) {
            self.studio_open_request_path = path;
            self.studio_requested();
        }
    ),

    open_terminal: qt_method!(
        fn open_terminal(&mut self, path: QString) {
            let dir = path.to_string();
            #[cfg(target_os = "linux")]
            {
                let terms = [
                    "konsole",
                    "kitty",
                    "alacritty",
                    "wezterm",
                    "gnome-terminal",
                    "xfce4-terminal",
                    "xterm",
                ];
                for term in terms {
                    let mut cmd = Command::new(term);
                    if term == "konsole" {
                        cmd.arg("--workdir").arg(&dir);
                    } else {
                        cmd.current_dir(&dir);
                    }
                    if cmd.spawn().is_ok() {
                        self.set_status(&format!("Opened terminal ({}) in {}", term, dir));
                        return;
                    }
                }
            }
            #[cfg(target_os = "macos")]
            {
                if Command::new("open")
                    .args(["-a", "Terminal", &dir])
                    .spawn()
                    .is_ok()
                {
                    self.set_status(&format!("Opened Terminal in {}", dir));
                    return;
                }
            }
            #[cfg(target_os = "windows")]
            {
                if Command::new("cmd")
                    .args([
                        "/C",
                        "start",
                        "cmd.exe",
                        "/K",
                        &format!("cd /d \"{}\"", dir),
                    ])
                    .spawn()
                    .is_ok()
                {
                    self.set_status(&format!("Opened cmd in {}", dir));
                    return;
                }
            }
            self.set_status(
                "No supported external terminal found — use the embedded Terminal drawer",
            );
        }
    ),

    run_terminal_cmd: qt_method!(
        fn run_terminal_cmd(&self, command_text: QString) -> QString {
            let cwd = PathBuf::from(self.current_path.to_string());
            tools::run_shell_command(&cwd, &command_text.to_string()).into()
        }
    ),

    create_folder: qt_method!(
        fn create_folder(&mut self, name: QString) -> bool {
            let folder_name = utils::sanitize_filename(&name.to_string());
            if folder_name.is_empty() {
                return false;
            }
            let target = PathBuf::from(self.current_path.to_string()).join(&folder_name);
            if let Some(rt) = &self.runtime {
                if let Some(state) = &self.app_state {
                    let res = rt.block_on(async {
                        state
                            .read()
                            .await
                            .file_system()
                            .read()
                            .await
                            .create_dir(&target)
                            .await
                    });
                    match res {
                        Ok(()) => {
                            let cur = self.current_path.to_string();
                            self.load_directory(&cur);
                            self.set_status(&format!("Created folder '{}'", folder_name));
                            return true;
                        }
                        Err(e) => {
                            self.set_status(&format!("Create folder failed: {}", e));
                        }
                    }
                }
            }
            false
        }
    ),

    create_file: qt_method!(
        fn create_file(&mut self, name: QString) -> bool {
            let file_name = utils::sanitize_filename(&name.to_string());
            if file_name.is_empty() {
                return false;
            }
            let target = PathBuf::from(self.current_path.to_string()).join(&file_name);
            match std::fs::write(&target, "") {
                Ok(()) => {
                    let cur = self.current_path.to_string();
                    self.load_directory(&cur);
                    self.set_status(&format!("Created file '{}'", file_name));
                    true
                }
                Err(e) => {
                    self.set_status(&format!("Create file failed: {}", e));
                    false
                }
            }
        }
    ),

    rename_item: qt_method!(
        fn rename_item(&mut self, old_path: QString, new_name: QString) -> bool {
            let old = PathBuf::from(old_path.to_string());
            let clean = utils::sanitize_filename(&new_name.to_string());
            if clean.is_empty() {
                return false;
            }
            if let Some(parent) = old.parent() {
                let dst = parent.join(&clean);
                if let Some(rt) = &self.runtime {
                    if let Some(state) = &self.app_state {
                        let res = rt.block_on(async {
                            state
                                .read()
                                .await
                                .file_system()
                                .read()
                                .await
                                .move_item(&old, &dst)
                                .await
                        });
                        match res {
                            Ok(()) => {
                                let cur = self.current_path.to_string();
                                self.load_directory(&cur);
                                self.set_status(&format!("Renamed to '{}'", clean));
                                return true;
                            }
                            Err(e) => self.set_status(&format!("Rename failed: {}", e)),
                        }
                    }
                }
            }
            false
        }
    ),

    batch_rename: qt_method!(
        fn batch_rename(
            &mut self,
            entries_json: QString,
            find_text: QString,
            replace_text: QString,
            prefix: QString,
            counter_start: i32,
        ) -> QString {
            let Ok(items) =
                serde_json::from_str::<Vec<BatchRenameEntry>>(&entries_json.to_string())
            else {
                return QString::from("Invalid selection data");
            };
            let find = find_text.to_string();
            let repl = replace_text.to_string();
            let pref = prefix.to_string();
            let mut renamed = 0usize;

            for (idx, item) in items.iter().enumerate() {
                let src = PathBuf::from(&item.path);
                let Some(parent) = src.parent() else {
                    continue;
                };
                let stem = src
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&item.name);
                let ext = src
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| format!(".{}", e))
                    .unwrap_or_default();

                let mut base = if find.is_empty() {
                    stem.to_string()
                } else {
                    stem.replace(&find, &repl)
                };
                if !pref.is_empty() {
                    base = format!("{}_{:03}_{}", pref, counter_start + idx as i32, base);
                }
                let new_name = format!("{}{}", utils::sanitize_filename(&base), ext);
                let dst = parent.join(&new_name);
                if dst != src && !dst.exists() && std::fs::rename(&src, &dst).is_ok() {
                    renamed += 1;
                }
            }

            let cur = self.current_path.to_string();
            self.load_directory(&cur);
            let msg = format!("Renamed {} item(s)", renamed);
            self.set_status(&msg);
            msg.into()
        }
    ),

    delete_item: qt_method!(
        fn delete_item(&mut self, path: QString, use_trash: bool) -> bool {
            self.delete_items(path, use_trash) > 0
        }
    ),

    delete_items: qt_method!(
        fn delete_items(&mut self, paths_joined: QString, use_trash: bool) -> i32 {
            let targets: Vec<PathBuf> = paths_joined
                .to_string()
                .lines()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect();
            if targets.is_empty() {
                return 0;
            }
            let mut deleted = 0i32;
            let mut last_err = String::new();
            if let (Some(rt), Some(state)) = (&self.runtime, &self.app_state) {
                let (ok_count, err) = rt.block_on(async {
                    let st = state.read().await;
                    let fs = st.file_system().read().await;
                    let mut count = 0i32;
                    let mut err_msg = String::new();
                    for target in &targets {
                        match fs.delete(target, use_trash).await {
                            Ok(()) => count += 1,
                            Err(e) => err_msg = e.to_string(),
                        }
                    }
                    (count, err_msg)
                });
                deleted = ok_count;
                last_err = err;
            }
            if deleted > 0 {
                let cur = self.current_path.to_string();
                self.load_directory(&cur);
                let sec = self.secondary_path.to_string();
                if !sec.is_empty() {
                    self.load_secondary_directory(&sec);
                }
                self.set_status(&if use_trash {
                    format!("Moved {} item(s) to Trash", deleted)
                } else {
                    format!("Deleted {} item(s) permanently", deleted)
                });
            } else if !last_err.is_empty() {
                self.set_status(&format!("Delete failed: {}", last_err));
            }
            deleted
        }
    ),

    duplicate_item: qt_method!(
        fn duplicate_item(&mut self, path: QString) -> bool {
            let src = PathBuf::from(path.to_string());
            if let (Some(parent), Some(name)) =
                (src.parent(), src.file_name().and_then(|n| n.to_str()))
            {
                if let Ok(dst) = utils::unique_filename(parent, name) {
                    if let Some(rt) = &self.runtime {
                        if let Some(state) = &self.app_state {
                            let res = rt.block_on(async {
                                state
                                    .read()
                                    .await
                                    .file_system()
                                    .read()
                                    .await
                                    .copy(&src, &dst, None)
                                    .await
                            });
                            match res {
                                Ok(()) => {
                                    let cur = self.current_path.to_string();
                                    self.load_directory(&cur);
                                    self.set_status("Duplicated item");
                                    return true;
                                }
                                Err(e) => self.set_status(&format!("Duplicate failed: {}", e)),
                            }
                        }
                    }
                }
            }
            false
        }
    ),

    transfer_to_pane: qt_method!(
        fn transfer_to_pane(
            &mut self,
            paths_joined: QString,
            dest_dir: QString,
            is_move: bool,
        ) -> bool {
            let dest = PathBuf::from(dest_dir.to_string());
            if !dest.is_dir() {
                self.set_status("Target pane directory is invalid");
                return false;
            }
            let paths: Vec<PathBuf> = paths_joined
                .to_string()
                .lines()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect();
            if paths.is_empty() {
                return false;
            }
            if let (Some(rt), Some(state)) = (&self.runtime, &self.app_state) {
                let res: Result<()> = rt.block_on(async {
                    let st = state.read().await;
                    let fs = st.file_system().read().await;
                    if is_move {
                        for src in &paths {
                            let name = src.file_name().and_then(|n| n.to_str()).unwrap_or("item");
                            let dst = utils::unique_filename(&dest, name)?;
                            fs.move_item(src, &dst).await?;
                        }
                    } else {
                        let _ = fs.copy_batch_greedy(paths.clone(), dest.clone(), false).await?;
                    }
                    Ok(())
                });
                match res {
                    Ok(()) => {
                        let cur = self.current_path.to_string();
                        self.load_directory(&cur);
                        let sec = self.secondary_path.to_string();
                        if !sec.is_empty() {
                            self.load_secondary_directory(&sec);
                        }
                        self.set_status(if is_move {
                            "Moved to other pane"
                        } else {
                            "Copied to other pane"
                        });
                        return true;
                    }
                    Err(e) => self.set_status(&format!("Pane transfer failed: {}", e)),
                }
            }
            false
        }
    ),

    compute_checksums: qt_method!(
        fn compute_checksums(&self, path: QString) -> QString {
            let p = PathBuf::from(path.to_string());
            if !p.is_file() {
                return QString::from("Folder or inaccessible path");
            }
            if let Some(rt) = &self.runtime {
                let res = rt.block_on(async {
                    let md5 = utils::compute_checksum(&p, utils::ChecksumAlgorithm::Md5).await?;
                    let sha256 =
                        utils::compute_checksum(&p, utils::ChecksumAlgorithm::Sha256).await?;
                    Ok::<String, anyhow::Error>(format!("MD5: {}\nSHA-256: {}", md5, sha256))
                });
                return res
                    .unwrap_or_else(|e| format!("Checksum error: {}", e))
                    .into();
            }
            QString::default()
        }
    ),

    read_preview_snippet: qt_method!(
        fn read_preview_snippet(&self, path: QString) -> QString {
            let p = PathBuf::from(path.to_string());
            if !p.is_file() {
                return QString::default();
            }
            match std::fs::read(&p) {
                Ok(bytes) => {
                    let slice = &bytes[..bytes.len().min(2048)];
                    if slice.contains(&0) {
                        QString::from("(Binary file — click 'Open in Studio' to inspect)")
                    } else {
                        String::from_utf8_lossy(slice).to_string().into()
                    }
                }
                Err(_) => QString::default(),
            }
        }
    ),

    set_clipboard: qt_method!(
        fn set_clipboard(&mut self, paths_joined: QString, mode: QString) {
            let raw = paths_joined.to_string();
            self.clipboard_paths = raw
                .lines()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect();
            self.clipboard_mode = mode;
            self.clipboard_count = self.clipboard_paths.len() as i32;
            self.clipboard_changed();
            self.set_status(&format!(
                "{} {} item(s)",
                self.clipboard_mode.to_string(),
                self.clipboard_count
            ));
        }
    ),

    paste_clipboard: qt_method!(
        fn paste_clipboard(&mut self) -> bool {
            if self.clipboard_paths.is_empty() {
                return false;
            }
            let dest_dir = PathBuf::from(self.current_path.to_string());
            let is_cut = self.clipboard_mode.to_string() == "cut";
            let paths = self.clipboard_paths.clone();

            if let (Some(rt), Some(state)) = (&self.runtime, &self.app_state) {
                let res: Result<Option<fs::CopyBatchStats>> = rt.block_on(async {
                    let st = state.read().await;
                    let fs = st.file_system().read().await;
                    if is_cut {
                        for src in &paths {
                            let name = src.file_name().and_then(|n| n.to_str()).unwrap_or("item");
                            let dst = utils::unique_filename(&dest_dir, name)?;
                            fs.move_item(src, &dst).await?;
                        }
                        Ok(None)
                    } else {
                        let mut uniq_pairs = Vec::new();
                        let mut has_collision = false;
                        for src in &paths {
                            let name = src.file_name().and_then(|n| n.to_str()).unwrap_or("item");
                            if dest_dir.join(name).exists() {
                                has_collision = true;
                            }
                            uniq_pairs.push((src, utils::unique_filename(&dest_dir, name)?));
                        }
                        if !has_collision {
                            let stats = fs.copy_batch_greedy(paths.clone(), dest_dir.clone(), false).await?;
                            Ok(Some(stats))
                        } else {
                            for (src, dst) in uniq_pairs {
                                fs.copy(src, &dst, None).await?;
                            }
                            Ok(None)
                        }
                    }
                });
                match res {
                    Ok(opt_stats) => {
                        if is_cut {
                            self.clipboard_paths.clear();
                            self.clipboard_count = 0;
                            self.clipboard_mode = QString::default();
                            self.clipboard_changed();
                        }
                        let cur = self.current_path.to_string();
                        self.load_directory(&cur);
                        if let Some(st) = opt_stats {
                            if st.files_reflinked > 0 {
                                self.set_status(&format!(
                                    "Paste complete: {} CoW reflink(s), 0 B SSD TBW in {} ms",
                                    st.files_reflinked, st.elapsed_ms
                                ));
                            } else {
                                self.set_status(&format!(
                                    "Paste complete ({} in {} ms)",
                                    utils::format_size(st.bytes_logical),
                                    st.elapsed_ms
                                ));
                            }
                        } else {
                            self.set_status("Paste complete");
                        }
                        return true;
                    }
                    Err(e) => self.set_status(&format!("Paste failed: {}", e)),
                }
            }
            false
        }
    ),

    set_sharing_enabled: qt_method!(
        fn set_sharing_enabled(&mut self, enabled: bool) {
            if let (Some(rt), Some(state)) = (&self.runtime, &self.app_state) {
                rt.block_on(async {
                    state
                        .read()
                        .await
                        .sharing_manager()
                        .write()
                        .await
                        .set_enabled(enabled)
                        .await;
                });
            }
            self.sharing_enabled = enabled;
            self.sharing_changed();
            self.set_status(if enabled {
                "LAN Sharing enabled"
            } else {
                "LAN Sharing disabled"
            });
        }
    ),

    refresh_peers: qt_method!(
        fn refresh_peers(&mut self) {
            if let (Some(rt), Some(state), Some(peers_model)) =
                (&self.runtime, &self.app_state, &self.peers_model)
            {
                let peers = rt.block_on(async {
                    state
                        .read()
                        .await
                        .network_discovery()
                        .read()
                        .await
                        .get_peers()
                        .await
                });
                let items: Vec<PeerListItem> = peers
                    .into_iter()
                    .map(|p| PeerListItem {
                        peerId: p.id.into(),
                        name: p.name.into(),
                        ip: p.ip.to_string().into(),
                        port: p.port as i32,
                        deviceType: format!("{:?}", p.device_type).to_lowercase().into(),
                        status: format!("{:?}", p.status).to_lowercase().into(),
                    })
                    .collect();
                self.peer_count = items.len() as i32;
                self.connected_peers = self.peer_count;
                peers_model.borrow_mut().reset_data(items);
                self.peers_changed();
                self.sharing_changed();
            }
        }
    ),

    send_files_to_peer: qt_method!(
        fn send_files_to_peer(&mut self, peer_id: QString, paths_joined: QString) -> QString {
            let pid = peer_id.to_string();
            let files: Vec<PathBuf> = paths_joined
                .to_string()
                .lines()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect();
            if files.is_empty() {
                self.set_status("Select files first before sending");
                return QString::from("No files selected");
            }
            if let (Some(rt), Some(state)) = (&self.runtime, &self.app_state) {
                let res = rt.block_on(async {
                    let st = state.read().await;
                    let peer = st.network_discovery().read().await.get_peer(&pid).await;
                    if let Some(peer) = peer {
                        st.sharing_manager()
                            .read()
                            .await
                            .send_files(&peer, files)
                            .await
                    } else {
                        Err(anyhow::anyhow!("Peer not found"))
                    }
                });
                match res {
                    Ok(id) => {
                        self.set_status(&format!("Started transfer {}", id));
                        self.refresh_transfers();
                        return id.into();
                    }
                    Err(e) => {
                        let msg = format!("Send failed: {}", e);
                        self.set_status(&msg);
                        return msg.into();
                    }
                }
            }
            QString::default()
        }
    ),

    refresh_devices: qt_method!(
        fn refresh_devices(&mut self) {
            if let (Some(rt), Some(state), Some(devices_model)) =
                (&self.runtime, &self.app_state, &self.devices_model)
            {
                let sd_devices = rt.block_on(async {
                    let st = state.read().await;
                    let fs = st.file_system().read().await;
                    let mon = fs.sd_health_monitor();
                    let mut mon_w = mon.write().await;
                    mon_w.scan_devices().await.unwrap_or_default()
                });

                let mut health_map = std::collections::HashMap::new();
                for sd in sd_devices {
                    if !sd.mount_point.is_empty() {
                        health_map.insert(sd.mount_point, format!("{:?}", sd.health.overall));
                    }
                }

                let partitions = fs::drives::detect_all_drives(&health_map);
                let items: Vec<DeviceListItem> = partitions
                    .into_iter()
                    .map(|p| DeviceListItem {
                        name: p.name.into(),
                        label: p.label.into(),
                        mountPoint: p.mount_point.into(),
                        devicePath: p.device_path.into(),
                        totalSpace: p.size_bytes as f64,
                        availableSpace: p.available_bytes as f64,
                        spaceText: p.space_text.into(),
                        fileSystem: p.fs_type.into(),
                        driveKind: p.drive_kind.into(),
                        isRemovable: p.is_removable,
                        isSdCard: p.is_sd_card,
                        isMounted: p.is_mounted,
                        isNtfs: p.is_ntfs,
                        readOnly: p.read_only,
                        driveModel: p.model.into(),
                        healthStatus: p.health_status.into(),
                        diagnosticHint: p.diagnostic_hint.into(),
                    })
                    .collect();
                devices_model.borrow_mut().reset_data(items);
            }
        }
    ),

    // =========================================================================
    // Cache Cleaner, Large Files Scanner, App Uninstaller, Recursive Search
    // =========================================================================
    scan_cache: qt_method!(
        fn scan_cache(&mut self) {
            let items = tools::scan_cache_locations();
            let total_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();
            let count = items.len() as i32;
            let mapped: Vec<CacheListItem> = items
                .into_iter()
                .map(|c| CacheListItem {
                    name: c.name.into(),
                    path: c.path.into(),
                    category: c.category.into(),
                    sizeBytes: c.size_bytes as i64,
                    sizeText: c.size_text.into(),
                    itemCount: c.item_count as i32,
                    recommendation: c.recommendation.into(),
                })
                .collect();
            if let Some(m) = &self.cache_model {
                m.borrow_mut().reset_data(mapped);
            }
            self.cache_count = count;
            self.cache_total_text = utils::format_size(total_bytes).into();
            self.tools_changed();
            self.set_status(&format!(
                "Scanned {} cache location(s) ({})",
                count,
                self.cache_total_text.to_string()
            ));
        }
    ),

    delete_cache_items: qt_method!(
        fn delete_cache_items(&mut self, paths_joined: QString) -> QString {
            let paths: Vec<String> = paths_joined
                .to_string()
                .lines()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
                .collect();
            if paths.is_empty() {
                return QString::from("No cache items selected");
            }
            let summary = tools::delete_cache_paths(&paths);
            self.scan_cache();
            let msg = if summary.errors.is_empty() {
                format!(
                    "Cleaned {} item(s) and freed {}",
                    summary.removed_count,
                    utils::format_size(summary.freed_bytes)
                )
            } else {
                format!(
                    "Cleaned {} item(s) ({} freed), {} error(s): {}",
                    summary.removed_count,
                    utils::format_size(summary.freed_bytes),
                    summary.errors.len(),
                    summary.errors[0]
                )
            };
            self.set_status(&msg);
            msg.into()
        }
    ),

    scan_large_files: qt_method!(
        fn scan_large_files(&mut self, root_path: QString, min_mb: i32) {
            let root = if root_path.to_string().trim().is_empty() {
                PathBuf::from(self.home_path.to_string())
            } else {
                PathBuf::from(root_path.to_string())
            };
            let min = min_mb.max(1) as u64;
            let found = tools::scan_large_files(&root, min, 250);
            let count = found.len() as i32;
            let mapped: Vec<LargeFileListItem> = found
                .into_iter()
                .map(|f| LargeFileListItem {
                    name: f.name.into(),
                    path: f.path.into(),
                    parentDir: f.parent_dir.into(),
                    extension: f.extension.into(),
                    sizeBytes: f.size_bytes as i64,
                    sizeText: f.size_text.into(),
                    modifiedText: f.modified_text.into(),
                })
                .collect();
            if let Some(m) = &self.large_files_model {
                m.borrow_mut().reset_data(mapped);
            }
            self.large_files_count = count;
            self.tools_changed();
            self.set_status(&format!(
                "Found {} file(s) >= {} MB in {}",
                count,
                min,
                root.display()
            ));
        }
    ),

    scan_unused_apps: qt_method!(
        fn scan_unused_apps(&mut self) {
            let apps = tools::scan_apps();
            let count = apps.len() as i32;
            let mapped: Vec<AppListItem> = apps
                .into_iter()
                .map(|a| AppListItem {
                    appId: a.id.into(),
                    name: a.name.into(),
                    source: a.source.into(),
                    category: a.category.into(),
                    sizeText: a.size_text.into(),
                    description: a.description.into(),
                    uninstallHint: a.uninstall_hint.into(),
                    isUnused: a.is_unused,
                })
                .collect();
            if let Some(m) = &self.apps_model {
                m.borrow_mut().reset_data(mapped);
            }
            self.apps_count = count;
            self.tools_changed();
            self.set_status(&format!("Scanned {} application/package entries", count));
        }
    ),

    uninstall_app: qt_method!(
        fn uninstall_app(&mut self, app_id: QString, source: QString) -> QString {
            let res = tools::uninstall_app_entry(&app_id.to_string(), &source.to_string());
            self.scan_unused_apps();
            match res {
                Ok(msg) => {
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Uninstall notice: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    search_files: qt_method!(
        fn search_files(
            &mut self,
            root_path: QString,
            query: QString,
            search_content: bool,
            type_filter: QString,
        ) {
            let root = if root_path.to_string().trim().is_empty() {
                PathBuf::from(self.current_path.to_string())
            } else {
                PathBuf::from(root_path.to_string())
            };
            let include_hidden = self.show_hidden;
            let max_res = self.app_config.tools.max_search_results;
            let mode = self.icon_pack_mode.to_string();
            let hits = tools::search_files_recursive(
                &root,
                &query.to_string(),
                search_content,
                &type_filter.to_string(),
                include_hidden,
                max_res,
            );
            let count = hits.len() as i32;
            let mapped: Vec<SearchListItem> = hits
                .into_iter()
                .map(|h| {
                    let icon_url = if let Some(resolver) = &self.icon_resolver {
                        resolver.borrow_mut().resolve(&h.icon_key, &mode)
                    } else {
                        format!("qrc:/icons/{}.svg", h.icon_key)
                    };
                    SearchListItem {
                        name: h.name.into(),
                        path: h.path.into(),
                        parentDir: h.parent_dir.into(),
                        isDir: h.is_dir,
                        sizeText: h.size_text.into(),
                        matchContext: h.match_context.into(),
                        icon: icon_url.into(),
                    }
                })
                .collect();
            if let Some(m) = &self.search_model {
                m.borrow_mut().reset_data(mapped);
            }
            self.search_count = count;
            self.tools_changed();
            self.set_status(&format!("Search found {} matching item(s)", count));
        }
    ),

    // =========================================================================
    // All-in-One Studio API
    // =========================================================================
    open_studio: qt_method!(
        fn open_studio(&self, path: QString) -> QString {
            let p = PathBuf::from(path.to_string());
            let payload = studio::open_in_studio(&p);
            serde_json::to_string(&payload).unwrap_or_default().into()
        }
    ),

    save_studio: qt_method!(
        fn save_studio(&mut self, path: QString, payload_json: QString) -> QString {
            let p = PathBuf::from(path.to_string());
            match studio::save_studio_payload(&p, &payload_json.to_string()) {
                Ok(msg) => {
                    let cur = self.current_path.to_string();
                    self.load_directory(&cur);
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Save error: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    render_markdown: qt_method!(
        fn render_markdown(&self, md: QString) -> QString {
            studio::markdown_to_html(&md.to_string()).into()
        }
    ),

    preview_video_frame: qt_method!(
        fn preview_video_frame(&self, path: QString, sec: f64) -> QString {
            studio::extract_video_frame(Path::new(&path.to_string()), sec).into()
        }
    ),

    preview_video_strip: qt_method!(
        fn preview_video_strip(&self, path: QString, duration_sec: f64) -> QString {
            let frames = studio::extract_video_strip(Path::new(&path.to_string()), duration_sec, 6);
            serde_json::to_string(&frames).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    save_image_edit: qt_method!(
        fn save_image_edit(&mut self, req_json: QString) -> QString {
            let Ok(req) = serde_json::from_str::<ImageEditRequest>(&req_json.to_string()) else {
                return QString::from("Invalid image edit request");
            };
            let ov_pb = req
                .overlay_png
                .as_deref()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from);
            let res = studio::process_image_edit(
                Path::new(&req.src_path),
                Path::new(&req.dest_path),
                ov_pb.as_deref(),
                req.brightness,
                req.contrast,
                req.blur_sigma,
                req.rotate_deg,
                req.flip_h,
                req.flip_v,
                req.grayscale,
                req.invert,
            );
            match res {
                Ok(msg) => {
                    let cur = self.current_path.to_string();
                    self.load_directory(&cur);
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Image save error: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    save_video_edit: qt_method!(
        fn save_video_edit(&mut self, req_json: QString) -> QString {
            let Ok(req) = serde_json::from_str::<VideoEditRequest>(&req_json.to_string()) else {
                return QString::from("Invalid video edit request");
            };
            let res = studio::process_video_edit(
                Path::new(&req.src_path),
                Path::new(&req.dest_path),
                req.start_sec,
                req.end_sec,
                req.mute,
                req.rotate_deg,
                req.snapshot_only,
            );
            match res {
                Ok(msg) => {
                    let cur = self.current_path.to_string();
                    self.load_directory(&cur);
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Video export error: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    temp_overlay_path: qt_method!(
        fn temp_overlay_path(&self) -> QString {
            std::env::temp_dir()
                .join("kaal_studio_overlay.png")
                .to_string_lossy()
                .to_string()
                .into()
        }
    ),

    temp_preview_path: qt_method!(
        fn temp_preview_path(&self, ext: QString) -> QString {
            let clean_ext = ext.to_string().trim_start_matches('.').to_string();
            let suffix = if clean_ext.is_empty() { "wav".to_string() } else { clean_ext };
            std::env::temp_dir()
                .join(format!("kaal_studio_preview.{}", suffix))
                .to_string_lossy()
                .to_string()
                .into()
        }
    ),

    analyze_audio: qt_method!(
        fn analyze_audio(&self, path: QString) -> QString {
            let info = studio::analyze_audio_file(Path::new(&path.to_string()));
            serde_json::to_string(&info).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    save_audio_edit: qt_method!(
        fn save_audio_edit(&mut self, req_json: QString) -> QString {
            let Ok(req) = serde_json::from_str::<studio::AudioEditRequest>(&req_json.to_string())
            else {
                return QString::from("Invalid audio edit request");
            };
            match studio::process_audio_edit(&req) {
                Ok(msg) => {
                    if !req.preview_only {
                        let cur = self.current_path.to_string();
                        self.load_directory(&cur);
                    }
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Audio export error: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    save_video_edit_v2: qt_method!(
        fn save_video_edit_v2(&mut self, req_json: QString) -> QString {
            let Ok(req) =
                serde_json::from_str::<studio::VideoEditRequestV2>(&req_json.to_string())
            else {
                return QString::from("Invalid video edit v2 request");
            };
            match studio::process_video_edit_v2(&req) {
                Ok(msg) => {
                    if !req.preview_only {
                        let cur = self.current_path.to_string();
                        self.load_directory(&cur);
                    }
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Video export error: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    obs_list_devices_json: qt_method!(
        fn obs_list_devices_json(&self) -> QString {
            let devs = studio::obs::enumerate_obs_devices();
            serde_json::to_string(&devs).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    obs_load_scenes_json: qt_method!(
        fn obs_load_scenes_json(&self) -> QString {
            let scenes = studio::obs::load_obs_scenes();
            serde_json::to_string(&scenes).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    obs_save_scenes_json: qt_method!(
        fn obs_save_scenes_json(&mut self, json: QString) -> bool {
            let Ok(scenes) = serde_json::from_str::<Vec<studio::obs::ObsScene>>(&json.to_string())
            else {
                return false;
            };
            studio::obs::save_obs_scenes(&scenes).is_ok()
        }
    ),

    obs_start_capture: qt_method!(
        fn obs_start_capture(&mut self, req_json: QString) -> QString {
            let Ok(req) =
                serde_json::from_str::<studio::obs::ObsCaptureRequest>(&req_json.to_string())
            else {
                return QString::from("Invalid OBS capture request");
            };
            let res = {
                let Ok(mut guard) = self.obs_session.lock() else {
                    return QString::from("OBS session lock error");
                };
                guard.start(&req)
            };
            match res {
                Ok(st) => {
                    self.sync_obs_status(&st);
                    st.status_message.into()
                }
                Err(e) => {
                    let msg = format!("OBS start error: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    obs_stop_capture: qt_method!(
        fn obs_stop_capture(&mut self) -> QString {
            let res = {
                let Ok(mut guard) = self.obs_session.lock() else {
                    return QString::from("OBS session lock error");
                };
                guard.stop()
            };
            match res {
                Ok(st) => {
                    self.sync_obs_status(&st);
                    let cur = self.current_path.to_string();
                    self.load_directory(&cur);
                    st.status_message.into()
                }
                Err(e) => {
                    let msg = format!("OBS stop error: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    obs_poll_status: qt_method!(
        fn obs_poll_status(&mut self) -> QString {
            let st = {
                let Ok(mut guard) = self.obs_session.lock() else {
                    return QString::from("{}");
                };
                guard.status()
            };
            self.sync_obs_status(&st);
            serde_json::to_string(&st).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    obs_take_screenshot: qt_method!(
        fn obs_take_screenshot(&mut self, display_input: QString, dest_path: QString) -> QString {
            match studio::obs::take_obs_screenshot(
                &display_input.to_string(),
                Path::new(&dest_path.to_string()),
            ) {
                Ok(msg) => {
                    let cur = self.current_path.to_string();
                    self.load_directory(&cur);
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Screenshot error: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    // =========================================================================
    // v2.0.0: Drives/NTFS/Script, Ratings, Folder Style, Archives, KDE Themes/Services, Toolbars
    // =========================================================================
    get_drives_json: qt_method!(
        fn get_drives_json(&mut self) -> QString {
            let health_map = std::collections::HashMap::new();
            let list = fs::drives::detect_all_drives(&health_map);
            serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    mount_drive: qt_method!(
        fn mount_drive(&mut self, device_path: QString, fs_type: QString) -> QString {
            let dev = device_path.to_string();
            let fst = fs_type.to_string();
            let res = fs::drives::mount_partition(&dev, &fst);
            self.refresh_devices();
            match res {
                Ok(msg) => {
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("ERROR: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    unmount_drive: qt_method!(
        fn unmount_drive(&mut self, device_path: QString, eject_disk: bool) -> QString {
            let dev = device_path.to_string();
            let res = fs::drives::unmount_partition(&dev, eject_disk);
            self.refresh_devices();
            match res {
                Ok(msg) => {
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("ERROR: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    fix_ntfs_and_mount: qt_method!(
        fn fix_ntfs_and_mount(&mut self, device_path: QString) -> QString {
            let dev = device_path.to_string();
            let res = fs::drives::fix_ntfs_and_mount(&dev);
            self.refresh_devices();
            match res {
                Ok(msg) => {
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("ERROR: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    diagnose_drive: qt_method!(
        fn diagnose_drive(&self, device_path: QString) -> QString {
            fs::drives::run_drive_diagnostics(&device_path.to_string()).into()
        }
    ),

    run_drive_error_script: qt_method!(
        fn run_drive_error_script(&mut self, device_path: QString, action: QString) -> QString {
            let dev = device_path.to_string();
            let act = if action.to_string().is_empty() {
                "diagnose".to_string()
            } else {
                action.to_string()
            };
            #[cfg(unix)]
            {
                let script_src = include_str!("../scripts/drive-health-recover.sh");
                let mut child_cmd = Command::new("bash");
                child_cmd
                    .args(["-s", "--", &dev, &act])
                    .stdin(std::process::Stdio::piped())
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped());
                if let Ok(mut child) = child_cmd.spawn() {
                    if let Some(mut stdin) = child.stdin.take() {
                        use std::io::Write;
                        let _ = stdin.write_all(script_src.as_bytes());
                    }
                    if let Ok(out) = child.wait_with_output() {
                        self.refresh_devices();
                        let combined = format!(
                            "{}{}",
                            String::from_utf8_lossy(&out.stdout),
                            String::from_utf8_lossy(&out.stderr)
                        );
                        return combined.into();
                    }
                }
            }
            fs::drives::run_drive_diagnostics(&dev).into()
        }
    ),

    set_item_rating: qt_method!(
        fn set_item_rating(&mut self, path: QString, rating: i32) -> bool {
            let p = path.to_string();
            let clamped = rating.clamp(0, 5);
            if let Err(e) = self.metadata_store.set_rating(&p, clamped) {
                self.set_status(&format!("Rating save error: {}", e));
                return false;
            }
            for item in &mut self.all_entries {
                if item.path.to_string() == p {
                    item.rating = clamped;
                }
            }
            self.apply_filter();
            self.set_status(&format!("Set rating to {} star(s)", clamped));
            true
        }
    ),

    set_folder_style: qt_method!(
        fn set_folder_style(
            &mut self,
            path: QString,
            hex_color: QString,
            custom_icon: QString,
        ) -> bool {
            let p = path.to_string();
            let color = hex_color.to_string();
            let icon = custom_icon.to_string();
            if let Err(e) = self.metadata_store.set_folder_style(&p, &color, &icon) {
                self.set_status(&format!("Folder style error: {}", e));
                return false;
            }
            let cur = self.current_path.to_string();
            self.load_directory(&cur);
            self.set_status("Updated folder color & icon");
            true
        }
    ),

    compress_items: qt_method!(
        fn compress_items(&mut self, paths_joined: QString, archive_name: QString) -> QString {
            self.compress_items_optimal(paths_joined, archive_name, QString::from("zip"))
        }
    ),

    compress_items_optimal: qt_method!(
        fn compress_items_optimal(
            &mut self,
            paths_joined: QString,
            archive_name: QString,
            format: QString,
        ) -> QString {
            let sources: Vec<PathBuf> = paths_joined
                .to_string()
                .lines()
                .filter(|s| !s.trim().is_empty())
                .map(PathBuf::from)
                .collect();
            if sources.is_empty() {
                return QString::from("No files selected");
            }
            let fmt = format.to_string().to_lowercase();
            let use_zst = fmt == "zst" || fmt == "tar.zst" || fmt == "tzst";
            let ext = if use_zst { ".tar.zst" } else { ".zip" };

            let base_dir = PathBuf::from(self.current_path.to_string());
            let mut raw_name = utils::sanitize_filename(&archive_name.to_string());
            if raw_name.is_empty() {
                raw_name = sources[0]
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("archive")
                    .to_string();
            }
            if !raw_name.to_lowercase().ends_with(ext) {
                raw_name.push_str(ext);
            }
            let Ok(dest) = utils::unique_filename(&base_dir, &raw_name) else {
                return QString::from("Could not generate archive filename");
            };
            let res = if use_zst {
                utils::compress_paths_optimal_zst(&sources, &dest)
            } else {
                utils::compress_paths_to_zip_with_stats(&sources, &dest)
            };
            match res {
                Ok(stats) => {
                    let cur = self.current_path.to_string();
                    self.load_directory(&cur);
                    let fname = stats
                        .archive_path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy();
                    let msg = format!(
                        "Created {} ({} → {}, {:.1}% ratio, saved {} TBW in {} ms)",
                        fname,
                        utils::format_size(stats.input_bytes),
                        utils::format_size(stats.output_bytes),
                        stats.ratio_pct,
                        utils::format_size(stats.tbw_saved_bytes),
                        stats.elapsed_ms
                    );
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Compression failed: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    extract_archive: qt_method!(
        fn extract_archive(&mut self, path: QString) -> QString {
            let src = PathBuf::from(path.to_string());
            let parent = src.parent().unwrap_or_else(|| Path::new("."));
            let stem = src
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("extracted")
                .trim_end_matches(".tar");
            let Ok(dest_dir) = utils::unique_filename(parent, stem) else {
                return QString::from("Could not resolve extraction folder");
            };
            match utils::extract_archive_to_dir(&src, &dest_dir) {
                Ok(out) => {
                    let cur = self.current_path.to_string();
                    self.load_directory(&cur);
                    let msg = format!("Extracted to {}", out.display());
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Extraction failed: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    mount_iso_file: qt_method!(
        fn mount_iso_file(&mut self, path: QString) -> QString {
            let p = path.to_string();
            #[cfg(target_os = "linux")]
            {
                if let Ok(out) = Command::new("udisksctl")
                    .args(["loop-setup", "-f", &p, "--no-user-interaction"])
                    .output()
                {
                    if out.status.success() {
                        self.refresh_devices();
                        let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
                        self.set_status(&msg);
                        return msg.into();
                    }
                    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    self.set_status(&err);
                    return format!("ISO mount error: {}", err).into();
                }
            }
            QString::from("ISO loop mount requires udisksctl on Linux")
        }
    ),

    list_kde_themes_json: qt_method!(
        fn list_kde_themes_json(&self) -> QString {
            let list = utils::kde_store::scan_kde_color_schemes();
            serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    apply_kde_theme: qt_method!(
        fn apply_kde_theme(&mut self, theme_id: QString) -> bool {
            let id = theme_id.to_string();
            if id == "system" || id.is_empty() {
                self.app_config.appearance.custom_theme_enabled = false;
                self.app_config.appearance.selected_kde_scheme = String::new();
                self.custom_theme_enabled = false;
                self.selected_kde_scheme = QString::default();
                self.persist_config();
                self.appearance_changed();
                self.set_status("Restored adaptive system theme");
                return true;
            }
            let list = utils::kde_store::scan_kde_color_schemes();
            if let Some(preset) = list.into_iter().find(|p| p.id == id) {
                self.app_config.appearance.custom_theme_enabled = true;
                self.app_config.appearance.selected_kde_scheme = preset.name.clone();
                self.app_config.appearance.custom_bg_color = preset.bg_color.clone();
                self.app_config.appearance.custom_surface_color = preset.surface_color.clone();
                self.app_config.appearance.custom_sidebar_color = preset.sidebar_color.clone();
                self.app_config.appearance.custom_accent_color = preset.accent_color.clone();
                self.app_config.appearance.custom_text_color = preset.text_color.clone();
                self.app_config.appearance.custom_folder_color = preset.folder_color.clone();

                self.custom_theme_enabled = true;
                self.selected_kde_scheme = preset.name.clone().into();
                self.custom_bg_color = preset.bg_color.into();
                self.custom_surface_color = preset.surface_color.into();
                self.custom_sidebar_color = preset.sidebar_color.into();
                self.custom_accent_color = preset.accent_color.into();
                self.custom_text_color = preset.text_color.into();
                self.custom_folder_color = preset.folder_color.into();

                self.persist_config();
                self.appearance_changed();
                self.set_status(&format!("Applied theme: {}", preset.name));
                return true;
            }
            false
        }
    ),

    list_icon_themes_json: qt_method!(
        fn list_icon_themes_json(&self) -> QString {
            let list = utils::kde_store::scan_installed_icon_themes();
            serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    list_services_json: qt_method!(
        fn list_services_json(&self) -> QString {
            let list = utils::kde_store::scan_service_menus_and_plugins(
                &self.app_config.tools.enabled_services,
                &self.app_config.tools.disabled_services,
            );
            serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    set_service_enabled: qt_method!(
        fn set_service_enabled(&mut self, service_id: QString, enabled: bool) -> bool {
            let sid = service_id.to_string();
            self.app_config.tools.enabled_services.retain(|x| x != &sid);
            self.app_config.tools.disabled_services.retain(|x| x != &sid);
            if enabled {
                self.app_config.tools.enabled_services.push(sid);
            } else {
                self.app_config.tools.disabled_services.push(sid);
            }
            self.persist_config();
            self.tools_changed();
            true
        }
    ),

    reset_services_defaults: qt_method!(
        fn reset_services_defaults(&mut self) -> bool {
            self.app_config.tools.enabled_services =
                utils::kde_store::default_enabled_service_ids();
            self.app_config.tools.disabled_services.clear();
            self.persist_config();
            self.tools_changed();
            self.set_status("Reset context menu services to defaults");
            true
        }
    ),

    run_service_action: qt_method!(
        fn run_service_action(&mut self, exec_cmd: QString, paths_joined: QString) -> QString {
            let cmd = exec_cmd.to_string();
            let paths: Vec<String> = paths_joined
                .to_string()
                .lines()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
                .collect();
            match cmd.as_str() {
                "kaal:compress_zip" => self.compress_items(paths_joined, QString::default()),
                "kaal:extract_archive" => {
                    if let Some(first) = paths.first() {
                        self.extract_archive(QString::from(first.as_str()))
                    } else {
                        QString::from("Select an archive file first")
                    }
                }
                "kaal:mount_iso" => {
                    if let Some(first) = paths.first() {
                        self.mount_iso_file(QString::from(first.as_str()))
                    } else {
                        QString::from("Select an .iso/.img file first")
                    }
                }
                "kaal:run_terminal" => {
                    let target = paths
                        .first()
                        .map(PathBuf::from)
                        .and_then(|p| if p.is_dir() { Some(p) } else { p.parent().map(Path::to_path_buf) })
                        .unwrap_or_else(|| PathBuf::from(self.current_path.to_string()));
                    self.open_terminal(QString::from(target.to_string_lossy().as_ref()));
                    QString::from("Opened terminal")
                }
                _ => match utils::kde_store::execute_service_action(&cmd, &paths) {
                    Ok(msg) => {
                        self.set_status(&msg);
                        msg.into()
                    }
                    Err(e) => {
                        let msg = format!("Service action failed: {}", e);
                        self.set_status(&msg);
                        msg.into()
                    }
                },
            }
        }
    ),

    fetch_store_catalog_json: qt_method!(
        fn fetch_store_catalog_json(&self, category: QString, query: QString) -> QString {
            let items =
                utils::kde_store::fetch_kde_store_catalog(&category.to_string(), &query.to_string());
            serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    install_store_package: qt_method!(
        fn install_store_package(
            &mut self,
            download_url: QString,
            category: QString,
            filename: QString,
        ) -> QString {
            match utils::kde_store::install_store_item(
                &download_url.to_string(),
                &category.to_string(),
                &filename.to_string(),
            ) {
                Ok(msg) => {
                    self.tools_changed();
                    self.appearance_changed();
                    self.set_status(&msg);
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Install notice: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    get_toolbar_profiles_json: qt_method!(
        fn get_toolbar_profiles_json(&self) -> QString {
            if self.app_config.appearance.toolbar_profiles.is_empty() {
                let defs = core::default_toolbar_profiles();
                return serde_json::to_string(&defs).unwrap_or_else(|_| "[]".to_string()).into();
            }
            serde_json::to_string(&self.app_config.appearance.toolbar_profiles)
                .unwrap_or_else(|_| "[]".to_string())
                .into()
        }
    ),

    save_toolbar_profile: qt_method!(
        fn save_toolbar_profile(
            &mut self,
            name: QString,
            tools_csv: QString,
            labels_json: QString,
            set_active: bool,
        ) -> bool {
            let pname = name.to_string().trim().to_string();
            if pname.is_empty() {
                return false;
            }
            let tools: Vec<String> = tools_csv
                .to_string()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let custom_labels: std::collections::HashMap<String, String> =
                serde_json::from_str(&labels_json.to_string()).unwrap_or_default();

            if let Some(existing) = self
                .app_config
                .appearance
                .toolbar_profiles
                .iter_mut()
                .find(|p| p.name == pname)
            {
                existing.tools = tools.clone();
                existing.custom_labels = custom_labels;
            } else {
                self.app_config.appearance.toolbar_profiles.push(core::ToolbarProfile {
                    name: pname.clone(),
                    tools: tools.clone(),
                    custom_labels,
                    custom_icons: Default::default(),
                });
            }

            if set_active {
                self.app_config.appearance.active_toolbar_profile = pname.clone();
                self.app_config.appearance.exclusive_tools = tools.clone();
                self.active_toolbar_profile = pname.into();
                self.exclusive_tools_csv = tools.join(",").into();
            }
            self.persist_config();
            self.appearance_changed();
            self.set_status("Toolbar profile saved");
            true
        }
    ),

    install_toolbar_bundle: qt_method!(
        fn install_toolbar_bundle(&mut self, bundle_json: QString) -> QString {
            let raw = bundle_json.to_string();
            if let Ok(profile) = serde_json::from_str::<core::ToolbarProfile>(&raw) {
                let name = profile.name.clone();
                self.app_config
                    .appearance
                    .toolbar_profiles
                    .retain(|p| p.name != name);
                self.app_config.appearance.active_toolbar_profile = name.clone();
                self.app_config.appearance.exclusive_tools = profile.tools.clone();
                self.active_toolbar_profile = name.clone().into();
                self.exclusive_tools_csv = profile.tools.join(",").into();
                self.app_config.appearance.toolbar_profiles.push(profile);
                self.persist_config();
                self.appearance_changed();
                let msg = format!("Installed & activated toolbar '{}'", name);
                self.set_status(&msg);
                return msg.into();
            }
            if let Ok(profiles) = serde_json::from_str::<Vec<core::ToolbarProfile>>(&raw) {
                let count = profiles.len();
                for prof in profiles {
                    self.app_config
                        .appearance
                        .toolbar_profiles
                        .retain(|p| p.name != prof.name);
                    self.app_config.appearance.toolbar_profiles.push(prof);
                }
                self.persist_config();
                self.appearance_changed();
                let msg = format!("Installed {} toolbar profile(s)", count);
                self.set_status(&msg);
                return msg.into();
            }
            QString::from("Invalid toolbar JSON payload (expected ToolbarProfile or array)")
        }
    ),

    export_toolbar_profile: qt_method!(
        fn export_toolbar_profile(&self, name: QString) -> QString {
            let n = name.to_string();
            if let Some(p) = self
                .app_config
                .appearance
                .toolbar_profiles
                .iter()
                .find(|p| p.name == n)
            {
                return serde_json::to_string_pretty(p).unwrap_or_default().into();
            }
            QString::default()
        }
    ),

    delete_toolbar_profile: qt_method!(
        fn delete_toolbar_profile(&mut self, name: QString) -> bool {
            let n = name.to_string();
            if self.app_config.appearance.toolbar_profiles.len() <= 1 {
                return false;
            }
            self.app_config
                .appearance
                .toolbar_profiles
                .retain(|p| p.name != n);
            if self.app_config.appearance.active_toolbar_profile == n {
                if let Some(first) = self.app_config.appearance.toolbar_profiles.first().cloned() {
                    self.app_config.appearance.active_toolbar_profile = first.name.clone();
                    self.app_config.appearance.exclusive_tools = first.tools.clone();
                    self.active_toolbar_profile = first.name.into();
                    self.exclusive_tools_csv = first.tools.join(",").into();
                }
            }
            self.persist_config();
            self.appearance_changed();
            true
        }
    ),

    get_filtered_paths_json: qt_method!(
        fn get_filtered_paths_json(&self) -> QString {
            let paths: Vec<String> = self
                .visible_pane_entries(false)
                .into_iter()
                .map(|i| i.path.to_string())
                .collect();
            serde_json::to_string(&paths).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    get_pane_paths_json: qt_method!(
        fn get_pane_paths_json(&self, is_secondary: bool) -> QString {
            let paths: Vec<String> = self
                .visible_pane_entries(is_secondary)
                .into_iter()
                .map(|i| i.path.to_string())
                .collect();
            serde_json::to_string(&paths).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    get_pane_item_at_json: qt_method!(
        fn get_pane_item_at_json(&self, is_secondary: bool, idx: i32) -> QString {
            if idx < 0 {
                return QString::from("{}");
            }
            let entries = self.visible_pane_entries(is_secondary);
            let Some(it) = entries.get(idx as usize) else {
                return QString::from("{}");
            };
            serde_json::json!({
                "name": it.name.to_string(),
                "path": it.path.to_string(),
                "isDir": it.isDir,
                "icon": it.icon.to_string(),
                "sizeText": it.sizeText.to_string(),
                "modifiedText": it.modifiedText.to_string(),
                "createdText": it.createdText.to_string(),
                "accessedText": it.accessedText.to_string(),
                "fileTypeText": it.fileTypeText.to_string(),
                "rating": it.rating,
                "permissions": it.permissions.to_string(),
                "mimeType": it.mimeType.to_string(),
            })
            .to_string()
            .into()
        }
    ),

    find_pane_index_by_prefix: qt_method!(
        fn find_pane_index_by_prefix(&self, is_secondary: bool, prefix: QString, start_idx: i32) -> i32 {
            let needle = prefix.to_string().to_lowercase();
            if needle.is_empty() {
                return -1;
            }
            let entries = self.visible_pane_entries(is_secondary);
            if entries.is_empty() {
                return -1;
            }
            let len = entries.len();
            let start = if start_idx >= 0 { (start_idx as usize) % len } else { 0 };
            for offset in 0..len {
                let i = (start + offset) % len;
                if entries[i].name.to_string().to_lowercase().starts_with(&needle) {
                    return i as i32;
                }
            }
            -1
        }
    ),

    // =========================================================================
    // Key Bindings Configurator
    // =========================================================================
    get_keybindings_json: qt_method!(
        fn get_keybindings_json(&self) -> QString {
            let merged = self.app_config.resolved_key_bindings();
            serde_json::to_string(&merged).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    get_default_keybindings_json: qt_method!(
        fn get_default_keybindings_json(&self) -> QString {
            let defs = core::default_key_bindings();
            serde_json::to_string(&defs).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    set_keybindings_json: qt_method!(
        fn set_keybindings_json(&mut self, json: QString) -> bool {
            let Ok(map) = serde_json::from_str::<std::collections::BTreeMap<String, String>>(
                &json.to_string(),
            ) else {
                self.set_status("Invalid key bindings payload");
                return false;
            };
            self.app_config.keybindings = map;
            let merged = self.app_config.resolved_key_bindings();
            self.app_config.keybindings = merged.clone();
            self.keybindings_json = serde_json::to_string(&merged)
                .unwrap_or_else(|_| "{}".to_string())
                .into();
            self.persist_config();
            self.keybindings_changed();
            self.set_status("Key bindings saved");
            true
        }
    ),

    reset_keybindings_defaults: qt_method!(
        fn reset_keybindings_defaults(&mut self) -> QString {
            let defs = core::default_key_bindings();
            self.app_config.keybindings = defs.clone();
            let json = serde_json::to_string(&defs).unwrap_or_else(|_| "{}".to_string());
            self.keybindings_json = json.clone().into();
            self.persist_config();
            self.keybindings_changed();
            self.set_status("Key bindings reset to defaults");
            json.into()
        }
    ),

    // =========================================================================
    // Auto-Updater & Background Update Daemon
    // =========================================================================
    check_for_updates: qt_method!(
        fn check_for_updates(&mut self, force: bool) {
            if self
                .update_in_progress
                .swap(true, std::sync::atomic::Ordering::SeqCst)
            {
                return;
            }
            self.update_checking = true;
            self.update_status_message = QString::from("Checking GitHub Releases for stable updates...");
            self.update_changed();

            let cfg = self.app_config.clone();
            let pending = self.pending_update_result.clone();
            let in_prog = self.update_in_progress.clone();
            if let Some(rt) = &self.runtime {
                rt.spawn(async move {
                    let res = tokio::task::spawn_blocking(move || {
                        utils::updater::perform_configured_update_cycle(&cfg, force, None)
                    })
                    .await;
                    let final_state = match res {
                        Ok(Ok(st)) => st,
                        Ok(Err(e)) => utils::updater::UpdateCheckResult {
                            current_version: env!("CARGO_PKG_VERSION").to_string(),
                            latest_version: env!("CARGO_PKG_VERSION").to_string(),
                            status_message: format!("Update check error: {}", e),
                            checked_at: chrono::Utc::now().timestamp(),
                            ..Default::default()
                        },
                        Err(e) => utils::updater::UpdateCheckResult {
                            current_version: env!("CARGO_PKG_VERSION").to_string(),
                            status_message: format!("Update check failed: {}", e),
                            checked_at: chrono::Utc::now().timestamp(),
                            ..Default::default()
                        },
                    };
                    if let Ok(mut guard) = pending.lock() {
                        *guard = Some(final_state);
                    }
                    in_prog.store(false, std::sync::atomic::Ordering::SeqCst);
                });
            } else {
                self.update_in_progress
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                self.update_checking = false;
                self.update_changed();
            }
        }
    ),

    install_available_update: qt_method!(
        fn install_available_update(&mut self) {
            if self
                .update_in_progress
                .swap(true, std::sync::atomic::Ordering::SeqCst)
            {
                return;
            }
            self.update_installing = true;
            self.update_status_message =
                QString::from("Downloading and verifying SHA-256 checksum...");
            self.update_changed();

            let pending = self.pending_update_result.clone();
            let in_prog = self.update_in_progress.clone();
            let cfg = self.app_config.clone();
            if let Some(rt) = &self.runtime {
                rt.spawn(async move {
                    let res = tokio::task::spawn_blocking(move || {
                        utils::updater::perform_configured_update_cycle(&cfg, true, Some(true))
                    })
                    .await;
                    let final_state = match res {
                        Ok(Ok(st)) => st,
                        Ok(Err(e)) => utils::updater::UpdateCheckResult {
                            current_version: env!("CARGO_PKG_VERSION").to_string(),
                            status_message: format!("Update install failed: {}", e),
                            checked_at: chrono::Utc::now().timestamp(),
                            ..Default::default()
                        },
                        Err(e) => utils::updater::UpdateCheckResult {
                            current_version: env!("CARGO_PKG_VERSION").to_string(),
                            status_message: format!("Update install panicked: {}", e),
                            checked_at: chrono::Utc::now().timestamp(),
                            ..Default::default()
                        },
                    };
                    if let Ok(mut guard) = pending.lock() {
                        *guard = Some(final_state);
                    }
                    in_prog.store(false, std::sync::atomic::Ordering::SeqCst);
                });
            } else {
                self.update_in_progress
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                self.update_installing = false;
                self.update_changed();
            }
        }
    ),

    skip_update_version: qt_method!(
        fn skip_update_version(&mut self, version: QString) {
            let v = version.to_string();
            self.app_config.update.skipped_version = v.clone();
            self.update_available = false;
            self.update_status_message = QString::from(format!("Skipped v{}", v));
            self.persist_config();
            self.update_changed();
        }
    ),

    poll_update_state: qt_method!(
        fn poll_update_state(&mut self) {
            let mut popped = None;
            if let Ok(mut guard) = self.pending_update_result.lock() {
                popped = guard.take();
            }
            if let Some(st) = popped {
                self.apply_update_result(st);
            } else if !self
                .update_in_progress
                .load(std::sync::atomic::Ordering::SeqCst)
                && (self.update_checking || self.update_installing)
            {
                self.update_checking = false;
                self.update_installing = false;
                let st = utils::updater::load_update_state();
                self.apply_update_result(st);
            }
        }
    ),

    restart_application: qt_method!(
        fn restart_application(&self) {
            if let Ok(exe) = std::env::current_exe() {
                let _ = Command::new(exe)
                    .arg(&self.current_path.to_string())
                    .spawn();
                std::process::exit(0);
            }
        }
    ),

    // =========================================================================
    // Auto GitHub Sign-In & Git / GitHub Operations
    // =========================================================================
    github_auto_sign_in: qt_method!(
        fn github_auto_sign_in(&mut self) -> QString {
            let st = utils::github::auto_detect_and_verify();
            self.github_signed_in = st.signed_in;
            self.github_user = st.username.clone().into();
            self.github_auth_source = st.auth_source.clone().into();
            self.github_changed();
            self.set_status(&st.message);
            serde_json::to_string(&st).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    github_sign_in_web: qt_method!(
        fn github_sign_in_web(&mut self) -> QString {
            let msg = utils::github::trigger_browser_sign_in();
            self.set_status(&msg);
            msg.into()
        }
    ),

    github_sign_in_token: qt_method!(
        fn github_sign_in_token(&mut self, token: QString) -> QString {
            let st = utils::github::sign_in_with_token(&token.to_string());
            self.github_signed_in = st.signed_in;
            self.github_user = st.username.clone().into();
            self.github_auth_source = st.auth_source.clone().into();
            self.github_changed();
            self.set_status(&st.message);
            serde_json::to_string(&st).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    github_sign_out: qt_method!(
        fn github_sign_out(&mut self) -> QString {
            let st = utils::github::sign_out();
            self.github_signed_in = st.signed_in;
            self.github_user = st.username.clone().into();
            self.github_auth_source = st.auth_source.clone().into();
            self.github_changed();
            self.set_status(&st.message);
            serde_json::to_string(&st).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    github_inspect_repo: qt_method!(
        fn github_inspect_repo(&self, dir_path: QString) -> QString {
            let target = dir_path.to_string();
            let path = if target.trim().is_empty() {
                self.current_path.to_string()
            } else {
                target
            };
            let st = utils::github::inspect_git_repo(&path);
            serde_json::to_string(&st).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    github_init_repo: qt_method!(
        fn github_init_repo(&mut self, dir_path: QString) -> QString {
            let target = dir_path.to_string();
            let path = if target.trim().is_empty() {
                self.current_path.to_string()
            } else {
                target
            };
            let msg = utils::github::git_init_repo(&path);
            self.set_status(&msg);
            self.refresh();
            msg.into()
        }
    ),

    github_commit: qt_method!(
        fn github_commit(&mut self, dir_path: QString, message: QString) -> QString {
            let target = dir_path.to_string();
            let path = if target.trim().is_empty() {
                self.current_path.to_string()
            } else {
                target
            };
            let msg = utils::github::git_stage_and_commit(&path, &message.to_string());
            self.set_status(&msg);
            self.refresh();
            msg.into()
        }
    ),

    github_pull: qt_method!(
        fn github_pull(&mut self, dir_path: QString) -> QString {
            let target = dir_path.to_string();
            let path = if target.trim().is_empty() {
                self.current_path.to_string()
            } else {
                target
            };
            let msg = utils::github::git_pull(&path);
            self.set_status(&msg);
            self.refresh();
            msg.into()
        }
    ),

    github_push: qt_method!(
        fn github_push(&mut self, dir_path: QString, include_tags: bool) -> QString {
            let target = dir_path.to_string();
            let path = if target.trim().is_empty() {
                self.current_path.to_string()
            } else {
                target
            };
            let msg = utils::github::git_push(&path, include_tags);
            self.set_status(&msg);
            msg.into()
        }
    ),

    github_checkout_branch: qt_method!(
        fn github_checkout_branch(&mut self, dir_path: QString, branch: QString, create: bool) -> QString {
            let target = dir_path.to_string();
            let path = if target.trim().is_empty() {
                self.current_path.to_string()
            } else {
                target
            };
            let msg = utils::github::git_checkout_branch(&path, &branch.to_string(), create);
            self.set_status(&msg);
            self.refresh();
            msg.into()
        }
    ),

    github_clone_repo: qt_method!(
        fn github_clone_repo(&mut self, url_or_slug: QString, target_dir: QString) -> QString {
            let dest = target_dir.to_string();
            let parent = if dest.trim().is_empty() {
                self.current_path.to_string()
            } else {
                dest
            };
            match utils::github::clone_repository(&url_or_slug.to_string(), &parent) {
                Ok(out) => {
                    let msg = format!("Cloned into {}:\n{}", parent, out);
                    self.set_status(&msg);
                    self.refresh();
                    msg.into()
                }
                Err(e) => {
                    let msg = format!("Clone failed: {}", e);
                    self.set_status(&msg);
                    msg.into()
                }
            }
        }
    ),

    github_list_repos: qt_method!(
        fn github_list_repos(&self, query: QString) -> QString {
            let repos = utils::github::list_repositories(&query.to_string());
            serde_json::to_string(&repos).unwrap_or_else(|_| "[]".to_string()).into()
        }
    ),

    github_create_repo: qt_method!(
        fn github_create_repo(
            &mut self,
            dir_path: QString,
            name: QString,
            description: QString,
            is_private: bool,
            push_current: bool,
        ) -> QString {
            let target = dir_path.to_string();
            let path = if target.trim().is_empty() {
                self.current_path.to_string()
            } else {
                target
            };
            let msg = utils::github::create_github_repo(
                &path,
                &name.to_string(),
                &description.to_string(),
                is_private,
                push_current,
            );
            self.set_status(&msg);
            self.refresh();
            msg.into()
        }
    ),

    github_repo_details: qt_method!(
        fn github_repo_details(&self, slug: QString) -> QString {
            let details = utils::github::fetch_repo_details(&slug.to_string());
            serde_json::to_string(&details).unwrap_or_else(|_| "{}".to_string()).into()
        }
    ),

    github_publish_release: qt_method!(
        fn github_publish_release(
            &mut self,
            dir_path: QString,
            slug: QString,
            tag: QString,
            title: QString,
            notes: QString,
            prerelease: bool,
        ) -> QString {
            let target = dir_path.to_string();
            let path = if target.trim().is_empty() {
                self.current_path.to_string()
            } else {
                target
            };
            let msg = utils::github::publish_github_release(
                &path,
                &slug.to_string(),
                &tag.to_string(),
                &title.to_string(),
                &notes.to_string(),
                prerelease,
            );
            self.set_status(&msg);
            msg.into()
        }
    ),

    github_create_issue: qt_method!(
        fn github_create_issue(&mut self, slug: QString, title: QString, body: QString) -> QString {
            let msg = utils::github::create_github_issue(
                &slug.to_string(),
                &title.to_string(),
                &body.to_string(),
            );
            self.set_status(&msg);
            msg.into()
        }
    ),

    github_create_gist: qt_method!(
        fn github_create_gist(
            &mut self,
            paths_newline: QString,
            description: QString,
            public_gist: bool,
        ) -> QString {
            let paths: Vec<String> = paths_newline
                .to_string()
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            let msg = utils::github::create_gist_from_paths(&paths, &description.to_string(), public_gist);
            self.set_status(&msg);
            msg.into()
        }
    ),

    open_external_url: qt_method!(
        fn open_external_url(&self, url: QString) -> bool {
            utils::github::open_url_in_browser(&url.to_string()).is_ok()
        }
    ),

    launch_new_window: qt_method!(
        fn launch_new_window(&self) {
            if let Ok(exe) = std::env::current_exe() {
                let _ = Command::new(exe)
                    .arg("--new-window")
                    .arg(&self.current_path.to_string())
                    .spawn();
            }
        }
    ),

    // Non-Qt internal state
    runtime: Option<Arc<Runtime>>,
    app_state: Option<Arc<RwLock<AppState>>>,
    app_config: AppConfig,
    config_file_path: PathBuf,
    icon_resolver: Option<Rc<RefCell<IconResolver>>>,
    file_model: Option<Rc<RefCell<SimpleListModel<FileListItem>>>>,
    secondary_file_model: Option<Rc<RefCell<SimpleListModel<FileListItem>>>>,
    devices_model: Option<Rc<RefCell<SimpleListModel<DeviceListItem>>>>,
    peers_model: Option<Rc<RefCell<SimpleListModel<PeerListItem>>>>,
    transfers_model: Option<Rc<RefCell<SimpleListModel<TransferListItem>>>>,
    cache_model: Option<Rc<RefCell<SimpleListModel<CacheListItem>>>>,
    large_files_model: Option<Rc<RefCell<SimpleListModel<LargeFileListItem>>>>,
    apps_model: Option<Rc<RefCell<SimpleListModel<AppListItem>>>>,
    run_booster_query: qt_method!(
        fn run_booster_query(
            &mut self,
            raw_query: QString,
            explicit_mode: QString,
            regex_pattern: QString,
            regex_replacement: QString,
        ) {
            let root = PathBuf::from(self.current_path.to_string());
            let q = raw_query.to_string();
            let mode = explicit_mode.to_string();
            let rp = regex_pattern.to_string();
            let rr = regex_replacement.to_string();
            let compiled = booster::dsl::compile_query(&q, &mode);
            self.booster_query_summary = compiled.summary.into();
            self.booster_scanning = true;
            if let Some(engine) = &self.booster_engine {
                engine.submit_query(root, q, mode, rp, rr);
                self.booster_can_undo = engine.can_undo();
            }
            self.booster_changed();
        }
    ),

    poll_booster_state: qt_method!(
        fn poll_booster_state(&mut self) {
            let (snapshot, still_scanning, can_undo) = match &self.booster_engine {
                Some(engine) => (
                    engine.take_ready_snapshot(),
                    engine.is_scanning(),
                    engine.can_undo(),
                ),
                None => (None, false, false),
            };
            let mut changed = false;
            if let Some(snap) = snapshot {
                let mapped: Vec<BoosterListItem> = snap
                    .rows
                    .iter()
                    .map(|r| BoosterListItem {
                        kind: r.kind.clone().into(),
                        badge: r.badge.clone().into(),
                        title: r.title.clone().into(),
                        subtitle: r.subtitle.clone().into(),
                        path: r.path.clone().into(),
                        targetPath: r.target_path.clone().into(),
                        sizeText: r.size_text.clone().into(),
                        actionId: r.action_id.clone().into(),
                        groupLabel: r.group_label.clone().into(),
                        sizeBytes: r.size_bytes,
                        isConflict: r.is_conflict,
                    })
                    .collect();
                if let Some(model) = &self.booster_model {
                    model.borrow_mut().reset_data(mapped);
                }
                self.booster_rows = snap.rows;
                self.booster_query_summary = snap.query_summary.into();
                self.booster_status_text = snap.status_text.into();
                self.booster_has_plan = snap.has_applyable_plan;
                self.booster_plan_count = snap.plan_count as i32;
                changed = true;
            }
            if self.booster_scanning != still_scanning {
                self.booster_scanning = still_scanning;
                changed = true;
            }
            if self.booster_can_undo != can_undo {
                self.booster_can_undo = can_undo;
                changed = true;
            }
            if changed {
                self.booster_changed();
            }
        }
    ),

    cancel_booster_scan: qt_method!(
        fn cancel_booster_scan(&mut self) {
            if let Some(engine) = &self.booster_engine {
                engine.cancel();
            }
            if self.booster_scanning {
                self.booster_scanning = false;
                self.booster_changed();
            }
        }
    ),

    apply_booster_plan: qt_method!(
        fn apply_booster_plan(&mut self) -> QString {
            let msg = match &self.booster_engine {
                Some(engine) => {
                    let m = engine.apply_last_plan();
                    self.booster_can_undo = engine.can_undo();
                    m
                }
                None => "Booster unavailable".to_string(),
            };
            self.booster_has_plan = false;
            self.booster_plan_count = 0;
            self.booster_status_text = msg.clone().into();
            self.booster_changed();
            self.refresh();
            msg.into()
        }
    ),

    undo_booster_plan: qt_method!(
        fn undo_booster_plan(&mut self) -> QString {
            let msg = match &self.booster_engine {
                Some(engine) => {
                    let m = engine.undo_last_plan();
                    self.booster_can_undo = engine.can_undo();
                    m
                }
                None => "Booster unavailable".to_string(),
            };
            self.booster_status_text = msg.clone().into();
            self.booster_changed();
            self.refresh();
            msg.into()
        }
    ),

    get_booster_item_action: qt_method!(
        fn get_booster_item_action(&self, idx: i32) -> QString {
            self.booster_rows
                .get(idx as usize)
                .map(|r| r.action_id.clone())
                .unwrap_or_default()
                .into()
        }
    ),

    get_booster_item_path: qt_method!(
        fn get_booster_item_path(&self, idx: i32) -> QString {
            self.booster_rows
                .get(idx as usize)
                .map(|r| r.path.clone())
                .unwrap_or_default()
                .into()
        }
    ),

    search_model: Option<Rc<RefCell<SimpleListModel<SearchListItem>>>>,
    all_entries: Vec<FileListItem>,
    secondary_entries: Vec<FileListItem>,
    history: Vec<String>,
    history_index: usize,
    clipboard_paths: Vec<PathBuf>,
    metadata_store: utils::metadata::MetadataStore,
    pending_update_result: Arc<std::sync::Mutex<Option<utils::updater::UpdateCheckResult>>>,
    update_in_progress: Arc<std::sync::atomic::AtomicBool>,
    obs_session: Arc<std::sync::Mutex<studio::obs::ObsSession>>,
    booster_model: Option<Rc<RefCell<SimpleListModel<BoosterListItem>>>>,
    booster_engine: Option<Arc<booster::BoosterEngine>>,
    booster_rows: Vec<booster::BoosterRow>,
}

impl AppBridge {
    fn sync_obs_status(&mut self, st: &studio::obs::ObsRuntimeStatus) {
        self.obs_active = st.active;
        self.obs_status_text = st.status_message.clone().into();
        self.obs_last_output = st.last_output_path.clone().into();
        self.obs_elapsed_secs = st.elapsed_secs as i32;
        self.obs_changed();
    }
    fn apply_update_result(&mut self, st: utils::updater::UpdateCheckResult) {
        self.update_checking = false;
        self.update_installing = false;
        let skipped = !self.app_config.update.skipped_version.is_empty()
            && st.latest_version == self.app_config.update.skipped_version;
        self.update_available = st.update_available && !skipped && !st.restart_required;
        self.update_latest_version = st.latest_version.into();
        self.update_release_url = st.release_url.into();
        self.update_release_notes = st.release_notes.into();
        self.update_status_message = st.status_message.into();
        self.update_restart_required = st.restart_required;
        self.update_changed();
    }

    fn visible_pane_entries(&self, is_secondary: bool) -> Vec<FileListItem> {
        if is_secondary {
            return self.secondary_entries.clone();
        }
        let needle = self.filter_text.to_string().trim().to_lowercase();
        if needle.is_empty() {
            self.all_entries.clone()
        } else {
            self.all_entries
                .iter()
                .filter(|i| i.name.to_string().to_lowercase().contains(&needle))
                .cloned()
                .collect()
        }
    }

    fn set_status(&mut self, msg: &str) {
        self.status_message = QString::from(msg);
        self.status_message_changed();
    }

    fn persist_config(&self) {
        if let Err(e) = self.app_config.save_sync(&self.config_file_path) {
            warn!("Could not persist config: {}", e);
        }
    }

    fn sync_sort_to_config(&mut self) {
        self.app_config.general.default_sort.field = match self.sort_field.to_string().as_str() {
            "size" => SortField::Size,
            "modified" => SortField::Modified,
            "type" => SortField::Type,
            _ => SortField::Name,
        };
        self.app_config.general.default_sort.order = if self.sort_order.to_string() == "descending"
        {
            SortOrder::Descending
        } else {
            SortOrder::Ascending
        };
        self.app_config.general.default_sort.directories_first = self.dirs_first;
    }

    fn navigate_internal(&mut self, target: &str, push_history: bool) {
        let resolved = resolve_nav_target(target, &self.home_path.to_string());
        let p = PathBuf::from(&resolved);
        if !p.exists() || !p.is_dir() {
            self.set_status(&format!("Directory not found: {}", resolved));
            return;
        }

        if push_history {
            if self.history.is_empty() || self.history[self.history_index] != resolved {
                if !self.history.is_empty() {
                    self.history.truncate(self.history_index + 1);
                }
                self.history.push(resolved.clone());
                self.history_index = self.history.len() - 1;
            }
        }

        self.can_go_back = self.history_index > 0;
        self.can_go_forward = self.history_index + 1 < self.history.len();
        self.history_changed();

        self.current_path = QString::from(resolved.as_str());
        self.current_path_changed();

        self.load_directory(&resolved);
    }

    fn build_file_items(&self, path: &str) -> Result<Vec<FileListItem>> {
        let show_hidden = self.show_hidden;
        let Some(rt) = &self.runtime else {
            return Ok(Vec::new());
        };
        let Some(state) = &self.app_state else {
            return Ok(Vec::new());
        };

        let mut entries = rt.block_on(async {
            let st = state.read().await;
            let fs = st.file_system().read().await;
            fs.read_dir_unsorted(Path::new(path), show_hidden).await
        })?;

        let sort_field = self.sort_field.to_string();
        let desc = self.sort_order.to_string() == "descending";
        let dirs_first = self.dirs_first;
        if sort_field == "name" {
            entries.sort_by_cached_key(|a| {
                let tier = if dirs_first {
                    if a.is_dir { 0u8 } else { 1u8 }
                } else {
                    0u8
                };
                (tier, a.name.to_lowercase())
            });
            if desc {
                if dirs_first {
                    let split = entries.partition_point(|a| a.is_dir);
                    entries[..split].reverse();
                    entries[split..].reverse();
                } else {
                    entries.reverse();
                }
            }
        } else {
            entries.sort_by(|a, b| {
                if dirs_first && a.is_dir != b.is_dir {
                    return if a.is_dir {
                        std::cmp::Ordering::Less
                    } else {
                        std::cmp::Ordering::Greater
                    };
                }
                let ord = match sort_field.as_str() {
                    "size" => a.size.cmp(&b.size),
                    "modified" => a.modified.cmp(&b.modified),
                    "type" => a.mime_type.cmp(&b.mime_type),
                    _ => std::cmp::Ordering::Equal,
                };
                if desc {
                    ord.reverse()
                } else {
                    ord
                }
            });
        }

        let icon_mode = self.icon_pack_mode.to_string();
        let total_entries = entries.len();
        let allow_deep_folder_scan = total_entries <= 120;
        let show_item_counts = self.app_config.appearance.card_show_item_count && total_entries <= 250;
        let show_folder_thumbs = self.app_config.appearance.folder_thumbnails && allow_deep_folder_scan;
        let fmt_ts = |ts: i64| -> String {
            if ts <= 0 {
                return String::new();
            }
            chrono::DateTime::from_timestamp(ts, 0)
                .map(|d| {
                    d.with_timezone(&chrono::Local)
                        .format("%d/%m/%y %H:%M")
                        .to_string()
                })
                .unwrap_or_default()
        };

        let items: Vec<FileListItem> = entries
            .into_iter()
            .map(|e| {
                let p_buf = PathBuf::from(&e.path);
                let icon_key = utils::get_file_icon_for_path(&p_buf, &e.mime_type, e.is_dir);
                let meta = self.metadata_store.get(&e.path);
                let icon_url = if e.is_dir && !meta.custom_icon.is_empty() {
                    if meta.custom_icon.starts_with('/') || meta.custom_icon.starts_with("file://") {
                        if meta.custom_icon.starts_with("file://") {
                            meta.custom_icon.clone()
                        } else {
                            format!("file://{}", meta.custom_icon)
                        }
                    } else if let Some(resolver) = &self.icon_resolver {
                        resolver.borrow_mut().resolve(&meta.custom_icon, &icon_mode)
                    } else {
                        format!("qrc:/icons/{}.svg", icon_key)
                    }
                } else if let Some(resolver) = &self.icon_resolver {
                    resolver.borrow_mut().resolve(icon_key, &icon_mode)
                } else {
                    format!("qrc:/icons/{}.svg", icon_key)
                };

                let dt_mod = fmt_ts(e.modified);
                let dt_created = fmt_ts(if e.created > 0 { e.created } else { e.modified });
                let dt_accessed = fmt_ts(if e.accessed > 0 { e.accessed } else { e.modified });

                let item_count_text = if e.is_dir && show_item_counts {
                    match utils::metadata::fast_dir_item_count(&p_buf) {
                        Some(n) if n >= 500 => "500+ items".to_string(),
                        Some(1) => "1 item".to_string(),
                        Some(n) => format!("{} items", n),
                        None => "Folder".to_string(),
                    }
                } else if e.is_dir {
                    "Folder".to_string()
                } else {
                    String::new()
                };

                let size_text = if e.is_dir {
                    item_count_text.clone()
                } else {
                    utils::format_size(e.size)
                };

                let preview_image = if e.is_dir && show_folder_thumbs {
                    utils::metadata::find_folder_preview_image(&p_buf).unwrap_or_default()
                } else {
                    String::new()
                };

                let file_type_text = utils::friendly_type_label(&p_buf, &e.mime_type, e.is_dir);

                FileListItem {
                    name: e.name.into(),
                    path: e.path.into(),
                    isDir: e.is_dir,
                    isSymlink: e.is_symlink,
                    size: e.size as i64,
                    modified: e.modified,
                    mimeType: e.mime_type.into(),
                    icon: icon_url.into(),
                    sizeText: size_text.into(),
                    modifiedText: dt_mod.into(),
                    createdText: dt_created.into(),
                    accessedText: dt_accessed.into(),
                    itemCountText: item_count_text.into(),
                    rating: meta.rating,
                    folderColor: meta.folder_color.into(),
                    fileTypeText: file_type_text.into(),
                    previewImage: preview_image.into(),
                    permissions: e.permissions.into(),
                }
            })
            .collect();

        Ok(items)
    }

    fn load_directory(&mut self, path: &str) {
        match self.build_file_items(path) {
            Ok(items) => {
                self.all_entries = items;
                self.apply_filter();

                let free = fs::FileSystem::free_space_for_path(Path::new(path));
                self.free_space_text = utils::format_size(free).into();
                self.stats_changed();
                self.set_status("");
            }
            Err(e) => {
                self.set_status(&format!("Cannot open {}: {}", path, e));
            }
        }
    }

    fn load_secondary_directory(&mut self, target: &str) {
        let resolved = resolve_nav_target(target, &self.home_path.to_string());
        if !Path::new(&resolved).is_dir() {
            return;
        }
        if let Ok(items) = self.build_file_items(&resolved) {
            self.secondary_entries = items.clone();
            if let Some(model) = &self.secondary_file_model {
                model.borrow_mut().reset_data(items);
            }
            self.secondary_path = QString::from(resolved.as_str());
            self.secondary_path_changed();
        }
    }

    fn apply_filter(&mut self) {
        let needle = self.filter_text.to_string().trim().to_lowercase();
        let filtered: Vec<FileListItem> = if needle.is_empty() {
            self.all_entries.clone()
        } else {
            self.all_entries
                .iter()
                .filter(|item| item.name.to_string().to_lowercase().contains(&needle))
                .cloned()
                .collect()
        };

        let total_bytes: u64 = filtered
            .iter()
            .filter(|i| !i.isDir && i.size > 0)
            .map(|i| i.size as u64)
            .sum();

        self.item_count = filtered.len() as i32;
        self.total_size_text = utils::format_size(total_bytes).into();
        if let Some(model) = &self.file_model {
            model.borrow_mut().reset_data(filtered);
        }
        self.stats_changed();
    }

    fn refresh_transfers(&mut self) {
        if let (Some(rt), Some(state), Some(transfers_model)) =
            (&self.runtime, &self.app_state, &self.transfers_model)
        {
            let transfers = rt.block_on(async {
                state
                    .read()
                    .await
                    .sharing_manager()
                    .read()
                    .await
                    .get_transfers()
                    .await
            });
            let items: Vec<TransferListItem> = transfers
                .into_iter()
                .map(|t| {
                    let progress = if t.total_size > 0 {
                        t.transferred as f64 / t.total_size as f64
                    } else {
                        0.0
                    };
                    TransferListItem {
                        transferId: t.id.into(),
                        peerName: t.peer_name.into(),
                        direction: format!("{:?}", t.direction).into(),
                        status: format!("{:?}", t.status).into(),
                        progress,
                        sizeText: format!(
                            "{} / {}",
                            utils::format_size(t.transferred),
                            utils::format_size(t.total_size)
                        )
                        .into(),
                    }
                })
                .collect();
            transfers_model.borrow_mut().reset_data(items);
        }
    }
}

fn resolve_nav_target(target: &str, home: &str) -> String {
    if let Some(stripped) = target.strip_prefix("file://") {
        stripped.to_string()
    } else if target == "trash:///" {
        #[cfg(target_os = "macos")]
        {
            return format!("{}/.Trash", home);
        }
        #[cfg(not(target_os = "macos"))]
        {
            directories::BaseDirs::new()
                .map(|b| {
                    b.data_local_dir()
                        .join("Trash/files")
                        .to_string_lossy()
                        .to_string()
                })
                .unwrap_or_else(|| home.to_string())
        }
    } else {
        target.to_string()
    }
}

fn open_with_os(path: &str) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(path).spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(path).spawn()?;
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn()?;
    }
    Ok(())
}

fn dir_or_home(opt: Option<PathBuf>, home: &Path) -> QString {
    opt.unwrap_or_else(|| home.to_path_buf())
        .to_string_lossy()
        .to_string()
        .into()
}

fn run_high_volume_io_benchmark() -> Result<()> {
    use std::io::Write;
    use std::time::Instant;

    let home = directories::UserDirs::new()
        .map(|u| u.home_dir().to_path_buf())
        .unwrap_or_else(std::env::temp_dir);
    let btrfs_bench = home.join(format!(".cache/kaal_io_bench_{}", std::process::id()));
    let tmp_bench = std::env::temp_dir().join(format!("kaal_tmp_bench_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&btrfs_bench);
    let _ = std::fs::remove_dir_all(&tmp_bench);
    std::fs::create_dir_all(btrfs_bench.join("src"))?;
    std::fs::create_dir_all(&tmp_bench)?;

    // Build a realistic 160 MB high-volume mixed dataset (400 files: logs/JSON/CSV + compressed-entropy blobs + sparse VM image)
    let log_chunk = "2026-12-13T01:00:00Z INFO kaaal_fs reflink_cow=true entropy_probe=ok tbw_saved=98%
".repeat(400);
    for i in 0..320 {
        let p = btrfs_bench.join(format!("src/logs_sub_{}/service_{:03}.log", i % 8, i));
        if let Some(par) = p.parent() {
            std::fs::create_dir_all(par)?;
        }
        std::fs::write(&p, &log_chunk)?;
    }
    // 80 pseudo-compressed media/archive-like high-entropy blobs (512 KiB each = 40 MB)
    let mut rng: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut media_blob = vec![0u8; 512 * 1024];
    for b in &mut media_blob {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        *b = (rng >> 56) as u8;
    }
    for i in 0..80 {
        let p = btrfs_bench.join(format!("src/media/clip_{:03}.mp4", i));
        if let Some(par) = p.parent() {
            std::fs::create_dir_all(par)?;
        }
        std::fs::write(&p, &media_blob)?;
    }
    // 1x 64 MiB sparse disk/VM image (mostly zeros + tail block)
    let sparse_path = btrfs_bench.join("src/vm_disk.img");
    {
        let mut sf = std::fs::File::create(&sparse_path)?;
        sf.set_len(64 * 1024 * 1024)?;
        use std::io::Seek;
        sf.seek(std::io::SeekFrom::Start(64 * 1024 * 1024 - 4096))?;
        sf.write_all(&[0x4B; 4096])?;
    }

    let src_dir = btrfs_bench.join("src");
    println!("=== High-Volume Greedy Copy, Low-TBW & Compression Benchmarks ===");

    // 1. Same-filesystem Btrfs FICLONE CoW Batch Copy
    let cow_dst = btrfs_bench.join("dst_cow");
    let cow_stats = fs::copy_batch_greedy_sync(&[src_dir.clone()], &cow_dst, false)?;
    let cow_mb = cow_stats.bytes_logical as f64 / (1024.0 * 1024.0);
    let cow_tbw_mb = cow_stats.bytes_written_tbw as f64 / (1024.0 * 1024.0);
    let cow_tput = cow_mb / (cow_stats.elapsed_ms.max(1) as f64 / 1000.0);
    println!(
        "1. Same-FS CoW Reflink Batch Copy ({} files, {:.1} MB logical) | Time: {} ms | Throughput: {:.1} MB/s | Physical SSD TBW: {:.2} MB ({} reflinks)",
        cow_stats.files_reflinked + cow_stats.files_copied,
        cow_mb,
        cow_stats.elapsed_ms,
        cow_tput,
        cow_tbw_mb,
        cow_stats.files_reflinked
    );

    // 2. Identical-Sync Repeat Pass (Low-TBW Dedup Skip)
    let sync_stats = fs::copy_batch_greedy_sync(&[src_dir.clone()], &cow_dst, true)?;
    println!(
        "2. Greedy Identical-Sync Re-Run  ({} files, {:.1} MB logical) | Time: {} ms | Skipped Identical: {} files | Physical SSD TBW: {:.2} MB (100% TBW saved)",
        sync_stats.files_skipped_identical + sync_stats.files_copied + sync_stats.files_reflinked,
        sync_stats.bytes_logical as f64 / (1024.0 * 1024.0),
        sync_stats.elapsed_ms,
        sync_stats.files_skipped_identical,
        sync_stats.bytes_written_tbw as f64 / (1024.0 * 1024.0)
    );

    // 3. Cross-FS Greedy Copy (NVMe -> /tmp tmpfs) with Sparse Hole Punching + Kernel copy_file_range
    let cross_dst = tmp_bench.join("dst_cross");
    let cross_stats = fs::copy_batch_greedy_sync(&[src_dir.clone()], &cross_dst, false)?;
    let cross_mb = cross_stats.bytes_logical as f64 / (1024.0 * 1024.0);
    let cross_tbw_mb = cross_stats.bytes_written_tbw as f64 / (1024.0 * 1024.0);
    let cross_sparse_mb = cross_stats.sparse_zero_bytes_skipped as f64 / (1024.0 * 1024.0);
    let cross_tput = cross_mb / (cross_stats.elapsed_ms.max(1) as f64 / 1000.0);
    println!(
        "3. Cross-FS Greedy + Sparse Skip ({} files, {:.1} MB logical) | Time: {} ms | Throughput: {:.1} MB/s | Written: {:.1} MB | Sparse Zero Saved: {:.1} MB",
        cross_stats.files_copied,
        cross_mb,
        cross_stats.elapsed_ms,
        cross_tput,
        cross_tbw_mb,
        cross_sparse_mb
    );

    // 6. Top-K Greedy Min-Heap Large File Scanner (computed before removing sparse_path, printed in order)
    std::fs::write(btrfs_bench.join("src/archive_big.bin"), vec![0x7Au8; 3 * 1024 * 1024])?;
    let t_heap = Instant::now();
    let top5 = tools::scan_large_files(&src_dir, 1, 5);
    let heap_ms = t_heap.elapsed().as_millis();

    // Prepare dense payload without sparse/extra blobs for pure compression ratio comparison
    let _ = std::fs::remove_file(&sparse_path);
    let _ = std::fs::remove_file(btrfs_bench.join("src/archive_big.bin"));

    // 4. Greedy Entropy-Adaptive ZIP (Stored high-entropy media + Deflate structured text)
    let zip_out = tmp_bench.join("adaptive.zip");
    let zip_stats = utils::compress_paths_to_zip_with_stats(&[src_dir.clone()], &zip_out)?;
    println!(
        "4. Greedy Adaptive ZIP           ({:.1} MB in → {:.1} MB out) | Time: {} ms | Ratio: {:.1}% | Deflate-Skipped Media: {} | TBW Saved: {:.1} MB",
        zip_stats.input_bytes as f64 / (1024.0 * 1024.0),
        zip_stats.output_bytes as f64 / (1024.0 * 1024.0),
        zip_stats.elapsed_ms,
        zip_stats.ratio_pct,
        zip_stats.stored_count,
        zip_stats.tbw_saved_bytes as f64 / (1024.0 * 1024.0)
    );

    // 5. Greedy Solid-Locality Multi-Threaded .tar.zst (Lowest SSD TBW Lossless Archiver)
    let zst_out = tmp_bench.join("optimal.tar.zst");
    let zst_stats = utils::compress_paths_optimal_zst(&[src_dir.clone()], &zst_out)?;
    println!(
        "5. Greedy Solid .tar.zst (MT)    ({:.1} MB in → {:.1} MB out) | Time: {} ms | Ratio: {:.1}% | Throughput: {:.1} MB/s | TBW Saved: {:.1} MB",
        zst_stats.input_bytes as f64 / (1024.0 * 1024.0),
        zst_stats.output_bytes as f64 / (1024.0 * 1024.0),
        zst_stats.elapsed_ms,
        zst_stats.ratio_pct,
        (zst_stats.input_bytes as f64 / (1024.0 * 1024.0)) / (zst_stats.elapsed_ms.max(1) as f64 / 1000.0),
        zst_stats.tbw_saved_bytes as f64 / (1024.0 * 1024.0)
    );

    println!(
        "6. Greedy Min-Heap Top-K Scan    (402 files, >=1MB top-5)   | Time: {} ms | Top hits returned: {} (largest: {})",
        heap_ms,
        top5.len(),
        top5.first().map(|f| f.size_text.as_str()).unwrap_or("-")
    );



    let _ = std::fs::remove_dir_all(&btrfs_bench);
    let _ = std::fs::remove_dir_all(&tmp_bench);
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    if args.bench_io {
        return run_high_volume_io_benchmark();
    }

    let filter = if args.debug { "debug" } else { "info" };
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let runtime = Arc::new(Runtime::new()?);

    if args.check_updates {
        let cfg = runtime.block_on(AppConfig::load(args.config.as_deref()))?;
        let res = utils::updater::perform_configured_update_cycle(
            &cfg,
            true,
            if args.apply_update { Some(true) } else { None },
        )?;
        println!("{}", serde_json::to_string_pretty(&res)?);
        return Ok(());
    }

    if args.update_daemon {
        return runtime.block_on(utils::updater::run_update_daemon(args.config.clone()));
    }

    info!("Starting KaaL File Explorer v{}", env!("CARGO_PKG_VERSION"));

    let config_file_path = AppConfig::config_file_path(args.config.as_deref());
    let config = runtime.block_on(AppConfig::load(args.config.as_deref()))?;
    info!("Configuration loaded");

    let app_state = Arc::new(RwLock::new(
        runtime.block_on(AppState::new(config.clone()))?,
    ));

    if !args.no_sharing && config.sharing.enabled {
        let state_clone = app_state.clone();
        runtime.spawn(async move {
            let st = state_clone.read().await;
            if let Err(e) = st.sharing_manager().write().await.start().await {
                warn!(
                    "LAN sharing server not started (port may already be in use): {}",
                    e
                );
            }
            if let Err(e) = st.network_discovery().write().await.start().await {
                warn!("mDNS network discovery not started: {}", e);
            };
        });
    }

    qml_resources();

    let user_dirs = directories::UserDirs::new();
    let home_pb = user_dirs
        .as_ref()
        .map(|u| u.home_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("/"));

    let file_model = Rc::new(RefCell::new(SimpleListModel::<FileListItem>::default()));
    let secondary_file_model = Rc::new(RefCell::new(SimpleListModel::<FileListItem>::default()));
    let devices_model = Rc::new(RefCell::new(SimpleListModel::<DeviceListItem>::default()));
    let peers_model = Rc::new(RefCell::new(SimpleListModel::<PeerListItem>::default()));
    let transfers_model = Rc::new(RefCell::new(SimpleListModel::<TransferListItem>::default()));
    let cache_model = Rc::new(RefCell::new(SimpleListModel::<CacheListItem>::default()));
    let large_files_model = Rc::new(RefCell::new(SimpleListModel::<LargeFileListItem>::default()));
    let apps_model = Rc::new(RefCell::new(SimpleListModel::<AppListItem>::default()));
    let search_model = Rc::new(RefCell::new(SimpleListModel::<SearchListItem>::default()));
    let booster_model = Rc::new(RefCell::new(SimpleListModel::<BoosterListItem>::default()));
    let booster_engine = Arc::new(booster::BoosterEngine::new());

    let raw_arg = args.path.or(args.target);
    let mut initial_studio_file = String::new();
    let start_path = if let Some(ref arg_str) = raw_arg {
        let p = PathBuf::from(arg_str.strip_prefix("file://").unwrap_or(arg_str));
        if p.is_file() {
            initial_studio_file = p.to_string_lossy().to_string();
            p.parent()
                .map(|d| d.to_string_lossy().to_string())
                .unwrap_or_else(|| home_pb.to_string_lossy().to_string())
        } else {
            p.to_string_lossy().to_string()
        }
    } else {
        config
            .general
            .start_path
            .clone()
            .unwrap_or_else(|| home_pb.to_string_lossy().to_string())
    };

    let sys_app = detect_system_appearance();
    let gh_quick = utils::github::quick_auth_state();
    let icon_resolver = Rc::new(RefCell::new(IconResolver::new()));

    let theme_str = match config.appearance.theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
        Theme::HighContrast => "high_contrast",
        Theme::System => "system",
    };
    let sort_field_str = match config.general.default_sort.field {
        SortField::Size => "size",
        SortField::Modified => "modified",
        SortField::Type => "type",
        SortField::Name => "name",
    };
    let sort_order_str = match config.general.default_sort.order {
        SortOrder::Descending => "descending",
        SortOrder::Ascending => "ascending",
    };

    let pending_update_result = Arc::new(std::sync::Mutex::new(None));
    let update_in_progress = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let saved_update = utils::updater::load_update_state();
    let initial_keybindings_json = serde_json::to_string(&config.resolved_key_bindings())
        .unwrap_or_else(|_| "{}".to_string());

    if config.update.auto_check_updates || config.update.update_daemon_enabled {
        let cfg_bg = config.clone();
        let cfg_path_arg = args.config.clone();
        let pending_bg = pending_update_result.clone();
        let in_prog_bg = update_in_progress.clone();
        runtime.spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            loop {
                let live_cfg = AppConfig::load(cfg_path_arg.as_deref())
                    .await
                    .unwrap_or_else(|_| cfg_bg.clone());
                let interval_secs =
                    (live_cfg.update.update_check_interval_hours.max(1) as i64) * 3600;
                let state = utils::updater::load_update_state();
                let now = chrono::Utc::now().timestamp();
                let should_run = live_cfg.update.auto_check_updates
                    && (state.checked_at == 0 || now.saturating_sub(state.checked_at) >= interval_secs);
                if should_run
                    && !in_prog_bg.swap(true, std::sync::atomic::Ordering::SeqCst)
                {
                    let cfg_run = live_cfg.clone();
                    let res = tokio::task::spawn_blocking(move || {
                        utils::updater::perform_configured_update_cycle(&cfg_run, false, None)
                    })
                    .await;
                    if let Ok(Ok(st)) = res {
                        if let Ok(mut g) = pending_bg.lock() {
                            *g = Some(st);
                        }
                    }
                    in_prog_bg.store(false, std::sync::atomic::Ordering::SeqCst);
                }
                if !live_cfg.update.update_daemon_enabled {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_secs(
                    (interval_secs as u64).clamp(300, 3600),
                ))
                .await;
            }
        });
    }

    let bridge = RefCell::new(AppBridge {
        home_path: home_pb.to_string_lossy().to_string().into(),
        desktop_path: dir_or_home(
            user_dirs
                .as_ref()
                .and_then(|u| u.desktop_dir().map(Path::to_path_buf)),
            &home_pb,
        ),
        documents_path: dir_or_home(
            user_dirs
                .as_ref()
                .and_then(|u| u.document_dir().map(Path::to_path_buf)),
            &home_pb,
        ),
        downloads_path: dir_or_home(
            user_dirs
                .as_ref()
                .and_then(|u| u.download_dir().map(Path::to_path_buf)),
            &home_pb,
        ),
        music_path: dir_or_home(
            user_dirs
                .as_ref()
                .and_then(|u| u.audio_dir().map(Path::to_path_buf)),
            &home_pb,
        ),
        pictures_path: dir_or_home(
            user_dirs
                .as_ref()
                .and_then(|u| u.picture_dir().map(Path::to_path_buf)),
            &home_pb,
        ),
        videos_path: dir_or_home(
            user_dirs
                .as_ref()
                .and_then(|u| u.video_dir().map(Path::to_path_buf)),
            &home_pb,
        ),
        os_name: std::env::consts::OS.into(),
        show_hidden: config.general.show_hidden_files,
        sharing_enabled: !args.no_sharing && config.sharing.enabled,
        theme_mode: theme_str.into(),
        system_theme_detected: sys_app.theme_mode.into(),
        icon_pack_mode: config.appearance.icon_pack.clone().into(),
        system_icon_theme: sys_app.icon_theme_name.into(),
        show_exclusive_toolbar: config.appearance.show_exclusive_toolbar,
        exclusive_tools_csv: config.appearance.exclusive_tools.join(",").into(),
        icon_size: config.appearance.icon_size.clamp(24, 160) as i32,
        single_click_open: config.general.single_click_open,
        confirm_delete: config.general.confirm_delete,
        large_file_min_mb: config.tools.large_file_min_mb as i32,
        sort_field: sort_field_str.into(),
        sort_order: sort_order_str.into(),
        dirs_first: config.general.default_sort.directories_first,
        show_checkboxes: config.general.show_checkboxes,
        auto_mount_removable: config.general.auto_mount_removable,
        card_show_item_count: config.appearance.card_show_item_count,
        card_show_timestamps: config.appearance.card_show_timestamps,
        card_show_type: config.appearance.card_show_type,
        card_show_rating: config.appearance.card_show_rating,
        folder_thumbnails: config.appearance.folder_thumbnails,
        toolbar_expanded: config.appearance.toolbar_expanded,
        active_toolbar_profile: config.appearance.active_toolbar_profile.clone().into(),
        custom_theme_enabled: config.appearance.custom_theme_enabled,
        selected_kde_scheme: config.appearance.selected_kde_scheme.clone().into(),
        custom_bg_color: config.appearance.custom_bg_color.clone().into(),
        custom_surface_color: config.appearance.custom_surface_color.clone().into(),
        custom_sidebar_color: config.appearance.custom_sidebar_color.clone().into(),
        custom_accent_color: config.appearance.custom_accent_color.clone().into(),
        custom_text_color: config.appearance.custom_text_color.clone().into(),
        custom_folder_color: config.appearance.custom_folder_color.clone().into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        github_signed_in: gh_quick.signed_in,
        github_user: gh_quick.username.into(),
        github_auth_source: gh_quick.auth_source.into(),
        keybindings_json: initial_keybindings_json.into(),
        auto_check_updates: config.update.auto_check_updates,
        auto_update_enabled: config.update.auto_update_enabled,
        update_daemon_enabled: config.update.update_daemon_enabled,
        update_check_interval_hours: config.update.update_check_interval_hours as i32,
        update_available: saved_update.update_available
            && !saved_update.restart_required
            && saved_update.latest_version != config.update.skipped_version,
        update_latest_version: saved_update.latest_version.into(),
        update_release_url: saved_update.release_url.into(),
        update_release_notes: saved_update.release_notes.into(),
        update_status_message: saved_update.status_message.into(),
        update_restart_required: saved_update.restart_required,
        studio_open_request_path: initial_studio_file.into(),
        startup_panel: args.panel.clone().unwrap_or_default().into(),
        runtime: Some(runtime.clone()),
        app_state: Some(app_state.clone()),
        app_config: config,
        config_file_path,
        metadata_store: utils::metadata::MetadataStore::load(),
        pending_update_result,
        update_in_progress,
        icon_resolver: Some(icon_resolver),
        file_model: Some(file_model.clone()),
        secondary_file_model: Some(secondary_file_model.clone()),
        devices_model: Some(devices_model.clone()),
        peers_model: Some(peers_model.clone()),
        transfers_model: Some(transfers_model.clone()),
        cache_model: Some(cache_model.clone()),
        large_files_model: Some(large_files_model.clone()),
        apps_model: Some(apps_model.clone()),
        search_model: Some(search_model.clone()),
        booster_model: Some(booster_model.clone()),
        booster_engine: Some(booster_engine.clone()),
        booster_rows: Vec::new(),
        ..Default::default()
    });

    bridge.borrow_mut().navigate_internal(&start_path, true);
    bridge
        .borrow_mut()
        .load_secondary_directory(&home_pb.to_string_lossy());
    bridge.borrow_mut().refresh_devices();

    // Create QmlEngine after bridge and list models so Rust drops `engine`
    // before context-bound QObjects on exit (avoiding QML null-object teardown errors).
    let mut engine = QmlEngine::new();

    engine.set_object_property(QString::from("appBridge"), unsafe {
        QObjectPinned::new(&bridge)
    });
    engine.set_object_property(QString::from("fileModel"), unsafe {
        QObjectPinned::new(&*file_model)
    });
    engine.set_object_property(QString::from("secondaryFileModel"), unsafe {
        QObjectPinned::new(&*secondary_file_model)
    });
    engine.set_object_property(QString::from("devicesModel"), unsafe {
        QObjectPinned::new(&*devices_model)
    });
    engine.set_object_property(QString::from("peersModel"), unsafe {
        QObjectPinned::new(&*peers_model)
    });
    engine.set_object_property(QString::from("transfersModel"), unsafe {
        QObjectPinned::new(&*transfers_model)
    });
    engine.set_object_property(QString::from("cacheModel"), unsafe {
        QObjectPinned::new(&*cache_model)
    });
    engine.set_object_property(QString::from("largeFilesModel"), unsafe {
        QObjectPinned::new(&*large_files_model)
    });
    engine.set_object_property(QString::from("appsModel"), unsafe {
        QObjectPinned::new(&*apps_model)
    });
    engine.set_object_property(QString::from("searchModel"), unsafe {
        QObjectPinned::new(&*search_model)
    });
    engine.set_object_property(QString::from("boosterModel"), unsafe {
        QObjectPinned::new(&*booster_model)
    });

    engine.load_file(QString::from("qrc:/main.qml"));

    let ping = engine.invoke_method(QByteArray::from("ping"), &[]);
    if !ping.to_bool() {
        error!(
            "Failed to instantiate QML UI (qrc:/main.qml). Exiting instead of running headless."
        );
        anyhow::bail!("QML root window failed to load");
    }

    info!("QML loaded and window instantiated, starting event loop");
    engine.exec();

    Ok(())
}
