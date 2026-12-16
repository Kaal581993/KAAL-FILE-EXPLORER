//! Auto-Updater & Background Update Checker Daemon for KaaL File Explorer
//!
//! Queries GitHub Releases (`releases/latest`, ignoring drafts & prereleases),
//! verifies SHA-256 checksums against `SHA256SUMS.txt`, and performs safe
//! atomic updates into the active install prefix (`~/.local` or `/usr/local`).

use anyhow::{anyhow, Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const GITHUB_OWNER: &str = "Kaal581993";
pub const GITHUB_REPO: &str = "KAAL-FILE-EXPLORER";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub tag_name: String,
    pub update_available: bool,
    pub release_url: String,
    pub release_notes: String,
    pub published_at: String,
    pub download_url: String,
    pub asset_name: String,
    pub checksums_url: String,
    pub checked_at: i64,
    pub status_message: String,
    #[serde(default)]
    pub installed_version: String,
    #[serde(default)]
    pub restart_required: bool,
}

/// Parse a semantic version string (`v2.3.0`, `2.3.0`, etc.).
/// Returns `None` for prerelease suffixes (`-alpha`, `-rc1`, etc.) so only stable
/// releases are treated as update targets.
pub fn parse_stable_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() || trimmed.contains('-') || trimmed.contains('+') {
        return None;
    }
    let mut parts = trimmed.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Returns `true` iff `candidate` is a valid stable semver strictly newer than `current`.
pub fn is_newer_stable_version(current: &str, candidate: &str) -> bool {
    let Some(cur) = parse_stable_semver(current) else {
        return false;
    };
    let Some(cand) = parse_stable_semver(candidate) else {
        return false;
    };
    cand > cur
}

pub fn update_state_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "kaal", "file-explorer") {
        proj.data_local_dir().join("update_state.json")
    } else {
        PathBuf::from("update_state.json")
    }
}

pub fn load_update_state() -> UpdateCheckResult {
    let path = update_state_path();
    if let Ok(raw) = std::fs::read_to_string(&path) {
        if let Ok(mut state) = serde_json::from_str::<UpdateCheckResult>(&raw) {
            state.current_version = env!("CARGO_PKG_VERSION").to_string();
            return state;
        }
    }
    UpdateCheckResult {
        current_version: env!("CARGO_PKG_VERSION").to_string(),
        latest_version: env!("CARGO_PKG_VERSION").to_string(),
        status_message: "Not checked yet".to_string(),
        ..Default::default()
    }
}

pub fn save_update_state(state: &UpdateCheckResult) -> Result<()> {
    let path = update_state_path();
    let json = serde_json::to_string_pretty(state)?;
    crate::utils::write_if_changed(&path, json.as_bytes())?;
    Ok(())
}

pub fn select_platform_asset<'a>(
    assets: &'a [ReleaseAsset],
    os: &str,
    arch: &str,
) -> Option<&'a ReleaseAsset> {
    match os {
        "linux" => {
            if arch == "x86_64" {
                assets
                    .iter()
                    .find(|a| a.name.ends_with("-linux-x86_64.tar.gz"))
                    .or_else(|| assets.iter().find(|a| a.name.ends_with(".tar.gz")))
                    .or_else(|| assets.iter().find(|a| a.name.ends_with(".AppImage")))
            } else {
                assets
                    .iter()
                    .find(|a| a.name.contains(arch) && a.name.ends_with(".tar.gz"))
                    .or_else(|| assets.iter().find(|a| a.name.ends_with(".tar.gz")))
            }
        }
        "windows" => assets
            .iter()
            .find(|a| a.name.ends_with("-windows-x86_64.zip"))
            .or_else(|| assets.iter().find(|a| a.name.ends_with(".zip"))),
        "macos" => assets
            .iter()
            .find(|a| a.name.ends_with(".dmg")),
        _ => None,
    }
}

pub fn parse_latest_release_json(
    json: &str,
    current_version: &str,
    os: &str,
    arch: &str,
) -> Result<UpdateCheckResult> {
    let rel: GitHubRelease =
        serde_json::from_str(json).context("Failed to parse GitHub release JSON")?;
    let now = chrono::Utc::now().timestamp();

    if rel.draft || rel.prerelease {
        return Ok(UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: current_version.to_string(),
            tag_name: rel.tag_name,
            update_available: false,
            checked_at: now,
            status_message: "Latest release is a draft or prerelease; skipping".to_string(),
            ..Default::default()
        });
    }

    let latest_ver = rel.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    let update_available = is_newer_stable_version(current_version, &latest_ver);
    let selected = select_platform_asset(&rel.assets, os, arch);
    let checksums = rel
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"));

    let status_message = if update_available {
        format!("Update available: v{} -> v{}", current_version, latest_ver)
    } else {
        format!("Up to date (v{})", current_version)
    };

    Ok(UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: latest_ver,
        tag_name: rel.tag_name,
        update_available,
        release_url: rel.html_url,
        release_notes: rel.body,
        published_at: rel.published_at,
        download_url: selected
            .map(|a| a.browser_download_url.clone())
            .unwrap_or_default(),
        asset_name: selected.map(|a| a.name.clone()).unwrap_or_default(),
        checksums_url: checksums
            .map(|a| a.browser_download_url.clone())
            .unwrap_or_default(),
        checked_at: now,
        status_message,
        installed_version: String::new(),
        restart_required: false,
    })
}

