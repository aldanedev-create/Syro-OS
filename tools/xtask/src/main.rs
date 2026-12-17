//! Syro OS build system (xtask): build, image, run, test.
//!
//! Dependency-free so it always builds with the pinned toolchain.

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const KERNEL_TARGET: &str = "x86_64-unknown-uefi";
const USER_TARGET: &str = "x86_64-unknown-none";

/// User-space binaries packed into the initrd, in dependency order.
const USER_BINS: &[(&str, &str)] = &[
    ("syro-crt", "lib"),
    ("syro-gui", "lib"),
    ("syro-service", "lib"),
    ("syro-commands", "shell"),
    ("init-service", "init-service"),
    ("logging-service", "logging-service"),
    ("storage-service", "storage-service"),
    ("permission-service", "permission-service"),
    ("user-manager", "user-manager"),
    ("session-service", "session-service"),
    ("login-service", "login-service"),
    ("network-service", "network-service"),
    ("notification-service", "notification-service"),
    ("package-service", "package-service"),
    ("audio-service", "audio-service"),
    ("update-service", "update-service"),
    ("localization-service", "localization-service"),
    ("compositor", "compositor"),
];

const USER_PACKAGES: &[&str] = &[
    "init-service",
    "logging-service",
    "storage-service",
    "permission-service",
    "user-manager",
    "session-service",
    "login-service",
    "network-service",
    "notification-service",
    "package-service",
    "audio-service",
    "update-service",
    "localization-service",
    "syro-commands",
    "compositor",
];

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" || args[0] == "help" {
        usage();
        return;
    }
    let cmd = args[0].as_str();
    let rest = &args[1..];
    let res = match cmd {
        "build" => cmd_build(rest),
        "image" => cmd_image(rest),
        "run" => cmd_run(rest),
        "test" => cmd_test(rest),
        "clean" => cmd_clean(),
        other => {
            eprintln!("unknown command: {other}");
            usage();
            std::process::exit(2);
        }
    };
    if let Err(e) = res {
        eprintln!("xtask: error: {e}");
        std::process::exit(1);
    }
}

fn usage() {
    println!(
        "Syro OS xtask

USAGE:
  cargo xtask build [--component all|kernel|userland]
  cargo xtask image [--bootloader uefi]
  cargo xtask run [--headless] [--debug] [--trace] [--mem 512M] [--smp 2] [--timeout 30]
  cargo xtask test [--timeout 120]
  cargo xtask clean

ARTIFACTS:
  target/x86_64-unknown-uefi/release/BOOTX64.efi   UEFI loader + kernel
  target/syro/initrd.img                           userland initrd (SYROAR01)
  target/syro/syro.img                             bootable FAT32 ESP image"
    );
}

