#[allow(unused_imports)]
use cxx_qt::CxxQtType;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    unsafe extern "RustQt" {
        #[qobject]
        type AppController = super::AppControllerRust;

        #[qinvokable]
        fn initialize(self: Pin<&mut AppController>);

        #[qinvokable]
        fn get_connection_count(self: Pin<&mut AppController>) -> i32;

        #[qinvokable]
        fn get_connection_name(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn get_connection_subtitle(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn save_connection(
            self: Pin<&mut AppController>,
            name: &QString,
            hostname: &QString,
            protocol: i32,
            port: i32,
            username: &QString,
            serial_json: &QString,
            use_cloudflare: bool,
            auth_method: i32,
            key_index: i32,
            tunnels_json: &QString,
            overrides_json: &QString,
            editing_index: i32,
        ) -> QString;

        #[qinvokable]
        fn delete_connection(self: Pin<&mut AppController>, index: i32);

        #[qinvokable]
        fn get_key_count(self: Pin<&mut AppController>) -> i32;

        #[qinvokable]
        fn get_key_name(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn get_key_subtitle(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn get_key_combo_count(self: Pin<&mut AppController>) -> i32;

        #[qinvokable]
        fn get_key_combo_label(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn generate_key(
            self: Pin<&mut AppController>,
            name: &QString,
            passphrase: &QString,
            algo_index: i32,
        ) -> QString;

        #[qinvokable]
        fn import_key(
            self: Pin<&mut AppController>,
            name: &QString,
            private_path: &QString,
            public_path: &QString,
        ) -> QString;

        #[qinvokable]
        fn delete_key(self: Pin<&mut AppController>, index: i32);

        #[qinvokable]
        fn copy_public_key(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn export_key_backup(
            self: Pin<&mut AppController>,
            path: &QString,
            passphrase: &QString,
        ) -> QString;

        #[qinvokable]
        fn import_key_backup(
            self: Pin<&mut AppController>,
            path: &QString,
            passphrase: &QString,
        ) -> QString;

        #[qinvokable]
        fn export_connections_backup(self: Pin<&mut AppController>, path: &QString) -> QString;

        #[qinvokable]
        fn import_connections_backup(self: Pin<&mut AppController>, path: &QString) -> QString;

        #[qinvokable]
        fn get_setting(self: Pin<&mut AppController>, key: &QString) -> QString;

        #[qinvokable]
        fn save_preferences_json(
            self: Pin<&mut AppController>,
            payload: &QString,
        ) -> QString;

        #[qinvokable]
        fn reset_preferences(self: Pin<&mut AppController>) -> QString;

        #[qinvokable]
        fn get_preferences_json(self: Pin<&mut AppController>) -> QString;

        #[qinvokable]
        fn get_default_preferences_json(self: Pin<&mut AppController>) -> QString;

        #[qinvokable]
        fn get_option_catalog_json(self: Pin<&mut AppController>) -> QString;

        #[qinvokable]
        fn get_session_options_json(self: Pin<&mut AppController>, session_id: &QString) -> QString;

        #[qinvokable]
        fn start_ssh_session(
            self: Pin<&mut AppController>,
            conn_index: i32,
            password: &QString,
            key_passphrase: &QString,
        ) -> QString;

        #[qinvokable]
        fn start_sftp_session(
            self: Pin<&mut AppController>,
            conn_index: i32,
            password: &QString,
            key_passphrase: &QString,
        ) -> QString;

        #[qinvokable]
        fn validate_quick_connection(
            self: Pin<&mut AppController>,
            hostname: &QString,
            protocol: i32,
            port: i32,
            username: &QString,
            serial_json: &QString,
            use_cloudflare: bool,
            auth_method: i32,
            key_index: i32,
            use_key_file: bool,
            key_file_path: &QString,
            tunnels_json: &QString,
            overrides_json: &QString,
        ) -> QString;

        #[qinvokable]
        fn verify_quick_key_passphrase(
            self: Pin<&mut AppController>,
            key_index: i32,
            use_key_file: bool,
            key_file_path: &QString,
            passphrase: &QString,
        ) -> QString;

        #[qinvokable]
        fn start_quick_session(
            self: Pin<&mut AppController>,
            hostname: &QString,
            protocol: i32,
            port: i32,
            username: &QString,
            serial_json: &QString,
            use_cloudflare: bool,
            auth_method: i32,
            key_index: i32,
            use_key_file: bool,
            key_file_path: &QString,
            tunnels_json: &QString,
            overrides_json: &QString,
            is_sftp: bool,
            password: &QString,
            key_passphrase: &QString,
        ) -> QString;

        #[qinvokable]
        fn get_session_title(self: Pin<&mut AppController>, session_id: &QString) -> QString;

        #[qinvokable]
        fn send_ssh_data(self: Pin<&mut AppController>, session_id: &QString, data: &QString);

        #[qinvokable]
        fn resize_session(self: Pin<&mut AppController>, session_id: &QString, cols: i32, rows: i32);

        #[qinvokable]
        fn disconnect_session(self: Pin<&mut AppController>, session_id: &QString);

        #[qinvokable]
        fn connection_needs_password(self: Pin<&mut AppController>, index: i32) -> bool;

        #[qinvokable]
        fn connection_needs_key_passphrase(self: Pin<&mut AppController>, index: i32) -> bool;

        #[qinvokable]
        fn poll_events(self: Pin<&mut AppController>, pending_sessions: &QString) -> QString;

        #[qinvokable]
        fn get_pty_master_fd(self: Pin<&mut AppController>, session_id: &QString) -> i32;

        #[qinvokable]
        fn send_sftp_command(
            self: Pin<&mut AppController>,
            session_id: &QString,
            command_json: &QString,
        );

        #[qinvokable]
        fn respond_host_key(self: Pin<&mut AppController>, session_id: &QString, accept: bool);

        #[qinvokable]
        fn respond_sftp_conflict(
            self: Pin<&mut AppController>,
            session_id: &QString,
            choice: i32,
            apply_to_all: bool,
        );

        #[qinvokable]
        fn cancel_sftp_transfers(self: Pin<&mut AppController>, session_id: &QString);

        #[qinvokable]
        fn get_connection_json(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn filter_connections(self: Pin<&mut AppController>, filter: &QString) -> i32;

        #[qinvokable]
        fn get_filtered_name(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn get_filtered_subtitle(self: Pin<&mut AppController>, index: i32) -> QString;

        #[qinvokable]
        fn get_filtered_real_index(self: Pin<&mut AppController>, filtered_index: i32) -> i32;

        #[qinvokable]
        fn find_key_combo_index(self: Pin<&mut AppController>, key_id: &QString) -> i32;

        /// 0 = SSH, 1 = Telnet, 2 = Serial.
        #[qinvokable]
        fn connection_protocol(self: Pin<&mut AppController>, index: i32) -> i32;

        /// "ssh", "telnet" or "serial".
        #[qinvokable]
        fn get_session_protocol(self: Pin<&mut AppController>, session_id: &QString) -> QString;

        /// [{name,label}] of the special commands the session's protocol offers.
        #[qinvokable]
        fn get_special_commands_json(self: Pin<&mut AppController>, session_id: &QString) -> QString;

        #[qinvokable]
        fn send_special(self: Pin<&mut AppController>, session_id: &QString, name: &QString);
    }
}

use std::collections::HashMap;
use std::os::fd::RawFd;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use cxx_qt_lib::QString;

use crate::app::SharedState;
use crate::config::Settings;
use crate::models::connection::{AuthMethod, Protocol, SerialConfig};
use crate::models::options::{SessionOptions, SessionOverrides};
use crate::protocols::ldisc::{self, Ldisc};
use crate::ui::connection_list;
use crate::ui::dialogs;
use crate::ui::types::ConnectionItem;

struct SessionState {
    cmd_tx: async_channel::Sender<crate::app::SshCommand>,
    event_rx: async_channel::Receiver<crate::app::SshEvent>,
    pty_master_fd: Option<RawFd>,
    #[allow(dead_code)]
    is_sftp: bool,
    sftp_cmd_tx: Option<async_channel::Sender<crate::ssh::sftp::SftpCommand>>,
    sftp_event_rx: Option<async_channel::Receiver<crate::ssh::sftp::SftpEvent>>,
    host_key_response_tx: Option<async_channel::Sender<bool>>,
    sftp_conflict_response_tx:
        Option<async_channel::Sender<crate::ssh::sftp::SftpConflictResponse>>,
    sftp_control: Option<Arc<crate::ssh::sftp::TransferControl>>,
    /// Port forwards this session was started with, to label tunnel events.
    tunnels: Vec<crate::models::tunnel::TunnelConfig>,
    /// Effective options (global defaults + connection overrides).
    options: SessionOptions,
    protocol: Protocol,
    title: String,
    /// Local echo / line editing between the keyboard and the backend.
    ldisc: Option<Ldisc>,
    /// Locally echoed bytes waiting for the next poll.
    pending_echo: Vec<u8>,
}

/// Inner mutable state behind Arc<Mutex> to keep the QObject struct Unpin.
struct Inner {
    state: Option<SharedState>,
    sessions: HashMap<String, SessionState>,
    filtered_items: Vec<ConnectionItem>,
}

#[derive(Default, Clone)]
pub struct AppControllerRust {
    inner: Arc<Mutex<Inner>>,
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            state: None,
            sessions: HashMap::new(),
            filtered_items: Vec::new(),
        }
    }
}

// Macro to reduce boilerplate: lock inner, get state ref, or return error QString.
macro_rules! with_state {
    ($self:expr, $err:expr) => {{
        let inner = $self.rust().inner.lock().unwrap();
        match inner.state.as_ref() {
            Some(s) => s.clone(),
            None => return QString::from($err),
        }
    }};
}

impl ffi::AppController {
    fn initialize(self: Pin<&mut Self>) {
        let state = SharedState::new();
        self.rust().inner.lock().unwrap().state = Some(state);
    }

    fn get_connection_count(self: Pin<&mut Self>) -> i32 {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .map(|s| s.profile_store.lock().unwrap().profiles.len() as i32)
            .unwrap_or(0)
    }

    fn get_connection_name(self: Pin<&mut Self>, index: i32) -> QString {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .and_then(|s| {
                let store = s.profile_store.lock().unwrap();
                store.profiles.get(index as usize).map(|p| QString::from(&p.name[..]))
            })
            .unwrap_or_default()
    }

    fn get_connection_subtitle(self: Pin<&mut Self>, index: i32) -> QString {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .and_then(|s| {
                let store = s.profile_store.lock().unwrap();
                store.profiles.get(index as usize).map(|p| QString::from(&p.subtitle()[..]))
            })
            .unwrap_or_default()
    }

    fn save_connection(
        self: Pin<&mut Self>,
        name: &QString, hostname: &QString, protocol: i32, port: i32, username: &QString,
        serial_json: &QString, use_cloudflare: bool, auth_method: i32, key_index: i32, tunnels_json: &QString,
        overrides_json: &QString, editing_index: i32,
    ) -> QString {
        let state = with_state!(self, "Not initialized");
        let tunnels = match dialogs::parse_tunnels_json(&tunnels_json.to_string()) {
            Ok(t) => t,
            Err(e) => return QString::from(&e[..]),
        };
        let overrides_str = overrides_json.to_string();
        let overrides: SessionOverrides = if overrides_str.trim().is_empty() {
            SessionOverrides::default()
        } else {
            match serde_json::from_str(&overrides_str) {
                Ok(o) => o,
                Err(e) => return QString::from(&format!("Invalid connection options: {}", e)[..]),
            }
        };
        let serial_str = serial_json.to_string();
        let serial: SerialConfig = if serial_str.trim().is_empty() {
            SerialConfig::default()
        } else {
            match serde_json::from_str(&serial_str) {
                Ok(s) => s,
                Err(e) => return QString::from(&format!("Invalid serial settings: {}", e)[..]),
            }
        };
        let (_, key_ids) = dialogs::build_key_names(&state);
        let (existing_id, existing_created_at) = if editing_index >= 0 {
            let store = state.profile_store.lock().unwrap();
            store.profiles.get(editing_index as usize)
                .map(|p| (Some(p.id), Some(p.created_at)))
                .unwrap_or((None, None))
        } else { (None, None) };

        match dialogs::save_connection_profile(
            &state, &name.to_string(), &hostname.to_string(), Protocol::from_index(protocol),
            port.clamp(0, 65535) as u16, &username.to_string(), serial, use_cloudflare,
            auth_method, &key_ids, key_index, tunnels, overrides, existing_id,
            existing_created_at,
        ) {
            Ok(()) => QString::from(""),
            Err(e) => QString::from(&e[..]),
        }
    }

    fn delete_connection(self: Pin<&mut Self>, index: i32) {
        let i = self.rust().inner.lock().unwrap();
        if let Some(state) = i.state.as_ref() {
            dialogs::delete_connection(state, index as usize);
        }
    }

    fn get_key_count(self: Pin<&mut Self>) -> i32 {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .map(|s| s.key_store.lock().unwrap().keys.len() as i32)
            .unwrap_or(0)
    }

    fn get_key_name(self: Pin<&mut Self>, index: i32) -> QString {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .and_then(|s| {
                let store = s.key_store.lock().unwrap();
                store.keys.get(index as usize).map(|k| QString::from(&k.name[..]))
            })
            .unwrap_or_default()
    }

    fn get_key_subtitle(self: Pin<&mut Self>, index: i32) -> QString {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .map(|s| {
                let items = dialogs::build_key_items(s);
                items.get(index as usize).map(|k| QString::from(&k.subtitle[..])).unwrap_or_default()
            })
            .unwrap_or_default()
    }

    fn get_key_combo_count(self: Pin<&mut Self>) -> i32 {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .map(|s| { let (names, _) = dialogs::build_key_names(s); names.len() as i32 })
            .unwrap_or(1)
    }

    fn get_key_combo_label(self: Pin<&mut Self>, index: i32) -> QString {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .and_then(|s| {
                let (names, _) = dialogs::build_key_names(s);
                names.get(index as usize).map(|n| QString::from(&n[..]))
            })
            .unwrap_or_else(|| QString::from("(None)"))
    }

    fn generate_key(self: Pin<&mut Self>, name: &QString, passphrase: &QString, algo_index: i32) -> QString {
        let state = with_state!(self, "Not initialized");
        match dialogs::generate_key(&state, &name.to_string(), &passphrase.to_string(), algo_index) {
            Ok(algo) => QString::from(&format!("Generated {} key", algo)[..]),
            Err(e) => QString::from(&e[..]),
        }
    }

    fn import_key(self: Pin<&mut Self>, name: &QString, private_path: &QString, public_path: &QString) -> QString {
        let state = with_state!(self, "Not initialized");
        match dialogs::import_key(&state, &name.to_string(), &private_path.to_string(), &public_path.to_string()) {
            Ok(msg) => QString::from(&msg[..]),
            Err(e) => QString::from(&format!("ERROR:{}", e)[..]),
        }
    }

    fn delete_key(self: Pin<&mut Self>, index: i32) {
        let i = self.rust().inner.lock().unwrap();
        if let Some(state) = i.state.as_ref() { dialogs::delete_key_by_index(state, index as usize); }
    }

    fn copy_public_key(self: Pin<&mut Self>, index: i32) -> QString {
        let state = with_state!(self, "");
        match dialogs::copy_public_key(&state, index as usize) {
            Ok(key_text) => QString::from(&key_text[..]),
            Err(e) => QString::from(&format!("ERROR:{}", e)[..]),
        }
    }

    fn export_key_backup(self: Pin<&mut Self>, path: &QString, passphrase: &QString) -> QString {
        let state = with_state!(self, "Not initialized");
        let store = state.key_store.lock().unwrap();
        match store.export_encrypted_backup(&passphrase.to_string()) {
            Ok(data) => match std::fs::write(path.to_string(), data) {
                Ok(()) => QString::from(""),
                Err(e) => QString::from(&format!("Write failed: {}", e)[..]),
            },
            Err(e) => QString::from(&format!("Backup failed: {}", e)[..]),
        }
    }

    fn import_key_backup(self: Pin<&mut Self>, path: &QString, passphrase: &QString) -> QString {
        let state = with_state!(self, "Not initialized");
        let data = match std::fs::read(path.to_string()) {
            Ok(d) => d,
            Err(e) => return QString::from(&format!("Read failed: {}", e)[..]),
        };
        let mut store = state.key_store.lock().unwrap();
        if let Ok(count) = store.import_encrypted_backup(&data, &passphrase.to_string()) {
            return QString::from(&format!("Imported {} keys", count)[..]);
        }
        let data_str = String::from_utf8_lossy(&data);
        if let Ok(count) = store.import_backup(&data_str) {
            return QString::from(&format!("Imported {} keys (legacy format)", count)[..]);
        }
        QString::from("Failed to import. Check passphrase or file format.")
    }

    fn export_connections_backup(self: Pin<&mut Self>, path: &QString) -> QString {
        let state = with_state!(self, "Not initialized");
        let store = state.profile_store.lock().unwrap();
        match store.export_backup() {
            Ok(json) => match std::fs::write(path.to_string(), json) {
                Ok(()) => QString::from(""),
                Err(e) => QString::from(&format!("Write failed: {}", e)[..]),
            },
            Err(e) => QString::from(&format!("Export failed: {}", e)[..]),
        }
    }

    fn import_connections_backup(self: Pin<&mut Self>, path: &QString) -> QString {
        let state = with_state!(self, "Not initialized");
        let data = match std::fs::read_to_string(path.to_string()) {
            Ok(d) => d,
            Err(e) => return QString::from(&format!("Read failed: {}", e)[..]),
        };
        let mut store = state.profile_store.lock().unwrap();
        match store.import_backup(&data) {
            Ok(count) => QString::from(&format!("Imported {} connections", count)[..]),
            Err(e) => QString::from(&format!("Import failed: {}", e)[..]),
        }
    }

    /// Single values used by the main window (app font, connection list).
    fn get_setting(self: Pin<&mut Self>, key: &QString) -> QString {
        let state = with_state!(self, "");
        let settings = state.settings.lock().unwrap();
        let key_str = key.to_string();
        let val = match key_str.as_str() {
            "app_font_family" => settings.app_font_family.clone(),
            "app_font_size" => settings.app_font_size.to_string(),
            "button_font_size" => settings.button_font_size.to_string(),
            "connection_name_font_size" => settings.connection_name_font_size.to_string(),
            "connection_subtitle_font_size" => settings.connection_subtitle_font_size.to_string(),
            _ => String::new(),
        };
        QString::from(&val[..])
    }

    fn get_preferences_json(self: Pin<&mut Self>) -> QString {
        let state = with_state!(self, "{}");
        let settings = state.settings.lock().unwrap();
        QString::from(&serde_json::to_string(&*settings).unwrap_or_else(|_| "{}".into())[..])
    }

    fn get_default_preferences_json(self: Pin<&mut Self>) -> QString {
        QString::from(&serde_json::to_string(&Settings::default()).unwrap_or_else(|_| "{}".into())[..])
    }

    fn get_option_catalog_json(self: Pin<&mut Self>) -> QString {
        let catalog = serde_json::json!({
            "algorithms": crate::ssh::algorithms::catalog(),
            "tty_modes": crate::ssh::forwarding::tty_catalog(),
        });
        QString::from(&catalog.to_string()[..])
    }

    fn get_session_options_json(self: Pin<&mut Self>, session_id: &QString) -> QString {
        let i = self.rust().inner.lock().unwrap();
        let opts = match i.sessions.get(&session_id.to_string()) {
            Some(s) => s.options.clone(),
            None => i.state.as_ref()
                .map(|s| s.settings.lock().unwrap().session.clone())
                .unwrap_or_default(),
        };
        QString::from(&serde_json::to_string(&opts).unwrap_or_else(|_| "{}".into())[..])
    }

    /// Replace all settings with the full nested JSON the dialog sends.
    /// Missing keys fall back to defaults.
    fn save_preferences_json(self: Pin<&mut Self>, payload: &QString) -> QString {
        let state = with_state!(self, "Not initialized");
        let settings: Settings = match serde_json::from_str(&payload.to_string()) {
            Ok(v) => v,
            Err(e) => return QString::from(&format!("Invalid preferences: {}", e)[..]),
        };
        if let Err(e) = settings.save() {
            return QString::from(&format!("Failed to save: {}", e)[..]);
        }
        *state.settings.lock().unwrap() = settings;
        QString::from("")
    }

    fn reset_preferences(self: Pin<&mut Self>) -> QString {
        let state = with_state!(self, "Not initialized");
        let settings = Settings::default();
        if let Err(e) = settings.save() {
            return QString::from(&format!("Failed to save: {}", e)[..]);
        }
        *state.settings.lock().unwrap() = settings;
        QString::from("")
    }

    fn start_ssh_session(self: Pin<&mut Self>, conn_index: i32, password: &QString, key_passphrase: &QString) -> QString {
        let state = with_state!(self, "ERROR:Not initialized");
        let profile = {
            let store = state.profile_store.lock().unwrap();
            match store.profiles.get(conn_index as usize) {
                Some(p) => p.clone(),
                None => return QString::from("ERROR:Connection not found"),
            }
        };
        self.spawn_profile_terminal_session(&state, profile, password, key_passphrase)
    }

    fn start_sftp_session(self: Pin<&mut Self>, conn_index: i32, password: &QString, key_passphrase: &QString) -> QString {
        let state = with_state!(self, "ERROR:Not initialized");
        let profile = {
            let store = state.profile_store.lock().unwrap();
            match store.profiles.get(conn_index as usize) {
                Some(p) => p.clone(),
                None => return QString::from("ERROR:Connection not found"),
            }
        };
        self.spawn_profile_sftp_session(&state, profile, password, key_passphrase)
    }

    fn validate_quick_connection(
        self: Pin<&mut Self>,
        hostname: &QString,
        protocol: i32,
        port: i32,
        username: &QString,
        serial_json: &QString,
        use_cloudflare: bool,
        auth_method: i32,
        key_index: i32,
        use_key_file: bool,
        key_file_path: &QString,
        tunnels_json: &QString,
        overrides_json: &QString,
    ) -> QString {
        let state = with_state!(self, "ERROR:Not initialized");
        match parse_quick_profile(
            &state,
            hostname,
            protocol,
            port,
            username,
            serial_json,
            use_cloudflare,
            auth_method,
            key_index,
            use_key_file,
            key_file_path,
            tunnels_json,
            overrides_json,
        ) {
            Ok((_, true)) => QString::from("NEEDS_PASSPHRASE"),
            Ok((_, false)) => QString::from(""),
            Err(e) => QString::from(&format!("ERROR:{e}")[..]),
        }
    }

    fn verify_quick_key_passphrase(
        self: Pin<&mut Self>,
        key_index: i32,
        use_key_file: bool,
        key_file_path: &QString,
        passphrase: &QString,
    ) -> QString {
        let state = with_state!(self, "Not initialized");
        let key_path = if use_key_file {
            dialogs::expand_tilde_path(&key_file_path.to_string())
        } else {
            let (_, key_ids) = dialogs::build_key_names(&state);
            let idx = key_index as usize;
            if idx == 0 || idx >= key_ids.len() {
                return QString::from("No SSH key selected.");
            }
            crate::storage::paths::private_key_path(&key_ids[idx])
        };
        match dialogs::verify_private_key_passphrase(&key_path, &passphrase.to_string()) {
            Ok(()) => QString::from(""),
            Err(e) => QString::from(&e[..]),
        }
    }

    fn start_quick_session(
        self: Pin<&mut Self>,
        hostname: &QString,
        protocol: i32,
        port: i32,
        username: &QString,
        serial_json: &QString,
        use_cloudflare: bool,
        auth_method: i32,
        key_index: i32,
        use_key_file: bool,
        key_file_path: &QString,
        tunnels_json: &QString,
        overrides_json: &QString,
        is_sftp: bool,
        password: &QString,
        key_passphrase: &QString,
    ) -> QString {
        let state = with_state!(self, "ERROR:Not initialized");
        let (profile, _) = match parse_quick_profile(
            &state,
            hostname,
            protocol,
            port,
            username,
            serial_json,
            use_cloudflare,
            auth_method,
            key_index,
            use_key_file,
            key_file_path,
            tunnels_json,
            overrides_json,
        ) {
            Ok(res) => res,
            Err(e) => return QString::from(&format!("ERROR:{e}")[..]),
        };

        if is_sftp {
            self.spawn_profile_sftp_session(&state, profile, password, key_passphrase)
        } else {
            self.spawn_profile_terminal_session(&state, profile, password, key_passphrase)
        }
    }

    fn get_session_title(self: Pin<&mut Self>, session_id: &QString) -> QString {
        let i = self.rust().inner.lock().unwrap();
        i.sessions
            .get(&session_id.to_string())
            .map(|s| QString::from(&s.title[..]))
            .unwrap_or_default()
    }

    fn send_ssh_data(self: Pin<&mut Self>, session_id: &QString, data: &QString) {
        let sid = session_id.to_string();
        let mut i = self.rust().inner.lock().unwrap();
        if let Some(session) = i.sessions.get_mut(&sid) {
            let bytes = data.to_string().into_bytes();
            let send = match session.ldisc.as_mut() {
                Some(l) => {
                    let out = l.input(&bytes);
                    session.pending_echo.extend(out.echo);
                    out.send
                }
                None => bytes,
            };
            if !send.is_empty() {
                let _ = session.cmd_tx.try_send(crate::app::SshCommand::SendData(send));
            }
        }
    }

    fn resize_session(self: Pin<&mut Self>, session_id: &QString, cols: i32, rows: i32) {
        let sid = session_id.to_string();
        let i = self.rust().inner.lock().unwrap();
        if let Some(session) = i.sessions.get(&sid) {
            let _ = session.cmd_tx.try_send(crate::app::SshCommand::Resize {
                cols: cols.max(1) as u32,
                rows: rows.max(1) as u32,
            });
        }
    }

    fn disconnect_session(self: Pin<&mut Self>, session_id: &QString) {
        let sid = session_id.to_string();
        let mut i = self.rust().inner.lock().unwrap();
        if let Some(session) = i.sessions.remove(&sid) {
            if session.is_sftp {
                if let Some(control) = session.sftp_control { control.cancel_all(); }
                if let Some(tx) = session.sftp_cmd_tx { let _ = tx.try_send(crate::ssh::sftp::SftpCommand::Disconnect); }
            } else {
                let _ = session.cmd_tx.try_send(crate::app::SshCommand::Disconnect);
            }
        }
    }

    fn connection_needs_password(self: Pin<&mut Self>, index: i32) -> bool {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref().and_then(|s| {
            let store = s.profile_store.lock().unwrap();
            store.profiles.get(index as usize).map(|p| {
                p.protocol == Protocol::Ssh
                    && matches!(p.auth_method, AuthMethod::Password | AuthMethod::Both)
            })
        }).unwrap_or(false)
    }

    fn connection_needs_key_passphrase(self: Pin<&mut Self>, index: i32) -> bool {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref().and_then(|s| {
            let store = s.profile_store.lock().unwrap();
            let profile = store.profiles.get(index as usize)?;
            if profile.protocol != Protocol::Ssh || profile.auth_method == AuthMethod::Password {
                return Some(false);
            }
            let key_id = profile.key_pair_id?;
            let key_store = s.key_store.lock().unwrap();
            key_store.get(&key_id).map(|k| k.has_passphrase)
        }).unwrap_or(false)
    }

    fn poll_events(self: Pin<&mut Self>, pending_sessions: &QString) -> QString {
        use crate::ssh::sftp::{FileOutcome, SftpEvent};
        use serde_json::{json, Value};

        let pending = pending_sessions.to_string();
        let mut events: Vec<Value> = Vec::new();
        let mut i = self.rust().inner.lock().unwrap();
        let session_ids: Vec<String> = i.sessions.keys().cloned().collect();
        for sid in &session_ids {
            if pending.split(',').any(|id| id == sid) { continue; }
            // Collect events first (to release the borrow for mutation)
            let mut ssh_events = Vec::new();
            let mut sftp_events = Vec::new();
            if let Some(session) = i.sessions.get_mut(sid) {
                if !session.pending_echo.is_empty() {
                    let echo = std::mem::take(&mut session.pending_echo);
                    let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, echo);
                    events.push(json!({"session": sid, "type": "data", "data": b64}));
                }
            }
            if let Some(session) = i.sessions.get(sid) {
                let mut bytes = 0;
                for _ in 0..64 {
                    let Ok(event) = session.event_rx.try_recv() else { break };
                    if let crate::app::SshEvent::Data(data) = &event { bytes += data.len(); }
                    ssh_events.push(event);
                    if bytes >= 64 * 1024 { break; }
                }
                if let Some(ref sftp_rx) = session.sftp_event_rx {
                    // Cap per poll so a burst cannot stall the UI thread.
                    while sftp_events.len() < 2000 {
                        match sftp_rx.try_recv() {
                            Ok(event) => sftp_events.push(event),
                            Err(_) => break,
                        }
                    }
                }
            }

            // All JSON goes through serde_json so names containing quotes,
            // backslashes, newlines or control characters stay valid.
            for event in ssh_events {
                let v = match &event {
                    crate::app::SshEvent::Connected => json!({"session": sid, "type": "connected"}),
                    crate::app::SshEvent::Data(data) => {
                        let t = i.sessions.get(sid).map(|s| &s.options.terminal);
                        let data = ldisc::translate_received(
                            data,
                            t.is_some_and(|t| t.implicit_cr_in_lf),
                            t.is_some_and(|t| t.implicit_lf_in_cr),
                        );
                        let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, data);
                        json!({"session": sid, "type": "data", "data": b64})
                    }
                    crate::app::SshEvent::LineDiscipline { echo, edit } => {
                        if let Some(session) = i.sessions.get_mut(sid) {
                            if let Some(flush) = session.ldisc.as_mut().map(|l| l.set_auto(*echo, *edit)) {
                                if !flush.is_empty() {
                                    let _ = session.cmd_tx.try_send(crate::app::SshCommand::SendData(flush));
                                }
                            }
                        }
                        continue;
                    }
                    crate::app::SshEvent::Disconnected(reason) => json!({
                        "session": sid, "type": "disconnected",
                        "reason": reason.as_deref().unwrap_or("Connection closed"),
                    }),
                    crate::app::SshEvent::Error(e) => json!({"session": sid, "type": "error", "message": e}),
                    crate::app::SshEvent::HostKeyVerify { hostname, key_type, fingerprint, status, response_tx } => {
                        // Store the response channel so respond_host_key() can use it
                        if let Some(session) = i.sessions.get_mut(sid) {
                            session.host_key_response_tx = Some(response_tx.clone());
                        }
                        let st = match status { crate::app::HostKeyStatus::New => "new", crate::app::HostKeyStatus::Changed{..} => "changed" };
                        json!({
                            "session": sid, "type": "host_key_verify", "hostname": hostname,
                            "key_type": key_type, "fingerprint": fingerprint, "status": st,
                        })
                    }
                    crate::app::SshEvent::TunnelEstablished(id) | crate::app::SshEvent::TunnelFailed(id, _) => {
                        let tc = i.sessions.get(sid).and_then(|s| s.tunnels.iter().find(|t| t.id == *id));
                        let mut v = json!({
                            "session": sid, "tunnel_id": id.to_string(),
                            "name": tc.map(|t| t.name.as_str()).unwrap_or(""),
                            "listen": tc.map(|t| format!("{}:{}", t.local_host, t.local_port)).unwrap_or_default(),
                            "target": tc.map(|t| format!("{}:{}", t.remote_host, t.remote_port)).unwrap_or_default(),
                        });
                        if let crate::app::SshEvent::TunnelFailed(_, e) = &event {
                            v["type"] = json!("tunnel_failed");
                            v["error"] = json!(e);
                        } else {
                            v["type"] = json!("tunnel_established");
                        }
                        v
                    }
                };
                events.push(v);
            }

            for event in sftp_events {
                let v = match &event {
                    SftpEvent::Connected { home } =>
                        json!({"session": sid, "type": "sftp_connected", "home": home}),
                    SftpEvent::DirListing { path, entries } => {
                        let ej: Vec<Value> = entries.iter().map(|e| json!({
                            "name": e.name, "is_dir": e.is_dir, "is_link": e.is_link,
                            "size": e.size, "mtime": e.modified, "perms": e.permissions,
                            "owner": e.owner,
                        })).collect();
                        json!({"session": sid, "type": "sftp_dir_listing", "path": path, "entries": ej})
                    }
                    SftpEvent::ListFailed { path, message } =>
                        json!({"session": sid, "type": "sftp_list_failed", "path": path, "message": message}),
                    SftpEvent::Log { level, message } =>
                        json!({"session": sid, "type": "sftp_log", "level": level.as_str(), "message": message}),
                    SftpEvent::OpDone { op } =>
                        json!({"session": sid, "type": "sftp_op_done", "op": op}),
                    SftpEvent::BatchQueued { batch_id, direction, files, total_bytes } => {
                        let fj: Vec<Value> = files.iter().map(|f| json!({
                            "local": f.local, "remote": f.remote, "size": f.size,
                        })).collect();
                        json!({
                            "session": sid, "type": "sftp_batch_queued", "batch": batch_id,
                            "direction": direction.as_str(), "files": fj, "total": total_bytes,
                        })
                    }
                    SftpEvent::FileStarted { batch_id, index } =>
                        json!({"session": sid, "type": "sftp_file_started", "batch": batch_id, "index": index}),
                    SftpEvent::Progress { batch_id, index, bytes, total, batch_bytes, batch_total } => json!({
                        "session": sid, "type": "sftp_progress", "batch": batch_id, "index": index,
                        "bytes": bytes, "total": total, "batch_bytes": batch_bytes, "batch_total": batch_total,
                    }),
                    SftpEvent::FileFinished { batch_id, index, outcome } => {
                        let (status, message) = match outcome {
                            FileOutcome::Done => ("done", String::new()),
                            FileOutcome::Skipped(m) => ("skipped", m.clone()),
                            FileOutcome::Failed(m) => ("failed", m.clone()),
                            FileOutcome::Cancelled => ("cancelled", String::new()),
                        };
                        json!({
                            "session": sid, "type": "sftp_file_finished", "batch": batch_id,
                            "index": index, "status": status, "message": message,
                        })
                    }
                    SftpEvent::BatchFinished { batch_id, direction, succeeded, failed, skipped, cancelled, bytes, elapsed_ms } => json!({
                        "session": sid, "type": "sftp_batch_finished", "batch": batch_id,
                        "direction": direction.as_str(), "succeeded": succeeded, "failed": failed,
                        "skipped": skipped, "cancelled": cancelled, "bytes": bytes, "elapsed_ms": elapsed_ms,
                    }),
                    SftpEvent::TransferConflict {
                        direction, source, target, source_size, source_mtime,
                        target_size, target_mtime, response_tx,
                    } => {
                        // The worker awaits the reply before continuing, so at
                        // most one conflict is outstanding per session.
                        if let Some(session) = i.sessions.get_mut(sid) {
                            session.sftp_conflict_response_tx = Some(response_tx.clone());
                        }
                        json!({
                            "session": sid, "type": "sftp_conflict", "direction": direction.as_str(),
                            "source": source, "target": target,
                            "source_size": source_size, "source_mtime": source_mtime,
                            "target_size": target_size, "target_mtime": target_mtime,
                        })
                    }
                    SftpEvent::Error(e) =>
                        json!({"session": sid, "type": "sftp_error", "message": e}),
                    SftpEvent::Disconnected =>
                        json!({"session": sid, "type": "sftp_disconnected"}),
                };
                events.push(v);
            }
        }
        if events.is_empty() {
            QString::from("")
        } else {
            QString::from(&Value::Array(events).to_string()[..])
        }
    }

    fn get_pty_master_fd(self: Pin<&mut Self>, session_id: &QString) -> i32 {
        let sid = session_id.to_string();
        let i = self.rust().inner.lock().unwrap();
        i.sessions.get(&sid).and_then(|s| s.pty_master_fd).unwrap_or(-1)
    }

    fn send_sftp_command(self: Pin<&mut Self>, session_id: &QString, command_json: &QString) {
        use crate::ssh::sftp::{SftpCommand, TransferDirection, TransferItem};

        let sid = session_id.to_string();
        let cmd_str = command_json.to_string();
        let i = self.rust().inner.lock().unwrap();
        let Some(session) = i.sessions.get(&sid) else { return };
        let Some(ref tx) = session.sftp_cmd_tx else { return };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&cmd_str) else { return };

        let str_field = |key: &str| val.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let cmd = match val.get("type").and_then(|v| v.as_str()).unwrap_or("") {
            "list_dir" => {
                let p = str_field("path");
                Some(SftpCommand::ListDir(if p.is_empty() { ".".into() } else { p }))
            }
            "mkdir" => Some(SftpCommand::MkDir(str_field("path"))),
            "remove" => {
                let mut paths: Vec<String> = val.get("paths").and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|p| p.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                let single = str_field("path");
                if !single.is_empty() { paths.push(single); }
                paths.retain(|p| !p.is_empty() && p != "/");
                if paths.is_empty() { None } else { Some(SftpCommand::Remove(paths)) }
            }
            "rename" => Some(SftpCommand::Rename { from: str_field("from"), to: str_field("to") }),
            t @ ("upload" | "download") => {
                let direction = if t == "upload" { TransferDirection::Upload } else { TransferDirection::Download };
                let mut items: Vec<TransferItem> = val.get("items").and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|it| {
                        let local = it.get("local")?.as_str()?;
                        let remote = it.get("remote")?.as_str()?;
                        Some(TransferItem { local: std::path::PathBuf::from(local), remote: remote.to_string() })
                    }).collect())
                    .unwrap_or_default();
                // Single-item form: {"local": ..., "remote": ...}
                let (l, r) = (str_field("local"), str_field("remote"));
                if !l.is_empty() && !r.is_empty() {
                    items.push(TransferItem { local: std::path::PathBuf::from(l), remote: r });
                }
                items.retain(|it| !it.local.as_os_str().is_empty() && !it.remote.is_empty());
                match (&session.sftp_control, items.is_empty()) {
                    (Some(control), false) => Some(SftpCommand::Transfer {
                        batch_id: control.new_batch_id(), direction, items,
                    }),
                    _ => None,
                }
            }
            "cancel" => {
                if let Some(control) = &session.sftp_control { control.cancel_all(); }
                None
            }
            "disconnect" => Some(SftpCommand::Disconnect),
            _ => None,
        };
        if let Some(c) = cmd { let _ = tx.try_send(c); }
    }

    fn cancel_sftp_transfers(self: Pin<&mut Self>, session_id: &QString) {
        let sid = session_id.to_string();
        let i = self.rust().inner.lock().unwrap();
        if let Some(control) = i.sessions.get(&sid).and_then(|s| s.sftp_control.as_ref()) {
            control.cancel_all();
        }
    }

    fn respond_host_key(self: Pin<&mut Self>, session_id: &QString, accept: bool) {
        let sid = session_id.to_string();
        let i = self.rust().inner.lock().unwrap();
        if let Some(session) = i.sessions.get(&sid) {
            if let Some(ref tx) = session.host_key_response_tx { let _ = tx.try_send(accept); }
        }
    }

    fn respond_sftp_conflict(
        self: Pin<&mut Self>,
        session_id: &QString,
        choice: i32,
        apply_to_all: bool,
    ) {
        use crate::ssh::sftp::{SftpConflictDecision, SftpConflictResponse};
        let sid = session_id.to_string();
        let mut i = self.rust().inner.lock().unwrap();
        if let Some(session) = i.sessions.get_mut(&sid) {
            // Take the channel — each conflict gets exactly one response.
            if let Some(tx) = session.sftp_conflict_response_tx.take() {
                let decision = match choice {
                    1 => SftpConflictDecision::Overwrite,
                    2 => SftpConflictDecision::OverwriteIfNewer,
                    3 => SftpConflictDecision::Cancel,
                    _ => SftpConflictDecision::Skip,
                };
                if decision == SftpConflictDecision::Cancel {
                    if let Some(control) = &session.sftp_control { control.cancel_all(); }
                }
                let _ = tx.try_send(SftpConflictResponse { decision, apply_to_all });
            }
        }
    }

    fn get_connection_json(self: Pin<&mut Self>, index: i32) -> QString {
        let state = with_state!(self, "{}");
        let store = state.profile_store.lock().unwrap();
        store.profiles.get(index as usize)
            .map(|p| QString::from(&serde_json::to_string(p).unwrap_or_else(|_| "{}".to_string())[..]))
            .unwrap_or_else(|| QString::from("{}"))
    }

    fn filter_connections(self: Pin<&mut Self>, filter: &QString) -> i32 {
        let filter_str = filter.to_string();
        let mut i = self.rust().inner.lock().unwrap();
        let items = i.state.as_ref()
            .map(|s| connection_list::build_connection_items(s, &filter_str))
            .unwrap_or_default();
        let count = items.len() as i32;
        i.filtered_items = items;
        count
    }

    fn get_filtered_name(self: Pin<&mut Self>, index: i32) -> QString {
        let i = self.rust().inner.lock().unwrap();
        i.filtered_items.get(index as usize).map(|c| QString::from(&c.name[..])).unwrap_or_default()
    }

    fn get_filtered_subtitle(self: Pin<&mut Self>, index: i32) -> QString {
        let i = self.rust().inner.lock().unwrap();
        i.filtered_items.get(index as usize).map(|c| QString::from(&c.subtitle[..])).unwrap_or_default()
    }

    fn get_filtered_real_index(self: Pin<&mut Self>, filtered_index: i32) -> i32 {
        let i = self.rust().inner.lock().unwrap();
        i.filtered_items.get(filtered_index as usize).map(|c| c.index).unwrap_or(-1)
    }

    fn find_key_combo_index(self: Pin<&mut Self>, key_id: &QString) -> i32 {
        let key_id_str = key_id.to_string();
        if key_id_str.is_empty() || key_id_str == "null" {
            return 0; // "(None)"
        }
        let i = self.rust().inner.lock().unwrap();
        if let Some(state) = i.state.as_ref() {
            let (_, ids) = dialogs::build_key_names(state);
            if let Ok(target) = uuid::Uuid::parse_str(&key_id_str) {
                for (idx, id) in ids.iter().enumerate() {
                    if *id == target {
                        return idx as i32;
                    }
                }
            }
        }
        0
    }

    fn connection_protocol(self: Pin<&mut Self>, index: i32) -> i32 {
        let i = self.rust().inner.lock().unwrap();
        i.state.as_ref()
            .and_then(|s| s.profile_store.lock().unwrap().profiles.get(index as usize).map(|p| p.protocol.index()))
            .unwrap_or(0)
    }

    fn get_session_protocol(self: Pin<&mut Self>, session_id: &QString) -> QString {
        let i = self.rust().inner.lock().unwrap();
        let p = i.sessions.get(&session_id.to_string()).map(|s| s.protocol).unwrap_or_default();
        QString::from(p.as_str())
    }

    fn get_special_commands_json(self: Pin<&mut Self>, session_id: &QString) -> QString {
        let i = self.rust().inner.lock().unwrap();
        let list: &[(&str, &str)] = match i.sessions.get(&session_id.to_string()).map(|s| s.protocol) {
            Some(Protocol::Telnet) => crate::protocols::telnet::SPECIALS,
            Some(Protocol::Serial) => crate::protocols::serial::SPECIALS,
            _ => &[],
        };
        let v: Vec<serde_json::Value> = list.iter()
            .map(|(name, label)| serde_json::json!({"name": name, "label": label}))
            .collect();
        QString::from(&serde_json::Value::Array(v).to_string()[..])
    }

    fn send_special(self: Pin<&mut Self>, session_id: &QString, name: &QString) {
        let i = self.rust().inner.lock().unwrap();
        if let Some(session) = i.sessions.get(&session_id.to_string()) {
            let _ = session.cmd_tx.try_send(crate::app::SshCommand::Special(name.to_string()));
        }
    }
}

