// Minimal FFI Bridge - Exports C-compatible functions for Qt/C++ to call Rust code

use crate::core::AppConfig;
use crate::fs::{FileSystem, FileEntry};
use crate::network::{NetworkDiscovery, PeerDevice};
use crate::sharing::{SharingManager, TransferItem};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::ptr;
use std::sync::Arc;
use tokio::sync::RwLock;
use directories;

// Opaque pointers
pub struct AppStateOpaque {
    pub config: AppConfig,
    pub file_system: Arc<RwLock<FileSystem>>,
    pub sharing_manager: Arc<RwLock<SharingManager>>,
    pub network_discovery: Arc<RwLock<NetworkDiscovery>>,
}

pub struct FsModelOpaque {
    pub fs: Arc<RwLock<FileSystem>>,
    pub current_path: String,
    pub show_hidden: bool,
    pub entries: Vec<FileEntry>,
}

pub struct FileItemOpaque {
    pub entry: FileEntry,
}

pub struct SharingManagerOpaque {
    pub manager: Arc<RwLock<SharingManager>>,
}

pub struct NetworkDiscoveryOpaque {
    pub discovery: Arc<RwLock<NetworkDiscovery>>,
}

pub struct PeerDeviceOpaque {
    pub device: PeerDevice,
}

// Helper functions
fn cstr_to_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        None
    } else {
        unsafe { CStr::from_ptr(ptr).to_str().ok().map(|s| s.to_string()) }
    }
}

fn string_to_cstr(s: String) -> *mut c_char {
    CString::new(s).unwrap().into_raw()
}

fn string_to_cstr_ref(s: &str) -> *mut c_char {
    CString::new(s).unwrap().into_raw()
}

// ============================================================================
// AppState FFI
// ============================================================================

#[no_mangle]
pub extern "C" fn kaal_app_state_new(config_path: *const c_char) -> *mut AppStateOpaque {
    let config_path = cstr_to_string(config_path);
    
    let rt = tokio::runtime::Runtime::new().unwrap();
    let state = rt.block_on(async {
        let config = AppConfig::load(config_path.as_deref()).unwrap();
        let file_system = Arc::new(RwLock::new(FileSystem::new(&config).await.unwrap()));
        let sharing_manager = Arc::new(RwLock::new(SharingManager::new(&config.sharing).await.unwrap()));
        let network_discovery = Arc::new(RwLock::new(NetworkDiscovery::new(&config.sharing).await.unwrap()));
        
        Box::new(AppStateOpaque {
            config,
            file_system,
            sharing_manager,
            network_discovery,
        })
    });
    
    Box::into_raw(state)
}

#[no_mangle]
pub extern "C" fn kaal_app_state_free(state: *mut AppStateOpaque) {
    if !state.is_null() {
        unsafe { drop(Box::from_raw(state)); }
    }
}

#[no_mangle]
pub extern "C" fn kaal_app_state_home_path(state: *mut AppStateOpaque) -> *mut c_char {
    if state.is_null() {
        return ptr::null_mut();
    }
    let state = unsafe { &*state };
    string_to_cstr_ref(&state.config.general.start_path.clone().unwrap_or_else(|| {
        directories::home_dir().unwrap_or_default().to_string_lossy().to_string()
    }))
}

#[no_mangle]
pub extern "C" fn kaal_app_state_desktop_path(state: *mut AppStateOpaque) -> *mut c_char {
    if state.is_null() { return ptr::null_mut(); }
    string_to_cstr_ref(&directories::desktop_dir().unwrap_or_default().to_string_lossy().to_string())
}

#[no_mangle]
pub extern "C" fn kaal_app_state_documents_path(state: *mut AppStateOpaque) -> *mut c_char {
    if state.is_null() { return ptr::null_mut(); }
    string_to_cstr_ref(&directories::document_dir().unwrap_or_default().to_string_lossy().to_string())
}

