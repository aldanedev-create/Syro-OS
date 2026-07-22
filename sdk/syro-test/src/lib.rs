//! Syro OS Testing SDK
//!
//! This crate provides testing utilities for Syro OS applications including:
//! - Assertions
//! - Test mocks
//! - Test fixtures
//! - Test runners
//! - Test reporting
//! - Integration testing support

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

// Re-export SDK types
pub use syro_sdk::{SdkResult, SdkError};

/// Test version
pub const TEST_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Test initialization state
static TEST_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the test SDK
pub fn init() -> Result<(), TestError> {
    if TEST_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    TEST_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Test SDK initialized");
    Ok(())
}

/// Shutdown the test SDK
pub fn shutdown() {
    if !TEST_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    TEST_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Test SDK shutdown");
}

/// Check if the test SDK is initialized
pub fn is_initialized() -> bool {
    TEST_INITIALIZED.load(Ordering::Acquire)
}

/// Test error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// Test failed
    TestFailed,
    /// Assertion failed
    AssertionFailed,
    /// Test not found
    NotFound,
    /// Invalid argument
    InvalidArgument,
    /// Out of memory
    OutOfMemory,
    /// Timeout
    Timeout,
    /// Not implemented
    NotImplemented,
}

impl core::fmt::Display for TestError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Test SDK not initialized"),
            Self::AlreadyInitialized => write!(f, "Test SDK already initialized"),
            Self::TestFailed => write!(f, "Test failed"),
            Self::AssertionFailed => write!(f, "Assertion failed"),
            Self::NotFound => write!(f, "Test not found"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::Timeout => write!(f, "Test timeout"),
            Self::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

/// Test result type
pub type TestResult<T> = core::result::Result<T, TestError>;

/// Convert TestError to SdkError
impl From<TestError> for syro_sdk::SdkError {
    fn from(err: TestError) -> Self {
        match err {
            TestError::NotInitialized => syro_sdk::SdkError::NotInitialized,
            TestError::AlreadyInitialized => syro_sdk::SdkError::AlreadyInitialized,
            TestError::TestFailed => syro_sdk::SdkError::InvalidState,
            TestError::AssertionFailed => syro_sdk::SdkError::InvalidState,
            TestError::NotFound => syro_sdk::SdkError::ServiceNotFound,
            TestError::InvalidArgument => syro_sdk::SdkError::InvalidArgument,
            TestError::OutOfMemory => syro_sdk::SdkError::OutOfMemory,
            TestError::Timeout => syro_sdk::SdkError::InvalidState,
            TestError::NotImplemented => syro_sdk::SdkError::NotImplemented,
        }
    }
}

// ============================================================================
// Assertions
// ============================================================================

/// Assert that a condition is true
#[macro_export]
macro_rules! assert {
    ($cond:expr) => {
        if !$cond {
            $crate::assertion_failed("assertion failed", file!(), line!(), column!());
        }
    };
    ($cond:expr, $($arg:tt)*) => {
        if !$cond {
            $crate::assertion_failed(&format!($($arg)*), file!(), line!(), column!());
        }
    };
}

/// Assert that two values are equal
#[macro_export]
macro_rules! assert_eq {
    ($left:expr, $right:expr) => {
        if $left != $right {
            $crate::assertion_failed(
                &format!("assertion failed: left != right (left: {:?}, right: {:?})", $left, $right),
                file!(),
                line!(),
                column!()
            );
        }
    };
    ($left:expr, $right:expr, $($arg:tt)*) => {
        if $left != $right {
            $crate::assertion_failed(
                &format!("{} (left: {:?}, right: {:?})", format!($($arg)*), $left, $right),
                file!(),
                line!(),
                column!()
            );
        }
    };
}

/// Assert that two values are not equal
#[macro_export]
macro_rules! assert_ne {
    ($left:expr, $right:expr) => {
        if $left == $right {
            $crate::assertion_failed(
                &format!("assertion failed: left == right (left: {:?}, right: {:?})", $left, $right),
                file!(),
                line!(),
                column!()
            );
        }
    };
    ($left:expr, $right:expr, $($arg:tt)*) => {
        if $left == $right {
            $crate::assertion_failed(
                &format!("{} (left: {:?}, right: {:?})", format!($($arg)*), $left, $right),
                file!(),
                line!(),
                column!()
            );
        }
    };
}

/// Assert that a value is true
#[macro_export]
macro_rules! assert_true {
    ($value:expr) => {
        $crate::assert!($value)
    };
    ($value:expr, $($arg:tt)*) => {
        $crate::assert!($value, $($arg)*)
    };
}

/// Assert that a value is false
#[macro_export]
macro_rules! assert_false {
    ($value:expr) => {
        $crate::assert!(!$value)
    };
    ($value:expr, $($arg:tt)*) => {
        $crate::assert!(!$value, $($arg)*)
    };
}

/// Assert that a value is None
#[macro_export]
macro_rules! assert_none {
    ($value:expr) => {
        $crate::assert!($value.is_none())
    };
    ($value:expr, $($arg:tt)*) => {
        $crate::assert!($value.is_none(), $($arg)*)
    };
}

/// Assert that a value is Some
#[macro_export]
macro_rules! assert_some {
    ($value:expr) => {
        $crate::assert!($value.is_some())
    };
    ($value:expr, $($arg:tt)*) => {
        $crate::assert!($value.is_some(), $($arg)*)
    };
}

/// Assert that a value is Ok
#[macro_export]
macro_rules! assert_ok {
    ($value:expr) => {
        $crate::assert!($value.is_ok())
    };
    ($value:expr, $($arg:tt)*) => {
        $crate::assert!($value.is_ok(), $($arg)*)
    };
}

/// Assert that a value is Err
#[macro_export]
macro_rules! assert_err {
    ($value:expr) => {
        $crate::assert!($value.is_err())
    };
    ($value:expr, $($arg:tt)*) => {
        $crate::assert!($value.is_err(), $($arg)*)
    };
}

/// Panic on assertion failure
pub fn assertion_failed(message: &str, file: &str, line: u32, column: u32) -> ! {
    log::error!("Assertion failed: {}", message);
    log::error!("  at {}:{}:{}", file, line, column);
    panic!("Assertion failed: {}", message);
}

// ============================================================================
// Test Case
// ============================================================================

/// Test function type
pub type TestFn = Box<dyn Fn() -> TestResult<()> + Send + Sync>;

/// Test case
#[derive(Clone)]
pub struct TestCase {
    /// Test name
    pub name: String,
    /// Test description
    pub description: String,
    /// Test function
    pub function: TestFn,
    /// Expected to fail
    pub should_fail: bool,
    /// Timeout in milliseconds
    pub timeout: u64,
}

impl TestCase {
    /// Create a new test case
    pub fn new(name: &str, function: TestFn) -> Self {
        Self {
            name: name.to_string(),
            description: String::new(),
            function,
            should_fail: false,
            timeout: 30000,
        }
    }

    /// Set the description
    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Mark as expected to fail
    pub fn should_fail(mut self, should_fail: bool) -> Self {
        self.should_fail = should_fail;
        self
    }

    /// Set the timeout
    pub fn timeout(mut self, timeout: u64) -> Self {
        self.timeout = timeout;
        self
    }
}

impl fmt::Debug for TestCase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TestCase")
            .field("name", &self.name)
            .field("description", &self.description)
            .field("should_fail", &self.should_fail)
            .field("timeout", &self.timeout)
            .finish()
    }
}

