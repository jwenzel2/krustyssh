//! Serial line backend (PuTTY's Connection > Serial), using termios.

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;

use nix::sys::termios::{self, ControlFlags, InputFlags, SetArg, SpecialCharacterIndices};
use tokio::io::unix::AsyncFd;

use crate::app::{SshCommand, SshEvent};
use crate::error::AppError;
use crate::models::connection::{ConnectionProfile, FlowControl, Parity, SerialConfig};

/// Special commands offered in the terminal menu: (name, label).
pub const SPECIALS: &[(&str, &str)] = &[("brk", "Break")];

fn open_error(line: &str, e: std::io::Error) -> AppError {
    let hint = match e.kind() {
        std::io::ErrorKind::PermissionDenied => {
            "\n\nYour user needs access to the device: on most distributions, join the \
             'uucp' or 'dialout' group and log in again."
        }
        std::io::ErrorKind::NotFound => "\n\nCheck that the device is plugged in and the path is right.",
        _ => "",
    };
    AppError::Connection(format!("Could not open {line}: {e}{hint}"))
}

/// Open and configure the line. The file is left non-blocking.
pub fn open_line(cfg: &SerialConfig) -> Result<File, AppError> {
    let line = cfg.line.trim();
    if line.is_empty() {
        return Err(AppError::Connection("No serial line configured".into()));
    }
    if cfg.flow_control == FlowControl::DsrDtr {
        return Err(AppError::Connection(
            "DSR/DTR flow control is not supported on Linux. Choose None, XON/XOFF or RTS/CTS.".into(),
        ));
    }
    if cfg.speed == 0 {
        return Err(AppError::Connection("Serial speed must be greater than zero".into()));
    }

    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(nix::libc::O_NOCTTY | nix::libc::O_NONBLOCK)
        .open(line)
        .map_err(|e| open_error(line, e))?;

    let cfg_err = |what: &str, e: nix::Error| {
        AppError::Connection(format!("Could not configure {line} ({what}): {e}"))
    };
    let mut t = termios::tcgetattr(&file).map_err(|e| {
        if e == nix::Error::ENOTTY {
            AppError::Connection(format!("{line} is not a serial device"))
        } else {
            cfg_err("read settings", e)
        }
    })?;
    termios::cfmakeraw(&mut t);

    let cf = &mut t.control_flags;
    cf.remove(ControlFlags::CSIZE | ControlFlags::CSTOPB | ControlFlags::PARENB
        | ControlFlags::PARODD | ControlFlags::CMSPAR | ControlFlags::CRTSCTS);
    cf.insert(ControlFlags::CREAD | ControlFlags::CLOCAL);
    cf.insert(match cfg.data_bits {
        5 => ControlFlags::CS5,
        6 => ControlFlags::CS6,
        7 => ControlFlags::CS7,
        _ => ControlFlags::CS8,
    });
    // Linux has no 1.5 stop bits; like PuTTY, anything above 1 means 2.
    if cfg.stop_halfbits > 2 {
        cf.insert(ControlFlags::CSTOPB);
    }
    match cfg.parity {
        Parity::None => {}
        Parity::Odd => cf.insert(ControlFlags::PARENB | ControlFlags::PARODD),
        Parity::Even => cf.insert(ControlFlags::PARENB),
        Parity::Mark => cf.insert(ControlFlags::PARENB | ControlFlags::CMSPAR | ControlFlags::PARODD),
        Parity::Space => cf.insert(ControlFlags::PARENB | ControlFlags::CMSPAR),
    }
    t.input_flags.remove(InputFlags::IXON | InputFlags::IXOFF | InputFlags::IXANY);
    match cfg.flow_control {
        FlowControl::XonXoff => t.input_flags.insert(InputFlags::IXON | InputFlags::IXOFF),
        FlowControl::RtsCts => t.control_flags.insert(ControlFlags::CRTSCTS),
        FlowControl::None | FlowControl::DsrDtr => {}
    }
    t.control_chars[SpecialCharacterIndices::VMIN as usize] = 1;
    t.control_chars[SpecialCharacterIndices::VTIME as usize] = 0;
    termios::tcsetattr(&file, SetArg::TCSANOW, &t).map_err(|e| cfg_err("apply settings", e))?;

    set_speed(&file, cfg.speed).map_err(|e| {
        AppError::Connection(format!("Could not set {line} to {} baud: {e}", cfg.speed))
    })?;
    Ok(file)
}

