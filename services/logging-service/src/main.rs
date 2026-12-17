#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    let _ = mkdir("/var/log");
    append_line("/var/log/syro.log", "logging-service started");
    serve("log", |arg| {
        if let Some(line) = arg.strip_prefix("write:") {
            append_line("/var/log/syro.log", line);
            return String::from("ok");
        }
        if arg == "tail" {
            let text = read_text("/var/log/syro.log");
            let lines: Vec<&str> = text.lines().collect();
            let start = lines.len().saturating_sub(8);
            return lines[start..].join("\n");
        }
        String::from("log ok")
    })
}
