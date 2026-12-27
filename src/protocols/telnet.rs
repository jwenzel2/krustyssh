//! Telnet client (RFC 854) with the option set PuTTY negotiates: ECHO,
//! SUPPRESS-GO-AHEAD, BINARY, TERMINAL-TYPE, TERMINAL-SPEED, NAWS,
//! NEW-ENVIRON and OLD-ENVIRON.
//!
//! `Telnet` is the protocol state machine and does no I/O; `spawn_session`
//! runs it over a TCP connection, speaking the same command/event channels
//! as the SSH terminal session.

use std::collections::HashMap;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::Instant;

use crate::app::{SshCommand, SshEvent};
use crate::error::AppError;
use crate::models::connection::ConnectionProfile;
use crate::models::options::{SessionOptions, TelnetOptions};

// Commands
const SE: u8 = 240;
const NOP: u8 = 241;
const DM: u8 = 242;
const BRK: u8 = 243;
const IP: u8 = 244;
const AO: u8 = 245;
const AYT: u8 = 246;
const EC: u8 = 247;
const EL: u8 = 248;
const GA: u8 = 249;
const SB: u8 = 250;
const WILL: u8 = 251;
const WONT: u8 = 252;
const DO: u8 = 253;
const DONT: u8 = 254;
const IAC: u8 = 255;
const XEOF: u8 = 236;
const SUSP: u8 = 237;
const ABORT: u8 = 238;
const EOR: u8 = 239;

// Options
const OPT_BINARY: u8 = 0;
const OPT_ECHO: u8 = 1;
const OPT_SGA: u8 = 3;
const OPT_TTYPE: u8 = 24;
const OPT_NAWS: u8 = 31;
const OPT_TSPEED: u8 = 32;
const OPT_OLD_ENVIRON: u8 = 36;
const OPT_NEW_ENVIRON: u8 = 39;

// Subnegotiation codes
const SB_IS: u8 = 0;
const SB_SEND: u8 = 1;
const ENV_VAR: u8 = 0;
const ENV_VALUE: u8 = 1;
const ENV_ESC: u8 = 2;
// OLD-ENVIRON as most BSD-derived servers implement it (RFC 1408 has the
// two swapped).
const BSD_VAR: u8 = 1;
const BSD_VALUE: u8 = 0;

/// Options we offer to perform (WILL) and ask the server to perform (DO).
const OURS: &[u8] = &[OPT_BINARY, OPT_SGA, OPT_TTYPE, OPT_NAWS, OPT_TSPEED, OPT_OLD_ENVIRON, OPT_NEW_ENVIRON];
const THEIRS: &[u8] = &[OPT_BINARY, OPT_ECHO, OPT_SGA];

/// Sent at connect time unless negotiation is passive (as PuTTY does).
const INITIAL_WILL: &[u8] = &[OPT_NAWS, OPT_TSPEED, OPT_TTYPE, OPT_NEW_ENVIRON, OPT_SGA];
const INITIAL_DO: &[u8] = &[OPT_ECHO, OPT_SGA];