/// Any baud rate, not just the standard ones, through termios2 + BOTHER.
fn set_speed(file: &File, speed: u32) -> std::io::Result<()> {
    let fd = file.as_raw_fd();
    // SAFETY: termios2 is plain data; the ioctls read/write exactly one.
    unsafe {
        let mut t2: nix::libc::termios2 = std::mem::zeroed();
        if nix::libc::ioctl(fd, nix::libc::TCGETS2, &mut t2) < 0 {
            return Err(std::io::Error::last_os_error());
        }
        t2.c_cflag &= !nix::libc::CBAUD;
        t2.c_cflag |= nix::libc::BOTHER;
        t2.c_ispeed = speed;
        t2.c_ospeed = speed;
        if nix::libc::ioctl(fd, nix::libc::TCSETS2, &t2) < 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

pub fn spawn_session(
    profile: ConnectionProfile,
    event_tx: async_channel::Sender<SshEvent>,
) -> async_channel::Sender<SshCommand> {
    let (cmd_tx, cmd_rx) = async_channel::bounded::<SshCommand>(256);
    crate::runtime().spawn(async move {
        if let Err(e) = run_session(profile, event_tx.clone(), cmd_rx).await {
            let _ = event_tx.send(SshEvent::Error(e.to_string())).await;
            let _ = event_tx.send(SshEvent::Disconnected(Some(e.to_string()))).await;
        }
    });
    cmd_tx
}

async fn write_all(fd: &AsyncFd<File>, mut data: &[u8]) -> std::io::Result<()> {
    while !data.is_empty() {
        let mut guard = fd.writable().await?;
        match guard.try_io(|inner| inner.get_ref().write(data)) {
            Ok(Ok(n)) => data = &data[n..],
            Ok(Err(e)) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Ok(Err(e)) => return Err(e),
            Err(_would_block) => {}
        }
    }
    Ok(())
}

async fn run_session(
    profile: ConnectionProfile,
    event_tx: async_channel::Sender<SshEvent>,
    cmd_rx: async_channel::Receiver<SshCommand>,
) -> Result<(), AppError> {
    let line = profile.serial.line.trim().to_string();
    let file = open_line(&profile.serial)?;
    // SAFETY: the AsyncFd owns the File, so its descriptor stays open and
    // unchanged for the AsyncFd's whole lifetime.
    let fd = unsafe { AsyncFd::register(file) }
        .map_err(|e| open_error(&line, e.into_parts().1))?;
    let _ = event_tx.send(SshEvent::Connected).await;

    let lost = |e: std::io::Error| AppError::Connection(format!("{line}: {e}"));
    let mut buf = vec![0u8; 16 * 1024];
    loop {
        tokio::select! {
            cmd = cmd_rx.recv() => match cmd {
                Ok(SshCommand::SendData(data)) => write_all(&fd, &data).await.map_err(lost)?,
                Ok(SshCommand::Special(name)) if name == "brk" => {
                    // tcsendbreak blocks for the length of the break.
                    let r = tokio::task::block_in_place(|| termios::tcsendbreak(fd.get_ref(), 0));
                    if let Err(e) = r {
                        log::warn!("Serial break failed: {e}");
                    }
                }
                Ok(SshCommand::Disconnect) | Err(_) => {
                    let _ = event_tx.send(SshEvent::Disconnected(None)).await;
                    return Ok(());
                }
                Ok(_) => {}
            },
            guard = fd.readable() => {
                let mut guard = guard.map_err(lost)?;
                match guard.try_io(|inner| inner.get_ref().read(&mut buf)) {
                    Ok(Ok(0)) => {
                        let _ = event_tx.send(SshEvent::Disconnected(Some(format!("{line} closed")))).await;
                        return Ok(());
                    }
                    Ok(Ok(n)) => {
                        let _ = event_tx.send(SshEvent::Data(buf[..n].to_vec())).await;
                    }
                    Ok(Err(e)) if e.kind() == std::io::ErrorKind::Interrupted => {}
                    Ok(Err(e)) => return Err(lost(e)),
                    Err(_would_block) => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_config_before_opening() {
        let mut cfg = SerialConfig::default();
        cfg.line = "  ".into();
        assert!(open_line(&cfg).is_err());
        cfg.line = "/dev/null".into();
        cfg.flow_control = FlowControl::DsrDtr;
        assert!(open_line(&cfg).unwrap_err().to_string().contains("DSR/DTR"));
    }

    #[test]
    fn non_tty_is_reported() {
        let mut cfg = SerialConfig::default();
        cfg.line = "/dev/null".into();
        assert!(open_line(&cfg).unwrap_err().to_string().contains("not a serial device"));
    }

    /// Configure a pseudo-terminal as a stand-in for a real line. Linux ptys
    /// ignore the hardware bits (data/stop bits, parity), so only the
    /// software settings can be checked here.
    #[test]
    fn configures_a_pty() {
        let pty = nix::pty::openpty(None, None).unwrap();
        let path = std::fs::read_link(format!("/proc/self/fd/{}", pty.slave.as_raw_fd())).unwrap();
        let mut cfg = SerialConfig::default();
        cfg.line = path.to_string_lossy().into_owned();
        cfg.data_bits = 7;
        cfg.parity = Parity::Even;
        cfg.stop_halfbits = 4;
        cfg.speed = 250000; // non-standard, needs BOTHER
        let file = open_line(&cfg).unwrap();
        let t = termios::tcgetattr(&file).unwrap();
        assert!(t.input_flags.contains(InputFlags::IXON | InputFlags::IXOFF));
        assert!(!t.local_flags.intersects(termios::LocalFlags::ECHO | termios::LocalFlags::ICANON));
    }

    #[test]
    fn session_moves_data_both_ways() {
        let pty = nix::pty::openpty(None, None).unwrap();
        let path = std::fs::read_link(format!("/proc/self/fd/{}", pty.slave.as_raw_fd())).unwrap();
        let mut profile = ConnectionProfile::new("s".into(), String::new(), 0, String::new());
        profile.serial.line = path.to_string_lossy().into_owned();
        profile.serial.flow_control = FlowControl::None;
        let (event_tx, event_rx) = async_channel::bounded(16);
        let cmd_tx = spawn_session(profile, event_tx);
        let recv = || event_rx.recv_blocking().unwrap();
        assert!(matches!(recv(), SshEvent::Connected));

        let mut master = File::from(pty.master);
        master.write_all(b"hello").unwrap();
        match recv() {
            SshEvent::Data(d) => assert_eq!(d, b"hello"),
            e => panic!("unexpected {e:?}"),
        }
        cmd_tx.send_blocking(SshCommand::SendData(b"AT\r".to_vec())).unwrap();
        let mut buf = [0u8; 3];
        master.read_exact(&mut buf).unwrap();
        assert_eq!(&buf, b"AT\r");
        cmd_tx.send_blocking(SshCommand::Disconnect).unwrap();
        assert!(matches!(recv(), SshEvent::Disconnected(None)));
    }
}