// ============================================================================
// Test Suite
// ============================================================================

/// Test suite
pub struct TestSuite {
    /// Suite name
    name: String,
    /// Test cases
    tests: Vec<TestCase>,
    /// Setup function
    setup: Option<TestFn>,
    /// Teardown function
    teardown: Option<TestFn>,
    /// Test count
    test_count: AtomicUsize,
    /// Pass count
    pass_count: AtomicUsize,
    /// Fail count
    fail_count: AtomicUsize,
}

impl TestSuite {
    /// Create a new test suite
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            tests: Vec::new(),
            setup: None,
            teardown: None,
            test_count: AtomicUsize::new(0),
            pass_count: AtomicUsize::new(0),
            fail_count: AtomicUsize::new(0),
        }
    }

    /// Add a test case
    pub fn add_test(&mut self, test: TestCase) {
        self.tests.push(test);
    }

    /// Add a test with a function
    pub fn test<F>(&mut self, name: &str, f: F)
    where
        F: Fn() -> TestResult<()> + Send + Sync + 'static,
    {
        self.add_test(TestCase::new(name, Box::new(f)));
    }

    /// Add a test that should fail
    pub fn test_should_fail<F>(&mut self, name: &str, f: F)
    where
        F: Fn() -> TestResult<()> + Send + Sync + 'static,
    {
        self.add_test(TestCase::new(name, Box::new(f)).should_fail(true));
    }

    /// Set the setup function
    pub fn setup<F>(&mut self, f: F)
    where
        F: Fn() -> TestResult<()> + Send + Sync + 'static,
    {
        self.setup = Some(Box::new(f));
    }

    /// Set the teardown function
    pub fn teardown<F>(&mut self, f: F)
    where
        F: Fn() -> TestResult<()> + Send + Sync + 'static,
    {
        self.teardown = Some(Box::new(f));
    }

    /// Run the test suite
    pub fn run(&self) -> TestResult<()> {
        log::info!("Running test suite: {}", self.name);
        log::info!("Tests: {}", self.tests.len());

        // Run setup
        if let Some(setup) = &self.setup {
            if let Err(e) = setup() {
                log::error!("Setup failed: {:?}", e);
                return Err(TestError::TestFailed);
            }
        }

        // Run tests
        for test in &self.tests {
            self.run_test(test)?;
        }

        // Run teardown
        if let Some(teardown) = &self.teardown {
            let _ = teardown();
        }

        // Report results
        self.print_report();

        if self.fail_count.load(Ordering::Acquire) > 0 {
            return Err(TestError::TestFailed);
        }

        Ok(())
    }

    /// Run a single test
    fn run_test(&self, test: &TestCase) -> TestResult<()> {
        self.test_count.fetch_add(1, Ordering::SeqCst);

        log::info!("Running test: {}", test.name);

        let start = crate::syscall::user::clock_get(0).unwrap_or(0);

        // Run the test
        let result = (test.function)();

        let elapsed = crate::syscall::user::clock_get(0).unwrap_or(0).saturating_sub(start);

        match result {
            Ok(_) => {
                if test.should_fail {
                    log::warn!("Test {} passed but was expected to fail", test.name);
                    self.fail_count.fetch_add(1, Ordering::SeqCst);
                    return Err(TestError::TestFailed);
                }
                self.pass_count.fetch_add(1, Ordering::SeqCst);
                log::info!("Test {} passed ({}ms)", test.name, elapsed / 1_000_000);
            }
            Err(e) => {
                if test.should_fail {
                    self.pass_count.fetch_add(1, Ordering::SeqCst);
                    log::info!("Test {} failed as expected ({}ms)", test.name, elapsed / 1_000_000);
                } else {
                    log::error!("Test {} failed: {:?}", test.name, e);
                    self.fail_count.fetch_add(1, Ordering::SeqCst);
                    return Err(TestError::TestFailed);
                }
            }
        }

        Ok(())
    }

    /// Print the test report
    fn print_report(&self) {
        let total = self.test_count.load(Ordering::Acquire);
        let passed = self.pass_count.load(Ordering::Acquire);
        let failed = self.fail_count.load(Ordering::Acquire);

        log::info!("");
        log::info!("Test Report: {}", self.name);
        log::info!("  Total: {}", total);
        log::info!("  Passed: {}", passed);
        log::info!("  Failed: {}", failed);
        log::info!("  Pass Rate: {:.1}%", (passed as f64 / total as f64) * 100.0);
    }

    /// Get the test count
    pub fn test_count(&self) -> usize {
        self.tests.len()
    }

    /// Get the pass count
    pub fn pass_count(&self) -> usize {
        self.pass_count.load(Ordering::Acquire)
    }

    /// Get the fail count
    pub fn fail_count(&self) -> usize {
        self.fail_count.load(Ordering::Acquire)
    }
}

