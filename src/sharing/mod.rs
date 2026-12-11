//! LAN file sharing (Airdrop) implementation

use anyhow::{anyhow, Context, Result};
use aes_gcm::{Aes256Gcm, Key, Nonce, aead::{Aead, KeyInit}};
use ring::rand::{SecureRandom, SystemRandom};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{PathBuf};
use std::sync::Arc;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufWriter};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, RwLock, Semaphore};
use tokio::time::{timeout, Duration, Instant};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use futures::StreamExt;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::core::SharingConfig;
use crate::network::PeerDevice;

pub struct SharingManager {
    config: SharingConfig,
    listener: Option<TcpListener>,
    ws_listener: Option<TcpListener>,
    transfers: Arc<RwLock<HashMap<String, TransferItem>>>,
    pending_requests: Arc<RwLock<HashMap<String, PendingRequest>>>,
    semaphore: Arc<Semaphore>,
    event_tx: mpsc::UnboundedSender<SharingEvent>,
    event_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<SharingEvent>>>>,
    encryption_key: Option<[u8; 32]>,
}

#[derive(Debug, Clone)]
pub enum SharingEvent {
    TransferStarted(TransferItem),
    TransferProgress(TransferItem),
    TransferCompleted(TransferItem),
    TransferFailed(TransferItem, String),
    TransferCancelled(String),
    IncomingRequest(PendingRequest),
    RequestAccepted(String),
    RequestRejected(String),
    PeerConnected(PeerDevice),
    PeerDisconnected(String),
    Error(String),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TransferItem {
    pub id: String,
    pub peer_id: String,
    pub peer_name: String,
    pub direction: TransferDirection,
    pub files: Vec<TransferFile>,
    pub total_size: u64,
    pub transferred: u64,
    pub status: TransferStatus,
    pub speed: f64,
    pub eta: Option<u64>,
    pub started_at: i64,
    pub completed_at: Option<i64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransferDirection {
    Send,
    Receive,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TransferStatus {
    Pending,
    Connecting,
    Authenticating,
    Transferring,
    Paused,
    Completed,
    Failed,
    Cancelled,
    Rejected,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TransferFile {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub transferred: u64,
    pub status: TransferStatus,
    pub checksum: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PendingRequest {
    pub id: String,
    pub peer_id: String,
    pub peer_name: String,
    pub files: Vec<TransferFile>,
    pub total_size: u64,
    pub timestamp: i64,
    pub expires_at: i64,
}

impl SharingManager {
    pub async fn new(config: &SharingConfig) -> Result<Self> {
        let (tx, rx) = mpsc::unbounded_channel();
        let semaphore = Arc::new(Semaphore::new(config.max_concurrent_transfers));

        // Generate encryption key if enabled
        let encryption_key = if config.encryption_enabled {
            let mut key = [0u8; 32];
            SystemRandom::new().fill(&mut key).map_err(|e| anyhow!("Failed to generate key: {}", e))?;
            Some(key)
        } else {
            None
        };

        Ok(Self {
            config: config.clone(),
            listener: None,
            ws_listener: None,
            transfers: Arc::new(RwLock::new(HashMap::new())),
            pending_requests: Arc::new(RwLock::new(HashMap::new())),
            semaphore,
            event_tx: tx,
            event_rx: Arc::new(RwLock::new(Some(rx))),
            encryption_key,
        })
    }

    pub async fn start(&mut self) -> Result<()> {
        // Start TCP listener for direct transfers
        let listener = TcpListener::bind(format!("0.0.0.0:{}", self.config.port)).await?;
        let addr = listener.local_addr()?;
        info!("Sharing server listening on {}", addr);
        
        // Start WebSocket listener for signaling
        let ws_listener = TcpListener::bind(format!("0.0.0.0:{}", self.config.port + 1)).await?;
        let ws_addr = ws_listener.local_addr()?;
        info!("WebSocket signaling server listening on {}", ws_addr);

        // Spawn accept loops with owned values
        Self::spawn_tcp_accept_loop(
            listener,
            self.transfers.clone(),
            self.pending_requests.clone(),
            self.event_tx.clone(),
            self.config.clone(),
            self.encryption_key,
            self.semaphore.clone(),
        );
        
        Self::spawn_ws_accept_loop(
            ws_listener,
            self.transfers.clone(),
            self.event_tx.clone(),
        );

        // Store listeners for later use (e.g., stopping)
        self.listener = None; // We don't store them since they're moved
        self.ws_listener = None;

        Ok(())
    }

    fn spawn_tcp_accept_loop(
        listener: TcpListener,
        transfers: Arc<RwLock<HashMap<String, TransferItem>>>,
        pending: Arc<RwLock<HashMap<String, PendingRequest>>>,
        event_tx: mpsc::UnboundedSender<SharingEvent>,
        config: SharingConfig,
        encryption_key: Option<[u8; 32]>,
        semaphore: Arc<Semaphore>,
    ) {
        
        tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((stream, addr)) => {
                        let _permit = semaphore.acquire().await.unwrap();
                        let transfers = transfers.clone();
                        let pending = pending.clone();
                        let event_tx = event_tx.clone();
                        let config = config.clone();
                        let encryption_key = encryption_key;

                        tokio::spawn(async move {
                            if let Err(e) = handle_incoming_connection(stream, addr, transfers, pending, event_tx, config, encryption_key).await {
                                error!("Connection error from {}: {}", addr, e);
                            }
                        });
                    }
                    Err(e) => {
                        error!("Accept error: {}", e);
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                }
            }
        });
    }

    fn spawn_ws_accept_loop(
        listener: TcpListener,
        transfers: Arc<RwLock<HashMap<String, TransferItem>>>,
        event_tx: mpsc::UnboundedSender<SharingEvent>,
    ) {
        
        tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((stream, addr)) => {
                        let transfers = transfers.clone();
                        let event_tx = event_tx.clone();

                        tokio::spawn(async move {
                            if let Ok(ws_stream) = accept_async(stream).await {
                                handle_ws_connection(ws_stream, addr, transfers, event_tx).await;
                            }
                        });
                    }
                    Err(e) => {
                        error!("WS accept error: {}", e);
                    }
                }
            }
        });
    }

    pub async fn send_files(&self, peer: &PeerDevice, files: Vec<PathBuf>) -> Result<String> {
        let transfer_id = Uuid::new_v4().to_string();
        let mut transfer_files = Vec::new();
        let mut total_size = 0u64;

        for path in files {
            let metadata = tokio::fs::metadata(&path).await?;
            total_size += metadata.len();
            transfer_files.push(TransferFile {
                id: Uuid::new_v4().to_string(),
                name: path.file_name().unwrap().to_string_lossy().to_string(),
                path: path.to_string_lossy().to_string(),
                size: metadata.len(),
                transferred: 0,
                status: TransferStatus::Pending,
                checksum: None,
            });
        }

        let transfer = TransferItem {
            id: transfer_id.clone(),
            peer_id: peer.id.clone(),
            peer_name: peer.name.clone(),
            direction: TransferDirection::Send,
            files: transfer_files,
            total_size,
            transferred: 0,
            status: TransferStatus::Connecting,
            speed: 0.0,
            eta: None,
            started_at: chrono::Utc::now().timestamp(),
            completed_at: None,
            error: None,
        };

        self.transfers.write().await.insert(transfer_id.clone(), transfer.clone());
        self.event_tx.send(SharingEvent::TransferStarted(transfer)).ok();

        // Connect to peer and send
        tokio::spawn({
            let transfers = self.transfers.clone();
            let event_tx = self.event_tx.clone();
            let config = self.config.clone();
            let encryption_key = self.encryption_key;
            let transfer_id = transfer_id.clone();
            let peer_addr = SocketAddr::new(peer.ip, peer.port);

            async move {
                if let Err(e) = send_files_to_peer(peer_addr, transfer_id, transfers, event_tx, config, encryption_key).await {
                    error!("Send failed: {}", e);
                }
            }
        });

        Ok(transfer_id)
    }

    pub async fn accept_request(&self, request_id: &str, _save_path: Option<PathBuf>) -> Result<()> {
        let mut pending = self.pending_requests.write().await;
        if let Some(request) = pending.remove(request_id) {
            let transfer = TransferItem {
                id: request_id.to_string(),
                peer_id: request.peer_id.clone(),
                peer_name: request.peer_name.clone(),
                direction: TransferDirection::Receive,
                files: request.files,
                total_size: request.total_size,
                transferred: 0,
                status: TransferStatus::Transferring,
                speed: 0.0,
                eta: None,
                started_at: chrono::Utc::now().timestamp(),
                completed_at: None,
                error: None,
            };

            self.transfers.write().await.insert(request_id.to_string(), transfer.clone());
            self.event_tx.send(SharingEvent::TransferStarted(transfer)).ok();
            self.event_tx.send(SharingEvent::RequestAccepted(request_id.to_string())).ok();
        }
        Ok(())
    }

    pub async fn reject_request(&self, request_id: &str) -> Result<()> {
        let mut pending = self.pending_requests.write().await;
        if pending.remove(request_id).is_some() {
            self.event_tx.send(SharingEvent::RequestRejected(request_id.to_string())).ok();
        }
        Ok(())
    }

    pub async fn cancel_transfer(&self, transfer_id: &str) -> Result<()> {
        let mut transfers = self.transfers.write().await;
        if let Some(transfer) = transfers.get_mut(transfer_id) {
            transfer.status = TransferStatus::Cancelled;
            self.event_tx.send(SharingEvent::TransferCancelled(transfer_id.to_string())).ok();
        }
        Ok(())
    }

    pub async fn pause_transfer(&self, transfer_id: &str) -> Result<()> {
        let mut transfers = self.transfers.write().await;
        if let Some(transfer) = transfers.get_mut(transfer_id) {
            transfer.status = TransferStatus::Paused;
        }
        Ok(())
    }

    pub async fn resume_transfer(&self, transfer_id: &str) -> Result<()> {
        let mut transfers = self.transfers.write().await;
        if let Some(transfer) = transfers.get_mut(transfer_id) {
            transfer.status = TransferStatus::Transferring;
        }
        Ok(())
    }

    pub async fn get_transfers(&self) -> Vec<TransferItem> {
        self.transfers.read().await.values().cloned().collect()
    }

    pub async fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    pub async fn set_enabled(&mut self, enabled: bool) {
        self.config.enabled = enabled;
    }

    pub async fn get_pending_requests(&self) -> Vec<PendingRequest> {
        self.pending_requests.read().await.values().cloned().collect()
    }

    pub async fn take_event_receiver(&mut self) -> Option<mpsc::UnboundedReceiver<SharingEvent>> {
        self.event_rx.write().await.take()
    }

    pub async fn stop(&mut self) -> Result<()> {
        if let Some(listener) = self.listener.take() {
            drop(listener);
        }
        if let Some(ws_listener) = self.ws_listener.take() {
            drop(ws_listener);
        }
        Ok(())
    }
}