impl ffi::AppController {
    fn spawn_profile_terminal_session(
        self: Pin<&mut Self>,
        state: &SharedState,
        profile: crate::models::connection::ConnectionProfile,
        password: &QString,
        key_passphrase: &QString,
    ) -> QString {
        let password_opt = {
            let p = password.to_string();
            if p.is_empty() {
                None
            } else {
                Some(zeroize::Zeroizing::new(p))
            }
        };
        let key_passphrase_opt = {
            let p = key_passphrase.to_string();
            if p.is_empty() {
                None
            } else {
                Some(zeroize::Zeroizing::new(p))
            }
        };
        let session_id = uuid::Uuid::new_v4().to_string();
        let (event_tx, event_rx) = async_channel::bounded(256);
        let options =
            SessionOptions::resolve(&state.settings.lock().unwrap().session, &profile.overrides);

        let protocol = profile.protocol;
        let title = profile.name.clone();
        let (tunnels, cmd_tx, auto_ldisc) = match protocol {
            Protocol::Ssh => (
                profile.tunnels.clone(),
                crate::ssh::session::spawn_session(
                    profile,
                    password_opt,
                    key_passphrase_opt,
                    options.clone(),
                    80,
                    24,
                    event_tx,
                ),
                (false, false),
            ),
            // Telnet starts out echoing and editing locally until the
            // server negotiates otherwise, as PuTTY does.
            Protocol::Telnet => (
                Vec::new(),
                crate::protocols::telnet::spawn_session(profile, options.clone(), 80, 24, event_tx),
                (true, true),
            ),
            Protocol::Serial => (
                Vec::new(),
                crate::protocols::serial::spawn_session(profile, event_tx),
                (false, false),
            ),
        };
        let ldisc = Ldisc::new(&options.terminal, auto_ldisc.0, auto_ldisc.1);

        self.rust().inner.lock().unwrap().sessions.insert(
            session_id.clone(),
            SessionState {
                cmd_tx,
                event_rx,
                pty_master_fd: None,
                is_sftp: false,
                sftp_cmd_tx: None,
                sftp_event_rx: None,
                host_key_response_tx: None,
                sftp_conflict_response_tx: None,
                sftp_control: None,
                tunnels,
                options,
                protocol,
                title,
                ldisc: Some(ldisc),
                pending_echo: Vec::new(),
            },
        );
        QString::from(&session_id[..])
    }

