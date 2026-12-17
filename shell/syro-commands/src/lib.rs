//! Syro OS command interpreter.
//!
//! Shared between the serial console shell (`/bin/shell`) and the desktop
//! terminal app, so both expose the same commands and behaviour.

#![no_std]

extern crate alloc;

use alloc::collections::BTreeMap;
use syro_crt::*;
use syro_service::ping;

pub struct Shell {
    pub cwd: String,
    pub history: Vec<String>,
}

impl Shell {
    pub fn new() -> Shell {
        Shell {
            cwd: String::from("/"),
            history: Vec::new(),
        }
    }

    fn resolve(&self, path: &str) -> String {
        if path.starts_with('/') {
            String::from(path)
        } else if self.cwd == "/" {
            format!("/{}", path)
        } else {
            format!("{}/{}", self.cwd, path)
        }
    }

    /// Execute one command line, sending output lines to `out`.
    pub fn exec(&mut self, line: &str, out: &mut dyn FnMut(&str)) {
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        self.history.push(String::from(line));

        // Output redirection: `echo text > file`
        let (cmd_part, redirect) = match line.split_once('>') {
            Some((c, f)) => (c.trim(), Some(f.trim())),
            None => (line, None),
        };

        let mut words = cmd_part.split_whitespace();
        let cmd = match words.next() {
            Some(c) => c,
            None => return,
        };
        let args: Vec<&str> = words.collect();

        if let Some(path) = redirect {
            let mut buf = String::new();
            let mut collect = |s: &str| {
                buf.push_str(s);
                buf.push('\n');
            };
            self.exec_inner(cmd, &args, &mut collect);
            let full = self.resolve(path);
            if let Err(e) = write_file(&full, buf.as_bytes()) {
                out(&format!("{}: write error {}", full, e));
            }
            return;
        }
        self.exec_inner(cmd, &args, out);
    }

