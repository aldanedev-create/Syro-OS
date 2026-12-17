#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

use core::cell::UnsafeCell;

const MAX_SESSIONS: usize = 4;
const NAME_LEN: usize = 32;

struct Sessions(UnsafeCell<[[u8; NAME_LEN]; MAX_SESSIONS]>);
unsafe impl Sync for Sessions {}
static SESSIONS: Sessions = Sessions(UnsafeCell::new([[0; NAME_LEN]; MAX_SESSIONS]));

fn name_len(slot: &[u8; NAME_LEN]) -> usize {
    slot.iter().position(|&b| b == 0).unwrap_or(NAME_LEN)
}

/// Keep session names ASCII and printable. Truncating a multi-byte character
/// at the buffer edge and then handing those bytes to `from_utf8_unchecked`
/// would be undefined behaviour, so sanitise before storing.
fn sanitize(user: &str) -> String {
    user.bytes()
        .take(NAME_LEN - 1)
        .filter(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'.' || *b == b'-')
        .map(char::from)
        .collect()
}

fn slot_str(slot: &[u8]) -> &str {
    core::str::from_utf8(slot).unwrap_or("?")
}

fn find(slots: &[[u8; NAME_LEN]; MAX_SESSIONS], user: &[u8]) -> Option<usize> {
    slots.iter().position(|slot| {
        let n = name_len(slot);
        n == user.len() && &slot[..n] == user
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    serve("session", |arg| {
        unsafe {
            let slots = &mut *SESSIONS.0.get();
            if let Some(user) = arg.strip_prefix("start:") {
                let clean = sanitize(user);
                if clean.is_empty() {
                    return String::from("invalid session name");
                }
                let bytes = clean.as_bytes();
                let n = bytes.len().min(NAME_LEN - 1);
                if let Some(i) = find(slots, &bytes[..n]) {
                    let active = slots[i];
                    slots[i] = active;
                    return format!("session active for {}", clean);
                }
                let free = slots.iter().position(|s| name_len(s) == 0);
                if let Some(i) = free {
                    slots[i][..n].copy_from_slice(&bytes[..n]);
                    slots[i][n] = 0;
                    return format!("session started for {}", clean);
                }
                return String::from("session table full");
            }
            if arg == "stop" {
                for slot in slots.iter_mut() {
                    *slot = [0; NAME_LEN];
                }
                return String::from("session stopped");
            }
            if arg == "who" {
                for slot in slots.iter().rev() {
                    let n = name_len(slot);
                    if n > 0 {
                        return String::from(slot_str(&slot[..n]));
                    }
                }
                return String::from("none");
            }
            if arg == "list" {
                let mut out = String::new();
                for slot in slots.iter() {
                    let n = name_len(slot);
                    if n > 0 {
                        out.push_str(slot_str(&slot[..n]));
                        out.push(' ');
                    }
                }
                return if out.is_empty() { String::from("none") } else { out };
            }
        }
        String::from("session ok")
    })
}
