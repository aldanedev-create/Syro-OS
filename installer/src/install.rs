//! Installation management for the installer

use alloc::string::String;
use alloc::vec::Vec;

/// Installation step
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallStep {
    /// Welcome screen
    Welcome,
    /// Language selection
    Language,
    /// Disk selection
    Disk,
    /// Partitioning
    Partition,
    /// User creation
    User,
    /// Summary
    Summary,
    /// Installation
    Install,
    /// Complete
    Complete,
}

impl InstallStep {
    /// Get the step name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Welcome => "Welcome",
            Self::Language => "Language",
            Self::Disk => "Disk Selection",
            Self::Partition => "Partition",
            Self::User => "User Setup",
            Self::Summary => "Summary",
            Self::Install => "Install",
            Self::Complete => "Complete",
        }
    }

    /// Get the next step
    pub fn next(&self) -> Self {
        match self {
            Self::Welcome => Self::Language,
            Self::Language => Self::Disk,
            Self::Disk => Self::Partition,
            Self::Partition => Self::User,
            Self::User => Self::Summary,
            Self::Summary => Self::Install,
            Self::Install => Self::Complete,
            Self::Complete => Self::Complete,
        }
    }

    /// Get the previous step
    pub fn prev(&self) -> Self {
        match self {
            Self::Welcome => Self::Welcome,
            Self::Language => Self::Welcome,
            Self::Disk => Self::Language,
            Self::Partition => Self::Disk,
            Self::User => Self::Partition,
            Self::Summary => Self::User,
            Self::Install => Self::Summary,
            Self::Complete => Self::Summary,
        }
    }

    /// Get all steps
    pub fn all() -> Vec<Self> {
        vec![
            Self::Welcome,
            Self::Language,
            Self::Disk,
            Self::Partition,
            Self::User,
            Self::Summary,
            Self::Install,
            Self::Complete,
        ]
    }

    /// Get the step index
    pub fn index(&self) -> usize {
        Self::all().iter().position(|s| s == self).unwrap_or(0)
    }

    /// Get the total number of steps
    pub fn total() -> usize {
        Self::all().len()
    }
}

/// Installation configuration
#[derive(Debug, Clone)]
pub struct InstallConfig {
    /// Language
    pub language: String,
    /// Timezone
    pub timezone: String,
    /// Keyboard layout
    pub keyboard: String,
    /// Username
    pub username: String,
    /// Password (hashed)
    pub password: String,
    /// Hostname
    pub hostname: String,
    /// Installation disk
    pub disk: String,
    /// Partition scheme
    pub partition_scheme: PartitionScheme,
    /// Bootloader
    pub bootloader: BootloaderType,
    /// Encryption
    pub encryption: bool,
    /// LUKS password
    pub luks_password: String,
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            language: "en-US".to_string(),
            timezone: "UTC".to_string(),
            keyboard: "us".to_string(),
            username: "user".to_string(),
            password: String::new(),
            hostname: "syro".to_string(),
            disk: String::new(),
            partition_scheme: PartitionScheme::Default,
            bootloader: BootloaderType::Limine,
            encryption: false,
            luks_password: String::new(),
        }
    }
}

/// Partition scheme
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionScheme {
    /// Default scheme (EFI, swap, root, home)
    Default,
    /// Single partition (everything in one)
    Single,
    /// Custom (user defined)
    Custom,
}

/// Bootloader type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootloaderType {
    /// Limine bootloader
    Limine,
    /// GRUB bootloader
    Grub,
    /// Custom bootloader
    Custom,
}

/// Installation manager
pub struct InstallManager;

impl InstallManager {
    /// Validate installation configuration
    pub fn validate_config(config: &InstallConfig) -> Result<(), &'static str> {
        if config.username.is_empty() {
            return Err("Username is required");
        }

        if config.username.len() < 3 {
            return Err("Username must be at least 3 characters");
        }

        if config.hostname.is_empty() {
            return Err("Hostname is required");
        }

        if config.disk.is_empty() {
            return Err("No disk selected");
        }

        if config.password.is_empty() {
            return Err("Password is required");
        }

        if config.password.len() < 6 {
            return Err("Password must be at least 6 characters");
        }

        Ok(())
    }

    /// Check system requirements
    pub fn check_requirements() -> Result<(), &'static str> {
        // TODO: Check CPU, RAM, disk space requirements
        Ok(())
    }

    /// Get installation summary
    pub fn get_summary(config: &InstallConfig) -> String {
        format!(
            "Installation Summary:\n\n\
            Language: {}\n\
            Timezone: {}\n\
            Keyboard: {}\n\
            Username: {}\n\
            Hostname: {}\n\
            Disk: {}\n\
            Partition Scheme: {:?}\n\
            Bootloader: {:?}\n\
            Encryption: {}\n",
            config.language,
            config.timezone,
            config.keyboard,
            config.username,
            config.hostname,
            config.disk,
            config.partition_scheme,
            config.bootloader,
            if config.encryption { "Enabled" } else { "Disabled" }
        )
    }

    /// Get estimated installation time
    pub fn estimated_time() -> u32 {
        // In minutes
        10
    }

    /// Get required disk space
    pub fn required_space() -> u64 {
        // In bytes (minimum 8 GB)
        8 * 1024 * 1024 * 1024
    }
}

/// Installation status
#[derive(Debug, Clone)]
pub struct InstallStatus {
    /// Current step
    pub step: InstallStep,
    /// Progress percentage (0-100)
    pub progress: u8,
    /// Current operation
    pub operation: String,
    /// Time elapsed in seconds
    pub elapsed: u64,
    /// Estimated time remaining in seconds
    pub estimated_remaining: u64,
    /// Error message (if any)
    pub error: Option<String>,
}

impl InstallStatus {
    /// Create a new installation status
    pub fn new() -> Self {
        Self {
            step: InstallStep::Welcome,
            progress: 0,
            operation: "Ready".to_string(),
            elapsed: 0,
            estimated_remaining: 0,
            error: None,
        }
    }
}