use uuid::Uuid;

use super::types::KeyItem;
use crate::app::SharedState;
use crate::keys::generate::{generate_keypair, import_keypair};
use crate::keys::storage::KeyStore;
use crate::models::connection::{AuthMethod, ConnectionProfile, KeyAlgorithm, Protocol, SerialConfig};
use crate::models::options::SessionOverrides;
use crate::models::tunnel::TunnelConfig;

/// Build key names list for the connection dialog.
pub fn build_key_names(state: &SharedState) -> (Vec<String>, Vec<Uuid>) {
    let store = state.key_store.lock().unwrap();
    let mut names = vec!["(None)".to_string()];
    let mut ids = vec![Uuid::nil()];
    for k in &store.keys {
        names.push(format!("{} ({})", k.name, k.algorithm));
        ids.push(k.id);
    }
    (names, ids)
}

/// Build the stored keys list for the key manager.
pub fn build_key_items(state: &SharedState) -> Vec<KeyItem> {
    let store = state.key_store.lock().unwrap();
    store
        .keys
        .iter()
        .map(|k| {
            let pub_preview = KeyStore::read_public_key(&k.id)
                .map(|key_text| {
                    let trimmed = key_text.trim();
                    if trimmed.len() > 60 {
                        format!("{}…", &trimmed[..60])
                    } else {
                        trimmed.to_string()
                    }
                })
                .unwrap_or_else(|_| k.public_key_fingerprint.clone());
            KeyItem {
                subtitle: format!("{} - {}", k.algorithm, pub_preview),
            }
        })
        .collect()
}

/// Save a connection profile (create or update).
pub fn save_connection_profile(
    state: &SharedState,
    conn_name: &str,
    hostname: &str,
    protocol: Protocol,
    port: u16,
    username: &str,
    serial: SerialConfig,
    use_cloudflare_tunnel: bool,
    auth_method_index: i32,
    key_ids: &[Uuid],
    key_index: i32,
    tunnels: Vec<TunnelConfig>,
    overrides: SessionOverrides,
    existing_id: Option<Uuid>,
    existing_created_at: Option<i64>,
) -> Result<(), String> {
    match protocol {
        Protocol::Ssh if conn_name.is_empty() || hostname.is_empty() || username.is_empty() => {
            return Err("Name, hostname, and username are required.".to_string());
        }
        Protocol::Telnet if conn_name.is_empty() || hostname.is_empty() => {
            return Err("Name and hostname are required.".to_string());
        }
        Protocol::Serial if conn_name.is_empty() || serial.line.trim().is_empty() => {
            return Err("Name and serial line are required.".to_string());
        }
        Protocol::Serial if serial.speed == 0 => {
            return Err("Serial speed must be greater than zero.".to_string());
        }
        _ => {}
    }
    if protocol != Protocol::Serial && port == 0 {
        return Err("Port must be between 1 and 65535.".to_string());
    }

    let auth_method = match auth_method_index {
        0 => AuthMethod::Password,
        1 => AuthMethod::PublicKey,
        2 => AuthMethod::Both,
        _ => AuthMethod::Password,
    };

    let key_idx = key_index as usize;
    let key_pair_id = if key_idx > 0 && key_idx < key_ids.len() {
        Some(key_ids[key_idx])
    } else {
        None
    };

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    let profile = ConnectionProfile {
        id: existing_id.unwrap_or_else(Uuid::new_v4),
        name: conn_name.to_string(),
        protocol,
        hostname: hostname.to_string(),
        port,
        username: username.to_string(),
        auth_method,
        key_pair_id,
        private_key_path: None,
        use_cloudflare_tunnel,
        tunnels,
        serial,
        overrides,
        created_at: existing_created_at.unwrap_or(now),
        updated_at: now,
    };

    let mut store = state.profile_store.lock().unwrap();
    if existing_id.is_some() {
        let _ = store.update(profile);
    } else {
        let _ = store.add(profile);
    }

    Ok(())
}