// ============================================================================
// Test Runner
// ============================================================================

/// Test runner
pub struct TestRunner {
    /// Test suites
    suites: Vec<TestSuite>,
    /// Verbose flag
    verbose: bool,
}

impl TestRunner {
    /// Create a new test runner
    pub fn new() -> Self {
        Self {
            suites: Vec::new(),
            verbose: false,
        }
    }

    /// Add a test suite
    pub fn add_suite(&mut self, suite: TestSuite) {
        self.suites.push(suite);
    }

    /// Set verbose mode
    pub fn verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }

    /// Run all test suites
    pub fn run(&self) -> TestResult<()> {
        log::info!("Running test runner");

        for suite in &self.suites {
            if let Err(e) = suite.run() {
                if self.verbose {
                    log::error!("Suite {} failed: {:?}", suite.name, e);
                }
                return Err(e);
            }
        }

        log::info!("All tests passed!");
        Ok(())
    }
}

impl Default for TestRunner {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Test Fixtures
// ============================================================================

/// Test fixture for setting up test data
pub struct TestFixture<T> {
    /// Fixture data
    data: Option<T>,
    /// Setup function
    setup_fn: Option<Box<dyn Fn() -> T + Send + Sync>>,
    /// Teardown function
    teardown_fn: Option<Box<dyn Fn(&mut T) + Send + Sync>>,
}

impl<T> TestFixture<T> {
    /// Create a new test fixture
    pub fn new() -> Self {
        Self {
            data: None,
            setup_fn: None,
            teardown_fn: None,
        }
    }

