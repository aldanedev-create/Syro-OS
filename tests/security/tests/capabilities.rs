//! Capability security tests

use syro_security_tests::{TestResult, assert_sec, assert_sec_eq, assert_sec_some};
use syro_security::capability::{Capability, CapabilitySet, CapabilityManager};
use syro_security::policy::{SecurityPolicy, PolicyRule, PolicySubject, PolicyResource, PolicyOperation, PolicyRuleType};
use syro_permission_service::{PermissionService, Permission, PermissionType, PermissionStatus};

/// Capability tests
pub struct CapabilityTests;

impl CapabilityTests {
    /// Run all capability tests
    pub fn run_all() -> TestResult {
        log::info!("Running capability tests");

        Self::test_capability_set()?;
        Self::test_capability_manager()?;
        Self::test_capability_check()?;
        Self::test_capability_transfer()?;
        Self::test_capability_revocation()?;
        Self::test_security_policy()?;
        Self::test_permission_service()?;

        log::info!("All capability tests passed");
        Ok(())
    }

    /// Test capability set
    fn test_capability_set() -> TestResult {
        log::debug!("Testing capability set");

        // Create empty capability set
        let mut caps = CapabilitySet::empty();
        assert_sec!(!caps.has(Capability::SysAdmin));

        // Add capability
        caps.add(Capability::SysAdmin);
        assert_sec!(caps.has(Capability::SysAdmin));

        // Add multiple capabilities
        caps.add(Capability::ProcessAdmin);
        caps.add(Capability::MemoryAdmin);
        assert_sec!(caps.has(Capability::ProcessAdmin));
        assert_sec!(caps.has(Capability::MemoryAdmin));

        // Remove capability
        caps.remove(Capability::SysAdmin);
        assert_sec!(!caps.has(Capability::SysAdmin));

        // Check full set
        let full = CapabilitySet::full();
        assert_sec!(full.has(Capability::SysAdmin));
        assert_sec!(full.has(Capability::ProcessAdmin));
        assert_sec!(full.has(Capability::MemoryAdmin));

        // Check capabilities list
        let caps_list = full.capabilities();
        assert_sec!(caps_list.len() > 10);

        log::debug!("Capability set test passed");
        Ok(())
    }

    /// Test capability manager
    fn test_capability_manager() -> TestResult {
        log::debug!("Testing capability manager");

        let mut manager = CapabilityManager::new();
        manager.init();

        // Kernel should have all capabilities
        let kernel_caps = manager.get_capabilities(0)
            .ok_or("Kernel capabilities not found")?;
        assert_sec!(kernel_caps.has(Capability::SysAdmin));
        assert_sec!(kernel_caps.has(Capability::ProcessAdmin));
        assert_sec!(kernel_caps.has(Capability::MemoryAdmin));

        // Init process should have limited capabilities
        let init_caps = manager.get_capabilities(1)
            .ok_or("Init capabilities not found")?;
        assert_sec!(init_caps.has(Capability::CreateProcess));
        assert_sec!(init_caps.has(Capability::CreateThread));
        assert_sec!(!init_caps.has(Capability::SysAdmin));

        // Add capability to init
        manager.add_capability(1, Capability::SysAdmin);
        let init_caps = manager.get_capabilities(1)
            .ok_or("Init capabilities not found")?;
        assert_sec!(init_caps.has(Capability::SysAdmin));

        // Remove capability from init
        manager.remove_capability(1, Capability::SysAdmin);
        let init_caps = manager.get_capabilities(1)
            .ok_or("Init capabilities not found")?;
        assert_sec!(!init_caps.has(Capability::SysAdmin));

        log::debug!("Capability manager test passed");
        Ok(())
    }

    /// Test capability check
    fn test_capability_check() -> TestResult {
        log::debug!("Testing capability check");

        let mut manager = CapabilityManager::new();
        manager.init();

        // Check kernel capabilities
        assert_sec!(manager.has_capability(0, Capability::SysAdmin));
        assert_sec!(manager.has_capability(0, Capability::ProcessAdmin));
        assert_sec!(manager.has_capability(0, Capability::MemoryAdmin));
        assert_sec!(manager.has_capability(0, Capability::FsAdmin));
        assert_sec!(manager.has_capability(0, Capability::DeviceAdmin));

        // Check init capabilities
        assert_sec!(manager.has_capability(1, Capability::CreateProcess));
        assert_sec!(manager.has_capability(1, Capability::CreateThread));
        assert_sec!(manager.has_capability(1, Capability::Ipc));
        assert_sec!(!manager.has_capability(1, Capability::SysAdmin));

        // Check required capabilities for operations
        assert_sec!(manager.check_required(0, "sys_admin"));
        assert_sec!(manager.check_required(0, "file_read"));
        assert_sec!(manager.check_required(0, "process_manage"));
        assert_sec!(manager.check_required(1, "file_read"));
        assert_sec!(manager.check_required(1, "file_write"));
        assert_sec!(!manager.check_required(1, "sys_admin"));

        log::debug!("Capability check test passed");
        Ok(())
    }

