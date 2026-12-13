//! Cross-platform HDD, SSD, USB & SD/MMC drive detection, mount/unmount,
//! NTFS auto-access handling, and automated error diagnostics.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DrivePartition {
    pub name: String,
    pub label: String,
    pub device_path: String,
    pub parent_disk: String,
    pub mount_point: String,
    pub fs_type: String,
    pub size_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub size_text: String,
    pub space_text: String,
    pub drive_kind: String, // "nvme" | "hdd" | "usb" | "sd" | "optical" | "other"
    pub is_removable: bool,
    pub is_sd_card: bool,
    pub is_mounted: bool,
    pub is_ntfs: bool,
    pub read_only: bool,
    pub model: String,
    pub uuid: String,
    pub health_status: String,
    pub diagnostic_hint: String,
}

#[cfg(target_os = "linux")]
#[derive(Debug, Deserialize)]
struct LsblkOutput {
    #[serde(default)]
    blockdevices: Vec<LsblkNode>,
}

#[cfg(target_os = "linux")]
#[derive(Debug, Deserialize)]
struct LsblkNode {
    name: Option<String>,
    kname: Option<String>,
    label: Option<String>,
    fstype: Option<String>,
    size: Option<serde_json::Value>,
    fsused: Option<serde_json::Value>,
    fsavail: Option<serde_json::Value>,
    mountpoint: Option<String>,
    mountpoints: Option<Vec<Option<String>>>,
    tran: Option<String>,
    rm: Option<serde_json::Value>,
    hotplug: Option<serde_json::Value>,
    model: Option<String>,
    uuid: Option<String>,
    #[serde(rename = "type")]
    dev_type: Option<String>,
    ro: Option<serde_json::Value>,
    #[serde(default)]
    children: Vec<LsblkNode>,
}

#[cfg(target_os = "linux")]
fn parse_json_u64(v: &Option<serde_json::Value>) -> u64 {
    match v {
        Some(serde_json::Value::Number(n)) => n.as_u64().unwrap_or(0),
        Some(serde_json::Value::String(s)) => s.trim().parse::<u64>().unwrap_or(0),
        _ => 0,
    }
}

#[cfg(target_os = "linux")]
fn parse_json_bool(v: &Option<serde_json::Value>) -> bool {
    match v {
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::Number(n)) => n.as_u64().unwrap_or(0) != 0,
        Some(serde_json::Value::String(s)) => {
            let t = s.trim();
            t == "1" || t.eq_ignore_ascii_case("true")
        }
        _ => false,
    }
}

pub fn detect_all_drives(health_map: &HashMap<String, String>) -> Vec<DrivePartition> {
    #[cfg(target_os = "linux")]
    {
        if let Ok(list) = detect_linux_lsblk(health_map) {
            if !list.is_empty() {
                return list;
            }
        }
    }

    // Fallback cross-platform detection via sysinfo::Disks
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let mut out = Vec::new();
    for disk in disks.list() {
        let mp = disk.mount_point().to_string_lossy().to_string();
        if is_hidden_system_mount(&mp) {
            continue;
        }
        let dev = disk.name().to_string_lossy().to_string();
        let dev_path = if dev.starts_with('/') || dev.contains(':') {
            dev.clone()
        } else {
            format!("/dev/{}", dev)
        };
        let fs = disk.file_system().to_string_lossy().to_string();
        let total = disk.total_space();
        let avail = disk.available_space();
        let used = total.saturating_sub(avail);
        let is_sd = dev_path.contains("mmcblk");
        let is_usb = disk.is_removable() && !is_sd;
        let kind = if is_sd {
            "sd"
        } else if is_usb {
            "usb"
        } else if dev_path.contains("nvme") {
            "nvme"
        } else {
            "hdd"
        };
        out.push(DrivePartition {
            name: if mp == "/" {
                "System Root (/)".to_string()
            } else {
                Path::new(&mp)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&dev)
                    .to_string()
            },
            label: String::new(),
            device_path: dev_path.clone(),
            parent_disk: dev_path,
            mount_point: mp.clone(),
            fs_type: fs.clone(),
            size_bytes: total,
            used_bytes: used,
            available_bytes: avail,
            size_text: crate::utils::format_size(total),
            space_text: format!(
                "{} / {}",
                crate::utils::format_size(used),
                crate::utils::format_size(total)
            ),
            drive_kind: kind.to_string(),
            is_removable: disk.is_removable(),
            is_sd_card: is_sd,
            is_mounted: !mp.is_empty(),
            is_ntfs: fs.to_lowercase().contains("ntfs"),
            read_only: false,
            model: String::new(),
            uuid: String::new(),
            health_status: health_map
                .get(&mp)
                .cloned()
                .unwrap_or_else(|| "Healthy".to_string()),
            diagnostic_hint: String::new(),
        });
    }
    out
}

