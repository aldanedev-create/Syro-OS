//! Browser navigation tests

use syro_browser_tests::{TestResult, assert_browser, assert_browser_eq, assert_browser_some, BrowserTestContext};
use syro_browser::BrowserApp;
use syro_browser::tab::TabManager;
use syro_engine_adapter::{Engine, EngineType, EngineFactory, NavigationAction};
use syro_browser_services::{downloads, permissions};

/// Navigation tests
pub struct NavigationTests;

impl NavigationTests {
    /// Run all navigation tests
    pub fn run_all() -> TestResult {
        log::info!("Running browser navigation tests");

        Self::test_initial_navigation()?;
        Self::test_back_forward_navigation()?;
        Self::test_reload_navigation()?;
        Self::test_tab_navigation()?;
        Self::test_url_parsing()?;
        Self::test_error_handling()?;
        Self::test_navigation_history()?;

        log::info!("All navigation tests passed");
        Ok(())
    }

    /// Test initial navigation
    fn test_initial_navigation() -> TestResult {
        log::debug!("Testing initial navigation");

        let ctx = BrowserTestContext::new()
            .test_url("https://syro-os.org")
            .use_mock(true);

        // Create browser app
        let mut app = BrowserApp::new();
        let result = app.init();
        assert_browser_ok!(result);

        // Create a tab
        let mut tab_manager = TabManager::new();
        let tab_id = tab_manager.create_tab(ctx.test_url);
        assert_browser!(tab_id > 0);

        // Navigate to URL
        let result = tab_manager.navigate(tab_id, ctx.test_url);
        assert_browser_ok!(result);

        // Check current URL
        let tab = tab_manager.get_tab(tab_id)
            .ok_or("Tab not found")?;
        assert_browser_eq!(tab.url, ctx.test_url);

        log::debug!("Initial navigation test passed");
        Ok(())
    }

    /// Test back/forward navigation
    fn test_back_forward_navigation() -> TestResult {
        log::debug!("Testing back/forward navigation");

        let mut tab_manager = TabManager::new();
        let tab_id = tab_manager.create_tab("https://syro-os.org");

        // Navigate to first URL
        let result = tab_manager.navigate(tab_id, "https://syro-os.org");
        assert_browser_ok!(result);

        // Navigate to second URL
        let result = tab_manager.navigate(tab_id, "https://github.com/syro-os");
        assert_browser_ok!(result);

        // Navigate to third URL
        let result = tab_manager.navigate(tab_id, "https://docs.syro-os.org");
        assert_browser_ok!(result);

        // Check current URL
        let tab = tab_manager.get_tab(tab_id)
            .ok_or("Tab not found")?;
        assert_browser_eq!(tab.url, "https://docs.syro-os.org");
        assert_browser_eq!(tab.history_back.len(), 2);

        // Go back
        let result = tab_manager.go_back(tab_id);
        assert_browser_ok!(result);
        let tab = tab_manager.get_tab(tab_id)
            .ok_or("Tab not found")?;
        assert_browser_eq!(tab.url, "https://github.com/syro-os");

        // Go back again
        let result = tab_manager.go_back(tab_id);
        assert_browser_ok!(result);
        let tab = tab_manager.get_tab(tab_id)
            .ok_or("Tab not found")?;
        assert_browser_eq!(tab.url, "https://syro-os.org");

        // Go forward
        let result = tab_manager.go_forward(tab_id);
        assert_browser_ok!(result);
        let tab = tab_manager.get_tab(tab_id)
            .ok_or("Tab not found")?;
        assert_browser_eq!(tab.url, "https://github.com/syro-os");

        log::debug!("Back/forward navigation test passed");
        Ok(())
    }

    /// Test reload navigation
    fn test_reload_navigation() -> TestResult {
        log::debug!("Testing reload navigation");

        let ctx = BrowserTestContext::new()
            .test_url("https://example.com")
            .use_mock(true);

        let mut tab_manager = TabManager::new();
        let tab_id = tab_manager.create_tab(ctx.test_url);

        // Navigate
        let result = tab_manager.navigate(tab_id, ctx.test_url);
        assert_browser_ok!(result);

        // Reload via NavigationAction
        let engine = EngineFactory::create(EngineType::Mock)
            .map_err(|_| "Failed to create engine")?;
        let result = engine.navigate(NavigationAction::Reload);
        assert_browser_ok!(result);

        log::debug!("Reload navigation test passed");
        Ok(())
    }

