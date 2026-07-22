//! Package tests for Syro OS
//!
//! This crate contains tests for package manifests, signatures,
//! and package management.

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

/// Package test suite
pub struct PackageTestSuite {
    /// Suite name
    pub name: &'static str,
    /// Test functions
    pub tests: &'static [(&'static str, TestFn)],
}

impl PackageTestSuite {
    /// Run all tests in the suite
    pub fn run(&self) -> usize {
        let mut passed = 0;
        let mut failed = 0;

        log::info!("Running package test suite: {}", self.name);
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

/// Package test runner
pub struct PackageTestRunner {
    suites: Vec<PackageTestSuite>,
}

impl PackageTestRunner {
    /// Create a new package test runner
    pub const fn new() -> Self {
        Self {
            suites: Vec::new(),
        }
    }

    /// Add a test suite
    pub fn add_suite(&mut self, suite: PackageTestSuite) {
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

/// Package test context
pub struct PackageTestContext {
    /// Test package ID
    pub package_id: &'static str,
    /// Test package name
    pub package_name: &'static str,
    /// Test package version
    pub package_version: &'static str,
    /// Test package type
    pub package_type: &'static str,
    /// Test architecture
    pub architecture: &'static str,
}

impl PackageTestContext {
    /// Create a new package test context
    pub fn new() -> Self {
        Self {
            package_id: "test.package",
            package_name: "Test Package",
            package_version: "1.0.0",
            package_type: "application",
            architecture: "x86_64",
        }
    }

    /// Set package ID
    pub fn package_id(mut self, id: &'static str) -> Self {
        self.package_id = id;
        self
    }

    /// Set package name
    pub fn package_name(mut self, name: &'static str) -> Self {
        self.package_name = name;
        self
    }

    /// Set package version
    pub fn package_version(mut self, version: &'static str) -> Self {
        self.package_version = version;
        self
    }
}

impl Default for PackageTestContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Package test result
#[derive(Debug, Clone)]
pub struct PackageTestResult {
    /// Test name
    pub name: String,
    /// Passed flag
    pub passed: bool,
    /// Duration in milliseconds
    pub duration_ms: u64,
    /// Error message (if failed)
    pub error: Option<String>,
    /// Package info
    pub package_info: String,
}

/// Assertion macros for package tests
#[macro_export]
macro_rules! assert_pkg {
    ($cond:expr) => {
        if !$cond {
            return Err("assertion failed");
        }
    };
}

#[macro_export]
macro_rules! assert_pkg_eq {
    ($left:expr, $right:expr) => {
        if $left != $right {
            return Err("assertion failed: left != right");
        }
    };
}

#[macro_export]
macro_rules! assert_pkg_some {
    ($opt:expr) => {
        if $opt.is_none() {
            return Err("assertion failed: option is none");
        }
    };
}

#[macro_export]
macro_rules! assert_pkg_ok {
    ($res:expr) => {
        if $res.is_err() {
            return Err("assertion failed: result is error");
        }
    };
}

/// Package test modules
pub mod manifest_validation;
pub mod signature_verification;
pub mod package_builder;
pub mod repository;

/// Include test modules
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runner() {
        let mut runner = PackageTestRunner::new();
        
        // Add a dummy suite
        runner.add_suite(PackageTestSuite {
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