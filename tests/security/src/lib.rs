//! Security tests for Syro OS
//!
//! This crate contains security tests for capabilities, permissions,
//! and security policies.

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

/// Test result type
pub type TestResult = core::result::Result<(), &'static str>;

/// Test function type
pub type TestFn = fn() -> TestResult;

/// Security test suite
pub struct SecurityTestSuite {
    /// Suite name
    pub name: &'static str,
    /// Test functions
    pub tests: &'static [(&'static str, TestFn)],
}

impl SecurityTestSuite {
    /// Run all tests in the suite
    pub fn run(&self) -> usize {
        let mut passed = 0;
        let mut failed = 0;

        log::info!("Running security test suite: {}", self.name);
        log::info!("{} tests total", self.tests.len());

        for (name, test_fn) in self.tests {
            log::debug!("Running test: {}", name);
            match test_fn() {
                Ok(()) => {
                    passed += 1;
                    log::info!("✅ {} passed", name);
                }
                Err(e) => {
                    failed += 1;
                    log::error!("❌ {} failed: {}", name, e);
                }
            }
        }

        log::info!("Results: {} passed, {} failed", passed, failed);
        failed
    }

    /// Run a single test by name
    pub fn run_test(&self, name: &str) -> Option<TestResult> {
        for (test_name, test_fn) in self.tests {
            if *test_name == name {
                return Some(test_fn());
            }
        }
        None
    }

    /// Get all test names
    pub fn test_names(&self) -> Vec<&str> {
        self.tests.iter().map(|(name, _)| *name).collect()
    }
}

/// Security test runner
pub struct SecurityTestRunner {
    suites: Vec<SecurityTestSuite>,
}

impl SecurityTestRunner {
    /// Create a new security test runner
    pub const fn new() -> Self {
        Self {
            suites: Vec::new(),
        }
    }

    /// Add a test suite
    pub fn add_suite(&mut self, suite: SecurityTestSuite) {
        self.suites.push(suite);
    }

    /// Run all test suites
    pub fn run_all(&self) -> usize {
        let mut total_failed = 0;

        for suite in &self.suites {
            total_failed += suite.run();
        }

        total_failed
    }

    /// Run a specific suite
    pub fn run_suite(&self, name: &str) -> Option<usize> {
        for suite in &self.suites {
            if suite.name == name {
                return Some(suite.run());
            }
        }
        None
    }

    /// Run a specific test
    pub fn run_test(&self, suite_name: &str, test_name: &str) -> Option<TestResult> {
        for suite in &self.suites {
            if suite.name == suite_name {
                return suite.run_test(test_name);
            }
        }
        None
    }

    /// Get all suite names
    pub fn suite_names(&self) -> Vec<&str> {
        self.suites.iter().map(|s| s.name).collect()
    }
}

/// Security test context
pub struct SecurityTestContext {
    /// Test user ID
    pub uid: u32,
    /// Test group ID
    pub gid: u32,
    /// Test process ID
    pub pid: u32,
    /// Capabilities to test
    pub capabilities: Vec<&'static str>,
    /// Permissions to test
    pub permissions: Vec<&'static str>,
}

impl SecurityTestContext {
    /// Create a new security test context
    pub fn new() -> Self {
        Self {
            uid: 1000,
            gid: 1000,
            pid: 1,
            capabilities: Vec::new(),
            permissions: Vec::new(),
        }
    }

    /// Set user ID
    pub fn uid(mut self, uid: u32) -> Self {
        self.uid = uid;
        self
    }

    /// Set group ID
    pub fn gid(mut self, gid: u32) -> Self {
        self.gid = gid;
        self
    }

    /// Set process ID
    pub fn pid(mut self, pid: u32) -> Self {
        self.pid = pid;
        self
    }

    /// Add a capability to test
    pub fn capability(mut self, cap: &'static str) -> Self {
        self.capabilities.push(cap);
        self
    }

    /// Add a permission to test
    pub fn permission(mut self, perm: &'static str) -> Self {
        self.permissions.push(perm);
        self
    }
}

impl Default for SecurityTestContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Security test result
#[derive(Debug, Clone)]
pub struct SecurityTestResult {
    /// Test name
    pub name: String,
    /// Passed flag
    pub passed: bool,
    /// Duration in milliseconds
    pub duration_ms: u64,
    /// Error message (if failed)
    pub error: Option<String>,
    /// Security context info
    pub context_info: String,
}

/// Assertion macros for security tests
#[macro_export]
macro_rules! assert_sec {
    ($cond:expr) => {
        if !$cond {
            return Err("assertion failed");
        }
    };
}

#[macro_export]
macro_rules! assert_sec_eq {
    ($left:expr, $right:expr) => {
        if $left != $right {
            return Err("assertion failed: left != right");
        }
    };
}

#[macro_export]
macro_rules! assert_sec_some {
    ($opt:expr) => {
        if $opt.is_none() {
            return Err("assertion failed: option is none");
        }
    };
}

#[macro_export]
macro_rules! assert_sec_ok {
    ($res:expr) => {
        if $res.is_err() {
            return Err("assertion failed: result is error");
        }
    };
}

/// Security test modules
pub mod capabilities;
pub mod permissions;
pub mod audit;
pub mod policy;

/// Include test modules
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runner() {
        let mut runner = SecurityTestRunner::new();
        
        // Add a dummy suite
        runner.add_suite(SecurityTestSuite {
            name: "dummy",
            tests: &[
                ("test1", || Ok(())),
                ("test2", || Err("test failed")),
            ],
        });

        let failed = runner.run_all();
        assert_eq!(failed, 1);
    }
}

/// Panic handler for tests
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    if let Some(location) = info.location() {
        log::error!("Panic at {}:{}:{}", 
            location.file(), 
            location.line(), 
            location.column()
        );
    }
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Out of memory handler
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Out of memory");
}