pub fn compute_file_sha256(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{:02x}", b)).collect())
}

pub fn verify_sha256_against_sums_file(
    file_path: &Path,
    asset_name: &str,
    sums_content: &str,
) -> Result<()> {
    let expected = sums_content
        .lines()
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            let hash = parts.next()?;
            let name = parts.next()?.trim_start_matches('*');
            if name == asset_name {
                Some(hash.to_ascii_lowercase())
            } else {
                None
            }
        })
        .ok_or_else(|| anyhow!("No SHA-256 entry found for {} in SHA256SUMS.txt", asset_name))?;

    let actual = compute_file_sha256(file_path)?;
    if actual != expected {
        return Err(anyhow!(
            "SHA-256 mismatch for {}: expected {}, got {}",
            asset_name,
            expected,
            actual
        ));
    }
    Ok(())
}

pub fn fetch_latest_stable_release_sync(current_version: &str) -> Result<UpdateCheckResult> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        GITHUB_OWNER, GITHUB_REPO
    );
    let ua = format!("kaaal-file-explorer/{}", current_version);
    let out = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "20",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {}", ua),
            &url,
        ])
        .output()
        .context("Failed to execute curl for update check")?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(anyhow!("GitHub release check failed: {}", err));
    }

    let body = String::from_utf8(out.stdout).context("Invalid UTF-8 in GitHub response")?;
    let res = parse_latest_release_json(
        &body,
        current_version,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )?;
    let _ = save_update_state(&res);
    Ok(res)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else {
            if let Some(p) = target.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

fn atomic_install_file(src: &Path, dst: &Path, mode: u32) -> Result<()> {
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = dst.with_extension("tmp_update");
    std::fs::copy(src, &tmp)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode))?;
    }
    std::fs::rename(&tmp, dst)?;
    Ok(())
}

fn find_extracted_root(extract_dir: &Path) -> Result<PathBuf> {
    if extract_dir.join("bin").is_dir() {
        return Ok(extract_dir.to_path_buf());
    }
    for entry in std::fs::read_dir(extract_dir)? {
        let p = entry?.path();
        if p.is_dir() && p.join("bin").is_dir() {
            return Ok(p);
        }
    }
    Err(anyhow!("Invalid release archive layout: missing bin/ directory"))
}

/// Installs an extracted release tarball (`kaaal-file-explorer-<ver>-linux-x86_64.tar.gz`)
/// into `install_prefix` (e.g. `~/.local`).
pub fn install_tarball_to_prefix(archive_path: &Path, install_prefix: &Path) -> Result<String> {
    let stage = std::env::temp_dir().join(format!(
        "kaaal_update_stage_{}_{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    ));
    std::fs::create_dir_all(&stage)?;

    let tar_out = Command::new("tar")
        .args(["-xzf"])
        .arg(archive_path)
        .arg("-C")
        .arg(&stage)
        .output()
        .context("Failed to invoke tar")?;
    if !tar_out.status.success() {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(anyhow!(
            "Failed to extract update archive: {}",
            String::from_utf8_lossy(&tar_out.stderr)
        ));
    }

    let root = match find_extracted_root(&stage) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(e);
        }
    };

    let bin_src = root.join("bin/kaaal-file-explorer-bin");
    let wrapper_src = root.join("bin/kaaal-file-explorer");
    if !bin_src.is_file() || !wrapper_src.is_file() {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(anyhow!("Release archive missing executable binaries"));
    }

    atomic_install_file(
        &bin_src,
        &install_prefix.join("bin/kaaal-file-explorer-bin"),
        0o755,
    )?;
    atomic_install_file(
        &wrapper_src,
        &install_prefix.join("bin/kaaal-file-explorer"),
        0o755,
    )?;

    let qml_src = root.join("share/kaaal-file-explorer/qml");
    if qml_src.is_dir() {
        copy_dir_recursive(&qml_src, &install_prefix.join("share/kaaal-file-explorer/qml"))?;
    }

    let icons_src = root.join("share/icons/hicolor");
    if icons_src.is_dir() {
        copy_dir_recursive(&icons_src, &install_prefix.join("share/icons/hicolor"))?;
    }

    let desktop_src = root.join("share/applications/kaaal-file-explorer.desktop");
    if desktop_src.is_file() {
        let mut desktop = std::fs::read_to_string(&desktop_src)?;
        let exec_target = install_prefix.join("bin/kaaal-file-explorer");
        desktop = desktop.replace(
            "Exec=kaaal-file-explorer",
            &format!("Exec={}", exec_target.display()),
        );
        let dst = install_prefix.join("share/applications/kaaal-file-explorer.desktop");
        if let Some(p) = dst.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(&dst, desktop)?;
    }

    let _ = std::fs::remove_dir_all(&stage);
    let _ = Command::new("kbuildsycoca6").output();
    Ok(format!(
        "Installed update cleanly to {}",
        install_prefix.display()
    ))
}

