//! Shared helpers for Syro OS system services.
//!
//! Every service owns a named IPC port, answers health pings and performs one
//! concrete job (logging, storage accounting, authentication, ...). No service
//! is a mock: each one reads or writes real kernel state/files.

#![no_std]

extern crate alloc;

use syro_crt::*;

pub use syro_crt::*;

/// Entry point for a service: register `name`, print a ready line, then serve.
///
/// Protocol (UTF-8 text messages, max 512 bytes):
///   "ping:<reply-port>"  -> sends "pong:<name>" to reply port
///   anything else        -> passed to `handler`, its return value is sent
///                           back to `<reply-port>` if the message was
///                           prefixed with "call:<reply-port>:<arg>".
pub fn serve<F>(name: &str, handler: F) -> !
where
    F: Fn(&str) -> String,
{
    let port = port_create(name);
    println!("[{}] ready (port {})", name, port);
    let mut buf = [0u8; 512];
    loop {
        let n = match msg_recv(port, &mut buf) {
            Ok(n) => n,
            Err(_) => {
                sleep_ms(20);
                continue;
            }
        };
        let msg = match core::str::from_utf8(&buf[..n]) {
            Ok(s) => s,
            Err(_) => continue,
        };
        if let Some(reply) = msg.strip_prefix("ping:") {
            if let Some(p) = port_lookup(reply) {
                let out = format!("pong:{}", name);
                let _ = msg_send(p, out.as_bytes());
            }
        } else if let Some(rest) = msg.strip_prefix("call:") {
            if let Some((reply, arg)) = rest.split_once(':') {
                let reply = reply.to_string();
                let resp = handler(arg);
                if let Some(p) = port_lookup(&reply) {
                    let _ = msg_send(p, resp.as_bytes());
                }
            }
        } else {
            let _ = handler(msg);
        }
    }
}

/// Ask a service a question and wait for its reply on a private reply port.
pub fn call(service: &str, arg: &str) -> Option<String> {
    let port = port_lookup(service)?;
    let reply_name = format!("reply.{}", getpid());
    let reply = port_create(&reply_name);
    let msg = format!("call:{}:{}", reply_name, arg);
    msg_send(port, msg.as_bytes()).ok()?;
    let mut buf = [0u8; 512];
    let deadline = uptime_ms() + 1500;
    loop {
        if let Ok(n) = msg_recv(reply, &mut buf) {
            if n > 0 {
                return Some(String::from_utf8_lossy(&buf[..n]).to_string());
            }
        }
        if uptime_ms() > deadline {
            return None;
        }
        sleep_ms(5);
    }
}

/// Send a health ping to `service` and wait for its "pong:<service>" answer.
pub fn ping(service: &str) -> bool {
    let port = match port_lookup(service) {
        Some(p) => p,
        None => return false,
    };
    let reply_name = format!("pingreply.{}", getpid());
    let reply = port_create(&reply_name);
    let msg = format!("ping:{}", reply_name);
    if msg_send(port, msg.as_bytes()).is_err() {
        return false;
    }
    let mut buf = [0u8; 64];
    let deadline = uptime_ms() + 1000;
    loop {
        if let Ok(n) = msg_recv(reply, &mut buf) {
            if n > 0 {
                return core::str::from_utf8(&buf[..n]).map(|s| s.starts_with("pong:")).unwrap_or(false);
            }
        }
        if uptime_ms() > deadline {
            return false;
        }
        sleep_ms(5);
    }
}

/// Read a whole file as UTF-8, or return an empty string.
pub fn read_text(path: &str) -> String {
    match read_file(path) {
        Ok(data) => String::from_utf8_lossy(&data).to_string(),
        Err(_) => String::new(),
    }
}

/// Append a line to a file (creates it if needed).
pub fn append_line(path: &str, line: &str) {
    if line.len() > 512 || line.contains('\n') {
        return;
    }
    let mut data = read_file(path).unwrap_or_default();
    // Rotate once the log reaches 64 KiB so a long-lived session cannot grow
    // it without bound.
    if data.len() > 64 * 1024 {
        let keep = data.len() - 32 * 1024;
        let split = data[keep..]
            .iter()
            .position(|&b| b == b'\n')
            .map(|i| keep + i + 1)
            .unwrap_or(keep);
        data.drain(..split);
    }
    data.extend_from_slice(line.as_bytes());
    data.push(b'\n');
    let _ = write_file(path, &data);
}