/// Delete a connection profile by index.
pub fn delete_connection(state: &SharedState, index: usize) {
    let mut store = state.profile_store.lock().unwrap();
    if let Some(profile) = store.profiles.get(index) {
        let id = profile.id;
        let _ = store.remove(&id);
    }
}

/// Generate a new SSH key.
pub fn generate_key(
    state: &SharedState,
    name: &str,
    passphrase: &str,
    algo_index: i32,
) -> Result<String, String> {
    if name.is_empty() {
        return Err("Key name is required.".to_string());
    }

    let algorithm = match algo_index {
        0 => KeyAlgorithm::Ed25519,
        1 => KeyAlgorithm::EcdsaNistP256,
        2 => KeyAlgorithm::RsaSha2_512,
        _ => KeyAlgorithm::Ed25519,
    };

    let passphrase_opt = if passphrase.is_empty() {
        None
    } else {
        Some(passphrase)
    };

    match generate_keypair(name, algorithm, passphrase_opt) {
        Ok(meta) => {
            let algo_name = meta.algorithm.to_string();
            let mut store = state.key_store.lock().unwrap();
            if let Err(e) = store.add(meta) {
                return Err(format!("Failed to save key: {e}"));
            }
            Ok(algo_name)
        }
        Err(e) => Err(format!("Key generation failed: {e}")),
    }
}

/// Import an existing SSH key.
pub fn import_key(
    state: &SharedState,
    name: &str,
    private_path: &str,
    public_path: &str,
) -> Result<String, String> {
    if name.is_empty() {
        return Err("Key name is required.".to_string());
    }
    if private_path == "No file selected" || public_path == "No file selected" {
        return Err("Please select both private and public key files.".to_string());
    }

    let priv_path = std::path::PathBuf::from(private_path);
    let pub_path = std::path::PathBuf::from(public_path);

    match import_keypair(name, &priv_path, &pub_path) {
        Ok(meta) => {
            let algo_name = meta.algorithm.to_string();
            let mut store = state.key_store.lock().unwrap();
            if let Err(e) = store.add(meta) {
                return Err(format!("Failed to save imported key: {e}"));
            }
            Ok(format!(
                "Successfully imported {} key \"{}\".",
                algo_name, name
            ))
        }
        Err(e) => Err(format!("Import failed: {e}")),
    }
}

/// Delete a key by index.
pub fn delete_key_by_index(state: &SharedState, index: usize) {
    let mut store = state.key_store.lock().unwrap();
    if let Some(key) = store.keys.get(index) {
        let id = key.id;
        let _ = store.remove(&id);
    }
}

/// Copy a public key to clipboard.
pub fn copy_public_key(state: &SharedState, index: usize) -> Result<String, String> {
    let store = state.key_store.lock().unwrap();
    if let Some(key) = store.keys.get(index) {
        let id = key.id;
        drop(store);
        KeyStore::read_public_key(&id).map_err(|e| format!("Failed to read public key: {e}"))
    } else {
        Err("Key not found.".to_string())
    }
}

