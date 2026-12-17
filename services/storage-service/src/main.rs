#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    let _ = mkdir("/var");
    serve("storage", |arg| {
        if arg == "info" || arg == "" {
            let info = sysinfo();
            let mut out = format!(
                "root=ramfs disk=/disk mounted={} pages_total={} pages_free={}",
                stat("/disk").is_ok(),
                info.total_pages,
                info.free_pages
            );
            if let Ok(d) = stat("/disk") {
                out.push_str(&format!(" disk_size={}", d.size));
            }
            return out;
        }
        if let Some(p) = arg.strip_prefix("ls:") {
            let mut out = String::new();
            if let Ok(fd) = open(p, O_RDONLY | O_DIRECTORY) {
                let mut i = 0;
                while let Some(d) = readdir(fd, i) {
                    let name = cstr_from_buf(&d.name);
                    out.push_str(name);
                    out.push(' ');
                    i += 1;
                }
                close(fd);
            }
            return out;
        }
        String::from("storage ok")
    })
}
