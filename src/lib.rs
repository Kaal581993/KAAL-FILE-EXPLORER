// Library root - exports for FFI

pub mod booster;
pub mod core;
pub mod fs;
pub mod network;
pub mod sharing;
pub mod studio;
pub mod tools;
pub mod utils;

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_dir(prefix: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "{}_{}_{}",
            prefix,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn test_config_default() {
        let config = core::AppConfig::default();
        assert!(config.sharing.enabled);
        assert_eq!(config.sharing.port, 8765);
        assert_eq!(config.appearance.icon_pack, "system");
        assert!(config.appearance.show_exclusive_toolbar);
        assert!(config.general.show_checkboxes);
        assert!(config.appearance.card_show_rating);
        assert!(config.appearance.card_show_timestamps);
        assert!(config.appearance.toolbar_profiles.len() >= 4);
    }

    #[test]
    fn test_kde_presets_and_services() {
        let presets = utils::kde_store::builtin_theme_presets();
        assert!(presets.len() >= 6);
        assert!(presets.iter().any(|p| p.id == "garuda-teal"));

        let services = utils::kde_store::scan_service_menus_and_plugins(&[], &[]);
        assert!(services.iter().any(|s| s.id == "builtin:compress_zip"));
        assert!(services.iter().any(|s| s.id == "builtin:mount_iso"));
    }

    #[test]
    fn test_zip_compress_and_extract_roundtrip() {
        let base = unique_temp_dir("kaal_zip_test");
        let src_dir = base.join("sample");
        std::fs::create_dir_all(&src_dir).unwrap();
        let file_a = src_dir.join("hello.txt");
        std::fs::write(&file_a, b"kaal v2.0.0").unwrap();

        let archive = base.join("out.zip");
        utils::compress_paths_to_zip(&[src_dir.clone()], &archive).unwrap();
        assert!(archive.is_file());

        let extract_dir = base.join("extracted");
        utils::extract_archive_to_dir(&archive, &extract_dir).unwrap();
        let restored = std::fs::read_to_string(extract_dir.join("sample/hello.txt")).unwrap();
        assert_eq!(restored, "kaal v2.0.0");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn test_entropy_probe_and_greedy_zip() {
        let base = unique_temp_dir("kaal_greedy_zip_test");
        let src_dir = base.join("mix");
        std::fs::create_dir_all(&src_dir).unwrap();

        // Low-entropy structured text
        let text_file = src_dir.join("logs.csv");
        let text_payload = "timestamp,level,service,message\n".repeat(4000);
        std::fs::write(&text_file, text_payload.as_bytes()).unwrap();

        // Pseudo-random incompressible bytes (LCG deterministic 256-value spread)
        let bin_file = src_dir.join("random.bin");
        let mut x: u64 = 0x1234_5678_9abc_def0;
        let mut random_bytes = vec![0u8; 64 * 1024];
        for b in &mut random_bytes {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *b = (x >> 56) as u8;
        }
        std::fs::write(&bin_file, &random_bytes).unwrap();

        let h_text = utils::estimate_shannon_entropy(&text_file);
        let h_bin = utils::estimate_shannon_entropy(&bin_file);
        assert!(h_text < 5.0, "expected low entropy for CSV, got {}", h_text);
        assert!(
            h_bin > 7.5,
            "expected high entropy for random bytes, got {}",
            h_bin
        );

        let zip_path = base.join("greedy.zip");
        let stats = utils::compress_paths_to_zip_with_stats(&[src_dir], &zip_path).unwrap();
        assert_eq!(stats.compressed_count, 1);
        assert_eq!(stats.stored_count, 1);
        assert!(stats.output_bytes < stats.input_bytes);

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn test_optimal_zst_solid_roundtrip() {
        let base = unique_temp_dir("kaal_zst_test");
        let src_dir = base.join("logs_pack");
        std::fs::create_dir_all(&src_dir).unwrap();

        let template =
            "INFO [kaal::fs] copy_file_range reflink zero-TBW check ok=true\n".repeat(1500);
        for idx in 0..8 {
            let p = src_dir.join(format!("service_{:02}.log", idx));
            std::fs::write(&p, format!("HOST=node-{}\n{}", idx, template)).unwrap();
        }

        let zst_path = base.join("bundle.tar.zst");
        let stats = utils::compress_paths_optimal_zst(&[src_dir], &zst_path).unwrap();
        assert!(zst_path.is_file());
        assert!(
            stats.ratio_pct < 5.0,
            "expected high solid ratio, got {}%",
            stats.ratio_pct
        );
        assert!(stats.tbw_saved_bytes > stats.output_bytes);

        let extract_dir = base.join("out");
        utils::extract_archive_to_dir(&zst_path, &extract_dir).unwrap();
        let restored =
            std::fs::read_to_string(extract_dir.join("logs_pack/service_03.log")).unwrap();
        assert!(restored.starts_with("HOST=node-3\nINFO [kaal::fs]"));

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn test_low_tbw_write_if_changed_and_identical_skip() {
        let base = unique_temp_dir("kaal_tbw_test");
        let cfg = base.join("config.toml");
        assert!(utils::write_if_changed(&cfg, b"alpha=1\n").unwrap());
        assert!(!utils::write_if_changed(&cfg, b"alpha=1\n").unwrap());
        assert!(utils::write_if_changed(&cfg, b"alpha=2\n").unwrap());

        let src_dir = base.join("src");
        let dst_dir = base.join("dst");
        std::fs::create_dir_all(&src_dir).unwrap();
        for i in 0..6 {
            std::fs::write(
                src_dir.join(format!("f{}.txt", i)),
                vec![b'A' + i as u8; 4096],
            )
            .unwrap();
        }
        // Sparse zero-padded file (>=256KB)
        let sparse_src = src_dir.join("sparse.img");
        let mut sparse_data = vec![0u8; 512 * 1024];
        sparse_data[512 * 1024 - 16..].fill(0x5A);
        std::fs::write(&sparse_src, &sparse_data).unwrap();

        let first = fs::copy_batch_greedy_sync(&[src_dir.clone()], &dst_dir, true).unwrap();
        assert_eq!(first.files_reflinked + first.files_copied, 7);

        let second = fs::copy_batch_greedy_sync(&[src_dir], &dst_dir, true).unwrap();
        assert_eq!(second.files_skipped_identical, 7);
        assert_eq!(second.bytes_written_tbw, 0);

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn test_large_files_min_heap_top_k() {
        let base = unique_temp_dir("kaal_heap_test");
        std::fs::create_dir_all(&base).unwrap();
        for mb in [1usize, 3, 2, 5, 4] {
            std::fs::write(
                base.join(format!("blob_{}m.bin", mb)),
                vec![0u8; mb * 1024 * 1024],
            )
            .unwrap();
        }
        let top2 = tools::scan_large_files(&base, 1, 2);
        assert_eq!(top2.len(), 2);
        assert_eq!(top2[0].name, "blob_5m.bin");
        assert_eq!(top2[1].name, "blob_4m.bin");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn test_metadata_folder_color_mapping() {
        assert_eq!(
            utils::metadata::map_hex_to_kde_folder_icon("#38bdf8"),
            "folder-cyan"
        );
        assert_eq!(
            utils::metadata::map_hex_to_kde_folder_icon("#ef4444"),
            "folder-red"
        );
    }

    #[test]
    fn test_github_slug_and_clone_normalization() {
        assert_eq!(
            utils::github::extract_github_slug(
                "https://github.com/Kaal581993/KAAL-FILE-EXPLORER.git"
            ),
            "Kaal581993/KAAL-FILE-EXPLORER"
        );
        assert_eq!(
            utils::github::extract_github_slug("git@github.com:Kaal581993/KAAL-FILE-EXPLORER.git"),
            "Kaal581993/KAAL-FILE-EXPLORER"
        );
        assert_eq!(
            utils::github::normalize_clone_url("Kaal581993/KAAL-FILE-EXPLORER"),
            "https://github.com/Kaal581993/KAAL-FILE-EXPLORER.git"
        );
    }

    #[test]
    fn test_github_porcelain_and_base64() {
        let parsed =
            utils::github::parse_porcelain_lines(" M src/main.rs\n?? qml/GitHubDialog.qml\n");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].status, "M");
        assert_eq!(parsed[0].path, "src/main.rs");
        assert_eq!(parsed[1].status, "??");
        assert_eq!(parsed[1].path, "qml/GitHubDialog.qml");
        assert_eq!(
            utils::github::base64_encode(b"x-access-token:abc"),
            "eC1hY2Nlc3MtdG9rZW46YWJj"
        );
    }

    #[test]
    fn test_keybindings_defaults_and_config_roundtrip() {
        let defs = core::default_key_bindings();
        assert_eq!(defs.get("go_back").map(String::as_str), Some("Backspace"));
        assert_eq!(defs.get("rename_item").map(String::as_str), Some("F2"));
        assert_eq!(defs.get("delete_trash").map(String::as_str), Some("Delete"));
        assert_eq!(defs.get("delete_permanent").map(String::as_str), Some("Shift+Delete"));
        assert_eq!(defs.get("select_all").map(String::as_str), Some("Ctrl+A"));
        assert_eq!(defs.get("switch_pane").map(String::as_str), Some("F6"));

        let mut cfg = core::AppConfig::default();
        cfg.keybindings.insert("go_back".to_string(), "Alt+Left".to_string());
        cfg.keybindings.remove("rename_item");

        let toml_str = toml::to_string_pretty(&cfg).unwrap();
        let loaded: core::AppConfig = toml::from_str(&toml_str).unwrap();
        let resolved = loaded.resolved_key_bindings();
        assert_eq!(resolved.get("go_back").map(String::as_str), Some("Alt+Left"));
        assert_eq!(resolved.get("rename_item").map(String::as_str), Some("F2"));
    }

    #[test]
    fn test_updater_semver_and_stable_release_parsing() {
        assert_eq!(utils::updater::parse_stable_semver("v2.3.0"), Some((2, 3, 0)));
        assert_eq!(utils::updater::parse_stable_semver("2.2.1"), Some((2, 2, 1)));
        assert_eq!(utils::updater::parse_stable_semver("v2.4.0-rc1"), None);
        assert_eq!(utils::updater::parse_stable_semver("v2.4.0-beta.1"), None);

        assert!(utils::updater::is_newer_stable_version("2.2.1", "v2.3.0"));
        assert!(utils::updater::is_newer_stable_version("2.2.1", "3.0.0"));
        assert!(!utils::updater::is_newer_stable_version("2.3.0", "v2.3.0"));
        assert!(!utils::updater::is_newer_stable_version("2.3.0", "v2.2.1"));
        assert!(!utils::updater::is_newer_stable_version("2.3.0", "v2.4.0-alpha"));

        let stable_json = r#"{
            "tag_name": "v2.4.0",
            "name": "v2.4.0",
            "body": "Release notes",
            "html_url": "https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/tag/v2.4.0",
            "published_at": "2026-12-16T00:00:00Z",
            "draft": false,
            "prerelease": false,
            "assets": [
                { "name": "kaaal-file-explorer-2.4.0-linux-x86_64.tar.gz", "browser_download_url": "https://example.com/linux.tar.gz", "size": 100 },
                { "name": "kaaal-file-explorer-2.4.0-windows-x86_64.zip", "browser_download_url": "https://example.com/win.zip", "size": 100 },
                { "name": "SHA256SUMS.txt", "browser_download_url": "https://example.com/SHA256SUMS.txt", "size": 50 }
            ]
        }"#;
        let parsed = utils::updater::parse_latest_release_json(stable_json, "2.3.0", "linux", "x86_64").unwrap();
        assert!(parsed.update_available);
        assert_eq!(parsed.latest_version, "2.4.0");
        assert_eq!(parsed.asset_name, "kaaal-file-explorer-2.4.0-linux-x86_64.tar.gz");
        assert_eq!(parsed.checksums_url, "https://example.com/SHA256SUMS.txt");

        let pre_json = r#"{
            "tag_name": "v2.5.0-rc1",
            "draft": false,
            "prerelease": true,
            "assets": []
        }"#;
        let pre_parsed = utils::updater::parse_latest_release_json(pre_json, "2.3.0", "linux", "x86_64").unwrap();
        assert!(!pre_parsed.update_available);
    }

    #[test]
    fn test_updater_sha256_and_tarball_install() {
        let base = unique_temp_dir("kaal_updater_test");
        let stage = base.join("kaaal-file-explorer-2.3.0-linux-x86_64");
        std::fs::create_dir_all(stage.join("bin")).unwrap();
        std::fs::create_dir_all(stage.join("share/kaaal-file-explorer/qml")).unwrap();
        std::fs::create_dir_all(stage.join("share/applications")).unwrap();
        std::fs::write(stage.join("bin/kaaal-file-explorer-bin"), b"ELF_DUMMY").unwrap();
        std::fs::write(stage.join("bin/kaaal-file-explorer"), b"#!/bin/sh\necho ok\n").unwrap();
        std::fs::write(stage.join("share/kaaal-file-explorer/qml/main.qml"), b"import QtQuick\n").unwrap();
        std::fs::write(stage.join("share/applications/kaaal-file-explorer.desktop"), b"[Desktop Entry]\nExec=kaaal-file-explorer %U\n").unwrap();

        let archive = base.join("kaaal-file-explorer-2.3.0-linux-x86_64.tar.gz");
        let status = std::process::Command::new("tar")
            .args(["-czf"])
            .arg(&archive)
            .arg("-C")
            .arg(&base)
            .arg("kaaal-file-explorer-2.3.0-linux-x86_64")
            .status()
            .unwrap();
        assert!(status.success());

        let digest = utils::updater::compute_file_sha256(&archive).unwrap();
        let sums = format!("{}  kaaal-file-explorer-2.3.0-linux-x86_64.tar.gz\n", digest);
        utils::updater::verify_sha256_against_sums_file(
            &archive,
            "kaaal-file-explorer-2.3.0-linux-x86_64.tar.gz",
            &sums,
        )
        .unwrap();

        let bad_sums = "0000000000000000000000000000000000000000000000000000000000000000  kaaal-file-explorer-2.3.0-linux-x86_64.tar.gz\n";
        assert!(utils::updater::verify_sha256_against_sums_file(
            &archive,
            "kaaal-file-explorer-2.3.0-linux-x86_64.tar.gz",
            bad_sums,
        )
        .is_err());

        let prefix = base.join("prefix");
        utils::updater::install_tarball_to_prefix(&archive, &prefix).unwrap();
        assert!(prefix.join("bin/kaaal-file-explorer-bin").is_file());
        assert!(prefix.join("bin/kaaal-file-explorer").is_file());
        assert!(prefix.join("share/kaaal-file-explorer/qml/main.qml").is_file());
        let desktop = std::fs::read_to_string(prefix.join("share/applications/kaaal-file-explorer.desktop")).unwrap();
        assert!(desktop.contains(&format!("Exec={}/bin/kaaal-file-explorer %U", prefix.display())));

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn test_sd_health_monitor_no_proc_fd_leak() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let before = std::fs::read_dir("/proc/self/fd").unwrap().count();
        let mut mon = rt.block_on(fs::SdHealthMonitor::new()).unwrap();
        let _ = rt.block_on(mon.scan_devices()).unwrap();
        let after = std::fs::read_dir("/proc/self/fd").unwrap().count();
        assert!(
            after <= before + 8,
            "SdHealthMonitor leaked FDs: before={}, after={}",
            before,
            after
        );
    }

    #[test]
    fn test_booster_dsl_and_predicates() {
        let q_pdf = booster::dsl::compile_query("pdf >10mb", "auto");
        assert_eq!(q_pdf.mode, booster::dsl::BoosterMode::Search);
        assert_eq!(q_pdf.extensions, vec!["pdf"]);
        let now = booster::dsl::now_epoch_secs();
        assert!(q_pdf.matches("report.pdf", "pdf", false, false, 12 * 1024 * 1024, now, now));
        assert!(!q_pdf.matches("small.pdf", "pdf", false, false, 1024, now, now));
        assert!(!q_pdf.matches("report.txt", "txt", false, false, 20 * 1024 * 1024, now, now));

        let q_rust = booster::dsl::compile_query("rust modified:today", "auto");
        assert_eq!(q_rust.extensions, vec!["rs"]);
        assert!(q_rust.matches("main.rs", "rs", false, false, 100, now, now));
        assert!(!q_rust.matches("main.rs", "rs", false, false, 100, 0, now));

        let q_empty = booster::dsl::compile_query("empty folders", "auto");
        assert!(q_empty.matches("tmp", "", true, true, 0, now, now));
        assert!(!q_empty.matches("src", "", true, false, 0, now, now));
        assert!(!q_empty.matches("zero.txt", "txt", false, false, 0, now, now));

        assert_eq!(
            booster::dsl::compile_query("dup", "auto").mode,
            booster::dsl::BoosterMode::Duplicates
        );
        assert_eq!(
            booster::dsl::compile_query("cache", "auto").mode,
            booster::dsl::BoosterMode::Caches
        );
        assert_eq!(
            booster::dsl::compile_query(">split", "auto").mode,
            booster::dsl::BoosterMode::Commands
        );
    }

    #[test]
    fn test_booster_duplicates_caches_and_organize_undo() {
        let base = unique_temp_dir("kaal_booster_test");
        std::fs::create_dir_all(base.join("sub")).unwrap();

        // Two >4KB files with IDENTICAL 4KB headers and IDENTICAL tails (true duplicate)
        let mut payload_a = vec![b'A'; 8192];
        payload_a[5000] = b'X';
        // One >4KB file with IDENTICAL 4KB header and DIFFERENT tail (must NOT match Stage 3!)
        let mut payload_b = vec![b'A'; 8192];
        payload_b[5000] = b'Y';

        std::fs::write(base.join("dup1.bin"), &payload_a).unwrap();
        std::fs::write(base.join("sub/dup2.bin"), &payload_a).unwrap();
        std::fs::write(base.join("same_head_diff_tail.bin"), &payload_b).unwrap();

        // Cache folder with nested node_modules (must NOT double count)
        let nm = base.join("node_modules");
        std::fs::create_dir_all(nm.join("pkg/node_modules")).unwrap();
        std::fs::write(nm.join("a.js"), vec![1u8; 4096]).unwrap();
        std::fs::write(nm.join("pkg/node_modules/b.js"), vec![2u8; 4096]).unwrap();

        let engine = booster::BoosterEngine::new();
        let gen = engine.submit_query(
            base.clone(),
            "dup".to_string(),
            "duplicates".to_string(),
            String::new(),
            String::new(),
        );
        // Wait briefly for worker thread
        let mut dup_snap = None;
        for _ in 0..100 {
            if let Some(s) = engine.take_ready_snapshot() {
                dup_snap = Some(s);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let dup_snap = dup_snap.expect("duplicate scan snapshot");
        assert_eq!(dup_snap.generation, gen);
        assert_eq!(dup_snap.rows.len(), 2, "only exact XXH3 duplicates should match");
        assert!(dup_snap.rows.iter().all(|r| r.title != "same_head_diff_tail.bin"));

        // Cache scan
        let q_cache = booster::dsl::compile_query("cache", "caches");
        let gen_cache = engine.submit_query(
            base.clone(),
            "cache".to_string(),
            "caches".to_string(),
            String::new(),
            String::new(),
        );
        let _ = (q_cache, gen_cache);
        let mut cache_snap = None;
        for _ in 0..100 {
            if let Some(s) = engine.take_ready_snapshot() {
                cache_snap = Some(s);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let cache_snap = cache_snap.expect("cache scan snapshot");
        assert_eq!(cache_snap.rows.len(), 1, "nested node_modules must not double-count");
        assert_eq!(cache_snap.rows[0].size_bytes, 8192);

        // Organize by extension + conflict safety + undo
        let org_dir = base.join("messy");
        std::fs::create_dir_all(org_dir.join("Documents")).unwrap();
        std::fs::write(org_dir.join("a.pdf"), b"pdf").unwrap();
        std::fs::write(org_dir.join("Documents/b.pdf"), b"existing").unwrap();
        std::fs::write(org_dir.join("b.pdf"), b"conflict").unwrap();
        let plan = booster::organize::build_organize_plan(
            &org_dir,
            &booster::organize::OrganizeRule::ByExtension,
        )
        .unwrap();
        assert_eq!(plan.len(), 2);
        assert_eq!(plan.iter().filter(|p| p.conflict).count(), 1);
        let (applied, skipped, undo_pairs, _) = booster::organize::apply_organize_plan(&plan);
        assert_eq!(applied, 1);
        assert_eq!(skipped, 1);
        assert!(org_dir.join("Documents/a.pdf").is_file());
        assert!(org_dir.join("b.pdf").is_file());
        let (restored, _) = booster::organize::undo_organize_plan(&undo_pairs);
        assert_eq!(restored, 1);
        assert!(org_dir.join("a.pdf").is_file());

        // Instant cancellation check
        let _ = engine.submit_query(
            base.clone(),
            "pdf".to_string(),
            "search".to_string(),
            String::new(),
            String::new(),
        );
        engine.cancel();
        assert!(!engine.is_scanning());

        let _ = std::fs::remove_dir_all(&base);
    }
}
