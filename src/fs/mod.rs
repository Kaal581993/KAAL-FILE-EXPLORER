//! File system operations and models

pub mod drives;

use anyhow::{Context, Result};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tokio::time::{interval, Duration};
use tracing::warn;

use crate::core::AppConfig;

pub struct FileSystem {
    config: AppConfig,
    watchers: HashMap<PathBuf, RecommendedWatcher>,
    watch_tx: mpsc::UnboundedSender<FsEvent>,
    watch_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<FsEvent>>>>,
    sd_health_monitor: Arc<RwLock<SdHealthMonitor>>,
}

#[derive(Debug, Clone)]
pub enum FsEvent {
    Created(PathBuf),
    Modified(PathBuf),
    Removed(PathBuf),
    Renamed(PathBuf, PathBuf),
    Error(String),
}

impl FileSystem {
    pub async fn new(config: &AppConfig) -> Result<Self> {
        let (tx, rx) = mpsc::unbounded_channel();
        let sd_health_monitor = Arc::new(RwLock::new(SdHealthMonitor::new().await?));

        Ok(Self {
            config: config.clone(),
            watchers: HashMap::new(),
            watch_tx: tx,
            watch_rx: Arc::new(RwLock::new(Some(rx))),
            sd_health_monitor,
        })
    }

    pub async fn read_dir(&self, path: &Path) -> Result<Vec<FileEntry>> {
        self.read_dir_with_options(path, self.config.general.show_hidden_files).await
    }

    pub async fn read_dir_with_options(&self, path: &Path, show_hidden: bool) -> Result<Vec<FileEntry>> {
        let mut entries = Vec::new();
        let mut dir = tokio::fs::read_dir(path).await?;

        while let Some(entry) = dir.next_entry().await? {
            let path = entry.path();

            if !show_hidden && is_hidden(&path) {
                continue;
            }

            let metadata = match tokio::fs::metadata(&path).await {
                Ok(m) => m,
                Err(_) => match tokio::fs::symlink_metadata(&path).await {
                    Ok(m) => m,
                    Err(_) => continue,
                },
            };

            if let Ok(file_entry) = FileEntry::from_metadata(&path, metadata).await {
                entries.push(file_entry);
            }
        }

        // Sort according to config
        let descending = matches!(self.config.general.default_sort.order, crate::core::SortOrder::Descending);
        let dirs_first = self.config.general.default_sort.directories_first;
        let sort_field = self.config.general.default_sort.field.clone();

        entries.sort_by(|a, b| {
            if dirs_first {
                match (a.is_dir, b.is_dir) {
                    (true, false) => return std::cmp::Ordering::Less,
                    (false, true) => return std::cmp::Ordering::Greater,
                    _ => {}
                }
            }

            let cmp = match sort_field {
                crate::core::SortField::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                crate::core::SortField::Size => a.size.cmp(&b.size),
                crate::core::SortField::Modified => a.modified.cmp(&b.modified),
                crate::core::SortField::Type => a.file_type.cmp(&b.file_type),
            };

            if descending {
                cmp.reverse()
            } else {
                cmp
            }
        });

        Ok(entries)
    }

    pub fn free_space_for_path(path: &Path) -> u64 {
        let disks = Disks::new_with_refreshed_list();
        let mut best_len = 0usize;
        let mut best_avail = 0u64;
        for disk in disks.list() {
            let mp = disk.mount_point();
            if path.starts_with(mp) {
                let len = mp.as_os_str().len();
                if len >= best_len {
                    best_len = len;
                    best_avail = disk.available_space();
                }
            }
        }
        best_avail
    }

    pub async fn get_metadata(&self, path: &Path) -> Result<FileMetadata> {
        let metadata = tokio::fs::metadata(path).await?;
        Ok(FileMetadata::from_std(metadata, path))
    }

    pub async fn copy(&self, src: &Path, dst: &Path, progress_tx: Option<mpsc::Sender<CopyProgress>>) -> Result<()> {
        if src.is_dir() {
            self.copy_dir_recursive(src, dst, progress_tx).await
        } else {
            self.copy_file(src, dst, progress_tx).await
        }
    }