    fn spawn_profile_sftp_session(
        self: Pin<&mut Self>,
        state: &SharedState,
        profile: crate::models::connection::ConnectionProfile,
        password: &QString,
        key_passphrase: &QString,
    ) -> QString {
        if profile.protocol != Protocol::Ssh {
            return QString::from("ERROR:SFTP is only available for SSH connections");
        }
        let password_opt = {
            let p = password.to_string();
            if p.is_empty() {
                None
            } else {
                Some(zeroize::Zeroizing::new(p))
            }
        };
        let key_passphrase_opt = {
            let p = key_passphrase.to_string();
            if p.is_empty() {
                None
            } else {
                Some(zeroize::Zeroizing::new(p))
            }
        };
        let session_id = uuid::Uuid::new_v4().to_string();
        let (event_tx, event_rx) = async_channel::bounded(256);
        let (sftp_event_tx, sftp_event_rx) = async_channel::bounded(256);
        let options =
            SessionOptions::resolve(&state.settings.lock().unwrap().session, &profile.overrides);
        let title = format!("SFTP: {}", profile.name);

        let sftp_handle = crate::ssh::sftp::spawn_sftp_session(
            profile,
            options.clone(),
            password_opt,
            key_passphrase_opt,
            event_tx,
            sftp_event_tx,
        );
        let (dummy_cmd_tx, _) = async_channel::bounded(1);

        self.rust().inner.lock().unwrap().sessions.insert(
            session_id.clone(),
            SessionState {
                cmd_tx: dummy_cmd_tx,
                event_rx,
                pty_master_fd: None,
                is_sftp: true,
                sftp_cmd_tx: Some(sftp_handle.cmd_tx),
                sftp_event_rx: Some(sftp_event_rx),
                host_key_response_tx: None,
                sftp_conflict_response_tx: None,
                sftp_control: Some(sftp_handle.control),
                tunnels: Vec::new(),
                options,
                protocol: Protocol::Ssh,
                title,
                ldisc: None,
                pending_echo: Vec::new(),
            },
        );
        QString::from(&session_id[..])
    }
}

