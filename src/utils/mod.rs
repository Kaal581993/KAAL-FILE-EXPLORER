// Utility functions

pub mod github;
pub mod kde_store;
pub mod metadata;
pub mod system_theme;
pub mod updater;

use anyhow::Result;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct CompressionStats {
    pub archive_path: PathBuf,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub stored_count: usize,
    pub compressed_count: usize,
    pub ratio_pct: f64,
    pub tbw_saved_bytes: u64,
    pub elapsed_ms: u64,
}

/// Low-TBW atomic-friendly file writer: skips physical flash writes when existing bytes match.
pub fn write_if_changed(path: &Path, data: &[u8]) -> std::io::Result<bool> {
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.len() == data.len() as u64 {
            if let Ok(existing) = std::fs::read(path) {
                if existing == data {
                    return Ok(false);
                }
            }
        }
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(path, data)?;
    Ok(true)
}

/// O(1) Multi-window Shannon entropy probe (0.0 ..= 8.0 bits/byte).
/// Samples up to 16 KiB across head, 1/3, 2/3, and tail without loading multi-GB files.
pub fn estimate_shannon_entropy(path: &Path) -> f64 {
    let Ok(mut f) = std::fs::File::open(path) else {
        return 0.0;
    };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    if len == 0 {
        return 0.0;
    }

    let mut counts = [0usize; 256];
    let mut total = 0usize;
    let mut buf = [0u8; 4096];

    let offsets: [u64; 4] = if len <= 16384 {
        [0, 4096, 8192, 12288]
    } else {
        [0, len / 3, (len * 2) / 3, len.saturating_sub(4096)]
    };

    for &off in &offsets {
        if off >= len {
            continue;
        }
        if f.seek(SeekFrom::Start(off)).is_err() {
            continue;
        }
        if let Ok(n) = f.read(&mut buf) {
            if n == 0 {
                continue;
            }
            for &b in &buf[..n] {
                counts[b as usize] += 1;
            }
            total += n;
        }
        if len <= 16384 && off + 4096 >= len {
            break;
        }
    }

    if total == 0 {
        return 0.0;
    }

    let total_f = total as f64;
    let mut entropy = 0.0f64;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / total_f;
            entropy -= p * p.log2();
        }
    }
    entropy
}

pub fn is_already_compressed_ext(ext_lower: &str) -> bool {
    matches!(
        ext_lower,
        "jpg"
            | "jpeg"
            | "png"
            | "webp"
            | "gif"
            | "avif"
            | "heic"
            | "mp4"
            | "mkv"
            | "webm"
            | "avi"
            | "mov"
            | "m4v"
            | "mp3"
            | "aac"
            | "ogg"
            | "opus"
            | "flac"
            | "m4a"
            | "zip"
            | "zst"
            | "tzst"
            | "gz"
            | "tgz"
            | "xz"
            | "txz"
            | "bz2"
            | "lz4"
            | "7z"
            | "rar"
            | "pdf"
            | "docx"
            | "xlsx"
            | "pptx"
            | "epub"
            | "dmg"
            | "apk"
            | "deb"
            | "rpm"
            | "pkg"
            | "appimage"
    )
}

#[derive(Debug, Clone)]
struct ArchiveEntryPlan {
    abs_path: PathBuf,
    rel_path: String,
    ext_lower: String,
    size: u64,
    is_dir: bool,
}

