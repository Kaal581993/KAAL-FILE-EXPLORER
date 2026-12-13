//! Per-item custom metadata store (5-star ratings, folder colors, custom icons)
//! Backed by ~/.config/kaal/file-explorer/item_metadata.json so it works across
//! Linux (ext4/btrfs), NTFS, exFAT, FAT32, macOS, and Windows, plus optional KDE .directory integration.

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ItemCustomMeta {
    #[serde(default)]
    pub rating: i32, // 0..=5
    #[serde(default)]
    pub folder_color: String, // e.g. "#38bdf8" or ""
    #[serde(default)]
    pub custom_icon: String, // e.g. "folder-cyan" or file://...
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Default)]
pub struct MetadataStore {
    store_path: PathBuf,
    entries: HashMap<String, ItemCustomMeta>,
}

impl MetadataStore {
    pub fn load() -> Self {
        let store_path = ProjectDirs::from("com", "kaal", "file-explorer")
            .map(|p| p.config_dir().join("item_metadata.json"))
            .unwrap_or_else(|| PathBuf::from("item_metadata.json"));

        let entries = if store_path.exists() {
            std::fs::read_to_string(&store_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            HashMap::new()
        };

        Self {
            store_path,
            entries,
        }
    }

    pub fn get(&self, path: &str) -> ItemCustomMeta {
        self.entries.get(path).cloned().unwrap_or_default()
    }

    pub fn set_rating(&mut self, path: &str, rating: i32) -> Result<()> {
        let clamped = rating.clamp(0, 5);
        let entry = self.entries.entry(path.to_string()).or_default();
        entry.rating = clamped;
        self.prune_if_empty(path);
        self.save()
    }

    pub fn set_folder_style(
        &mut self,
        path: &str,
        hex_color: &str,
        custom_icon: &str,
    ) -> Result<()> {
        let entry = self.entries.entry(path.to_string()).or_default();
        entry.folder_color = hex_color.trim().to_string();
        if !custom_icon.is_empty() || hex_color.is_empty() {
            entry.custom_icon = custom_icon.trim().to_string();
        }
        self.prune_if_empty(path);
        self.save()?;

        // Also update KDE Dolphin-compatible .directory file if it is a writable folder
        let pb = Path::new(path);
        if pb.is_dir() {
            let dot_dir = pb.join(".directory");
            if custom_icon.is_empty() && hex_color.is_empty() {
                if dot_dir.exists() {
                    let _ = std::fs::remove_file(&dot_dir);
                }
            } else {
                let icon_val = if !custom_icon.is_empty() {
                    custom_icon.to_string()
                } else {
                    map_hex_to_kde_folder_icon(hex_color).to_string()
                };
                let content = format!("[Desktop Entry]\nIcon={}\n", icon_val);
                let _ = crate::utils::write_if_changed(&dot_dir, content.as_bytes());
            }
        }
        Ok(())
    }

    fn prune_if_empty(&mut self, path: &str) {
        if let Some(m) = self.entries.get(path) {
            if m.rating == 0
                && m.folder_color.is_empty()
                && m.custom_icon.is_empty()
                && m.tags.is_empty()
            {
                self.entries.remove(path);
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let json = serde_json::to_string_pretty(&self.entries)?;
        crate::utils::write_if_changed(&self.store_path, json.as_bytes())?;
        Ok(())
    }
}

pub fn map_hex_to_kde_folder_icon(hex: &str) -> &'static str {
    match hex.to_lowercase().as_str() {
        "#38bdf8" | "#3daee9" | "#0ea5e9" => "folder-cyan",
        "#10b981" | "#34d399" | "#14968c" => "folder-green",
        "#f59e0b" | "#fbbf24" => "folder-yellow",
        "#f97316" => "folder-orange",
        "#ef4444" | "#e53935" => "folder-red",
        "#a855f7" | "#8b5cf6" => "folder-violet",
        "#ec4899" => "folder-magenta",
        "#64748b" | "#475569" => "folder-grey",
        _ => "folder",
    }
}

/// Fast shallow child counter for directory cards (capped to keep 50k+ dirs snappy)
pub fn fast_dir_item_count(path: &Path) -> Option<usize> {
    let rd = std::fs::read_dir(path).ok()?;
    Some(rd.take(500).count())
}

/// Find a previewable image inside a directory for Dolphin-style folder preview badges
pub fn find_folder_preview_image(path: &Path) -> Option<String> {
    let rd = std::fs::read_dir(path).ok()?;
    for entry in rd.take(24).flatten() {
        if let Ok(ft) = entry.file_type() {
            if !ft.is_file() {
                continue;
            }
        }
        let p = entry.path();
        if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            let low = ext.to_lowercase();
            if matches!(low.as_str(), "png" | "jpg" | "jpeg" | "webp") {
                return Some(format!("file://{}", p.to_string_lossy()));
            }
        }
    }
    None
}
