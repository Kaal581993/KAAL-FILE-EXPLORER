//! File system operations and models

pub mod drives;

use anyhow::{Context, Result};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::fs::Metadata;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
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

#[derive(Debug, Clone, Default)]
pub struct CopyBatchStats {
    pub files_copied: usize,
    pub files_reflinked: usize,
    pub files_skipped_identical: usize,
    pub bytes_logical: u64,
    pub bytes_written_tbw: u64,
    pub sparse_zero_bytes_skipped: u64,
    pub elapsed_ms: u64,
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn ioctl(fd: std::ffi::c_int, request: std::ffi::c_ulong, ...) -> std::ffi::c_int;
    fn posix_fadvise(
        fd: std::ffi::c_int,
        offset: i64,
        len: i64,
        advice: std::ffi::c_int,
    ) -> std::ffi::c_int;
}

/// Attempt zero-TBW copy-on-write extent cloning (Linux Btrfs/XFS/bcachefs FICLONE).
#[cfg(target_os = "linux")]
fn try_cow_clone_sync(src: &Path, dst: &Path) -> std::io::Result<bool> {
    use std::os::unix::io::AsRawFd;
    const FICLONE: std::ffi::c_ulong = 0x4004_9409;

    let src_file = std::fs::File::open(src)?;
    if let Some(parent) = dst.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let dst_file = std::fs::File::create(dst)?;
    let rc = unsafe { ioctl(dst_file.as_raw_fd(), FICLONE, src_file.as_raw_fd()) };
    if rc == 0 {
        if let Ok(mtime) = src_file.metadata().and_then(|m| m.modified()) {
            let _ = dst_file.set_modified(mtime);
        }
        return Ok(true);
    }
    // Remove empty placeholder created when FICLONE isn't supported (EXDEV / EOPNOTSUPP)
    drop(dst_file);
    let _ = std::fs::remove_file(dst);
    Ok(false)
}

#[cfg(not(target_os = "linux"))]
fn try_cow_clone_sync(_src: &Path, _dst: &Path) -> std::io::Result<bool> {
    Ok(false)
}

#[cfg(target_os = "linux")]
fn drop_page_cache(file: &std::fs::File) {
    use std::os::unix::io::AsRawFd;
    const POSIX_FADV_DONTNEED: std::ffi::c_int = 4;
    unsafe {
        let _ = posix_fadvise(file.as_raw_fd(), 0, 0, POSIX_FADV_DONTNEED);
    }
}

#[cfg(not(target_os = "linux"))]
fn drop_page_cache(_file: &std::fs::File) {}

/// Fast low-TBW equality check before overwriting an existing file.
/// Verifies size, modified timestamp, and 3-window content probes (head, middle, tail).
pub fn files_are_identical_fast(src: &Path, dst: &Path) -> bool {
    let (Ok(sm), Ok(dm)) = (std::fs::metadata(src), std::fs::metadata(dst)) else {
        return false;
    };
    if !sm.is_file() || !dm.is_file() || sm.len() != dm.len() {
        return false;
    }
    if let (Ok(st), Ok(dt)) = (sm.modified(), dm.modified()) {
        let diff = st
            .duration_since(dt)
            .or_else(|_| dt.duration_since(st))
            .map(|d| d.as_secs())
            .unwrap_or(u64::MAX);
        if diff > 1 {
            return false;
        }
    }
    let len = sm.len();
    if len == 0 {
        return true;
    }

    let (Ok(mut sf), Ok(mut df)) = (std::fs::File::open(src), std::fs::File::open(dst)) else {
        return false;
    };

    let sample = 64 * 1024;
    let mut sb = vec![0u8; sample];
    let mut db = vec![0u8; sample];

    let offsets: Vec<u64> = if len <= (sample as u64) * 3 {
        let mut v = Vec::new();
        let mut off = 0u64;
        while off < len {
            v.push(off);
            off += sample as u64;
        }
        v
    } else {
        vec![0, len / 2, len.saturating_sub(sample as u64)]
    };

    for off in offsets {
        if sf.seek(SeekFrom::Start(off)).is_err() || df.seek(SeekFrom::Start(off)).is_err() {
            return false;
        }
        let Ok(sn) = sf.read(&mut sb) else {
            return false;
        };
        if df.read_exact(&mut db[..sn]).is_err() {
            return false;
        }
        if sb[..sn] != db[..sn] {
            return false;
        }
    }

    true
}

#[inline]
fn is_all_zero_fast(buf: &[u8]) -> bool {
    let (prefix, aligned, suffix) = unsafe { buf.align_to::<u64>() };
    prefix.iter().all(|&b| b == 0)
        && aligned.iter().all(|&w| w == 0)
        && suffix.iter().all(|&b| b == 0)
}

