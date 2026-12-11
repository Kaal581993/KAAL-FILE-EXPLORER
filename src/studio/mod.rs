//! All-in-One Document, Spreadsheet, Presentation, EPUB, PDF, Image & Video Studio Backend

use anyhow::{Context, Result};
use image::{DynamicImage, GenericImageView};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::process::Command;
use zip::write::FileOptions;
use zip::{ZipArchive, ZipWriter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioPayload {
    pub kind: String, // "text" | "markdown" | "spreadsheet" | "document" | "presentation" | "epub" | "pdf" | "image" | "video"
    pub title: String,
    pub path: String,
    pub text_content: String,
    pub html_preview: String,
    pub sheets: Vec<SpreadsheetSheet>,
    pub slides: Vec<PresentationSlide>,
    pub chapters: Vec<EpubChapter>,
    pub meta: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpreadsheetSheet {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationSlide {
    pub index: usize,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpubChapter {
    pub index: usize,
    pub title: String,
    pub href: String,
    pub text: String,
    pub html: String,
}

pub fn detect_studio_kind(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "tiff" | "ico" => "image",
        "mp4" | "mkv" | "webm" | "avi" | "mov" | "m4v" | "flv" | "wmv" => "video",
        "pdf" => "pdf",
        "xlsx" | "xls" | "ods" | "csv" | "tsv" => "spreadsheet",
        "docx" | "doc" | "odt" | "rtf" => "document",
        "pptx" | "ppt" | "odp" => "presentation",
        "epub" => "epub",
        "md" | "markdown" => "markdown",
        _ => "text",
    }
}

pub fn open_in_studio(path: &Path) -> StudioPayload {
    let kind = detect_studio_kind(path).to_string();
    let title = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Untitled")
        .to_string();
    let path_str = path.to_string_lossy().to_string();

    let mut payload = StudioPayload {
        kind: kind.clone(),
        title,
        path: path_str,
        text_content: String::new(),
        html_preview: String::new(),
        sheets: Vec::new(),
        slides: Vec::new(),
        chapters: Vec::new(),
        meta: String::new(),
        error: String::new(),
    };

    let res: Result<()> = match kind.as_str() {
        "image" => {
            if let Ok((w, h)) = image::image_dimensions(path) {
                let sz = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                payload.meta = format!("{}x{} px • {}", w, h, crate::utils::format_size(sz));
            }
            Ok(())
        }
        "video" => {
            let sz = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            payload.meta = probe_video_meta(path, sz);
            Ok(())
        }
        "pdf" => {
            let sz = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            payload.text_content = extract_pdf_text(path).unwrap_or_default();
            payload.meta = format!("PDF Document • {}", crate::utils::format_size(sz));
            Ok(())
        }
        "spreadsheet" => match load_spreadsheet(path) {
            Ok(sheets) => {
                let rows_cnt: usize = sheets.iter().map(|s| s.rows.len()).sum();
                payload.meta = format!("{} sheet(s) • {} row(s)", sheets.len(), rows_cnt);
                payload.sheets = sheets;
                Ok(())
            }
            Err(e) => Err(e),
        },
        "document" => match load_document_text(path) {
            Ok(txt) => {
                payload.text_content = txt;
                payload.html_preview = plain_text_to_html(&payload.text_content);
                payload.meta = format!("{} words", payload.text_content.split_whitespace().count());
                Ok(())
            }
            Err(e) => Err(e),
        },
        "presentation" => match load_presentation(path) {
            Ok(slides) => {
                payload.meta = format!("{} slide(s)", slides.len());
                payload.slides = slides;
                Ok(())
            }
            Err(e) => Err(e),
        },
        "epub" => match load_epub(path) {
            Ok((meta, chapters)) => {
                payload.meta = meta;
                payload.chapters = chapters;
                Ok(())
            }
            Err(e) => Err(e),
        },
        "markdown" => match fs::read_to_string(path) {
            Ok(txt) => {
                payload.html_preview = markdown_to_html(&txt);
                payload.meta = format!("Markdown • {} lines", txt.lines().count());
                payload.text_content = txt;
                Ok(())
            }
            Err(e) => Err(e.into()),
        },
        _ => match fs::read(path) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes).to_string();
                payload.meta = format!(
                    "{} lines • {}",
                    text.lines().count(),
                    crate::utils::format_size(bytes.len() as u64)
                );
                payload.text_content = text;
                Ok(())
            }
            Err(e) => Err(e.into()),
        },
    };

    if let Err(e) = res {
        payload.error = e.to_string();
    }
    payload
}

/// Save edited content back to disk cleanly in the native format.
pub fn save_studio_payload(path: &Path, payload_json: &str) -> Result<String> {
    let payload: StudioPayload =
        serde_json::from_str(payload_json).context("Invalid studio payload JSON")?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    match payload.kind.as_str() {
        "text" | "markdown" => {
            fs::write(path, &payload.text_content)?;
            Ok(format!("Saved {}", path.display()))
        }
        "document" => {
            if ext == "docx" {
                write_docx(path, &payload.text_content)?;
                Ok(format!("Saved DOCX {}", path.display()))
            } else if ext == "odt" {
                write_odt(path, &payload.text_content)?;
                Ok(format!("Saved ODT {}", path.display()))
            } else if ext == "doc" {
                // Convert via soffice if available, else save sibling .docx
                let txt_tmp = std::env::temp_dir().join("kaal_doc_edit.docx");
                write_docx(&txt_tmp, &payload.text_content)?;
                if convert_with_soffice(&txt_tmp, path, "doc").is_ok() {
                    let _ = fs::remove_file(&txt_tmp);
                    Ok(format!("Saved DOC {}", path.display()))
                } else {
                    let fallback = path.with_extension("docx");
                    fs::copy(&txt_tmp, &fallback)?;
                    let _ = fs::remove_file(&txt_tmp);
                    Ok(format!("Saved as DOCX: {}", fallback.display()))
                }
            } else {
                fs::write(path, &payload.text_content)?;
                Ok(format!("Saved {}", path.display()))
            }
        }
        "spreadsheet" => {
            if ext == "xlsx" {
                write_xlsx(path, &payload.sheets)?;
                Ok(format!("Saved XLSX {}", path.display()))
            } else if ext == "ods" {
                write_ods(path, &payload.sheets)?;
                Ok(format!("Saved ODS {}", path.display()))
            } else if ext == "csv" || ext == "tsv" {
                let sep = if ext == "tsv" { '\t' } else { ',' };
                write_delimited(path, &payload.sheets, sep)?;
                Ok(format!("Saved {}", path.display()))
            } else {
                let fallback = path.with_extension("xlsx");
                write_xlsx(&fallback, &payload.sheets)?;
                Ok(format!("Saved as XLSX: {}", fallback.display()))
            }
        }
        "presentation" => {
            if ext == "pptx" {
                write_pptx(path, &payload.slides)?;
                Ok(format!("Saved PPTX {}", path.display()))
            } else if ext == "odp" {
                write_odp(path, &payload.slides)?;
                Ok(format!("Saved ODP {}", path.display()))
            } else {
                let fallback = path.with_extension("pptx");
                write_pptx(&fallback, &payload.slides)?;
                Ok(format!("Saved as PPTX: {}", fallback.display()))
            }
        }
        "epub" => {
            save_epub_chapters(path, &payload.chapters)?;
            Ok(format!("Saved EPUB {}", path.display()))
        }
        _ => anyhow::bail!("Use dedicated Save for image/video exports"),
    }
}

