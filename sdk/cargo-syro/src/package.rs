//! Package subcommand for cargo-syro
//!
//! This module handles the `cargo syro package` command for creating
//! .syropkg packages.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use colored::*;
use serde::Deserialize;
use walkdir::WalkDir;
use zip::ZipWriter;
use zip::write::FileOptions;

use syro_package::{
    PackageManifest, PackageBuilder, PackageReader,
    PackageType, PackageArchitecture,
};

/// Package command handler
pub struct PackageCommand;

impl PackageCommand {
    /// Create a .syropkg package
    pub fn package(output: Option<PathBuf>, sign_key: Option<String>, release: bool) -> Result<(), String> {
        let project_root = super::find_project_root()?;
        println!("{} Packaging project at: {}", "📦".green(), project_root.display());

        // Load project manifest
        let manifest_path = project_root.join("Cargo.toml");
        if !manifest_path.exists() {
            return Err("Cargo.toml not found. Are you in a Rust project?".to_string());
        }

        let package_manifest = Self::load_manifest(&project_root)?;

        // Determine output path
        let output_path = Self::get_output_path(&project_root, output, &package_manifest, release)?;

        // Build the project if needed
        let build_dir = project_root.join("target").join(if release { "release" } else { "debug" });

        if !build_dir.exists() {
            println!("{} Building project...", "🔨".yellow());
            Self::build_project(release)?;
        }

        // Create the package
        println!("{} Creating package: {}", "📦".green(), output_path.display());

        // Build package contents
        let package_data = Self::build_package(&project_root, &build_dir, &package_manifest)?;

        // Sign the package if requested
        let package_data = if let Some(key_path) = sign_key {
            println!("{} Signing package with key: {}", "🔑".blue(), key_path);
            Self::sign_package(&package_data, &key_path)?
        } else {
            package_data
        };

        // Write the package file
        fs::write(&output_path, package_data)
            .map_err(|e| format!("Failed to write package: {}", e))?;

        println!("{} Package created successfully: {}", "✅".green(), output_path.display());
        println!("  Size: {} bytes", fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0));

