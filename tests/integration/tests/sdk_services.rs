//! SDK and Services integration tests

use syro_integration_tests::{TestResult, assert_integration, assert_integration_eq, assert_integration_ok};
use syro_sdk::{init, shutdown, is_initialized};
use syro_service_common::{Service, ServiceType, ServiceStatus, ServiceConfig, ServiceManager};
use syro_fs::{FileSystem, path};
use syro_settings::{APP_SETTINGS, SettingValue};
use syro_notify::{Notification, NotificationPriority, send, dismiss};

/// SDK and Services integration tests
pub struct SdkServicesTests;

impl SdkServicesTests {
    /// Run all SDK and Services tests
    pub fn run_all() -> TestResult {
        log::info!("Running SDK and Services integration tests");

        Self::test_sdk_init()?;
        Self::test_service_manager()?;
        Self::test_filesystem()?;
        Self::test_settings()?;
        Self::test_notifications()?;

        log::info!("All SDK and Services tests passed");
        Ok(())
    }

    /// Test SDK initialization
    fn test_sdk_init() -> TestResult {
        log::debug!("Testing SDK initialization");

        // SDK should not be initialized initially
        assert_integration!(!is_initialized());

        // Initialize SDK
        let result = init();
        assert_integration_ok!(result);
        assert_integration!(is_initialized());

        // Shutdown SDK
        shutdown();
        assert_integration!(!is_initialized());

        log::debug!("SDK init test passed");
        Ok(())
    }

    /// Test service manager
    fn test_service_manager() -> TestResult {
        log::debug!("Testing service manager");

        // Get service manager
        let manager = syro_service_common::service::manager();

        // Create a test service
        struct TestService;

        impl Service for TestService {
            fn id(&self) -> &str {
                "test-service"
            }

            fn name(&self) -> &str {
                "Test Service"
            }

            fn service_type(&self) -> ServiceType {
                ServiceType::User
            }

            fn status(&self) -> ServiceStatus {
                ServiceStatus::Running
            }

            fn start(&self) -> syro_service_common::ServiceResult<()> {
                Ok(())
            }

            fn stop(&self) -> syro_service_common::ServiceResult<()> {
                Ok(())
            }

            fn health_check(&self) -> Option<&dyn syro_service_common::HealthCheck> {
                None
            }

            fn config(&self) -> &ServiceConfig {
                static CONFIG: ServiceConfig = ServiceConfig {
                    name: "test",
                    version: "1.0",
                    description: "Test service",
                    service_type: ServiceType::User,
                    enabled: true,
                    required: false,
                    dependencies: Vec::new(),
                    startup_timeout: 5000,
                    shutdown_timeout: 3000,
                    health_interval: 30000,
                    max_retries: 3,
                    retry_delay: 1000,
                };
                &CONFIG
            }
        }

        // Register service
        let service = alloc::sync::Arc::new(TestService);
        let result = syro_service_common::service::register_service(service);
        assert_integration_ok!(result);

        // Get service
        let service = syro_service_common::service::get_service("test-service");
        assert_integration_some!(service);

        // Unregister service
        let result = syro_service_common::service::unregister_service("test-service");
        assert_integration_ok!(result);

        log::debug!("Service manager test passed");
        Ok(())
    }

    /// Test filesystem operations
    fn test_filesystem() -> TestResult {
        log::debug!("Testing filesystem operations");

        let test_dir = "/tmp/syro_test";
        let test_file = path::join(test_dir, "test.txt");

        // Create directory
        let result = FileSystem::create_directory_all(test_dir);
        assert_integration_ok!(result);
        assert_integration!(FileSystem::exists(test_dir));

        // Write file
        let content = "Hello, Syro OS!";
        let result = FileSystem::write_string(&test_file, content);
        assert_integration_ok!(result);

        // Read file
        let read_content = FileSystem::read_to_string(&test_file)
            .map_err(|_| "Failed to read file")?;
        assert_integration_eq!(read_content, content);

        // Get file metadata
        let metadata = FileSystem::metadata(&test_file)
            .map_err(|_| "Failed to get metadata")?;
        assert_integration!(metadata.size > 0);

        // Delete file
        let result = FileSystem::delete(&test_file);
        assert_integration_ok!(result);
        assert_integration!(!FileSystem::exists(&test_file));

        // Delete directory
        let result = FileSystem::remove_directory(test_dir);
        assert_integration_ok!(result);

        log::debug!("Filesystem test passed");
        Ok(())
    }

    /// Test settings
    fn test_settings() -> TestResult {
        log::debug!("Testing settings");

        // Get a setting
        let theme = APP_SETTINGS.get("system.theme")
            .unwrap_or_else(|_| SettingValue::String("default".to_string()));
        assert_integration_some!(theme.as_string());

        // Set a setting
        let result = APP_SETTINGS.set("test.setting", SettingValue::String("test_value".to_string()));
        assert_integration_ok!(result);

        // Get the setting
        let value = APP_SETTINGS.get("test.setting")
            .map_err(|_| "Failed to get setting")?;
        assert_integration_eq!(value.as_string().unwrap_or(""), "test_value");

        // Remove the setting
        let result = APP_SETTINGS.remove("test.setting");
        assert_integration_ok!(result);

        log::debug!("Settings test passed");
        Ok(())
    }

    /// Test notifications
    fn test_notifications() -> TestResult {
        log::debug!("Testing notifications");

        // Create a notification
        let notification = Notification::new("test.app", "Test Notification", "This is a test notification")
            .priority(NotificationPriority::Normal)
            .persistent(false);

        // Send notification
        let id = send(notification)
            .map_err(|_| "Failed to send notification")?;
        assert_integration!(id > 0);

        // Dismiss notification
        let result = dismiss(id);
        assert_integration_ok!(result);

        log::debug!("Notifications test passed");
        Ok(())
    }
}

/// Test entry point
#[no_mangle]
pub extern "C" fn test_sdk_services() -> i32 {
    log::info!("Running SDK and Services integration tests");

    match SdkServicesTests::run_all() {
        Ok(()) => 0,
        Err(e) => {
            log::error!("SDK and Services tests failed: {}", e);
            1
        }
    }
}

/// Test module for integration with test runner
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sdk_init() {
        assert!(SdkServicesTests::test_sdk_init().is_ok());
    }

    #[test]
    fn test_service_manager() {
        assert!(SdkServicesTests::test_service_manager().is_ok());
    }

    #[test]
    fn test_filesystem() {
        assert!(SdkServicesTests::test_filesystem().is_ok());
    }

    #[test]
    fn test_settings() {
        assert!(SdkServicesTests::test_settings().is_ok());
    }

    #[test]
    fn test_notifications() {
        assert!(SdkServicesTests::test_notifications().is_ok());
    }
}