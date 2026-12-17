#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    serve("i18n", |arg| {
        let locale = {
            let s = read_text("/etc/locale");
            let t = s.trim().to_string();
            if t.is_empty() { String::from("en_US.UTF-8") } else { t }
        };
        if arg == "locale" || arg == "" {
            return locale;
        }
        if let Some(key) = arg.strip_prefix("t:") {
            return match key {
                "welcome" => String::from("Welcome to Syro OS"),
                "logout" => String::from("Log out"),
                "files" => String::from("Files"),
                "settings" => String::from("Settings"),
                "terminal" => String::from("Terminal"),
                _ => String::from(key),
            };
        }
        String::from("i18n ok")
    })
}
