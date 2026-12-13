//! System tools: Cache Cleaner, Large Files Scanner, Unused App Uninstaller, File Search, Terminal Runner

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

use crate::utils::format_size;

#[derive(Debug, Clone)]
pub struct CacheItem {
    pub name: String,
    pub path: String,
    pub category: String,
    pub size_bytes: u64,
    pub size_text: String,
    pub item_count: usize,
    pub recommendation: String,
}

#[derive(Debug, Clone)]
pub struct LargeFileItem {
    pub name: String,
    pub path: String,
    pub parent_dir: String,
    pub extension: String,
    pub size_bytes: u64,
    pub size_text: String,
    pub modified_text: String,
}

#[derive(Debug, Clone)]
pub struct AppItem {
    pub id: String,
    pub name: String,
    pub source: String, // "pacman-orphan" | "pacman" | "flatpak" | "snap" | "desktop" | "brew" | "macos-app" | "winget"
    pub category: String, // "Unused Orphan" | "User Launcher" | "Flatpak" | "Installed App"
    pub size_text: String,
    pub description: String,
    pub uninstall_hint: String,
    pub is_unused: bool,
}

#[derive(Debug, Clone)]
pub struct SearchResultItem {
    pub name: String,
    pub path: String,
    pub parent_dir: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub size_text: String,
    pub match_context: String,
    pub icon_key: String,
}

#[derive(Debug, Clone)]
pub struct CleanupSummary {
    pub removed_count: usize,
    pub freed_bytes: u64,
    pub errors: Vec<String>,
}

