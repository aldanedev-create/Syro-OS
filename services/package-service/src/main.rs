#![no_std]
#![no_main]

use syro_crt::*;
use syro_service::*;

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(_argc: usize, _argv: *const *const u8) -> i32 {
    let _ = mkdir("/packages");
    serve("pkg", |arg| {
        if arg == "list" {
            let mut out = String::new();
            if let Ok(fd) = open("/packages", O_RDONLY | O_DIRECTORY) {
                let mut i = 0;
                while let Some(d) = readdir(fd, i) {
                    out.push_str(cstr_from_buf(&d.name));
                    out.push(' ');
                    i += 1;
                }
                close(fd);
            }
            return out;
        }
        if let Some(name) = arg.strip_prefix("install:") {
            if name.is_empty() || name.contains('/') {
                return String::from("err:name");
            }
            let path = format!("/packages/{}.installed", name);
            let manifest = format!("name={}\nversion=0.1.0\n", name);
            if write_file(&path, manifest.as_bytes()).is_ok() {
                return format!("installed:{}", name);
            }
            return String::from("err:write");
        }
        String::from("pkg ok")
    })
}