fn is_hidden_system_mount(m: &str) -> bool {
    m.starts_with("/boot")
        || m.starts_with("/snap")
        || m.starts_with("/var")
        || m.starts_with("/tmp")
        || m.starts_with("/sys")
        || m.starts_with("/proc")
        || m.starts_with("/dev")
        || m == "/root"
        || m == "/srv"
}

#[cfg(target_os = "linux")]
fn detect_linux_lsblk(health_map: &HashMap<String, String>) -> Result<Vec<DrivePartition>> {
    let mut out = Command::new("lsblk")
        .args([
            "-J",
            "-b",
            "-o",
            "NAME,KNAME,LABEL,FSTYPE,SIZE,FSUSED,FSAVAIL,MOUNTPOINT,MOUNTPOINTS,TRAN,RM,HOTPLUG,MODEL,UUID,TYPE,RO",
        ])
        .output()?;
    if !out.status.success() {
        out = Command::new("lsblk")
            .args([
                "-J",
                "-b",
                "-o",
                "NAME,KNAME,LABEL,FSTYPE,SIZE,FSUSED,FSAVAIL,MOUNTPOINT,TRAN,RM,HOTPLUG,MODEL,UUID,TYPE,RO",
            ])
            .output()?;
    }

    if !out.status.success() {
        return Err(anyhow::anyhow!("lsblk exited non-zero"));
    }

    let parsed: LsblkOutput = serde_json::from_slice(&out.stdout)?;
    let mut result = Vec::new();

    for disk in parsed.blockdevices {
        let disk_type = disk.dev_type.as_deref().unwrap_or("");
        if disk_type == "loop" || disk_type == "zram" {
            continue;
        }
        let disk_kname = disk.kname.clone().or(disk.name.clone()).unwrap_or_default();
        let disk_dev_path = format!("/dev/{}", disk_kname);
        let tran = disk.tran.clone().unwrap_or_default().to_lowercase();
        let disk_model = disk.model.clone().unwrap_or_default().trim().to_string();
        let disk_rm = parse_json_bool(&disk.rm) || parse_json_bool(&disk.hotplug);

        if disk.children.is_empty() {
            if let Some(p) = build_partition_from_node(
                &disk,
                &disk_dev_path,
                &tran,
                disk_rm,
                &disk_model,
                health_map,
            ) {
                result.push(p);
            }
        } else {
            for child in &disk.children {
                if let Some(p) = build_partition_from_node(
                    child,
                    &disk_dev_path,
                    &tran,
                    disk_rm,
                    &disk_model,
                    health_map,
                ) {
                    result.push(p);
                }
                for grand in &child.children {
                    if let Some(p) = build_partition_from_node(
                        grand,
                        &disk_dev_path,
                        &tran,
                        disk_rm,
                        &disk_model,
                        health_map,
                    ) {
                        result.push(p);
                    }
                }
            }
        }
    }

    Ok(result)
}