    /// Set the setup function
    pub fn setup<F>(mut self, f: F) -> Self
    where
        F: Fn() -> T + Send + Sync + 'static,
    {
        self.setup_fn = Some(Box::new(f));
        self
    }

    /// Set the teardown function
    pub fn teardown<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut T) + Send + Sync + 'static,
    {
        self.teardown_fn = Some(Box::new(f));
        self
    }

    /// Run the fixture
    pub fn run<F, R>(&mut self, f: F) -> TestResult<R>
    where
        F: FnOnce(&mut T) -> TestResult<R>,
    {
        // Setup
        if let Some(setup_fn) = &self.setup_fn {
            self.data = Some(setup_fn());
        }

        // Run the test
        let result = if let Some(data) = &mut self.data {
            f(data)
        } else {
            Err(TestError::NotFound)
        };

        // Teardown
        if let Some(teardown_fn) = &self.teardown_fn {
            if let Some(data) = &mut self.data {
                teardown_fn(data);
            }
        }

        result
    }

    /// Get the fixture data
    pub fn data(&self) -> Option<&T> {
        self.data.as_ref()
    }

    /// Get the fixture data (mutable)
    pub fn data_mut(&mut self) -> Option<&mut T> {
        self.data.as_mut()
    }
}

impl<T> Default for TestFixture<T> {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Test Mocks
// ============================================================================

/// Mock object for testing
pub struct Mock<T> {
    /// Mock data
    data: T,
    /// Call count
    call_count: AtomicUsize,
    /// Expected calls
    expected_calls: usize,
}

impl<T> Mock<T> {
    /// Create a new mock
    pub fn new(data: T) -> Self {
        Self {
            data,
            call_count: AtomicUsize::new(0),
            expected_calls: 0,
        }
    }

    /// Set expected call count
    pub fn expect_calls(mut self, count: usize) -> Self {
        self.expected_calls = count;
        self
    }

    /// Record a call
    pub fn record_call(&self) {
        self.call_count.fetch_add(1, Ordering::SeqCst);
    }

    /// Get the call count
    pub fn call_count(&self) -> usize {
        self.call_count.load(Ordering::Acquire)
    }

    /// Verify the mock
    pub fn verify(&self) -> TestResult<()> {
        let actual = self.call_count();
        if self.expected_calls > 0 && actual != self.expected_calls {
            return Err(TestError::AssertionFailed);
        }
        Ok(())
    }

    /// Get the mock data
    pub fn data(&self) -> &T {
        &self.data
    }