#[allow(clippy::too_many_arguments)]
fn parse_quick_profile(
    state: &SharedState,
    hostname: &QString,
    protocol: i32,
    port: i32,
    username: &QString,
    serial_json: &QString,
    use_cloudflare: bool,
    auth_method: i32,
    key_index: i32,
    use_key_file: bool,
    key_file_path: &QString,
    tunnels_json: &QString,
    overrides_json: &QString,
) -> Result<(crate::models::connection::ConnectionProfile, bool), String> {
    let tunnels = dialogs::parse_tunnels_json(&tunnels_json.to_string())?;
    let overrides_str = overrides_json.to_string();
    let overrides: SessionOverrides = if overrides_str.trim().is_empty() {
        SessionOverrides::default()
    } else {
        serde_json::from_str(&overrides_str)
            .map_err(|e| format!("Invalid connection options: {e}"))?
    };
    let serial_str = serial_json.to_string();
    let serial: SerialConfig = if serial_str.trim().is_empty() {
        SerialConfig::default()
    } else {
        serde_json::from_str(&serial_str).map_err(|e| format!("Invalid serial settings: {e}"))?
    };

    dialogs::build_quick_connection_profile(
        state,
        &hostname.to_string(),
        Protocol::from_index(protocol),
        port.clamp(0, 65535) as u16,
        &username.to_string(),
        serial,
        use_cloudflare,
        auth_method,
        key_index,
        use_key_file,
        &key_file_path.to_string(),
        tunnels,
        overrides,
    )
}
