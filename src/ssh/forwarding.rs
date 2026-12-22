//! SSH agent and X11 forwarding, plus TTY mode mapping.

use russh::client::Msg;
use russh::{Channel, Pty};
use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncWrite};

use crate::models::options::TtyMode;

// ─── TTY modes ─────────────────────────────────────────────

/// Terminal modes a user may send with the pty request (RFC 4254 §8).
pub static TTY_MODES: &[(&str, u8, &str)] = &[
    ("VINTR", 1, "Interrupt character (^C = 3)"),
    ("VQUIT", 2, "Quit character (^\\ = 28)"),
    ("VERASE", 3, "Erase character (^? = 127, ^H = 8)"),
    ("VKILL", 4, "Kill line character (^U = 21)"),
    ("VEOF", 5, "End-of-file character (^D = 4)"),
    ("VEOL", 6, "End-of-line character"),
    ("VEOL2", 7, "Second end-of-line character"),
    ("VSTART", 8, "Resume output (^Q = 17)"),
    ("VSTOP", 9, "Pause output (^S = 19)"),
    ("VSUSP", 10, "Suspend character (^Z = 26)"),
    ("VDSUSP", 11, "Delayed suspend character"),
    ("VREPRINT", 12, "Reprint line character (^R = 18)"),
    ("VWERASE", 13, "Erase word character (^W = 23)"),
    ("VLNEXT", 14, "Literal next character (^V = 22)"),
    ("VFLUSH", 15, "Flush output character"),
    ("VSWTCH", 16, "Switch shell layer character"),
    ("VSTATUS", 17, "Status request character (^T = 20)"),
    ("VDISCARD", 18, "Discard output character (^O = 15)"),
    ("IGNPAR", 30, "Ignore parity errors (0/1)"),
    ("PARMRK", 31, "Mark parity errors (0/1)"),
    ("INPCK", 32, "Enable parity checking (0/1)"),
    ("ISTRIP", 33, "Strip 8th bit (0/1)"),
    ("INLCR", 34, "Map NL to CR on input (0/1)"),
    ("IGNCR", 35, "Ignore CR on input (0/1)"),
    ("ICRNL", 36, "Map CR to NL on input (0/1)"),
    ("IUCLC", 37, "Map uppercase to lowercase (0/1)"),
    ("IXON", 38, "Enable output flow control (0/1)"),
    ("IXANY", 39, "Any char restarts output (0/1)"),
    ("IXOFF", 40, "Enable input flow control (0/1)"),
    ("IMAXBEL", 41, "Ring bell on full input queue (0/1)"),
    ("IUTF8", 42, "Input is UTF-8 (0/1)"),
    ("ISIG", 50, "Enable signal characters (0/1)"),
    ("ICANON", 51, "Canonical input (0/1)"),
    ("XCASE", 52, "Uppercase I/O translation (0/1)"),
    ("ECHO", 53, "Echo input (0/1)"),
    ("ECHOE", 54, "Visually erase characters (0/1)"),
    ("ECHOK", 55, "Kill char discards line (0/1)"),
    ("ECHONL", 56, "Echo NL even if ECHO off (0/1)"),
    ("NOFLSH", 57, "No flush after interrupt (0/1)"),
    ("TOSTOP", 58, "Stop background jobs on output (0/1)"),
    ("IEXTEN", 59, "Extended input processing (0/1)"),
    ("ECHOCTL", 60, "Echo control chars as ^X (0/1)"),
    ("ECHOKE", 61, "Visual erase for line kill (0/1)"),
    ("PENDIN", 62, "Retype pending input (0/1)"),
    ("OPOST", 70, "Output post-processing (0/1)"),
    ("OLCUC", 71, "Map lowercase to uppercase on output (0/1)"),
    ("ONLCR", 72, "Map NL to CR-NL on output (0/1)"),
    ("OCRNL", 73, "Map CR to NL on output (0/1)"),
    ("ONOCR", 74, "No CR output at column 0 (0/1)"),
    ("ONLRET", 75, "NL performs CR (0/1)"),
    ("CS7", 90, "7 bit mode (0/1)"),
    ("CS8", 91, "8 bit mode (0/1)"),
    ("PARENB", 92, "Parity enable (0/1)"),
    ("PARODD", 93, "Odd parity (0/1)"),
    ("TTY_OP_ISPEED", 128, "Input baud rate"),
    ("TTY_OP_OSPEED", 129, "Output baud rate"),
];

pub fn tty_modes(modes: &[TtyMode]) -> Vec<(Pty, u32)> {
    modes
        .iter()
        .filter_map(|m| {
            let code = TTY_MODES.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(m.name.trim()))?.1;
            Pty::from_u8(code).map(|p| (p, m.value))
        })
        .collect()
}

pub fn tty_catalog() -> Value {
    Value::Array(
        TTY_MODES
            .iter()
            .map(|(n, _, d)| json!({ "name": n, "description": d }))
            .collect(),
    )
}

// ─── Agent forwarding ──────────────────────────────────────

