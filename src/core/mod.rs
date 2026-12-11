//! Core application types and configuration

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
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
        "preferences".to_string(),
    ]
}

fn default_icon_pack() -> String {
    "system".to_string()
}

fn default_true() -> bool {
    true
}

fn default_large_file_mb() -> u64 {
    50
}

fn default_max_search_results() -> usize {
    400
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub general: GeneralConfig,
    pub appearance: AppearanceConfig,
    pub sharing: SharingConfig,
    pub performance: PerformanceConfig,
    #[serde(default)]
    pub tools: ToolsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub start_path: Option<String>,
    pub show_hidden_files: bool,
    pub single_click_open: bool,
    pub confirm_delete: bool,
    pub trash_enabled: bool,
    pub default_sort: SortConfig,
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
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            large_file_min_mb: default_large_file_mb(),
            max_search_results: default_max_search_results(),
            include_hidden_in_search: false,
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
        }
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
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let content = toml::to_string_pretty(self)?;
        tokio::fs::write(path, content).await?;
        Ok(())
    }

    pub fn save_sync(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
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