#[no_mangle]
pub extern "C" fn kaal_app_state_downloads_path(state: *mut AppStateOpaque) -> *mut c_char {
    if state.is_null() { return ptr::null_mut(); }
    string_to_cstr_ref(&directories::download_dir().unwrap_or_default().to_string_lossy().to_string())
}

#[no_mangle]
pub extern "C" fn kaal_app_state_music_path(state: *mut AppStateOpaque) -> *mut c_char {
    if state.is_null() { return ptr::null_mut(); }
    string_to_cstr_ref(&directories::audio_dir().unwrap_or_default().to_string_lossy().to_string())
}

#[no_mangle]
pub extern "C" fn kaal_app_state_pictures_path(state: *mut AppStateOpaque) -> *mut c_char {
    if state.is_null() { return ptr::null_mut(); }
    string_to_cstr_ref(&directories::picture_dir().unwrap_or_default().to_string_lossy().to_string())
}

#[no_mangle]
pub extern "C" fn kaal_app_state_videos_path(state: *mut AppStateOpaque) -> *mut c_char {
    if state.is_null() { return ptr::null_mut(); }
    string_to_cstr_ref(&directories::video_dir().unwrap_or_default().to_string_lossy().to_string())
}

// ============================================================================
// FileSystem Model FFI
// ============================================================================

#[no_mangle]
pub extern "C" fn kaal_fs_model_new(app_state: *mut AppStateOpaque) -> *mut FsModelOpaque {
    if app_state.is_null() { return ptr::null_mut(); }
    let app_state = unsafe { &*app_state };
    
    let model = Box::new(FsModelOpaque {
        fs: app_state.file_system.clone(),
        current_path: String::new(),
        show_hidden: false,
        entries: Vec::new(),
    });
    Box::into_raw(model)
}

#[no_mangle]
pub extern "C" fn kaal_fs_model_free(model: *mut FsModelOpaque) {
    if !model.is_null() {
        unsafe { drop(Box::from_raw(model)); }
    }
}

#[no_mangle]
pub extern "C" fn kaal_fs_model_set_root_path(model: *mut FsModelOpaque, path: *const c_char) {
    if model.is_null() || path.is_null() { return; }
    let model = unsafe { &mut *model };
    let path = cstr_to_string(path).unwrap_or_default();
    
    let rt = tokio::runtime::Runtime::new().unwrap();
    model.entries = rt.block_on(async {
        model.fs.read_dir(std::path::Path::new(&path)).await.unwrap_or_default()
    });
    model.current_path = path;
}

#[no_mangle]
pub extern "C" fn kaal_fs_model_set_show_hidden(model: *mut FsModelOpaque, show: bool) {
    if model.is_null() { return; }
    let model = unsafe { &mut *model };
    model.show_hidden = show;
    
    let rt = tokio::runtime::Runtime::new().unwrap();
    model.entries = rt.block_on(async {
        model.fs.read_dir(std::path::Path::new(&model.current_path)).await.unwrap_or_default()
    });
}

#[no_mangle]
pub extern "C" fn kaal_fs_model_refresh(model: *mut FsModelOpaque) {
    if model.is_null() { return; }
    let model = unsafe { &mut *model };
    
    let rt = tokio::runtime::Runtime::new().unwrap();
    model.entries = rt.block_on(async {
        model.fs.read_dir(std::path::Path::new(&model.current_path)).await.unwrap_or_default()
    });
}

#[no_mangle]
pub extern "C" fn kaal_fs_model_row_count(model: *mut FsModelOpaque) -> c_int {
    if model.is_null() { return 0; }
    let model = unsafe { &*model };
    model.entries.len() as c_int
}

#[no_mangle]
pub extern "C" fn kaal_fs_model_get_item(model: *mut FsModelOpaque, index: c_int) -> *mut FileItemOpaque {
    if model.is_null() { return ptr::null_mut(); }
    let model = unsafe { &*model };
    
    if index < 0 || index >= model.entries.len() as c_int {
        return ptr::null_mut();
    }
    
    let item = Box::new(FileItemOpaque {
        entry: model.entries[index as usize].clone(),
    });
    Box::into_raw(item)
}

