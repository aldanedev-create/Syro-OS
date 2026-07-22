//! xtask sign subcommand
//!
//! Signs Syro OS artifacts for secure distribution.

use std::path::{Path, PathBuf};
use std::fs;
use std::io::Read;

use clap::{Parser, Subcommand};
use colored::*;
use anyhow::{Result, Context, bail};

use sha2::{Sha256, Digest};
use ed25519_dalek::{Signer, Verifier, SigningKey, VerifyingKey, Signature};
use rand::rngs::OsRng;

/// xtask sign - Sign Syro OS artifacts
#[derive(Parser)]
#[command(name = "xtask-sign")]
#[command(about = "Sign Syro OS artifacts")]
#[command(version = env!("CARGO_PKG_VERSION"))]
struct Cli {
    /// Subcommand to run
    #[command(subcommand)]
    command: Commands,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Quiet output
    #[arg(short, long)]
    quiet: bool,
}

/// Available subcommands
#[derive(Subcommand)]
enum Commands {
    /// Generate a new signing key
    GenerateKey {
        /// Output path for the key
        #[arg(short, long, default_value = "signing.key")]
        output: String,

        /// Output path for the public key
        #[arg(short, long, default_value = "signing.pub")]
        public_output: String,
    },

    /// Sign a file
    Sign {
        /// File to sign
        #[arg(short, long)]
        file: String,

        /// Signing key file
        #[arg(short, long)]
        key: String,

        /// Output path for signature
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Verify a signature
    Verify {
        /// File to verify
        #[arg(short, long)]
        file: String,

        /// Signature file
        #[arg(short, long)]
        signature: String,

        /// Public key file
        #[arg(short, long)]
        key: String,
    },

    /// Sign a package
    SignPackage {
        /// Package file (.syropkg)
        #[arg(short, long)]
        package: String,

        /// Signing key file
        #[arg(short, long)]
        key: String,

        /// Output path for signed package
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Verify a package
    VerifyPackage {
        /// Package file (.syropkg)
        #[arg(short, long)]
        package: String,

        /// Public key file
        #[arg(short, long)]
        key: String,
    },

    /// Sign a release
    SignRelease {
        /// Release directory
        #[arg(short, long)]
        release: String,

        /// Signing key file
        #[arg(short, long)]
        key: String,

        /// Output directory for signatures
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Show key information
    KeyInfo {
        /// Key file (private or public)
        #[arg(short, long)]
        key: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Set up logging
    if cli.verbose {
        env::set_var("RUST_LOG", "debug");
    } else if cli.quiet {
        env::set_var("RUST_LOG", "error");
    } else {
        env::set_var("RUST_LOG", "info");
    }
    env_logger::init();

    // Run the command
    let result = match cli.command {
        Commands::GenerateKey { output, public_output } => {
            cmd_generate_key(&output, &public_output)
        }
        Commands::Sign { file, key, output } => {
            cmd_sign_file(&file, &key, output.as_deref())
        }
        Commands::Verify { file, signature, key } => {
            cmd_verify_file(&file, &signature, &key)
        }
        Commands::SignPackage { package, key, output } => {
            cmd_sign_package(&package, &key, output.as_deref())
        }
        Commands::VerifyPackage { package, key } => {
            cmd_verify_package(&package, &key)
        }
        Commands::SignRelease { release, key, output } => {
            cmd_sign_release(&release, &key, output.as_deref())
        }
        Commands::KeyInfo { key } => {
            cmd_key_info(&key)
        }
    };

    if let Err(e) = result {
        eprintln!("{} {}", "❌".red(), e);
        std::process::exit(1);
    }

    Ok(())
}

// ============================================================================
// Command Implementations
// ============================================================================

/// Generate a new signing key
fn cmd_generate_key(output: &str, public_output: &str) -> Result<()> {
    println!("{} Generating new signing key", "🔑".blue());

    // Generate Ed25519 key pair
    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = signing_key.verifying_key();

    // Save private key
    let key_bytes = signing_key.to_bytes();
    fs::write(output, key_bytes)
        .context(format!("Failed to write private key to {}", output))?;

    // Save public key
    let pub_bytes = verifying_key.to_bytes();
    fs::write(public_output, pub_bytes)
        .context(format!("Failed to write public key to {}", public_output))?;

    println!("{} Private key saved to: {}", "✅".green(), output);
    println!("{} Public key saved to: {}", "✅".green(), public_output);

    // Print key info
    println!("\n{} Key Information", "📋".blue());
    println!("  Algorithm: Ed25519");
    println!("  Public Key: {}", hex::encode(pub_bytes));
    println!("  Fingerprint: {}", fingerprint(&pub_bytes));

    Ok(())
}

/// Sign a file
fn cmd_sign_file(file: &str, key_file: &str, output: Option<&str>) -> Result<()> {
    println!("{} Signing file: {}", "🔑".blue(), file);

    // Read the file
    let data = fs::read(file)
        .context(format!("Failed to read file: {}", file))?;

    // Read the signing key
    let key_bytes = fs::read(key_file)
        .context(format!("Failed to read key file: {}", key_file))?;

    let signing_key = SigningKey::from_bytes(&key_bytes)
        .context("Invalid signing key")?;

    // Calculate hash
    let mut hasher = Sha256::new();
    hasher.update(&data);
    let hash = hasher.finalize();

    // Sign the hash
    let signature = signing_key.sign(&hash);

    // Determine output path
    let output_path = output.unwrap_or(&format!("{}.sig", file));

    // Save signature
    let sig_bytes = signature.to_bytes();
    fs::write(output_path, sig_bytes)
        .context(format!("Failed to write signature to {}", output_path))?;

    println!("{} Signature saved to: {}", "✅".green(), output_path);
    println!("  Signature: {}", hex::encode(sig_bytes));

    Ok(())
}

/// Verify a file signature
fn cmd_verify_file(file: &str, signature_file: &str, key_file: &str) -> Result<()> {
    println!("{} Verifying file: {}", "🔍".blue(), file);

    // Read the file
    let data = fs::read(file)
        .context(format!("Failed to read file: {}", file))?;

    // Read the signature
    let sig_bytes = fs::read(signature_file)
        .context(format!("Failed to read signature file: {}", signature_file))?;

    if sig_bytes.len() != 64 {
        bail!("Invalid signature length");
    }

    let mut sig_array = [0u8; 64];
    sig_array.copy_from_slice(&sig_bytes);
    let signature = Signature::from_bytes(&sig_array);

    // Read the public key
    let key_bytes = fs::read(key_file)
        .context(format!("Failed to read key file: {}", key_file))?;

    let verifying_key = VerifyingKey::from_bytes(&key_bytes)
        .context("Invalid public key")?;

    // Calculate hash
    let mut hasher = Sha256::new();
    hasher.update(&data);
    let hash = hasher.finalize();

    // Verify
    match verifying_key.verify(&hash, &signature) {
        Ok(()) => {
            println!("{} Signature is valid!", "✅".green());
            Ok(())
        }
        Err(_) => {
            bail!("❌ Signature is invalid!");
        }
    }
}

/// Sign a package
fn cmd_sign_package(package: &str, key_file: &str, output: Option<&str>) -> Result<()> {
    println!("{} Signing package: {}", "📦".blue(), package);

    // Read the package
    let data = fs::read(package)
        .context(format!("Failed to read package: {}", package))?;

    // Read the signing key
    let key_bytes = fs::read(key_file)
        .context(format!("Failed to read key file: {}", key_file))?;

    let signing_key = SigningKey::from_bytes(&key_bytes)
        .context("Invalid signing key")?;

    // Calculate hash
    let mut hasher = Sha256::new();
    hasher.update(&data);
    let hash = hasher.finalize();

    // Sign the hash
    let signature = signing_key.sign(&hash);

    // Determine output path
    let output_path = output.unwrap_or(package);

    // Create signed package with signature appended
    let mut signed_data = data;
    signed_data.extend_from_slice(&signature.to_bytes());

    fs::write(output_path, signed_data)
        .context(format!("Failed to write signed package to {}", output_path))?;

    println!("{} Signed package saved to: {}", "✅".green(), output_path);
    println!("  Signature: {}", hex::encode(signature.to_bytes()));

    Ok(())
}

/// Verify a package
fn cmd_verify_package(package: &str, key_file: &str) -> Result<()> {
    println!("{} Verifying package: {}", "🔍".blue(), package);

    // Read the package
    let data = fs::read(package)
        .context(format!("Failed to read package: {}", package))?;

    // Extract signature (last 64 bytes)
    if data.len() < 64 {
        bail!("Package too small to contain signature");
    }

    let sig_start = data.len() - 64;
    let package_data = &data[..sig_start];
    let mut sig_array = [0u8; 64];
    sig_array.copy_from_slice(&data[sig_start..]);
    let signature = Signature::from_bytes(&sig_array);

    // Read the public key
    let key_bytes = fs::read(key_file)
        .context(format!("Failed to read key file: {}", key_file))?;

    let verifying_key = VerifyingKey::from_bytes(&key_bytes)
        .context("Invalid public key")?;

    // Calculate hash
    let mut hasher = Sha256::new();
    hasher.update(package_data);
    let hash = hasher.finalize();

    // Verify
    match verifying_key.verify(&hash, &signature) {
        Ok(()) => {
            println!("{} Package signature is valid!", "✅".green());
            Ok(())
        }
        Err(_) => {
            bail!("❌ Package signature is invalid!");
        }
    }
}

/// Sign a release directory
fn cmd_sign_release(release_dir: &str, key_file: &str, output: Option<&str>) -> Result<()> {
    println!("{} Signing release: {}", "📦".blue(), release_dir);

    let release_path = Path::new(release_dir);
    if !release_path.is_dir() {
        bail!("Release directory not found: {}", release_dir);
    }

    // Read the signing key
    let key_bytes = fs::read(key_file)
        .context(format!("Failed to read key file: {}", key_file))?;

    let signing_key = SigningKey::from_bytes(&key_bytes)
        .context("Invalid signing key")?;

    // Determine output directory
    let output_dir = output.map(|s| Path::new(s).to_path_buf())
        .unwrap_or_else(|| release_path.join("signatures"));

    fs::create_dir_all(&output_dir)?;

    // Find all files to sign
    let files: Vec<_> = walkdir::WalkDir::new(release_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter(|e| {
            let name = e.file_name().to_string_lossy();
            !name.starts_with('.') && !name.ends_with(".sig")
        })
        .collect();

    println!("  Found {} files to sign", files.len());

    let mut manifest = String::new();
    manifest.push_str("# Release Signatures\n\n");
    manifest.push_str(&format!("Release Directory: {}\n", release_dir));
    manifest.push_str(&format!("Generated: {}\n\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")));

    // Sign each file
    for entry in &files {
        let path = entry.path();
        let rel_path = path.strip_prefix(release_path).unwrap();

        // Read file
        let data = fs::read(path)
            .context(format!("Failed to read file: {}", path.display()))?;

        // Calculate hash
        let mut hasher = Sha256::new();
        hasher.update(&data);
        let hash = hasher.finalize();

        // Sign the hash
        let signature = signing_key.sign(&hash);

        // Save signature
        let sig_path = output_dir.join(rel_path).with_extension("sig");
        fs::create_dir_all(sig_path.parent().unwrap())?;
        fs::write(&sig_path, signature.to_bytes())?;

        manifest.push_str(&format!("File: {}\n", rel_path.display()));
        manifest.push_str(&format!("  SHA256: {}\n", hex::encode(hash)));
        manifest.push_str(&format!("  Signature: {}\n", hex::encode(signature.to_bytes())));
        manifest.push_str("\n");

        println!("  Signed: {}", rel_path.display());
    }

    // Save manifest
    let manifest_path = output_dir.join("manifest.txt");
    fs::write(&manifest_path, manifest)?;

    // Sign the manifest
    let manifest_data = fs::read(&manifest_path)?;
    let mut hasher = Sha256::new();
    hasher.update(&manifest_data);
    let hash = hasher.finalize();
    let signature = signing_key.sign(&hash);
    fs::write(output_dir.join("manifest.sig"), signature.to_bytes())?;

    println!("{} Release signed successfully!", "✅".green());
    println!("  Signatures saved to: {}", output_dir.display());
    println!("  Manifest saved to: {}", manifest_path.display());

    Ok(())
}

/// Show key information
fn cmd_key_info(key_file: &str) -> Result<()> {
    println!("{} Key Information: {}", "🔑".blue(), key_file);

    let key_bytes = fs::read(key_file)
        .context(format!("Failed to read key file: {}", key_file))?;

    // Try to parse as private key first
    if key_bytes.len() == 32 {
        // Try as private key
        match SigningKey::from_bytes(&key_bytes) {
            Ok(signing_key) => {
                let verifying_key = signing_key.verifying_key();
                let pub_bytes = verifying_key.to_bytes();

                println!("\n{} Key Type: Private Key (Ed25519)", "📋".blue());
                println!("  Public Key: {}", hex::encode(pub_bytes));
                println!("  Fingerprint: {}", fingerprint(&pub_bytes));
                return Ok(());
            }
            Err(_) => {}
        }
    }

    // Try as public key
    if key_bytes.len() == 32 {
        match VerifyingKey::from_bytes(&key_bytes) {
            Ok(verifying_key) => {
                println!("\n{} Key Type: Public Key (Ed25519)", "📋".blue());
                println!("  Public Key: {}", hex::encode(key_bytes));
                println!("  Fingerprint: {}", fingerprint(&key_bytes));
                return Ok(());
            }
            Err(_) => {}
        }
    }

    // Try as PKCS8
    if key_bytes.len() > 32 {
        // Try to parse as PEM
        let key_str = String::from_utf8_lossy(&key_bytes);
        if key_str.contains("BEGIN") {
            println!("  Key Type: PEM format");
            // Try to extract the key
            // This is a simplified implementation
            let lines: Vec<&str> = key_str.lines().collect();
            for line in &lines {
                if line.contains("PUBLIC KEY") {
                    println!("  Type: Public Key");
                } else if line.contains("PRIVATE KEY") {
                    println!("  Type: Private Key");
                }
            }
            return Ok(());
        }
    }

    bail!("Unrecognized key format");
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Calculate fingerprint of a public key
fn fingerprint(pub_key: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(pub_key);
    let hash = hasher.finalize();

    let mut fp = String::new();
    for (i, byte) in hash.iter().enumerate() {
        if i > 0 && i % 2 == 0 {
            fp.push(':');
        }
        fp.push_str(&format!("{:02x}", byte));
    }
    fp
}

/// Read a key from a file (auto-detect format)
fn read_key(key_file: &str) -> Result<Vec<u8>> {
    let data = fs::read(key_file)
        .context(format!("Failed to read key file: {}", key_file))?;

    // Check if it's PEM
    let key_str = String::from_utf8_lossy(&data);
    if key_str.contains("BEGIN") {
        // Extract base64 data
        let lines: Vec<&str> = key_str.lines()
            .filter(|line| !line.contains("BEGIN") && !line.contains("END"))
            .map(|line| line.trim())
            .collect();

        let base64 = lines.concat();
        let bytes = base64::decode(&base64)
            .context("Failed to decode PEM key")?;
        Ok(bytes)
    } else {
        Ok(data)
    }
}

/// Write a key in PEM format
fn write_pem_key(data: &[u8], key_type: &str, output: &str) -> Result<()> {
    let base64 = base64::encode(data);
    let mut content = String::new();

    content.push_str(&format!("-----BEGIN {}-----\n", key_type));
    for chunk in base64.as_bytes().chunks(64) {
        content.push_str(&String::from_utf8_lossy(chunk));
        content.push('\n');
    }
    content.push_str(&format!("-----END {}-----\n", key_type));

    fs::write(output, content)
        .context(format!("Failed to write PEM key to {}", output))?;

    Ok(())
}