/// Special commands offered in the terminal menu: (name, label).
pub const SPECIALS: &[(&str, &str)] = &[
    ("ayt", "Are You There"),
    ("brk", "Break"),
    ("synch", "Synch"),
    ("ec", "Erase Character"),
    ("el", "Erase Line"),
    ("ga", "Go Ahead"),
    ("nop", "No Operation"),
    ("abort", "Abort Process"),
    ("ao", "Abort Output"),
    ("ip", "Interrupt Process"),
    ("susp", "Suspend Process"),
    ("eor", "End Of Record"),
    ("eof", "End Of File"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Q {
    #[default]
    No,
    Yes,
    /// We asked and are waiting for the answer.
    WantYes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Parse {
    Top,
    SeenCr,
    Iac,
    Will,
    Wont,
    Do,
    Dont,
    SbOpt,
    Sb,
    SbIac,
}

pub struct Telnet {
    opts: TelnetOptions,
    username: String,
    cols: u16,
    rows: u16,
    us: HashMap<u8, Q>,
    them: HashMap<u8, Q>,
    state: Parse,
    sb_opt: u8,
    sb_buf: Vec<u8>,
    /// Bytes waiting to go to the network.
    out: Vec<u8>,
    ldisc_changed: bool,
    /// Telnet commands are in use: we opened negotiation or the server sent
    /// one. Until then the peer may be a plain TCP service such as HTTP.
    speaking_telnet: bool,
}

/// The standard Telnet port. As with the traditional telnet command, only
/// here does the client open negotiation; other ports may be plain text
/// services, which would take the option bytes as garbage input.
const TELNET_PORT: u16 = 23;

fn push_escaped(out: &mut Vec<u8>, data: &[u8]) {
    for &b in data {
        if b == IAC {
            out.push(IAC);
        }
        out.push(b);
    }
}

impl Telnet {
    pub fn new(opts: TelnetOptions, username: String, cols: u16, rows: u16) -> Self {
        Self {
            opts,
            username,
            cols,
            rows,
            us: HashMap::new(),
            them: HashMap::new(),
            state: Parse::Top,
            sb_opt: 0,
            sb_buf: Vec::new(),
            out: Vec::new(),
            ldisc_changed: false,
            speaking_telnet: false,
        }
    }

    fn us(&self, opt: u8) -> bool {
        self.us.get(&opt) == Some(&Q::Yes)
    }

    fn them(&self, opt: u8) -> bool {
        self.them.get(&opt) == Some(&Q::Yes)
    }

    /// Start negotiating, unless configured to wait for the server.
    pub fn start(&mut self) {
        if self.opts.passive_negotiation {
            return;
        }
        self.speaking_telnet = true;
        for &opt in INITIAL_WILL {
            self.us.insert(opt, Q::WantYes);
            self.out.extend_from_slice(&[IAC, WILL, opt]);
        }
        for &opt in INITIAL_DO {
            self.them.insert(opt, Q::WantYes);
            self.out.extend_from_slice(&[IAC, DO, opt]);
        }
    }

    pub fn take_output(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.out)
    }

    /// Local echo / line editing as negotiated: the server echoing turns
    /// local echo off; the server suppressing go-ahead turns editing off.
    pub fn ldisc(&self) -> (bool, bool) {
        (!self.them(OPT_ECHO), !self.them(OPT_SGA))
    }

    pub fn take_ldisc_change(&mut self) -> Option<(bool, bool)> {
        std::mem::take(&mut self.ldisc_changed).then(|| self.ldisc())
    }

    fn activated_them(&mut self, opt: u8) {
        if opt == OPT_ECHO || opt == OPT_SGA {
            self.ldisc_changed = true;
        }
    }

    fn activated_us(&mut self, opt: u8) {
        if opt == OPT_NAWS {
            self.send_naws();
        }
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.cols = cols;
        self.rows = rows;
        if self.us(OPT_NAWS) {
            self.send_naws();
        }
    }

    fn send_naws(&mut self) {
        self.out.extend_from_slice(&[IAC, SB, OPT_NAWS]);
        let size = [
            (self.cols >> 8) as u8,
            self.cols as u8,
            (self.rows >> 8) as u8,
            self.rows as u8,
        ];
        push_escaped(&mut self.out, &size);
        self.out.extend_from_slice(&[IAC, SE]);
    }

    /// Process bytes from the server. Returns the data for the terminal;
    /// any replies are queued for `take_output`.
    pub fn receive(&mut self, data: &[u8]) -> Vec<u8> {
        let mut term = Vec::with_capacity(data.len());
        for &c in data {
            match self.state {
                Parse::Top | Parse::SeenCr => {
                    let after_cr = self.state == Parse::SeenCr;
                    self.state = Parse::Top;
                    if after_cr && c == 0 {
                        // CR NUL is a bare carriage return.
                    } else if c == IAC {
                        self.state = Parse::Iac;
                    } else {
                        term.push(c);
                        if c == b'\r' && !self.them(OPT_BINARY) {
                            self.state = Parse::SeenCr;
                        }
                    }
                }
                Parse::Iac => {
                    self.speaking_telnet |= c != IAC;
                    self.state = match c {
                        IAC => {
                            term.push(IAC);
                            Parse::Top
                        }
                        WILL => Parse::Will,
                        WONT => Parse::Wont,
                        DO => Parse::Do,
                        DONT => Parse::Dont,
                        SB => Parse::SbOpt,
                        _ => Parse::Top, // DM, NOP, GA, ... need no action
                    };
                }
                Parse::Will | Parse::Wont | Parse::Do | Parse::Dont => {
                    let cmd = self.state;
                    self.state = Parse::Top;
                    self.negotiate(cmd, c);
                }
                Parse::SbOpt => {
                    self.sb_opt = c;
                    self.sb_buf.clear();
                    self.state = Parse::Sb;
                }
                Parse::Sb => {
                    if c == IAC {
                        self.state = Parse::SbIac;
                    } else {
                        self.sb_buf.push(c);
                    }
                }
                Parse::SbIac => {
                    if c == SE {
                        self.state = Parse::Top;
                        self.subnegotiation();
                    } else {
                        // IAC IAC inside a subnegotiation is a literal 255.
                        self.sb_buf.push(c);
                        self.state = Parse::Sb;
                    }
                }
            }
        }
        term
    }

    fn negotiate(&mut self, cmd: Parse, opt: u8) {
        match cmd {
            Parse::Will => {
                if !THEIRS.contains(&opt) {
                    self.out.extend_from_slice(&[IAC, DONT, opt]);
                    return;
                }
                match self.them.get(&opt).copied().unwrap_or_default() {
                    Q::Yes => {}
                    Q::No => {
                        self.them.insert(opt, Q::Yes);
                        self.out.extend_from_slice(&[IAC, DO, opt]);
                        self.activated_them(opt);
                    }
                    Q::WantYes => {
                        self.them.insert(opt, Q::Yes);
                        self.activated_them(opt);
                    }
                }
            }
            Parse::Wont => match self.them.get(&opt).copied().unwrap_or_default() {
                Q::No => {}
                Q::Yes => {
                    self.them.insert(opt, Q::No);
                    self.out.extend_from_slice(&[IAC, DONT, opt]);
                    self.activated_them(opt);
                }
                Q::WantYes => {
                    self.them.insert(opt, Q::No);
                }
            },
            Parse::Do => {
                if !OURS.contains(&opt) {
                    self.out.extend_from_slice(&[IAC, WONT, opt]);
                    return;
                }
                match self.us.get(&opt).copied().unwrap_or_default() {
                    Q::Yes => {}
                    Q::No => {
                        self.us.insert(opt, Q::Yes);
                        self.out.extend_from_slice(&[IAC, WILL, opt]);
                        self.activated_us(opt);
                    }
                    Q::WantYes => {
                        self.us.insert(opt, Q::Yes);
                        self.activated_us(opt);
                    }
                }
            }
            Parse::Dont => match self.us.get(&opt).copied().unwrap_or_default() {
                Q::No => {}
                Q::Yes => {
                    self.us.insert(opt, Q::No);
                    self.out.extend_from_slice(&[IAC, WONT, opt]);
                }
                Q::WantYes => {
                    self.us.insert(opt, Q::No);
                }
            },
            _ => {}
        }
    }

    fn subnegotiation(&mut self) {
        if self.sb_buf.first() != Some(&SB_SEND) {
            return;
        }
        let opt = self.sb_opt;
        let mut body = Vec::new();
        match opt {
            OPT_TTYPE if self.us(OPT_TTYPE) => {
                // PuTTY sends the terminal type in upper case.
                body.extend(self.opts.terminal_type.trim().to_ascii_uppercase().bytes());
            }
            OPT_TSPEED if self.us(OPT_TSPEED) => {
                body.extend(self.opts.terminal_speed.trim().bytes());
            }
            OPT_NEW_ENVIRON | OPT_OLD_ENVIRON if self.us(opt) => {
                let (var, value) = if opt == OPT_OLD_ENVIRON && !self.opts.old_environ_rfc {
                    (BSD_VAR, BSD_VALUE)
                } else {
                    (ENV_VAR, ENV_VALUE)
                };
                let escape = |out: &mut Vec<u8>, s: &str| {
                    for b in s.bytes() {
                        if opt == OPT_NEW_ENVIRON && b <= 3 {
                            out.push(ENV_ESC);
                        }
                        out.push(b);
                    }
                };
                for e in self.opts.env.iter().filter(|e| !e.name.trim().is_empty()) {
                    body.push(var);
                    escape(&mut body, e.name.trim());
                    body.push(value);
                    escape(&mut body, &e.value);
                }
                if !self.username.is_empty() {
                    body.push(var);
                    escape(&mut body, "USER");
                    body.push(value);
                    escape(&mut body, &self.username);
                }
            }
            _ => return,
        }
        self.out.extend_from_slice(&[IAC, SB, opt, SB_IS]);
        push_escaped(&mut self.out, &body);
        self.out.extend_from_slice(&[IAC, SE]);
    }

    /// Queue keyboard input for the server.
    pub fn send_user(&mut self, data: &[u8]) {
        let binary = self.us(OPT_BINARY);
        for &b in data {
            match b {
                0x08 | 0x7f if self.opts.keyboard_specials => self.out.extend_from_slice(&[IAC, EC]),
                0x03 if self.opts.keyboard_specials => self.out.extend_from_slice(&[IAC, IP]),
                0x1a if self.opts.keyboard_specials => self.out.extend_from_slice(&[IAC, SUSP]),
                b'\r' if binary => self.out.push(b'\r'),
                b'\r' if self.opts.return_sends_newline => self.out.extend_from_slice(b"\r\n"),
                b'\r' => self.out.extend_from_slice(b"\r\0"),
                IAC => self.out.extend_from_slice(&[IAC, IAC]),
                b => self.out.push(b),
            }
        }
    }

    /// Queue a special command. "synch" is not handled here: it needs
    /// urgent data, which the connection sends itself.
    pub fn special(&mut self, name: &str) -> bool {
        let cmd = match name {
            "ayt" => AYT,
            "brk" => BRK,
            "ec" => EC,
            "el" => EL,
            "ga" => GA,
            "nop" => NOP,
            "abort" => ABORT,
            "ao" => AO,
            "ip" => IP,
            "susp" => SUSP,
            "eor" => EOR,
            "eof" => XEOF,
            _ => return false,
        };
        self.out.extend_from_slice(&[IAC, cmd]);
        true
    }
}

// ─── Connection ────────────────────────────────────────────

pub fn spawn_session(
    profile: ConnectionProfile,
    options: SessionOptions,
    cols: u32,
    rows: u32,
    event_tx: async_channel::Sender<SshEvent>,
) -> async_channel::Sender<SshCommand> {
    let (cmd_tx, cmd_rx) = async_channel::bounded::<SshCommand>(256);
    crate::runtime().spawn(async move {
        if let Err(e) = run_session(profile, options, cols, rows, event_tx.clone(), cmd_rx).await {
            let _ = event_tx.send(SshEvent::Error(e.to_string())).await;
            let _ = event_tx.send(SshEvent::Disconnected(Some(e.to_string()))).await;
        }
    });
    cmd_tx
}

/// Open a TCP connection honouring the connect timeout and TCP_NODELAY.
pub async fn connect_tcp(
    host: &str,
    port: u16,
    options: &SessionOptions,
) -> Result<tokio::net::TcpStream, AppError> {
    let conn = &options.connection;
    let addr = format!("{host}:{port}");
    let tcp = tokio::net::TcpStream::connect(&addr);
    let socket = if conn.connect_timeout_secs > 0 {
        tokio::time::timeout(Duration::from_secs(conn.connect_timeout_secs as u64), tcp)
            .await
            .map_err(|_| {
                AppError::Connection(format!(
                    "Timed out after {} s connecting to {addr}",
                    conn.connect_timeout_secs
                ))
            })?
    } else {
        tcp.await
    }
    .map_err(|e| AppError::Connection(format!("{addr}: {e}")))?;
    if let Err(e) = socket.set_nodelay(conn.tcp_nodelay) {
        log::warn!("Could not set TCP_NODELAY: {e}");
    }
    Ok(socket)
}

/// Telnet Synch: IAC DM with the DM marked as TCP urgent data.
fn send_synch(stream: &tokio::net::TcpStream) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    let buf = [IAC, DM];
    // SAFETY: valid socket fd and a live buffer of the given length.
    let n = unsafe {
        nix::libc::send(stream.as_raw_fd(), buf.as_ptr().cast(), buf.len(), nix::libc::MSG_OOB)
    };
    if n < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

async fn run_session(
    profile: ConnectionProfile,
    options: SessionOptions,
    cols: u32,
    rows: u32,
    event_tx: async_channel::Sender<SshEvent>,
    cmd_rx: async_channel::Receiver<SshCommand>,
) -> Result<(), AppError> {
    let mut stream = connect_tcp(&profile.hostname, profile.port, &options).await?;
    let _ = event_tx.send(SshEvent::Connected).await;

    let mut telnet_options = options.telnet.clone();
    telnet_options.passive_negotiation |= profile.port != TELNET_PORT;
    let mut tn = Telnet::new(
        telnet_options,
        profile.username.clone(),
        cols.min(u16::MAX as u32) as u16,
        rows.min(u16::MAX as u32) as u16,
    );
    tn.start();

    let conn = &options.connection;
    let keepalive = (conn.keepalive_interval_secs > 0)
        .then(|| Duration::from_secs(conn.keepalive_interval_secs as u64));
    let inactivity = (conn.inactivity_timeout_secs > 0)
        .then(|| Duration::from_secs(conn.inactivity_timeout_secs as u64));
    let mut keepalive_at = keepalive.map(|d| Instant::now() + d);
    let mut last_rx = Instant::now();
    let mut buf = vec![0u8; 16 * 1024];
    let io_err = |e: std::io::Error| AppError::Connection(e.to_string());

    loop {
        let out = tn.take_output();
        if !out.is_empty() {
            stream.write_all(&out).await.map_err(io_err)?;
            if let Some(d) = keepalive {
                keepalive_at = Some(Instant::now() + d);
            }
        }
        if let Some((echo, edit)) = tn.take_ldisc_change() {
            let _ = event_tx.send(SshEvent::LineDiscipline { echo, edit }).await;
        }

        let far = Instant::now() + Duration::from_secs(86400);
        let inactivity_at = inactivity.map(|d| last_rx + d);
        tokio::select! {
            cmd = cmd_rx.recv() => match cmd {
                Ok(SshCommand::SendData(data)) => tn.send_user(&data),
                Ok(SshCommand::Resize { cols, rows }) => {
                    tn.resize(cols.min(u16::MAX as u32) as u16, rows.min(u16::MAX as u32) as u16)
                }
                Ok(SshCommand::Special(name)) => {
                    if name == "synch" {
                        if let Err(e) = send_synch(&stream) {
                            log::warn!("Telnet Synch failed: {e}");
                        }
                    } else {
                        tn.special(&name);
                    }
                }
                Ok(SshCommand::StartTunnel(_)) | Ok(SshCommand::StopTunnel(_)) => {}
                Ok(SshCommand::Disconnect) | Err(_) => {
                    let _ = stream.shutdown().await;
                    let _ = event_tx.send(SshEvent::Disconnected(None)).await;
                    return Ok(());
                }
            },
            n = stream.read(&mut buf) => {
                let n = n.map_err(io_err)?;
                if n == 0 {
                    let _ = event_tx.send(SshEvent::Disconnected(None)).await;
                    return Ok(());
                }
                last_rx = Instant::now();
                let term = tn.receive(&buf[..n]);
                if !term.is_empty() {
                    let _ = event_tx.send(SshEvent::Data(term)).await;
                }
            }
            _ = tokio::time::sleep_until(keepalive_at.unwrap_or(far)), if keepalive_at.is_some() => {
                if tn.speaking_telnet {
                    tn.special("nop");
                }
                keepalive_at = keepalive.map(|d| Instant::now() + d);
            }
            _ = tokio::time::sleep_until(inactivity_at.unwrap_or(far)), if inactivity_at.is_some() => {
                return Err(AppError::Connection(format!(
                    "No data received for {} s; closing the connection",
                    conn.inactivity_timeout_secs
                )));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::options::EnvVar;

    fn telnet() -> Telnet {
        Telnet::new(TelnetOptions::default(), "alice".into(), 80, 24)
    }

    #[test]
    fn active_start_requests_options() {
        let mut t = telnet();
        t.start();
        let out = t.take_output();
        assert!(out.windows(3).any(|w| w == [IAC, WILL, OPT_NAWS]));
        assert!(out.windows(3).any(|w| w == [IAC, DO, OPT_ECHO]));
    }

    #[test]
    fn passive_start_sends_nothing() {
        let mut o = TelnetOptions::default();
        o.passive_negotiation = true;
        let mut t = Telnet::new(o, String::new(), 80, 24);
        t.start();
        assert!(t.take_output().is_empty());
    }

    #[test]
    fn server_echo_and_sga_turn_off_ldisc() {
        let mut t = telnet();
        assert_eq!(t.ldisc(), (true, true));
        let data = t.receive(&[IAC, WILL, OPT_ECHO, b'h', b'i', IAC, WILL, OPT_SGA]);
        assert_eq!(data, b"hi");
        assert_eq!(t.take_output(), vec![IAC, DO, OPT_ECHO, IAC, DO, OPT_SGA]);
        assert_eq!(t.take_ldisc_change(), Some((false, false)));
        assert_eq!(t.take_ldisc_change(), None);
    }

    #[test]
    fn requested_option_acknowledged_without_reply() {
        let mut t = telnet();
        t.start();
        t.take_output();
        t.receive(&[IAC, WILL, OPT_ECHO]);
        assert!(t.take_output().is_empty());
        assert_eq!(t.ldisc().0, false);
    }

    #[test]
    fn unsupported_options_refused() {
        let mut t = telnet();
        t.receive(&[IAC, DO, 99, IAC, WILL, 98]);
        assert_eq!(t.take_output(), vec![IAC, WONT, 99, IAC, DONT, 98]);
    }

    #[test]
    fn naws_sent_on_do_and_resize() {
        let mut t = telnet();
        t.receive(&[IAC, DO, OPT_NAWS]);
        assert_eq!(
            t.take_output(),
            vec![IAC, WILL, OPT_NAWS, IAC, SB, OPT_NAWS, 0, 80, 0, 24, IAC, SE]
        );
        t.resize(255, 50);
        assert_eq!(t.take_output(), vec![IAC, SB, OPT_NAWS, 0, 255, 255, 0, 50, IAC, SE]);
    }

    #[test]
    fn terminal_type_and_speed() {
        let mut t = telnet();
        t.receive(&[IAC, DO, OPT_TTYPE, IAC, DO, OPT_TSPEED]);
        t.take_output();
        t.receive(&[IAC, SB, OPT_TTYPE, SB_SEND, IAC, SE]);
        let mut want = vec![IAC, SB, OPT_TTYPE, SB_IS];
        want.extend(b"XTERM");
        want.extend([IAC, SE]);
        assert_eq!(t.take_output(), want);
        t.receive(&[IAC, SB, OPT_TSPEED, SB_SEND, IAC, SE]);
        assert!(t.take_output().ends_with(&[b'3', b'8', b'4', b'0', b'0', IAC, SE]));
    }

    #[test]
    fn environ_sends_user_and_vars() {
        let mut o = TelnetOptions::default();
        o.env.push(EnvVar { name: "LANG".into(), value: "C".into() });
        let mut t = Telnet::new(o, "bob".into(), 80, 24);
        t.receive(&[IAC, DO, OPT_NEW_ENVIRON]);
        t.take_output();
        t.receive(&[IAC, SB, OPT_NEW_ENVIRON, SB_SEND, IAC, SE]);
        let mut want = vec![IAC, SB, OPT_NEW_ENVIRON, SB_IS, ENV_VAR];
        want.extend(b"LANG");
        want.push(ENV_VALUE);
        want.extend(b"C");
        want.push(ENV_VAR);
        want.extend(b"USER");
        want.push(ENV_VALUE);
        want.extend(b"bob");
        want.extend([IAC, SE]);
        assert_eq!(t.take_output(), want);
    }

    #[test]
    fn old_environ_bsd_codes() {
        let mut t = telnet();
        t.receive(&[IAC, DO, OPT_OLD_ENVIRON]);
        t.take_output();
        t.receive(&[IAC, SB, OPT_OLD_ENVIRON, SB_SEND, IAC, SE]);
        let out = t.take_output();
        assert_eq!(out[4], BSD_VAR);
        assert_eq!(out[9], BSD_VALUE);
    }

    #[test]
    fn data_unescaping() {
        let mut t = telnet();
        assert_eq!(t.receive(&[b'a', IAC, IAC, b'\r', 0, b'b']), vec![b'a', IAC, b'\r', b'b']);
        // Split across reads.
        assert_eq!(t.receive(&[b'\r']), b"\r");
        assert_eq!(t.receive(&[0, b'c', IAC]), b"c");
        assert_eq!(t.receive(&[NOP, b'd']), b"d");
    }

    #[test]
    fn return_and_keyboard_specials() {
        let mut t = telnet();
        t.send_user(b"ls\r");
        assert_eq!(t.take_output(), b"ls\r\n");
        let mut o = TelnetOptions::default();
        o.return_sends_newline = false;
        o.keyboard_specials = true;
        let mut t = Telnet::new(o, String::new(), 80, 24);
        t.send_user(&[b'x', b'\r', 0x7f, 0x03, IAC]);
        assert_eq!(t.take_output(), vec![b'x', b'\r', 0, IAC, EC, IAC, IP, IAC, IAC]);
    }

    /// A whole session against a local listener acting as the server.
    #[test]
    fn session_against_local_server() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut profile = ConnectionProfile::new("t".into(), "127.0.0.1".into(), port, "carol".into());
        profile.protocol = crate::models::connection::Protocol::Telnet;
        let (event_tx, event_rx) = async_channel::bounded(16);
        let cmd_tx = spawn_session(profile, SessionOptions::default(), 80, 24, event_tx);
        let (mut server, _) = listener.accept().unwrap();
        let recv = || event_rx.recv_blocking().unwrap();
        assert!(matches!(recv(), SshEvent::Connected));

        // Not port 23, so the client waits: the server opens negotiation,
        // and the first bytes it gets are the replies.
        server.write_all(&[IAC, WILL, OPT_ECHO, IAC, WILL, OPT_SGA]).unwrap();
        let mut buf = [0u8; 6];
        server.read_exact(&mut buf).unwrap();
        assert_eq!(buf, [IAC, DO, OPT_ECHO, IAC, DO, OPT_SGA]);
        server.write_all(b"login: ").unwrap();
        let mut got_prompt = false;
        let mut got_ldisc = false;
        while !(got_prompt && got_ldisc) {
            match recv() {
                SshEvent::Data(d) => {
                    assert_eq!(d, b"login: ");
                    got_prompt = true;
                }
                SshEvent::LineDiscipline { echo, edit } => {
                    assert!(!echo && !edit);
                    got_ldisc = true;
                }
                e => panic!("unexpected {e:?}"),
            }
        }

        cmd_tx.send_blocking(SshCommand::SendData(b"root\r".to_vec())).unwrap();
        let mut buf = [0u8; 6];
        server.read_exact(&mut buf).unwrap();
        assert_eq!(&buf, b"root\r\n");

        drop(server);
        assert!(matches!(recv(), SshEvent::Disconnected(None)));
    }

    /// Telnetting to a plain text service (HTTP, SMTP, ...) must put nothing
    /// on the wire but what is typed, keepalives included.
    #[test]
    fn plain_text_service_gets_only_typed_bytes() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut profile = ConnectionProfile::new("t".into(), "127.0.0.1".into(), port, String::new());
        profile.protocol = crate::models::connection::Protocol::Telnet;
        let mut options = SessionOptions::default();
        options.connection.keepalive_interval_secs = 1;
        let (event_tx, event_rx) = async_channel::bounded(16);
        let cmd_tx = spawn_session(profile, options, 80, 24, event_tx);
        let (mut server, _) = listener.accept().unwrap();
        assert!(matches!(event_rx.recv_blocking().unwrap(), SshEvent::Connected));
        cmd_tx.send_blocking(SshCommand::Resize { cols: 120, rows: 40 }).unwrap();

        // Long enough for a keepalive to come due.
        std::thread::sleep(Duration::from_millis(1500));
        let request = b"GET / HTTP/1.0\r\n\r\n";
        cmd_tx.send_blocking(SshCommand::SendData(b"GET / HTTP/1.0\r\r".to_vec())).unwrap();
        let mut buf = vec![0u8; request.len()];
        server.read_exact(&mut buf).unwrap();
        assert_eq!(buf, request);

        server.write_all(b"HTTP/1.1 200 OK\r\n").unwrap();
        match event_rx.recv_blocking().unwrap() {
            SshEvent::Data(d) => assert_eq!(d, b"HTTP/1.1 200 OK\r\n"),
            e => panic!("unexpected {e:?}"),
        }
    }

    #[test]
    fn special_commands() {
        let mut t = telnet();
        assert!(t.special("ayt"));
        assert!(!t.special("bogus"));
        assert_eq!(t.take_output(), vec![IAC, AYT]);
        for (name, _) in SPECIALS.iter().filter(|(n, _)| *n != "synch") {
            assert!(t.special(name), "{name}");
        }
    }
}
