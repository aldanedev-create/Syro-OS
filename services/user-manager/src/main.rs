#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    serve("users", |arg| {
        let passwd = read_text("/etc/passwd");
        if arg == "list" {
            let mut names = String::new();
            for line in passwd.lines() {
                if let Some(name) = line.split(':').next() {
                    names.push_str(name);
                    names.push(' ');
                }
            }
            return names;
        }
        if let Some(user) = arg.strip_prefix("get:") {
            for line in passwd.lines() {
                if line.starts_with(user) && line.as_bytes().get(user.len()) == Some(&b':') {
                    return String::from(line);
                }
            }
            return String::from("noent");
        }
        String::from("users ok")
    })
}
