// Utility functions

pub mod github;
pub mod kde_store;
pub mod metadata;
pub mod system_theme;

use anyhow::Result;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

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
    if sources.is_empty() {
        return Err(anyhow::anyhow!("No source items selected to compress"));
    }
    let file = std::fs::File::create(dest_zip)?;
    let mut zip_writer = zip::ZipWriter::new(file);
    let options =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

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
                if p.is_dir() {
                    let dir_name = if rel.ends_with('/') {
                        rel
                    } else {
                        format!("{}/", rel)
                    };
                    let _ = zip_writer.add_directory(dir_name, options);
                } else if p.is_file() {
                    zip_writer.start_file(&rel, options)?;
                    let mut f = std::fs::File::open(p)?;
                    std::io::copy(&mut f, &mut zip_writer)?;
                }
            }
        } else if src.is_file() {
            let rel = src
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            zip_writer.start_file(&rel, options)?;
            let mut f = std::fs::File::open(src)?;
            std::io::copy(&mut f, &mut zip_writer)?;
        }
    }

    let out = zip_writer.finish()?;
    out.sync_all().ok();
    Ok(dest_zip.to_path_buf())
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
                let mut outfile = std::fs::File::create(&outpath)?;
                let mut buf = [0u8; 8192];
                loop {
                    let n = entry.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    outfile.write_all(&buf[..n])?;
                }
            }
        }
        return Ok(dest_dir.to_path_buf());
    }

    // Fallback to tar for .tar.gz / .tgz / .tar.xz / .tar.zst / .tar.bz2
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
    let mut buffer = vec![0u8; 8192];
    let mut data = Vec::new();

    loop {
        let n = file.read(&mut buffer).await?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..n]);
    }

    match algorithm {
        ChecksumAlgorithm::Md5 => Ok(format!("{:x}", md5::compute(&data))),
        ChecksumAlgorithm::Sha256 => {
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            hasher.update(&data);
            Ok(format!("{:x}", hasher.finalize()))
        }
        ChecksumAlgorithm::Sha512 => {
            use sha2::{Digest, Sha512};
            let mut hasher = Sha512::new();
            hasher.update(&data);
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