/// Relay a server-opened `auth-agent@openssh.com` channel to the local agent.
pub fn spawn_agent_proxy(channel: Channel<Msg>) {
    tokio::spawn(async move {
        let Some(sock) = std::env::var_os("SSH_AUTH_SOCK") else {
            log::warn!("Server opened an agent channel but SSH_AUTH_SOCK is not set");
            let _ = channel.close().await;
            return;
        };
        match tokio::net::UnixStream::connect(&sock).await {
            Ok(mut agent) => {
                let mut stream = channel.into_stream();
                if let Err(e) = tokio::io::copy_bidirectional(&mut stream, &mut agent).await {
                    log::debug!("Agent forwarding channel ended: {e}");
                }
            }
            Err(e) => {
                log::warn!("Could not connect to SSH agent: {e}");
                let _ = channel.close().await;
            }
        }
    });
}

// ─── X11 forwarding ────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct X11Display {
    /// The display string as given (e.g. ":0", "localhost:10.0").
    pub raw: String,
    /// Empty or "unix" means a local Unix socket.
    pub host: String,
    pub number: u32,
    pub screen: u32,
}

impl X11Display {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        let (host, rest) = s.rsplit_once(':')?;
        let (num, screen) = match rest.split_once('.') {
            Some((n, sc)) => (n, sc.parse().ok()?),
            None => (rest, 0),
        };
        Some(Self {
            raw: s.to_string(),
            host: host.to_string(),
            number: num.parse().ok()?,
            screen,
        })
    }

    /// Use the configured display, or `$DISPLAY` when none is set.
    pub fn resolve(configured: &str) -> Option<Self> {
        if !configured.trim().is_empty() {
            return Self::parse(configured);
        }
        std::env::var("DISPLAY").ok().and_then(|d| Self::parse(&d))
    }

    fn is_local(&self) -> bool {
        self.host.is_empty() || self.host == "unix"
    }
}

trait Duplex: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Duplex for T {}

async fn connect_display(d: &X11Display) -> std::io::Result<Box<dyn Duplex>> {
    if d.is_local() {
        let path = format!("/tmp/.X11-unix/X{}", d.number);
        match tokio::net::UnixStream::connect(&path).await {
            Ok(s) => return Ok(Box::new(s)),
            Err(e) => {
                // Linux X servers also listen on an abstract socket.
                #[cfg(target_os = "linux")]
                {
                    use std::os::linux::net::SocketAddrExt;
                    if let Ok(addr) = std::os::unix::net::SocketAddr::from_abstract_name(path.as_bytes()) {
                        if let Ok(std_sock) = std::os::unix::net::UnixStream::connect_addr(&addr) {
                            std_sock.set_nonblocking(true)?;
                            return Ok(Box::new(tokio::net::UnixStream::from_std(std_sock)?));
                        }
                    }
                }
                return Err(e);
            }
        }
    }
    let s = tokio::net::TcpStream::connect((d.host.as_str(), 6000 + d.number as u16)).await?;
    Ok(Box::new(s))
}

/// Relay a server-opened `x11` channel to the local X display.
pub fn spawn_x11_proxy(channel: Channel<Msg>, display: X11Display) {
    tokio::spawn(async move {
        match connect_display(&display).await {
            Ok(mut local) => {
                let mut stream = channel.into_stream();
                if let Err(e) = tokio::io::copy_bidirectional(&mut stream, &mut local).await {
                    log::debug!("X11 channel ended: {e}");
                }
            }
            Err(e) => {
                log::warn!("Could not connect to X display {}: {e}", display.raw);
                let _ = channel.close().await;
            }
        }
    });
}

/// Look up the local X authority cookie for `display` with `xauth`. The
/// real cookie is sent to the server so forwarded clients authenticate
/// against the local X server unchanged. Without one, a random cookie is
/// sent; that only works if the X server admits local clients by host.
pub async fn x11_cookie(display: &X11Display, protocol: &str) -> (String, String) {
    let proto = if protocol.trim().is_empty() { "MIT-MAGIC-COOKIE-1" } else { protocol.trim() };
    let output = tokio::process::Command::new("xauth")
        .arg("list")
        .arg(&display.raw)
        .output()
        .await;
    if let Ok(out) = output {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 && parts[1] == proto {
                return (proto.to_string(), parts[2].to_string());
            }
        }
    }
    log::warn!("No X authority cookie found for {}; sending a random one", display.raw);
    let bytes: [u8; 16] = rand::random();
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    (proto.to_string(), hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_displays() {
        let d = X11Display::parse(":0").unwrap();
        assert!(d.is_local());
        assert_eq!((d.number, d.screen), (0, 0));
        let d = X11Display::parse("localhost:10.1").unwrap();
        assert_eq!(d.host, "localhost");
        assert_eq!((d.number, d.screen), (10, 1));
        assert!(X11Display::parse("nonsense").is_none());
    }

    #[test]
    fn maps_tty_modes_by_name() {
        let modes = vec![
            TtyMode { name: "verase".into(), value: 127 },
            TtyMode { name: "BOGUS".into(), value: 1 },
        ];
        let out = tty_modes(&modes);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0], (Pty::VERASE, 127));
    }
}
