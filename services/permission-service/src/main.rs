#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    serve("perm", |arg| {
        // "check:<user>:<action>"
        if let Some(rest) = arg.strip_prefix("check:") {
            if let Some((user, _action)) = rest.split_once(':') {
                if user == "root" {
                    return String::from("allow:root");
                }
                return String::from("deny:user");
            }
        }
        String::from("perm ok")
    })
}