fn collect_sorted_archive_plan(sources: &[PathBuf]) -> Vec<ArchiveEntryPlan> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for src in sources {
        if !src.exists() {
            continue;
        }
        let base_parent = src.parent().unwrap_or_else(|| Path::new("/"));
        if src.is_dir() {
            for entry in walkdir::WalkDir::new(src)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let p = entry.path();
                let rel = p
                    .strip_prefix(base_parent)
                    .unwrap_or(p)
                    .to_string_lossy()
                    .replace('\\', "/");
                if entry.file_type().is_dir() {
                    let dir_rel = if rel.ends_with('/') {
                        rel
                    } else {
                        format!("{}/", rel)
                    };
                    dirs.push(ArchiveEntryPlan {
                        abs_path: p.to_path_buf(),
                        rel_path: dir_rel,
                        ext_lower: String::new(),
                        size: 0,
                        is_dir: true,
                    });
                } else if entry.file_type().is_file() {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    let ext_lower = p
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|s| s.to_lowercase())
                        .unwrap_or_default();
                    files.push(ArchiveEntryPlan {
                        abs_path: p.to_path_buf(),
                        rel_path: rel,
                        ext_lower,
                        size,
                        is_dir: false,
                    });
                }
            }
        } else if src.is_file() {
            let rel = src
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            let size = std::fs::metadata(src).map(|m| m.len()).unwrap_or(0);
            let ext_lower = src
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_lowercase())
                .unwrap_or_default();
            files.push(ArchiveEntryPlan {
                abs_path: src.to_path_buf(),
                rel_path: rel,
                ext_lower,
                size,
                is_dir: false,
            });
        }
    }

    // Greedy Solid Locality Ordering: group same-extension / similar-size files adjacently
    // to maximize LZ77/Zstd cross-file dictionary matches and sequential page reads.
    files.sort_by(|a, b| {
        a.ext_lower
            .cmp(&b.ext_lower)
            .then_with(|| a.size.cmp(&b.size))
            .then_with(|| a.rel_path.cmp(&b.rel_path))
    });

    dirs.extend(files);
    dirs
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];
    if bytes == 0 {
        return "0 B".to_string();
    }
    let i = (bytes as f64).log(1024.0).floor() as usize;
    let i = i.min(UNITS.len() - 1);
    let size = bytes as f64 / 1024_f64.powi(i as i32);
    format!("{:.1} {}", size, UNITS[i])
}

pub fn format_duration(seconds: u64) -> String {
    if seconds < 60 {
        format!("{}s", seconds)
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else if seconds < 86400 {
        format!("{}h {}m", seconds / 3600, (seconds % 3600) / 60)
    } else {
        format!("{}d {}h", seconds / 86400, (seconds % 86400) / 3600)
    }
}

pub fn format_speed(bytes_per_sec: f64) -> String {
    format!("{}/s", format_size(bytes_per_sec as u64))
}

pub fn get_mime_type(path: &Path) -> String {
    mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string()
}

pub fn friendly_type_label(path: &Path, mime_type: &str, is_dir: bool) -> String {
    if is_dir {
        return "Folder".to_string();
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_uppercase())
        .unwrap_or_default();
    if !ext.is_empty() && ext.len() <= 8 {
        return match ext.as_str() {
            "PNG" | "JPG" | "JPEG" | "WEBP" | "GIF" | "SVG" | "BMP" => format!("{} Image", ext),
            "MP4" | "MKV" | "WEBM" | "AVI" | "MOV" => format!("{} Video", ext),
            "MP3" | "FLAC" | "WAV" | "OGG" | "OPUS" => format!("{} Audio", ext),
            "PDF" => "PDF Document".to_string(),
            "EPUB" => "EPUB eBook".to_string(),
            "XLSX" | "XLS" | "ODS" | "CSV" => format!("{} Spreadsheet", ext),
            "DOCX" | "DOC" | "ODT" => format!("{} Document", ext),
            "PPTX" | "PPT" | "ODP" => format!("{} Presentation", ext),
            "ZIP" | "TAR" | "GZ" | "XZ" | "7Z" | "RAR" | "ZST" => format!("{} Archive", ext),
            "ISO" | "IMG" => format!("{} Disk Image", ext),
            "MD" => "Markdown".to_string(),
            "RS" | "PY" | "JS" | "TS" | "CPP" | "QML" | "SH" => format!("{} Source", ext),
            _ => format!("{} File", ext),
        };
    }
    mime_type.to_string()
}

pub fn get_file_icon_for_path(path: &Path, mime_type: &str, is_dir: bool) -> &'static str {
    if is_dir {
        return "folder";
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "xlsx" | "xls" | "ods" | "csv" | "tsv" => return "x-office-spreadsheet",
        "docx" | "doc" | "odt" | "rtf" => return "x-office-document",
        "pptx" | "ppt" | "odp" => return "x-office-presentation",
        "epub" | "mobi" => return "application-epub+zip",
        "md" | "markdown" => return "text-markdown",
        "pdf" => return "application-pdf",
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg" | "tiff" | "ico" => {
            return "image-x-generic"
        }
        "mp4" | "mkv" | "webm" | "avi" | "mov" | "m4v" | "flv" | "wmv" => return "video-x-generic",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" => return "audio-x-generic",
        "zip" | "tar" | "gz" | "xz" | "7z" | "rar" | "zst" | "bz2" => return "package-x-generic",
        "appimage" | "deb" | "rpm" | "pkg" | "iso" | "img" => return "package-x-generic",
        "sh" | "bin" | "exe" | "msi" | "run" => return "application-x-executable",
        _ => {}
    }

    get_file_icon(mime_type)
}