async fn handle_incoming_connection(
    mut stream: TcpStream,
    addr: SocketAddr,
    transfers: Arc<RwLock<HashMap<String, TransferItem>>>,
    pending: Arc<RwLock<HashMap<String, PendingRequest>>>,
    event_tx: mpsc::UnboundedSender<SharingEvent>,
    config: SharingConfig,
    encryption_key: Option<[u8; 32]>,
) -> Result<()> {
    // Read protocol header
    let mut header = [0u8; 4];
    stream.read_exact(&mut header).await?;
    
    if &header != b"KAAL" {
        return Err(anyhow!("Invalid protocol"));
    }

    // Read message type
    let mut msg_type = [0u8; 1];
    stream.read_exact(&mut msg_type).await?;

    match msg_type[0] {
        0x01 => handle_file_transfer(stream, addr, transfers, event_tx, config, encryption_key).await,
        0x02 => handle_transfer_request(stream, addr, pending, event_tx, config).await,
        _ => Err(anyhow!("Unknown message type")),
    }
}

async fn handle_file_transfer(
    mut stream: TcpStream,
    addr: SocketAddr,
    transfers: Arc<RwLock<HashMap<String, TransferItem>>>,
    event_tx: mpsc::UnboundedSender<SharingEvent>,
    config: SharingConfig,
    encryption_key: Option<[u8; 32]>,
) -> Result<()> {
    // Read transfer ID
    let mut id_len = [0u8; 2];
    stream.read_exact(&mut id_len).await?;
    let id_len = u16::from_be_bytes(id_len) as usize;
    
    let mut transfer_id = vec![0u8; id_len];
    stream.read_exact(&mut transfer_id).await?;
    let transfer_id = String::from_utf8(transfer_id)?;

    // Get or create transfer
    let save_path = config.save_path.clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| directories::UserDirs::new().unwrap().download_dir().unwrap().to_path_buf());

    let mut transfer = {
        let mut transfers_lock = transfers.write().await;
        transfers_lock.entry(transfer_id.clone()).or_insert_with(|| TransferItem {
            id: transfer_id.clone(),
            peer_id: addr.ip().to_string(),
            peer_name: "Unknown".to_string(),
            direction: TransferDirection::Receive,
            files: Vec::new(),
            total_size: 0,
            transferred: 0,
            status: TransferStatus::Transferring,
            speed: 0.0,
            eta: None,
            started_at: chrono::Utc::now().timestamp(),
            completed_at: None,
            error: None,
        }).clone()
    };

    // Receive files
    let start_time = Instant::now();
    let mut total_received = 0u64;

    // Read number of files
    let mut file_count = [0u8; 2];
    stream.read_exact(&mut file_count).await?;
    let file_count = u16::from_be_bytes(file_count);

    for _ in 0..file_count {
        // Read file info
        let mut name_len = [0u8; 2];
        stream.read_exact(&mut name_len).await?;
        let name_len = u16::from_be_bytes(name_len) as usize;
        
        let mut name = vec![0u8; name_len];
        stream.read_exact(&mut name).await?;
        let name = String::from_utf8(name)?;

        let mut size_bytes = [0u8; 8];
        stream.read_exact(&mut size_bytes).await?;
        let file_size = u64::from_be_bytes(size_bytes);

        let file_path = save_path.join(&name);
        let mut file = File::create(&file_path).await?;
        let mut writer = BufWriter::new(file);

        let mut buffer = vec![0u8; 1024 * 1024]; // 1MB buffer
        let mut received = 0u64;

        while received < file_size {
            let to_read = std::cmp::min(buffer.len() as u64, file_size - received) as usize;
            let n = stream.read_exact(&mut buffer[..to_read]).await?;
            
            // Decrypt if needed
            let data = if let Some(key) = encryption_key {
                decrypt_data(&buffer[..n], &key).context("Failed to decrypt data")?
            } else {
                buffer[..n].to_vec()
            };

            writer.write_all(&data).await?;
            received += n as u64;
            total_received += n as u64;
            transfer.transferred = total_received;

            // Update progress
            let elapsed = start_time.elapsed().as_secs_f64();
            if elapsed > 0.0 {
                transfer.speed = total_received as f64 / elapsed;
                if transfer.speed > 0.0 {
                    transfer.eta = Some(((transfer.total_size - total_received) as f64 / transfer.speed) as u64);
                }
            }

            // Update transfer in map
            {
                let mut transfers_lock = transfers.write().await;
                if let Some(t) = transfers_lock.get_mut(&transfer_id) {
                    *t = transfer.clone();
                }
            }

            event_tx.send(SharingEvent::TransferProgress(transfer.clone())).ok();

            // Check if cancelled
            {
                let transfers_lock = transfers.read().await;
                if let Some(t) = transfers_lock.get(&transfer_id) {
                    if t.status == TransferStatus::Cancelled {
                        return Ok(());
                    }
                }
            }
        }

        writer.flush().await?;
        
        // Update file status
        {
            let mut transfers_lock = transfers.write().await;
            if let Some(t) = transfers_lock.get_mut(&transfer_id) {
                if let Some(f) = t.files.iter_mut().find(|f| f.name == name) {
                    f.transferred = file_size;
                    f.status = TransferStatus::Completed;
                }
            }
        }
    }

    // Complete transfer
    transfer.status = TransferStatus::Completed;
    transfer.completed_at = Some(chrono::Utc::now().timestamp());
    transfer.transferred = transfer.total_size;
    
    {
        let mut transfers_lock = transfers.write().await;
        transfers_lock.insert(transfer_id, transfer.clone());
    }
    
    event_tx.send(SharingEvent::TransferCompleted(transfer)).ok();

    Ok(())
}

