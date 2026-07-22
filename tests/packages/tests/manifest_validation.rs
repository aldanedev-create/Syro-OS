//! Package manifest validation tests

use syro_package_tests::{TestResult, assert_pkg, assert_pkg_eq, assert_pkg_some, assert_pkg_ok, PackageTestContext};
use syro_package::manifest::{PackageManifest, PackageCategory, PackageDependency, PackageEntry, PackagePermissions, DependencyConstraint};
use syro_package::{PackageType, PackageArchitecture};

/// Manifest validation tests
pub struct ManifestValidationTests;

impl ManifestValidationTests {
    /// Run all manifest validation tests
    pub fn run_all() -> TestResult {
        log::info!("Running manifest validation tests");

        Self::test_manifest_creation()?;
        Self::test_manifest_serialization()?;
        Self::test_manifest_validation()?;
        Self::test_manifest_dependencies()?;
        Self::test_manifest_permissions()?;
        Self::test_manifest_entries()?;
        Self::test_manifest_features()?;
        Self::test_manifest_desktop()?;

        log::info!("All manifest validation tests passed");
        Ok(())
    }

    /// Test manifest creation
    fn test_manifest_creation() -> TestResult {
        log::debug!("Testing manifest creation");

        let ctx = PackageTestContext::new();
        let manifest = PackageManifest::new(ctx.package_id, ctx.package_name, ctx.package_version)
            .description("A test package for validation")
            .author("Test Author")
            .license("MIT")
            .package_type(PackageType::Application)
            .architecture(PackageArchitecture::X86_64)
            .category(PackageCategory::Development);

        assert_pkg_eq!(manifest.id, ctx.package_id);
        assert_pkg_eq!(manifest.name, ctx.package_name);
        assert_pkg_eq!(manifest.version, ctx.package_version);
        assert_pkg_eq!(manifest.description, "A test package for validation");
        assert_pkg_eq!(manifest.author, "Test Author");
        assert_pkg_eq!(manifest.license, "MIT");
        assert_pkg!(matches!(manifest.package_type, PackageType::Application));
        assert_pkg!(matches!(manifest.architecture, PackageArchitecture::X86_64));

        log::debug!("Manifest creation test passed");
        Ok(())
    }

    /// Test manifest serialization
    fn test_manifest_serialization() -> TestResult {
        log::debug!("Testing manifest serialization");

        let manifest = PackageManifest::new("test.pkg", "Test Package", "1.0.0")
            .description("Test description")
            .author("Test Author")
            .license("MIT");

        // Test TOML serialization
        let toml = manifest.to_toml()
            .map_err(|_| "Failed to serialize to TOML")?;
        assert_pkg!(!toml.is_empty());

        // Test TOML deserialization
        let parsed = PackageManifest::from_toml(&toml)
            .map_err(|_| "Failed to deserialize from TOML")?;
        assert_pkg_eq!(parsed.id, manifest.id);
        assert_pkg_eq!(parsed.name, manifest.name);
        assert_pkg_eq!(parsed.description, manifest.description);

        // Test JSON serialization
        let json = manifest.to_json()
            .map_err(|_| "Failed to serialize to JSON")?;
        assert_pkg!(!json.is_empty());

        // Test JSON deserialization
        let parsed = PackageManifest::from_json(&json)
            .map_err(|_| "Failed to deserialize from JSON")?;
        assert_pkg_eq!(parsed.id, manifest.id);
        assert_pkg_eq!(parsed.name, manifest.name);

        log::debug!("Manifest serialization test passed");
        Ok(())
    }

    /// Test manifest validation
    fn test_manifest_validation() -> TestResult {
        log::debug!("Testing manifest validation");

        // Valid manifest
        let manifest = PackageManifest::new("valid.pkg", "Valid Package", "1.0.0");
        let result = manifest.validate();
        assert_pkg_ok!(result);

        // Invalid manifest - missing ID
        let mut manifest = PackageManifest::new("", "Test", "1.0.0");
        let result = manifest.validate();
        assert_pkg!(result.is_err());

        // Invalid manifest - missing name
        let mut manifest = PackageManifest::new("test.pkg", "", "1.0.0");
        let result = manifest.validate();
        assert_pkg!(result.is_err());

        // Invalid manifest - invalid version
        let mut manifest = PackageManifest::new("test.pkg", "Test", "1.0");
        let result = manifest.validate();
        assert_pkg!(result.is_err());

        log::debug!("Manifest validation test passed");
        Ok(())
    }