fn root() -> PathBuf {
    // CARGO_MANIFEST_DIR is tools/xtask when invoked through cargo.
    if let Ok(dir) = env::var("CARGO_MANIFEST_DIR") {
        let p = PathBuf::from(dir);
        if let Some(r) = p.parent().and_then(|p| p.parent()) {
            if r.join("Cargo.toml").exists() {
                return r.to_path_buf();
            }
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn out_dir() -> PathBuf {
    root().join("target/syro")
}

fn loader_path() -> PathBuf {
    root().join("target").join(KERNEL_TARGET).join("release/BOOTX64.efi")
}

fn initrd_path() -> PathBuf {
    out_dir().join("initrd.img")
}

fn image_path() -> PathBuf {
    out_dir().join("syro.img")
}

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            return args.get(i + 1).cloned();
        }
        if let Some(v) = args[i].strip_prefix(&format!("{flag}=")) {
            return Some(v.to_string());
        }
        i += 1;
    }
    None
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn run_status(mut cmd: Command, what: &str) -> Result<(), String> {
    let status = cmd.status().map_err(|e| format!("failed to run {what}: {e}"))?;
    if !status.success() {
        return Err(format!("{what} failed ({status})"));
    }
    Ok(())
}

fn cmd_build(args: &[String]) -> Result<(), String> {
    let component = arg_value(args, "--component").unwrap_or_else(|| "all".to_string());
    if component == "all" || component == "kernel" {
        build_kernel()?;
    }
    if component == "all" || component == "userland" {
        build_userland()?;
    }
    Ok(())
}

fn build_kernel() -> Result<(), String> {
    let mut c = Command::new("cargo");
    c.current_dir(root());
    c.args([
        "build",
        "--release",
        "--target",
        KERNEL_TARGET,
        "-p",
        "syro-uefi-loader",
    ]);
    println!("[xtask] building loader + kernel ({KERNEL_TARGET})");
    run_status(c, "kernel build")?;
    let p = loader_path();
    if !p.exists() {
        return Err(format!("expected {} to exist", p.display()));
    }
    println!("[xtask] loader: {} ({} bytes)", p.display(), fs::metadata(&p).unwrap().len());
    Ok(())
}

fn build_userland() -> Result<(), String> {
    println!("[xtask] building userland ({USER_TARGET})");
    let mut c = Command::new("cargo");
    c.current_dir(root());
    c.args(["build", "--release", "--target", USER_TARGET]);
    for p in USER_PACKAGES {
        c.args(["-p", p]);
    }
    run_status(c, "userland build")?;

    // Collect binaries into target/syro/bin.
    let bindir = out_dir().join("bin");
    let _ = fs::remove_dir_all(&bindir);
    // Regenerate runtime textures if they are missing (e.g. fresh clone that
    // does not include assets/generated). The committed copies make normal
    // builds reproducible without requiring Pillow.
    let idx = root().join("assets/generated/assets.idx");
    if !idx.exists() {
        let script = root().join("tools/gen_assets.py");
        let status = Command::new("python3")
            .arg(&script)
            .status()
            .map_err(|e| format!("failed to generate assets: {e}"))?;
        if !status.success() {
            return Err("asset generation failed".to_string());
        }
    }

    fs::create_dir_all(&bindir).map_err(|e| e.to_string())?;
    let rel = root().join("target").join(USER_TARGET).join("release");
    for (_pkg, bin) in USER_BINS {
        if *bin == "lib" {
            continue;
        }
        let src = rel.join(bin);
        if !src.exists() {
            return Err(format!("missing userland binary: {}", src.display()));
        }
        fs::copy(&src, bindir.join(bin)).map_err(|e| format!("copy {}: {e}", src.display()))?;
    }
    pack_initrd(&bindir, &initrd_path())?;
    println!(
        "[xtask] initrd: {} ({} bytes)",
        initrd_path().display(),
        fs::metadata(initrd_path()).unwrap().len()
    );
    Ok(())
}

/// Collect all repository assets into initrd entries under /system/share/assets.
///
/// The compositor has no image decoders, so `assets/generated/` holds compact
/// indexed textures converted at build time. Every asset in `assets/` is also
/// registered in `assets.idx` so the OS can enumerate and reference all of them.
fn collect_assets() -> Vec<(String, Vec<u8>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf();
    let assets = root.join("assets");
    let generated = assets.join("generated");
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();

    let manifest_path = generated.join("assets.idx");
    if let Ok(manifest) = fs::read(&manifest_path) {
        out.push(("system/share/assets/assets.idx".to_string(), manifest.clone()));
        // Package each asset named by the manifest: runtime texture if present,
        // otherwise the original source file (TOML, .po translations, etc.).
        for line in String::from_utf8_lossy(&manifest).lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('|').collect();
            if cols.len() < 5 {
                continue;
            }
            let runtime = cols[3];
            let source = cols[2];
            // Text assets (theme definition, translation catalogs) are small
            // enough to copy verbatim. MP3s stay in the repository and are
            // triggered by id through the audio service (null sink) instead of
            // being packed into the heap-backed initrd.
            let is_text = source.ends_with(".toml") || source.ends_with(".po");
            let pick = if !runtime.is_empty() {
                Some(root.join(runtime))
            } else if is_text {
                Some(root.join(source))
            } else {
                None
            };
            if let Some(pick) = pick {
                if let Ok(data) = fs::read(&pick) {
                    let name = format!("system/share/assets/{}", pick.strip_prefix(&root).unwrap().display());
                    out.push((name, data));
                }
            }
        }
    }
    out
}

