//! Local echo and local line editing, after PuTTY's ldisc.
//!
//! Sits between the keyboard and the backend. With editing on, keystrokes
//! are collected into a line that can be corrected with Backspace, ^U and
//! ^W, and only sent when Return (or ^D) is pressed. With echo on, what is
//! typed is also shown in the terminal, for servers and devices that do not
//! echo themselves.

use crate::models::options::{TerminalOptions, LDISC_FORCE_OFF, LDISC_FORCE_ON};

const BS: u8 = 0x08;
const DEL: u8 = 0x7f;
const CTRL_C: u8 = 0x03;
const CTRL_D: u8 = 0x04;
const CTRL_R: u8 = 0x12;
const CTRL_U: u8 = 0x15;
const CTRL_V: u8 = 0x16;
const CTRL_W: u8 = 0x17;
const CTRL_Z: u8 = 0x1a;
const CTRL_BACKSLASH: u8 = 0x1c;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct LdiscOutput {
    /// Bytes for the backend.
    pub send: Vec<u8>,
    /// Bytes for the local terminal display.
    pub echo: Vec<u8>,
}

#[derive(Debug)]
pub struct Ldisc {
    echo_mode: u32,
    edit_mode: u32,
    auto_echo: bool,
    auto_edit: bool,
    /// The line being edited, one entry per character.
    line: Vec<Vec<u8>>,
    quote_next: bool,
}

fn is_control(c: &[u8]) -> bool {
    c.len() == 1 && (c[0] < 0x20 || c[0] == DEL)
}

/// How a character is drawn when echoed: control codes as ^X.
fn display(c: &[u8], out: &mut Vec<u8>) {
    if is_control(c) {
        out.push(b'^');
        out.push(c[0] ^ 0x40);
    } else {
        out.extend_from_slice(c);
    }
}

fn erase(c: &[u8], out: &mut Vec<u8>) {
    let width = if is_control(c) { 2 } else { 1 };
    for _ in 0..width {
        out.extend_from_slice(b"\x08 \x08");
    }
}

impl Ldisc {
    /// `auto_echo` / `auto_edit` are the backend's defaults, used while the
    /// corresponding option is Auto.
    pub fn new(term: &TerminalOptions, auto_echo: bool, auto_edit: bool) -> Self {
        Self {
            echo_mode: term.local_echo,
            edit_mode: term.local_line_editing,
            auto_echo,
            auto_edit,
            line: Vec::new(),
            quote_next: false,
        }
    }

    pub fn echoing(&self) -> bool {
        match self.echo_mode {
            LDISC_FORCE_ON => true,
            LDISC_FORCE_OFF => false,
            _ => self.auto_echo,
        }
    }

    pub fn editing(&self) -> bool {
        match self.edit_mode {
            LDISC_FORCE_ON => true,
            LDISC_FORCE_OFF => false,
            _ => self.auto_edit,
        }
    }

    /// The backend changed its mind (Telnet negotiation). If editing just
    /// turned off, the partial line is sent as it stands.
    pub fn set_auto(&mut self, echo: bool, edit: bool) -> Vec<u8> {
        self.auto_echo = echo;
        self.auto_edit = edit;
        if !self.editing() {
            self.quote_next = false;
            return self.take_line();
        }
        Vec::new()
    }

    fn take_line(&mut self) -> Vec<u8> {
        self.line.drain(..).flatten().collect()
    }

    pub fn input(&mut self, data: &[u8]) -> LdiscOutput {
        let mut out = LdiscOutput::default();
        if !self.editing() {
            out.send.extend_from_slice(data);
            if self.echoing() {
                for &b in data {
                    match b {
                        b'\r' => out.echo.extend_from_slice(b"\r\n"),
                        BS | DEL => out.echo.extend_from_slice(b"\x08 \x08"),
                        b if b < 0x20 => {}
                        b => out.echo.push(b),
                    }
                }
            }
            return out;
        }

        let text = String::from_utf8_lossy(data);
        let mut buf = [0u8; 4];
        for ch in text.chars() {
            let c = ch.encode_utf8(&mut buf).as_bytes().to_vec();
            self.edit_char(c, &mut out);
        }
        if !self.echoing() {
            out.echo.clear();
        }
        out
    }