fn dir_size_and_count(path: &Path, max_depth: usize) -> (u64, usize) {
    if path.is_file() {
        let len = fs::symlink_metadata(path).map(|m| m.len()).unwrap_or(0);
        return (len, 1);
    }
    let mut total = 0u64;
    let mut count = 0usize;
    let mut entries_seen = 0usize;
    for entry in WalkDir::new(path)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        entries_seen += 1;
        if entries_seen > 4000 {
            break;
        }
        if entry.file_type().is_file() {
            count += 1;
            total += entry.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    (total, count)
}

/// Scan user-accessible cache & temporary directories safely for user review.
pub fn scan_cache_locations() -> Vec<CacheItem> {
    let mut results = Vec::new();
    let mut roots: Vec<(PathBuf, &str, &str)> = Vec::new();

    if let Some(user_dirs) = directories::UserDirs::new() {
        let home = user_dirs.home_dir();

        #[cfg(target_os = "linux")]
        {
            let cache_dir = home.join(".cache");
            if cache_dir.is_dir() {
                if let Ok(rd) = fs::read_dir(&cache_dir) {
                    for entry in rd.flatten() {
                        let p = entry.path();
                        let fname = entry.file_name().to_string_lossy().to_string();
                        let cat = if fname.contains("thumb") {
                            "Thumbnails"
                        } else if fname.contains("chrom")
                            || fname.contains("mozilla")
                            || fname.contains("firefox")
                            || fname.contains("brave")
                        {
                            "Browser Cache"
                        } else if fname.contains("pip")
                            || fname.contains("cargo")
                            || fname.contains("npm")
                            || fname.contains("yarn")
                            || fname.contains("paru")
                            || fname.contains("yay")
                        {
                            "Package / Dev Cache"
                        } else {
                            "Application Cache"
                        };
                        let hint = if fname == "fontconfig" || fname == "mesa_shader_cache" {
                            "Regenerates cleanly on next launch"
                        } else {
                            "Safe to clean after review"
                        };
                        roots.push((p, cat, hint));
                    }
                }
            }

            let trash_dir = home.join(".local/share/Trash/files");
            if trash_dir.is_dir() {
                roots.push((
                    trash_dir,
                    "Trash Bin",
                    "Deleted files still occupying disk space",
                ));
            }

            let tmp_dir = PathBuf::from("/tmp");
            if let Ok(rd) = fs::read_dir(&tmp_dir) {
                let uid = current_uid();
                for entry in rd.flatten() {
                    let p = entry.path();
                    if let Ok(meta) = fs::symlink_metadata(&p) {
                        if meta_owned_by(&meta, uid) {
                            let fname = entry.file_name().to_string_lossy().to_string();
                            if !fname.starts_with('.') {
                                roots.push((
                                    p,
                                    "Temporary Files (/tmp)",
                                    "Session temporary file/folder",
                                ));
                            }
                        }
                    }
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            let lib_cache = home.join("Library/Caches");
            if let Ok(rd) = fs::read_dir(&lib_cache) {
                for entry in rd.flatten() {
                    roots.push((
                        entry.path(),
                        "Application Cache",
                        "Safe to clean after review",
                    ));
                }
            }
            let trash = home.join(".Trash");
            if trash.is_dir() {
                roots.push((trash, "Trash Bin", "Items in macOS Trash"));
            }
        }

        #[cfg(target_os = "windows")]
        {
            if let Ok(temp) = std::env::var("TEMP") {
                let tp = PathBuf::from(temp);
                if let Ok(rd) = fs::read_dir(&tp) {
                    for entry in rd.flatten() {
                        roots.push((entry.path(), "Windows Temp", "Temporary file/folder"));
                    }
                }
            }
            let _ = home;
        }
    }

    for (path, category, recommendation) in roots {
        let (size_bytes, item_count) = dir_size_and_count(&path, 5);
        if size_bytes < 4096 {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("cache")
            .to_string();
        results.push(CacheItem {
            name,
            path: path.to_string_lossy().to_string(),
            category: category.to_string(),
            size_bytes,
            size_text: format_size(size_bytes),
            item_count,
            recommendation: recommendation.to_string(),
        });
    }

    // Greedy value-density tie-breaking: reclaim maximum bytes with lowest metadata churn
    results.sort_by(|a, b| {
        b.size_bytes.cmp(&a.size_bytes).then_with(|| {
            let density_a = a.size_bytes / (a.item_count.max(1) as u64);
            let density_b = b.size_bytes / (b.item_count.max(1) as u64);
            density_b.cmp(&density_a)
        })
    });
    results.truncate(150);
    results
}

#[cfg(target_os = "linux")]
fn current_uid() -> u32 {
    fs::metadata("/proc/self")
        .map(|m| {
            use std::os::unix::fs::MetadataExt;
            m.uid()
        })
        .unwrap_or(1000)
}

#[cfg(target_os = "linux")]
fn meta_owned_by(meta: &fs::Metadata, uid: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.uid() == uid
}

/// Delete ONLY the user-selected cache paths cleanly.
pub fn delete_cache_paths(paths: &[String]) -> CleanupSummary {
    let mut removed_count = 0usize;
    let mut freed_bytes = 0u64;
    let mut errors = Vec::new();

    for raw in paths {
        let p = PathBuf::from(raw);
        if !p.exists() {
            continue;
        }
        // Guardrail: never allow deleting root or home directory itself
        if p == Path::new("/") {
            errors.push("Refused to delete /".to_string());
            continue;
        }
        if let Some(home) = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()) {
            if p == home {
                errors.push("Refused to delete home directory".to_string());
                continue;
            }
        }

        let (sz, _) = dir_size_and_count(&p, 6);
        let res = if p.is_dir() && !p.is_symlink() {
            fs::remove_dir_all(&p)
        } else {
            fs::remove_file(&p)
        };
        match res {
            Ok(()) => {
                removed_count += 1;
                freed_bytes += sz;
            }
            Err(e) => errors.push(format!("{}: {}", raw, e)),
        }
    }

    CleanupSummary {
        removed_count,
        freed_bytes,
        errors,
    }
}

#[derive(Clone, Eq, PartialEq)]
struct HeapCandidate {
    size_bytes: u64,
    modified_secs: i64,
    path: PathBuf,
}

impl Ord for HeapCandidate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.size_bytes
            .cmp(&other.size_bytes)
            .then_with(|| self.path.cmp(&other.path))
    }
}

impl PartialOrd for HeapCandidate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Recursively scan for large files >= min_mb megabytes using a bounded greedy min-heap Top-K
/// selector (O(N log K) time, O(K) memory; only formats strings for the final Top-K winners).
pub fn scan_large_files(root: &Path, min_mb: u64, limit: usize) -> Vec<LargeFileItem> {
    if limit == 0 {
        return Vec::new();
    }
    let min_bytes = min_mb.max(1) * 1024 * 1024;
    let mut heap: std::collections::BinaryHeap<std::cmp::Reverse<HeapCandidate>> =
        std::collections::BinaryHeap::with_capacity(limit + 1);

    let walker = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            let p = e.path();
            if e.depth() > 0 && e.file_type().is_dir() {
                if p.starts_with("/proc")
                    || p.starts_with("/sys")
                    || p.starts_with("/dev")
                    || p.starts_with("/run")
                    || p == Path::new("/snap")
                {
                    return false;
                }
            }
            true
        });

    for entry in walker.flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let len = meta.len();
        if len < min_bytes {
            continue;
        }

        if heap.len() == limit {
            if let Some(smallest) = heap.peek() {
                if len <= smallest.0.size_bytes {
                    continue;
                }
            }
        }

        let modified_secs = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        heap.push(std::cmp::Reverse(HeapCandidate {
            size_bytes: len,
            modified_secs,
            path: entry.into_path(),
        }));
        if heap.len() > limit {
            heap.pop();
        }
    }

    let mut winners: Vec<HeapCandidate> = heap.into_iter().map(|r| r.0).collect();
    winners.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));

    winners
        .into_iter()
        .map(|cand| {
            let p = &cand.path;
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            let parent_dir = p
                .parent()
                .map(|d| d.to_string_lossy().to_string())
                .unwrap_or_default();
            let extension = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("-")
                .to_lowercase();
            let modified_text = if cand.modified_secs > 0 {
                chrono::DateTime::from_timestamp(cand.modified_secs, 0)
                    .map(|dt| {
                        dt.with_timezone(&chrono::Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_default()
            } else {
                String::new()
            };

            LargeFileItem {
                name,
                path: p.to_string_lossy().to_string(),
                parent_dir,
                extension,
                size_bytes: cand.size_bytes,
                size_text: format_size(cand.size_bytes),
                modified_text,
            }
        })
        .collect()
}

/// Scan installed and unused/orphan applications cleanly across Linux, macOS, and Windows.
pub fn scan_apps() -> Vec<AppItem> {
    let mut apps = Vec::new();

    #[cfg(target_os = "linux")]
    {
        let pacman_info_map = load_all_pacman_info();

        // 1. Arch / Shani Linux orphaned packages (unused dependencies)
        if let Ok(out) = Command::new("pacman").args(["-Qdtq"]).output() {
            if out.status.success() {
                for pkg in String::from_utf8_lossy(&out.stdout).lines().take(60) {
                    let pkg = pkg.trim();
                    if pkg.is_empty() {
                        continue;
                    }
                    let (desc, sz) = pacman_info_map
                        .get(pkg)
                        .cloned()
                        .unwrap_or_else(|| (String::new(), "Package".to_string()));
                    apps.push(AppItem {
                        id: pkg.to_string(),
                        name: pkg.to_string(),
                        source: "pacman-orphan".to_string(),
                        category: "Unused Orphan".to_string(),
                        size_text: sz,
                        description: if desc.is_empty() {
                            "Unused orphaned package dependency".to_string()
                        } else {
                            desc
                        },
                        uninstall_hint: format!("pkexec pacman -Rns --noconfirm {}", pkg),
                        is_unused: true,
                    });
                }
            }
        }

        // 2. Debian/Ubuntu unused auto-installed packages if apt-mark present
        if apps.is_empty() {
            if let Ok(out) = Command::new("deborphan").output() {
                if out.status.success() {
                    for pkg in String::from_utf8_lossy(&out.stdout).lines().take(50) {
                        let pkg = pkg.trim();
                        if !pkg.is_empty() {
                            apps.push(AppItem {
                                id: pkg.to_string(),
                                name: pkg.to_string(),
                                source: "apt".to_string(),
                                category: "Unused Orphan".to_string(),
                                size_text: "Package".to_string(),
                                description: "Orphaned Debian/Ubuntu package".to_string(),
                                uninstall_hint: format!("pkexec apt-get remove -y {}", pkg),
                                is_unused: true,
                            });
                        }
                    }
                }
            }
        }

        // 3. Flatpak applications
        if let Ok(out) = Command::new("flatpak")
            .args(["list", "--app", "--columns=application,name,size"])
            .output()
        {
            if out.status.success() {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let cols: Vec<&str> = line.split('\t').collect();
                    if !cols.is_empty() && !cols[0].trim().is_empty() {
                        let app_id = cols[0].trim().to_string();
                        let name = cols.get(1).map(|s| s.trim()).unwrap_or(&app_id).to_string();
                        let sz = cols
                            .get(2)
                            .map(|s| s.trim())
                            .unwrap_or("Flatpak")
                            .to_string();
                        apps.push(AppItem {
                            id: app_id.clone(),
                            name,
                            source: "flatpak".to_string(),
                            category: "Flatpak App".to_string(),
                            size_text: sz,
                            description: format!("Flatpak application ({})", app_id),
                            uninstall_hint: format!("flatpak uninstall -y {}", app_id),
                            is_unused: false,
                        });
                    }
                }
            }
        }

        // 4. User .desktop launchers (~/.local/share/applications)
        if let Some(home) = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()) {
            let user_apps = home.join(".local/share/applications");
            if let Ok(rd) = fs::read_dir(&user_apps) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    if p.extension().and_then(|e| e.to_str()) == Some("desktop") {
                        let content = fs::read_to_string(&p).unwrap_or_default();
                        let mut app_name = p
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("App")
                            .to_string();
                        let mut exec_line = String::new();
                        for l in content.lines() {
                            if let Some(v) = l.strip_prefix("Name=") {
                                if !v.trim().is_empty() {
                                    app_name = v.trim().to_string();
                                }
                            } else if let Some(v) = l.strip_prefix("Exec=") {
                                exec_line = v.trim().to_string();
                            }
                        }
                        let exe_bin = exec_line.split_whitespace().next().unwrap_or("");
                        let broken_exec = !exe_bin.is_empty()
                            && exe_bin.starts_with('/')
                            && !Path::new(exe_bin).exists();
                        let sz = fs::metadata(&p)
                            .map(|m| format_size(m.len()))
                            .unwrap_or_default();
                        apps.push(AppItem {
                            id: p.to_string_lossy().to_string(),
                            name: app_name,
                            source: "desktop".to_string(),
                            category: if broken_exec {
                                "Broken / Unused Launcher".to_string()
                            } else {
                                "User App Launcher".to_string()
                            },
                            size_text: sz,
                            description: if broken_exec {
                                format!("Executable missing: {}", exe_bin)
                            } else {
                                exec_line
                            },
                            uninstall_hint: format!("Remove {}", p.display()),
                            is_unused: broken_exec,
                        });
                    }
                }
            }
        }

        // 5. Explicitly installed pacman packages (sample top explicit apps)
        if let Ok(out) = Command::new("pacman").args(["-Qeq"]).output() {
            if out.status.success() {
                for pkg in String::from_utf8_lossy(&out.stdout).lines().take(50) {
                    let pkg = pkg.trim();
                    if pkg.is_empty() || apps.iter().any(|a| a.id == pkg) {
                        continue;
                    }
                    let (desc, sz) = pacman_info_map
                        .get(pkg)
                        .cloned()
                        .unwrap_or_else(|| (String::new(), "Package".to_string()));
                    apps.push(AppItem {
                        id: pkg.to_string(),
                        name: pkg.to_string(),
                        source: "pacman".to_string(),
                        category: "Installed Package".to_string(),
                        size_text: sz,
                        description: desc,
                        uninstall_hint: format!("pkexec pacman -Rns --noconfirm {}", pkg),
                        is_unused: false,
                    });
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(rd) = fs::read_dir("/Applications") {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("app") {
                    let name = p
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("App")
                        .to_string();
                    let (sz, _) = dir_size_and_count(&p, 3);
                    apps.push(AppItem {
                        id: p.to_string_lossy().to_string(),
                        name,
                        source: "macos-app".to_string(),
                        category: "macOS Application".to_string(),
                        size_text: format_size(sz),
                        description: p.to_string_lossy().to_string(),
                        uninstall_hint: format!("Move {} to Trash", p.display()),
                        is_unused: false,
                    });
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = Command::new("winget").args(["list"]).output() {
            if out.status.success() {
                for line in String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .skip(2)
                    .take(80)
                {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 {
                        let name = parts[0].to_string();
                        let id = parts[1].to_string();
                        apps.push(AppItem {
                            id: id.clone(),
                            name,
                            source: "winget".to_string(),
                            category: "Windows App".to_string(),
                            size_text: "App".to_string(),
                            description: format!("Package ID: {}", id),
                            uninstall_hint: format!("winget uninstall --id {}", id),
                            is_unused: false,
                        });
                    }
                }
            }
        }
    }

    // Put unused/broken items first
    apps.sort_by(|a, b| {
        b.is_unused
            .cmp(&a.is_unused)
            .then_with(|| a.name.cmp(&b.name))
    });
    apps
}

#[cfg(target_os = "linux")]
fn load_all_pacman_info() -> std::collections::HashMap<String, (String, String)> {
    let mut map = std::collections::HashMap::new();
    if let Ok(out) = Command::new("pacman").args(["-Qi"]).output() {
        if out.status.success() {
            let mut cur_name = String::new();
            let mut cur_desc = String::new();
            let mut cur_sz = String::new();
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                if line.trim().is_empty() {
                    if !cur_name.is_empty() {
                        map.insert(
                            std::mem::take(&mut cur_name),
                            (std::mem::take(&mut cur_desc), std::mem::take(&mut cur_sz)),
                        );
                    }
                    continue;
                }
                if let Some(v) = line.strip_prefix("Name") {
                    cur_name = v.split_once(':').map(|x| x.1.trim()).unwrap_or("").to_string();
                } else if let Some(v) = line.strip_prefix("Description") {
                    cur_desc = v.split_once(':').map(|x| x.1.trim()).unwrap_or("").to_string();
                } else if let Some(v) = line.strip_prefix("Installed Size") {
                    cur_sz = v.split_once(':').map(|x| x.1.trim()).unwrap_or("").to_string();
                }
            }
            if !cur_name.is_empty() {
                map.insert(cur_name, (cur_desc, cur_sz));
            }
        }
    }
    map
}

/// Execute user-confirmed uninstall for a specific app entry.
pub fn uninstall_app_entry(id: &str, source: &str) -> Result<String> {
    match source {
        "desktop" => {
            let p = Path::new(id);
            if p.exists() {
                fs::remove_file(p).with_context(|| format!("Failed to remove {}", id))?;
                Ok(format!("Removed launcher {}", id))
            } else {
                Ok("Launcher already removed".to_string())
            }
        }
        "flatpak" => {
            let out = Command::new("flatpak")
                .args(["uninstall", "-y", id])
                .output()
                .context("Failed to launch flatpak")?;
            if out.status.success() {
                Ok(format!("Uninstalled Flatpak app {}", id))
            } else {
                anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr))
            }
        }
        "pacman-orphan" | "pacman" => {
            let out = Command::new("pkexec")
                .args(["pacman", "-Rns", "--noconfirm", id])
                .output()
                .context("Failed to launch pkexec pacman")?;
            if out.status.success() {
                Ok(format!("Uninstalled package {}", id))
            } else {
                anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr))
            }
        }
        "apt" => {
            let out = Command::new("pkexec")
                .args(["apt-get", "remove", "-y", id])
                .output()?;
            if out.status.success() {
                Ok(format!("Uninstalled package {}", id))
            } else {
                anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr))
            }
        }
        "macos-app" => {
            let p = Path::new(id);
            if p.exists() {
                let status = Command::new("osascript")
                    .args([
                        "-e",
                        &format!(
                            "tell application \"Finder\" to delete POSIX file \"{}\"",
                            id
                        ),
                    ])
                    .status()?;
                if status.success() {
                    Ok(format!("Moved {} to Trash", id))
                } else {
                    anyhow::bail!("Could not move {} to Trash", id)
                }
            } else {
                Ok("App already removed".to_string())
            }
        }
        "winget" => {
            let out = Command::new("winget")
                .args(["uninstall", "--id", id, "-e"])
                .output()?;
            if out.status.success() {
                Ok(format!("Uninstalled {}", id))
            } else {
                anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr))
            }
        }
        other => anyhow::bail!("Unsupported uninstall source: {}", other),
    }
}

