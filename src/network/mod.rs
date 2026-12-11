//! Network discovery and peer-to-peer communication for LAN file sharing

use anyhow::Result;
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tokio::time::{interval, Duration};
use tracing::{debug, info, warn};

use crate::core::SharingConfig;

pub struct NetworkDiscovery {
    config: SharingConfig,
    mdns: Option<ServiceDaemon>,
    peers: Arc<RwLock<HashMap<String, PeerDevice>>>,
    event_tx: mpsc::UnboundedSender<DiscoveryEvent>,
    event_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<DiscoveryEvent>>>>,
    local_ip: IpAddr,
    service_name: String,
}

#[derive(Debug, Clone)]
pub enum DiscoveryEvent {
    PeerFound(PeerDevice),
    PeerLost(String),
    PeerUpdated(PeerDevice),
    Error(String),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PeerDevice {
    pub id: String,
    pub name: String,
    pub ip: IpAddr,
    pub port: u16,
    pub device_type: DeviceType,
    pub capabilities: Vec<Capability>,
    pub status: PeerStatus,
    pub last_seen: i64,
    pub version: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    Desktop,
    Mobile,
    Tablet,
    Server,
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Capability {
    Send,
    Receive,
    Browse,
    Stream,
    Encryption,
    Compression,
    Resume,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeerStatus {
    Online,
    Busy,
    Away,
    Offline,
}

impl NetworkDiscovery {
    pub async fn new(config: &SharingConfig) -> Result<Self> {
        let local_ip = local_ip_address::local_ip()
            .unwrap_or(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
        let service_name = format!("{}._kaal._tcp.local.", config.device_name);

        let (tx, rx) = mpsc::unbounded_channel();

        Ok(Self {
            config: config.clone(),
            mdns: None,
            peers: Arc::new(RwLock::new(HashMap::new())),
            event_tx: tx,
            event_rx: Arc::new(RwLock::new(Some(rx))),
            local_ip,
            service_name,
        })
    }

    pub async fn start(&mut self) -> Result<()> {
        let mdns = ServiceDaemon::new()?;
        self.mdns = Some(mdns);

        // Register our service
        self.register_service().await?;

        // Start browsing for peers
        self.browse_peers().await?;

        // Start periodic announcement
        self.start_announcement_loop().await;

        info!("Network discovery started on {}", self.local_ip);
        Ok(())
    }

    async fn register_service(&self) -> Result<()> {
        let mdns = self.mdns.as_ref().unwrap();

        let mut txt = HashMap::new();
        txt.insert("name".to_string(), self.config.device_name.clone());
        txt.insert("version".to_string(), env!("CARGO_PKG_VERSION").to_string());
        txt.insert("caps".to_string(), "send,receive,browse,encryption,resume".to_string());
        txt.insert("type".to_string(), "desktop".to_string());

        // Generate hostname from device name
        let hostname = format!("{}.local.", self.config.device_name.replace(' ', "-").to_lowercase());

        let service = ServiceInfo::new(
            "_kaal._tcp.local.",
            &self.service_name,
            &hostname,
            self.local_ip,
            self.config.port,
            Some(txt),
        )?;

        mdns.register(service)?;
        Ok(())
    }

    async fn browse_peers(&self) -> Result<()> {
        let mdns = self.mdns.as_ref().unwrap();
        let receiver = mdns.browse("_kaal._tcp.local.")?;

        let peers = self.peers.clone();
        let event_tx = self.event_tx.clone();
        let local_ip = self.local_ip;
        let config = self.config.clone();

        tokio::spawn(async move {
            while let Ok(event) = receiver.recv_async().await {
                match event {
                    ServiceEvent::ServiceResolved(info) => {
                        let addresses = info.get_addresses();
                        if addresses.iter().any(|ip| *ip == local_ip) {
                            continue; // Skip ourselves
                        }

                        let peer = parse_peer_info(&info);
                        if let Some(peer) = peer {
                            if is_allowed_network(&peer.ip, &config.allowed_networks) {
                                let mut peers_lock = peers.write().await;
                                let is_new = !peers_lock.contains_key(&peer.id);
                                peers_lock.insert(peer.id.clone(), peer.clone());

                                if is_new {
                                    let _ = event_tx.send(DiscoveryEvent::PeerFound(peer));
                                } else {
                                    let _ = event_tx.send(DiscoveryEvent::PeerUpdated(peer));
                                }
                            }
                        }
                    }
                    ServiceEvent::ServiceRemoved(_, name) => {
                        let id = name.trim_end_matches("._kaal._tcp.local.");
                        let mut peers_lock = peers.write().await;
                        if peers_lock.remove(id).is_some() {
                            let _ = event_tx.send(DiscoveryEvent::PeerLost(id.to_string()));
                        }
                    }
                    _ => {}
                }
            }
        });

        Ok(())
    }

    async fn start_announcement_loop(&self) {
        let mdns = self.mdns.clone();
        let service_name = self.service_name.clone();
        let config = self.config.clone();
        let local_ip = self.local_ip;

        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(30));
            loop {
                interval.tick().await;
                if let Some(mdns) = &mdns {
                    if let Err(e) = reannounce_service(mdns, &service_name, local_ip, &config).await {
                        warn!("Failed to reannounce service: {}", e);
                    }
                }
            }
        });
    }

    pub async fn get_peers(&self) -> Vec<PeerDevice> {
        self.peers.read().await.values().cloned().collect()
    }

    pub async fn get_peer(&self, id: &str) -> Option<PeerDevice> {
        self.peers.read().await.get(id).cloned()
    }

    pub async fn take_event_receiver(&mut self) -> Option<mpsc::UnboundedReceiver<DiscoveryEvent>> {
        self.event_rx.write().await.take()
    }

    pub async fn stop(&mut self) -> Result<()> {
        if let Some(mdns) = self.mdns.take() {
            mdns.shutdown()?;
        }
        Ok(())
    }
}

fn parse_peer_info(info: &ServiceInfo) -> Option<PeerDevice> {
    let addresses = info.get_addresses();
    if addresses.is_empty() {
        return None;
    }

    let ip = addresses.iter().next()?.clone();
    let port = info.get_port();
    let txt = info.get_properties();

    let name = txt.get("name")?.to_string();
    let version = txt.get("version").map(|s| s.to_string()).unwrap_or_default();
    let caps_str = txt.get("caps").map(|s| s.to_string()).unwrap_or_default();
    let type_str = txt.get("type").map(|s| s.to_string()).unwrap_or_default();

    let capabilities = caps_str.split(',')
        .filter_map(|c| match c.trim() {
            "send" => Some(Capability::Send),
            "receive" => Some(Capability::Receive),
            "browse" => Some(Capability::Browse),
            "stream" => Some(Capability::Stream),
            "encryption" => Some(Capability::Encryption),
            "compression" => Some(Capability::Compression),
            "resume" => Some(Capability::Resume),
            _ => None,
        })
        .collect();

    let device_type = match type_str.as_str() {
        "desktop" => DeviceType::Desktop,
        "mobile" => DeviceType::Mobile,
        "tablet" => DeviceType::Tablet,
        "server" => DeviceType::Server,
        _ => DeviceType::Unknown,
    };

    Some(PeerDevice {
        id: info.get_fullname().trim_end_matches("._kaal._tcp.local.").to_string(),
        name,
        ip,
        port,
        device_type,
        capabilities,
        status: PeerStatus::Online,
        last_seen: chrono::Utc::now().timestamp(),
        version,
    })
}

async fn reannounce_service(
    mdns: &ServiceDaemon,
    service_name: &str,
    local_ip: IpAddr,
    config: &SharingConfig,
) -> Result<()> {
    let mut txt = HashMap::new();
    txt.insert("name".to_string(), config.device_name.clone());
    txt.insert("version".to_string(), env!("CARGO_PKG_VERSION").to_string());
    txt.insert("caps".to_string(), "send,receive,browse,encryption,resume".to_string());
    txt.insert("type".to_string(), "desktop".to_string());

    // Generate hostname from device name
    let hostname = format!("{}.local.", config.device_name.replace(' ', "-").to_lowercase());

    let service = ServiceInfo::new(
        "_kaal._tcp.local.",
        service_name,
        &hostname,
        local_ip,
        config.port,
        Some(txt),
    )?;

    mdns.register(service)?;
    Ok(())
}

fn is_allowed_network(ip: &IpAddr, allowed: &[String]) -> bool {
    if allowed.is_empty() {
        return true;
    }

    for network in allowed {
        if let Ok(net) = network.parse::<ipnet::IpNet>() {
            if net.contains(ip) {
                return true;
            }
        }
    }
    false
}

// TBW: Network features to add
// - Direct P2P connection (WebRTC/ICE)
// - QUIC transport for faster transfers
// - Bandwidth throttling
// - Transfer prioritization
// - Network quality monitoring
// - VPN/Tailscale integration
// - Bluetooth fallback for discovery