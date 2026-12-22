//! Instant Smart Search & Filter DSL compiler.
//!
//! Translates shorthand and natural-language queries like:
//! - `"pdf >10mb"`
//! - `"rust modified:today"`
//! - `"empty folders"`
//! - `"dup"` / `"cache"` / `"organize ext"` / `"organize date"`
//! - `">split"` (quick palette commands)
//!
//! into zero-LLM compiled metadata predicates that execute in nanoseconds per entry.

use chrono::{Datelike, Local, NaiveDate, TimeZone};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoosterMode {
    Search,
    Duplicates,
    Caches,
    OrganizeExt,
    OrganizeDate,
    OrganizeRegex,
    Commands,
}

impl BoosterMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            BoosterMode::Search => "search",
            BoosterMode::Duplicates => "duplicates",
            BoosterMode::Caches => "caches",
            BoosterMode::OrganizeExt => "organize_ext",
            BoosterMode::OrganizeDate => "organize_date",
            BoosterMode::OrganizeRegex => "organize_regex",
            BoosterMode::Commands => "commands",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeOp {
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
}

impl SizeOp {
    pub fn matches(&self, actual: u64, target: u64) -> bool {
        match self {
            SizeOp::Gt => actual > target,
            SizeOp::Ge => actual >= target,
            SizeOp::Lt => actual < target,
            SizeOp::Le => actual <= target,
            SizeOp::Eq => actual == target,
        }
    }