/// Recursive file + optional text content search.
pub fn search_files_recursive(
    root: &Path,
    query: &str,
    search_content: bool,
    type_filter: &str,
    include_hidden: bool,
    max_results: usize,
) -> Vec<SearchResultItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::new();
    let walker = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            if !include_hidden && e.depth() > 0 && name.starts_with('.') {
                return false;
            }
            if e.depth() > 0 && e.file_type().is_dir() {
                if name == "node_modules" || name == ".git" || name == "target" {
                    return false;
                }
                let s = e.path().to_string_lossy();
                if s.starts_with("/proc") || s.starts_with("/sys") || s.starts_with("/dev") {
                    return false;
                }
            }
            true
        });

    for entry in walker.flatten() {
        if entry.depth() == 0 {
            continue;
        }
        if out.len() >= max_results {
            break;
        }
        let p = entry.path();
        let is_dir = entry.file_type().is_dir();
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let mime = if is_dir {
            "inode/directory".to_string()
        } else {
            crate::utils::get_mime_type(p)
        };
        let icon_key = crate::utils::get_file_icon_for_path(p, &mime, is_dir).to_string();

        if type_filter != "all" && !matches_type_filter(type_filter, p, is_dir, &mime) {
            continue;
        }

        let name_matches = name.to_lowercase().contains(&q);
        let mut match_context = if name_matches {
            "Filename match".to_string()
        } else {
            String::new()
        };

        if !name_matches && search_content && !is_dir {
            let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if sz > 0 && sz <= 2 * 1024 * 1024 && is_likely_text(p) {
                if let Ok(text) = fs::read_to_string(p) {
                    if let Some((line_no, line_txt)) = text
                        .lines()
                        .enumerate()
                        .find(|(_, l)| l.to_lowercase().contains(&q))
                    {
                        let snippet: String = line_txt.trim().chars().take(90).collect();
                        match_context = format!("Line {}: {}", line_no + 1, snippet);
                    }
                }
            }
        }

        if match_context.is_empty() {
            continue;
        }

        let size_bytes = if is_dir {
            0
        } else {
            entry.metadata().map(|m| m.len()).unwrap_or(0)
        };

        out.push(SearchResultItem {
            name,
            path: p.to_string_lossy().to_string(),
            parent_dir: p
                .parent()
                .map(|d| d.to_string_lossy().to_string())
                .unwrap_or_default(),
            is_dir,
            size_bytes,
            size_text: if is_dir {
                "Folder".to_string()
            } else {
                format_size(size_bytes)
            },
            match_context,
            icon_key,
        });
    }

    out
}