async fn handle_transfer_request(
    mut stream: TcpStream,
    addr: SocketAddr,
    pending: Arc<RwLock<HashMap<String, PendingRequest>>>,
    event_tx: mpsc::UnboundedSender<SharingEvent>,
    config: SharingConfig,
) -> Result<()> {
    // Read request ID
    let mut id_len = [0u8; 2];
    stream.read_exact(&mut id_len).await?;
    let id_len = u16::from_be_bytes(id_len) as usize;
    
    let mut request_id = vec![0u8; id_len];
    stream.read_exact(&mut request_id).await?;
    let request_id = String::from_utf8(request_id)?;

    // Read file count
    let mut file_count = [0u8; 2];
    stream.read_exact(&mut file_count).await?;
    let file_count = u16::from_be_bytes(file_count);

    let mut files = Vec::new();
    let mut total_size = 0u64;

    for _ in 0..file_count {
        let mut name_len = [0u8; 2];
        stream.read_exact(&mut name_len).await?;
        let name_len = u16::from_be_bytes(name_len) as usize;
        
        let mut name = vec![0u8; name_len];
        stream.read_exact(&mut name).await?;
        let name = String::from_utf8(name)?;

        let mut size_bytes = [0u8; 8];
        stream.read_exact(&mut size_bytes).await?;
        let size = u64::from_be_bytes(size_bytes);

        total_size += size;
        files.push(TransferFile {
            id: Uuid::new_v4().to_string(),
            name,
            path: String::new(),
            size,
            transferred: 0,
            status: TransferStatus::Pending,
            checksum: None,
        });
    }

    let request = PendingRequest {
        id: request_id.clone(),
        peer_id: addr.ip().to_string(),
        peer_name: "Unknown".to_string(),
        files,
        total_size,
        timestamp: chrono::Utc::now().timestamp(),
        expires_at: chrono::Utc::now().timestamp() + config.transfer_timeout_secs as i64,
    };

    pending.write().await.insert(request_id.clone(), request.clone());
    event_tx.send(SharingEvent::IncomingRequest(request)).ok();

    // Send acknowledgment
    stream.write_all(b"OK").await?;

    Ok(())
}

