//! Safe Batch Rename & Auto-Organize preview and commit engine.
//!
//! Computes conflict-checked before/after plans grouped by extension category,
//! last-modified month (`YYYY-MM`), or compiled `regex::Regex` replacement rules.
//! Committing never overwrites existing files and records an undo map.

use super::dsl::format_bytes;
use super::BoosterRow;
use chrono::{DateTime, Local};
use regex::Regex;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone)]
pub enum OrganizeRule {
    ByExtension,
    ByDate,
    Regex { pattern: String, replacement: String },
}

#[derive(Debug, Clone)]
pub struct OrganizePlanItem {
    pub before_path: PathBuf,
    pub after_path: PathBuf,
    pub before_name: String,
    pub after_name: String,
    pub group_label: String,
    pub size_bytes: u64,
    pub conflict: bool,
    pub reason: String,
}

pub fn category_for_extension(ext: &str) -> &'static str {
    match ext {
        "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "epub" => "Documents",
        "xlsx" | "xls" | "ods" | "csv" | "tsv" => "Spreadsheets",
        "pptx" | "ppt" | "odp" => "Presentations",
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg" | "avif" | "tiff" | "ico" => {
            "Images"
        }
        "mp4" | "mkv" | "webm" | "mov" | "avi" | "flv" | "wmv" | "m4v" => "Videos",
        "mp3" | "flac" | "wav" | "ogg" | "opus" | "m4a" | "aac" => "Audio",
        "zip" | "tar" | "gz" | "zst" | "xz" | "bz2" | "7z" | "rar" => "Archives",
        "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "c" | "cpp" | "h" | "hpp" | "go" | "java"
        | "kt" | "qml" | "sh" | "toml" | "json" | "yaml" | "yml" | "html" | "css" => "Code",
        "deb" | "rpm" | "pkg" | "appimage" | "exe" | "msi" | "dmg" | "iso" => "Installers",
        _ => "Other",
    }
}

pub fn build_organize_plan(root: &Path, rule: &OrganizeRule) -> Result<Vec<OrganizePlanItem>, String> {
    if !root.is_dir() {
        return Err("Target path is not a directory".to_string());
    }

    let compiled_regex = match rule {
        OrganizeRule::Regex { pattern, .. } => {
            if pattern.is_empty() {
                return Ok(Vec::new());
            }
            Some(Regex::new(pattern).map_err(|e| format!("Invalid regex: {}", e))?)
        }
        _ => None,
    };

    let mut entries: Vec<(PathBuf, String, u64, std::fs::Metadata)> = Vec::new();
    let rd = std::fs::read_dir(root).map_err(|e| format!("Cannot read directory: {}", e))?;
    for entry in rd.flatten() {
        let path = entry.path();
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if !meta.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        entries.push((path, name, meta.len(), meta));
    }
    entries.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));

    let mut seen_targets: HashSet<PathBuf> = HashSet::new();
    let mut plan = Vec::new();

    for (path, name, size_bytes, meta) in entries {
        let (after_path, after_name, group_label) = match rule {
            OrganizeRule::ByExtension => {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_lowercase())
                    .unwrap_or_default();
                let folder = category_for_extension(&ext);
                let dst = root.join(folder).join(&name);
                (dst, format!("{}/{}", folder, name), folder.to_string())
            }
            OrganizeRule::ByDate => {
                let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                let dt: DateTime<Local> = mtime.into();
                let folder = dt.format("%Y-%m").to_string();
                let dst = root.join(&folder).join(&name);
                (dst, format!("{}/{}", folder, name), folder)
            }
            OrganizeRule::Regex { replacement, .. } => {
                let re = compiled_regex.as_ref().expect("compiled above");
                let replaced = re.replace_all(&name, replacement.as_str()).to_string();
                if replaced == name {
                    continue;
                }
                if replaced.trim().is_empty() || replaced.contains('/') || replaced.contains('\\') {
                    plan.push(OrganizePlanItem {
                        before_path: path,
                        after_path: PathBuf::new(),
                        before_name: name,
                        after_name: replaced,
                        group_label: "regex".to_string(),
                        size_bytes,
                        conflict: true,
                        reason: "invalid filename".to_string(),
                    });
                    continue;
                }
                let dst = root.join(&replaced);
                (dst, replaced, "regex".to_string())
            }
        };

        let mut conflict = false;
        let mut reason = String::new();
        if after_path == path {
            continue;
        }
        if after_path.exists() {
            conflict = true;
            reason = "target already exists".to_string();
        } else if !seen_targets.insert(after_path.clone()) {
            conflict = true;
            reason = "duplicate destination in plan".to_string();
        }

        plan.push(OrganizePlanItem {
            before_path: path,
            after_path,
            before_name: name,
            after_name,
            group_label,
            size_bytes,
            conflict,
            reason,
        });
    }

    Ok(plan)
}