/// Apply non-destructive or composited image studio edits cleanly using Rust `image` crate.
pub fn process_image_edit(
    src_path: &Path,
    dest_path: &Path,
    overlay_png: Option<&Path>,
    brightness: i32,
    contrast: f32,
    blur_sigma: f32,
    rotate_deg: i32,
    flip_h: bool,
    flip_v: bool,
    grayscale: bool,
    invert: bool,
) -> Result<String> {
    let mut img: DynamicImage = image::open(src_path)
        .with_context(|| format!("Failed to open image {}", src_path.display()))?;

    // Composite QML Krita-style drawing overlay onto original image first (scaled to match)
    if let Some(ov_path) = overlay_png {
        if ov_path.exists() {
            if let Ok(ov_img) = image::open(ov_path) {
                let (w, h) = img.dimensions();
                let ov_resized = ov_img.resize_exact(
                    w,
                    h,
                    image::imageops::FilterType::Lanczos3,
                );
                let mut base_rgba = img.to_rgba8();
                let ov_rgba = ov_resized.to_rgba8();
                image::imageops::overlay(&mut base_rgba, &ov_rgba, 0, 0);
                img = DynamicImage::ImageRgba8(base_rgba);
            }
        }
    }

    match ((rotate_deg % 360) + 360) % 360 {
        90 => img = img.rotate90(),
        180 => img = img.rotate180(),
        270 => img = img.rotate270(),
        _ => {}
    }
    if flip_h {
        img = img.fliph();
    }
    if flip_v {
        img = img.flipv();
    }
    if brightness != 0 {
        img = img.brighten(brightness);
    }
    if (contrast - 0.0).abs() > 0.1 {
        img = img.adjust_contrast(contrast);
    }
    if blur_sigma > 0.2 {
        img = img.blur(blur_sigma);
    }
    if grayscale {
        img = img.grayscale();
    }
    if invert {
        img.invert();
    }

    img.save(dest_path)
        .with_context(|| format!("Failed to save edited image to {}", dest_path.display()))?;
    Ok(format!("Saved image to {}", dest_path.display()))
}

/// FFmpeg-backed video editor action: trim, mute, rotate, snapshot, or transcode.
pub fn process_video_edit(
    src_path: &Path,
    dest_path: &Path,
    start_sec: f64,
    end_sec: f64,
    mute: bool,
    rotate_deg: i32,
    snapshot_only: bool,
) -> Result<String> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y");
    if start_sec > 0.01 {
        cmd.args(["-ss", &format!("{:.2}", start_sec)]);
    }
    cmd.arg("-i").arg(src_path);
    if !snapshot_only && end_sec > start_sec + 0.1 {
        let dur = end_sec - start_sec.max(0.0);
        cmd.args(["-t", &format!("{:.2}", dur)]);
    }
    if snapshot_only {
        cmd.args(["-frames:v", "1"]).arg(dest_path);
    } else {
        let mut vf = Vec::new();
        match ((rotate_deg % 360) + 360) % 360 {
            90 => vf.push("transpose=1"),
            180 => vf.push("transpose=1,transpose=1"),
            270 => vf.push("transpose=2"),
            _ => {}
        }
        if !vf.is_empty() {
            cmd.args(["-vf", &vf.join(",")]);
        }
        if mute {
            cmd.arg("-an");
        }
        if vf.is_empty() && !mute && src_path.extension() == dest_path.extension() {
            cmd.args(["-c", "copy"]);
        }
        cmd.arg(dest_path);
    }

    let out = cmd.output().context("ffmpeg not found on PATH")?;
    if out.status.success() {
        Ok(format!("Exported {}", dest_path.display()))
    } else {
        anyhow::bail!(
            "ffmpeg error: {}",
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .rev()
                .take(4)
                .collect::<Vec<_>>()
                .join(" | ")
        )
    }
}

fn probe_video_meta(path: &Path, sz: u64) -> String {
    if let Ok(out) = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,codec_name:format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ])
        .arg(path)
        .output()
    {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let lines: Vec<&str> = stdout
                .lines()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty())
                .collect();
            if lines.len() >= 3 {
                let dur = lines
                    .get(3)
                    .and_then(|d| d.parse::<f64>().ok())
                    .map(|s| format!("{:.1}s", s))
                    .unwrap_or_default();
                return format!(
                    "{} • {}x{} {} • {}",
                    lines[0],
                    lines[1],
                    lines[2],
                    dur,
                    crate::utils::format_size(sz)
                );
            }
        }
    }
    format!("Video • {}", crate::utils::format_size(sz))
}

fn extract_pdf_text(path: &Path) -> Result<String> {
    if let Ok(out) = Command::new("pdftotext").arg(path).arg("-").output() {
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).to_string());
        }
    }
    Ok(String::new())
}