/// Low-TBW file copy helper:
/// 1. Skips write if identical target exists (0 TBW).
/// 2. Tries zero-TBW CoW reflink via `FICLONE` on Linux Btrfs/XFS (0 TBW).
/// 3. For dense files without holes, invokes `std::fs::copy` (`copy_file_range` kernel zero-copy).
/// 4. For sparse / zero-padded files, punches holes via `seek` + `set_len` to cut NAND writes.
pub fn copy_file_low_tbw_sync(
    src: &Path,
    dst: &Path,
    skip_identical: bool,
) -> Result<(u64, u64, bool, bool, u64)> {
    let src_meta = std::fs::metadata(src)
        .with_context(|| format!("Failed to stat source {}", src.display()))?;
    let total_size = src_meta.len();

    if skip_identical && files_are_identical_fast(src, dst) {
        return Ok((total_size, 0, false, true, 0));
    }

    if let Some(parent) = dst.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    // Tier 1: Zero-TBW CoW Reflink (Btrfs / XFS / bcachefs)
    if let Ok(true) = try_cow_clone_sync(src, dst) {
        return Ok((total_size, 0, true, false, 0));
    }

    // Tier 2: Check sparse sample in first 64 KiB on >= 256 KiB files to avoid unnecessary passes
    let mut probe = [0u8; 64 * 1024];
    let probe_zeros = if total_size >= 256 * 1024 {
        if let Ok(mut sf) = std::fs::File::open(src) {
            if let Ok(n) = sf.read(&mut probe) {
                n >= 64 * 1024 && is_all_zero_fast(&probe[..n])
            } else {
                false
            }
        } else {
            false
        }
    } else {
        false
    };

    if !probe_zeros {
        // Tier 2A: Dense file kernel zero-copy (`copy_file_range` on Linux)
        let written = std::fs::copy(src, dst)?;
        if let Ok(mtime) = src_meta.modified() {
            if let Ok(df) = std::fs::OpenOptions::new().write(true).open(dst) {
                let _ = df.set_modified(mtime);
                if total_size >= 4 * 1024 * 1024 {
                    drop_page_cache(&df);
                }
            }
        }
        return Ok((total_size, written, false, false, 0));
    }

    // Tier 2B: Sparse-hole punch streaming (4 MiB buffer, skips 64 KiB all-zero chunks)
    let mut src_file = std::fs::File::open(src)?;
    let mut dst_file = std::fs::File::create(dst)?;
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    let mut written = 0u64;
    let mut sparse_skipped = 0u64;
    let mut pending_seek = 0i64;
    let chunk_size = 64 * 1024;

    loop {
        let n = src_file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let mut off = 0usize;
        while off < n {
            let end = (off + chunk_size).min(n);
            let slice = &buf[off..end];
            if slice.len() == chunk_size && is_all_zero_fast(slice) {
                pending_seek += slice.len() as i64;
                sparse_skipped += slice.len() as u64;
            } else {
                if pending_seek > 0 {
                    dst_file.seek(SeekFrom::Current(pending_seek))?;
                    pending_seek = 0;
                }
                dst_file.write_all(slice)?;
                written += slice.len() as u64;
            }
            off = end;
        }
    }

    dst_file.set_len(total_size)?;
    if let Ok(mtime) = src_meta.modified() {
        let _ = dst_file.set_modified(mtime);
    }
    if total_size >= 4 * 1024 * 1024 {
        drop_page_cache(&src_file);
        drop_page_cache(&dst_file);
    }

    Ok((total_size, written, false, false, sparse_skipped))
}

#[derive(Debug, Clone)]
struct CopyWorkItem {
    src: PathBuf,
    dst: PathBuf,
    parent_key: PathBuf,
    size: u64,
}

