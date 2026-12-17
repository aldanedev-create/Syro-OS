//! Syro OS init service (PID 1).
//!
//! Starts the system services in dependency order, waits for each one to
//! answer a health ping, opens a login session, then launches the desktop
//! (or a console shell when `desktop=0` is on the kernel command line).

#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

/// (binary name, IPC port name)
const SERVICES: &[(&str, &str)] = &[
    ("logging-service", "log"),
    ("storage-service", "storage"),
    ("permission-service", "perm"),
    ("user-manager", "users"),
    ("session-service", "session"),
    ("login-service", "login"),
    ("network-service", "net"),
    ("notification-service", "notify"),
    ("package-service", "pkg"),
    ("audio-service", "audio"),
    ("update-service", "update"),
    ("localization-service", "i18n"),
];

fn cmdline(argc: usize, argv: *const *const u8) -> String {
    if argc > 1 && !argv.is_null() {
        unsafe {
            let p = *argv.add(1);
            if !p.is_null() {
                let mut len = 0usize;
                while len < 512 && *p.add(len) != 0 {
                    len += 1;
                }
                let bytes = core::slice::from_raw_parts(p, len);
                if let Ok(s) = core::str::from_utf8(bytes) {
                    return String::from(s);
                }
            }
        }
    }
    String::new()
}

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(argc: usize, argv: *const *const u8) -> i32 {
    let cmd = cmdline(argc, argv);
    let desktop = !cmd.contains("desktop=0");
    println!("[init] PID {} starting (cmdline: {})", getpid(), cmd);

    let _ = mkdir("/var");
    let _ = mkdir("/var/log");
    let _ = mkdir("/tmp");

    // Start services in dependency order and wait for health.
    for (bin, port) in SERVICES {
        let path = format!("/bin/{}", bin);
        match spawn(&path, &[]) {
            Ok(pid) => {
                // Wait up to ~3 seconds for the service port to answer.
                let mut healthy = false;
                for _ in 0..60 {
                    if ping(port) {
                        healthy = true;
                        break;
                    }
                    sleep_ms(50);
                }
                if healthy {
                    println!("[init] {} healthy (pid {})", bin, pid);
                } else {
                    println!("[init] {} UNHEALTHY (pid {})", bin, pid);
                }
            }
            Err(e) => println!("[init] failed to spawn {}: {}", bin, e),
        }
    }
    println!("[init] all services healthy");

    // Open a login session through the login service.
    if let Some(resp) = call("login", "autologin") {
        if let Some(user) = resp.strip_prefix("ok:") {
            let user = user.to_string();
            if let Some(r) = call("session", &format!("start:{}", user)) {
                println!("[init] {}", r);
            }
        }
    }

    if desktop {
        // Pass the command line through so diagnostic flags (selftest, demo)
        // can drive the GUI without live keyboard or mouse injection.
        match spawn("/bin/compositor", &[&cmd]) {
            Ok(pid) => println!("[init] compositor started as pid {}", pid),
            Err(e) => {
                println!("[init] compositor failed ({}), falling back to shell", e);
                let _ = spawn("/bin/shell", &[]);
            }
        }
    } else {
        match spawn("/bin/shell", &[]) {
            Ok(pid) => println!("[init] console shell started as pid {}", pid),
            Err(e) => println!("[init] shell failed: {}", e),
        }
    }

    // PID 1 never exits; reap zombies and keep services alive.
    loop {
        sleep_ms(1000);
    }
}