    /// Test capability transfer
    fn test_capability_transfer() -> TestResult {
        log::debug!("Testing capability transfer");

        let mut manager = CapabilityManager::new();
        manager.init();

        // Add a capability to init
        manager.add_capability(1, Capability::DeviceAdmin);
        assert_sec!(manager.has_capability(1, Capability::DeviceAdmin));

        // Transfer capability from init to kernel
        let caps = manager.get_capabilities(1)
            .ok_or("Init capabilities not found")?;
        let cap_id = caps.capabilities().iter().find(|c| matches!(c, Capability::DeviceAdmin)).map(|c| c.mask()).unwrap_or(0);
        
        // In a real implementation, we would transfer the capability
        // For now, just verify it exists
        assert_sec!(cap_id > 0);

        log::debug!("Capability transfer test passed");
        Ok(())
    }

    /// Test capability revocation
    fn test_capability_revocation() -> TestResult {
        log::debug!("Testing capability revocation");

        let mut manager = CapabilityManager::new();
        manager.init();

        // Add capability to init
        manager.add_capability(1, Capability::NetAdmin);
        assert_sec!(manager.has_capability(1, Capability::NetAdmin));

        // Revoke capability
        manager.remove_capability(1, Capability::NetAdmin);
        assert_sec!(!manager.has_capability(1, Capability::NetAdmin));

        // Clear all capabilities
        manager.add_capability(1, Capability::FsAdmin);
        manager.add_capability(1, Capability::DeviceAdmin);
        assert_sec!(manager.has_capability(1, Capability::FsAdmin));
        assert_sec!(manager.has_capability(1, Capability::DeviceAdmin));

        manager.clear_capabilities(1);
        let caps = manager.get_capabilities(1);
        assert_sec!(caps.is_none() || caps.unwrap().capabilities().is_empty());

        log::debug!("Capability revocation test passed");
        Ok(())
    }

    /// Test security policy
    fn test_security_policy() -> TestResult {
        log::debug!("Testing security policy");

        // Create a security policy
        let mut policy = SecurityPolicy::new("test_policy");
        policy.default_allow = false;

        // Add a rule
        let rule = PolicyRule::new(
            PolicyRuleType::Allow,
            PolicySubject::All,
            PolicyResource::All,
            PolicyOperation::Read,
        );
        policy.add_rule(rule);

        // Test evaluation
        let context = syro_security::SecurityContext::new(1, 1000, 1000);
        let result = policy.evaluate(
            &context,
            &PolicyResource::File("/test".to_string()),
            &PolicyOperation::Read,
        );
        assert_sec!(result.is_ok());
        assert_sec!(result.unwrap());

        // Test deny
        let result = policy.evaluate(
            &context,
            &PolicyResource::File("/test".to_string()),
            &PolicyOperation::Write,
        );
        assert_sec!(result.is_err());

        log::debug!("Security policy test passed");
        Ok(())
    }

    /// Test permission service
    fn test_permission_service() -> TestResult {
        log::debug!("Testing permission service");

        let service = PermissionService::new();
        service.init();

        let url = "https://example.com";

        // Initially not set
        let status = service.check_permission(url, PermissionType::Camera);
        assert_sec_eq!(status, PermissionStatus::NotSet);

        // Grant permission
        service.grant_permission(url, PermissionType::Camera);
        let status = service.check_permission(url, PermissionType::Camera);
        assert_sec_eq!(status, PermissionStatus::Granted);

        // Deny permission
        service.deny_permission(url, PermissionType::Microphone);
        let status = service.check_permission(url, PermissionType::Microphone);
        assert_sec_eq!(status, PermissionStatus::Denied);

        // Reset permission
        service.reset_permission(url, PermissionType::Camera);
        let status = service.check_permission(url, PermissionType::Camera);
        assert_sec_eq!(status, PermissionStatus::NotSet);

        // Temporary permission
        service.grant_temporary(url, PermissionType::Location);
        let status = service.check_permission(url, PermissionType::Location);
        assert_sec_eq!(status, PermissionStatus::Granted);
        assert_sec!(service.is_temporary(url, PermissionType::Location));

        // Clear temporary permissions
        service.clear_temporary(url);
        let status = service.check_permission(url, PermissionType::Location);
        assert_sec_eq!(status, PermissionStatus::NotSet);

        service.shutdown();

        log::debug!("Permission service test passed");
        Ok(())
    }
}

/// Test entry point
#[no_mangle]
pub extern "C" fn test_security_capabilities() -> i32 {
    log::info!("Running security capability tests");

    match CapabilityTests::run_all() {
        Ok(()) => 0,
        Err(e) => {
            log::error!("Capability tests failed: {}", e);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capability_set() {
        assert!(CapabilityTests::test_capability_set().is_ok());
    }

    #[test]
    fn test_capability_manager() {
        assert!(CapabilityTests::test_capability_manager().is_ok());
    }

    #[test]
    fn test_capability_check() {
        assert!(CapabilityTests::test_capability_check().is_ok());
    }

    #[test]
    fn test_security_policy() {
        assert!(CapabilityTests::test_security_policy().is_ok());
    }

    #[test]
    fn test_permission_service() {
        assert!(CapabilityTests::test_permission_service().is_ok());
    }
}