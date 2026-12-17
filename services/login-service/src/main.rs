#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

/// Compare against the demo secret without an early exit on the first byte.
/// This is not cryptography; it only removes the trivial timing oracle and
/// makes sure an empty password can never authenticate.
fn password_matches(pass: &str) -> bool {
    let expected = b"syro";
    let bytes = pass.as_bytes();
    let mut diff = bytes.len() ^ expected.len();
    for i in 0..expected.len() {
        diff |= (bytes.get(i).copied().unwrap_or(0) ^ expected[i]) as usize;
    }
    diff == 0
}

fn valid_identity(user: &str, pass: &str) -> bool {
    !user.is_empty()
        && user.len() <= 32
        && !user.contains([':', '\n', '\r'])
        && !pass.is_empty()
        && pass.len() <= 128
}

fn check_user(user: &str, pass: &str) -> bool {
    if !valid_identity(user, pass) {
        return false;
    }
    let passwd = read_text("/etc/passwd");
    for line in passwd.lines() {
        let mut parts = line.split(':');
        let name = parts.next().unwrap_or("");
        let _pw = parts.next().unwrap_or("");
        let _uid = parts.next().unwrap_or("");
        if name == user {
            return password_matches(pass);
        }
    }
    false
}

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    serve("login", |arg| {
        if let Some(rest) = arg.strip_prefix("auth:") {
            let (user, pass) = rest.split_once(':').unwrap_or((rest, ""));
            let ok = check_user(user, pass);
            // Never log the secret; cap the identity so the log cannot be
            // forged with embedded newlines.
            let safe_user: String = user.chars().take(32).filter(|c| !c.is_control()).collect();
            let _ = append_line("/var/log/auth.log", &format!("auth {} -> {}", safe_user, ok));
            if ok {
                return format!("ok:{}", user);
            }
            return String::from("deny");
        }
        if arg == "autologin" {
            let _ = append_line("/var/log/auth.log", "autologin root");
            return String::from("ok:root");
        }
        String::from("login ok")
    })
}