    fn label(&self) -> &'static str {
        match self {
            SizeOp::Gt => ">",
            SizeOp::Ge => ">=",
            SizeOp::Lt => "<",
            SizeOp::Le => "<=",
            SizeOp::Eq => "=",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeFilter {
    /// Modified since local midnight today.
    Today,
    /// Modified between local midnight yesterday and local midnight today.
    Yesterday,
    /// Modified within the last N seconds.
    WithinSecs(u64),
    /// Modified strictly earlier than N seconds ago.
    OlderThanSecs(u64),
}

impl TimeFilter {
    pub fn matches(&self, modified_epoch: u64, now_epoch: u64) -> bool {
        let today_start = local_midnight_epoch(0);
        match *self {
            TimeFilter::Today => modified_epoch >= today_start,
            TimeFilter::Yesterday => {
                let y_start = local_midnight_epoch(-1);
                modified_epoch >= y_start && modified_epoch < today_start
            }
            TimeFilter::WithinSecs(secs) => now_epoch.saturating_sub(modified_epoch) <= secs,
            TimeFilter::OlderThanSecs(secs) => now_epoch.saturating_sub(modified_epoch) >= secs,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKindFilter {
    Any,
    FileOnly,
    DirOnly,
    EmptyDir,
    EmptyFile,
    EmptyAny,
}

#[derive(Debug, Clone)]
pub struct QuickCommand {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub badge: &'static str,
    pub shortcut: &'static str,
}

pub fn quick_commands(query: &str) -> Vec<QuickCommand> {
    const ALL: &[QuickCommand] = &[
        QuickCommand {
            id: "mode:duplicates",
            title: "Find Duplicate Files (Size -> 4KB XXH3 -> Full XXH3)",
            subtitle: "3-stage bounded-thread duplicate detector in current folder",
            badge: "DUP",
            shortcut: "",
        },
        QuickCommand {
            id: "mode:caches",
            title: "Scan Heavy Cache & Build Folders",
            subtitle: "Detect node_modules, target, .cache, __pycache__, dist, venv",
            badge: "CACHE",
            shortcut: "",
        },
        QuickCommand {
            id: "mode:organize_ext",
            title: "Auto-Organize Preview: By Extension",
            subtitle: "Group files into Documents, Images, Videos, Code, Archives...",
            badge: "ORG",
            shortcut: "",
        },
        QuickCommand {
            id: "mode:organize_date",
            title: "Auto-Organize Preview: By Modified Month (YYYY-MM)",
            subtitle: "Preview safe moves grouped by last-modified year and month",
            badge: "ORG",
            shortcut: "",
        },
        QuickCommand {
            id: "mode:organize_regex",
            title: "Batch Rename Preview: Regex Rule",
            subtitle: "Safe before/after filename preview with collision checks",
            badge: "REGEX",
            shortcut: "",
        },
        QuickCommand {
            id: "action:split_view",
            title: "Toggle Dual-Pane Split View",
            subtitle: "Open or close the side-by-side explorer pane",
            badge: "VIEW",
            shortcut: "F3",
        },
        QuickCommand {
            id: "action:inspector",
            title: "Toggle Metadata & Checksum Inspector",
            subtitle: "Inspect properties, permissions, and SHA-256 hash",
            badge: "VIEW",
            shortcut: "F11",
        },
        QuickCommand {
            id: "action:terminal",
            title: "Toggle Embedded Terminal",
            subtitle: "Run shell commands inside the current directory",
            badge: "TOOL",
            shortcut: "Shift+F4",
        },
        QuickCommand {
            id: "action:drives",
            title: "Open Drives & NTFS Recovery Manager",
            subtitle: "Mount, unmount, eject, and repair dirty NTFS partitions",
            badge: "TOOL",
            shortcut: "",
        },
        QuickCommand {
            id: "action:studio",
            title: "Open All-in-One Studio",
            subtitle: "Documents, PDF, Image, Noise Cancel Audio/Video & OBS Capture",
            badge: "STUDIO",
            shortcut: "F12",
        },
        QuickCommand {
            id: "action:preferences",
            title: "Open Preferences & Key Bindings",
            subtitle: "Configure theme, shortcuts, and auto-updater daemon",
            badge: "CFG",
            shortcut: "Ctrl+,",
        },
    ];

    let needle = query.trim().trim_start_matches('>').trim().to_lowercase();
    if needle.is_empty() {
        return ALL.to_vec();
    }
    ALL.iter()
        .filter(|c| {
            c.title.to_lowercase().contains(&needle)
                || c.subtitle.to_lowercase().contains(&needle)
                || c.badge.to_lowercase().contains(&needle)
                || c.id.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect()
}

#[derive(Debug, Clone)]
pub struct CompiledQuery {
    pub raw: String,
    pub mode: BoosterMode,
    pub extensions: Vec<String>,
    pub size_predicates: Vec<(SizeOp, u64)>,
    pub time_filter: Option<TimeFilter>,
    pub kind: EntryKindFilter,
    pub include_hidden: bool,
    pub text_terms: Vec<String>,
    pub summary: String,
}

impl CompiledQuery {
    /// Returns true if the given entry metadata satisfies all compiled predicates.
    #[inline]
    pub fn matches(
        &self,
        name_lower: &str,
        ext_lower: &str,
        is_dir: bool,
        is_empty_dir: bool,
        size_bytes: u64,
        modified_epoch: u64,
        now_epoch: u64,
    ) -> bool {
        match self.kind {
            EntryKindFilter::Any => {}
            EntryKindFilter::FileOnly => {
                if is_dir {
                    return false;
                }
            }
            EntryKindFilter::DirOnly => {
                if !is_dir {
                    return false;
                }
            }
            EntryKindFilter::EmptyDir => {
                if !is_dir || !is_empty_dir {
                    return false;
                }
            }
            EntryKindFilter::EmptyFile => {
                if is_dir || size_bytes != 0 {
                    return false;
                }
            }
            EntryKindFilter::EmptyAny => {
                if is_dir {
                    if !is_empty_dir {
                        return false;
                    }
                } else if size_bytes != 0 {
                    return false;
                }
            }
        }

        if !self.extensions.is_empty() {
            if is_dir {
                return false;
            }
            if !self.extensions.iter().any(|e| e == ext_lower) {
                return false;
            }
        }

        if !self.size_predicates.is_empty() {
            if is_dir {
                return false;
            }
            for (op, target) in &self.size_predicates {
                if !op.matches(size_bytes, *target) {
                    return false;
                }
            }
        }

        if let Some(tf) = &self.time_filter {
            if !tf.matches(modified_epoch, now_epoch) {
                return false;
            }
        }

        for term in &self.text_terms {
            if !name_lower.contains(term) {
                return false;
            }
        }

        true
    }
}

pub fn compile_query(raw: &str, explicit_mode: &str) -> CompiledQuery {
    let trimmed = raw.trim();
    let lower = trimmed.to_lowercase();

    let mode = match explicit_mode.trim().to_lowercase().as_str() {
        "duplicates" | "dup" => BoosterMode::Duplicates,
        "caches" | "cache" => BoosterMode::Caches,
        "organize_ext" | "ext" => BoosterMode::OrganizeExt,
        "organize_date" | "date" => BoosterMode::OrganizeDate,
        "organize_regex" | "regex" => BoosterMode::OrganizeRegex,
        "commands" | "cmd" => BoosterMode::Commands,
        "search" => BoosterMode::Search,
        _ => detect_mode_from_query(&lower),
    };

    let mut extensions = Vec::new();
    let mut size_predicates = Vec::new();
    let mut time_filter = None;
    let mut include_hidden = false;
    let mut text_terms = Vec::new();
    let mut wants_empty = false;
    let mut wants_dir = false;
    let mut wants_file = false;
    let mut summary_parts = Vec::new();

    if mode == BoosterMode::Search || mode == BoosterMode::Duplicates || mode == BoosterMode::Caches
    {
        for tok in lower.split_whitespace() {
            if tok == "hidden" || tok == "dotfiles" {
                include_hidden = true;
                continue;
            }
            if tok == "empty" || tok == "zero" {
                wants_empty = true;
                continue;
            }
            if matches!(tok, "folder" | "folders" | "dir" | "dirs" | "directory") {
                wants_dir = true;
                continue;
            }
            if matches!(tok, "file" | "files") {
                wants_file = true;
                continue;
            }
            if tok == "large" || tok == "big" {
                size_predicates.push((SizeOp::Ge, 50 * 1024 * 1024));
                summary_parts.push("size:>=50 MB".to_string());
                continue;
            }
            if tok == "tiny" || tok == "small" {
                size_predicates.push((SizeOp::Lt, 1024));
                summary_parts.push("size:<1 KB".to_string());
                continue;
            }
            if tok == "today" {
                time_filter = Some(TimeFilter::Today);
                summary_parts.push("modified:today".to_string());
                continue;
            }
            if tok == "yesterday" {
                time_filter = Some(TimeFilter::Yesterday);
                summary_parts.push("modified:yesterday".to_string());
                continue;
            }
            if tok == "recent" {
                time_filter = Some(TimeFilter::WithinSecs(7 * 86_400));
                summary_parts.push("modified:7d".to_string());
                continue;
            }

            if let Some(rest) = tok.strip_prefix("ext:") {
                for e in rest.split(',').filter(|s| !s.is_empty()) {
                    let clean = e.trim_start_matches('.').to_string();
                    push_unique(&mut extensions, clean);
                }
                continue;
            }
            if let Some(rest) = tok
                .strip_prefix("modified:")
                .or_else(|| tok.strip_prefix("mod:"))
                .or_else(|| tok.strip_prefix("mtime:"))
            {
                if let Some(tf) = parse_time_filter(rest) {
                    time_filter = Some(tf);
                    summary_parts.push(format!("modified:{}", rest));
                    continue;
                }
            }
            if let Some(rest) = tok
                .strip_prefix("older:")
                .or_else(|| tok.strip_prefix("age>"))
            {
                if let Some(secs) = parse_duration_secs(rest) {
                    time_filter = Some(TimeFilter::OlderThanSecs(secs));
                    summary_parts.push(format!("older:{}", rest));
                    continue;
                }
            }
            if let Some(pred) = parse_size_predicate(tok) {
                summary_parts.push(format!("size:{}{}", pred.0.label(), format_bytes(pred.1)));
                size_predicates.push(pred);
                continue;
            }
            if let Some(alias_exts) = expand_type_alias(tok) {
                for e in alias_exts {
                    push_unique(&mut extensions, (*e).to_string());
                }
                continue;
            }
            if let Some(dot_ext) = tok.strip_prefix('.') {
                if !dot_ext.is_empty() && dot_ext.chars().all(|c| c.is_ascii_alphanumeric()) {
                    push_unique(&mut extensions, dot_ext.to_string());
                    continue;
                }
            }

            // Skip mode-only keyword tokens from free-text filtering when in auto-detected modes
            if mode == BoosterMode::Duplicates
                && matches!(tok, "dup" | "dups" | "duplicate" | "duplicates")
            {
                continue;
            }
            if mode == BoosterMode::Caches
                && matches!(tok, "cache" | "caches" | "clean" | "build" | "junk")
            {
                continue;
            }

            text_terms.push(tok.to_string());
        }
    }

    let kind = match (wants_empty, wants_dir, wants_file) {
        (true, true, false) => EntryKindFilter::EmptyDir,
        (true, false, true) => EntryKindFilter::EmptyFile,
        (true, _, _) => EntryKindFilter::EmptyAny,
        (false, true, false) => EntryKindFilter::DirOnly,
        (false, false, true) => EntryKindFilter::FileOnly,
        _ => EntryKindFilter::Any,
    };

    if !extensions.is_empty() {
        summary_parts.insert(0, format!("ext:{}", extensions.join(",")));
    }
    match kind {
        EntryKindFilter::EmptyDir => summary_parts.push("empty folders".to_string()),
        EntryKindFilter::EmptyFile => summary_parts.push("empty files".to_string()),
        EntryKindFilter::EmptyAny => summary_parts.push("empty".to_string()),
        EntryKindFilter::DirOnly => summary_parts.push("folders only".to_string()),
        EntryKindFilter::FileOnly => summary_parts.push("files only".to_string()),
        EntryKindFilter::Any => {}
    }
    if include_hidden {
        summary_parts.push("+hidden".to_string());
    }
    if !text_terms.is_empty() {
        summary_parts.push(format!("name:\"{}\"", text_terms.join(" ")));
    }

    let summary = match mode {
        BoosterMode::Duplicates => {
            if summary_parts.is_empty() {
                "size -> 4KB XXH3 -> full XXH3".to_string()
            } else {
                format!("duplicates • {}", summary_parts.join(" • "))
            }
        }
        BoosterMode::Caches => "node_modules, target, .cache, venv, dist, __pycache__".to_string(),
        BoosterMode::OrganizeExt => "preview group by file extension category".to_string(),
        BoosterMode::OrganizeDate => "preview group by modified month (YYYY-MM)".to_string(),
        BoosterMode::OrganizeRegex => "preview safe regex batch rename".to_string(),
        BoosterMode::Commands => "quick actions".to_string(),
        BoosterMode::Search => {
            if summary_parts.is_empty() {
                "type DSL: \"pdf >10mb\", \"rust modified:today\", \"empty folders\"".to_string()
            } else {
                summary_parts.join(" • ")
            }
        }
    };

    CompiledQuery {
        raw: trimmed.to_string(),
        mode,
        extensions,
        size_predicates,
        time_filter,
        kind,
        include_hidden,
        text_terms,
        summary,
    }
}

fn detect_mode_from_query(lower: &str) -> BoosterMode {
    if lower.starts_with('>') {
        return BoosterMode::Commands;
    }
    let first = lower.split_whitespace().next().unwrap_or("");
    match first {
        "dup" | "dups" | "duplicate" | "duplicates" => BoosterMode::Duplicates,
        "cache" | "caches" | "clean" => BoosterMode::Caches,
        "org" | "organize" => {
            if lower.contains("date") || lower.contains("month") || lower.contains("year") {
                BoosterMode::OrganizeDate
            } else if lower.contains("regex") {
                BoosterMode::OrganizeRegex
            } else {
                BoosterMode::OrganizeExt
            }
        }
        _ => BoosterMode::Search,
    }
}

fn expand_type_alias(tok: &str) -> Option<&'static [&'static str]> {
    match tok {
        "pdf" | "pdfs" => Some(&["pdf"]),
        "rust" | "rs" => Some(&["rs"]),
        "python" | "py" => Some(&["py", "pyi"]),
        "js" | "javascript" => Some(&["js", "mjs", "cjs", "jsx"]),
        "ts" | "typescript" => Some(&["ts", "mts", "cts", "tsx"]),
        "qml" => Some(&["qml", "js"]),
        "toml" => Some(&["toml"]),
        "json" => Some(&["json"]),
        "yaml" | "yml" => Some(&["yaml", "yml"]),
        "md" | "markdown" => Some(&["md", "markdown"]),
        "txt" | "text" => Some(&["txt", "log", "md"]),
        "log" | "logs" => Some(&["log"]),
        "csv" | "tsv" => Some(&["csv", "tsv"]),
        "img" | "image" | "images" | "photo" | "photos" | "pic" | "pics" => {
            Some(&["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg", "avif", "tiff"])
        }
        "video" | "videos" | "vid" | "movie" | "movies" => {
            Some(&["mp4", "mkv", "webm", "mov", "avi", "flv", "wmv", "m4v"])
        }
        "audio" | "music" | "sound" | "songs" => {
            Some(&["mp3", "flac", "wav", "ogg", "opus", "m4a", "aac"])
        }
        "doc" | "docs" | "document" | "documents" => {
            Some(&["pdf", "docx", "doc", "odt", "rtf", "txt", "md", "epub"])
        }
        "sheet" | "sheets" | "excel" | "spreadsheet" => {
            Some(&["xlsx", "xls", "ods", "csv"])
        }
        "slide" | "slides" | "ppt" | "presentation" => Some(&["pptx", "ppt", "odp"]),
        "archive" | "archives" | "zip" | "compressed" => {
            Some(&["zip", "tar", "gz", "zst", "xz", "bz2", "7z", "rar"])
        }
        "code" | "src" | "source" => Some(&[
            "rs", "py", "js", "ts", "c", "cpp", "h", "hpp", "go", "java", "kt", "qml", "sh",
        ]),
        "iso" | "disk" => Some(&["iso", "img", "dmg"]),
        "bin" | "exec" | "appimage" => Some(&["appimage", "exe", "deb", "rpm", "msi", "pkg"]),
        _ => None,
    }
}

fn parse_size_predicate(tok: &str) -> Option<(SizeOp, u64)> {
    let cleaned = tok.strip_prefix("size:").unwrap_or(tok);
    let cleaned = cleaned.strip_prefix("size").unwrap_or(cleaned);
    let (op, rest) = if let Some(r) = cleaned.strip_prefix(">=") {
        (SizeOp::Ge, r)
    } else if let Some(r) = cleaned.strip_prefix("<=") {
        (SizeOp::Le, r)
    } else if let Some(r) = cleaned.strip_prefix('>') {
        (SizeOp::Gt, r)
    } else if let Some(r) = cleaned.strip_prefix('<') {
        (SizeOp::Lt, r)
    } else if let Some(r) = cleaned.strip_prefix('=') {
        (SizeOp::Eq, r)
    } else {
        return None;
    };

    if rest.is_empty() {
        return None;
    }
    let split_idx = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(rest.len());
    let num_str = &rest[..split_idx];
    let unit = rest[split_idx..].trim();
    let value: f64 = num_str.parse().ok()?;
    let mult: f64 = match unit {
        "" | "b" | "byte" | "bytes" => 1.0,
        "k" | "kb" | "kib" => 1024.0,
        "m" | "mb" | "mib" => 1024.0 * 1024.0,
        "g" | "gb" | "gib" => 1024.0 * 1024.0 * 1024.0,
        "t" | "tb" | "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((op, (value * mult).max(0.0) as u64))
}

fn parse_time_filter(val: &str) -> Option<TimeFilter> {
    match val {
        "today" => Some(TimeFilter::Today),
        "yesterday" => Some(TimeFilter::Yesterday),
        "week" => Some(TimeFilter::WithinSecs(7 * 86_400)),
        "month" => Some(TimeFilter::WithinSecs(30 * 86_400)),
        "year" => Some(TimeFilter::WithinSecs(365 * 86_400)),
        _ => parse_duration_secs(val).map(TimeFilter::WithinSecs),
    }
}

fn parse_duration_secs(val: &str) -> Option<u64> {
    let split_idx = val
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(val.len());
    if split_idx == 0 {
        return None;
    }
    let n: u64 = val[..split_idx].parse().ok()?;
    let unit = &val[split_idx..];
    match unit {
        "s" | "sec" => Some(n),
        "m" | "min" => Some(n * 60),
        "h" | "hr" | "hour" | "hours" => Some(n * 3_600),
        "" | "d" | "day" | "days" => Some(n * 86_400),
        "w" | "wk" | "week" | "weeks" => Some(n * 7 * 86_400),
        "mo" | "month" | "months" => Some(n * 30 * 86_400),
        "y" | "yr" | "year" | "years" => Some(n * 365 * 86_400),
        _ => None,
    }
}

fn push_unique(vec: &mut Vec<String>, item: String) {
    if !vec.iter().any(|existing| existing == &item) {
        vec.push(item);
    }
}

pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn local_midnight_epoch(day_offset: i64) -> u64 {
    let now = Local::now();
    let base = NaiveDate::from_ymd_opt(now.year(), now.month(), now.day())
        .unwrap_or_else(|| now.date_naive());
    let target = base + chrono::Duration::days(day_offset);
    target
        .and_hms_opt(0, 0, 0)
        .and_then(|ndt| Local.from_local_datetime(&ndt).earliest())
        .map(|dt| dt.timestamp().max(0) as u64)
        .unwrap_or(0)
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}