pub fn get_file_icon(mime_type: &str) -> &'static str {
    match mime_type {
        "inode/directory" => "folder",
        s if s.starts_with("image/") => "image-x-generic",
        s if s.starts_with("video/") => "video-x-generic",
        s if s.starts_with("audio/") => "audio-x-generic",
        s if s.contains("spreadsheet") || s.contains("excel") => "x-office-spreadsheet",
        s if s.contains("presentation") || s.contains("powerpoint") => "x-office-presentation",
        s if s.contains("wordprocessing")
            || s.contains("opendocument.text")
            || s.contains("msword") =>
        {
            "x-office-document"
        }
        s if s.contains("epub") => "application-epub+zip",
        s if s.starts_with("text/") => "text-x-generic",
        s if s.contains("pdf") => "application-pdf",
        s if s.contains("zip") || s.contains("archive") || s.contains("compressed") => {
            "package-x-generic"
        }
        s if s.contains("executable") || s.contains("x-executable") => "application-x-executable",
        _ => "text-x-generic",
    }
}

pub fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect()
}

pub fn unique_filename(base: &Path, name: &str) -> Result<PathBuf> {
    let mut counter = 1;
    let mut result = base.join(name);

    while result.exists() {
        let stem = Path::new(name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("file");
        let ext = Path::new(name)
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| format!(".{}", e))
            .unwrap_or_default();

        result = base.join(format!("{} ({}){}", stem, counter, ext));
        counter += 1;

        if counter > 10000 {
            return Err(anyhow::anyhow!("Too many duplicate files"));
        }
    }

    Ok(result)
}

pub fn compress_paths_to_zip(sources: &[PathBuf], dest_zip: &Path) -> Result<PathBuf> {
    let stats = compress_paths_to_zip_with_stats(sources, dest_zip)?;
    Ok(stats.archive_path)
}

/// Greedy entropy-adaptive lossless ZIP archiver with 1 MiB buffered sequential writes
/// to minimize SSD write amplification (TBW) and avoid wasting CPU on incompressible files.
pub fn compress_paths_to_zip_with_stats(
    sources: &[PathBuf],
    dest_zip: &Path,
) -> Result<CompressionStats> {
    if sources.is_empty() {
        return Err(anyhow::anyhow!("No source items selected to compress"));
    }
    let t0 = Instant::now();
    let plan = collect_sorted_archive_plan(sources);

    let file = std::fs::File::create(dest_zip)?;
    let writer = BufWriter::with_capacity(1024 * 1024, file);
    let mut zip_writer = zip::ZipWriter::new(writer);

    let opt_dir =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let opt_stored =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let opt_deflate_fast = zip::write::FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(4));
    let opt_deflate_dense = zip::write::FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    let mut input_bytes = 0u64;
    let mut stored_count = 0usize;
    let mut compressed_count = 0usize;
    let mut copy_buf = vec![0u8; 256 * 1024];

    for item in &plan {
        if item.is_dir {
            let _ = zip_writer.add_directory(&item.rel_path, opt_dir);
            continue;
        }
        input_bytes += item.size;

        // Greedy Codec Decision: Stored for tiny/compressed/high-entropy files, Deflate otherwise
        let options = if item.size < 64 || is_already_compressed_ext(&item.ext_lower) {
            stored_count += 1;
            opt_stored
        } else {
            let entropy = estimate_shannon_entropy(&item.abs_path);
            if entropy >= 7.45 {
                stored_count += 1;
                opt_stored
            } else if entropy < 5.5 {
                compressed_count += 1;
                opt_deflate_dense
            } else {
                compressed_count += 1;
                opt_deflate_fast
            }
        };

        zip_writer.start_file(&item.rel_path, options)?;
        let mut f = std::fs::File::open(&item.abs_path)?;
        loop {
            let n = f.read(&mut copy_buf)?;
            if n == 0 {
                break;
            }
            zip_writer.write_all(&copy_buf[..n])?;
        }
    }

    let mut buf_writer = zip_writer.finish()?;
    buf_writer.flush()?;
    let output_bytes = std::fs::metadata(dest_zip).map(|m| m.len()).unwrap_or(0);
    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let ratio_pct = if input_bytes > 0 {
        (output_bytes as f64 / input_bytes as f64) * 100.0
    } else {
        100.0
    };

    Ok(CompressionStats {
        archive_path: dest_zip.to_path_buf(),
        input_bytes,
        output_bytes,
        stored_count,
        compressed_count,
        ratio_pct,
        tbw_saved_bytes: input_bytes.saturating_sub(output_bytes),
        elapsed_ms,
    })
}