// ============================================================================
// FileItem FFI
// ============================================================================

#[no_mangle]
pub extern "C" fn kaal_file_item_name(item: *mut FileItemOpaque) -> *mut c_char {
    if item.is_null() { return ptr::null_mut(); }
    let item = unsafe { &*item };
    string_to_cstr_ref(&item.entry.name)
}

#[no_mangle]
pub extern "C" fn kaal_file_item_path(item: *mut FileItemOpaque) -> *mut c_char {
    if item.is_null() { return ptr::null_mut(); }
    let item = unsafe { &*item };
    string_to_cstr_ref(&item.entry.path)
}

#[no_mangle]
pub extern "C" fn kaal_file_item_is_dir(item: *mut FileItemOpaque) -> bool {
    if item.is_null() { return false; }
    let item = unsafe { &*item };
    item.entry.is_dir
}

#[no_mangle]
pub extern "C" fn kaal_file_item_is_symlink(item: *mut FileItemOpaque) -> bool {
    if item.is_null() { return false; }
    let item = unsafe { &*item };
    item.entry.is_symlink
}

#[no_mangle]
pub extern "C" fn kaal_file_item_size(item: *mut FileItemOpaque) -> i64 {
    if item.is_null() { return 0; }
    let item = unsafe { &*item };
    item.entry.size as i64
}

#[no_mangle]
pub extern "C" fn kaal_file_item_modified(item: *mut FileItemOpaque) -> i64 {
    if item.is_null() { return 0; }
    let item = unsafe { &*item };
    item.entry.modified
}

#[no_mangle]
pub extern "C" fn kaal_file_item_mime_type(item: *mut FileItemOpaque) -> *mut c_char {
    if item.is_null() { return ptr::null_mut(); }
    let item = unsafe { &*item };
    string_to_cstr_ref(&item.entry.mime_type)
}

#[no_mangle]
pub extern "C" fn kaal_file_item_icon(item: *mut FileItemOpaque) -> *mut c_char {
    if item.is_null() { return ptr::null_mut(); }
    let item = unsafe { &*item };
    // Return icon name based on mime type
    let icon = match item.entry.mime_type.as_str() {
        "inode/directory" => "folder",
        s if s.starts_with("image/") => "image-x-generic",
        s if s.starts_with("video/") => "video-x-generic",
        s if s.starts_with("audio/") => "audio-x-generic",
        s if s.starts_with("text/") => "text-x-generic",
        s if s.contains("pdf") => "application-pdf",
        s if s.contains("zip") || s.contains("archive") || s.contains("compressed") => "package-x-generic",
        _ => "text-x-generic",
    };
    string_to_cstr_ref(icon)
}

// ============================================================================
// SharingManager FFI
// ============================================================================

#[no_mangle]
pub extern "C" fn kaal_sharing_manager_new(app_state: *mut AppStateOpaque) -> *mut SharingManagerOpaque {
    if app_state.is_null() { return ptr::null_mut(); }
    let app_state = unsafe { &*app_state };
    
    let manager = Box::new(SharingManagerOpaque {
        manager: app_state.sharing_manager.clone(),
    });
    Box::into_raw(manager)
}

#[no_mangle]
pub extern "C" fn kaal_sharing_manager_free(manager: *mut SharingManagerOpaque) {
    if !manager.is_null() {
        unsafe { drop(Box::from_raw(manager)); }
    }
}

#[no_mangle]
pub extern "C" fn kaal_sharing_manager_start(manager: *mut SharingManagerOpaque) {
    if manager.is_null() { return; }
    let manager = unsafe { &*manager };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let _ = manager.manager.write().await.start().await;
    });
}

#[no_mangle]
pub extern "C" fn kaal_sharing_manager_stop(manager: *mut SharingManagerOpaque) {
    if manager.is_null() { return; }
    let manager = unsafe { &*manager };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let _ = manager.manager.write().await.stop().await;
    });
}

