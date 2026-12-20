// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! i8042 PS/2 controller Scancode Set 1 translator.
//!
//! IRQ1 pushes raw scancodes into a ring buffer (`klastos_arch_x86_64::interrupts`);
//! [`KeyboardTranslator::translate`] converts them into the same byte stream a serial
//! terminal produces, so `ShellActor`/`CompositorActor` work unchanged:
//! - printable keys -> ASCII (Shift/CapsLock applied)
//! - `Ctrl+<letter>` -> control byte (`letter & 0x1F`)
//! - `Alt+<key>` -> `ESC <key>` (the `klastwm-core` chord decoder reads `ESC`-prefixed chords)
//! - `Ctrl+Alt+Del` -> `ESC [ 3 ; 7 ~`
//! - arrows / Home / End / PgUp / PgDn / Del -> ANSI CSI sequences
//! - Enter -> `\r`, Backspace -> `0x08`, Tab -> `0x09`, Esc -> `0x1B`

/// Maximum bytes emitted for a single scancode (CSI sequences).
pub const MAX_SCANCODE_BYTES: usize = 6;

/// Stateful Scancode Set 1 -> terminal byte-stream translator.
pub struct KeyboardTranslator {
    shift: bool,
    ctrl: bool,
    alt: bool,
    caps: bool,
    e0: bool,
}

impl KeyboardTranslator {
    /// Creates a fresh translator with all modifiers released.
    pub const fn new() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: false,
            caps: false,
            e0: false,
        }
    }

    /// Translates one raw scancode into 0..=6 output bytes.
    pub fn translate(&mut self, sc: u8) -> ([u8; MAX_SCANCODE_BYTES], usize) {
        let mut out = [0u8; MAX_SCANCODE_BYTES];
        let mut n = 0usize;

        if sc == 0xE0 {
            self.e0 = true;
            return (out, 0);
        }

        let extended = self.e0;
        self.e0 = false;

        let code = sc & 0x7F;
        let pressed = sc & 0x80 == 0;

        // Ignore PS/2 fake-shift prefixes (`E0 2A` / `E0 AA` / `E0 36` / `E0 B6`) emitted
        // around PrintScreen/navigation keys so they don't corrupt real Shift state.
        if extended && (code == 0x2A || code == 0x36) {
            return (out, 0);
        }

        // Modifier tracking (works for both plain and E0-prefixed Right Ctrl / Right Alt).
        match code {
            0x2A | 0x36 => {
                self.shift = pressed;
                return (out, 0);
            }
            0x1D => {
                self.ctrl = pressed;
                return (out, 0);
            }
            0x38 => {
                self.alt = pressed;
                return (out, 0);
            }
            0x3A if pressed => {
                self.caps = !self.caps;
                return (out, 0);
            }
            _ => {}
        }

        if !pressed {
            return (out, 0);
        }

        // Ctrl+Alt+Del -> the 6-byte CSI chord `ESC [ 3 ; 7 ~` the WM decoder expects.
        if extended && code == 0x53 && self.ctrl && self.alt {
            out.copy_from_slice(b"\x1b[3;7~");
            return (out, 6);
        }

        // Extended (arrow/navigation/numpad) keys -> ANSI CSI sequences or ASCII equivalents.
        if extended {
            let seq: &[u8] = match code {
                0x1C => b"\r",      // Numpad Enter
                0x35 => b"/",       // Numpad /
                0x48 => b"\x1b[A",  // Up
                0x50 => b"\x1b[B",  // Down
                0x4B => b"\x1b[D",  // Left
                0x4D => b"\x1b[C",  // Right
                0x47 => b"\x1b[H",  // Home
                0x4F => b"\x1b[F",  // End
                0x49 => b"\x1b[5~", // PgUp
                0x51 => b"\x1b[6~", // PgDn
                0x53 => b"\x1b[3~", // Del
                _ => return (out, 0),
            };
            let len = seq.len().min(MAX_SCANCODE_BYTES);
            out[..len].copy_from_slice(&seq[..len]);
            return (out, len);
        }

        // Plain US QWERTY Scancode Set 1 keys.
        let (normal, shifted) = match code {
            0x01 => (0x1Bu8, 0x1B),                        // Esc
            0x02..=0x0D => KEY_ROW1[code as usize - 0x02], // 1..0, -, =
            0x0E => (0x08, 0x08),                          // Backspace
            0x0F => (0x09, 0x09),                          // Tab
            0x10..=0x1B => KEY_ROW2[code as usize - 0x10], // q..p, [, ]
            0x1C => (b'\r', b'\r'),                        // Enter
            0x1E..=0x28 => KEY_ROW3[code as usize - 0x1E], // a..l, ;, '
            0x29 => (b'`', b'~'),                          // ` / ~
            0x2B => (b'\\', b'|'),                         // \ / |
            0x2C..=0x35 => KEY_ROW4[code as usize - 0x2C], // z..m, ,, ., /
            0x37 => (b'*', b'*'),                          // Numpad *
            0x39 => (b' ', b' '),                          // Space
            _ => return (out, 0),
        };

        let mut byte = if self.shift { shifted } else { normal };
        // CapsLock affects letters only.
        if self.caps && byte.is_ascii_alphabetic() {
            byte = if self.shift {
                byte.to_ascii_lowercase()
            } else {
                byte.to_ascii_uppercase()
            };
        }

        if self.ctrl {
            if byte.is_ascii_alphabetic() {
                byte &= 0x1F;
            } else if byte == b' ' || byte == b'@' {
                byte = 0x00; // Ctrl+Space -> NUL (inline AI completion in KlastEdit)
            } else if (b'['..=b'_').contains(&byte) {
                byte &= 0x1F;
            }
        }

        if self.alt {
            out[n] = 0x1B;
            n += 1;
        }
        out[n] = byte;
        n += 1;
        (out, n)
    }
}

impl Default for KeyboardTranslator {
    fn default() -> Self {
        Self::new()
    }
}

// Scancode Set 1 base rows: digits row and letter/punctuation rows as (normal, shifted) pairs.
const KEY_ROW1: [(u8, u8); 12] = [
    (b'1', b'!'), (b'2', b'@'), (b'3', b'#'), (b'4', b'$'), (b'5', b'%'), (b'6', b'^'),
    (b'7', b'&'), (b'8', b'*'), (b'9', b'('), (b'0', b')'), (b'-', b'_'), (b'=', b'+'),
];
const KEY_ROW2: [(u8, u8); 12] = [
    (b'q', b'Q'), (b'w', b'W'), (b'e', b'E'), (b'r', b'R'), (b't', b'T'), (b'y', b'Y'),
    (b'u', b'U'), (b'i', b'I'), (b'o', b'O'), (b'p', b'P'), (b'[', b'{'), (b']', b'}'),
];
const KEY_ROW3: [(u8, u8); 11] = [
    (b'a', b'A'), (b's', b'S'), (b'd', b'D'), (b'f', b'F'), (b'g', b'G'), (b'h', b'H'),
    (b'j', b'J'), (b'k', b'K'), (b'l', b'L'), (b';', b':'), (b'\'', b'"'),
];
const KEY_ROW4: [(u8, u8); 10] = [
    (b'z', b'Z'), (b'x', b'X'), (b'c', b'C'), (b'v', b'V'), (b'b', b'B'), (b'n', b'N'),
    (b'm', b'M'), (b',', b'<'), (b'.', b'>'), (b'/', b'?'),
];