// ============================================================================
// XML & Formatting Helpers
// ============================================================================

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn unescape_xml(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

fn strip_tags(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut in_tag = false;
    let mut cur_tag = String::new();
    for ch in xml.chars() {
        if ch == '<' {
            in_tag = true;
            cur_tag.clear();
        } else if ch == '>' {
            in_tag = false;
            let low = cur_tag.to_lowercase();
            if low.starts_with("/p")
                || low.starts_with("/h")
                || low.starts_with("br")
                || low.starts_with("/li")
                || low.starts_with("/div")
                || low.starts_with("/tr")
                || low.starts_with("/text:p")
                || low.starts_with("/text:h")
            {
                out.push('\n');
            }
        } else if !in_tag {
            out.push(ch);
        } else {
            cur_tag.push(ch);
        }
    }
    unescape_xml(&out)
}

fn extract_tag_texts(xml: &str, tag_open_prefix: &str, tag_close: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find(tag_open_prefix) {
        let after = &rest[pos + tag_open_prefix.len()..];
        // Handle `<tag>` or `<tag attr="...">` vs `<tagx>`
        let Some(gt) = after.find('>') else {
            break;
        };
        let header = &after[..gt];
        if !header.is_empty() && !header.starts_with(' ') && !header.starts_with('/') {
            rest = &after[gt..];
            continue;
        }
        if header.ends_with('/') {
            rest = &after[gt + 1..];
            continue;
        }
        let body_start = &after[gt + 1..];
        if let Some(end) = body_start.find(tag_close) {
            items.push(unescape_xml(&body_start[..end]));
            rest = &body_start[end + tag_close.len()..];
        } else {
            break;
        }
    }
    items
}

pub fn markdown_to_html(md: &str) -> String {
    let mut html = String::from("<div style='font-family: sans-serif; line-height: 1.55;'>");
    let mut in_code = false;
    for line in md.lines() {
        let trim = line.trim();
        if trim.starts_with("```") {
            if !in_code {
                html.push_str("<pre style='background:#181a1f; color:#e6edf3; padding:10px; border-radius:6px;'>");
                in_code = true;
            } else {
                html.push_str("</pre>");
                in_code = false;
            }
            continue;
        }
        if in_code {
            html.push_str(&escape_xml(line));
            html.push('\n');
            continue;
        }
        if let Some(h) = trim.strip_prefix("### ") {
            html.push_str(&format!("<h3>{}</h3>", escape_xml(h)));
        } else if let Some(h) = trim.strip_prefix("## ") {
            html.push_str(&format!("<h2>{}</h2>", escape_xml(h)));
        } else if let Some(h) = trim.strip_prefix("# ") {
            html.push_str(&format!("<h1>{}</h1>", escape_xml(h)));
        } else if let Some(li) = trim.strip_prefix("- ").or_else(|| trim.strip_prefix("* ")) {
            html.push_str(&format!("<div>&bull; {}</div>", inline_md_html(li)));
        } else if let Some(q) = trim.strip_prefix("> ") {
            html.push_str(&format!(
                "<blockquote style='border-left:3px solid #3daee9; padding-left:10px; opacity:0.85;'>{}</blockquote>",
                inline_md_html(q)
            ));
        } else if trim.is_empty() {
            html.push_str("<br/>");
        } else {
            html.push_str(&format!("<p style='margin:4px 0;'>{}</p>", inline_md_html(trim)));
        }
    }
    if in_code {
        html.push_str("</pre>");
    }
    html.push_str("</div>");
    html
}

fn inline_md_html(s: &str) -> String {
    let mut esc = escape_xml(s);
    // Simple **bold** and `code`
    while let (Some(a), Some(b)) = (esc.find("**"), None::<usize>) {
        let _ = (a, b);
        break;
    }
    let mut res = String::new();
    let parts: Vec<&str> = esc.split('`').collect();
    for (i, p) in parts.iter().enumerate() {
        if i % 2 == 1 {
            res.push_str(&format!("<code style='background:#2b303b; padding:1px 4px; border-radius:3px;'>{}</code>", p));
        } else {
            // Handle **bold**
            let bparts: Vec<&str> = p.split("**").collect();
            for (j, bp) in bparts.iter().enumerate() {
                if j % 2 == 1 {
                    res.push_str(&format!("<b>{}</b>", bp));
                } else {
                    res.push_str(bp);
                }
            }
        }
    }
    esc.clear();
    let _ = esc;
    res
}

fn plain_text_to_html(txt: &str) -> String {
    let mut html = String::from("<div style='font-family: sans-serif; line-height: 1.5;'>");
    for line in txt.lines() {
        if line.trim().is_empty() {
            html.push_str("<br/>");
        } else {
            html.push_str(&format!("<p style='margin:4px 0;'>{}</p>", escape_xml(line)));
        }
    }
    html.push_str("</div>");
    html
}

fn convert_with_soffice(src: &Path, dest: &Path, fmt: &str) -> Result<()> {
    let out_dir = dest.parent().unwrap_or_else(|| Path::new("/tmp"));
    let out = Command::new("soffice")
        .args(["--headless", "--convert-to", fmt, "--outdir"])
        .arg(out_dir)
        .arg(src)
        .output()
        .context("LibreOffice (soffice) not found")?;
    if !out.status.success() {
        anyhow::bail!("soffice conversion failed");
    }
    Ok(())
}

// ============================================================================
// Spreadsheets: XLSX / XLS / ODS / CSV / TSV
// ============================================================================

fn load_spreadsheet(path: &Path) -> Result<Vec<SpreadsheetSheet>> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    if ext == "csv" || ext == "tsv" {
        let sep = if ext == "tsv" { '\t' } else { ',' };
        let content = fs::read_to_string(path)?;
        let rows = parse_delimited(&content, sep);
        return Ok(vec![SpreadsheetSheet {
            name: "Sheet1".to_string(),
            rows,
        }]);
    }

    if ext == "xls" {
        let tmp_dir = std::env::temp_dir().join(format!("kaal_xls_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp_dir);
        let out = Command::new("soffice")
            .args(["--headless", "--convert-to", "xlsx", "--outdir"])
            .arg(&tmp_dir)
            .arg(path)
            .output();
        if let Ok(o) = out {
            if o.status.success() {
                let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("sheet");
                let converted = tmp_dir.join(format!("{}.xlsx", stem));
                if converted.exists() {
                    let res = load_xlsx(&converted);
                    let _ = fs::remove_dir_all(&tmp_dir);
                    return res;
                }
            }
        }
        anyhow::bail!("Legacy .xls requires LibreOffice (soffice) to convert");
    }

    if ext == "ods" {
        return load_ods(path);
    }

    load_xlsx(path)
}

fn parse_delimited(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let mut cols = Vec::new();
        let mut cur = String::new();
        let mut in_quotes = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '"' {
                if in_quotes && chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            } else if c == sep && !in_quotes {
                cols.push(cur.clone());
                cur.clear();
            } else {
                cur.push(c);
            }
        }
        cols.push(cur);
        rows.push(cols);
    }
    if rows.is_empty() {
        rows.push(vec!["".to_string(); 5]);
    }
    rows
}

fn write_delimited(path: &Path, sheets: &[SpreadsheetSheet], sep: char) -> Result<()> {
    let mut out = String::new();
    if let Some(sheet) = sheets.first() {
        for row in &sheet.rows {
            let line: Vec<String> = row
                .iter()
                .map(|cell| {
                    if cell.contains(sep) || cell.contains('"') || cell.contains('\n') {
                        format!("\"{}\"", cell.replace('"', "\"\""))
                    } else {
                        cell.clone()
                    }
                })
                .collect();
            out.push_str(&line.join(&sep.to_string()));
            out.push('\n');
        }
    }
    fs::write(path, out)?;
    Ok(())
}