    fn edit_char(&mut self, c: Vec<u8>, out: &mut LdiscOutput) {
        if self.quote_next {
            self.quote_next = false;
            display(&c, &mut out.echo);
            self.line.push(c);
            return;
        }
        let b = if c.len() == 1 { c[0] } else { 0xff };
        match b {
            BS | DEL => {
                if let Some(last) = self.line.pop() {
                    erase(&last, &mut out.echo);
                }
            }
            CTRL_U => {
                while let Some(last) = self.line.pop() {
                    erase(&last, &mut out.echo);
                }
            }
            CTRL_W => {
                while self.line.last().is_some_and(|c| c == b" ") {
                    erase(&self.line.pop().unwrap(), &mut out.echo);
                }
                while self.line.last().is_some_and(|c| c != b" ") {
                    erase(&self.line.pop().unwrap(), &mut out.echo);
                }
            }
            CTRL_R => {
                out.echo.extend_from_slice(b"^R\r\n");
                for c in &self.line {
                    display(c, &mut out.echo);
                }
            }
            CTRL_V => self.quote_next = true,
            b'\r' | b'\n' => {
                out.echo.extend_from_slice(b"\r\n");
                out.send.extend(self.take_line());
                out.send.push(b'\r');
            }
            CTRL_D => {
                // On an empty line ^D goes through (end of file); otherwise
                // it sends what has been typed so far, without a newline.
                if self.line.is_empty() {
                    out.send.push(CTRL_D);
                } else {
                    out.send.extend(self.take_line());
                }
            }
            CTRL_C | CTRL_Z | CTRL_BACKSLASH => {
                // Signals discard the line and go straight through.
                self.line.clear();
                display(&c, &mut out.echo);
                out.echo.extend_from_slice(b"\r\n");
                out.send.push(b);
            }
            _ => {
                display(&c, &mut out.echo);
                self.line.push(c);
            }
        }
    }
}

/// PuTTY's "Implicit CR in every LF" / "Implicit LF in every CR", applied
/// to data received from the backend.
pub fn translate_received(data: &[u8], cr_in_lf: bool, lf_in_cr: bool) -> Vec<u8> {
    if !cr_in_lf && !lf_in_cr {
        return data.to_vec();
    }
    let mut out = Vec::with_capacity(data.len() + 16);
    for &b in data {
        match b {
            b'\n' if cr_in_lf => out.extend_from_slice(b"\r\n"),
            b'\r' if lf_in_cr => out.extend_from_slice(b"\r\n"),
            b => out.push(b),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(echo: u32, edit: u32) -> TerminalOptions {
        TerminalOptions { local_echo: echo, local_line_editing: edit, ..Default::default() }
    }

    #[test]
    fn auto_off_passes_through() {
        let mut l = Ldisc::new(&term(0, 0), false, false);
        let o = l.input(b"ls\r");
        assert_eq!(o.send, b"ls\r");
        assert!(o.echo.is_empty());
    }

    #[test]
    fn echo_without_editing() {
        let mut l = Ldisc::new(&term(LDISC_FORCE_ON, LDISC_FORCE_OFF), false, false);
        let o = l.input(b"a\r");
        assert_eq!(o.send, b"a\r");
        assert_eq!(o.echo, b"a\r\n");
    }

    #[test]
    fn editing_buffers_until_return() {
        let mut l = Ldisc::new(&term(0, 0), true, true);
        let o = l.input(b"lsx");
        assert!(o.send.is_empty());
        assert_eq!(o.echo, b"lsx");
        let o = l.input(b"\x7f -l\r");
        assert_eq!(o.send, b"ls -l\r");
        assert_eq!(o.echo, b"\x08 \x08 -l\r\n");
    }

    #[test]
    fn kill_word_and_line() {
        let mut l = Ldisc::new(&term(0, 0), false, true);
        l.input(b"one two");
        l.input(&[CTRL_W]);
        assert_eq!(l.input(b"\r").send, b"one \r");
        l.input(b"junk");
        l.input(&[CTRL_U]);
        assert_eq!(l.input(b"ok\r").send, b"ok\r");
    }

    #[test]
    fn ctrl_d_and_signals() {
        let mut l = Ldisc::new(&term(0, 0), false, true);
        assert_eq!(l.input(&[CTRL_D]).send, vec![CTRL_D]);
        l.input(b"abc");
        assert_eq!(l.input(&[CTRL_D]).send, b"abc");
        l.input(b"xyz");
        assert_eq!(l.input(&[CTRL_C]).send, vec![CTRL_C]);
        assert_eq!(l.input(b"\r").send, b"\r");
    }

    #[test]
    fn utf8_backspace_removes_whole_char() {
        let mut l = Ldisc::new(&term(0, 0), false, true);
        l.input("aé".as_bytes());
        l.input(&[DEL]);
        assert_eq!(l.input(b"\r").send, b"a\r");
    }

    #[test]
    fn turning_editing_off_flushes_line() {
        let mut l = Ldisc::new(&term(0, 0), true, true);
        l.input(b"pa");
        assert_eq!(l.set_auto(false, false), b"pa");
        assert_eq!(l.input(b"x").send, b"x");
    }

    #[test]
    fn implicit_cr_lf() {
        assert_eq!(translate_received(b"a\nb", true, false), b"a\r\nb");
        assert_eq!(translate_received(b"a\rb", false, true), b"a\r\nb");
        assert_eq!(translate_received(b"a\nb", false, false), b"a\nb");
    }
}
