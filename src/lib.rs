// Library root - exports for FFI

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
}