pub fn plan_to_rows(plan: &[OrganizePlanItem]) -> Vec<BoosterRow> {
    plan.iter()
        .map(|item| BoosterRow {
            kind: "organize".to_string(),
            badge: if item.conflict {
                "WARN".to_string()
            } else {
                item.group_label
                    .to_uppercase()
                    .chars()
                    .take(6)
                    .collect()
            },
            title: format!("{}  ->  {}", item.before_name, item.after_name),
            subtitle: if item.conflict {
                format!("Skipped: {}", item.reason)
            } else {
                format!("Move to {}", item.after_name)
            },
            path: item.before_path.to_string_lossy().to_string(),
            target_path: item.after_path.to_string_lossy().to_string(),
            size_text: format_bytes(item.size_bytes),
            action_id: if item.conflict {
                "none".to_string()
            } else {
                "apply".to_string()
            },
            group_label: item.group_label.clone(),
            size_bytes: item.size_bytes as i64,
            is_conflict: item.conflict,
        })
        .collect()
}

pub fn apply_organize_plan(plan: &[OrganizePlanItem]) -> (usize, usize, Vec<(PathBuf, PathBuf)>, String) {
    let mut applied = 0usize;
    let mut skipped = 0usize;
    let mut undo_pairs = Vec::new();

    for item in plan {
        if item.conflict || item.after_path.as_os_str().is_empty() {
            skipped += 1;
            continue;
        }
        if item.after_path.exists() {
            skipped += 1;
            continue;
        }
        if let Some(parent) = item.after_path.parent() {
            if !parent.exists() {
                if std::fs::create_dir_all(parent).is_err() {
                    skipped += 1;
                    continue;
                }
            }
        }
        match std::fs::rename(&item.before_path, &item.after_path) {
            Ok(()) => {
                applied += 1;
                undo_pairs.push((item.after_path.clone(), item.before_path.clone()));
            }
            Err(_) => {
                skipped += 1;
            }
        }
    }

    let msg = if skipped > 0 {
        format!("Applied {} safe move(s), skipped {} conflict(s)", applied, skipped)
    } else {
        format!("Applied {} safe move(s)", applied)
    };
    (applied, skipped, undo_pairs, msg)
}

pub fn undo_organize_plan(undo_pairs: &[(PathBuf, PathBuf)]) -> (usize, String) {
    let mut restored = 0usize;
    let mut empty_dirs_to_check = HashSet::new();

    for (current, original) in undo_pairs.iter().rev() {
        if !current.exists() || original.exists() {
            continue;
        }
        if let Some(parent) = current.parent() {
            empty_dirs_to_check.insert(parent.to_path_buf());
        }
        if std::fs::rename(current, original).is_ok() {
            restored += 1;
        }
    }

    // Remove auto-created folders only if they are now completely empty.
    for dir in empty_dirs_to_check {
        let _ = std::fs::remove_dir(&dir);
    }

    (restored, format!("Undid {} move(s)", restored))
}