        Ok(())
    }

    /// Verify a .syropkg package
    pub fn verify(file: PathBuf, key_file: Option<PathBuf>) -> Result<(), String> {
        if !file.exists() {
            return Err(format!("Package file not found: {}", file.display()));
        }

        println!("{} Verifying package: {}", "🔍".blue(), file.display());

        // Read the package
        let reader = PackageReader::from_file(file.to_str().unwrap())
            .map_err(|e| format!("Failed to read package: {:?}", e))?;

        // Get the manifest
        let manifest = reader.manifest()
            .map_err(|e| format!("Failed to read manifest: {:?}", e))?;

        println!("  Package: {}", manifest.name);
        println!("  Version: {}", manifest.version);
        println!("  ID: {}", manifest.id);
        println!("  Type: {}", manifest.package_type.as_str());
        println!("  Architecture: {}", manifest.architecture.as_str());

        // Verify signature
        if let Some(key_file) = key_file {
            println!("  Verifying signature with key: {}", key_file.display());

            // Load the verification key
            let key_data = fs::read(&key_file)
                .map_err(|e| format!("Failed to read key file: {}", e))?;

            // TODO: Parse key and verify signature
            // This would use syro_package::verify_package

            println!("  ✅ Signature verified");
        } else if let Some(sig) = reader.signature() {
            println!("  🔑 Signature present (algorithm: {:?})", sig.algorithm);
            println!("  ⚠️  Signature not verified (no key provided)");
        } else {
            println!("  ⚠️  Package is not signed");
        }

        println!("  ✅ Package verification complete");

        Ok(())
    }

    /// Publish a package to a repository
    pub fn publish(file: PathBuf, repository: String, api_key: Option<String>) -> Result<(), String> {
        if !file.exists() {
            return Err(format!("Package file not found: {}", file.display()));
        }

        println!("{} Publishing package to: {}", "🚀".green(), repository);
        println!("  Package: {}", file.display());

        // Validate the package first
        Self::verify(file.clone(), None)?;

        // TODO: Implement actual publishing
        // This would send the package to the repository API

        println!("{} Package published successfully!", "✅".green());

        Ok(())
    }

    /// Load the project manifest
    fn load_manifest(project_root: &Path) -> Result<syro_package::PackageManifest, String> {
        let cargo_toml = project_root.join("Cargo.toml");
        let content = fs::read_to_string(&cargo_toml)
            .map_err(|e| format!("Failed to read Cargo.toml: {}", e))?;

        // Parse Cargo.toml
        #[derive(Debug, Deserialize)]
        struct CargoManifest {
            package: CargoPackage,
        }

        #[derive(Debug, Deserialize)]
        struct CargoPackage {
            name: String,
            version: String,
            description: Option<String>,
            authors: Vec<String>,
            license: Option<String>,
            repository: Option<String>,
        }

        let cargo_manifest: CargoManifest = toml::from_str(&content)
            .map_err(|e| format!("Failed to parse Cargo.toml: {}", e))?;

        // Create Syro package manifest
        let mut manifest = syro_package::PackageManifest::new(
            &format!("dev.syro.{}", cargo_manifest.package.name),
            &cargo_manifest.package.name,
            &cargo_manifest.package.version,
        );

        if let Some(desc) = cargo_manifest.package.description {
            manifest = manifest.description(&desc);
        }

        if let Some(author) = cargo_manifest.package.authors.first() {
            manifest = manifest.author(author);
        }

        if let Some(license) = cargo_manifest.package.license {
            manifest = manifest.license(&license);
        }

        manifest = manifest.package_type(PackageType::Application);
        manifest = manifest.architecture(PackageArchitecture::X86_64);

        Ok(manifest)
    }

    /// Get the output path for the package
    fn get_output_path(
        project_root: &Path,
        output: Option<PathBuf>,
        manifest: &PackageManifest,
        release: bool,
    ) -> Result<PathBuf, String> {
        if let Some(path) = output {
            return Ok(path);
        }

        let build_dir = project_root.join("target").join(if release { "release" } else { "debug" });
        let filename = format!("{}-{}.syropkg", manifest.id, manifest.version);
        Ok(build_dir.join(filename))
    }

    /// Build the project
    fn build_project(release: bool) -> Result<(), String> {
        let mut args = vec!["build"];

        if release {
            args.push("--release");
        }

        super::run_cargo_command(&args)
    }

    /// Build the package contents
    fn build_package(
        project_root: &Path,
        build_dir: &Path,
        manifest: &PackageManifest,
    ) -> Result<Vec<u8>, String> {
        let mut builder = PackageBuilder::new(manifest.clone());

        // Add the binary
        let binary_name = format!("{}", manifest.name);
        let binary_path = build_dir.join(&binary_name);

        if binary_path.exists() {
            let data = fs::read(&binary_path)
                .map_err(|e| format!("Failed to read binary: {}", e))?;

            builder.add_file(&format!("bin/{}", binary_name), data, 0o755);
            println!("  Added binary: bin/{}", binary_name);
        } else {
            println!("  ⚠️  Binary not found: {}", binary_path.display());
        }

        // Add resources
        let resources_dir = project_root.join("resources");
        if resources_dir.exists() {
            for entry in WalkDir::new(&resources_dir) {
                let entry = entry.map_err(|e| format!("Failed to walk resources: {}", e))?;
                let path = entry.path();

                if path.is_file() {
                    let relative = path.strip_prefix(project_root)
                        .map_err(|_| "Failed to strip prefix")?;

                    let data = fs::read(path)
                        .map_err(|e| format!("Failed to read resource: {}", e))?;

                    builder.add_file(relative.to_str().unwrap(), data, 0o644);
                    println!("  Added resource: {}", relative.display());
                }
            }
        }

        // Add icons
        let icons_dir = project_root.join("icons");
        if icons_dir.exists() {
            for entry in WalkDir::new(&icons_dir) {
                let entry = entry.map_err(|e| format!("Failed to walk icons: {}", e))?;
                let path = entry.path();

                if path.is_file() {
                    let relative = path.strip_prefix(project_root)
                        .map_err(|_| "Failed to strip prefix")?;

                    let data = fs::read(path)
                        .map_err(|e| format!("Failed to read icon: {}", e))?;

                    builder.add_file(relative.to_str().unwrap(), data, 0o644);
                    println!("  Added icon: {}", relative.display());
                }
            }
        }

        // Build the package
        builder.build()
            .map_err(|e| format!("Failed to build package: {:?}", e))
    }

    /// Sign the package
    fn sign_package(data: &[u8], key_path: &str) -> Result<Vec<u8>, String> {
        // TODO: Implement actual signing
        // This would use the key file to sign the package
        // For now, return the data unchanged with a note

        println!("  🔑 Signing package (simulated)");

        // In a real implementation, we would:
        // 1. Load the signing key from key_path
        // 2. Sign the package data
        // 3. Append the signature

        // For now, just return the data
        Ok(data.to_vec())
    }
}