/// Optimal High-Volume Lossless Solid Archiver (.tar.zst):
/// 1. Greedily groups files by extension & size for cross-file LZ77/Zstd dictionary locality.
/// 2. Greedily selects Zstd level (3 for pre-compressed/high-entropy media, 6 for balanced, 7 for text/source).
/// 3. Streams multi-threaded Zstandard into a 1 MiB buffered writer for minimum NAND TBW writes.
pub fn compress_paths_optimal_zst(
    sources: &[PathBuf],
    dest_tar_zst: &Path,
) -> Result<CompressionStats> {
    if sources.is_empty() {
        return Err(anyhow::anyhow!("No source items selected to compress"));
    }
    let t0 = Instant::now();
    let plan = collect_sorted_archive_plan(sources);

    let mut input_bytes = 0u64;
    let mut compressible_bytes = 0u64;
    let mut entropy_weighted_sum = 0.0f64;
    let mut stored_count = 0usize;
    let mut compressed_count = 0usize;

    for (idx, item) in plan.iter().enumerate() {
        if item.is_dir {
            continue;
        }
        input_bytes += item.size;
        if is_already_compressed_ext(&item.ext_lower) {
            stored_count += 1;
        } else {
            compressed_count += 1;
            compressible_bytes += item.size;
            // Sample first 64 compressible entries to choose greedy level in O(1) bounded time
            if idx < 64 {
                let h = estimate_shannon_entropy(&item.abs_path);
                entropy_weighted_sum += h * (item.size as f64);
            }
        }
    }

    let zstd_level = if compressible_bytes == 0 || compressible_bytes * 4 < input_bytes {
        3 // Mostly pre-compressed containers: prioritize max throughput & zero wasted CPU
    } else {
        let sampled_h = if entropy_weighted_sum > 0.0 {
            entropy_weighted_sum / (compressible_bytes as f64)
        } else {
            5.0
        };
        if sampled_h < 5.6 {
            7 // Structured text / CSV / logs / source code: deeper lossless compression = lower TBW
        } else {
            5
        }
    };

    let out_file = std::fs::File::create(dest_tar_zst)?;
    let buf_writer = BufWriter::with_capacity(1024 * 1024, out_file);
    let mut encoder = zstd::stream::Encoder::new(buf_writer, zstd_level)?;
    let threads = num_cpus::get().clamp(1, 8) as u32;
    if threads > 1 {
        let _ = encoder.multithread(threads);
    }

    {
        let mut tar_builder = tar::Builder::new(&mut encoder);
        for item in &plan {
            if item.is_dir {
                continue;
            }
            let mut f = std::fs::File::open(&item.abs_path)?;
            tar_builder.append_file(&item.rel_path, &mut f)?;
        }
        tar_builder.finish()?;
    }

    let mut buf_writer = encoder.finish()?;
    buf_writer.flush()?;
    let output_bytes = std::fs::metadata(dest_tar_zst)
        .map(|m| m.len())
        .unwrap_or(0);
    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let ratio_pct = if input_bytes > 0 {
        (output_bytes as f64 / input_bytes as f64) * 100.0
    } else {
        100.0
    };

    Ok(CompressionStats {
        archive_path: dest_tar_zst.to_path_buf(),
        input_bytes,
        output_bytes,
        stored_count,
        compressed_count,
        ratio_pct,
        tbw_saved_bytes: input_bytes.saturating_sub(output_bytes),
        elapsed_ms,
    })
}