fn load_xlsx(path: &Path) -> Result<Vec<SpreadsheetSheet>> {
    let file = fs::File::open(path)?;
    let mut archive = ZipArchive::new(file)?;

    // Read shared strings
    let mut shared_strings = Vec::new();
    if let Ok(mut ss_file) = archive.by_name("xl/sharedStrings.xml") {
        let mut xml = String::new();
        ss_file.read_to_string(&mut xml)?;
        for si in xml.split("<si").skip(1) {
            let t_parts = extract_tag_texts(si, "<t", "</t>");
            shared_strings.push(t_parts.join(""));
        }
    }

    // Collect sheet names from xl/workbook.xml
    let mut sheet_names = Vec::new();
    if let Ok(mut wb_file) = archive.by_name("xl/workbook.xml") {
        let mut xml = String::new();
        wb_file.read_to_string(&mut xml)?;
        for chunk in xml.split("<sheet ").skip(1) {
            if let Some(n) = extract_attr(chunk, "name") {
                sheet_names.push(unescape_xml(&n));
            }
        }
    }

    let mut sheet_files: Vec<String> = Vec::new();
    for i in 0..archive.len() {
        if let Ok(f) = archive.by_index(i) {
            let n = f.name().to_string();
            if n.starts_with("xl/worksheets/sheet") && n.ends_with(".xml") {
                sheet_files.push(n);
            }
        }
    }
    sheet_files.sort();

    let mut sheets = Vec::new();
    for (idx, sf) in sheet_files.iter().enumerate() {
        let mut f = archive.by_name(sf)?;
        let mut xml = String::new();
        f.read_to_string(&mut xml)?;
        let rows = parse_xlsx_sheet_xml(&xml, &shared_strings);
        let name = sheet_names
            .get(idx)
            .cloned()
            .unwrap_or_else(|| format!("Sheet{}", idx + 1));
        sheets.push(SpreadsheetSheet { name, rows });
    }

    if sheets.is_empty() {
        sheets.push(SpreadsheetSheet {
            name: "Sheet1".to_string(),
            rows: vec![vec!["".to_string(); 5]],
        });
    }
    Ok(sheets)
}

fn extract_attr(tag_slice: &str, attr: &str) -> Option<String> {
    let needle = format!("{}=\"", attr);
    let end_tag = tag_slice.find('>').unwrap_or(tag_slice.len());
    let head = &tag_slice[..end_tag];
    let pos = head.find(&needle)?;
    let rest = &head[pos + needle.len()..];
    let close = rest.find('"')?;
    Some(rest[..close].to_string())
}

fn col_ref_to_index(col_ref: &str) -> usize {
    let mut idx = 0usize;
    for ch in col_ref.chars() {
        if ch.is_ascii_alphabetic() {
            idx = idx * 26 + ((ch.to_ascii_uppercase() as usize) - ('A' as usize) + 1);
        } else {
            break;
        }
    }
    idx.saturating_sub(1)
}

fn index_to_col_ref(mut idx: usize) -> String {
    let mut s = String::new();
    loop {
        let rem = idx % 26;
        s.insert(0, (b'A' + rem as u8) as char);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    s
}

fn parse_xlsx_sheet_xml(xml: &str, shared: &[String]) -> Vec<Vec<String>> {
    let mut rows_map: Vec<Vec<String>> = Vec::new();
    let mut max_cols = 0usize;

    for row_chunk in xml.split("<row ").skip(1) {
        let end_row = row_chunk.find("</row>").unwrap_or(row_chunk.len());
        let row_body = &row_chunk[..end_row];
        let mut row_cells: Vec<(usize, String)> = Vec::new();
        let mut auto_col = 0usize;

        for cell in row_body.split("<c ").skip(1) {
            let end_c = cell.find("</c>").or_else(|| cell.find("/>")).unwrap_or(cell.len());
            let c_body = &cell[..end_c];
            let col_idx = extract_attr(c_body, "r")
                .map(|r| col_ref_to_index(&r))
                .unwrap_or(auto_col);
            auto_col = col_idx + 1;
            let c_type = extract_attr(c_body, "t").unwrap_or_default();

            let val = if c_type == "inlineStr" {
                extract_tag_texts(c_body, "<t", "</t>").join("")
            } else if let Some(v) = extract_tag_texts(c_body, "<v", "</v>").into_iter().next() {
                if c_type == "s" {
                    v.trim()
                        .parse::<usize>()
                        .ok()
                        .and_then(|i| shared.get(i).cloned())
                        .unwrap_or(v)
                } else {
                    v
                }
            } else {
                String::new()
            };

            max_cols = max_cols.max(col_idx + 1);
            row_cells.push((col_idx, val));
        }

        let mut line = vec![String::new(); max_cols.max(1)];
        for (c, v) in row_cells {
            if c >= line.len() {
                line.resize(c + 1, String::new());
            }
            line[c] = v;
        }
        rows_map.push(line);
    }

    for r in &mut rows_map {
        if r.len() < max_cols {
            r.resize(max_cols, String::new());
        }
    }
    if rows_map.is_empty() {
        rows_map.push(vec!["".to_string(); 5]);
    }
    rows_map
}

fn write_xlsx(path: &Path, sheets: &[SpreadsheetSheet]) -> Result<()> {
    let file = fs::File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let opt = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let sheets_slice = if sheets.is_empty() {
        vec![SpreadsheetSheet {
            name: "Sheet1".to_string(),
            rows: vec![vec![String::new()]],
        }]
    } else {
        sheets.to_vec()
    };

    // Build shared strings & workbook
    let mut shared_map: HashMap<String, usize> = HashMap::new();
    let mut shared_list: Vec<String> = Vec::new();
    for sh in &sheets_slice {
        for r in &sh.rows {
            for cell in r {
                if !cell.is_empty() && cell.parse::<f64>().is_err() && !shared_map.contains_key(cell) {
                    let id = shared_list.len();
                    shared_map.insert(cell.clone(), id);
                    shared_list.push(cell.clone());
                }
            }
        }
    }

    // [Content_Types].xml
    let mut ct = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
        <Override PartName=\"/xl/sharedStrings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml\"/>",
    );
    for idx in 0..sheets_slice.len() {
        ct.push_str(&format!(
            "<Override PartName=\"/xl/worksheets/sheet{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>",
            idx + 1
        ));
    }
    ct.push_str("</Types>");
    zip.start_file("[Content_Types].xml", opt)?;
    zip.write_all(ct.as_bytes())?;

    zip.start_file("_rels/.rels", opt)?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
        </Relationships>",
    )?;

    let mut wb = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets>",
    );
    let mut wb_rels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    );
    for (idx, sh) in sheets_slice.iter().enumerate() {
        wb.push_str(&format!(
            "<sheet name=\"{}\" sheetId=\"{}\" r:id=\"rId{}\"/>",
            escape_xml(&sh.name),
            idx + 1,
            idx + 1
        ));
        wb_rels.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{}.xml\"/>",
            idx + 1,
            idx + 1
        ));
    }
    wb.push_str("</sheets></workbook>");
    wb_rels.push_str(&format!(
        "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings\" Target=\"sharedStrings.xml\"/>",
        sheets_slice.len() + 1
    ));
    wb_rels.push_str("</Relationships>");

    zip.start_file("xl/workbook.xml", opt)?;
    zip.write_all(wb.as_bytes())?;
    zip.start_file("xl/_rels/workbook.xml.rels", opt)?;
    zip.write_all(wb_rels.as_bytes())?;

    let mut ss_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <sst xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" count=\"{}\" uniqueCount=\"{}\">",
        shared_list.len(),
        shared_list.len()
    );
    for s in &shared_list {
        ss_xml.push_str(&format!("<si><t xml:space=\"preserve\">{}</t></si>", escape_xml(s)));
    }
    ss_xml.push_str("</sst>");
    zip.start_file("xl/sharedStrings.xml", opt)?;
    zip.write_all(ss_xml.as_bytes())?;

    for (idx, sh) in sheets_slice.iter().enumerate() {
        let mut sxml = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
            <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>",
        );
        for (r_idx, row) in sh.rows.iter().enumerate() {
            sxml.push_str(&format!("<row r=\"{}\">", r_idx + 1));
            for (c_idx, val) in row.iter().enumerate() {
                if val.is_empty() {
                    continue;
                }
                let cell_ref = format!("{}{}", index_to_col_ref(c_idx), r_idx + 1);
                if val.parse::<f64>().is_ok() {
                    sxml.push_str(&format!("<c r=\"{}\"><v>{}</v></c>", cell_ref, val));
                } else if let Some(sid) = shared_map.get(val) {
                    sxml.push_str(&format!("<c r=\"{}\" t=\"s\"><v>{}</v></c>", cell_ref, sid));
                }
            }
            sxml.push_str("</row>");
        }
        sxml.push_str("</sheetData></worksheet>");
        zip.start_file(format!("xl/worksheets/sheet{}.xml", idx + 1), opt)?;
        zip.write_all(sxml.as_bytes())?;
    }

    zip.finish()?;
    Ok(())
}