/// Save preferences.
/// Parse the port forwards sent by the connection dialog as a JSON array of
/// `{id, name, local_host, local_port, remote_host, remote_port, enabled}`.
/// An empty or missing `id` means a new forward.
pub fn parse_tunnels_json(json: &str) -> Result<Vec<TunnelConfig>, String> {
    use serde_json::Value;

    if json.trim().is_empty() {
        return Ok(Vec::new());
    }
    let arr: Vec<Value> =
        serde_json::from_str(json).map_err(|e| format!("Invalid port forward list: {e}"))?;

    let port = |v: &Value, field: &str| -> Result<u16, String> {
        v.get(field)
            .and_then(Value::as_u64)
            .filter(|p| (1..=65535).contains(p))
            .map(|p| p as u16)
            .ok_or_else(|| format!("Port forward has an invalid {}.", field.replace('_', " ")))
    };
    let text = |v: &Value, field: &str| -> String {
        v.get(field).and_then(Value::as_str).unwrap_or("").trim().to_string()
    };

    let mut out = Vec::with_capacity(arr.len());
    for v in &arr {
        let local_port = port(v, "local_port")?;
        let remote_port = port(v, "remote_port")?;
        let mut local_host = text(v, "local_host");
        if local_host.is_empty() {
            local_host = "127.0.0.1".into();
        }
        let remote_host = text(v, "remote_host");
        if remote_host.is_empty() {
            return Err("Port forward needs a destination host.".into());
        }
        let mut name = text(v, "name");
        if name.is_empty() {
            name = format!("{local_port} \u{2192} {remote_host}:{remote_port}");
        }
        let id = Uuid::parse_str(&text(v, "id")).unwrap_or_else(|_| Uuid::new_v4());
        out.push(TunnelConfig {
            id,
            name,
            tunnel_type: crate::models::tunnel::TunnelType::LocalForward,
            local_host,
            local_port,
            remote_host,
            remote_port,
            enabled: v.get("enabled").and_then(Value::as_bool).unwrap_or(true),
        });
    }

    for (i, a) in out.iter().enumerate() {
        if out[..i]
            .iter()
            .any(|b| b.local_port == a.local_port && b.local_host == a.local_host)
        {
            return Err(format!(
                "Two port forwards listen on {}:{}.",
                a.local_host, a.local_port
            ));
        }
    }
    Ok(out)
}

/// Expand a leading `~` or `~/` using `$HOME`.
pub fn expand_tilde_path(raw: &str) -> std::path::PathBuf {
    let trimmed = raw.trim();
    if trimmed == "~" {
        if let Some(home) = std::env::var_os("HOME") {
            return std::path::PathBuf::from(home);
        }
    } else if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return std::path::PathBuf::from(home).join(rest);
        }
    }
    std::path::PathBuf::from(trimmed)
}

/// Validate a private key file on disk and report whether it requires a passphrase.
pub fn inspect_private_key_file(raw_path: &str) -> Result<(std::path::PathBuf, bool), String> {
    if raw_path.trim().is_empty() {
        return Err("Please select an SSH private key file.".to_string());
    }
    let path = expand_tilde_path(raw_path);
    if !path.exists() {
        return Err(format!("SSH key file not found: {}", path.display()));
    }
    if path.is_dir() {
        return Err(format!("'{}' is a directory, not a key file.", path.display()));
    }

    let data = zeroize::Zeroizing::new(
        std::fs::read_to_string(&path)
            .map_err(|e| format!("Cannot read SSH key file '{}': {e}", path.display()))?,
    );

    match russh_keys::decode_secret_key(&data, None) {
        Ok(_) => Ok((path, false)),
        Err(russh_keys::Error::KeyIsEncrypted) => Ok((path, true)),
        Err(e) => {
            if ssh_key::PrivateKey::from_openssh(&data).is_ok_and(|pk| pk.is_encrypted())
                || data.contains("-----BEGIN ENCRYPTED PRIVATE KEY-----")
                || data.contains("Proc-Type: 4,ENCRYPTED")
                || data.contains("DEK-Info:")
            {
                return Ok((path, true));
            }
            if ssh_key::PublicKey::from_openssh(data.trim()).is_ok()
                || russh_keys::parse_public_key_base64(data.trim()).is_ok()
            {
                return Err(
                    "Selected file is an SSH public key. Please select the private key file instead."
                        .to_string(),
                );
            }
            Err(format!("Invalid or unsupported SSH private key file: {e}"))
        }
    }
}

/// Verify that `passphrase` unlocks the private key at `path`.
pub fn verify_private_key_passphrase(
    path: &std::path::Path,
    passphrase: &str,
) -> Result<(), String> {
    let pass_opt = if passphrase.is_empty() {
        None
    } else {
        Some(passphrase)
    };
    russh_keys::load_secret_key(path, pass_opt)
        .map(|_| ())
        .map_err(|_| "Incorrect key passphrase or unsupported encrypted key format.".to_string())
}