    async fn copy_file(&self, src: &Path, dst: &Path, progress_tx: Option<mpsc::Sender<CopyProgress>>) -> Result<()> {
        let mut src_file = tokio::fs::File::open(src).await?;
        let mut dst_file = tokio::fs::File::create(dst).await?;
        let total_size = src_file.metadata().await?.len();
        let mut copied = 0u64;
        let mut buffer = vec![0u8; 1024 * 1024]; // 1MB buffer

        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        loop {
            let n = src_file.read(&mut buffer).await?;
            if n == 0 {
                break;
            }
            dst_file.write_all(&buffer[..n]).await?;
            copied += n as u64;

            if let Some(ref tx) = progress_tx {
                let _ = tx.send(CopyProgress { copied, total: total_size }).await;
            }
        }

        dst_file.flush().await?;
        Ok(())
    }

    async fn copy_dir_recursive(&self, src: &Path, dst: &Path, progress_tx: Option<mpsc::Sender<CopyProgress>>) -> Result<()> {
        tokio::fs::create_dir_all(dst).await?;
        let mut entries = tokio::fs::read_dir(src).await?;

        while let Some(entry) = entries.next_entry().await? {
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());

            if src_path.is_dir() {
                // Use Box::pin to avoid infinite recursion in async fn
                Box::pin(self.copy_dir_recursive(&src_path, &dst_path, progress_tx.clone())).await?;
            } else {
                self.copy_file(&src_path, &dst_path, progress_tx.clone()).await?;
            }
        }

        Ok(())
    }

    pub async fn move_item(&self, src: &Path, dst: &Path) -> Result<()> {
        tokio::fs::rename(src, dst).await?;
        Ok(())
    }

    pub async fn delete(&self, path: &Path, use_trash: bool) -> Result<()> {
        if use_trash && self.config.general.trash_enabled {
            self.move_to_trash(path).await?
        } else {
            if path.is_dir() {
                tokio::fs::remove_dir_all(path).await?
            } else {
                tokio::fs::remove_file(path).await?
            }
        }
        Ok(())
    }

    async fn move_to_trash(&self, path: &Path) -> Result<()> {
        // Use gio trash or kioclient if available, otherwise fall back to freedesktop trash dir
        if let Ok(status) = tokio::process::Command::new("gio")
            .arg("trash")
            .arg(path)
            .status()
            .await
        {
            if status.success() {
                return Ok(());
            }
        }

        if let Some(base_dirs) = directories::BaseDirs::new() {
            let trash_dir = base_dirs.data_local_dir().join("Trash");
            let files_dir = trash_dir.join("files");
            let info_dir = trash_dir.join("info");
            tokio::fs::create_dir_all(&files_dir).await?;
            tokio::fs::create_dir_all(&info_dir).await?;

            let orig_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("item");
            let unique = format!(
                "{}_{}",
                chrono::Utc::now().timestamp_millis(),
                orig_name
            );
            let dst = files_dir.join(&unique);
            let info_path = info_dir.join(format!("{}.trashinfo", unique));
            let deletion_date = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S");
            let info_content = format!(
                "[Trash Info]\nPath={}\nDeletionDate={}\n",
                path.to_string_lossy(),
                deletion_date
            );
            tokio::fs::write(&info_path, info_content).await?;
            tokio::fs::rename(path, &dst).await?;
            return Ok(());
        }

        if path.is_dir() {
            tokio::fs::remove_dir_all(path).await?
        } else {
            tokio::fs::remove_file(path).await?
        }
        Ok(())
    }

    pub async fn create_dir(&self, path: &Path) -> Result<()> {
        tokio::fs::create_dir_all(path).await.context("Failed to create directory")
    }

    pub async fn watch(&mut self, path: &Path) -> Result<()> {
        if self.watchers.contains_key(path) {
            return Ok(());
        }

        let tx = self.watch_tx.clone();
        let mut watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    let _ = tx.send(match event.kind {
                        EventKind::Create(_) => FsEvent::Created(event.paths[0].clone()),
                        EventKind::Modify(_) => FsEvent::Modified(event.paths[0].clone()),
                        EventKind::Remove(_) => FsEvent::Removed(event.paths[0].clone()),
                        _ => return,
                    });
                }
            },
            notify::Config::default(),
        )?;

        watcher.watch(path, RecursiveMode::NonRecursive)?;
        self.watchers.insert(path.to_path_buf(), watcher);
        Ok(())
    }

    pub async fn unwatch(&mut self, path: &Path) -> Result<()> {
        if let Some(watcher) = self.watchers.remove(path) {
            drop(watcher);
        }
        Ok(())
    }

    pub async fn take_watch_receiver(&mut self) -> Option<mpsc::UnboundedReceiver<FsEvent>> {
        self.watch_rx.write().await.take()
    }

    pub fn sd_health_monitor(&self) -> Arc<RwLock<SdHealthMonitor>> {
        self.sd_health_monitor.clone()
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub modified: i64,
    pub accessed: i64,
    pub created: i64,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub file_type: String,
    pub mime_type: String,
    pub permissions: String,
    pub owner: String,
    pub group: String,
    pub extended_attrs: HashMap<String, String>,
}