fn load_ods(path: &Path) -> Result<Vec<SpreadsheetSheet>> {
    let file = fs::File::open(path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut xml = String::new();
    archive.by_name("content.xml")?.read_to_string(&mut xml)?;

    let mut sheets = Vec::new();
    for (idx, tbl) in xml.split("<table:table ").skip(1).enumerate() {
        let end_t = tbl.find("</table:table>").unwrap_or(tbl.len());
        let tbody = &tbl[..end_t];
        let name = extract_attr(tbl, "table:name")
            .unwrap_or_else(|| format!("Sheet{}", idx + 1));
        let mut rows = Vec::new();
        for row_chunk in tbody.split("<table:table-row").skip(1) {
            let end_r = row_chunk.find("</table:table-row>").unwrap_or(row_chunk.len());
            let rbody = &row_chunk[..end_r];
            let mut cols = Vec::new();
            for cell_chunk in rbody.split("<table:table-cell").skip(1) {
                let end_c = cell_chunk
                    .find("</table:table-cell>")
                    .unwrap_or(cell_chunk.len());
                let cbody = &cell_chunk[..end_c];
                let txt = extract_tag_texts(cbody, "<text:p", "</text:p>").join(" ");
                cols.push(txt);
            }
            if !cols.is_empty() {
                rows.push(cols);
            }
        }
        if rows.is_empty() {
            rows.push(vec![String::new(); 4]);
        }
        sheets.push(SpreadsheetSheet { name, rows });
    }
    if sheets.is_empty() {
        sheets.push(SpreadsheetSheet {
            name: "Sheet1".to_string(),
            rows: vec![vec![String::new(); 4]],
        });
    }
    Ok(sheets)
}

fn write_ods(path: &Path, sheets: &[SpreadsheetSheet]) -> Result<()> {
    let file = fs::File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let stored = FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let opt = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/vnd.oasis.opendocument.spreadsheet")?;

    zip.start_file("META-INF/manifest.xml", opt)?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
        <manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\">\
        <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"application/vnd.oasis.opendocument.spreadsheet\"/>\
        <manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>\
        </manifest:manifest>",
    )?;

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
        <office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" \
        xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" \
        xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" office:version=\"1.2\">\
        <office:body><office:spreadsheet>",
    );
    for sh in sheets {
        xml.push_str(&format!("<table:table table:name=\"{}\">", escape_xml(&sh.name)));
        for row in &sh.rows {
            xml.push_str("<table:table-row>");
            for cell in row {
                xml.push_str(&format!(
                    "<table:table-cell office:value-type=\"string\"><text:p>{}</text:p></table:table-cell>",
                    escape_xml(cell)
                ));
            }
            xml.push_str("</table:table-row>");
        }
        xml.push_str("</table:table>");
    }
    xml.push_str("</office:spreadsheet></office:body></office:document-content>");

    zip.start_file("content.xml", opt)?;
    zip.write_all(xml.as_bytes())?;
    zip.finish()?;
    Ok(())
}

// ============================================================================
// Documents: DOCX / DOC / ODT / RTF
// ============================================================================

fn load_document_text(path: &Path) -> Result<String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    if ext == "rtf" {
        let raw = fs::read_to_string(path)?;
        return Ok(strip_tags(&raw));
    }

    if ext == "doc" {
        let tmp_dir = std::env::temp_dir().join(format!("kaal_doc_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp_dir);
        if let Ok(out) = Command::new("soffice")
            .args(["--headless", "--convert-to", "docx", "--outdir"])
            .arg(&tmp_dir)
            .arg(path)
            .output()
        {
            if out.status.success() {
                let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("doc");
                let converted = tmp_dir.join(format!("{}.docx", stem));
                if converted.exists() {
                    let txt = load_docx_text(&converted);
                    let _ = fs::remove_dir_all(&tmp_dir);
                    return txt;
                }
            }
        }
        anyhow::bail!("Legacy binary .doc requires LibreOffice (soffice) to open");
    }

    if ext == "odt" {
        let file = fs::File::open(path)?;
        let mut archive = ZipArchive::new(file)?;
        let mut xml = String::new();
        archive.by_name("content.xml")?.read_to_string(&mut xml)?;
        let mut paras = Vec::new();
        for p in xml.split("<text:p").skip(1) {
            if let Some(gt) = p.find('>') {
                if let Some(end) = p[gt + 1..].find("</text:p>") {
                    paras.push(strip_tags(&p[gt + 1..gt + 1 + end]).trim().to_string());
                }
            }
        }
        return Ok(paras.join("\n\n"));
    }

    load_docx_text(path)
}

fn load_docx_text(path: &Path) -> Result<String> {
    let file = fs::File::open(path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut xml = String::new();
    archive.by_name("word/document.xml")?.read_to_string(&mut xml)?;

    let mut paragraphs = Vec::new();
    for p in xml.split("<w:p").skip(1) {
        if let Some(gt) = p.find('>') {
            let after_gt = &p[gt..];
            if !after_gt.starts_with('>') && !p.starts_with(' ') {
                continue; // skip <w:pPr>, <w:pStyle>, etc.
            }
            if let Some(end) = p.find("</w:p>") {
                let p_body = &p[gt + 1..end];
                let runs = extract_tag_texts(p_body, "<w:t", "</w:t>");
                paragraphs.push(runs.join(""));
            }
        }
    }
    Ok(paragraphs.join("\n"))
}

fn write_docx(path: &Path, text: &str) -> Result<()> {
    let file = fs::File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let opt = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("[Content_Types].xml", opt)?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
        </Types>",
    )?;

    zip.start_file("_rels/.rels", opt)?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
        </Relationships>",
    )?;

    let mut doc = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>",
    );
    for line in text.lines() {
        doc.push_str(&format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            escape_xml(line)
        ));
    }
    doc.push_str("</w:body></w:document>");

    zip.start_file("word/document.xml", opt)?;
    zip.write_all(doc.as_bytes())?;
    zip.finish()?;
    Ok(())
}

