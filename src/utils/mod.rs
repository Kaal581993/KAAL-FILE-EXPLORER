// Utility functions

pub mod system_theme;

use anyhow::Result;
use std::path::Path;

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
        "appimage" | "deb" | "rpm" | "pkg" => return "package-x-generic",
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

pub fn unique_filename(base: &Path, name: &str) -> Result<std::path::PathBuf> {
    let mut counter = 1;
    let mut result = base.join(name);

    while result.exists() {
        let stem = std::path::Path::new(name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("file");
        let ext = std::path::Path::new(name)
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
