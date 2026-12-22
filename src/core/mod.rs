//! Core application types and configuration

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;
use toml;

pub fn default_exclusive_tools() -> Vec<String> {
    vec![
        "search".to_string(),
        "cache".to_string(),
        "large_files".to_string(),
        "uninstaller".to_string(),
        "studio".to_string(),
        "split_view".to_string(),
        "terminal".to_string(),
        "drives".to_string(),
        "github".to_string(),
        "themes".to_string(),
        "services".to_string(),
        "preferences".to_string(),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolbarProfile {
    pub name: String,
    pub tools: Vec<String>,
    #[serde(default)]
    pub custom_labels: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub custom_icons: std::collections::HashMap<String, String>,
}

pub fn default_toolbar_profiles() -> Vec<ToolbarProfile> {
    vec![
        ToolbarProfile {
            name: "KaaL Complete Suite".to_string(),
            tools: default_exclusive_tools(),
            custom_labels: Default::default(),
            custom_icons: Default::default(),
        },
        ToolbarProfile {
            name: "Explorer Classic".to_string(),
            tools: vec![
                "new_folder".to_string(),
                "cut".to_string(),
                "copy".to_string(),
                "paste".to_string(),
                "batch_rename".to_string(),
                "checkboxes".to_string(),
                "drives".to_string(),
                "preferences".to_string(),
            ],
            custom_labels: Default::default(),
            custom_icons: Default::default(),
        },
        ToolbarProfile {
            name: "Dolphin Power User".to_string(),
            tools: vec![
                "split_view".to_string(),
                "inspector".to_string(),
                "terminal".to_string(),
                "search".to_string(),
                "services".to_string(),
                "themes".to_string(),
                "preferences".to_string(),
            ],
            custom_labels: Default::default(),
            custom_icons: Default::default(),
        },
        ToolbarProfile {
            name: "Minimal Studio".to_string(),
            tools: vec![
                "search".to_string(),
                "studio".to_string(),
                "themes".to_string(),
                "preferences".to_string(),
            ],
            custom_labels: Default::default(),
            custom_icons: Default::default(),
        },
    ]
}

fn default_icon_pack() -> String {
    "system".to_string()
}

fn default_toolbar_profile_name() -> String {
    "KaaL Complete Suite".to_string()
}

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

fn default_large_file_mb() -> u64 {
    50
}

fn default_max_search_results() -> usize {
    400
}

fn default_bg_color() -> String {
    "#052329".to_string()
}

fn default_surface_color() -> String {
    "#072f37".to_string()
}

fn default_sidebar_color() -> String {
    "#041c21".to_string()
}

fn default_accent_color() -> String {
    "#00d4b8".to_string()
}

fn default_text_color() -> String {
    "#d8f5f1".to_string()
}

fn default_folder_color() -> String {
    "#0e8a7d".to_string()
}

pub fn default_key_bindings() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    // Navigation
    map.insert("go_back".to_string(), "Backspace".to_string());
    map.insert("go_forward".to_string(), "Alt+Right".to_string());
    map.insert("go_up".to_string(), "Alt+Up".to_string());
    map.insert("go_home".to_string(), "Alt+Home".to_string());
    map.insert("focus_location".to_string(), "Ctrl+L".to_string());
    map.insert("refresh".to_string(), "F5".to_string());
    // Selection & File Operations
    map.insert("open_selected".to_string(), "Return".to_string());
    map.insert("rename_item".to_string(), "F2".to_string());
    map.insert("delete_trash".to_string(), "Delete".to_string());
    map.insert("delete_permanent".to_string(), "Shift+Delete".to_string());
    map.insert("duplicate_item".to_string(), "Ctrl+D".to_string());
    map.insert("new_folder".to_string(), "Ctrl+Shift+N".to_string());
    map.insert("new_file".to_string(), "Ctrl+Alt+N".to_string());
    map.insert("select_all".to_string(), "Ctrl+A".to_string());
    map.insert("invert_selection".to_string(), "Ctrl+I".to_string());
    map.insert("clear_selection".to_string(), "Escape".to_string());
    map.insert("cut".to_string(), "Ctrl+X".to_string());
    map.insert("copy".to_string(), "Ctrl+C".to_string());
    map.insert("paste".to_string(), "Ctrl+V".to_string());
    map.insert("compress_zip".to_string(), "Ctrl+Shift+Z".to_string());
    // Search, View & Tabs
    map.insert("filter_folder".to_string(), "Ctrl+F".to_string());
    map.insert("recursive_search".to_string(), "Ctrl+Shift+F".to_string());
    map.insert("toggle_hidden".to_string(), "Ctrl+H".to_string());
    map.insert("new_tab".to_string(), "Ctrl+T".to_string());
    map.insert("close_tab".to_string(), "Ctrl+W".to_string());
    map.insert("next_tab".to_string(), "Ctrl+Tab".to_string());
    map.insert("prev_tab".to_string(), "Ctrl+Shift+Tab".to_string());
    map.insert("view_grid".to_string(), "Ctrl+1".to_string());
    map.insert("view_list".to_string(), "Ctrl+2".to_string());
    map.insert("view_compact".to_string(), "Ctrl+3".to_string());
    // Panels & Tools
    map.insert("toggle_split_view".to_string(), "F3".to_string());
    map.insert("switch_pane".to_string(), "F6".to_string());
    map.insert("toggle_inspector".to_string(), "F11".to_string());
    map.insert("toggle_sidebar".to_string(), "Ctrl+B".to_string());
    map.insert("toggle_terminal".to_string(), "Shift+F4".to_string());
    map.insert("open_external_terminal".to_string(), "F4".to_string());
    map.insert("toggle_sharing".to_string(), "Ctrl+Shift+P".to_string());
    map.insert("open_preferences".to_string(), "Ctrl+,".to_string());
    map.insert("open_studio".to_string(), "F12".to_string());
    map.insert("open_booster".to_string(), "Ctrl+K".to_string());
    map
}

fn default_update_interval_hours() -> u32 {
    6
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfig {
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_false")]
    pub auto_update_enabled: bool,
    #[serde(default = "default_true")]
    pub update_daemon_enabled: bool,
    #[serde(default = "default_update_interval_hours")]
    pub update_check_interval_hours: u32,
    #[serde(default)]
    pub skipped_version: String,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            auto_check_updates: true,
            auto_update_enabled: false,
            update_daemon_enabled: true,
            update_check_interval_hours: default_update_interval_hours(),
            skipped_version: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub general: GeneralConfig,
    pub appearance: AppearanceConfig,
    pub sharing: SharingConfig,
    pub performance: PerformanceConfig,
    #[serde(default)]
    pub tools: ToolsConfig,
    #[serde(default = "default_key_bindings")]
    pub keybindings: BTreeMap<String, String>,
    #[serde(default)]
    pub update: UpdateConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub start_path: Option<String>,
    pub show_hidden_files: bool,
    pub single_click_open: bool,
    pub confirm_delete: bool,
    pub trash_enabled: bool,
    pub default_sort: SortConfig,
    #[serde(default = "default_true")]
    pub show_checkboxes: bool,
    #[serde(default = "default_true")]
    pub auto_mount_removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortConfig {
    pub field: SortField,
    pub order: SortOrder,
    pub directories_first: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SortField {
    Name,
    Size,
    Modified,
    Type,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub theme: Theme,
    pub icon_size: u32,
    pub show_preview: bool,
    pub preview_max_size: u64,
    pub font_family: String,
    pub font_size: u32,
    #[serde(default = "default_icon_pack")]
    pub icon_pack: String,
    #[serde(default = "default_true")]
    pub show_exclusive_toolbar: bool,
    #[serde(default = "default_exclusive_tools")]
    pub exclusive_tools: Vec<String>,
    #[serde(default = "default_false")]
    pub toolbar_expanded: bool,
    #[serde(default = "default_toolbar_profile_name")]
    pub active_toolbar_profile: String,
    #[serde(default = "default_toolbar_profiles")]
    pub toolbar_profiles: Vec<ToolbarProfile>,
    #[serde(default = "default_true")]
    pub card_show_item_count: bool,
    #[serde(default = "default_true")]
    pub card_show_timestamps: bool,
    #[serde(default = "default_true")]
    pub card_show_type: bool,
    #[serde(default = "default_true")]
    pub card_show_rating: bool,
    #[serde(default = "default_true")]
    pub folder_thumbnails: bool,
    #[serde(default = "default_false")]
    pub custom_theme_enabled: bool,
    #[serde(default)]
    pub selected_kde_scheme: String,
    #[serde(default = "default_bg_color")]
    pub custom_bg_color: String,
    #[serde(default = "default_surface_color")]
    pub custom_surface_color: String,
    #[serde(default = "default_sidebar_color")]
    pub custom_sidebar_color: String,
    #[serde(default = "default_accent_color")]
    pub custom_accent_color: String,
    #[serde(default = "default_text_color")]
    pub custom_text_color: String,
    #[serde(default = "default_folder_color")]
    pub custom_folder_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
    HighContrast,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharingConfig {
    pub enabled: bool,
    pub device_name: String,
    pub port: u16,
    pub discovery_port: u16,
    pub auto_accept: bool,
    pub max_concurrent_transfers: usize,
    pub transfer_timeout_secs: u64,
    pub encryption_enabled: bool,
    pub allowed_networks: Vec<String>,
    pub save_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    pub max_file_watchers: usize,
    pub thumbnail_cache_size_mb: u64,
    pub directory_load_batch: usize,
    pub async_io_threads: usize,
    pub prefetch_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsConfig {
    #[serde(default = "default_large_file_mb")]
    pub large_file_min_mb: u64,
    #[serde(default = "default_max_search_results")]
    pub max_search_results: usize,
    #[serde(default)]
    pub include_hidden_in_search: bool,
    #[serde(default)]
    pub enabled_services: Vec<String>,
    #[serde(default)]
    pub disabled_services: Vec<String>,
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            large_file_min_mb: default_large_file_mb(),
            max_search_results: default_max_search_results(),
            include_hidden_in_search: false,
            enabled_services: crate::utils::kde_store::default_enabled_service_ids(),
            disabled_services: Vec::new(),
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            general: GeneralConfig {
                start_path: None,
                show_hidden_files: false,
                single_click_open: false,
                confirm_delete: true,
                trash_enabled: true,
                default_sort: SortConfig {
                    field: SortField::Name,
                    order: SortOrder::Ascending,
                    directories_first: true,
                },
                show_checkboxes: true,
                auto_mount_removable: true,
            },
            appearance: AppearanceConfig {
                theme: Theme::System,
                icon_size: 48,
                show_preview: true,
                preview_max_size: 50 * 1024 * 1024,
                font_family: "Noto Sans".to_string(),
                font_size: 13,
                icon_pack: default_icon_pack(),
                show_exclusive_toolbar: true,
                exclusive_tools: default_exclusive_tools(),
                toolbar_expanded: false,
                active_toolbar_profile: default_toolbar_profile_name(),
                toolbar_profiles: default_toolbar_profiles(),
                card_show_item_count: true,
                card_show_timestamps: true,
                card_show_type: true,
                card_show_rating: true,
                folder_thumbnails: true,
                custom_theme_enabled: false,
                selected_kde_scheme: String::new(),
                custom_bg_color: default_bg_color(),
                custom_surface_color: default_surface_color(),
                custom_sidebar_color: default_sidebar_color(),
                custom_accent_color: default_accent_color(),
                custom_text_color: default_text_color(),
                custom_folder_color: default_folder_color(),
            },
            sharing: SharingConfig {
                enabled: true,
                device_name: whoami::username(),
                port: 8765,
                discovery_port: 8766,
                auto_accept: false,
                max_concurrent_transfers: 4,
                transfer_timeout_secs: 300,
                encryption_enabled: true,
                allowed_networks: vec![
                    "192.168.0.0/16".to_string(),
                    "10.0.0.0/8".to_string(),
                    "172.16.0.0/12".to_string(),
                ],
                save_path: None,
            },
            performance: PerformanceConfig {
                max_file_watchers: 8192,
                thumbnail_cache_size_mb: 256,
                directory_load_batch: 100,
                async_io_threads: num_cpus::get(),
                prefetch_enabled: true,
            },
            tools: ToolsConfig::default(),
            keybindings: default_key_bindings(),
            update: UpdateConfig::default(),
        }
    }
}

impl AppConfig {
    /// Returns all key bindings with any missing newly-introduced actions filled from defaults.
    pub fn resolved_key_bindings(&self) -> BTreeMap<String, String> {
        let mut merged = default_key_bindings();
        for (k, v) in &self.keybindings {
            merged.insert(k.clone(), v.clone());
        }
        merged
    }
}

impl AppConfig {
    pub fn config_file_path(config_path: Option<&str>) -> PathBuf {
        if let Some(p) = config_path {
            PathBuf::from(p)
        } else if let Some(proj_dirs) = ProjectDirs::from("com", "kaal", "file-explorer") {
            proj_dirs.config_dir().join("config.toml")
        } else {
            PathBuf::from("config.toml")
        }
    }

    pub async fn load(config_path: Option<&str>) -> Result<Self> {
        let path = Self::config_file_path(config_path);

        if path.exists() {
            let content = tokio::fs::read_to_string(&path).await?;
            let config: AppConfig = toml::from_str(&content).unwrap_or_else(|_| Self::default());
            Ok(config)
        } else {
            let config = Self::default();
            config.save(&path).await?;
            Ok(config)
        }
    }

    pub async fn save(&self, path: &Path) -> Result<()> {
        let content = toml::to_string_pretty(self)?;
        let p = path.to_path_buf();
        tokio::task::spawn_blocking(move || crate::utils::write_if_changed(&p, content.as_bytes()))
            .await??;
        Ok(())
    }

    pub fn save_sync(&self, path: &Path) -> Result<()> {
        let content = toml::to_string_pretty(self)?;
        crate::utils::write_if_changed(path, content.as_bytes())?;
        Ok(())
    }
}

pub struct AppState {
    config: AppConfig,
    file_system: Arc<RwLock<crate::fs::FileSystem>>,
    sharing_manager: Arc<RwLock<crate::sharing::SharingManager>>,
    network_discovery: Arc<RwLock<crate::network::NetworkDiscovery>>,
}

impl AppState {
    pub async fn new(config: AppConfig) -> Result<Self> {
        let file_system = Arc::new(RwLock::new(crate::fs::FileSystem::new(&config).await?));
        let sharing_manager = Arc::new(RwLock::new(
            crate::sharing::SharingManager::new(&config.sharing).await?,
        ));
        let network_discovery = Arc::new(RwLock::new(
            crate::network::NetworkDiscovery::new(&config.sharing).await?,
        ));

        Ok(Self {
            config,
            file_system,
            sharing_manager,
            network_discovery,
        })
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn file_system(&self) -> &Arc<RwLock<crate::fs::FileSystem>> {
        &self.file_system
    }

    pub fn sharing_manager(&self) -> &Arc<RwLock<crate::sharing::SharingManager>> {
        &self.sharing_manager
    }

    pub fn network_discovery(&self) -> &Arc<RwLock<crate::network::NetworkDiscovery>> {
        &self.network_discovery
    }
}