/// High-volume greedy batch copier:
/// - Topologically creates directories once upfront.
/// - Greedily orders files by `(parent_dir, size ascending)` (SJF + directory locality)
///   to minimize dentry cache thrash and average completion latency.
/// - Leverages CoW reflinks, identical-file skip, sparse hole punching, and kernel zero-copy.
pub fn copy_batch_greedy_sync(
    sources: &[PathBuf],
    dst_root: &Path,
    skip_identical: bool,
) -> Result<CopyBatchStats> {
    let t0 = Instant::now();
    std::fs::create_dir_all(dst_root)?;

    let mut dirs_to_create = Vec::new();
    let mut work_items = Vec::new();

    for src in sources {
        if !src.exists() {
            continue;
        }
        let Some(root_name) = src.file_name() else {
            continue;
        };
        let target_base = dst_root.join(root_name);
        if src.is_dir() {
            for entry in walkdir::WalkDir::new(src)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let rel = entry.path().strip_prefix(src).unwrap_or(Path::new(""));
                let out_path = if rel.as_os_str().is_empty() {
                    target_base.clone()
                } else {
                    target_base.join(rel)
                };
                if entry.file_type().is_dir() {
                    dirs_to_create.push(out_path);
                } else if entry.file_type().is_file() {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    let parent_key = out_path.parent().map(Path::to_path_buf).unwrap_or_default();
                    work_items.push(CopyWorkItem {
                        src: entry.path().to_path_buf(),
                        dst: out_path,
                        parent_key,
                        size,
                    });
                }
            }
        } else if src.is_file() {
            let size = std::fs::metadata(src).map(|m| m.len()).unwrap_or(0);
            work_items.push(CopyWorkItem {
                src: src.clone(),
                dst: target_base,
                parent_key: dst_root.to_path_buf(),
                size,
            });
        }
    }

    for d in dirs_to_create {
        std::fs::create_dir_all(d)?;
    }

    // Greedy SJF + directory locality scheduling
    work_items.sort_by(|a, b| {
        a.parent_key
            .cmp(&b.parent_key)
            .then_with(|| a.size.cmp(&b.size))
    });

    let mut stats = CopyBatchStats::default();
    for item in work_items {
        let (logical, written, reflinked, skipped, sparse_skipped) =
            copy_file_low_tbw_sync(&item.src, &item.dst, skip_identical)?;
        stats.bytes_logical += logical;
        stats.bytes_written_tbw += written;
        stats.sparse_zero_bytes_skipped += sparse_skipped;
        if skipped {
            stats.files_skipped_identical += 1;
        } else if reflinked {
            stats.files_reflinked += 1;
        } else {
            stats.files_copied += 1;
        }
    }

    stats.elapsed_ms = t0.elapsed().as_millis() as u64;
    Ok(stats)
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
        self.read_dir_with_options(path, self.config.general.show_hidden_files)
            .await
    }

    /// High-throughput directory scanner: runs inside `spawn_blocking` using kernel
    /// `getdents64` `file_type()` directly to eliminate duplicate `lstat` syscalls.
    pub async fn read_dir_unsorted(
        &self,
        path: &Path,
        show_hidden: bool,
    ) -> Result<Vec<FileEntry>> {
        let target = path.to_path_buf();
        tokio::task::spawn_blocking(move || read_dir_unsorted_sync(&target, show_hidden))
            .await
            .context("Directory scan task panicked")?
    }

    pub async fn read_dir_with_options(
        &self,
        path: &Path,
        show_hidden: bool,
    ) -> Result<Vec<FileEntry>> {
        let mut entries = self.read_dir_unsorted(path, show_hidden).await?;

        let descending = matches!(
            self.config.general.default_sort.order,
            crate::core::SortOrder::Descending
        );
        let dirs_first = self.config.general.default_sort.directories_first;
        let sort_field = self.config.general.default_sort.field.clone();

        if matches!(sort_field, crate::core::SortField::Name) {
            entries.sort_by_cached_key(|e| {
                let tier = if dirs_first {
                    if e.is_dir {
                        0u8
                    } else {
                        1u8
                    }
                } else {
                    0u8
                };
                (tier, e.name.to_lowercase())
            });
            if descending {
                if dirs_first {
                    let split = entries.partition_point(|e| e.is_dir);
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
                let cmp = match sort_field {
                    crate::core::SortField::Size => a.size.cmp(&b.size),
                    crate::core::SortField::Modified => a.modified.cmp(&b.modified),
                    crate::core::SortField::Type => a.file_type.cmp(&b.file_type),
                    crate::core::SortField::Name => std::cmp::Ordering::Equal,
                };
                if descending {
                    cmp.reverse()
                } else {
                    cmp
                }
            });
        }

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

    pub async fn copy(
        &self,
        src: &Path,
        dst: &Path,
        progress_tx: Option<mpsc::Sender<CopyProgress>>,
    ) -> Result<()> {
        if src.is_dir() {
            self.copy_dir_recursive(src, dst, progress_tx).await
        } else {
            self.copy_file(src, dst, progress_tx).await
        }
    }

    pub async fn copy_batch_greedy(
        &self,
        sources: Vec<PathBuf>,
        dst_root: PathBuf,
        skip_identical: bool,
    ) -> Result<CopyBatchStats> {
        tokio::task::spawn_blocking(move || {
            copy_batch_greedy_sync(&sources, &dst_root, skip_identical)
        })
        .await
        .context("Greedy copy task panicked")?
    }

    async fn copy_file(
        &self,
        src: &Path,
        dst: &Path,
        progress_tx: Option<mpsc::Sender<CopyProgress>>,
    ) -> Result<()> {
        if progress_tx.is_none() {
            let s = src.to_path_buf();
            let d = dst.to_path_buf();
            return tokio::task::spawn_blocking(move || {
                copy_file_low_tbw_sync(&s, &d, false).map(|_| ())
            })
            .await
            .context("Copy task panicked")?;
        }

        // Fast reflink check first even when progress tracker is provided
        if let Ok(true) = try_cow_clone_sync(src, dst) {
            let total_size = tokio::fs::metadata(src).await.map(|m| m.len()).unwrap_or(0);
            if let Some(ref tx) = progress_tx {
                let _ = tx
                    .send(CopyProgress {
                        copied: total_size,
                        total: total_size,
                    })
                    .await;
            }
            return Ok(());
        }

        let mut src_file = tokio::fs::File::open(src).await?;
        let mut dst_file = tokio::fs::File::create(dst).await?;
        let total_size = src_file.metadata().await?.len();
        let mut copied = 0u64;
        let mut buffer = vec![0u8; 4 * 1024 * 1024]; // 4MB aligned buffer

        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        loop {
            let n = src_file.read(&mut buffer).await?;
            if n == 0 {
                break;
            }
            dst_file.write_all(&buffer[..n]).await?;
            copied += n as u64;

            if let Some(ref tx) = progress_tx {
                let _ = tx
                    .send(CopyProgress {
                        copied,
                        total: total_size,
                    })
                    .await;
            }
        }

        dst_file.flush().await?;
        Ok(())
    }

    async fn copy_dir_recursive(
        &self,
        src: &Path,
        dst: &Path,
        progress_tx: Option<mpsc::Sender<CopyProgress>>,
    ) -> Result<()> {
        tokio::fs::create_dir_all(dst).await?;
        let mut entries = tokio::fs::read_dir(src).await?;

        while let Some(entry) = entries.next_entry().await? {
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());

            if src_path.is_dir() {
                // Use Box::pin to avoid infinite recursion in async fn
                Box::pin(self.copy_dir_recursive(&src_path, &dst_path, progress_tx.clone()))
                    .await?;
            } else {
                self.copy_file(&src_path, &dst_path, progress_tx.clone())
                    .await?;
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

            let orig_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("item");
            let unique = format!("{}_{}", chrono::Utc::now().timestamp_millis(), orig_name);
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
        tokio::fs::create_dir_all(path)
            .await
            .context("Failed to create directory")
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

fn read_dir_unsorted_sync(path: &Path, show_hidden: bool) -> Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    let rd = std::fs::read_dir(path)?;

    for entry in rd.flatten() {
        let fname_os = entry.file_name();
        let fname = fname_os.to_string_lossy();
        if !show_hidden && fname.starts_with('.') {
            continue;
        }

        let entry_path = entry.path();
        let is_symlink = entry.file_type().map(|ft| ft.is_symlink()).unwrap_or(false);

        let metadata = if is_symlink {
            match std::fs::metadata(&entry_path) {
                Ok(m) => m,
                Err(_) => match std::fs::symlink_metadata(&entry_path) {
                    Ok(m) => m,
                    Err(_) => continue,
                },
            }
        } else {
            match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            }
        };

        entries.push(FileEntry::from_sync_metadata(
            &entry_path,
            &fname,
            metadata,
            is_symlink,
        ));
    }

    Ok(entries)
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
    fn from_sync_metadata(path: &Path, name: &str, metadata: Metadata, is_symlink: bool) -> Self {
        let is_dir = metadata.is_dir();
        let file_type = if is_dir {
            "directory"
        } else if is_symlink {
            "symlink"
        } else {
            "file"
        }
        .to_string();

        let mime_type = if is_dir {
            "inode/directory".to_string()
        } else {
            mime_guess::from_path(path)
                .first_or_octet_stream()
                .to_string()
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

        Self {
            name: name.to_string(),
            path: path.to_string_lossy().to_string(),
            size: metadata.len(),
            modified: system_time_to_unix(metadata.modified()),
            accessed: system_time_to_unix(metadata.accessed()),
            created: system_time_to_unix(metadata.created()),
            is_dir,
            is_symlink,
            file_type,
            mime_type,
            permissions,
            owner,
            group,
            extended_attrs: HashMap::new(),
        }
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

// ============================================================================
// SD Card Health Monitor
// ============================================================================

use sysinfo::{Disks, System};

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

        self.devices = devices
            .iter()
            .map(|d| (d.mount_point.clone(), d.clone()))
            .collect();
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

        if let Some(ata_attrs) = json
            .get("ata_smart_attributes")
            .and_then(|v| v.get("table"))
        {
            if let Some(attrs) = ata_attrs.as_array() {
                for attr in attrs {
                    let id = attr.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                    let raw = attr
                        .get("raw")
                        .and_then(|v| v.get("value"))
                        .and_then(|v| v.as_u64());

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
        let wear_level = if let (Some(_power_on), Some(writes)) =
            (smart.power_on_hours, smart.high_fly_writes)
        {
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