fn matches_type_filter(filter: &str, path: &Path, is_dir: bool, mime: &str) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    match filter {
        "folders" => is_dir,
        "images" => {
            mime.starts_with("image/")
                || matches!(
                    ext.as_str(),
                    "png" | "jpg" | "jpeg" | "webp" | "svg" | "gif"
                )
        }
        "videos" => {
            mime.starts_with("video/")
                || matches!(ext.as_str(), "mp4" | "mkv" | "webm" | "avi" | "mov")
        }
        "documents" => matches!(
            ext.as_str(),
            "pdf"
                | "doc"
                | "docx"
                | "odt"
                | "xls"
                | "xlsx"
                | "ods"
                | "ppt"
                | "pptx"
                | "odp"
                | "epub"
                | "txt"
                | "md"
                | "csv"
        ),
        _ => true,
    }
}

fn is_likely_text(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    matches!(
        ext.as_str(),
        "txt"
            | "md"
            | "markdown"
            | "rs"
            | "py"
            | "js"
            | "ts"
            | "jsx"
            | "tsx"
            | "json"
            | "toml"
            | "yaml"
            | "yml"
            | "xml"
            | "html"
            | "css"
            | "sh"
            | "c"
            | "cpp"
            | "h"
            | "hpp"
            | "qml"
            | "csv"
            | "tsv"
            | "log"
            | "ini"
            | "conf"
            | "cmake"
    )
}