#[cfg(target_os = "linux")]
fn build_partition_from_node(
    node: &LsblkNode,
    parent_disk: &str,
    parent_tran: &str,
    parent_rm: bool,
    parent_model: &str,
    health_map: &HashMap<String, String>,
) -> Option<DrivePartition> {
    let fstype = node.fstype.as_deref().unwrap_or("").trim().to_string();
    let dev_type = node.dev_type.as_deref().unwrap_or("");
    if fstype == "swap" || fstype == "linux_raid_member" || fstype == "LVM2_member" {
        return None;
    }
    if fstype.is_empty() && node.mountpoint.is_none() && dev_type == "disk" {
        return None;
    }

    let kname = node.kname.clone().or(node.name.clone())?;
    let device_path = if kname.starts_with('/') {
        kname.clone()
    } else {
        format!("/dev/{}", kname)
    };

    let mut all_mps: Vec<String> = Vec::new();
    if let Some(mps) = &node.mountpoints {
        for item in mps.iter().flatten() {
            if !item.is_empty() && !all_mps.contains(item) {
                all_mps.push(item.clone());
            }
        }
    }
    if let Some(single) = &node.mountpoint {
        if !single.is_empty() && !all_mps.contains(single) {
            all_mps.push(single.clone());
        }
    }
    let mp = if all_mps.is_empty() {
        String::new()
    } else if let Some(root) = all_mps.iter().find(|m| m.as_str() == "/") {
        root.clone()
    } else if let Some(home) = all_mps.iter().find(|m| m.starts_with("/home") || m.starts_with("/run/media") || m.starts_with("/mnt") || m.starts_with("/media")) {
        home.clone()
    } else if let Some(vis) = all_mps.iter().find(|m| !is_hidden_system_mount(m)) {
        vis.clone()
    } else {
        return None;
    };
    // Skip tiny EFI system partitions unless mounted as user root
    let size_bytes = parse_json_u64(&node.size);
    if fstype == "vfat" && size_bytes < 1_024 * 1024 * 1024 && node.label.as_deref() == Some("EFI")
    {
        return None;
    }
    if fstype.is_empty() && mp.is_empty() {
        return None;
    }

    let used_bytes = parse_json_u64(&node.fsused);
    let avail_bytes = parse_json_u64(&node.fsavail);
    let is_mounted = !mp.is_empty();
    let read_only = parse_json_bool(&node.ro);
    let is_sd = kname.contains("mmcblk") || parent_tran == "mmc";
    let is_removable = parent_rm
        || parse_json_bool(&node.rm)
        || parse_json_bool(&node.hotplug)
        || parent_tran == "usb"
        || is_sd;
    let drive_kind = if is_sd {
        "sd"
    } else if dev_type == "rom" {
        "optical"
    } else if parent_tran == "usb" || is_removable {
        "usb"
    } else if kname.contains("nvme") || parent_tran == "nvme" {
        "nvme"
    } else {
        "hdd"
    };

    let fs_low = fstype.to_lowercase();
    let is_ntfs = fs_low.contains("ntfs");
    let label = node.label.clone().unwrap_or_default().trim().to_string();
    let display_name = if !label.is_empty() {
        label.clone()
    } else if mp == "/" {
        "System Root (/)".to_string()
    } else if !mp.is_empty() {
        Path::new(&mp)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&kname)
            .to_string()
    } else if !parent_model.is_empty() {
        format!("{} ({})", parent_model, kname)
    } else {
        kname.clone()
    };

    let size_text = crate::utils::format_size(size_bytes);
    let space_text = if is_mounted {
        format!("{} / {}", crate::utils::format_size(used_bytes), size_text)
    } else {
        format!(
            "{} • Unmounted ({})",
            size_text,
            if fstype.is_empty() { "raw" } else { &fstype }
        )
    };

    let mut diagnostic_hint = String::new();
    if is_ntfs && !is_mounted {
        diagnostic_hint =
            "NTFS volume unmounted — click Mount (auto-checks Windows hibernation/dirty bit)"
                .to_string();
    } else if is_ntfs && read_only {
        diagnostic_hint =
            "NTFS mounted read-only (Windows Fast Startup or dirty flag) — run NTFS Fix"
                .to_string();
    }

    let health_status = health_map.get(&mp).cloned().unwrap_or_else(|| {
        if !diagnostic_hint.is_empty() && read_only {
            "Warning".to_string()
        } else if is_mounted {
            "Healthy".to_string()
        } else {
            "Unmounted".to_string()
        }
    });

    Some(DrivePartition {
        name: display_name,
        label,
        device_path,
        parent_disk: parent_disk.to_string(),
        mount_point: mp,
        fs_type: if fstype.is_empty() {
            "unknown".to_string()
        } else {
            fstype
        },
        size_bytes,
        used_bytes,
        available_bytes: avail_bytes,
        size_text,
        space_text,
        drive_kind: drive_kind.to_string(),
        is_removable,
        is_sd_card: is_sd,
        is_mounted,
        is_ntfs,
        read_only,
        model: parent_model.to_string(),
        uuid: node.uuid.clone().unwrap_or_default(),
        health_status,
        diagnostic_hint,
    })
}