async fn send_files_to_peer(
    peer_addr: SocketAddr,
    transfer_id: String,
    transfers: Arc<RwLock<HashMap<String, TransferItem>>>,
    event_tx: mpsc::UnboundedSender<SharingEvent>,
    config: SharingConfig,
    encryption_key: Option<[u8; 32]>,
) -> Result<()> {
    let mut stream = timeout(Duration::from_secs(10), TcpStream::connect(peer_addr)).await??;

    // Write protocol header
    stream.write_all(b"KAAL").await?;
    stream.write_all(&[0x01]).await?; // File transfer

    // Write transfer ID
    let id_bytes = transfer_id.as_bytes();
    stream.write_all(&(id_bytes.len() as u16).to_be_bytes()).await?;
    stream.write_all(id_bytes).await?;

    // Get transfer info
    let transfer = {
        let transfers_lock = transfers.read().await;
        transfers_lock.get(&transfer_id).cloned()
    };

    if let Some(mut transfer) = transfer {
        // Write file count
        stream.write_all(&(transfer.files.len() as u16).to_be_bytes()).await?;

        let start_time = Instant::now();
        let mut total_sent = 0u64;

        for file in &transfer.files {
            // Write file info
            let name_bytes = file.name.as_bytes();
            stream.write_all(&(name_bytes.len() as u16).to_be_bytes()).await?;
            stream.write_all(name_bytes).await?;
            stream.write_all(&file.size.to_be_bytes()).await?;

            // Read and send file
            let mut file_handle = File::open(&file.path).await?;
            let mut buffer = vec![0u8; 1024 * 1024];
            let mut sent = 0u64;

            while sent < file.size {
                let to_read = std::cmp::min(buffer.len() as u64, file.size - sent) as usize;
                let n = file_handle.read(&mut buffer[..to_read]).await?;
                
                if n == 0 {
                    break;
                }

                // Encrypt if needed
                let data = if let Some(key) = encryption_key {
                    encrypt_data(&buffer[..n], &key).context("Failed to encrypt data")?
                } else {
                    buffer[..n].to_vec()
                };

                stream.write_all(&data).await?;
                sent += n as u64;
                total_sent += n as u64;
                transfer.transferred = total_sent;

                // Update progress
                let elapsed = start_time.elapsed().as_secs_f64();
                if elapsed > 0.0 {
                    transfer.speed = total_sent as f64 / elapsed;
                    if transfer.speed > 0.0 {
                        transfer.eta = Some(((transfer.total_size - total_sent) as f64 / transfer.speed) as u64);
                    }
                }

                {
                    let mut transfers_lock = transfers.write().await;
                    if let Some(t) = transfers_lock.get_mut(&transfer_id) {
                        *t = transfer.clone();
                    }
                }

                event_tx.send(SharingEvent::TransferProgress(transfer.clone())).ok();

                // Check if cancelled
                {
                    let transfers_lock = transfers.read().await;
                    if let Some(t) = transfers_lock.get(&transfer_id) {
                        if t.status == TransferStatus::Cancelled {
                            return Ok(());
                        }
                    }
                }
            }
        }

        transfer.status = TransferStatus::Completed;
        transfer.completed_at = Some(chrono::Utc::now().timestamp());
        
        {
            let mut transfers_lock = transfers.write().await;
            transfers_lock.insert(transfer_id, transfer.clone());
        }
        
        event_tx.send(SharingEvent::TransferCompleted(transfer)).ok();
    }

    Ok(())
}