/// Run a shell command in `cwd` (for Dolphin-style embedded quick terminal drawer).
pub fn run_shell_command(cwd: &Path, cmd: &str) -> String {
    #[cfg(target_os = "windows")]
    let output = Command::new("cmd")
        .args(["/C", cmd])
        .current_dir(cwd)
        .output();

    #[cfg(not(target_os = "windows"))]
    let output = Command::new("sh")
        .args(["-c", cmd])
        .current_dir(cwd)
        .output();

    match output {
        Ok(out) => {
            let mut s = String::from_utf8_lossy(&out.stdout).to_string();
            let err = String::from_utf8_lossy(&out.stderr);
            if !err.trim().is_empty() {
                if !s.is_empty() && !s.ends_with('\n') {
                    s.push('\n');
                }
                s.push_str(&err);
            }
            if s.trim().is_empty() {
                format!("(exited {})", out.status.code().unwrap_or(0))
            } else {
                s
            }
        }
        Err(e) => format!("Command error: {}", e),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tools_search_and_large_files() {
        let dir = std::env::temp_dir().join(format!("kaal_tools_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let f1 = dir.join("alpha_notes.md");
        fs::write(&f1, "Cross-platform Wayland Explorer\nKaaL Studio").unwrap();
        let big = dir.join("big_blob.bin");
        fs::write(&big, vec![0u8; 2 * 1024 * 1024]).unwrap();

        let hits = search_files_recursive(&dir, "Studio", true, "all", false, 20);
        assert!(hits.iter().any(|h| h.name == "alpha_notes.md"));

        let large = scan_large_files(&dir, 1, 10);
        assert_eq!(large.len(), 1);
        assert_eq!(large[0].name, "big_blob.bin");

        let _ = fs::remove_dir_all(&dir);
    }
}