    /// Get the mock data (mutable)
    pub fn data_mut(&mut self) -> &mut T {
        &mut self.data
    }
}

// ============================================================================
// Integration Test Support
// ============================================================================

/// Integration test configuration
#[derive(Debug, Clone)]
pub struct IntegrationTestConfig {
    /// Test timeout in milliseconds
    pub timeout: u64,
    /// Retry count
    pub retries: u32,
    /// Retry delay in milliseconds
    pub retry_delay: u64,
    /// Environment variables
    pub env: alloc::collections::BTreeMap<String, String>,
}

impl Default for IntegrationTestConfig {
    fn default() -> Self {
        Self {
            timeout: 60000,
            retries: 3,
            retry_delay: 1000,
            env: alloc::collections::BTreeMap::new(),
        }
    }
}

/// Integration test helper
pub struct IntegrationTest {
    /// Test name
    name: String,
    /// Test configuration
    config: IntegrationTestConfig,
}

impl IntegrationTest {
    /// Create a new integration test
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            config: IntegrationTestConfig::default(),
        }
    }

    /// Set the timeout
    pub fn timeout(mut self, timeout: u64) -> Self {
        self.config.timeout = timeout;
        self
    }

    /// Set retries
    pub fn retries(mut self, retries: u32) -> Self {
        self.config.retries = retries;
        self
    }

    /// Set retry delay
    pub fn retry_delay(mut self, delay: u64) -> Self {
        self.config.retry_delay = delay;
        self
    }

    /// Add environment variable
    pub fn env(mut self, key: &str, value: &str) -> Self {
        self.config.env.insert(key.to_string(), value.to_string());
        self
    }

    /// Run the integration test
    pub fn run<F>(&self, f: F) -> TestResult<()>
    where
        F: Fn() -> TestResult<()>,
    {
        let start = crate::syscall::user::clock_get(0).unwrap_or(0);
        let mut attempts = 0;

        loop {
            attempts += 1;
            let result = f();

            match result {
                Ok(()) => {
                    let elapsed = crate::syscall::user::clock_get(0).unwrap_or(0).saturating_sub(start);
                    log::info!("Integration test {} passed ({}ms)", self.name, elapsed / 1_000_000);
                    return Ok(());
                }
                Err(e) => {
                    if attempts >= self.config.retries {
                        let elapsed = crate::syscall::user::clock_get(0).unwrap_or(0).saturating_sub(start);
                        log::error!("Integration test {} failed after {} attempts ({}ms): {:?}",
                            self.name, attempts, elapsed / 1_000_000, e);
                        return Err(TestError::TestFailed);
                    }
                    log::warn!("Integration test {} failed attempt {}/{}: {:?}",
                        self.name, attempts, self.config.retries, e);
                    syro_std::thread::sleep(self.config.retry_delay);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assertions() {
        assert!(true);
        assert_eq!(1, 1);
        assert_ne!(1, 2);
        assert_true!(true);
        assert_false!(false);

        let option: Option<i32> = None;
        assert_none!(option);

        let option = Some(1);
        assert_some!(option);

        let result: Result<i32, ()> = Ok(1);
        assert_ok!(result);

        let result: Result<i32, ()> = Err(());
        assert_err!(result);
    }

    #[test]
    fn test_test_suite() {
        let mut suite = TestSuite::new("Test Suite");

        suite.test("passing test", || {
            Ok(())
        });

        suite.test_should_fail("failing test", || {
            Err(TestError::TestFailed)
        });

        let result = suite.run();
        assert!(result.is_ok());

        assert_eq!(suite.test_count(), 2);
        assert_eq!(suite.pass_count(), 2);
        assert_eq!(suite.fail_count(), 0);
    }

    #[test]
    fn test_test_runner() {
        let mut runner = TestRunner::new();

        let mut suite1 = TestSuite::new("Suite 1");
        suite1.test("test 1", || Ok(()));
        runner.add_suite(suite1);

        let mut suite2 = TestSuite::new("Suite 2");
        suite2.test("test 2", || Ok(()));
        runner.add_suite(suite2);

        let result = runner.run();
        assert!(result.is_ok());
    }

    #[test]
    fn test_test_fixture() {
        let mut fixture = TestFixture::new()
            .setup(|| 42)
            .teardown(|data| {
                *data = 0;
            });

        let result = fixture.run(|data| {
            assert_eq!(*data, 42);
            Ok(())
        });

        assert!(result.is_ok());
        assert_eq!(fixture.data(), Some(&0));
    }

    #[test]
    fn test_mock() {
        let mock = Mock::new(42).expect_calls(1);
        mock.record_call();

        let result = mock.verify();
        assert!(result.is_ok());
        assert_eq!(mock.call_count(), 1);
        assert_eq!(*mock.data(), 42);
    }

    #[test]
    fn test_integration_test() {
        let test = IntegrationTest::new("integration test")
            .timeout(5000)
            .retries(2)
            .retry_delay(100)
            .env("TEST_ENV", "test_value");

        let result = test.run(|| {
            Ok(())
        });

        assert!(result.is_ok());
    }
}