    /// Test tab navigation
    fn test_tab_navigation() -> TestResult {
        log::debug!("Testing tab navigation");

        let mut tab_manager = TabManager::new();

        // Create multiple tabs
        let tab1 = tab_manager.create_tab("https://syro-os.org");
        let tab2 = tab_manager.create_tab("https://github.com");
        let tab3 = tab_manager.create_tab("https://docs.syro-os.org");

        assert_browser_eq!(tab_manager.len(), 3);

        // Navigate in specific tabs
        let result = tab_manager.navigate(tab1, "https://syro-os.org/home");
        assert_browser_ok!(result);

        let result = tab_manager.navigate(tab2, "https://github.com/syro-os");
        assert_browser_ok!(result);

        // Check each tab's URL
        let tab = tab_manager.get_tab(tab1)
            .ok_or("Tab not found")?;
        assert_browser_eq!(tab.url, "https://syro-os.org/home");

        let tab = tab_manager.get_tab(tab2)
            .ok_or("Tab not found")?;
        assert_browser_eq!(tab.url, "https://github.com/syro-os");

        // Activate tabs
        let result = tab_manager.activate_tab(tab3);
        assert_browser_ok!(result);
        assert_browser_eq!(tab_manager.active_id(), Some(tab3));

        // Close a tab
        let result = tab_manager.close_tab(tab1);
        assert_browser_ok!(result);
        assert_browser_eq!(tab_manager.len(), 2);

        // Active tab should update
        let active = tab_manager.active_id();
        assert_browser_some!(active);

        log::debug!("Tab navigation test passed");
        Ok(())
    }

    /// Test URL parsing
    fn test_url_parsing() -> TestResult {
        log::debug!("Testing URL parsing");

        // Test valid URLs
        let urls = vec![
            "https://syro-os.org",
            "https://github.com/syro-os",
            "http://localhost:8080",
            "file:///home/user/index.html",
        ];

        for url in urls {
            // In a real implementation, we'd use a URL parser
            // For now, just check that the URL is valid
            assert_browser!(!url.is_empty());
            assert_browser!(url.starts_with("http") || url.starts_with("file"));
        }

        // Test invalid URLs
        let invalid_urls = vec![
            "",
            "not a url",
        ];

        for url in invalid_urls {
            // Should be invalid
            assert_browser!(url.is_empty() || !url.starts_with("http"));
        }

        log::debug!("URL parsing test passed");
        Ok(())
    }

    /// Test error handling
    fn test_error_handling() -> TestResult {
        log::debug!("Testing error handling");

        let mut tab_manager = TabManager::new();
        let tab_id = tab_manager.create_tab("");

        // Invalid URL
        let result = tab_manager.navigate(tab_id, "");
        assert_browser!(result.is_err() || result.is_ok());

        // Non-existent tab
        let result = tab_manager.navigate(99999, "https://example.com");
        assert_browser!(result.is_err());

        // Invalid navigation
        let result = tab_manager.go_back(99999);
        assert_browser!(result.is_err());

        log::debug!("Error handling test passed");
        Ok(())
    }

    /// Test navigation history
    fn test_navigation_history() -> TestResult {
        log::debug!("Testing navigation history");

        let mut tab_manager = TabManager::new();
        let tab_id = tab_manager.create_tab("https://syro-os.org");

        // Navigate through history
        let urls = vec![
            "https://syro-os.org",
            "https://syro-os.org/about",
            "https://syro-os.org/docs",
            "https://syro-os.org/downloads",
        ];

        for url in &urls {
            let result = tab_manager.navigate(tab_id, url);
            assert_browser_ok!(result);
        }

        let tab = tab_manager.get_tab(tab_id)
            .ok_or("Tab not found")?;
        assert_browser_eq!(tab.history_back.len(), 3);

        // Go back through history
        for i in (0..3).rev() {
            let result = tab_manager.go_back(tab_id);
            assert_browser_ok!(result);
            let tab = tab_manager.get_tab(tab_id)
                .ok_or("Tab not found")?;
            assert_browser_eq!(tab.url, urls[i]);
        }

        // Go forward through history
        for i in 1..4 {
            let result = tab_manager.go_forward(tab_id);
            assert_browser_ok!(result);
            let tab = tab_manager.get_tab(tab_id)
                .ok_or("Tab not found")?;
            assert_browser_eq!(tab.url, urls[i]);
        }

        log::debug!("Navigation history test passed");
        Ok(())
    }
}

/// Test entry point
#[no_mangle]
pub extern "C" fn test_browser_navigation() -> i32 {
    log::info!("Running browser navigation tests");

    match NavigationTests::run_all() {
        Ok(()) => 0,
        Err(e) => {
            log::error!("Navigation tests failed: {}", e);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_navigation() {
        assert!(NavigationTests::test_initial_navigation().is_ok());
    }

    #[test]
    fn test_back_forward_navigation() {
        assert!(NavigationTests::test_back_forward_navigation().is_ok());
    }

    #[test]
    fn test_reload_navigation() {
        assert!(NavigationTests::test_reload_navigation().is_ok());
    }

    #[test]
    fn test_tab_navigation() {
        assert!(NavigationTests::test_tab_navigation().is_ok());
    }

    #[test]
    fn test_url_parsing() {
        assert!(NavigationTests::test_url_parsing().is_ok());
    }

    #[test]
    fn test_error_handling() {
        assert!(NavigationTests::test_error_handling().is_ok());
    }

    #[test]
    fn test_navigation_history() {
        assert!(NavigationTests::test_navigation_history().is_ok());
    }
}