# krustyssh

A Linux SSH, Telnet, and serial terminal client built with Rust and Qt6. It gives you tabbed terminals, a dual-pane SFTP file manager, SSH key management, and Cloudflare Tunnel support, and it follows your desktop's Qt theme (it is designed with KDE Plasma / Breeze in mind).

The UI is Qt Widgets driven from Rust through [cxx-qt](https://github.com/KDAB/cxx-qt), the terminal is [QTermWidget](https://github.com/lxqt/qtermwidget) (Qt6 build), and SSH/SFTP is handled by [russh](https://github.com/Eugeny/russh).

> krustyssh is the third generation of this app: it started as grustyssh (GTK4/libadwaita), was ported to Windows as wrustyssh (Slint), and was ported back to Linux on Qt6 as krustyssh.

## Features

- **Saved connections** with name, host, port, username, and authentication by password, public key, or both. Passwords are asked for at connect time and are not saved.
- **Quick Connect** next to the `+` button for one-off temporary sessions that are not saved. Defaults to SSH with password authentication, and uniquely lets you load an SSH private key directly from a file on disk in addition to selecting keys from the Key Manager. Telnet and Serial open as plain terminals: no username is asked for or sent, and you log in at the remote prompt.
- **Tabbed terminals** using QTermWidget, for three connection types chosen in the connection editor (whose fields and option pages change to match):
  - *SSH*, with all the features below
  - *Telnet*, with the options PuTTY negotiates (echo, suppress go-ahead, binary, terminal type and speed, window size, NEW-ENVIRON and OLD-ENVIRON), an optional auto-login username sent as `USER`, and the Telnet special commands (Are You There, Break, Synch, Interrupt Process, and so on) in the terminal's right-click menu. Telnet is not encrypted.
  - *Serial*, for a device such as `/dev/ttyUSB0`, with any baud rate, 5 to 8 data bits, 1, 1.5, or 2 stop bits, parity (none, odd, even, mark, space), and flow control (none, XON/XOFF, RTS/CTS). Break is in the right-click menu. Opening a serial device usually needs membership of the `uucp` or `dialout` group.

  The terminal button in the sidebar opens whichever type the connection uses. The SFTP button is greyed out for Telnet and Serial connections.
- **Dual-pane SFTP window** in the style of a desktop FTP client:
  - local and remote file panes with sizes, types, dates, permissions, and owners
  - upload and download by button, context menu, or drag and drop
  - create, rename, and delete files and folders on either side
  - a transfer queue with progress and speed, plus tabs for queued, failed, and successful transfers (retry failed ones from the context menu)
  - an "already exists" prompt with overwrite, overwrite if newer, or skip, and an option to apply it to the rest of the transfer
- **SSH key manager**: generate Ed25519, ECDSA P-256, or RSA 4096 keys, import existing keys, copy a public key to the clipboard, and export or import an encrypted key backup (AES-256-GCM, passphrase stretched with Argon2id).
- **Host key verification** with a prompt showing the fingerprint for new or changed hosts.
- **Cloudflare Tunnel**: connections can go through `cloudflared access ssh` (requires `cloudflared` on your `PATH`, in `/usr/bin`, `/usr/local/bin`, `/snap/bin`, or `~/.local/bin`).
- **Connection backup and restore** to and from a JSON file.
- **PuTTY-style preferences** in a category tree. Every section except Appearance can also be overridden per connection, under that connection's own settings:
  - *Appearance*: UI font and size, sidebar button size, connection list text sizes
  - *Terminal*: font, color scheme, background opacity, cursor shape and blink, scroll bar position, margin, bold-as-bright, line drawing
  - *Terminal > Behaviour*: scrollback, bell (none, system beep, visual flash, or tab highlight and notification), key bindings, word characters for selection, multi-line paste confirmation, trimming pasted newlines, OSC 8 hyperlinks
  - *Terminal > Line discipline*: local echo and local line editing (Auto, Force on, Force off), implicit CR in every LF, implicit LF in every CR
  - *Connection*: connect timeout, keepalive interval and limit, inactivity timeout, TCP_NODELAY, rekey time and data limits (Telnet uses the timeouts, TCP_NODELAY, and sends NOP as its keepalive)
  - *Telnet*: terminal type, terminal speeds, environment variables, BSD or RFC 1408 OLD-ENVIRON codes, passive or active negotiation (active applies to port 23 only; other ports always wait for the server, so you can telnet to plain text services such as HTTP or SMTP), keyboard sending Telnet special commands, Return sending Telnet New Line
  - *SSH*: compression, plus ordered and checkable lists of key exchange, cipher, MAC, and host key algorithms (weak ones are off by default)
  - *SSH > Data*: `$TERM`, environment variables, a remote command to run instead of a shell, channel window and packet size
  - *SSH > TTY modes*: terminal modes sent with the pty request
  - *SSH > Forwarding*: SSH agent forwarding (through `$SSH_AUTH_SOCK`) and X11 forwarding (uses the cookie from `xauth`)

## Requirements

- A recent stable Rust toolchain (edition 2021), e.g. from [rustup](https://rustup.rs)
- Qt 6 (Core, Gui, Widgets) with development headers and `qmake`
- QTermWidget built for Qt6 (`libqtermwidget6`, headers in `/usr/include/qtermwidget6`)
- A C++17 compiler, `cmake`, and `pkg-config`
- Optional: `cloudflared` for Cloudflare Tunnel connections

### Arch Linux

```sh
sudo pacman -S --needed rust cmake pkgconf qt6-base qtermwidget
```

On Arch, the `qtermwidget` package is the Qt6 build.

<!-- TODO: package names below are unverified. -->
### Debian / Ubuntu

```sh
sudo apt install build-essential cmake pkg-config qt6-base-dev libqtermwidget6-dev
```

Ubuntu 24.04 does not ship a Qt6 QTermWidget package, so you may need to build [QTermWidget](https://github.com/lxqt/qtermwidget) from source there.

### Fedora

```sh
sudo dnf install gcc-c++ cmake pkgconf qt6-qtbase-devel qtermwidget-devel
```

## Building

```sh
git clone https://github.com/jwenzel2/krustyssh.git
cd krustyssh
cargo build --release
```

The binary is written to `target/release/krustyssh`.

If more than one Qt version is installed, point the build at Qt 6's `qmake`:

```sh
QMAKE=/usr/lib/qt6/bin/qmake cargo build --release
```

The build script expects the QTermWidget headers in `/usr/include/qtermwidget6` and links against `libqtermwidget6`.

## Running

```sh
cargo run --release
```

Set `RUST_LOG` to control log output:

```sh
RUST_LOG=info cargo run --release
RUST_LOG=krustyssh=debug cargo run --release
```

Use release builds for real use; debug builds are much slower at encryption, which makes SFTP transfers crawl.

## Installing on Arch Linux

An Arch `PKGBUILD` in `packaging/arch` builds from your local checkout (not from a downloaded tarball):

```sh
cd packaging/arch
cargo generate-lockfile --manifest-path ../../Cargo.toml   # only if Cargo.lock is missing
makepkg -si
```

This installs the binary to `/usr/bin/krustyssh`, plus the icon and a `.desktop` entry so it shows up in your application menu.

The `PKGBUILD` builds with `--locked`, and `Cargo.lock` is not committed, so a fresh clone needs the lockfile generated first.

## Where your data lives

| What | Path |
|------|------|
| Connections | `~/.config/krustyssh/profiles.json` |
| Settings | `~/.config/krustyssh/settings.json` |
| Known host keys | `~/.config/krustyssh/known_hosts` |
| SSH keys and key index | `~/.local/share/krustyssh/keys/`, `~/.local/share/krustyssh/keys.json` |

These follow `XDG_CONFIG_HOME` and `XDG_DATA_HOME` if you set them.

## Project structure

```
krustyssh/
├── build.rs              # Build script: writes the Qt C++ UI (main window, dialogs,
│                         # SFTP window) to OUT_DIR and compiles it with cxx-qt-build
├── src/
│   ├── main.rs           # Entry point
│   ├── app.rs            # Application state and logic
│   ├── config.rs         # Config and data paths
│   ├── error.rs          # Error types
│   ├── keys/             # Key generation and encrypted key storage
│   ├── models/           # Connection, key, tunnel, and session option models
│   ├── protocols/        # Telnet and serial backends, local echo/line editing
│   ├── ssh/              # SSH sessions, SFTP, host keys, algorithms, agent/X11
│   │                     # forwarding, Cloudflare Tunnel
│   ├── storage/          # Saved connection profiles
│   └── ui/               # cxx-qt bridge between Rust and the Qt UI
├── packaging/
│   ├── arch/PKGBUILD     # Arch Linux package
│   └── krustyssh.desktop # Desktop entry
├── icon.png              # Application icon
└── Cargo.toml
```

Note that the Qt C++ code is not in separate `.cpp`/`.h` files: it lives as string constants in `build.rs`, which writes them out at build time.

## Key dependencies

| Crate / library | Purpose |
|-----------------|---------|
| `cxx-qt`, `cxx-qt-lib`, `cxx-qt-build` | Rust and Qt6 bindings |
| QTermWidget (Qt6) | Terminal widget |
| `russh`, `russh-keys`, `russh-sftp` | SSH protocol, key handling, and SFTP |
| `ssh-key` | Key parsing and generation |
| `nix` | PTY bridge to QTermWidget, and termios for serial lines |
| `tokio` | Async runtime |
| `aes-gcm`, `argon2` | Encrypted key backups |
| `serde`, `serde_json` | Config and profile storage |
