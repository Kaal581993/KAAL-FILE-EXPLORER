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
    }
}