/// Pack a directory of binaries into the SYROAR01 initrd format consumed by the kernel.
///
/// Layout: magic "SYROAR01" (8) | count u32 | entries
/// entry: name_len u16 | kind u8 (1=file, 2=dir) | data_len u32 | name | data
fn pack_initrd(bindir: &Path, out: &Path) -> Result<(), String> {
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(bindir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_file() {
            names.push(entry.file_name().to_string_lossy().to_string());
        }
    }
    names.sort();

    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    // Directories referenced by the boot scripts.
    for d in ["bin", "etc", "var", "home", "tmp", "packages"] {
        entries.push((d.to_string(), Vec::new()));
    }
    for n in names {
        let data = fs::read(bindir.join(&n)).map_err(|e| e.to_string())?;
        entries.push((format!("bin/{n}"), data));
    }
    // Package every repository asset. Image files are converted to compact
    // SYRTEX01 textures by tools/gen_assets.py; text assets and the manifest
    // are copied verbatim. This keeps the initrd small enough for the heap
    // while making the whole asset set available to the running OS.
    let assets = collect_assets();
    for (name, data) in assets {
        entries.push((name, data));
    }

    // Minimal /etc files.
    entries.push((
        "etc/hostname".to_string(),
        b"syro\n".to_vec(),
    ));
    entries.push((
        "etc/passwd".to_string(),
        b"root:x:0:0:root:/home/root:/bin/shell\nuser:x:1000:1000:User:/home/user:/bin/shell\n".to_vec(),
    ));
    entries.push(("etc/locale".to_string(), b"en_US.UTF-8\n".to_vec()));
    entries.push(("etc/motd".to_string(), b"Welcome to Syro OS 0.1.0\n".to_vec()));

    let mut buf: Vec<u8> = Vec::new();
    buf.extend_from_slice(b"SYROAR01");
    buf.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (name, data) in &entries {
        let is_dir = !name.contains('.') && !name.starts_with("bin/") && !name.starts_with("etc/");
        let kind: u8 = if is_dir { 2 } else { 1 };
        buf.extend_from_slice(&(name.len() as u16).to_le_bytes());
        buf.push(kind);
        buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
        buf.extend_from_slice(name.as_bytes());
        buf.extend_from_slice(data);
    }
    fs::create_dir_all(out.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(out, &buf).map_err(|e| e.to_string())?;
    Ok(())
}

fn cmd_image(args: &[String]) -> Result<(), String> {
    let _ = args;
    let loader = loader_path();
    if !loader.exists() {
        return Err("loader not built; run `cargo xtask build --component kernel`".into());
    }
    if !initrd_path().exists() {
        return Err("initrd not built; run `cargo xtask build --component userland`".into());
    }
    let img = image_path();
    fs::create_dir_all(out_dir()).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&img);

    println!("[xtask] creating FAT32 ESP image {}", img.display());
    let mut c = Command::new("mkfs.fat");
    c.args(["-F", "32", "-C", "-n", "SYROESP"]);
    c.arg(&img);
    c.arg("65536"); // 64 MiB
    run_status(c, "mkfs.fat")?;

    let mut c = Command::new("mmd");
    c.args(["-i"]);
    c.arg(&img);
    c.args(["::/EFI", "::/EFI/BOOT"]);
    run_status(c, "mmd")?;

    let mut c = Command::new("mcopy");
    c.args(["-o", "-i"]);
    c.arg(&img);
    c.arg(&loader);
    c.args(["::/EFI/BOOT/BOOTX64.EFI"]);
    run_status(c, "mcopy loader")?;

    let mut c = Command::new("mcopy");
    c.args(["-o", "-i"]);
    c.arg(&img);
    c.arg(initrd_path());
    c.args(["::/initrd.img"]);
    run_status(c, "mcopy initrd")?;

    // Default command line.
    let cmdline = out_dir().join("syro.cmd");
    fs::write(&cmdline, "syro loglevel=info desktop=1\n").map_err(|e| e.to_string())?;
    let mut c = Command::new("mcopy");
    c.args(["-o", "-i"]);
    c.arg(&img);
    c.arg(&cmdline);
    c.args(["::/syro.cmd"]);
    run_status(c, "mcopy cmdline")?;

    // Prepare persistent OVMF vars and the data disk next to the image.
    if let Some(vars_src) = ovmf_vars() {
        let vars = out_dir().join("OVMF_VARS.fd");
        if !vars.exists() {
            fs::copy(&vars_src, &vars).map_err(|e| e.to_string())?;
        }
    }
    let disk = out_dir().join("disk.img");
    if !disk.exists() {
        let f = fs::File::create(&disk).map_err(|e| e.to_string())?;
        f.set_len(32 * 1024 * 1024).map_err(|e| e.to_string())?;
    }
    println!("[xtask] image ready: {}", img.display());
    Ok(())
}

