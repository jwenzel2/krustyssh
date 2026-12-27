use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::options::SessionOverrides;
use crate::models::tunnel::TunnelConfig;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AuthMethod {
    Password,
    PublicKey,
    Both,
}

impl std::fmt::Display for AuthMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthMethod::Password => write!(f, "Password"),
            AuthMethod::PublicKey => write!(f, "Public Key"),
            AuthMethod::Both => write!(f, "Both"),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum KeyAlgorithm {
    Ed25519,
    EcdsaNistP256,
    RsaSha2_256,
    RsaSha2_512,
    Rsa,
}

impl std::fmt::Display for KeyAlgorithm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KeyAlgorithm::Ed25519 => write!(f, "Ed25519"),
            KeyAlgorithm::EcdsaNistP256 => write!(f, "ECDSA NIST P-256"),
            KeyAlgorithm::RsaSha2_256 => write!(f, "RSA SHA2-256"),
            KeyAlgorithm::RsaSha2_512 => write!(f, "RSA SHA2-512"),
            KeyAlgorithm::Rsa => write!(f, "RSA (legacy)"),
        }
    }
}

impl KeyAlgorithm {
    pub fn all() -> &'static [KeyAlgorithm] {
        &[
            KeyAlgorithm::Ed25519,
            KeyAlgorithm::EcdsaNistP256,
            KeyAlgorithm::RsaSha2_512,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPairMeta {
    pub id: Uuid,
    pub name: String,
    pub algorithm: KeyAlgorithm,
    pub public_key_fingerprint: String,
    pub created_at: i64,
    pub private_key_filename: String,
    pub public_key_filename: String,
    #[serde(default)]
    pub has_passphrase: bool,
}

/// Which backend a connection uses. Profiles saved before Telnet and
/// Serial support have no `protocol` field and load as SSH.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Protocol {
    #[default]
    Ssh,
    Telnet,
    Serial,
}

impl Protocol {
    pub fn from_index(i: i32) -> Self {
        match i {
            1 => Protocol::Telnet,
            2 => Protocol::Serial,
            _ => Protocol::Ssh,
        }
    }

    pub fn index(self) -> i32 {
        match self {
            Protocol::Ssh => 0,
            Protocol::Telnet => 1,
            Protocol::Serial => 2,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Protocol::Ssh => "ssh",
            Protocol::Telnet => "telnet",
            Protocol::Serial => "serial",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Protocol::Ssh => "SSH",
            Protocol::Telnet => "Telnet",
            Protocol::Serial => "Serial",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Parity {
    #[default]
    None,
    Odd,
    Even,
    Mark,
    Space,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum FlowControl {
    None,
    #[default]
    XonXoff,
    RtsCts,
    DsrDtr,
}

/// Serial line settings (PuTTY's Connection > Serial page).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SerialConfig {
    /// Device path, e.g. /dev/ttyUSB0.
    pub line: String,
    pub speed: u32,
    /// 5–8.
    pub data_bits: u8,
    /// Stop bits in halves: 2 = 1, 3 = 1.5, 4 = 2 (as PuTTY stores them).
    pub stop_halfbits: u8,
    pub parity: Parity,
    pub flow_control: FlowControl,
}

impl Default for SerialConfig {
    fn default() -> Self {
        Self {
            line: "/dev/ttyS0".into(),
            speed: 9600,
            data_bits: 8,
            stop_halfbits: 2,
            parity: Parity::None,
            flow_control: FlowControl::XonXoff,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionProfile {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub protocol: Protocol,
    pub hostname: String,
    pub port: u16,
    pub username: String,
    pub auth_method: AuthMethod,
    pub key_pair_id: Option<Uuid>,
    /// Ephemeral private key file path used only by Quick Connect (never persisted).
    #[serde(skip)]
    pub private_key_path: Option<std::path::PathBuf>,
    #[serde(default)]
    pub use_cloudflare_tunnel: bool,
    pub tunnels: Vec<TunnelConfig>,
    /// Used when `protocol` is Serial.
    #[serde(default)]
    pub serial: SerialConfig,
    /// Per-connection overrides of the global session options.
    #[serde(default, skip_serializing_if = "SessionOverrides::is_empty")]
    pub overrides: SessionOverrides,
    pub created_at: i64,
    pub updated_at: i64,
}

impl ConnectionProfile {
    pub fn new(name: String, hostname: String, port: u16, username: String) -> Self {
        let now = chrono_timestamp();
        Self {
            id: Uuid::new_v4(),
            name,
            protocol: Protocol::Ssh,
            hostname,
            port,
            username,
            auth_method: AuthMethod::Password,
            key_pair_id: None,
            private_key_path: None,
            use_cloudflare_tunnel: false,
            tunnels: Vec::new(),
            serial: SerialConfig::default(),
            overrides: SessionOverrides::default(),
            created_at: now,
            updated_at: now,
        }
    }
}

impl ConnectionProfile {
    /// Second line of the sidebar entry.
    pub fn subtitle(&self) -> String {
        match self.protocol {
            Protocol::Ssh => format!("{}@{}:{}", self.username, self.hostname, self.port),
            Protocol::Telnet if self.username.is_empty() => {
                format!("telnet://{}:{}", self.hostname, self.port)
            }
            Protocol::Telnet => {
                format!("telnet://{}@{}:{}", self.username, self.hostname, self.port)
            }
            Protocol::Serial => format!("{} @ {} baud", self.serial.line, self.serial.speed),
        }
    }
}

fn chrono_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_profile_loads_without_overrides() {
        let json = r#"{
            "id": "6f1c1c1e-8f7a-4a52-9a50-4d1f2b7c9e11", "name": "box",
            "hostname": "example.org", "port": 22, "username": "me",
            "auth_method": "Password", "key_pair_id": null, "tunnels": [],
            "created_at": 0, "updated_at": 0
        }"#;
        let p: ConnectionProfile = serde_json::from_str(json).unwrap();
        assert!(p.overrides.is_empty());
        assert!(!serde_json::to_string(&p).unwrap().contains("overrides"));
        assert_eq!(p.protocol, Protocol::Ssh);
        assert_eq!(p.serial, SerialConfig::default());
    }

    #[test]
    fn subtitle_depends_on_protocol() {
        let mut p = ConnectionProfile::new("r".into(), "router".into(), 23, String::new());
        p.protocol = Protocol::Telnet;
        assert_eq!(p.subtitle(), "telnet://router:23");
        p.protocol = Protocol::Serial;
        p.serial.line = "/dev/ttyUSB0".into();
        p.serial.speed = 115200;
        assert_eq!(p.subtitle(), "/dev/ttyUSB0 @ 115200 baud");
    }
}