fn write_odt(path: &Path, text: &str) -> Result<()> {
    let file = fs::File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let stored = FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let opt = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/vnd.oasis.opendocument.text")?;

    zip.start_file("META-INF/manifest.xml", opt)?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
        <manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\">\
        <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"application/vnd.oasis.opendocument.text\"/>\
        <manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>\
        </manifest:manifest>",
    )?;

    let mut content = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
        <office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" \
        xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:version=\"1.2\">\
        <office:body><office:text>",
    );
    for line in text.lines() {
        content.push_str(&format!("<text:p>{}</text:p>", escape_xml(line)));
    }
    content.push_str("</office:text></office:body></office:document-content>");

    zip.start_file("content.xml", opt)?;
    zip.write_all(content.as_bytes())?;
    zip.finish()?;
    Ok(())
}

// ============================================================================
// Presentations: PPTX / PPT / ODP
// ============================================================================

fn load_presentation(path: &Path) -> Result<Vec<PresentationSlide>> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    if ext == "ppt" {
        let tmp_dir = std::env::temp_dir().join(format!("kaal_ppt_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp_dir);
        if let Ok(out) = Command::new("soffice")
            .args(["--headless", "--convert-to", "pptx", "--outdir"])
            .arg(&tmp_dir)
            .arg(path)
            .output()
        {
            if out.status.success() {
                let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("deck");
                let converted = tmp_dir.join(format!("{}.pptx", stem));
                if converted.exists() {
                    let slides = load_pptx(&converted);
                    let _ = fs::remove_dir_all(&tmp_dir);
                    return slides;
                }
            }
        }
        anyhow::bail!("Legacy .ppt requires LibreOffice (soffice) to open");
    }

    if ext == "odp" {
        let file = fs::File::open(path)?;
        let mut archive = ZipArchive::new(file)?;
        let mut xml = String::new();
        archive.by_name("content.xml")?.read_to_string(&mut xml)?;
        let mut slides = Vec::new();
        for (idx, page) in xml.split("<draw:page ").skip(1).enumerate() {
            let end = page.find("</draw:page>").unwrap_or(page.len());
            let body_xml = &page[..end];
            let texts = extract_tag_texts(body_xml, "<text:p", "</text:p>");
            let title = texts
                .first()
                .cloned()
                .unwrap_or_else(|| format!("Slide {}", idx + 1));
            let body = if texts.len() > 1 {
                texts[1..].join("\n")
            } else {
                String::new()
            };
            slides.push(PresentationSlide {
                index: idx + 1,
                title,
                body,
            });
        }
        if slides.is_empty() {
            slides.push(PresentationSlide {
                index: 1,
                title: "Slide 1".to_string(),
                body: String::new(),
            });
        }
        return Ok(slides);
    }

    load_pptx(path)
}

fn load_pptx(path: &Path) -> Result<Vec<PresentationSlide>> {
    let file = fs::File::open(path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut slide_files = Vec::new();
    for i in 0..archive.len() {
        if let Ok(f) = archive.by_index(i) {
            let n = f.name().to_string();
            if n.starts_with("ppt/slides/slide") && n.ends_with(".xml") {
                slide_files.push(n);
            }
        }
    }
    slide_files.sort_by_key(|n| {
        n.trim_start_matches("ppt/slides/slide")
            .trim_end_matches(".xml")
            .parse::<usize>()
            .unwrap_or(0)
    });

    let mut slides = Vec::new();
    for (idx, sf) in slide_files.iter().enumerate() {
        let mut xml = String::new();
        archive.by_name(sf)?.read_to_string(&mut xml)?;
        let mut paras = Vec::new();
        for p in xml.split("<a:p").skip(1) {
            if let Some(gt) = p.find('>') {
                if !p[gt..].starts_with('>') && !p.starts_with(' ') {
                    continue;
                }
                if let Some(end) = p.find("</a:p>") {
                    let runs = extract_tag_texts(&p[gt + 1..end], "<a:t", "</a:t>");
                    let line = runs.join("");
                    if !line.trim().is_empty() {
                        paras.push(line);
                    }
                }
            }
        }
        let title = paras
            .first()
            .cloned()
            .unwrap_or_else(|| format!("Slide {}", idx + 1));
        let body = if paras.len() > 1 {
            paras[1..].join("\n")
        } else {
            String::new()
        };
        slides.push(PresentationSlide {
            index: idx + 1,
            title,
            body,
        });
    }

    if slides.is_empty() {
        slides.push(PresentationSlide {
            index: 1,
            title: "Slide 1".to_string(),
            body: String::new(),
        });
    }
    Ok(slides)
}

fn write_pptx(path: &Path, slides: &[PresentationSlide]) -> Result<()> {
    let file = fs::File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let opt = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let slides_slice = if slides.is_empty() {
        vec![PresentationSlide {
            index: 1,
            title: "Slide 1".to_string(),
            body: String::new(),
        }]
    } else {
        slides.to_vec()
    };

    let mut ct = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/ppt/presentation.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml\"/>",
    );
    for idx in 0..slides_slice.len() {
        ct.push_str(&format!(
            "<Override PartName=\"/ppt/slides/slide{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>",
            idx + 1
        ));
    }
    ct.push_str("</Types>");
    zip.start_file("[Content_Types].xml", opt)?;
    zip.write_all(ct.as_bytes())?;

    zip.start_file("_rels/.rels", opt)?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"ppt/presentation.xml\"/>\
        </Relationships>",
    )?;

    let mut pres = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <p:presentation xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><p:sldIdLst>",
    );
    let mut prels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    );
    for idx in 0..slides_slice.len() {
        pres.push_str(&format!("<p:sldId id=\"{}\" r:id=\"rId{}\"/>", 256 + idx, idx + 1));
        prels.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide\" Target=\"slides/slide{}.xml\"/>",
            idx + 1,
            idx + 1
        ));
    }
    pres.push_str("</p:sldIdLst><p:sldSz cx=\"9144000\" cy=\"6858000\"/></p:presentation>");
    prels.push_str("</Relationships>");

    zip.start_file("ppt/presentation.xml", opt)?;
    zip.write_all(pres.as_bytes())?;
    zip.start_file("ppt/_rels/presentation.xml.rels", opt)?;
    zip.write_all(prels.as_bytes())?;

    for (idx, sl) in slides_slice.iter().enumerate() {
        let mut body_paras = String::new();
        for line in sl.body.lines() {
            body_paras.push_str(&format!(
                "<a:p><a:r><a:rPr lang=\"en-US\" sz=\"2000\"/><a:t>{}</a:t></a:r></a:p>",
                escape_xml(line)
            ));
        }
        if body_paras.is_empty() {
            body_paras.push_str("<a:p><a:endParaRPr lang=\"en-US\"/></a:p>");
        }
        let sxml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
            <p:sld xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\
            <p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>\
            <p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Title\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>\
            <p:spPr><a:xfrm><a:off x=\"457200\" y=\"300000\"/><a:ext cx=\"8229600\" cy=\"900000\"/></a:xfrm></p:spPr>\
            <p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\" sz=\"3200\" b=\"1\"/><a:t>{}</a:t></a:r></a:p></p:txBody></p:sp>\
            <p:sp><p:nvSpPr><p:cNvPr id=\"3\" name=\"Content\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>\
            <p:spPr><a:xfrm><a:off x=\"457200\" y=\"1400000\"/><a:ext cx=\"8229600\" cy=\"4800000\"/></a:xfrm></p:spPr>\
            <p:txBody><a:bodyPr/><a:lstStyle/>{}</p:txBody></p:sp>\
            </p:spTree></p:cSld></p:sld>",
            escape_xml(&sl.title),
            body_paras
        );
        zip.start_file(format!("ppt/slides/slide{}.xml", idx + 1), opt)?;
        zip.write_all(sxml.as_bytes())?;
    }

    zip.finish()?;
    Ok(())
}