pub fn mount_partition(device_path: &str, fs_type: &str) -> Result<String> {
    #[cfg(target_os = "linux")]
    {
        let mut args = vec!["mount", "-b", device_path, "--no-user-interaction"];
        let fs_low = fs_type.to_lowercase();

        // First attempt standard udisksctl mount
        let out = Command::new("udisksctl").args(&args).output()?;
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            return Ok(if stdout.is_empty() {
                format!("Mounted {}", device_path)
            } else {
                stdout
            });
        }

        let err_msg = String::from_utf8_lossy(&out.stderr).trim().to_string();

        // NTFS-specific automatic fallback (try explicit ntfs-3g or ntfs3)
        if fs_low.contains("ntfs") {
            for driver in ["ntfs-3g", "ntfs3"] {
                let retry = Command::new("udisksctl")
                    .args([
                        "mount",
                        "-b",
                        device_path,
                        "-t",
                        driver,
                        "--no-user-interaction",
                    ])
                    .output();
                if let Ok(r) = retry {
                    if r.status.success() {
                        return Ok(format!(
                            "Mounted {} via {}: {}",
                            device_path,
                            driver,
                            String::from_utf8_lossy(&r.stdout).trim()
                        ));
                    }
                }
            }
            if err_msg.to_lowercase().contains("dirty")
                || err_msg.to_lowercase().contains("hiber")
                || err_msg.to_lowercase().contains("unclean")
                || err_msg.to_lowercase().contains("wrong fs type")
            {
                return Err(anyhow::anyhow!(
                    "NTFS volume is dirty or Windows-hibernated ({}). Use 'Fix NTFS & Mount' in Drive Manager.",
                    err_msg
                ));
            }
        }

        // GIO fallback for exFAT / FAT32 / removable devices
        args.clear();
        let gio = Command::new("gio")
            .args(["mount", "-d", device_path])
            .output();
        if let Ok(g) = gio {
            if g.status.success() {
                return Ok(format!("Mounted {} via gio", device_path));
            }
        }

        return Err(anyhow::anyhow!(
            "Mount failed for {}: {}",
            device_path,
            if err_msg.is_empty() {
                "permission denied or missing filesystem driver"
            } else {
                &err_msg
            }
        ));
    }

    #[cfg(target_os = "macos")]
    {
        let out = Command::new("diskutil")
            .args(["mount", device_path])
            .output()?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
        return Err(anyhow::anyhow!(
            "{}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    #[cfg(target_os = "windows")]
    {
        let _ = fs_type;
        Err(anyhow::anyhow!(
            "Windows drives auto-mount via Disk Management ({})",
            device_path
        ))
    }
}

pub fn unmount_partition(device_path: &str, eject_disk: bool) -> Result<String> {
    #[cfg(target_os = "linux")]
    {
        let out = Command::new("udisksctl")
            .args(["unmount", "-b", device_path, "--no-user-interaction"])
            .output()?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(anyhow::anyhow!("Unmount failed: {}", err));
        }
        if eject_disk {
            let parent = device_path.trim_end_matches(|c: char| c.is_ascii_digit());
            let target = if parent.ends_with('p') && parent.contains("mmcblk") {
                parent.trim_end_matches('p')
            } else {
                parent
            };
            let _ = Command::new("udisksctl")
                .args(["power-off", "-b", target, "--no-user-interaction"])
                .output();
            return Ok(format!("Safely unmounted & powered off {}", device_path));
        }
        return Ok(format!("Unmounted {}", device_path));
    }

    #[cfg(target_os = "macos")]
    {
        let verb = if eject_disk { "eject" } else { "unmount" };
        let out = Command::new("diskutil")
            .args([verb, device_path])
            .output()?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
        return Err(anyhow::anyhow!(
            "{}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    #[cfg(target_os = "windows")]
    {
        let _ = eject_disk;
        Err(anyhow::anyhow!(
            "Use Windows tray Safely Remove Hardware for {}",
            device_path
        ))
    }
}

pub fn fix_ntfs_and_mount(device_path: &str) -> Result<String> {
    #[cfg(target_os = "linux")]
    {
        // Unmount first if mounted read-only
        let _ = Command::new("udisksctl")
            .args(["unmount", "-b", device_path, "--no-user-interaction"])
            .output();

        let status_out = if Command::new("pkexec").arg("--version").output().is_ok() {
            Command::new("pkexec")
                .args(["ntfsfix", "-d", device_path])
                .output()?
        } else {
            Command::new("ntfsfix").args(["-d", device_path]).output()?
        };

        if !status_out.status.success() {
            let err = String::from_utf8_lossy(&status_out.stderr)
                .trim()
                .to_string();
            let out = String::from_utf8_lossy(&status_out.stdout)
                .trim()
                .to_string();
            return Err(anyhow::anyhow!("ntfsfix did not complete: {} {}", err, out));
        }

        let mount_msg = mount_partition(device_path, "ntfs")?;
        return Ok(format!("NTFS repaired cleanly and mounted: {}", mount_msg));
    }

    #[cfg(not(target_os = "linux"))]
    {
        Err(anyhow::anyhow!(
            "NTFS auto-repair is Linux-specific ({})",
            device_path
        ))
    }
}

pub fn run_drive_diagnostics(device_path: &str) -> String {
    let mut lines = Vec::new();
    lines.push(format!(
        "=== KaaL Auto Drive Diagnostics ({}) ===",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    ));

    #[cfg(target_os = "linux")]
    {
        if !device_path.is_empty() {
            if let Ok(o) = Command::new("lsblk")
                .args([
                    "-f",
                    "-o",
                    "NAME,FSTYPE,LABEL,UUID,FSAVAIL,MOUNTPOINT,MODEL",
                    device_path,
                ])
                .output()
            {
                lines.push("\n[Partition Details]".to_string());
                lines.push(String::from_utf8_lossy(&o.stdout).trim().to_string());
            }
        }

        lines.push("\n[Driver & Helper Availability]".to_string());
        for bin in [
            "udisksctl",
            "ntfsfix",
            "ntfs-3g",
            "fsck.exfat",
            "smartctl",
            "gio",
        ] {
            let ok = Command::new("which")
                .arg(bin)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            lines.push(format!("  {} : {}", bin, if ok { "OK" } else { "MISSING" }));
        }

        if let Ok(fs_proc) = std::fs::read_to_string("/proc/filesystems") {
            let supported: Vec<&str> = fs_proc
                .lines()
                .filter(|l| {
                    l.contains("ntfs")
                        || l.contains("exfat")
                        || l.contains("vfat")
                        || l.contains("ext4")
                        || l.contains("btrfs")
                })
                .map(|l| l.trim())
                .collect();
            lines.push(format!("  Kernel FS modules: {}", supported.join(", ")));
        }

        if let Ok(o) = Command::new("journalctl")
            .args(["-k", "-n", "40", "--no-pager"])
            .output()
        {
            let log = String::from_utf8_lossy(&o.stdout);
            let hits: Vec<&str> = log
                .lines()
                .filter(|l| {
                    let low = l.to_lowercase();
                    low.contains("ntfs")
                        || low.contains("mmc")
                        || low.contains("usb")
                        || low.contains("i/o error")
                        || low.contains("dirty")
                        || low.contains("nvme")
                })
                .rev()
                .take(10)
                .collect();
            lines.push("\n[Recent Kernel Storage Events]".to_string());
            if hits.is_empty() {
                lines.push("  No recent USB/SD/NTFS kernel errors detected.".to_string());
            } else {
                for h in hits.into_iter().rev() {
                    lines.push(format!("  {}", h));
                }
            }
        }
    }

    #[cfg(not(target_os = "linux"))]
    {
        lines.push(format!(
            "Drive diagnostics inspected device '{}' on {}.",
            device_path,
            std::env::consts::OS
        ));
    }

    lines.join("\n")
}