pub fn preferred_install_prefix(current_exe: Option<&Path>) -> PathBuf {
    let home = directories::UserDirs::new()
        .map(|u| u.home_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    let user_local = home.join(".local");

    if let Some(exe) = current_exe {
        if exe.starts_with(&user_local) {
            return user_local;
        }
        if let Some(bin_dir) = exe.parent() {
            if let Some(prefix) = bin_dir.parent() {
                // Only write directly to system prefix if current user can write there.
                let probe = bin_dir.join(".kaaal_write_probe");
                if std::fs::write(&probe, b"").is_ok() {
                    let _ = std::fs::remove_file(&probe);
                    return prefix.to_path_buf();
                }
            }
        }
    }
    user_local
}

pub fn download_and_install_update_sync(
    check: &UpdateCheckResult,
    current_exe: Option<&Path>,
) -> Result<String> {
    if !check.update_available || check.download_url.is_empty() {
        return Err(anyhow!("No downloadable stable update is available"));
    }

    if std::env::consts::OS != "linux" || !check.asset_name.ends_with(".tar.gz") {
        return Err(anyhow!(
            "Automatic in-place installation supports Linux .tar.gz releases; download manually from {}",
            check.release_url
        ));
    }

    let tmp_dir = std::env::temp_dir().join(format!("kaaal_dl_{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir)?;
    let archive_path = tmp_dir.join(&check.asset_name);

    let dl = Command::new("curl")
        .args(["-fsSL", "--connect-timeout", "15", "--max-time", "180", "-o"])
        .arg(&archive_path)
        .arg(&check.download_url)
        .output()
        .context("Failed to run curl to download update")?;
    if !dl.status.success() {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return Err(anyhow!(
            "Failed to download {}: {}",
            check.asset_name,
            String::from_utf8_lossy(&dl.stderr)
        ));
    }

    if !check.checksums_url.is_empty() {
        let sums_path = tmp_dir.join("SHA256SUMS.txt");
        let sums_dl = Command::new("curl")
            .args(["-fsSL", "--connect-timeout", "10", "--max-time", "30", "-o"])
            .arg(&sums_path)
            .arg(&check.checksums_url)
            .output();
        if let Ok(out) = sums_dl {
            if out.status.success() {
                let content = std::fs::read_to_string(&sums_path)?;
                if let Err(e) =
                    verify_sha256_against_sums_file(&archive_path, &check.asset_name, &content)
                {
                    let _ = std::fs::remove_dir_all(&tmp_dir);
                    return Err(e);
                }
            }
        }
    }

    let prefix = preferred_install_prefix(current_exe);
    let msg = install_tarball_to_prefix(&archive_path, &prefix);
    let _ = std::fs::remove_dir_all(&tmp_dir);

    let summary = msg?;
    let mut state = check.clone();
    state.installed_version = check.latest_version.clone();
    state.restart_required = true;
    state.status_message = format!(
        "Updated to v{} ({}). Restart KaaL File Explorer to apply.",
        check.latest_version, summary
    );
    let _ = save_update_state(&state);
    Ok(state.status_message)
}

pub fn send_desktop_notification(title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .args(["-a", "KaaL File Explorer", "-i", "kaaal-file-explorer", title, body])
        .output();
}

/// Synchronizes a systemd user service (`~/.config/systemd/user/kaaal-file-explorer-updater.service`)
/// for the background update checker daemon when running on Linux with systemd.
pub fn sync_systemd_updater_unit(enabled: bool, exe_path: &Path) -> Result<()> {
    #[cfg(target_os = "linux")]
    {
        let Some(home) = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf()) else {
            return Ok(());
        };
        let unit_dir = home.join(".config/systemd/user");
        std::fs::create_dir_all(&unit_dir)?;
        let unit_path = unit_dir.join("kaaal-file-explorer-updater.service");
        let unit_content = format!(
            "[Unit]\n\
             Description=KaaL File Explorer Background Update Checker Daemon\n\
             After=network-online.target\n\n\
             [Service]\n\
             Type=simple\n\
             ExecStart={} --update-daemon\n\
             Restart=on-failure\n\
             RestartSec=30\n\n\
             [Install]\n\
             WantedBy=default.target\n",
            exe_path.display()
        );
        crate::utils::write_if_changed(&unit_path, unit_content.as_bytes())?;
        let _ = Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .output();
        if enabled {
            let _ = Command::new("systemctl")
                .args(["--user", "enable", "--now", "kaaal-file-explorer-updater.service"])
                .output();
        } else {
            let _ = Command::new("systemctl")
                .args(["--user", "disable", "--now", "kaaal-file-explorer-updater.service"])
                .output();
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (enabled, exe_path);
    }
    Ok(())
}

/// Performs one update check (and optional auto-install) respecting `AppConfig.update`.
pub fn perform_configured_update_cycle(
    config: &crate::core::AppConfig,
    force_check: bool,
    apply_override: Option<bool>,
) -> Result<UpdateCheckResult> {
    if !force_check && !config.update.auto_check_updates {
        let mut st = load_update_state();
        st.status_message = "Automatic update checks are disabled in Preferences".to_string();
        return Ok(st);
    }

    let current = env!("CARGO_PKG_VERSION");
    let mut res = fetch_latest_stable_release_sync(current)?;

    if res.update_available
        && !config.update.skipped_version.is_empty()
        && res.latest_version == config.update.skipped_version
        && !force_check
    {
        res.status_message = format!("Skipped v{} per user preference", res.latest_version);
        let _ = save_update_state(&res);
        return Ok(res);
    }

    let should_apply = apply_override.unwrap_or(config.update.auto_update_enabled);
    if res.update_available && should_apply {
        let exe = std::env::current_exe().ok();
        match download_and_install_update_sync(&res, exe.as_deref()) {
            Ok(msg) => {
                res.installed_version = res.latest_version.clone();
                res.restart_required = true;
                res.status_message = msg.clone();
                send_desktop_notification(
                    &format!("KaaL File Explorer v{} Installed", res.latest_version),
                    "Restart KaaL File Explorer to use the new release.",
                );
            }
            Err(e) => {
                res.status_message = format!(
                    "Update v{} found, auto-install failed: {}",
                    res.latest_version, e
                );
                let _ = save_update_state(&res);
            }
        }
    } else if res.update_available && !force_check {
        send_desktop_notification(
            &format!("KaaL File Explorer v{} Available", res.latest_version),
            "Open Preferences -> Updates to install the new stable release.",
        );
    }

    Ok(res)
}

/// Runs the standalone headless update checker daemon loop (`--update-daemon`).
pub async fn run_update_daemon(config_path: Option<String>) -> Result<()> {
    tracing::info!(
        "Starting KaaL File Explorer update daemon (current v{})",
        env!("CARGO_PKG_VERSION")
    );

    loop {
        let cfg = crate::core::AppConfig::load(config_path.as_deref())
            .await
            .unwrap_or_default();

        if !cfg.update.update_daemon_enabled {
            tracing::info!("Update daemon disabled in config; sleeping 5m before re-check");
            tokio::time::sleep(std::time::Duration::from_secs(300)).await;
            continue;
        }

        let interval_secs = (cfg.update.update_check_interval_hours.max(1) as i64) * 3600;
        let state = load_update_state();
        let now = chrono::Utc::now().timestamp();
        let elapsed = now.saturating_sub(state.checked_at);

        if state.checked_at == 0 || elapsed >= interval_secs {
            let cfg_clone = cfg.clone();
            let res = tokio::task::spawn_blocking(move || {
                perform_configured_update_cycle(&cfg_clone, false, None)
            })
            .await;
            match res {
                Ok(Ok(r)) => tracing::info!("Update daemon cycle: {}", r.status_message),
                Ok(Err(e)) => tracing::warn!("Update daemon check failed: {}", e),
                Err(e) => tracing::warn!("Update daemon task panicked: {}", e),
            }
        }

        let sleep_secs = if state.checked_at == 0 {
            interval_secs as u64
        } else {
            (interval_secs - elapsed).clamp(60, 3600) as u64
        };
        tokio::time::sleep(std::time::Duration::from_secs(sleep_secs)).await;
    }
}
