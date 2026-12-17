#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    // QEMU user-mode networking defaults.
    let _ = net_config([10, 0, 2, 15], [255, 255, 255, 0], [10, 0, 2, 2], [10, 0, 2, 3]);
    let cfg = net_info();
    println!("[network-service] ip={} gw={}", format_ip(cfg.ip), format_ip(cfg.gw));
    serve("net", |arg| {
        let cfg = net_info();
        if arg == "info" || arg == "" {
            return format!(
                "ip={} mask={} gw={} dns={} up={} link={}",
                format_ip(cfg.ip),
                format_ip(cfg.mask),
                format_ip(cfg.gw),
                format_ip(cfg.dns),
                cfg.up,
                cfg.link
            );
        }
        if let Some(host) = arg.strip_prefix("ping:") {
            // Resolve dotted-quad only (DNS not implemented yet).
            if let Some(ip) = parse_ip(host) {
                let fd = match socket(SOCK_DGRAM) {
                    Ok(f) => f,
                    Err(e) => return format!("err:{}", e),
                };
                let _ = sendto(fd, b"syro-ping", ip, 7);
                close(fd);
                return format!("sent:{}", host);
            }
            return String::from("err:resolve");
        }
        String::from("net ok")
    })
}