#[no_mangle]
pub extern "C" fn kaal_sharing_manager_is_enabled(manager: *mut SharingManagerOpaque) -> bool {
    if manager.is_null() { return false; }
    let manager = unsafe { &*manager };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        manager.manager.read().await.is_enabled().await
    })
}

#[no_mangle]
pub extern "C" fn kaal_sharing_manager_set_enabled(manager: *mut SharingManagerOpaque, enabled: bool) {
    if manager.is_null() { return; }
    let manager = unsafe { &*manager };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        manager.manager.write().await.set_enabled(enabled).await;
    });
}

#[no_mangle]
pub extern "C" fn kaal_sharing_manager_connected_peers(manager: *mut SharingManagerOpaque) -> c_int {
    if manager.is_null() { return 0; }
    let manager = unsafe { &*manager };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        manager.manager.read().await.get_transfers().await.len() as c_int
    })
}

#[no_mangle]
pub extern "C" fn kaal_sharing_manager_send_files(
    manager: *mut SharingManagerOpaque,
    peer_id: *const c_char,
    files: *const *const c_char,
    count: c_int,
) -> *mut c_char {
    if manager.is_null() || peer_id.is_null() || files.is_null() || count <= 0 {
        return string_to_cstr_ref("error: invalid parameters");
    }
    
    let manager = unsafe { &*manager };
    let peer_id_str = cstr_to_string(peer_id).unwrap_or_default();
    
    // Get peer from network discovery
    // For now, create a minimal peer device
    let peer = PeerDevice {
        id: peer_id_str.clone(),
        name: "Unknown".to_string(),
        ip: std::net::IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 1)),
        port: 8765,
        device_type: crate::network::DeviceType::Unknown,
        capabilities: vec![],
        status: crate::network::PeerStatus::Online,
        last_seen: chrono::Utc::now().timestamp(),
        version: "0.1.0".to_string(),
    };
    
    let mut file_paths = Vec::new();
    for i in 0..count {
        let file_ptr = unsafe { *files.offset(i as isize) };
        if let Some(path) = cstr_to_string(file_ptr) {
            file_paths.push(std::path::PathBuf::from(path));
        }
    }
    
    let rt = tokio::runtime::Runtime::new().unwrap();
    let result = rt.block_on(async {
        manager.manager.read().await.send_files(&peer, file_paths).await
    });
    
    match result {
        Ok(id) => string_to_cstr_ref(&id),
        Err(e) => string_to_cstr_ref(&format!("error: {}", e)),
    }
}

// ============================================================================
// NetworkDiscovery FFI
// ============================================================================

#[no_mangle]
pub extern "C" fn kaal_network_discovery_new(app_state: *mut AppStateOpaque) -> *mut NetworkDiscoveryOpaque {
    if app_state.is_null() { return ptr::null_mut(); }
    let app_state = unsafe { &*app_state };
    
    let discovery = Box::new(NetworkDiscoveryOpaque {
        discovery: app_state.network_discovery.clone(),
    });
    Box::into_raw(discovery)
}

#[no_mangle]
pub extern "C" fn kaal_network_discovery_free(discovery: *mut NetworkDiscoveryOpaque) {
    if !discovery.is_null() {
        unsafe { drop(Box::from_raw(discovery)); }
    }
}

#[no_mangle]
pub extern "C" fn kaal_network_discovery_start(discovery: *mut NetworkDiscoveryOpaque) {
    if discovery.is_null() { return; }
    let discovery = unsafe { &*discovery };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let _ = discovery.discovery.write().await.start().await;
    });
}

#[no_mangle]
pub extern "C" fn kaal_network_discovery_stop(discovery: *mut NetworkDiscoveryOpaque) {
    if discovery.is_null() { return; }
    let discovery = unsafe { &*discovery };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let _ = discovery.discovery.write().await.stop().await;
    });
}

#[no_mangle]
pub extern "C" fn kaal_network_discovery_refresh(discovery: *mut NetworkDiscoveryOpaque) {
    // Trigger refresh
}