/// Build an in-memory, unsaved `ConnectionProfile` for Quick Connect and
/// return `(profile, needs_key_passphrase)`.
pub fn build_quick_connection_profile(
    state: &SharedState,
    hostname: &str,
    protocol: Protocol,
    port: u16,
    username: &str,
    serial: SerialConfig,
    use_cloudflare_tunnel: bool,
    auth_method_index: i32,
    key_index: i32,
    use_key_file: bool,
    key_file_path: &str,
    tunnels: Vec<TunnelConfig>,
    overrides: SessionOverrides,
) -> Result<(ConnectionProfile, bool), String> {
    let hostname = hostname.trim();
    // Quick Telnet and Serial sessions are plain terminals: any login happens
    // at the remote prompt, so a username is never sent on the user's behalf.
    let username = if protocol == Protocol::Ssh { username.trim() } else { "" };

    match protocol {
        Protocol::Ssh if hostname.is_empty() || username.is_empty() => {
            return Err("Hostname and username are required.".to_string());
        }
        Protocol::Telnet if hostname.is_empty() => {
            return Err("Hostname is required.".to_string());
        }
        Protocol::Serial if serial.line.trim().is_empty() => {
            return Err("Serial line is required.".to_string());
        }
        Protocol::Serial if serial.speed == 0 => {
            return Err("Serial speed must be greater than zero.".to_string());
        }
        _ => {}
    }
    if protocol != Protocol::Serial && port == 0 {
        return Err("Port must be between 1 and 65535.".to_string());
    }

    let auth_method = match auth_method_index {
        0 => AuthMethod::Password,
        1 => AuthMethod::PublicKey,
        2 => AuthMethod::Both,
        _ => AuthMethod::Password,
    };

    let mut key_pair_id = None;
    let mut private_key_path = None;
    let mut needs_key_passphrase = false;

    if protocol == Protocol::Ssh && matches!(auth_method, AuthMethod::PublicKey | AuthMethod::Both)
    {
        if use_key_file {
            let (resolved, encrypted) = inspect_private_key_file(key_file_path)?;
            private_key_path = Some(resolved);
            needs_key_passphrase = encrypted;
        } else {
            let (_, key_ids) = build_key_names(state);
            let idx = key_index as usize;
            if idx == 0 || idx >= key_ids.len() {
                return Err("Please select an SSH key or load one from a file.".to_string());
            }
            let id = key_ids[idx];
            key_pair_id = Some(id);
            let key_store = state.key_store.lock().unwrap();
            needs_key_passphrase = key_store.get(&id).is_some_and(|k| k.has_passphrase);
        }
    }

    let display_name = match protocol {
        Protocol::Ssh if port == 22 => format!("{username}@{hostname}"),
        Protocol::Ssh => format!("{username}@{hostname}:{port}"),
        Protocol::Telnet if port == 23 => hostname.to_string(),
        Protocol::Telnet => format!("{hostname}:{port}"),
        Protocol::Serial => format!("{} @ {}", serial.line.trim(), serial.speed),
    };

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    let profile = ConnectionProfile {
        id: Uuid::new_v4(),
        name: display_name,
        protocol,
        hostname: hostname.to_string(),
        port,
        username: username.to_string(),
        auth_method,
        key_pair_id,
        private_key_path,
        use_cloudflare_tunnel,
        tunnels,
        serial,
        overrides,
        created_at: now,
        updated_at: now,
    };

    Ok((profile, needs_key_passphrase))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ssh_key::private::{Ed25519Keypair, KeypairData};
    use ssh_key::{LineEnding, PrivateKey};

    #[test]
    fn inspect_key_file_detects_plain_encrypted_and_public_keys() {
        let mut rng = rand::thread_rng();
        let kp = Ed25519Keypair::random(&mut rng);
        let priv_key = PrivateKey::new(KeypairData::Ed25519(kp), "test").unwrap();
        let pub_openssh = priv_key.public_key().to_openssh().unwrap();
        let plain_pem = priv_key.to_openssh(LineEnding::LF).unwrap();
        let enc_key = priv_key.encrypt(&mut rng, "hunter2").unwrap();
        let enc_pem = enc_key.to_openssh(LineEnding::LF).unwrap();

        let dir = std::env::temp_dir().join(format!("krustyssh_key_test_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let plain_path = dir.join("id_plain");
        let enc_path = dir.join("id_enc");
        let pub_path = dir.join("id_plain.pub");
        std::fs::write(&plain_path, plain_pem.as_str()).unwrap();
        std::fs::write(&enc_path, enc_pem.as_str()).unwrap();
        std::fs::write(&pub_path, &pub_openssh).unwrap();

        let (_, needs_pass) = inspect_private_key_file(plain_path.to_str().unwrap()).unwrap();
        assert!(!needs_pass);

        let (_, needs_pass_enc) = inspect_private_key_file(enc_path.to_str().unwrap()).unwrap();
        assert!(needs_pass_enc);
        assert!(verify_private_key_passphrase(&enc_path, "wrong").is_err());
        assert!(verify_private_key_passphrase(&enc_path, "hunter2").is_ok());

        let pub_err = inspect_private_key_file(pub_path.to_str().unwrap()).unwrap_err();
        assert!(pub_err.contains("public key"));

        // Verify Quick Connect profile construction does not persist profiles or keys
        let state = SharedState {
            settings: std::sync::Arc::new(std::sync::Mutex::new(crate::config::Settings::default())),
            profile_store: std::sync::Arc::new(std::sync::Mutex::new(
                crate::storage::profiles::ProfileStore { profiles: Vec::new() },
            )),
            key_store: std::sync::Arc::new(std::sync::Mutex::new(KeyStore { keys: Vec::new() })),
        };

        // Default SSH + Password
        let (pw_prof, pw_needs_pass) = build_quick_connection_profile(
            &state,
            "example.com",
            Protocol::Ssh,
            22,
            "alice",
            SerialConfig::default(),
            false,
            0,
            0,
            false,
            "",
            Vec::new(),
            SessionOverrides::default(),
        )
        .unwrap();
        assert_eq!(pw_prof.name, "alice@example.com");
        assert_eq!(pw_prof.auth_method, AuthMethod::Password);
        assert!(pw_prof.private_key_path.is_none());
        assert!(!pw_needs_pass);

        // SSH + PublicKey loaded from file
        let (file_prof, file_needs_pass) = build_quick_connection_profile(
            &state,
            "example.com",
            Protocol::Ssh,
            2222,
            "bob",
            SerialConfig::default(),
            false,
            1,
            1,
            true,
            enc_path.to_str().unwrap(),
            Vec::new(),
            SessionOverrides::default(),
        )
        .unwrap();
        assert_eq!(file_prof.name, "bob@example.com:2222");
        assert_eq!(file_prof.auth_method, AuthMethod::PublicKey);
        assert_eq!(file_prof.private_key_path.as_deref(), Some(enc_path.as_path()));
        assert!(file_prof.key_pair_id.is_none());
        assert!(file_needs_pass);
        assert!(!serde_json::to_string(&file_prof)
            .unwrap()
            .contains("private_key_path"));

        // Telnet and Serial never carry a username, even if one is passed in
        for (protocol, name) in [
            (Protocol::Telnet, "router:2323"),
            (Protocol::Serial, "/dev/ttyS0 @ 9600"),
        ] {
            let (prof, needs_pass) = build_quick_connection_profile(
                &state,
                "router",
                protocol,
                2323,
                "alice",
                SerialConfig { line: "/dev/ttyS0".into(), speed: 9600, ..Default::default() },
                false,
                0,
                0,
                false,
                "",
                Vec::new(),
                SessionOverrides::default(),
            )
            .unwrap();
            assert_eq!(prof.username, "");
            assert_eq!(prof.name, name);
            assert!(!needs_pass);
        }

        assert!(state.profile_store.lock().unwrap().profiles.is_empty());
        assert!(state.key_store.lock().unwrap().keys.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
