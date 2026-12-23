//! Session-level options (PuTTY-style "session settings").
//!
//! Global defaults live in `Settings::session`; each connection profile can
//! override whole sections through `SessionOverrides`. The effective options
//! for a session come from `SessionOptions::resolve`.

use serde::{Deserialize, Serialize};

use crate::ssh::algorithms;

// ─── Terminal ──────────────────────────────────────────────

/// Bell handling. Values match the long-standing `bell_mode` setting.
pub const BELL_SYSTEM: u32 = 0;
pub const BELL_NOTIFY: u32 = 1;
pub const BELL_VISUAL: u32 = 2;
pub const BELL_NONE: u32 = 3;

/// QTermWidget scroll bar positions.
pub const SCROLLBAR_HIDDEN: u32 = 0;
pub const SCROLLBAR_LEFT: u32 = 1;
pub const SCROLLBAR_RIGHT: u32 = 2;

/// Local echo / local line editing (PuTTY's Terminal > Line discipline).
/// Auto lets the backend decide: off for SSH and Serial, negotiated for Telnet.
pub const LDISC_AUTO: u32 = 0;
pub const LDISC_FORCE_ON: u32 = 1;
pub const LDISC_FORCE_OFF: u32 = 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TerminalOptions {
    pub font_family: String,
    pub font_size: u32,
    pub color_scheme: String,
    /// 0=Block, 1=Underline, 2=I-Beam
    pub cursor_shape: u32,
    pub cursor_blink: bool,
    /// Background opacity in percent (10–100).
    pub opacity: u32,
    /// Inner margin in pixels.
    pub margin: u32,
    pub bold_intense: bool,
    pub draw_line_chars: bool,
    pub scrollbar_position: u32,
    pub scrollback_lines: i64,
    pub bell_mode: u32,
    pub confirm_multiline_paste: bool,
    pub trim_pasted_newlines: bool,
    /// Characters treated as part of a word for double-click selection.
    pub word_characters: String,
    /// QTermWidget key binding scheme; empty uses the widget default.
    pub key_bindings: String,
    pub link_tooltips: bool,
    pub osc8_links: bool,
    /// LDISC_AUTO / LDISC_FORCE_ON / LDISC_FORCE_OFF
    pub local_echo: u32,
    pub local_line_editing: u32,
    /// Treat every received LF as CR LF.
    pub implicit_cr_in_lf: bool,
    /// Treat every received CR as CR LF.
    pub implicit_lf_in_cr: bool,
}

impl Default for TerminalOptions {
    fn default() -> Self {
        Self {
            font_family: "Monospace".into(),
            font_size: 13,
            color_scheme: "BreezeModified".into(),
            cursor_shape: 0,
            cursor_blink: true,
            opacity: 100,
            margin: 1,
            bold_intense: true,
            draw_line_chars: true,
            scrollbar_position: SCROLLBAR_RIGHT,
            scrollback_lines: 10000,
            bell_mode: BELL_NONE,
            confirm_multiline_paste: false,
            trim_pasted_newlines: false,
            word_characters: ":@-./_~".into(),
            key_bindings: String::new(),
            link_tooltips: true,
            osc8_links: true,
            local_echo: LDISC_AUTO,
            local_line_editing: LDISC_AUTO,
            implicit_cr_in_lf: false,
            implicit_lf_in_cr: false,
        }
    }
}

// ─── Connection ────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectionOptions {
    /// 0 disables keepalives.
    pub keepalive_interval_secs: u32,
    pub keepalive_max: u32,
    /// 0 disables the inactivity timeout.
    pub inactivity_timeout_secs: u32,
    /// 0 waits indefinitely.
    pub connect_timeout_secs: u32,
    /// Disable Nagle's algorithm (TCP_NODELAY).
    pub tcp_nodelay: bool,
    /// Re-exchange keys after this many minutes.
    pub rekey_time_mins: u32,
    /// Re-exchange keys after this much data in either direction (max 1024).
    pub rekey_data_mb: u32,
}

impl Default for ConnectionOptions {
    fn default() -> Self {
        Self {
            keepalive_interval_secs: 30,
            keepalive_max: 3,
            inactivity_timeout_secs: 0,
            connect_timeout_secs: 30,
            tcp_nodelay: true,
            rekey_time_mins: 60,
            rekey_data_mb: 1024,
        }
    }
}

// ─── Algorithms ────────────────────────────────────────────

/// One entry in an ordered algorithm preference list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlgorithmEntry {
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AlgorithmOptions {
    pub kex: Vec<AlgorithmEntry>,
    pub cipher: Vec<AlgorithmEntry>,
    pub mac: Vec<AlgorithmEntry>,
    pub host_key: Vec<AlgorithmEntry>,
    pub compression: bool,
}

impl Default for AlgorithmOptions {
    fn default() -> Self {
        Self {
            kex: algorithms::default_entries(algorithms::KEX),
            cipher: algorithms::default_entries(algorithms::CIPHERS),
            mac: algorithms::default_entries(algorithms::MACS),
            host_key: algorithms::default_entries(algorithms::HOST_KEYS),
            compression: false,
        }
    }
}