fn system_time_to_unix(t: std::io::Result<std::time::SystemTime>) -> i64 {
    t.ok()
        .and_then(|st| st.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl FileEntry {
    async fn from_metadata(path: &Path, metadata: Metadata) -> Result<Self> {
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let is_symlink = tokio::fs::symlink_metadata(path)
            .await
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(metadata.is_symlink());

        let file_type = if metadata.is_dir() {
            "directory"
        } else if is_symlink {
            "symlink"
        } else {
            "file"
        }.to_string();

        let mime_type = if metadata.is_dir() {
            "inode/directory".to_string()
        } else {
            mime_guess::from_path(path).first_or_octet_stream().to_string()
        };

        #[cfg(unix)]
        let permissions = {
            use std::os::unix::fs::MetadataExt;
            format!("{:o}", metadata.mode() & 0o777)
        };
        #[cfg(not(unix))]
        let permissions = "644".to_string();

        #[cfg(unix)]
        let (owner, group) = {
            use std::os::unix::fs::MetadataExt;
            (metadata.uid().to_string(), metadata.gid().to_string())
        };
        #[cfg(not(unix))]
        let (owner, group) = ("user".to_string(), "group".to_string());

        Ok(Self {
            name,
            path: path.to_string_lossy().to_string(),
            size: metadata.len(),
            modified: system_time_to_unix(metadata.modified()),
            accessed: system_time_to_unix(metadata.accessed()),
            created: system_time_to_unix(metadata.created()),
            is_dir: metadata.is_dir(),
            is_symlink,
            file_type,
            mime_type,
            permissions,
            owner,
            group,
            extended_attrs: HashMap::new(),
        })
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileMetadata {
    pub size: u64,
    pub modified: i64,
    pub accessed: i64,
    pub created: i64,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub permissions: String,
    pub owner: String,
    pub group: String,
    pub inode: u64,
    pub device: u64,
    pub hard_links: u64,
}

impl FileMetadata {
    fn from_std(metadata: Metadata, _path: &Path) -> Self {
        #[cfg(unix)]
        let (inode, device, hard_links) = {
            use std::os::unix::fs::MetadataExt;
            (metadata.ino(), metadata.dev(), metadata.nlink())
        };
        #[cfg(not(unix))]
        let (inode, device, hard_links) = (0, 0, 1);

        Self {
            size: metadata.len(),
            modified: system_time_to_unix(metadata.modified()),
            accessed: system_time_to_unix(metadata.accessed()),
            created: system_time_to_unix(metadata.created()),
            is_dir: metadata.is_dir(),
            is_symlink: metadata.is_symlink(),
            permissions: "644".to_string(),
            owner: "user".to_string(),
            group: "group".to_string(),
            inode,
            device,
            hard_links,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CopyProgress {
    pub copied: u64,
    pub total: u64,
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.starts_with('.'))
        .unwrap_or(false)
}

// ============================================================================
// SD Card Health Monitor
// ============================================================================

use sysinfo::{System, Disks};

pub struct SdHealthMonitor {
    system: System,
    disks: Disks,
    devices: HashMap<String, SdDeviceInfo>,
    last_check: HashMap<String, std::time::Instant>,
    check_interval: Duration,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SdDeviceInfo {
    pub name: String,
    pub mount_point: String,
    pub device_path: String,
    pub total_space: u64,
    pub available_space: u64,
    pub used_space: u64,
    pub file_system: String,
    pub is_removable: bool,
    pub is_sd_card: bool,
    pub health: SdHealthStatus,
    pub smart_data: Option<SmartData>,
    pub last_updated: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct SdHealthStatus {
    pub overall: HealthLevel,
    pub wear_level: Option<u8>, // 0-100%
    pub bad_blocks: Option<u64>,
    pub temperature: Option<i16>, // Celsius
    pub power_cycles: Option<u32>,
    pub power_on_hours: Option<u32>,
    pub errors: Vec<HealthError>,
    pub warnings: Vec<HealthWarning>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum HealthLevel {
    Healthy,
    Warning,
    Critical,
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct HealthError {
    pub code: String,
    pub message: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct HealthWarning {
    pub code: String,
    pub message: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SmartData {
    pub raw_read_error_rate: Option<u64>,
    pub spin_up_time: Option<u32>,
    pub start_stop_count: Option<u32>,
    pub reallocated_sectors_count: Option<u32>,
    pub seek_error_rate: Option<u64>,
    pub power_on_hours: Option<u32>,
    pub spin_retry_count: Option<u32>,
    pub power_cycle_count: Option<u32>,
    pub runtime_bad_block: Option<u32>,
    pub end_to_end_error: Option<u32>,
    pub reported_uncorrect: Option<u32>,
    pub command_timeout: Option<u32>,
    pub high_fly_writes: Option<u32>,
    pub airflow_temperature_cel: Option<i16>,
    pub temperature_celsius: Option<i16>,
    pub hardware_ecc_recovered: Option<u64>,
    pub reallocated_event_count: Option<u32>,
    pub current_pending_sector: Option<u32>,
    pub offline_uncorrectable: Option<u32>,
    pub udma_crc_error_count: Option<u32>,
    pub multi_zone_error_rate: Option<u64>,
}

impl SdHealthMonitor {
    pub async fn new() -> Result<Self> {
        let system = System::new_all();
        let disks = Disks::new_with_refreshed_list();

        Ok(Self {
            system,
            disks,
            devices: HashMap::new(),
            last_check: HashMap::new(),
            check_interval: Duration::from_secs(60),
        })
    }

    pub async fn scan_devices(&mut self) -> Result<Vec<SdDeviceInfo>> {
        self.system.refresh_all();
        self.disks.refresh_list();
        let mut devices = Vec::new();

        for disk in self.disks.list() {
            let mount_point = disk.mount_point().to_string_lossy().to_string();
            let device_path = format!("/dev/{}", disk.name().to_string_lossy());

            // Check if it's an SD card
            let is_sd = self.is_sd_card(&device_path).await;

            let mut info = SdDeviceInfo {
                name: disk.name().to_string_lossy().to_string(),
                mount_point: mount_point.clone(),
                device_path: device_path.clone(),
                total_space: disk.total_space(),
                available_space: disk.available_space(),
                used_space: disk.total_space().saturating_sub(disk.available_space()),
                file_system: disk.file_system().to_string_lossy().to_string(),
                is_removable: disk.is_removable(),
                is_sd_card: is_sd,
                health: SdHealthStatus {
                    overall: HealthLevel::Unknown,
                    wear_level: None,
                    bad_blocks: None,
                    temperature: None,
                    power_cycles: None,
                    power_on_hours: None,
                    errors: Vec::new(),
                    warnings: Vec::new(),
                },
                smart_data: None,
                last_updated: chrono::Utc::now().timestamp(),
            };

            // Get SMART data for SD cards
            if is_sd {
                if let Ok(smart) = self.get_smart_data(&device_path).await {
                    info.smart_data = Some(smart.clone());
                    info.health = self.analyze_health(&smart);
                }
            }

            devices.push(info);
        }

        self.devices = devices.iter().map(|d| (d.mount_point.clone(), d.clone())).collect();
        Ok(devices)
    }

    async fn is_sd_card(&self, device_path: &str) -> bool {
        // Check if device is an SD card by looking at kernel info
        let name = device_path.strip_prefix("/dev/").unwrap_or(device_path);
        let sys_path = format!("/sys/block/{}/device/type", name);
        if let Ok(content) = tokio::fs::read_to_string(&sys_path).await {
            // Type 0 = disk, but we need to check if it's MMC/SD
            return content.trim() == "0" && self.is_mmc_device(device_path).await;
        }
        false
    }

    async fn is_mmc_device(&self, device_path: &str) -> bool {
        let name = device_path.strip_prefix("/dev/").unwrap_or(device_path);
        let sys_path = format!("/sys/block/{}/device/modalias", name);
        if let Ok(content) = tokio::fs::read_to_string(&sys_path).await {
            return content.contains("mmc") || content.contains("sd");
        }
        false
    }

    async fn get_smart_data(&self, device_path: &str) -> Result<SmartData> {
        // Use smartctl to get SMART data
        let output = tokio::process::Command::new("smartctl")
            .args(["-A", "-j", device_path])
            .output()
            .await?;

        if !output.status.success() {
            return Err(anyhow::anyhow!("smartctl failed"));
        }

        let json: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        self.parse_smart_json(&json)
    }

    fn parse_smart_json(&self, json: &serde_json::Value) -> Result<SmartData> {
        let mut smart = SmartData {
            raw_read_error_rate: None,
            spin_up_time: None,
            start_stop_count: None,
            reallocated_sectors_count: None,
            seek_error_rate: None,
            power_on_hours: None,
            spin_retry_count: None,
            power_cycle_count: None,
            runtime_bad_block: None,
            end_to_end_error: None,
            reported_uncorrect: None,
            command_timeout: None,
            high_fly_writes: None,
            airflow_temperature_cel: None,
            temperature_celsius: None,
            hardware_ecc_recovered: None,
            reallocated_event_count: None,
            current_pending_sector: None,
            offline_uncorrectable: None,
            udma_crc_error_count: None,
            multi_zone_error_rate: None,
        };

        if let Some(ata_attrs) = json.get("ata_smart_attributes").and_then(|v| v.get("table")) {
            if let Some(attrs) = ata_attrs.as_array() {
                for attr in attrs {
                    let id = attr.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                    let raw = attr.get("raw").and_then(|v| v.get("value")).and_then(|v| v.as_u64());

                    match id {
                        1 => smart.raw_read_error_rate = raw,
                        3 => smart.spin_up_time = raw.map(|v| v as u32),
                        4 => smart.start_stop_count = raw.map(|v| v as u32),
                        5 => smart.reallocated_sectors_count = raw.map(|v| v as u32),
                        7 => smart.seek_error_rate = raw,
                        9 => smart.power_on_hours = raw.map(|v| v as u32),
                        10 => smart.spin_retry_count = raw.map(|v| v as u32),
                        12 => smart.power_cycle_count = raw.map(|v| v as u32),
                        171 => smart.runtime_bad_block = raw.map(|v| v as u32),
                        184 => smart.end_to_end_error = raw.map(|v| v as u32),
                        187 => smart.reported_uncorrect = raw.map(|v| v as u32),
                        188 => smart.command_timeout = raw.map(|v| v as u32),
                        189 => smart.high_fly_writes = raw.map(|v| v as u32),
                        190 => smart.airflow_temperature_cel = raw.map(|v| v as i16),
                        194 => smart.temperature_celsius = raw.map(|v| v as i16),
                        195 => smart.hardware_ecc_recovered = raw,
                        196 => smart.reallocated_event_count = raw.map(|v| v as u32),
                        197 => smart.current_pending_sector = raw.map(|v| v as u32),
                        198 => smart.offline_uncorrectable = raw.map(|v| v as u32),
                        199 => smart.udma_crc_error_count = raw.map(|v| v as u32),
                        200 => smart.multi_zone_error_rate = raw,
                        _ => {}
                    }
                }
            }
        }

        Ok(smart)
    }

    fn analyze_health(&self, smart: &SmartData) -> SdHealthStatus {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut overall = HealthLevel::Healthy;

        // Check critical attributes
        if let Some(reallocated) = smart.reallocated_sectors_count {
            if reallocated > 0 {
                warnings.push(HealthWarning {
                    code: "REALLOCATED_SECTORS".to_string(),
                    message: format!("{} reallocated sectors detected", reallocated),
                    timestamp: chrono::Utc::now().timestamp(),
                });
                overall = HealthLevel::Warning;
            }
        }

        if let Some(pending) = smart.current_pending_sector {
            if pending > 0 {
                errors.push(HealthError {
                    code: "PENDING_SECTORS".to_string(),
                    message: format!("{} pending sectors", pending),
                    timestamp: chrono::Utc::now().timestamp(),
                });
                overall = HealthLevel::Critical;
            }
        }

        if let Some(uncorrectable) = smart.offline_uncorrectable {
            if uncorrectable > 0 {
                errors.push(HealthError {
                    code: "UNCORRECTABLE_SECTORS".to_string(),
                    message: format!("{} offline uncorrectable sectors", uncorrectable),
                    timestamp: chrono::Utc::now().timestamp(),
                });
                overall = HealthLevel::Critical;
            }
        }

        if let Some(crc_errors) = smart.udma_crc_error_count {
            if crc_errors > 100 {
                warnings.push(HealthWarning {
                    code: "CRC_ERRORS".to_string(),
                    message: format!("High CRC error count: {}", crc_errors),
                    timestamp: chrono::Utc::now().timestamp(),
                });
                if overall == HealthLevel::Healthy {
                    overall = HealthLevel::Warning;
                }
            }
        }

        // Temperature check
        let temp = smart.temperature_celsius.or(smart.airflow_temperature_cel);
        if let Some(t) = temp {
            if t > 85 {
                errors.push(HealthError {
                    code: "CRITICAL_TEMPERATURE".to_string(),
                    message: format!("Critical temperature: {}°C", t),
                    timestamp: chrono::Utc::now().timestamp(),
                });
                overall = HealthLevel::Critical;
            } else if t > 70 {
                warnings.push(HealthWarning {
                    code: "HIGH_TEMPERATURE".to_string(),
                    message: format!("High temperature: {}°C", t),
                    timestamp: chrono::Utc::now().timestamp(),
                });
                if overall == HealthLevel::Healthy {
                    overall = HealthLevel::Warning;
                }
            }
        }

        // Estimate wear level for SD cards (based on erase cycles)
        let wear_level = if let (Some(_power_on), Some(writes)) = (smart.power_on_hours, smart.high_fly_writes) {
            Some(((writes as f64 / 10000.0).min(100.0)) as u8)
        } else {
            None
        };

        SdHealthStatus {
            overall,
            wear_level,
            bad_blocks: smart.reallocated_sectors_count.map(|v| v as u64),
            temperature: temp,
            power_cycles: smart.power_cycle_count,
            power_on_hours: smart.power_on_hours,
            errors,
            warnings,
        }
    }

    pub async fn get_device_health(&self, mount_point: &str) -> Option<SdDeviceInfo> {
        self.devices.get(mount_point).cloned()
    }

    pub async fn start_monitoring(&mut self) -> Result<()> {
        let mut interval = interval(self.check_interval);
        loop {
            interval.tick().await;
            if let Err(e) = self.scan_devices().await {
                warn!("Failed to scan SD devices: {}", e);
            }
        }
    }
}

// TBW: File system features to add
// - Thumbnail generation (images, videos, PDFs)
// - Content indexing for fast search
// - Virtual filesystem (archive, network, cloud)
// - Extended attributes (xattr) support
// - ACL support
// - File tagging/labels
// - Duplicate file finder
// - Space usage analyzer (treemap)
// - File recovery from trash
// - Batch rename
// - Checksum verification (md5, sha256, etc.)