    fn exec_inner(&mut self, cmd: &str, args: &[&str], out: &mut dyn FnMut(&str)) {
        match cmd {
            "help" => {
                out("Syro OS shell commands:");
                out("  help              show this help");
                out("  ls [path]         list directory");
                out("  cd [path]         change directory");
                out("  pwd               print working directory");
                out("  cat <file>        print file contents");
                out("  echo <text>       print text (supports > file)");
                out("  sysinfo           neofetch-style system overview");
                out("  screenshot        save framebuffer to /disk/shot-N.ppm");
                out("  grep <pat> <file> print matching lines");
                out("  wc <file>         count lines, words and bytes");
                out("  head/tail <file>  print first/last lines (default 10)");
                out("  date              current date and time");
                out("  env               show environment");
                out("  history           command history");
                out("  which <cmd>       locate a command");
                out("  man <cmd>         brief help for a command");
                out("  mkdir <dir>       create directory");
                out("  rm <path>         remove file or empty directory");
                out("  cp <src> <dst>    copy file");
                out("  mv <src> <dst>    move/rename file");
                out("  touch <file>      create empty file");
                out("  edit <file>       line editor (end with '.' on its own line)");
                out("  ps                list processes");
                out("  free              memory usage");
                out("  uname             system information");
                out("  time              current RTC time");
                out("  ifconfig          network configuration");
                out("  services          health of system services");
                out("  ping <ip>         send ICMP echo request");
                out("  clear             clear the screen");
                out("  sleep <ms>        sleep");
                out("  kill <pid>        terminate a process");
                out("  shutdown          power off");
                out("  reboot            reboot");
                out("  smoketest         run the automated smoke test");
            }
            "ls" => {
                let path = if args.is_empty() { self.cwd.clone() } else { self.resolve(args[0]) };
                match open(&path, O_RDONLY | O_DIRECTORY) {
                    Ok(fd) => {
                        let mut entries: BTreeMap<String, bool> = BTreeMap::new();
                        let mut i = 0;
                        while let Some(d) = readdir(fd, i) {
                            let name = cstr_from_buf(&d.name).to_string();
                            entries.insert(name, d.mode == FT_DIR);
                            i += 1;
                        }
                        close(fd);
                        if entries.is_empty() {
                            out("(empty)");
                        }
                        for (name, is_dir) in entries {
                            if is_dir {
                                out(&format!("{}/", name));
                            } else {
                                out(&name);
                            }
                        }
                    }
                    Err(_) => {
                        // Maybe a regular file: show its stat.
                        match stat(&path) {
                            Ok(st) => out(&format!("{} ({} bytes)", path, st.size)),
                            Err(_) => out(&format!("ls: cannot access '{}'", path)),
                        }
                    }
                }
            }
            "cd" => {
                let target = if args.is_empty() { String::from("/") } else { self.resolve(args[0]) };
                if stat(&target).is_ok() {
                    self.cwd = target;
                } else {
                    out(&format!("cd: no such directory: {}", target));
                }
            }
            "pwd" => out(&self.cwd),
            "cat" => {
                if args.is_empty() {
                    out("cat: missing file");
                    return;
                }
                let path = self.resolve(args[0]);
                match read_file(&path) {
                    Ok(data) => {
                        let text = String::from_utf8_lossy(&data);
                        for line in text.lines() {
                            out(line);
                        }
                    }
                    Err(_) => out(&format!("cat: cannot open {}", path)),
                }
            }
            "echo" => {
                let text = args.join(" ");
                out(&text);
            }
            "mkdir" => {
                if args.is_empty() {
                    out("mkdir: missing name");
                    return;
                }
                let path = self.resolve(args[0]);
                match mkdir(&path) {
                    Ok(()) => {}
                    Err(_) => out(&format!("mkdir: cannot create {}", path)),
                }
            }
            "touch" => {
                if let Some(f) = args.first() {
                    let path = self.resolve(f);
                    let _ = write_file(&path, b"");
                }
            }
            "rm" => {
                if args.is_empty() {
                    out("rm: missing path");
                    return;
                }
                let path = self.resolve(args[0]);
                if unlink(&path).is_err() {
                    out(&format!("rm: cannot remove {}", path));
                }
            }
            "cp" => {
                if args.len() < 2 {
                    out("cp: usage: cp <src> <dst>");
                    return;
                }
                let src = self.resolve(args[0]);
                let dst = self.resolve(args[1]);
                match read_file(&src) {
                    Ok(data) => {
                        if write_file(&dst, &data).is_err() {
                            out(&format!("cp: cannot write {}", dst));
                        }
                    }
                    Err(_) => out(&format!("cp: cannot read {}", src)),
                }
            }
            "mv" => {
                if args.len() < 2 {
                    out("mv: usage: mv <src> <dst>");
                    return;
                }
                let src = self.resolve(args[0]);
                let dst = self.resolve(args[1]);
                if rename(&src, &dst).is_err() {
                    out(&format!("mv: cannot rename {} -> {}", src, dst));
                }
            }
            "edit" => {
                if args.is_empty() {
                    out("edit: usage: edit <file>");
                    return;
                }
                let path = self.resolve(args[0]);
                // Non-interactive shells cannot edit; the desktop text editor
                // is used interactively. Report the existing contents.
                match read_file(&path) {
                    Ok(data) => {
                        out(&format!("--- {} ({} bytes) ---", path, data.len()));
                        let text = String::from_utf8_lossy(&data);
                        for line in text.lines() {
                            out(line);
                        }
                    }
                    Err(_) => out(&format!("edit: new file {} (use the desktop editor)", path)),
                }
            }
            "ps" => {
                let info = sysinfo();
                out("PID  STATE  PAGES  NAME");
                let n = info.nproc as usize;
                for i in 0..n.min(info.procs.len()) {
                    let p = &info.procs[i];
                    if p.pid == 0 {
                        continue;
                    }
                    let name = cstr_from_buf(&p.name);
                    out(&format!("{:<4} {:<6} {:<6} {}", p.pid, p.state, p.mem_pages, name));
                }
            }
            "free" => {
                let info = sysinfo();
                out(&format!(
                    "total {} KiB, free {} KiB, uptime {} ms",
                    info.total_pages * 4,
                    info.free_pages * 4,
                    info.uptime_ms
                ));
            }
            "uname" => {
                out("Syro OS 0.1.0 x86_64 (UEFI, SyroFS, SyroNet)");
            }
            "time" => {
                let t = rtc_now();
                out(&format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                    t.year, t.month, t.day, t.hour, t.min, t.sec
                ));
            }
            "ifconfig" => {
                let c = net_info();
                out(&format!("ip      {}", format_ip(c.ip)));
                out(&format!("mask    {}", format_ip(c.mask)));
                out(&format!("gateway {}", format_ip(c.gw)));
                out(&format!("dns     {}", format_ip(c.dns)));
                let mac: Vec<String> = c.mac.iter().map(|b| format!("{:02x}", b)).collect();
                out(&format!("mac     {}", mac.join(":")));
                out(&format!("up={} link={}", c.up, c.link));
            }
            "services" => {
                for svc in [
                    "log", "storage", "perm", "users", "session", "login", "net",
                    "notify", "pkg", "audio", "update", "i18n",
                ] {
                    let ok = ping(svc);
                    out(&format!("{:<10} {}", svc, if ok { "healthy" } else { "DOWN" }));
                }
            }
            "ping" => {
                if args.is_empty() {
                    out("ping: usage: ping <ip>");
                    return;
                }
                match parse_ip(args[0]) {
                    Some(ip) => {
                        let fd = match socket(SOCK_RAW) {
                            Ok(f) => f,
                            Err(e) => {
                                out(&format!("ping: socket error {}", e));
                                return;
                            }
                        };
                        let mut payload = [0u8; 32];
                        for (i, b) in payload.iter_mut().enumerate() {
                            *b = i as u8;
                        }
                        match sendto(fd, &payload, ip, 0) {
                            Ok(_) => {
                                // Wait up to 1s for an echo reply.
                                let deadline = uptime_ms() + 1000;
                                let mut got = false;
                                let mut buf = [0u8; 128];
                                while uptime_ms() < deadline {
                                    if let Ok((n, from, _)) = recvfrom(fd, &mut buf, true) {
                                        if n > 0 {
                                            out(&format!(
                                                "64 bytes from {}: icmp_seq=0 time<1ms",
                                                format_ip(from)
                                            ));
                                            got = true;
                                            break;
                                        }
                                    }
                                    sleep_ms(10);
                                }
                                if !got {
                                    out(&format!("no reply from {}", format_ip(ip)));
                                }
                            }
                            Err(e) => out(&format!("ping: send error {}", e)),
                        }
                        close(fd);
                    }
                    None => out(&format!("ping: invalid address '{}'", args[0])),
                }
            }
            "sysinfo" | "neofetch" => self.cmd_sysinfo(out),
            "screenshot" => self.cmd_screenshot(out),
            "grep" => {
                if args.len() < 2 {
                    out("grep: usage: grep <pattern> <file>");
                    return;
                }
                let path = self.resolve(args[1]);
                match read_file(&path) {
                    Ok(data) => {
                        let text = String::from_utf8_lossy(&data);
                        for line in text.lines() {
                            if line.contains(args[0]) {
                                out(line);
                            }
                        }
                    }
                    Err(_) => out(&format!("grep: cannot open {}", path)),
                }
            }
            "wc" => {
                if args.is_empty() {
                    out("wc: usage: wc <file>");
                    return;
                }
                let path = self.resolve(args[0]);
                match read_file(&path) {
                    Ok(data) => {
                        let text = String::from_utf8_lossy(&data);
                        let lines = text.lines().count();
                        let words = text.split_whitespace().count();
                        out(&format!("{} {} {} {}", lines, words, data.len(), path));
                    }
                    Err(_) => out(&format!("wc: cannot open {}", path)),
                }
            }
            "head" | "tail" => {
                if args.is_empty() {
                    out(&format!("{}: usage: {} <file> [lines]", cmd, cmd));
                    return;
                }
                let n: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
                let path = self.resolve(args[0]);
                match read_file(&path) {
                    Ok(data) => {
                        let text = String::from_utf8_lossy(&data);
                        let lines: Vec<&str> = text.lines().collect();
                        if cmd == "head" {
                            for line in lines.iter().take(n) {
                                out(line);
                            }
                        } else {
                            let start = lines.len().saturating_sub(n);
                            for line in lines.iter().skip(start) {
                                out(line);
                            }
                        }
                    }
                    Err(_) => out(&format!("{}: cannot open {}", cmd, path)),
                }
            }
            "date" => {
                let t = rtc_now();
                let days = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
                let wday = days.get((t.wday as usize) % 7).copied().unwrap_or("???");
                out(&format!(
                    "{} {:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
                    wday, t.year, t.month, t.day, t.hour, t.min, t.sec
                ));
            }
            "env" => {
                out("USER=root");
                out("HOME=/home/root");
                out("SHELL=/bin/shell");
                out("PATH=/bin:/usr/bin:/system/bin");
                out("TERM=syro-256color");
                out("OS=SyroOS");
                out("ARCH=x86_64");
            }
            "history" => {
                for (i, h) in self.history.iter().enumerate() {
                    out(&format!("{:>4}  {}", i + 1, h));
                }
            }
            "which" => {
                if args.is_empty() {
                    out("which: usage: which <cmd>");
                    return;
                }
                let known = [
                    "help", "ls", "cd", "pwd", "cat", "echo", "sysinfo", "neofetch", "screenshot",
                    "grep", "wc", "head", "tail", "date", "env", "history", "which",
                    "man", "mkdir", "touch", "rm", "cp", "mv", "edit", "ps", "free",
                    "uname", "time", "ifconfig", "services", "ping", "clear", "sleep",
                    "kill", "shutdown", "reboot", "smoketest",
                ];
                if known.contains(&args[0]) {
                    out(&format!("/bin/{}", args[0]));
                } else {
                    out(&format!("which: {} not found", args[0]));
                }
            }
            "man" => {
                let topic = args.first().copied().unwrap_or("help");
                match topic {
                    "sysinfo" | "neofetch" => out("sysinfo - display a system overview with the Syro logo"),
                    "screenshot" => out("screenshot - save the framebuffer as /disk/shot-N.ppm"),
                    "grep" => out("grep PATTERN FILE - print lines matching a pattern"),
                    "wc" => out("wc FILE - print newline, word and byte counts"),
                    "head" => out("head FILE [N] - print the first N lines (default 10)"),
                    "tail" => out("tail FILE [N] - print the last N lines (default 10)"),
                    "ping" => out("ping IP - send an ICMP echo request and wait for a reply"),
                    "smoketest" => out("smoketest - verify services, disk I/O and networking"),
                    "edit" => out("edit FILE - inspect a file (the desktop editor is interactive)"),
                    _ => out("man: no manual entry; try 'help' for the command list"),
                }
            }
            "true" => {}
            "false" => {}
            "clear" => out("\x1b[2J"),
            "sleep" => {
                let ms: u64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(100);
                sleep_ms(ms);
            }
            "kill" => {
                if let Some(pid) = args.first().and_then(|s| s.parse::<i32>().ok()) {
                    match kill(pid) {
                        Ok(()) => out(&format!("killed {}", pid)),
                        Err(e) => out(&format!("kill: error {}", e)),
                    }
                }
            }
            "shutdown" => {
                out("shutting down...");
                sleep_ms(50);
                shutdown();
            }
            "reboot" => {
                out("rebooting...");
                sleep_ms(50);
                reboot();
            }
            "smoketest" => {
                self.smoke(out);
            }
            other => out(&format!("unknown command: {} (try 'help')", other)),
        }
    }

    /// Capture the mapped framebuffer as a binary PPM on the persistent disk.
    fn cmd_screenshot(&mut self, out: &mut dyn FnMut(&str)) {
        let fb = fb_info();
        if fb.width == 0 || fb.height == 0 {
            out("screenshot: no framebuffer available");
            return;
        }
        let ptr = fb_map();
        if ptr.is_null() {
            out("screenshot: cannot map framebuffer");
            return;
        }
        let mut path = String::new();
        for i in 0..100 {
            let candidate = format!("/disk/shot-{}.ppm", i);
            if stat(&candidate).is_err() {
                path = candidate;
                break;
            }
        }
        if path.is_empty() {
            out("screenshot: no free shot index (0-99 used)");
            return;
        }
        // SyroFS stores at most 8 extents of 8 blocks (256 KiB) per file, so
        // save a 320x200 preview (192 KiB) rather than a full-resolution PPM.
        let (tw, th) = (320usize, 200usize);
        let len = (fb.width as usize).saturating_mul(fb.height as usize);
        let pixels = unsafe { core::slice::from_raw_parts(ptr as *const u32, len) };
        let mut ppm: Vec<u8> = Vec::with_capacity(tw * th * 3 + 32);
        for b in format!("P6\n{} {}\n255\n", tw, th).bytes() {
            ppm.push(b);
        }
        for y in 0..th {
            let sy = y * fb.height as usize / th;
            for x in 0..tw {
                let sx = x * fb.width as usize / tw;
                let c = pixels[sy * fb.width as usize + sx];
                ppm.push(((c >> 16) & 0xff) as u8);
                ppm.push(((c >> 8) & 0xff) as u8);
                ppm.push((c & 0xff) as u8);
            }
        }
        if let Err(e) = write_file(&path, &ppm) {
            out(&format!("screenshot: write failed ({})", e));
            return;
        }
        out(&format!("screenshot saved: {} ({}x{}, source {}x{})",
            path, tw, th, fb.width, fb.height));
    }

    /// Neofetch-style overview assembled from real kernel/service data.
    fn cmd_sysinfo(&mut self, out: &mut dyn FnMut(&str)) {
        let info = sysinfo();
        let net = net_info();
        let fb = fb_info();

        let total_kib = info.total_pages * 4;
        let free_kib = info.free_pages * 4;
        let used_kib = total_kib.saturating_sub(free_kib);
        let mem_pct = if total_kib > 0 { used_kib * 100 / total_kib } else { 0 };
        let up_s = info.uptime_ms / 1000;
        let uptime = format!("{}m {}s", up_s / 60, up_s % 60);

        let mut healthy = 0usize;
        for svc in ["log", "storage", "perm", "users", "session", "login", "net",
                    "notify", "pkg", "audio", "update", "i18n"] {
            if ping(svc) {
                healthy += 1;
            }
        }

        let fields: [(&str, String); 12] = [
            ("User", String::from("root@syro")),
            ("OS", String::from("Syro OS 0.1.0 x86_64")),
            ("Host", String::from("QEMU q35 (UEFI)")),
            ("Kernel", String::from("Syro hybrid kernel")),
            ("Uptime", uptime),
            ("Shell", String::from("syrosh")),
            ("Resolution", format!("{}x{}x{}", fb.width, fb.height, fb.bpp)),
            ("CPU", String::from("x86_64 (qemu64, 2 cores)")),
            ("Memory", format!("{} KiB / {} KiB ({}%)", used_kib, total_kib, mem_pct)),
            ("Processes", format!("{} running", info.nproc)),
            ("Network", format_ip(net.ip)),
            ("Services", format!("{}/12 healthy", healthy)),
        ];

        let logo = [
            "   __________    ",
            "  /          \\   ",
            " |   SYRO OS   |  ",
            " |   v0.1.0    |  ",
            "  \\__________/   ",
        ];
        let rows = 2 + fields.len();
        out("");
        for i in 0..rows {
            let left = logo.get(i).copied().unwrap_or("                ");
            let right = if i == 0 {
                String::from("\x1b[1;36mroot@syro\x1b[0m")
            } else if i == 1 {
                String::from("\x1b[90m--------------\x1b[0m")
            } else if let Some((k, v)) = fields.get(i - 2) {
                format!("\x1b[1;34m{}\x1b[0m: {}", k, v)
            } else {
                String::new()
            };
            out(&format!("{}{}", left, right));
        }
        out("");
        out("  \x1b[40m  \x1b[41m  \x1b[42m  \x1b[43m  \x1b[44m  \x1b[45m  \x1b[46m  \x1b[47m  \x1b[0m");
        out("");
    }

    /// Automated smoke test: services healthy, disk persistence, network.
    fn smoke(&mut self, out: &mut dyn FnMut(&str)) {
        let mut ok = true;
        for svc in ["log", "storage", "perm", "users", "session", "login", "net", "notify", "pkg", "audio", "update", "i18n"] {
            if !ping(svc) {
                out(&format!("FAIL service {}", svc));
                ok = false;
            }
        }
        if ok {
            out("PASS services healthy (12/12)");
        }
        let path = "/disk/smoke.txt";
        let content = b"syro-smoke-ok";
        if write_file(path, content).is_ok() {
            match read_file(path) {
                Ok(data) if data == content => out("PASS disk write/read"),
                Ok(_) => {
                    out("FAIL disk content mismatch");
                    ok = false;
                }
                Err(e) => {
                    out(&format!("FAIL disk read {}", e));
                    ok = false;
                }
            }
        } else {
            out("FAIL disk write");
            ok = false;
        }
        // Network: ICMP echo to the QEMU user-net gateway.
        let fd = socket(SOCK_RAW);
        match fd {
            Ok(fd) => {
                let ip = [10, 0, 2, 2];
                let _ = sendto(fd, b"syro-ping", ip, 0);
                let deadline = uptime_ms() + 1500;
                let mut buf = [0u8; 128];
                let mut got = false;
                while uptime_ms() < deadline {
                    if let Ok((n, _, _)) = recvfrom(fd, &mut buf, true) {
                        if n > 0 {
                            got = true;
                            break;
                        }
                    }
                    sleep_ms(10);
                }
                close(fd);
                if got {
                    out("PASS ping 10.0.2.2");
                } else {
                    out("FAIL ping 10.0.2.2");
                    ok = false;
                }
            }
            Err(e) => {
                out(&format!("FAIL socket {}", e));
                ok = false;
            }
        }
        if ok {
            out("SMOKE_OK");
        } else {
            out("SMOKE_FAIL");
        }
    }
}
