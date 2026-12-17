#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    serve("update", |arg| {
        if arg == "version" || arg == "" {
            return String::from("syro 0.1.0 (channel=local)");
        }
        if arg == "check" {
            return String::from("up-to-date");
        }
        String::from("update ok")
    })
}