pub fn extract_archive_to_dir(archive_path: &Path, dest_dir: &Path) -> Result<PathBuf> {
    if !archive_path.is_file() {
        return Err(anyhow::anyhow!("Archive file not found"));
    }
    std::fs::create_dir_all(dest_dir)?;
    let low = archive_path.to_string_lossy().to_lowercase();

    if low.ends_with(".zip") {
        let file = std::fs::File::open(archive_path)?;
        let mut archive = zip::ZipArchive::new(file)?;
        let mut buf = vec![0u8; 256 * 1024];
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let Some(enclosed) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let outpath = dest_dir.join(enclosed);
            if entry.is_dir() {
                std::fs::create_dir_all(&outpath)?;
            } else {
                if let Some(parent) = outpath.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let outfile = std::fs::File::create(&outpath)?;
                let mut writer = BufWriter::with_capacity(256 * 1024, outfile);
                loop {
                    let n = entry.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    writer.write_all(&buf[..n])?;
                }
                writer.flush()?;
            }
        }
        return Ok(dest_dir.to_path_buf());
    }

    if low.ends_with(".tar.zst") || low.ends_with(".tzst") {
        let file = std::fs::File::open(archive_path)?;
        let decoder = zstd::stream::Decoder::new(file)?;
        let mut archive = tar::Archive::new(decoder);
        archive.unpack(dest_dir)?;
        return Ok(dest_dir.to_path_buf());
    }

    // Fallback to tar for .tar.gz / .tgz / .tar.xz / .tar.bz2
    let out = std::process::Command::new("tar")
        .arg("-xf")
        .arg(archive_path)
        .arg("-C")
        .arg(dest_dir)
        .output()?;
    if out.status.success() {
        return Ok(dest_dir.to_path_buf());
    }
    Err(anyhow::anyhow!(
        "Extraction failed: {}",
        String::from_utf8_lossy(&out.stderr)
    ))
}

pub async fn compute_checksum(path: &Path, algorithm: ChecksumAlgorithm) -> Result<String> {
    use tokio::fs::File;
    use tokio::io::AsyncReadExt;

    let mut file = File::open(path).await?;
    let mut buffer = vec![0u8; 64 * 1024];

    match algorithm {
        ChecksumAlgorithm::Md5 => {
            let mut ctx = md5::Context::new();
            loop {
                let n = file.read(&mut buffer).await?;
                if n == 0 {
                    break;
                }
                ctx.consume(&buffer[..n]);
            }
            Ok(format!("{:x}", ctx.compute()))
        }
        ChecksumAlgorithm::Sha256 => {
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            loop {
                let n = file.read(&mut buffer).await?;
                if n == 0 {
                    break;
                }
                hasher.update(&buffer[..n]);
            }
            Ok(format!("{:x}", hasher.finalize()))
        }
        ChecksumAlgorithm::Sha512 => {
            use sha2::{Digest, Sha512};
            let mut hasher = Sha512::new();
            loop {
                let n = file.read(&mut buffer).await?;
                if n == 0 {
                    break;
                }
                hasher.update(&buffer[..n]);
            }
            Ok(format!("{:x}", hasher.finalize()))
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ChecksumAlgorithm {
    Md5,
    Sha256,
    Sha512,
}

pub fn human_readable_count(count: u64) -> String {
    if count < 1000 {
        count.to_string()
    } else if count < 1_000_000 {
        format!("{:.1}K", count as f64 / 1000.0)
    } else if count < 1_000_000_000 {
        format!("{:.1}M", count as f64 / 1_000_000.0)
    } else {
        format!("{:.1}B", count as f64 / 1_000_000_000.0)
    }
}