#[no_mangle]
pub extern "C" fn kaal_network_discovery_peer_count(discovery: *mut NetworkDiscoveryOpaque) -> c_int {
    if discovery.is_null() { return 0; }
    let discovery = unsafe { &*discovery };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        discovery.discovery.read().await.get_peers().await.len() as c_int
    })
}

#[no_mangle]
pub extern "C" fn kaal_network_discovery_get_peer(discovery: *mut NetworkDiscoveryOpaque, index: c_int) -> *mut PeerDeviceOpaque {
    if discovery.is_null() { return ptr::null_mut(); }
    let discovery = unsafe { &*discovery };
    let rt = tokio::runtime::Runtime::new().unwrap();
    let peers = rt.block_on(async {
        discovery.discovery.read().await.get_peers().await
    });
    
    if index < 0 || index >= peers.len() as c_int {
        return ptr::null_mut();
    }
    
    let peer = Box::new(PeerDeviceOpaque {
        device: peers[index as usize].clone(),
    });
    Box::into_raw(peer)
}

// ============================================================================
// PeerDevice FFI
// ============================================================================

#[no_mangle]
pub extern "C" fn kaal_peer_id(peer: *mut PeerDeviceOpaque) -> *mut c_char {
    if peer.is_null() { return ptr::null_mut(); }
    let peer = unsafe { &*peer };
    string_to_cstr_ref(&peer.device.id)
}

#[no_mangle]
pub extern "C" fn kaal_peer_name(peer: *mut PeerDeviceOpaque) -> *mut c_char {
    if peer.is_null() { return ptr::null_mut(); }
    let peer = unsafe { &*peer };
    string_to_cstr_ref(&peer.device.name)
}

#[no_mangle]
pub extern "C" fn kaal_peer_ip(peer: *mut PeerDeviceOpaque) -> *mut c_char {
    if peer.is_null() { return ptr::null_mut(); }
    let peer = unsafe { &*peer };
    string_to_cstr_ref(&peer.device.ip.to_string())
}

#[no_mangle]
pub extern "C" fn kaal_peer_port(peer: *mut PeerDeviceOpaque) -> c_int {
    if peer.is_null() { return 0; }
    let peer = unsafe { &*peer };
    peer.device.port as c_int
}

#[no_mangle]
pub extern "C" fn kaal_peer_device_type(peer: *mut PeerDeviceOpaque) -> *mut c_char {
    if peer.is_null() { return ptr::null_mut(); }
    let peer = unsafe { &*peer };
    let dt = match peer.device.device_type {
        crate::network::DeviceType::Desktop => "desktop",
        crate::network::DeviceType::Mobile => "mobile",
        crate::network::DeviceType::Tablet => "tablet",
        crate::network::DeviceType::Server => "server",
        crate::network::DeviceType::Unknown => "unknown",
    };
    string_to_cstr_ref(dt)
}

#[no_mangle]
pub extern "C" fn kaal_peer_capabilities(
    peer: *mut PeerDeviceOpaque,
    caps: *mut *const c_char,
    max_caps: c_int,
) -> c_int {
    if peer.is_null() || caps.is_null() || max_caps <= 0 { return 0; }
    let peer = unsafe { &*peer };
    
    let cap_strings: Vec<String> = peer.device.capabilities.iter().map(|c| {
        match c {
            crate::network::Capability::Send => "send",
            crate::network::Capability::Receive => "receive",
            crate::network::Capability::Browse => "browse",
            crate::network::Capability::Stream => "stream",
            crate::network::Capability::Encryption => "encryption",
            crate::network::Capability::Compression => "compression",
            crate::network::Capability::Resume => "resume",
        }.to_string()
    }).collect();
    
    let count = std::cmp::min(cap_strings.len(), max_caps as usize);
    for i in 0..count {
        unsafe {
            *caps.offset(i as isize) = string_to_cstr_ref(&cap_strings[i]);
        }
    }
    count as c_int
}