async fn handle_ws_connection(
    mut ws_stream: tokio_tungstenite::WebSocketStream<TcpStream>,
    addr: SocketAddr,
    transfers: Arc<RwLock<HashMap<String, TransferItem>>>,
    event_tx: mpsc::UnboundedSender<SharingEvent>,
) {
    // Handle WebSocket signaling for connection negotiation
    while let Some(msg) = ws_stream.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                // Handle signaling messages
                debug!("WS message from {}: {}", addr, text);
            }
            Ok(Message::Close(_)) => break,
            Err(e) => {
                error!("WS error: {}", e);
                break;
            }
            _ => {}
        }
    }
}

fn encrypt_data(data: &[u8], key: &[u8; 32]) -> Result<Vec<u8>> {
    let key_array: aes_gcm::aead::generic_array::GenericArray<u8, aes_gcm::aead::generic_array::typenum::U32> = 
        *aes_gcm::aead::generic_array::GenericArray::from_slice(key);
    let cipher = Aes256Gcm::new(&key_array);
    let nonce_bytes: [u8; 12] = rand::random::<[u8; 12]>();
    let nonce = Nonce::from_slice(&nonce_bytes);
    
    let mut ciphertext = cipher.encrypt(nonce, data)
        .map_err(|e| anyhow!("Encryption failed: {}", e))?;
    let mut result = nonce_bytes.to_vec();
    result.append(&mut ciphertext);
    Ok(result)
}

fn decrypt_data(data: &[u8], key: &[u8; 32]) -> Result<Vec<u8>> {
    if data.len() < 12 {
        return Err(anyhow!("Invalid encrypted data"));
    }
    
    let key_array: aes_gcm::aead::generic_array::GenericArray<u8, aes_gcm::aead::generic_array::typenum::U32> = 
        *aes_gcm::aead::generic_array::GenericArray::from_slice(key);
    let cipher = Aes256Gcm::new(&key_array);
    let nonce = Nonce::from_slice(&data[..12]);
    let ciphertext = &data[12..];
    
    let plaintext = cipher.decrypt(nonce, ciphertext)
        .map_err(|e| anyhow!("Decryption failed: {}", e))?;
    Ok(plaintext)
}

// TBW: Sharing features to add
// - Resume interrupted transfers
// - Parallel chunked transfers
// - Bandwidth limiting
// - Transfer scheduling
// - QR code for easy pairing
// - Group sharing (multiple recipients)
// - File preview before accept
// - Transfer history/log
// - Integration with system share dialog
// - Android/iOS companion apps