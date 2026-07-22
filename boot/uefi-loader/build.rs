
## `boot/uefi-loader/build.rs`

```rust
//! Build script for the UEFI loader

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // Set up target directory
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    
    // Get current target
    let target = env::var("TARGET").unwrap();
    
    // Only build for UEFI targets
    if target != "x86_64-unknown-uefi" {
        println!("cargo:warning=Building for non-UEFI target: {}", target);
        return;
    }
    
    // Generate version information
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let version_rs = format!(
        r#"
        /// Build version
        pub const VERSION: &str = "{}";
        pub const BUILD_DATE: &str = "{}";
        pub const BUILD_TIME: &str = "{}";
        "#,
        version,
        chrono::Local::now().format("%Y-%m-%d"),
        chrono::Local::now().format("%H:%M:%S"),
    );
    
    let out_file = out_dir.join("version.rs");
    fs::write(out_file, version_rs).unwrap();
    
    // Generate build information
    let git_hash = get_git_hash();
    let git_hash_rs = format!(
        r#"
        /// Git commit hash
        pub const GIT_HASH: Option<&str> = Some("{}");
        "#,
        git_hash
    );
    
    let out_file = out_dir.join("git_hash.rs");
    fs::write(out_file, git_hash_rs).unwrap();
    
    // Enable link-time optimization
    println!("cargo:rustc-link-arg=-Wl,-z,relro");
    println!("cargo:rustc-link-arg=-Wl,-z,now");
    
    // Enable stack protection
    println!("cargo:rustc-cfg=feature=\"stack-protector\"");
    
    // Set linker script if available
    if fs::metadata("linker.ld").is_ok() {
        println!("cargo:rustc-link-arg=-Tlinker.ld");
    }
}

/// Get the current git hash
fn get_git_hash() -> String {
    use std::process::Command;
    
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output();
    
    match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout)
                .trim()
                .to_string()
        }
        _ => "unknown".to_string(),
    }
}

// Add chrono dependency for build script
// Note: This would need to be added to Cargo.toml build-dependencies
// The actual implementation uses the built-in time functions