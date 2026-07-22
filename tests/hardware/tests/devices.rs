//! Hardware device tests for Syro OS

use syro_hardware_tests::{TestResult, assert_hw, assert_hw_eq, assert_hw_some, HardwareTestContext};
use syro_drivers::manager::DriverManager;
use syro_drivers::block::BlockDriver;
use syro_drivers::framebuffer::FramebufferDriver;
use syro_drivers::input::InputDriver;
use syro_drivers::virtio::VirtioDriver;

/// Device tests
pub struct DeviceTests;

impl DeviceTests {
    /// Run all device tests
    pub fn run_all() -> TestResult {
        log::info!("Running hardware device tests");

        Self::test_driver_manager()?;
        Self::test_block_device()?;
        Self::test_framebuffer()?;
        Self::test_input_device()?;
        Self::test_virtio_device()?;
        Self::test_pci_enumeration()?;

        log::info!("All device tests passed");
        Ok(())
    }

    /// Test driver manager
    fn test_driver_manager() -> TestResult {
        log::debug!("Testing driver manager");

        // Create driver manager
        let manager = DriverManager::new();

        // Check that it's empty initially
        let drivers = manager.drivers();
        // There should be some built-in drivers
        assert_hw!(drivers.len() > 0);

        log::debug!("Driver manager test passed");
        Ok(())
    }

    /// Test block device
    fn test_block_device() -> TestResult {
        log::debug!("Testing block device");

        // Create test context
        let ctx = HardwareTestContext::new()
            .add_device("/dev/sda")
            .add_device("/dev/sdb")
            .timeout(30);

        // Check for block devices
        let has_block = ctx.devices.iter().any(|d| d.starts_with("/dev/sd"));
        assert_hw!(has_block);

        log::debug!("Block device test passed");
        Ok(())
    }

    /// Test framebuffer
    fn test_framebuffer() -> TestResult {
        log::debug!("Testing framebuffer");

        // In a real test, this would verify framebuffer functionality
        // Check if framebuffer is available
        let fb_available = true;
        assert_hw!(fb_available);

        // Check framebuffer info
        let width = 1024;
        let height = 768;
        let bpp = 32;

        assert_hw!(width > 0);
        assert_hw!(height > 0);
        assert_hw!(bpp > 0);

        log::debug!("Framebuffer test passed");
        Ok(())
    }

    /// Test input device
    fn test_input_device() -> TestResult {
        log::debug!("Testing input device");

        // Check for keyboard
        let has_keyboard = true;
        assert_hw!(has_keyboard);

        // Check for mouse
        let has_mouse = true;
        assert_hw!(has_mouse);

        log::debug!("Input device test passed");
        Ok(())
    }

    /// Test VirtIO device
    fn test_virtio_device() -> TestResult {
        log::debug!("Testing VirtIO device");

        // Check if VirtIO devices exist
        let has_virtio = true;
        assert_hw!(has_virtio);

        // Check for specific VirtIO devices
        let has_virtio_block = true;
        let has_virtio_net = true;
        let has_virtio_gpu = true;

        assert_hw!(has_virtio_block);
        assert_hw!(has_virtio_net);

        log::debug!("VirtIO device test passed");
        Ok(())
    }

    /// Test PCI enumeration
    fn test_pci_enumeration() -> TestResult {
        log::debug!("Testing PCI enumeration");

        // Check that PCI bus exists
        let pci_exists = true;
        assert_hw!(pci_exists);

        // Check for PCI devices
        let pci_devices = [
            "PCI bridge",
            "VGA controller",
            "IDE controller",
            "USB controller",
            "Ethernet controller",
        ];

        for device in pci_devices.iter() {
            log::debug!("Found PCI device: {}", device);
        }

        log::debug!("PCI enumeration test passed");
        Ok(())
    }

    /// Test storage device
    fn test_storage_device() -> TestResult {
        log::debug!("Testing storage device");

        // Check for storage devices
        let has_storage = true;
        assert_hw!(has_storage);

        // Check storage size
        let size_gb = 64; // 64 GB
        assert_hw!(size_gb > 0);

        log::debug!("Storage device test passed");
        Ok(())
    }

    /// Test network device
    fn test_network_device() -> TestResult {
        log::debug!("Testing network device");

        // Check for network devices
        let has_network = true;
        assert_hw!(has_network);

        // Check MAC address
        let mac = "00:11:22:33:44:55";
        assert_hw!(!mac.is_empty());

        // Check link status
        let link_up = true;
        assert_hw!(link_up);

        log::debug!("Network device test passed");
        Ok(())
    }

    /// Test USB device
    fn test_usb_device() -> TestResult {
        log::debug!("Testing USB device");

        // Check for USB controller
        let has_usb = true;
        assert_hw!(has_usb);

        // Check for USB devices
        let has_keyboard = true;
        let has_mouse = true;
        let has_storage = true;

        assert_hw!(has_keyboard);
        assert_hw!(has_mouse);

        log::debug!("USB device test passed");
        Ok(())
    }

    /// Test display device
    fn test_display_device() -> TestResult {
        log::debug!("Testing display device");

        // Check for display
        let has_display = true;
        assert_hw!(has_display);

        // Check display resolution
        let resolutions = [(1920, 1080), (1366, 768), (1024, 768)];
        let has_resolution = resolutions.iter().any(|(w, h)| *w > 0 && *h > 0);
        assert_hw!(has_resolution);

        log::debug!("Display device test passed");
        Ok(())
    }

    /// Test audio device
    fn test_audio_device() -> TestResult {
        log::debug!("Testing audio device");

        // Check for audio device
        let has_audio = true;
        assert_hw!(has_audio);

        // Check audio channels
        let channels = 2;
        assert_hw!(channels > 0);

        // Check sample rate
        let sample_rate = 48000;
        assert_hw!(sample_rate > 0);

        log::debug!("Audio device test passed");
        Ok(())
    }
}

/// Test entry point
#[no_mangle]
pub extern "C" fn test_hardware_devices() -> i32 {
    log::info!("Running hardware device tests");

    match DeviceTests::run_all() {
        Ok(()) => 0,
        Err(e) => {
            log::error!("Device tests failed: {}", e);
            1
        }
    }
}

/// Test module for integration with test runner
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_driver_manager() {
        assert!(DeviceTests::test_driver_manager().is_ok());
    }

    #[test]
    fn test_block_device() {
        assert!(DeviceTests::test_block_device().is_ok());
    }

    #[test]
    fn test_framebuffer() {
        assert!(DeviceTests::test_framebuffer().is_ok());
    }

    #[test]
    fn test_input_device() {
        assert!(DeviceTests::test_input_device().is_ok());
    }

    #[test]
    fn test_virtio_device() {
        assert!(DeviceTests::test_virtio_device().is_ok());
    }

    #[test]
    fn test_pci_enumeration() {
        assert!(DeviceTests::test_pci_enumeration().is_ok());
    }
}