fn ovmf_code() -> Option<PathBuf> {
    for p in [
        "/usr/share/OVMF/OVMF_CODE_4M.fd",
        "/usr/share/OVMF/OVMF_CODE.fd",
        "/usr/share/edk2/ovmf/OVMF_CODE.fd",
    ] {
        let p = PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn ovmf_vars() -> Option<PathBuf> {
    for p in [
        "/usr/share/OVMF/OVMF_VARS_4M.fd",
        "/usr/share/OVMF/OVMF_VARS.fd",
        "/usr/share/edk2/ovmf/OVMF_VARS.fd",
    ] {
        let p = PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn qemu_args(args: &[String], headless: bool, trace: bool) -> Result<Vec<String>, String> {
    let code = ovmf_code().ok_or("OVMF_CODE not found; install edk2-ovmf")?;
    let vars_src = ovmf_vars().ok_or("OVMF_VARS not found; install edk2-ovmf")?;
    let vars = out_dir().join("OVMF_VARS.fd");
    fs::create_dir_all(out_dir()).map_err(|e| e.to_string())?;
    if !vars.exists() {
        fs::copy(&vars_src, &vars).map_err(|e| e.to_string())?;
    }
    let mem = arg_value(args, "--mem").unwrap_or_else(|| "512M".to_string());
    let smp = arg_value(args, "--smp").unwrap_or_else(|| "2".to_string());
    let mut a: Vec<String> = vec![
        "-machine".into(), "q35".into(),
        "-m".into(), mem,
        "-smp".into(), smp,
        "-cpu".into(), "qemu64,+x2apic".into(),
        "-drive".into(), format!("if=pflash,format=raw,readonly=on,file={}", code.display()),
        "-drive".into(), format!("if=pflash,format=raw,file={}", vars.display()),
        "-drive".into(), format!("format=raw,file={}", image_path().display()),
        "-device".into(), "virtio-vga".into(),
        "-device".into(), "virtio-net-pci,netdev=n0".into(),
        "-netdev".into(), "user,id=n0".into(),
        "-device".into(), "qemu-xhci".into(),
        "-device".into(), "usb-kbd".into(),
        "-device".into(), "usb-tablet".into(),
    ];
    // Persistent data disk (created on demand).
    let disk = out_dir().join("disk.img");
    if !disk.exists() {
        let f = fs::File::create(&disk).map_err(|e| e.to_string())?;
        f.set_len(32 * 1024 * 1024).map_err(|e| e.to_string())?;
    }
    a.push("-drive".into());
    a.push(format!("if=none,id=d1,file={},format=raw", disk.display()));
    a.push("-device".into());
    a.push("virtio-blk-pci,drive=d1".into());

    if headless {
        a.push("-display".into());
        a.push("none".into());
    }
    if trace {
        a.push("-d".into());
        a.push("int,cpu_reset,guest_errors".into());
        a.push("-D".into());
        a.push(out_dir().join("qemu.log").display().to_string());
    }
    if has_flag(args, "--debug") {
        a.push("-s".into());
        a.push("-S".into());
    }
    Ok(a)
}

fn cmd_run(args: &[String]) -> Result<(), String> {
    if !image_path().exists() {
        return Err("image missing; run `cargo xtask image` first".into());
    }
    let headless = has_flag(args, "--headless");
    let trace = has_flag(args, "--trace");
    let a = qemu_args(args, headless, trace)?;
    let mut c = Command::new("qemu-system-x86_64");
    c.args(&a);
    if headless {
        c.args(["-serial", "stdio", "-monitor", "none"]);
    }
    let status = c.status().map_err(|e| format!("failed to start qemu: {e}"))?;
    if !status.success() && status.code() != Some(0) {
        return Err(format!("qemu exited with {status}"));
    }
    Ok(())
}

fn cmd_clean() -> Result<(), String> {
    let _ = fs::remove_dir_all(out_dir());
    println!("[xtask] removed target/syro");
    Ok(())
}

/// Write a new command line into the ESP image.
fn set_cmdline(text: &str) -> Result<(), String> {
    let cmd = out_dir().join("syro.cmd");
    fs::write(&cmd, text).map_err(|e| e.to_string())?;
    let mut c = Command::new("mcopy");
    c.args(["-o", "-i"]);
    c.arg(image_path());
    c.arg(&cmd);
    c.args(["::/syro.cmd"]);
    run_status(c, "mcopy cmdline")
}

struct BootResult {
    log: String,
    passed: bool,
}

/// Boot QEMU headless with the serial console on stdio, wait for `ready_marker`,
/// send `commands`, then wait for `success_marker` (or timeout).
fn boot_script(timeout_s: u64, commands: &str, success_marker: &str, trace: bool) -> Result<BootResult, String> {
    let args: Vec<String> = Vec::new();
    let a = qemu_args(&args, true, trace)?;
    let mut c = Command::new("qemu-system-x86_64");
    c.args(&a);
    c.args(["-serial", "stdio", "-monitor", "none"]);
    c.stdin(Stdio::piped());
    c.stdout(Stdio::piped());
    c.stderr(Stdio::null());
    let mut child = c.spawn().map_err(|e| format!("failed to start qemu: {e}"))?;
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let log: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let log2 = Arc::clone(&log);
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        loop {
            match stdout.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => log2.lock().unwrap().extend_from_slice(&buf[..n]),
                Err(_) => break,
            }
        }
    });

    let start = Instant::now();
    let mut sent = false;
    let mut passed = false;
    while start.elapsed() < Duration::from_secs(timeout_s) {
        let text = String::from_utf8_lossy(&log.lock().unwrap()).to_string();
        if !sent && text.contains("[init] all services healthy") {
            let _ = stdin.write_all(commands.as_bytes());
            let _ = stdin.flush();
            sent = true;
        }
        if sent && text.contains(success_marker) {
            passed = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = stdin.write_all(b"shutdown\n");
    let _ = stdin.flush();
    std::thread::sleep(Duration::from_millis(200));
    let _ = child.kill();
    let _ = child.wait();
    let text = String::from_utf8_lossy(&log.lock().unwrap()).to_string();
    Ok(BootResult { log: text, passed })
}

/// Headless boot smoke test.
///
/// Boot 1: boot with `desktop=0`, verify all services healthy, run the shell
/// `smoketest` command (disk write/read + ping), then shut down.
/// Boot 2: reboot and verify the file written to /disk persisted.
fn cmd_test(args: &[String]) -> Result<(), String> {
    let timeout_s: u64 = arg_value(args, "--timeout")
        .and_then(|v| v.parse().ok())
        .unwrap_or(90);
    if !image_path().exists() {
        return Err("image missing; run `cargo xtask image` first".into());
    }
    let trace = has_flag(args, "--trace");
    if has_flag(args, "--ui") {
        return cmd_ui_test(timeout_s);
    }

    println!("[xtask] smoke test boot 1: services + disk + ping");
    set_cmdline("syro desktop=0 loglevel=info\n")?;
    let boot1 = boot_script(
        timeout_s,
        "smoketest\n",
        "SMOKE_OK",
        trace,
    )?;
    let _ = fs::write(out_dir().join("serial-test1.log"), &boot1.log);
    if !boot1.passed {
        print_tail(&boot1.log);
        set_cmdline("syro loglevel=info desktop=1\n")?;
        return Err("boot 1 failed: SMOKE_OK not observed".into());
    }
    println!("[xtask] boot 1 PASSED (SMOKE_OK)");

    println!("[xtask] smoke test boot 2: disk persistence across reboot");
    let boot2 = boot_script(
        timeout_s,
        "cat /disk/smoke.txt\n",
        "syro-smoke-ok",
        trace,
    )?;
    let _ = fs::write(out_dir().join("serial-test2.log"), &boot2.log);
    set_cmdline("syro loglevel=info desktop=1\n")?;
    if !boot2.passed {
        print_tail(&boot2.log);
        return Err("boot 2 failed: persisted file not found after reboot".into());
    }
    println!("[xtask] boot 2 PASSED (persistence verified)");
    println!("[xtask] smoke test PASSED");
    Ok(())
}

/// Boot the desktop headlessly, wait for a marker and capture the framebuffer.
fn boot_capture(timeout_s: u64, cmdline: &str, marker: &str, ppm: &Path) -> Result<String, String> {
    set_cmdline(cmdline)?;
    let a = qemu_args(&[], true, false)?;
    let sock = out_dir().join("ui-monitor.sock");
    let _ = fs::remove_file(&sock);
    let mut c = Command::new("qemu-system-x86_64");
    c.args(&a);
    c.args(["-serial", "stdio"]);
    c.args(["-monitor", &format!("unix:{},server,nowait", sock.display())]);
    c.stdin(Stdio::piped());
    c.stdout(Stdio::piped());
    c.stderr(Stdio::null());
    let mut child = c.spawn().map_err(|e| format!("failed to start qemu: {e}"))?;
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let log: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let log2 = Arc::clone(&log);
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        loop {
            match stdout.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => log2.lock().unwrap().extend_from_slice(&buf[..n]),
                Err(_) => break,
            }
        }
    });

    let start = Instant::now();
    let mut passed = false;
    while start.elapsed() < Duration::from_secs(timeout_s) {
        if String::from_utf8_lossy(&log.lock().unwrap()).contains(marker) {
            passed = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if passed {
        std::thread::sleep(Duration::from_millis(600));
        for attempt in 0..3 {
            if let Ok(mut stream) = UnixStream::connect(&sock) {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
                let cmd = format!("screendump {}\n", ppm.display());
                let _ = stream.write_all(cmd.as_bytes());
                let _ = stream.flush();
                std::thread::sleep(Duration::from_millis(800));
                let mut reply = Vec::new();
                let mut buf = [0u8; 512];
                while let Ok(n) = stream.read(&mut buf) {
                    if n == 0 { break; }
                    reply.extend_from_slice(&buf[..n]);
                    if reply.len() > 2048 { break; }
                }
                let reply = String::from_utf8_lossy(&reply);
                if reply.to_ascii_lowercase().contains("error") {
                    println!("[xtask] monitor: {reply}");
                }
            }
            for _ in 0..40 {
                if ppm.exists() && fs::metadata(ppm).map(|m| m.len() > 1000).unwrap_or(false) { break; }
                std::thread::sleep(Duration::from_millis(100));
            }
            if ppm.exists() && fs::metadata(ppm).map(|m| m.len() > 1000).unwrap_or(false) { break; }
            if attempt == 1 { std::thread::sleep(Duration::from_millis(500)); }
        }
    }
    let _ = stdin.write_all(b"shutdown\n");
    let _ = stdin.flush();
    std::thread::sleep(Duration::from_millis(200));
    let _ = child.kill();
    let _ = child.wait();
    let text = String::from_utf8_lossy(&log.lock().unwrap()).to_string();
    if !passed { return Err(format!("marker {marker} not observed")); }
    Ok(text)
}

fn ppm_to_png(ppm: &Path, png: &Path) -> Result<(), String> {
    let status = Command::new("python3")
        .args(["-c", "from PIL import Image; import sys; Image.open(sys.argv[1]).save(sys.argv[2])"])
        .arg(ppm).arg(png).status().map_err(|e| format!("PPM conversion failed: {e}"))?;
    if !status.success() { return Err("PPM conversion failed".into()); }
    Ok(())
}

/// UI verification: sign-in capture + deterministic GUI self-test + showcase capture.
fn cmd_ui_test(timeout_s: u64) -> Result<(), String> {
    let evidence = root().join("evidence");
    fs::create_dir_all(&evidence).map_err(|e| e.to_string())?;
    let sign_ppm = out_dir().join("ui-signin.ppm");
    let demo_ppm = out_dir().join("ui-showcase.ppm");
    let _ = fs::remove_file(&sign_ppm);
    let _ = fs::remove_file(&demo_ppm);

    println!("[xtask] UI boot 1: sign-in framebuffer capture");
    let sign_log = boot_capture(timeout_s, "syro desktop=1 loglevel=info\n", "[compositor] ready - awaiting sign-in", &sign_ppm)?;
    fs::write(evidence.join("12-phase7-sign-in.log"), &sign_log).map_err(|e| e.to_string())?;
    ppm_to_png(&sign_ppm, &evidence.join("12-phase7-sign-in.png"))?;

    println!("[xtask] UI boot 2: deterministic self-test and showcase capture");
    let demo_log = boot_capture(timeout_s, "syro desktop=1 selftest=1 demo=apps loglevel=info\n", "UI_SELFTEST_OK", &demo_ppm)?;
    fs::write(evidence.join("13-phase7-ui-selftest.log"), &demo_log).map_err(|e| e.to_string())?;
    ppm_to_png(&demo_ppm, &evidence.join("13-phase7-showcase.png"))?;

    for (name, extra, marker) in [
        ("14-phase7-start-menu", " demo=menu", "UI_SELFTEST_OK"),
        ("15-phase7-light-theme", " theme=light", "UI_SELFTEST_OK"),
        ("16-phase7-contrast-theme", " theme=high-contrast", "UI_SELFTEST_OK"),
    ] {
        println!("[xtask] UI capture: {name}");
        let cmdline = format!("syro desktop=1 selftest=1 demo=apps{} loglevel=info\n", extra);
        let log = boot_capture(timeout_s, &cmdline, marker, &out_dir().join(format!("{name}.ppm")))?;
        fs::write(evidence.join(format!("{name}.log")), &log).map_err(|e| e.to_string())?;
        ppm_to_png(&out_dir().join(format!("{name}.ppm")), &evidence.join(format!("{name}.png")))?;
    }

    set_cmdline("syro loglevel=info desktop=1\n")?;
    println!("[xtask] UI verification PASSED (evidence/12-* through 16-*)");
    Ok(())
}

fn print_tail(log: &str) {
    for line in log.lines().rev().take(30).collect::<Vec<_>>().into_iter().rev() {
        println!("  | {line}");
    }
}