fn write_odp(path: &Path, slides: &[PresentationSlide]) -> Result<()> {
    let file = fs::File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let stored = FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let opt = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/vnd.oasis.opendocument.presentation")?;
    zip.start_file("META-INF/manifest.xml", opt)?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
        <manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\">\
        <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"application/vnd.oasis.opendocument.presentation\"/>\
        <manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>\
        </manifest:manifest>",
    )?;

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
        <office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" \
        xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" \
        xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:version=\"1.2\">\
        <office:body><office:presentation>",
    );
    for (idx, sl) in slides.iter().enumerate() {
        xml.push_str(&format!("<draw:page draw:name=\"page{}\"><draw:frame><draw:text-box>", idx + 1));
        xml.push_str(&format!("<text:p>{}</text:p>", escape_xml(&sl.title)));
        for line in sl.body.lines() {
            xml.push_str(&format!("<text:p>{}</text:p>", escape_xml(line)));
        }
        xml.push_str("</draw:text-box></draw:frame></draw:page>");
    }
    xml.push_str("</office:presentation></office:body></office:document-content>");
    zip.start_file("content.xml", opt)?;
    zip.write_all(xml.as_bytes())?;
    zip.finish()?;
    Ok(())
}

// ============================================================================
// EPUB Reader & Chapter Editor
// ============================================================================

fn load_epub(path: &Path) -> Result<(String, Vec<EpubChapter>)> {
    let file = fs::File::open(path)?;
    let mut archive = ZipArchive::new(file)?;

    // Collect HTML/XHTML files sorted sensibly or via OPF spine
    let mut opf_path = None;
    if let Ok(mut cont) = archive.by_name("META-INF/container.xml") {
        let mut cxml = String::new();
        cont.read_to_string(&mut cxml)?;
        if let Some(p) = extract_attr(&cxml.split("full-path=").nth(1).unwrap_or(""), "full-path") {
            opf_path = Some(p);
        } else if let Some(rest) = cxml.split("full-path=\"").nth(1) {
            if let Some(end) = rest.find('"') {
                opf_path = Some(rest[..end].to_string());
            }
        }
    }

    let mut book_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("EPUB Book")
        .to_string();
    let mut spine_hrefs: Vec<String> = Vec::new();

    if let Some(ref opf) = opf_path {
        let opf_dir = Path::new(opf)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        if let Ok(mut opf_file) = archive.by_name(opf) {
            let mut oxml = String::new();
            opf_file.read_to_string(&mut oxml)?;
            if let Some(t) = extract_tag_texts(&oxml, "<dc:title", "</dc:title>").into_iter().next() {
                if !t.trim().is_empty() {
                    book_title = t.trim().to_string();
                }
            }
            let mut id_to_href: HashMap<String, String> = HashMap::new();
            for item in oxml.split("<item ").skip(1) {
                if let (Some(id), Some(href)) = (extract_attr(item, "id"), extract_attr(item, "href")) {
                    let full = if opf_dir.is_empty() {
                        href
                    } else {
                        format!("{}/{}", opf_dir, href)
                    };
                    id_to_href.insert(id, full);
                }
            }
            for iref in oxml.split("<itemref ").skip(1) {
                if let Some(idref) = extract_attr(iref, "idref") {
                    if let Some(href) = id_to_href.get(&idref) {
                        spine_hrefs.push(href.clone());
                    }
                }
            }
        }
    }

    if spine_hrefs.is_empty() {
        for i in 0..archive.len() {
            if let Ok(f) = archive.by_index(i) {
                let n = f.name().to_string();
                if n.ends_with(".xhtml") || n.ends_with(".html") || n.ends_with(".htm") {
                    spine_hrefs.push(n);
                }
            }
        }
        spine_hrefs.sort();
    }

    let mut chapters = Vec::new();
    for (idx, href) in spine_hrefs.iter().enumerate() {
        if let Ok(mut cf) = archive.by_name(href) {
            let mut raw = String::new();
            let _ = cf.read_to_string(&mut raw);
            let title = extract_tag_texts(&raw, "<title", "</title>")
                .into_iter()
                .next()
                .filter(|s| !s.trim().is_empty())
                .or_else(|| {
                    extract_tag_texts(&raw, "<h1", "</h1>")
                        .into_iter()
                        .next()
                        .map(|h| strip_tags(&h))
                })
                .unwrap_or_else(|| format!("Chapter {}", idx + 1));
            let text = strip_tags(&raw).trim().to_string();
            chapters.push(EpubChapter {
                index: idx + 1,
                title,
                href: href.clone(),
                text,
                html: raw,
            });
        }
    }

    if chapters.is_empty() {
        chapters.push(EpubChapter {
            index: 1,
            title: "Chapter 1".to_string(),
            href: "chapter1.xhtml".to_string(),
            text: String::new(),
            html: String::new(),
        });
    }

    let meta = format!("{} • {} chapter(s)", book_title, chapters.len());
    Ok((meta, chapters))
}