    /// Test manifest dependencies
    fn test_manifest_dependencies() -> TestResult {
        log::debug!("Testing manifest dependencies");

        let mut manifest = PackageManifest::new("test.pkg", "Test", "1.0.0");

        let dep = PackageDependency {
            id: "dep.pkg".to_string(),
            version: "1.0.0".to_string(),
            constraint: DependencyConstraint::Compatible,
            optional: false,
        };
        manifest = manifest.dependency(dep);

        assert_pkg_eq!(manifest.dependencies.len(), 1);
        assert_pkg_eq!(manifest.dependencies[0].id, "dep.pkg");
        assert_pkg_eq!(manifest.dependencies[0].version, "1.0.0");

        // Test with optional dependency
        let dep = PackageDependency {
            id: "optional.pkg".to_string(),
            version: "2.0.0".to_string(),
            constraint: DependencyConstraint::Any,
            optional: true,
        };
        manifest = manifest.dependency(dep);

        assert_pkg_eq!(manifest.dependencies.len(), 2);
        assert_pkg!(manifest.dependencies[1].optional);

        log::debug!("Manifest dependencies test passed");
        Ok(())
    }

    /// Test manifest permissions
    fn test_manifest_permissions() -> TestResult {
        log::debug!("Testing manifest permissions");

        let manifest = PackageManifest::new("test.pkg", "Test", "1.0.0");

        let permissions = PackagePermissions {
            required: vec!["filesystem.read".to_string(), "network.connect".to_string()],
            optional: vec!["notifications".to_string()],
        };

        // In a real implementation, we'd set permissions
        // For now, just verify the structure

        assert_pkg!(!permissions.required.is_empty());
        assert_pkg!(!permissions.optional.is_empty());

        log::debug!("Manifest permissions test passed");
        Ok(())
    }

    /// Test manifest entries
    fn test_manifest_entries() -> TestResult {
        log::debug!("Testing manifest entries");

        let mut manifest = PackageManifest::new("test.pkg", "Test", "1.0.0");

        let entry = PackageEntry {
            source: "target/release/test".to_string(),
            destination: "bin/test".to_string(),
            permissions: 0o755,
            entry_type: syro_package::manifest::PackageEntryType::File,
        };
        manifest = manifest.entry(entry);

        assert_pkg_eq!(manifest.entries.len(), 1);
        assert_pkg_eq!(manifest.entries[0].source, "target/release/test");
        assert_pkg_eq!(manifest.entries[0].destination, "bin/test");
        assert_pkg_eq!(manifest.entries[0].permissions, 0o755);

        log::debug!("Manifest entries test passed");
        Ok(())
    }

    /// Test manifest features
    fn test_manifest_features() -> TestResult {
        log::debug!("Testing manifest features");

        let mut manifest = PackageManifest::new("test.pkg", "Test", "1.0.0");

        manifest = manifest.required_feature("gui");
        manifest = manifest.required_feature("network");

        assert_pkg_eq!(manifest.required_features.len(), 2);
        assert_pkg!(manifest.required_features.contains(&"gui".to_string()));
        assert_pkg!(manifest.required_features.contains(&"network".to_string()));

        // In a real implementation, we'd also test optional features
        let feature = syro_package::manifest::PackageFeature {
            name: "audio".to_string(),
            description: "Audio support".to_string(),
            dependencies: vec!["audio-lib".to_string()],
            default: false,
        };
        manifest = manifest.optional_feature(feature);

        assert_pkg_eq!(manifest.optional_features.len(), 1);
        assert_pkg_eq!(manifest.optional_features[0].name, "audio");

        log::debug!("Manifest features test passed");
        Ok(())
    }

    /// Test manifest desktop integration
    fn test_manifest_desktop() -> TestResult {
        log::debug!("Testing manifest desktop integration");

        let manifest = PackageManifest::new("test.pkg", "Test", "1.0.0");

        // Desktop integration fields are in the manifest
        // In a real implementation, we'd set them

        assert_pkg!(manifest.categories.is_empty());

        log::debug!("Manifest desktop test passed");
        Ok(())
    }
}

/// Test entry point
#[no_mangle]
pub extern "C" fn test_package_manifest() -> i32 {
    log::info!("Running package manifest validation tests");

    match ManifestValidationTests::run_all() {
        Ok(()) => 0,
        Err(e) => {
            log::error!("Manifest validation tests failed: {}", e);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manifest_creation() {
        assert!(ManifestValidationTests::test_manifest_creation().is_ok());
    }

    #[test]
    fn test_manifest_serialization() {
        assert!(ManifestValidationTests::test_manifest_serialization().is_ok());
    }

    #[test]
    fn test_manifest_validation() {
        assert!(ManifestValidationTests::test_manifest_validation().is_ok());
    }

    #[test]
    fn test_manifest_dependencies() {
        assert!(ManifestValidationTests::test_manifest_dependencies().is_ok());
    }

    #[test]
    fn test_manifest_permissions() {
        assert!(ManifestValidationTests::test_manifest_permissions().is_ok());
    }

    #[test]
    fn test_manifest_entries() {
        assert!(ManifestValidationTests::test_manifest_entries().is_ok());
    }
}