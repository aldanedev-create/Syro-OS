//! Syro OS Integration Tests
//!
//! This crate contains integration tests for Syro OS components and SDK.
//! Tests verify that components work together correctly.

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

/// Integration test suite
pub struct IntegrationTestSuite {
    /// Suite name
    pub name: &'static str,
    /// Test functions
    pub tests: &'static [(&'static str, TestFn)],
}

impl IntegrationTestSuite {
    /// Run all tests in the suite
    pub fn run(&self) -> usize {
        let mut passed = 0;
        let mut failed = 0;

        log::info!("Running integration test suite: {}", self.name);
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

/// Integration test runner
pub struct IntegrationTestRunner {
    suites: Vec<IntegrationTestSuite>,
}

impl IntegrationTestRunner {
    /// Create a new integration test runner
    pub const fn new() -> Self {
        Self {
            suites: Vec::new(),
        }
    }

    /// Add a test suite
    pub fn add_suite(&mut self, suite: IntegrationTestSuite) {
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

/// Assertion macros for integration tests
#[macro_export]
macro_rules! assert_integration {
    ($cond:expr) => {
        if !$cond {
            return Err("assertion failed");
        }
    };
}

#[macro_export]
macro_rules! assert_integration_eq {
    ($left:expr, $right:expr) => {
        if $left != $right {
            return Err("assertion failed: left != right");
        }
    };
}

#[macro_export]
macro_rules! assert_integration_some {
    ($opt:expr) => {
        if $opt.is_none() {
            return Err("assertion failed: option is none");
        }
    };
}

#[macro_export]
macro_rules! assert_integration_ok {
    ($res:expr) => {
        if $res.is_err() {
            return Err("assertion failed: result is error");
        }
    };
}

/// Test modules
pub mod sdk_services;
pub mod gui_components;
pub mod filesystem;
pub mod networking;

/// Include test modules
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runner() {
        let mut runner = IntegrationTestRunner::new();
        
        // Add a dummy suite
        runner.add_suite(IntegrationTestSuite {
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