fn save_epub_chapters(path: &Path, chapters: &[EpubChapter]) -> Result<()> {
    // Preserve non-chapter assets from existing EPUB while updating chapter HTML/XHTML
    let orig_bytes = fs::read(path)?;
    let reader = std::io::Cursor::new(orig_bytes);
    let mut orig_zip = ZipArchive::new(reader)?;

    let chapter_map: HashMap<String, String> = chapters
        .iter()
        .map(|c| {
            let xhtml = format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
                <html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{}</title></head><body>\
                <h1>{}</h1>\
                {}</body></html>",
                escape_xml(&c.title),
                escape_xml(&c.title),
                c.text
                    .lines()
                    .map(|l| format!("<p>{}</p>", escape_xml(l)))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            (c.href.clone(), xhtml)
        })
        .collect();

    let tmp_path = path.with_extension("epub.tmp");
    {
        let out_file = fs::File::create(&tmp_path)?;
        let mut out_zip = ZipWriter::new(out_file);
        for i in 0..orig_zip.len() {
            let mut entry = orig_zip.by_index(i)?;
            let name = entry.name().to_string();
            let opt = if name == "mimetype" {
                FileOptions::default().compression_method(zip::CompressionMethod::Stored)
            } else {
                FileOptions::default().compression_method(zip::CompressionMethod::Deflated)
            };
            out_zip.start_file(&name, opt)?;
            if let Some(updated) = chapter_map.get(&name) {
                out_zip.write_all(updated.as_bytes())?;
            } else {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf)?;
                out_zip.write_all(&buf)?;
            }
        }
        out_zip.finish()?;
    }
    fs::rename(&tmp_path, path)?;
    Ok(())
}


pub fn extract_video_frame(src: &Path, time_sec: f64) -> String {
    let out = std::env::temp_dir().join(format!(
        "kaal_vid_frame_{}_{}.png",
        std::process::id(),
        (time_sec * 100.0).round() as i64
    ));
    let ss = format!("{:.3}", time_sec.max(0.0));
    if let Ok(st) = Command::new("ffmpeg")
        .args(["-y", "-ss", &ss, "-i"])
        .arg(src)
        .args(["-vframes", "1", "-q:v", "2"])
        .arg(&out)
        .output()
    {
        if st.status.success() && out.exists() {
            return out.to_string_lossy().to_string();
        }
    }
    String::new()
}

pub fn extract_video_strip(src: &Path, duration_sec: f64, count: usize) -> Vec<String> {
    let mut frames = Vec::new();
    let n = count.clamp(2, 8);
    let dur = duration_sec.max(0.5);
    for i in 0..n {
        let t = (dur * (i as f64 + 0.5) / (n as f64)).max(0.0);
        let f = extract_video_frame(src, t);
        if !f.is_empty() {
            frames.push(f);
        }
    }
    frames
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_studio_roundtrips_xlsx_docx_pptx_image() {
        let dir = std::env::temp_dir().join(format!("kaal_studio_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);

        // 1. XLSX roundtrip
        let xlsx = dir.join("test.xlsx");
        let sheets = vec![SpreadsheetSheet {
            name: "Metrics".to_string(),
            rows: vec![
                vec!["Tool".to_string(), "Score".to_string()],
                vec!["Studio".to_string(), "100".to_string()],
            ],
        }];
        write_xlsx(&xlsx, &sheets).expect("write_xlsx");
        let loaded_sheets = load_spreadsheet(&xlsx).expect("load_spreadsheet");
        assert_eq!(loaded_sheets[0].rows[0][0], "Tool");
        assert_eq!(loaded_sheets[0].rows[1][1], "100");

        // 2. DOCX & ODT roundtrip
        let docx = dir.join("doc.docx");
        write_docx(&docx, "Hello KaaL\nSecond line").expect("write_docx");
        let doc_txt = load_document_text(&docx).expect("load_docx");
        assert!(doc_txt.contains("Hello KaaL"));

        let odt = dir.join("doc.odt");
        write_odt(&odt, "ODT Heading\nParagraph body").expect("write_odt");
        let odt_txt = load_document_text(&odt).expect("load_odt");
        assert!(odt_txt.contains("ODT Heading"));

        // 3. PPTX roundtrip
        let pptx = dir.join("deck.pptx");
        let slides = vec![PresentationSlide {
            index: 1,
            title: "Launch".to_string(),
            body: "Multi-OS Explorer".to_string(),
        }];
        write_pptx(&pptx, &slides).expect("write_pptx");
        let loaded_slides = load_presentation(&pptx).expect("load_pptx");
        assert_eq!(loaded_slides[0].title, "Launch");
        assert!(loaded_slides[0].body.contains("Multi-OS Explorer"));

        // 4. Image edit test (PNG create -> rotate/grayscale -> save)
        let img_src = dir.join("in.png");
        let img_out = dir.join("out.png");
        let rgba = image::RgbaImage::from_pixel(32, 16, image::Rgba([40, 160, 240, 255]));
        rgba.save(&img_src).expect("save png");
        let msg = process_image_edit(&img_src, &img_out, None, 10, 5.0, 0.0, 90, false, false, true, false)
            .expect("process_image_edit");
        assert!(msg.contains("Saved image to"));
        assert_eq!(image::image_dimensions(&img_out).expect("dims"), (16, 32));

        // 5. Markdown HTML & payload roundtrip test
        let html = markdown_to_html("# Heading\n- item **bold**");
        assert!(html.contains("<h1>Heading</h1>"));
        assert!(html.contains("<b>bold</b>"));

        let md_file = dir.join("notes.md");
        let payload = StudioPayload {
            kind: "markdown".to_string(),
            title: "notes.md".to_string(),
            path: md_file.to_string_lossy().to_string(),
            text_content: "# Studio Test\n\nAll good.".to_string(),
            html_preview: String::new(),
            sheets: Vec::new(),
            slides: Vec::new(),
            chapters: Vec::new(),
            meta: String::new(),
            error: String::new(),
        };
        let payload_json = serde_json::to_string(&payload).expect("serialize");
        let save_msg = save_studio_payload(&md_file, &payload_json).expect("save markdown");
        assert!(save_msg.contains("Saved"));
        let doc = open_in_studio(&md_file);
        assert_eq!(doc.kind, "markdown");
        assert!(doc.html_preview.contains("<h1>Studio Test</h1>"));

        let _ = fs::remove_dir_all(&dir);
    }
}