// ─── Data ──────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvVar {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TtyMode {
    pub name: String,
    pub value: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataOptions {
    pub terminal_type: String,
    pub env: Vec<EnvVar>,
    /// Run this instead of a login shell when non-empty.
    pub remote_command: String,
    pub tty_modes: Vec<TtyMode>,
    pub window_size: u32,
    pub max_packet_size: u32,
}

impl Default for DataOptions {
    fn default() -> Self {
        Self {
            terminal_type: "xterm-256color".into(),
            env: Vec::new(),
            remote_command: String::new(),
            tty_modes: Vec::new(),
            window_size: 2_097_152,
            max_packet_size: 32_768,
        }
    }
}

// ─── Forwarding ────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ForwardingOptions {
    pub agent_forwarding: bool,
    pub x11_forwarding: bool,
    /// X display to forward to; empty uses $DISPLAY.
    pub x11_display: String,
    pub x11_auth_protocol: String,
}

impl Default for ForwardingOptions {
    fn default() -> Self {
        Self {
            agent_forwarding: false,
            x11_forwarding: false,
            x11_display: String::new(),
            x11_auth_protocol: "MIT-MAGIC-COOKIE-1".into(),
        }
    }
}

// ─── Telnet ────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TelnetOptions {
    /// Sent in reply to TERMINAL-TYPE.
    pub terminal_type: String,
    /// Sent in reply to TERMINAL-SPEED, "transmit,receive".
    pub terminal_speed: String,
    /// Sent through NEW-ENVIRON / OLD-ENVIRON.
    pub env: Vec<EnvVar>,
    /// OLD-ENVIRON: use the RFC 1408 VAR/VALUE codes instead of the
    /// (more common) BSD ones, which have the two swapped.
    pub old_environ_rfc: bool,
    /// Passive waits for the server to start option negotiation.
    pub passive_negotiation: bool,
    /// Backspace, ^C and ^Z send Erase Character, Interrupt Process and
    /// Suspend Process instead of the plain control codes.
    pub keyboard_specials: bool,
    /// Return sends Telnet New Line (CR LF) rather than CR NUL.
    pub return_sends_newline: bool,
}

impl Default for TelnetOptions {
    fn default() -> Self {
        Self {
            terminal_type: "xterm".into(),
            terminal_speed: "38400,38400".into(),
            env: Vec::new(),
            old_environ_rfc: false,
            passive_negotiation: false,
            keyboard_specials: false,
            return_sends_newline: true,
        }
    }
}

// ─── Aggregates ────────────────────────────────────────────

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionOptions {
    pub terminal: TerminalOptions,
    pub connection: ConnectionOptions,
    pub algorithms: AlgorithmOptions,
    pub data: DataOptions,
    pub forwarding: ForwardingOptions,
    pub telnet: TelnetOptions,
}

/// Per-connection overrides. A `None` section uses the global default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal: Option<TerminalOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection: Option<ConnectionOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub algorithms: Option<AlgorithmOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DataOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarding: Option<ForwardingOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnet: Option<TelnetOptions>,
}

impl SessionOverrides {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl SessionOptions {
    pub fn resolve(global: &SessionOptions, overrides: &SessionOverrides) -> SessionOptions {
        SessionOptions {
            terminal: overrides.terminal.clone().unwrap_or_else(|| global.terminal.clone()),
            connection: overrides.connection.clone().unwrap_or_else(|| global.connection.clone()),
            algorithms: overrides.algorithms.clone().unwrap_or_else(|| global.algorithms.clone()),
            data: overrides.data.clone().unwrap_or_else(|| global.data.clone()),
            forwarding: overrides.forwarding.clone().unwrap_or_else(|| global.forwarding.clone()),
            telnet: overrides.telnet.clone().unwrap_or_else(|| global.telnet.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_prefers_overrides_per_section() {
        let global = SessionOptions::default();
        let mut term = TerminalOptions::default();
        term.color_scheme = "Solarized".into();
        let overrides = SessionOverrides {
            terminal: Some(term.clone()),
            ..Default::default()
        };
        let eff = SessionOptions::resolve(&global, &overrides);
        assert_eq!(eff.terminal, term);
        assert_eq!(eff.connection, global.connection);
        assert_eq!(eff.data, global.data);
    }

    #[test]
    fn empty_overrides_serialize_to_empty_object() {
        let s = serde_json::to_string(&SessionOverrides::default()).unwrap();
        assert_eq!(s, "{}");
        let back: SessionOverrides = serde_json::from_str("{}").unwrap();
        assert!(back.is_empty());
    }

    #[test]
    fn partial_section_json_fills_defaults() {
        let t: TerminalOptions = serde_json::from_str(r#"{"font_size": 20}"#).unwrap();
        assert_eq!(t.font_size, 20);
        assert_eq!(t.opacity, 100);
    }
}
