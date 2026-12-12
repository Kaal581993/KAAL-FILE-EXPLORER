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
        let base = std::env::temp_dir().join(format!(
            "kaal_zip_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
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
