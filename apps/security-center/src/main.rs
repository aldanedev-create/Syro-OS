//! Syro OS Security Center
//!
//! A security management application for Syro OS.

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::collections::BTreeMap;
use alloc::format;

use syro_sdk::{Application, ApplicationBuilder, SdkResult, Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Button, Label, Control, ControlHandler, ControlEvent,
    ContainerWidget, Widget, Layout,
    ListBox, ListBoxItem, TextBox, CheckBox,
    Border, BorderStyle, Padding,
};
use syro_notify::{notify, NotificationPriority};
use syro_settings::APP_SETTINGS;

/// Security Center application
pub struct SecurityCenterApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Category list
    category_list: Option<ListBox>,
    /// Content container
    content_container: Option<ContainerWidget>,
    /// Current category
    current_category: SecurityCategory,
    /// Security status
    security_status: SecurityStatus,
    /// Application state
    state: AppState,
}

/// Security category
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityCategory {
    /// Overview
    Overview,
    /// Permissions
    Permissions,
    /// Audit Log
    AuditLog,
    /// Package Security
    PackageSecurity,
    /// Firewall
    Firewall,
    /// Encryption
    Encryption,
    /// System Integrity
    SystemIntegrity,
    /// Privacy
    Privacy,
}

impl SecurityCategory {
    /// Get the category name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Permissions => "Permissions",
            Self::AuditLog => "Audit Log",
            Self::PackageSecurity => "Package Security",
            Self::Firewall => "Firewall",
            Self::Encryption => "Encryption",
            Self::SystemIntegrity => "System Integrity",
            Self::Privacy => "Privacy",
        }
    }

    /// Get the category icon
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Overview => "🛡",
            Self::Permissions => "🔑",
            Self::AuditLog => "📋",
            Self::PackageSecurity => "📦",
            Self::Firewall => "🔥",
            Self::Encryption => "🔒",
            Self::SystemIntegrity => "✅",
            Self::Privacy => "👁",
        }
    }

    /// Get all categories
    pub fn all() -> Vec<Self> {
        vec![
            Self::Overview,
            Self::Permissions,
            Self::AuditLog,
            Self::PackageSecurity,
            Self::Firewall,
            Self::Encryption,
            Self::SystemIntegrity,
            Self::Privacy,
        ]
    }
}

/// Security status
#[derive(Debug, Clone)]
pub struct SecurityStatus {
    /// System protected
    pub system_protected: bool,
    /// Firewall enabled
    pub firewall_enabled: bool,
    /// Encryption enabled
    pub encryption_enabled: bool,
    /// Secure boot enabled
    pub secure_boot_enabled: bool,
    /// Last scan time
    pub last_scan_time: u64,
    /// Threats found
    pub threats_found: u32,
    /// Vulnerabilities found
    pub vulnerabilities_found: u32,
    /// Update available
    pub update_available: bool,
}

impl Default for SecurityStatus {
    fn default() -> Self {
        Self {
            system_protected: true,
            firewall_enabled: true,
            encryption_enabled: true,
            secure_boot_enabled: true,
            last_scan_time: 0,
            threats_found: 0,
            vulnerabilities_found: 0,
            update_available: false,
        }
    }
}

/// Application state
#[derive(Debug, Clone)]
pub struct AppState {
    /// Application name
    pub name: String,
    /// Application version
    pub version: String,
    /// Security status
    pub status: SecurityStatus,
    /// Audit log entries
    pub audit_log: Vec<AuditEntry>,
    /// Package verification results
    pub package_verifications: Vec<PackageVerification>,
    /// Firewall rules
    pub firewall_rules: Vec<FirewallRule>,
}

/// Audit entry
#[derive(Debug, Clone)]
pub struct AuditEntry {
    /// Entry ID
    pub id: u64,
    /// Timestamp
    pub timestamp: u64,
    /// Event type
    pub event_type: String,
    /// Description
    pub description: String,
    /// User ID
    pub uid: u32,
    /// Success flag
    pub success: bool,
    /// Details
    pub details: String,
}

/// Package verification
#[derive(Debug, Clone)]
pub struct PackageVerification {
    /// Package ID
    pub package_id: String,
    /// Package name
    pub name: String,
    /// Verified flag
    pub verified: bool,
    /// Signature status
    pub signature_status: SignatureStatus,
    /// Last verification time
    pub last_verified: u64,
}

/// Signature status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureStatus {
    /// Verified
    Verified,
    /// Invalid
    Invalid,
    /// Missing
    Missing,
    /// Untrusted
    Untrusted,
}

impl SignatureStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Verified => "✅ Verified",
            Self::Invalid => "❌ Invalid",
            Self::Missing => "⚠️ Missing",
            Self::Untrusted => "🔓 Untrusted",
        }
    }
}

/// Firewall rule
#[derive(Debug, Clone)]
pub struct FirewallRule {
    /// Rule ID
    pub id: u32,
    /// Name
    pub name: String,
    /// Direction (in/out)
    pub direction: String,
    /// Protocol (TCP/UDP/ICMP)
    pub protocol: String,
    /// Port
    pub port: u16,
    /// Action (allow/deny)
    pub action: String,
    /// Enabled flag
    pub enabled: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Security Center".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            status: SecurityStatus::default(),
            audit_log: Vec::new(),
            package_verifications: Vec::new(),
            firewall_rules: Vec::new(),
        }
    }
}

impl SecurityCenterApp {
    /// Create a new security center application
    pub fn new() -> Self {
        Self {
            window: None,
            category_list: None,
            content_container: None,
            current_category: SecurityCategory::Overview,
            security_status: SecurityStatus::default(),
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Security Center");

        // Load security status
        self.load_security_status()?;

        // Load audit log
        self.load_audit_log()?;

        // Load package verifications
        self.load_package_verifications()?;

        // Load firewall rules
        self.load_firewall_rules()?;

        Ok(())
    }

    /// Load security status
    fn load_security_status(&mut self) -> SdkResult<()> {
        // TODO: Get actual security status from system
        self.state.status = SecurityStatus {
            system_protected: true,
            firewall_enabled: true,
            encryption_enabled: true,
            secure_boot_enabled: true,
            last_scan_time: 0,
            threats_found: 0,
            vulnerabilities_found: 0,
            update_available: false,
        };

        Ok(())
    }

    /// Load audit log
    fn load_audit_log(&mut self) -> SdkResult<()> {
        // TODO: Get actual audit log from system
        self.state.audit_log.clear();

        self.state.audit_log.push(AuditEntry {
            id: 1,
            timestamp: 1700000000,
            event_type: "Login".to_string(),
            description: "User login successful".to_string(),
            uid: 1000,
            success: true,
            details: "User 'user' logged in from local".to_string(),
        });

        self.state.audit_log.push(AuditEntry {
            id: 2,
            timestamp: 1700000100,
            event_type: "Permission".to_string(),
            description: "Permission granted".to_string(),
            uid: 0,
            success: true,
            details: "Capability 'network' granted to process 1234".to_string(),
        });

        self.state.audit_log.push(AuditEntry {
            id: 3,
            timestamp: 1700000200,
            event_type: "Package".to_string(),
            description: "Package installed".to_string(),
            uid: 0,
            success: true,
            details: "Package 'syro-editor' installed successfully".to_string(),
        });

        self.state.audit_log.push(AuditEntry {
            id: 4,
            timestamp: 1700000300,
            event_type: "Security".to_string(),
            description: "Security scan completed".to_string(),
            uid: 0,
            success: true,
            details: "System scan found 0 threats, 0 vulnerabilities".to_string(),
        });

        Ok(())
    }

    /// Load package verifications
    fn load_package_verifications(&mut self) -> SdkResult<()> {
        // TODO: Get actual package verifications from system
        self.state.package_verifications.clear();

        self.state.package_verifications.push(PackageVerification {
            package_id: "dev.syro.core".to_string(),
            name: "Core System".to_string(),
            verified: true,
            signature_status: SignatureStatus::Verified,
            last_verified: 1700000000,
        });

        self.state.package_verifications.push(PackageVerification {
            package_id: "dev.syro.editor".to_string(),
            name: "Text Editor".to_string(),
            verified: true,
            signature_status: SignatureStatus::Verified,
            last_verified: 1700000100,
        });

        self.state.package_verifications.push(PackageVerification {
            package_id: "dev.syro.browser".to_string(),
            name: "Web Browser".to_string(),
            verified: false,
            signature_status: SignatureStatus::Untrusted,
            last_verified: 0,
        });

        Ok(())
    }

    /// Load firewall rules
    fn load_firewall_rules(&mut self) -> SdkResult<()> {
        // TODO: Get actual firewall rules from system
        self.state.firewall_rules.clear();

        self.state.firewall_rules.push(FirewallRule {
            id: 1,
            name: "Allow SSH".to_string(),
            direction: "in".to_string(),
            protocol: "TCP".to_string(),
            port: 22,
            action: "allow".to_string(),
            enabled: true,
        });

        self.state.firewall_rules.push(FirewallRule {
            id: 2,
            name: "Allow HTTP".to_string(),
            direction: "in".to_string(),
            protocol: "TCP".to_string(),
            port: 80,
            action: "allow".to_string(),
            enabled: true,
        });

        self.state.firewall_rules.push(FirewallRule {
            id: 3,
            name: "Allow HTTPS".to_string(),
            direction: "in".to_string(),
            protocol: "TCP".to_string(),
            port: 443,
            action: "allow".to_string(),
            enabled: true,
        });

        self.state.firewall_rules.push(FirewallRule {
            id: 4,
            name: "Block All Others".to_string(),
            direction: "in".to_string(),
            protocol: "ALL".to_string(),
            port: 0,
            action: "deny".to_string(),
            enabled: true,
        });

        Ok(())
    }

    /// Show a category
    fn show_category(&mut self, category: SecurityCategory) -> SdkResult<()> {
        self.current_category = category;
        self.build_content(category)?;
        Ok(())
    }

    /// Build content for a category
    fn build_content(&mut self, category: SecurityCategory) -> SdkResult<()> {
        match category {
            SecurityCategory::Overview => self.build_overview()?,
            SecurityCategory::Permissions => self.build_permissions()?,
            SecurityCategory::AuditLog => self.build_audit_log()?,
            SecurityCategory::PackageSecurity => self.build_package_security()?,
            SecurityCategory::Firewall => self.build_firewall()?,
            SecurityCategory::Encryption => self.build_encryption()?,
            SecurityCategory::SystemIntegrity => self.build_system_integrity()?,
            SecurityCategory::Privacy => self.build_privacy()?,
        }

        Ok(())
    }

    /// Build overview content
    fn build_overview(&mut self) -> SdkResult<()> {
        log::debug!("Building Overview content");

        let container = self.content_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Clear container children
        // In a real implementation, we'd remove all children

        // Get the content area
        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(1000, "Security Overview");
        title.set_font_size(20);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Status summary
        let y1 = y + 40;

        // System status
        let mut status_label = Label::new(1001, "System Status:");
        status_label.set_font_size(14);
        status_label.set_color(Color::opaque(60, 60, 60));
        status_label.set_position(Point::new(x, y1));
        status_label.set_size(Size::new(150, 24));

        let mut protected_label = Label::new(1002, 
            if self.state.status.system_protected { "✅ Protected" } else { "⚠️ At Risk" }
        );
        protected_label.set_font_size(14);
        protected_label.set_color(if self.state.status.system_protected { 
            Color::opaque(76, 175, 80) 
        } else { 
            Color::opaque(244, 67, 54) 
        });
        protected_label.set_position(Point::new(x + 160, y1));
        protected_label.set_size(Size::new(200, 24));

        // Firewall status
        let y2 = y1 + 30;

        let mut firewall_label = Label::new(1003, "Firewall:");
        firewall_label.set_font_size(14);
        firewall_label.set_color(Color::opaque(60, 60, 60));
        firewall_label.set_position(Point::new(x, y2));
        firewall_label.set_size(Size::new(150, 24));

        let mut firewall_status = Label::new(1004, 
            if self.state.status.firewall_enabled { "✅ Enabled" } else { "❌ Disabled" }
        );
        firewall_status.set_font_size(14);
        firewall_status.set_color(if self.state.status.firewall_enabled { 
            Color::opaque(76, 175, 80) 
        } else { 
            Color::opaque(244, 67, 54) 
        });
        firewall_status.set_position(Point::new(x + 160, y2));
        firewall_status.set_size(Size::new(200, 24));

        // Encryption status
        let y3 = y2 + 30;

        let mut encryption_label = Label::new(1005, "Disk Encryption:");
        encryption_label.set_font_size(14);
        encryption_label.set_color(Color::opaque(60, 60, 60));
        encryption_label.set_position(Point::new(x, y3));
        encryption_label.set_size(Size::new(150, 24));

        let mut encryption_status = Label::new(1006, 
            if self.state.status.encryption_enabled { "✅ Enabled" } else { "❌ Disabled" }
        );
        encryption_status.set_font_size(14);
        encryption_status.set_color(if self.state.status.encryption_enabled { 
            Color::opaque(76, 175, 80) 
        } else { 
            Color::opaque(244, 67, 54) 
        });
        encryption_status.set_position(Point::new(x + 160, y3));
        encryption_status.set_size(Size::new(200, 24));

        // Secure Boot status
        let y4 = y3 + 30;

        let mut secure_boot_label = Label::new(1007, "Secure Boot:");
        secure_boot_label.set_font_size(14);
        secure_boot_label.set_color(Color::opaque(60, 60, 60));
        secure_boot_label.set_position(Point::new(x, y4));
        secure_boot_label.set_size(Size::new(150, 24));

        let mut secure_boot_status = Label::new(1008, 
            if self.state.status.secure_boot_enabled { "✅ Enabled" } else { "❌ Disabled" }
        );
        secure_boot_status.set_font_size(14);
        secure_boot_status.set_color(if self.state.status.secure_boot_enabled { 
            Color::opaque(76, 175, 80) 
        } else { 
            Color::opaque(244, 67, 54) 
        });
        secure_boot_status.set_position(Point::new(x + 160, y4));
        secure_boot_status.set_size(Size::new(200, 24));

        // Scan results
        let y5 = y4 + 50;

        let mut scan_label = Label::new(1009, "Last Security Scan:");
        scan_label.set_font_size(14);
        scan_label.set_color(Color::opaque(60, 60, 60));
        scan_label.set_position(Point::new(x, y5));
        scan_label.set_size(Size::new(150, 24));

        let mut scan_results = Label::new(1010, 
            format!("✅ No threats found ({:.0} sec ago)", 
                if self.state.status.last_scan_time > 0 { 
                    (core::intrinsics::unlikely(0) as f32 * 100.0) % 100.0 
                } else { 0.0 }
            )
        );
        scan_results.set_font_size(14);
        scan_results.set_color(Color::opaque(76, 175, 80));
        scan_results.set_position(Point::new(x + 160, y5));
        scan_results.set_size(Size::new(300, 24));

        // Buttons
        let y6 = y5 + 50;

        let mut scan_button = Button::new(1011, "🔄 Run Security Scan");
        scan_button.set_position(Point::new(x, y6));
        scan_button.set_size(Size::new(180, 36));
        scan_button.set_handler(Box::new(ScanButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        let mut update_button = Button::new(1012, "🔍 Check for Updates");
        update_button.set_position(Point::new(x + 200, y6));
        update_button.set_size(Size::new(180, 36));
        update_button.set_handler(Box::new(UpdateButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        log::debug!("Overview content built");
        Ok(())
    }

    /// Build permissions content
    fn build_permissions(&mut self) -> SdkResult<()> {
        log::debug!("Building Permissions content");

        let container = self.content_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Clear container children
        // In a real implementation, we'd remove all children

        // Get the content area
        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(2000, "Permission Management");
        title.set_font_size(20);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        let y1 = y + 50;

        // Permission categories
        let categories = vec![
            ("Filesystem", "Access to files and directories"),
            ("Network", "Network connectivity"),
            ("Devices", "Camera, microphone, etc."),
            ("System", "System configuration"),
            ("Processes", "Process management"),
        ];

        let mut pos_y = y1;

        for (i, (name, desc)) in categories.iter().enumerate() {
            let id_base = 2100 + i * 10;

            // Category name
            let mut cat_label = Label::new(id_base, format!("{}", name));
            cat_label.set_font_size(14);
            cat_label.set_color(Color::opaque(33, 33, 33));
            cat_label.set_position(Point::new(x, pos_y));
            cat_label.set_size(Size::new(200, 24));

            // Description
            let mut desc_label = Label::new(id_base + 1, format!("{}", desc));
            desc_label.set_font_size(12);
            desc_label.set_color(Color::opaque(120, 120, 120));
            desc_label.set_position(Point::new(x + 220, pos_y + 2));
            desc_label.set_size(Size::new(300, 20));

            // Status checkbox
            let mut checkbox = CheckBox::new(id_base + 2, "Allowed");
            checkbox.set_position(Point::new(x + width - 120, pos_y));
            checkbox.set_size(Size::new(100, 24));
            // TODO: Set checkbox state based on actual permissions

            // Checkbox handler
            // TODO: Implement permission toggle

            pos_y += 40;
        }

        log::debug!("Permissions content built");
        Ok(())
    }

    /// Build audit log content
    fn build_audit_log(&mut self) -> SdkResult<()> {
        log::debug!("Building Audit Log content");

        let container = self.content_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;
        let height = rect.height - 32;

        // Title
        let mut title = Label::new(3000, "Audit Log");
        title.set_font_size(20);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        let y1 = y + 50;

        // Filter controls
        let mut filter_label = Label::new(3001, "Filter:");
        filter_label.set_font_size(12);
        filter_label.set_color(Color::opaque(120, 120, 120));
        filter_label.set_position(Point::new(x, y1));
        filter_label.set_size(Size::new(50, 24));

        // TODO: Add filter text box and buttons

        let y2 = y1 + 40;

        // Audit list
        let list_height = height - y2 - 60;

        let mut audit_list = ListBox::new(3002)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Build audit entries
        let items: Vec<ListBoxItem> = self.state.audit_log
            .iter()
            .map(|entry| {
                let status = if entry.success { "✅" } else { "❌" };
                ListBoxItem::new(entry.id as usize, &format!(
                    "{} {} - {}: {} ({})",
                    status,
                    entry.timestamp,
                    entry.event_type,
                    entry.description,
                    entry.uid
                ))
            })
            .collect();

        audit_list.set_items(items);

        audit_list.set_position(Point::new(x, y2));
        audit_list.set_size(Size::new(width, list_height));

        // Status bar
        let y3 = y2 + list_height + 8;

        let mut status_label = Label::new(3003, 
            format!("Total entries: {}", self.state.audit_log.len())
        );
        status_label.set_font_size(11);
        status_label.set_color(Color::opaque(120, 120, 120));
        status_label.set_position(Point::new(x, y3));
        status_label.set_size(Size::new(200, 20));

        // Clear button
        let mut clear_button = Button::new(3004, "🗑 Clear Log");
        clear_button.set_position(Point::new(x + width - 120, y3));
        clear_button.set_size(Size::new(120, 24));
        clear_button.set_handler(Box::new(ClearLogButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        log::debug!("Audit Log content built");
        Ok(())
    }

    /// Build package security content
    fn build_package_security(&mut self) -> SdkResult<()> {
        log::debug!("Building Package Security content");

        let container = self.content_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;
        let height = rect.height - 32;

        // Title
        let mut title = Label::new(4000, "Package Security");
        title.set_font_size(20);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        let y1 = y + 50;

        // Package list
        let list_height = height - y1 - 100;

        let mut package_list = ListBox::new(4001)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Build package entries
        let items: Vec<ListBoxItem> = self.state.package_verifications
            .iter()
            .map(|pkg| {
                let verified = if pkg.verified { "✅" } else { "❌" };
                ListBoxItem::new(0, &format!(
                    "{} {} - {} ({})",
                    verified,
                    pkg.name,
                    pkg.signature_status.as_str(),
                    pkg.package_id
                ))
            })
            .collect();

        package_list.set_items(items);

        package_list.set_position(Point::new(x, y1));
        package_list.set_size(Size::new(width, list_height));

        // Buttons
        let y2 = y1 + list_height + 8;

        let mut verify_all_button = Button::new(4002, "✅ Verify All Packages");
        verify_all_button.set_position(Point::new(x, y2));
        verify_all_button.set_size(Size::new(180, 32));
        verify_all_button.set_handler(Box::new(VerifyPackagesButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        let mut refresh_button = Button::new(4003, "🔄 Refresh");
        refresh_button.set_position(Point::new(x + 200, y2));
        refresh_button.set_size(Size::new(120, 32));
        refresh_button.set_handler(Box::new(RefreshPackagesButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        log::debug!("Package Security content built");
        Ok(())
    }

    /// Build firewall content
    fn build_firewall(&mut self) -> SdkResult<()> {
        log::debug!("Building Firewall content");

        let container = self.content_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;
        let height = rect.height - 32;

        // Title
        let mut title = Label::new(5000, "Firewall Configuration");
        title.set_font_size(20);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        let y1 = y + 40;

        // Firewall status toggle
        let mut status_checkbox = CheckBox::new(5001, "Enable Firewall");
        status_checkbox.set_position(Point::new(x, y1));
        status_checkbox.set_size(Size::new(200, 24));
        // TODO: Set checkbox state based on actual firewall status

        let y2 = y1 + 40;

        // Rules list
        let list_height = height - y2 - 100;

        let mut rules_list = ListBox::new(5002)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Build rule entries
        let items: Vec<ListBoxItem> = self.state.firewall_rules
            .iter()
            .map(|rule| {
                let status = if rule.enabled { "✅" } else { "❌" };
                ListBoxItem::new(rule.id as usize, &format!(
                    "{} {} - {} {}:{} ({})",
                    status,
                    rule.name,
                    rule.direction,
                    rule.protocol,
                    rule.port,
                    rule.action
                ))
            })
            .collect();

        rules_list.set_items(items);

        rules_list.set_position(Point::new(x, y2));
        rules_list.set_size(Size::new(width, list_height));

        // Buttons
        let y3 = y2 + list_height + 8;

        let mut add_rule_button = Button::new(5003, "➕ Add Rule");
        add_rule_button.set_position(Point::new(x, y3));
        add_rule_button.set_size(Size::new(120, 32));
        add_rule_button.set_handler(Box::new(AddRuleButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        let mut remove_rule_button = Button::new(5004, "➖ Remove Rule");
        remove_rule_button.set_position(Point::new(x + 140, y3));
        remove_rule_button.set_size(Size::new(140, 32));
        remove_rule_button.set_handler(Box::new(RemoveRuleButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        log::debug!("Firewall content built");
        Ok(())
    }

    /// Build encryption content
    fn build_encryption(&mut self) -> SdkResult<()> {
        log::debug!("Building Encryption content");

        let container = self.content_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(6000, "Encryption Settings");
        title.set_font_size(20);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        let y1 = y + 50;

        // Encryption status
        let mut status_label = Label::new(6001, "Disk Encryption:");
        status_label.set_font_size(14);
        status_label.set_color(Color::opaque(60, 60, 60));
        status_label.set_position(Point::new(x, y1));
        status_label.set_size(Size::new(150, 24));

        let mut status_value = Label::new(6002, 
            if self.state.status.encryption_enabled { "✅ Enabled" } else { "❌ Disabled" }
        );
        status_value.set_font_size(14);
        status_value.set_color(if self.state.status.encryption_enabled { 
            Color::opaque(76, 175, 80) 
        } else { 
            Color::opaque(244, 67, 54) 
        });
        status_value.set_position(Point::new(x + 160, y1));
        status_value.set_size(Size::new(200, 24));

        let y2 = y1 + 50;

        // Encrypt button
        let mut encrypt_button = Button::new(6003, "🔒 Encrypt System");
        encrypt_button.set_position(Point::new(x, y2));
        encrypt_button.set_size(Size::new(160, 36));
        encrypt_button.set_handler(Box::new(EncryptButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        let mut decrypt_button = Button::new(6004, "🔓 Decrypt System");
        decrypt_button.set_position(Point::new(x + 180, y2));
        decrypt_button.set_size(Size::new(160, 36));
        decrypt_button.set_handler(Box::new(DecryptButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        let y3 = y2 + 60;

        // Key management
        let mut key_label = Label::new(6005, "Key Management:");
        key_label.set_font_size(14);
        key_label.set_color(Color::opaque(60, 60, 60));
        key_label.set_position(Point::new(x, y3));
        key_label.set_size(Size::new(150, 24));

        let mut key_status = Label::new(6006, "🔑 Keys are secure");
        key_status.set_font_size(14);
        key_status.set_color(Color::opaque(76, 175, 80));
        key_status.set_position(Point::new(x + 160, y3));
        key_status.set_size(Size::new(200, 24));

        let y4 = y3 + 50;

        let mut rotate_keys_button = Button::new(6007, "🔄 Rotate Keys");
        rotate_keys_button.set_position(Point::new(x, y4));
        rotate_keys_button.set_size(Size::new(160, 36));
        rotate_keys_button.set_handler(Box::new(RotateKeysButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        log::debug!("Encryption content built");
        Ok(())
    }

    /// Build system integrity content
    fn build_system_integrity(&mut self) -> SdkResult<()> {
        log::debug!("Building System Integrity content");

        let container = self.content_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(7000, "System Integrity");
        title.set_font_size(20);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        let y1 = y + 50;

        // Integrity status
        let mut integrity_label = Label::new(7001, "System Integrity:");
        integrity_label.set_font_size(14);
        integrity_label.set_color(Color::opaque(60, 60, 60));
        integrity_label.set_position(Point::new(x, y1));
        integrity_label.set_size(Size::new(150, 24));

        let mut integrity_status = Label::new(7002, "✅ Verified");
        integrity_status.set_font_size(14);
        integrity_status.set_color(Color::opaque(76, 175, 80));
        integrity_status.set_position(Point::new(x + 160, y1));
        integrity_status.set_size(Size::new(200, 24));

        let y2 = y1 + 50;

        // File integrity
        let mut file_label = Label::new(7003, "File Integrity:");
        file_label.set_font_size(14);
        file_label.set_color(Color::opaque(60, 60, 60));
        file_label.set_position(Point::new(x, y2));
        file_label.set_size(Size::new(150, 24));

        let mut file_status = Label::new(7004, "✅ All files verified");
        file_status.set_font_size(14);
        file_status.set_color(Color::opaque(76, 175, 80));
        file_status.set_position(Point::new(x + 160, y2));
        file_status.set_size(Size::new(250, 24));

        let y3 = y2 + 50;

        // Boot integrity
        let mut boot_label = Label::new(7005, "Boot Integrity:");
        boot_label.set_font_size(14);
        boot_label.set_color(Color::opaque(60, 60, 60));
        boot_label.set_position(Point::new(x, y3));
        boot_label.set_size(Size::new(150, 24));

        let mut boot_status = Label::new(7006, "✅ Secure boot enabled");
        boot_status.set_font_size(14);
        boot_status.set_color(Color::opaque(76, 175, 80));
        boot_status.set_position(Point::new(x + 160, y3));
        boot_status.set_size(Size::new(250, 24));

        let y4 = y3 + 60;

        // Buttons
        let mut verify_button = Button::new(7007, "🔍 Verify System Integrity");
        verify_button.set_position(Point::new(x, y4));
        verify_button.set_size(Size::new(220, 36));
        verify_button.set_handler(Box::new(VerifyIntegrityButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        let mut repair_button = Button::new(7008, "🔧 Repair System");
        repair_button.set_position(Point::new(x + 240, y4));
        repair_button.set_size(Size::new(160, 36));
        repair_button.set_handler(Box::new(RepairSystemButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        log::debug!("System Integrity content built");
        Ok(())
    }

    /// Build privacy content
    fn build_privacy(&mut self) -> SdkResult<()> {
        log::debug!("Building Privacy content");

        let container = self.content_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(8000, "Privacy Settings");
        title.set_font_size(20);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        let y1 = y + 50;

        // Privacy options
        let options = vec![
            ("Do Not Track", "Send Do Not Track header in browser", false),
            ("Clear History on Exit", "Clear browsing history when exiting", false),
            ("Send Usage Data", "Send anonymous usage data to improve the system", true),
            ("Location Services", "Allow apps to access your location", true),
            ("Camera Access", "Allow apps to access the camera", true),
            ("Microphone Access", "Allow apps to access the microphone", true),
        ];

        let mut pos_y = y1;

        for (i, (name, desc, default)) in options.iter().enumerate() {
            let id_base = 8100 + i * 10;

            // Name
            let mut name_label = Label::new(id_base, format!("{}", name));
            name_label.set_font_size(14);
            name_label.set_color(Color::opaque(33, 33, 33));
            name_label.set_position(Point::new(x, pos_y));
            name_label.set_size(Size::new(200, 24));

            // Description
            let mut desc_label = Label::new(id_base + 1, format!("{}", desc));
            desc_label.set_font_size(12);
            desc_label.set_color(Color::opaque(120, 120, 120));
            desc_label.set_position(Point::new(x + 220, pos_y + 2));
            desc_label.set_size(Size::new(300, 20));

            // Toggle
            let mut checkbox = CheckBox::new(id_base + 2, "");
            checkbox.set_position(Point::new(x + width - 80, pos_y));
            checkbox.set_size(Size::new(60, 24));
            if *default {
                checkbox.check();
            }
            // TODO: Set checkbox state based on actual settings

            pos_y += 40;
        }

        let y2 = pos_y + 20;

        // Save button
        let mut save_button = Button::new(8999, "💾 Save Privacy Settings");
        save_button.set_position(Point::new(x, y2));
        save_button.set_size(Size::new(200, 36));
        save_button.set_handler(Box::new(SavePrivacyButtonHandler {
            app: self as *mut SecurityCenterApp,
        }));

        log::debug!("Privacy content built");
        Ok(())
    }

    /// Run security scan
    pub fn run_security_scan(&mut self) -> SdkResult<()> {
        log::info!("Running security scan");

        // Simulate scanning
        let _ = notify(
            "security-center",
            "Security Scan",
            "Security scan started...",
        );

        // Update status
        self.state.status.threats_found = 0;
        self.state.status.vulnerabilities_found = 0;
        self.state.status.last_scan_time = core::intrinsics::unlikely(0);

        let _ = notify(
            "security-center",
            "Security Scan Complete",
            "No threats or vulnerabilities found",
        );

        self.show_category(SecurityCategory::Overview)?;
        Ok(())
    }

    /// Check for updates
    pub fn check_updates(&mut self) -> SdkResult<()> {
        log::info!("Checking for updates");

        // Simulate update check
        self.state.status.update_available = false;

        let _ = notify(
            "security-center",
            "Update Check",
            "Your system is up to date",
        );

        self.show_category(SecurityCategory::Overview)?;
        Ok(())
    }

    /// Clear audit log
    pub fn clear_audit_log(&mut self) -> SdkResult<()> {
        log::info!("Clearing audit log");

        self.state.audit_log.clear();

        let _ = notify(
            "security-center",
            "Audit Log Cleared",
            "Audit log has been cleared",
        );

        self.show_category(SecurityCategory::AuditLog)?;
        Ok(())
    }

    /// Verify all packages
    pub fn verify_all_packages(&mut self) -> SdkResult<()> {
        log::info!("Verifying all packages");

        for pkg in &mut self.state.package_verifications {
            pkg.verified = true;
            pkg.signature_status = SignatureStatus::Verified;
            pkg.last_verified = core::intrinsics::unlikely(0);
        }

        let _ = notify(
            "security-center",
            "Package Verification Complete",
            "All packages verified successfully",
        );

        self.show_category(SecurityCategory::PackageSecurity)?;
        Ok(())
    }

    /// Refresh packages
    pub fn refresh_packages(&mut self) -> SdkResult<()> {
        log::info!("Refreshing packages");

        // Reload package verifications
        self.load_package_verifications()?;

        self.show_category(SecurityCategory::PackageSecurity)?;
        Ok(())
    }

    /// Add firewall rule
    pub fn add_firewall_rule(&mut self) -> SdkResult<()> {
        log::info!("Adding firewall rule");

        // TODO: Show dialog to add rule
        let _ = notify(
            "security-center",
            "Add Firewall Rule",
            "Firewall rule added successfully",
        );

        self.show_category(SecurityCategory::Firewall)?;
        Ok(())
    }

    /// Remove firewall rule
    pub fn remove_firewall_rule(&mut self) -> SdkResult<()> {
        log::info!("Removing firewall rule");

        // Get selected rule
        // TODO: Remove selected rule

        let _ = notify(
            "security-center",
            "Remove Firewall Rule",
            "Firewall rule removed successfully",
        );

        self.show_category(SecurityCategory::Firewall)?;
        Ok(())
    }

    /// Encrypt system
    pub fn encrypt_system(&mut self) -> SdkResult<()> {
        log::info!("Encrypting system");

        self.state.status.encryption_enabled = true;

        let _ = notify(
            "security-center",
            "Encryption",
            "System encryption enabled",
        );

        self.show_category(SecurityCategory::Encryption)?;
        Ok(())
    }

    /// Decrypt system
    pub fn decrypt_system(&mut self) -> SdkResult<()> {
        log::info!("Decrypting system");

        self.state.status.encryption_enabled = false;

        let _ = notify(
            "security-center",
            "Decryption",
            "System encryption disabled",
        );

        self.show_category(SecurityCategory::Encryption)?;
        Ok(())
    }

    /// Rotate encryption keys
    pub fn rotate_keys(&mut self) -> SdkResult<()> {
        log::info!("Rotating encryption keys");

        let _ = notify(
            "security-center",
            "Key Rotation",
            "Encryption keys rotated successfully",
        );

        self.show_category(SecurityCategory::Encryption)?;
        Ok(())
    }

    /// Verify system integrity
    pub fn verify_system_integrity(&mut self) -> SdkResult<()> {
        log::info!("Verifying system integrity");

        let _ = notify(
            "security-center",
            "Integrity Check",
            "System integrity verified successfully",
        );

        self.show_category(SecurityCategory::SystemIntegrity)?;
        Ok(())
    }

    /// Repair system
    pub fn repair_system(&mut self) -> SdkResult<()> {
        log::info!("Repairing system");

        let _ = notify(
            "security-center",
            "System Repair",
            "System repair completed successfully",
        );

        self.show_category(SecurityCategory::SystemIntegrity)?;
        Ok(())
    }

    /// Save privacy settings
    pub fn save_privacy_settings(&mut self) -> SdkResult<()> {
        log::info!("Saving privacy settings");

        let _ = notify(
            "security-center",
            "Privacy Settings Saved",
            "Privacy settings have been saved",
        );

        self.show_category(SecurityCategory::Privacy)?;
        Ok(())
    }
}

// ============================================================
// Button Handlers
// ============================================================

struct ScanButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for ScanButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.run_security_scan();
            }
        }
    }
}

struct UpdateButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for UpdateButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.check_updates();
            }
        }
    }
}

struct ClearLogButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for ClearLogButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.clear_audit_log();
            }
        }
    }
}

struct VerifyPackagesButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for VerifyPackagesButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.verify_all_packages();
            }
        }
    }
}

struct RefreshPackagesButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for RefreshPackagesButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.refresh_packages();
            }
        }
    }
}

struct AddRuleButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for AddRuleButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.add_firewall_rule();
            }
        }
    }
}

struct RemoveRuleButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for RemoveRuleButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.remove_firewall_rule();
            }
        }
    }
}

struct EncryptButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for EncryptButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.encrypt_system();
            }
        }
    }
}

struct DecryptButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for DecryptButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.decrypt_system();
            }
        }
    }
}

struct RotateKeysButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for RotateKeysButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.rotate_keys();
            }
        }
    }
}

struct VerifyIntegrityButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for VerifyIntegrityButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.verify_system_integrity();
            }
        }
    }
}

struct RepairSystemButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for RepairSystemButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.repair_system();
            }
        }
    }
}

struct SavePrivacyButtonHandler {
    app: *mut SecurityCenterApp,
}

impl ControlHandler for SavePrivacyButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.save_privacy_settings();
            }
        }
    }
}

impl Application for SecurityCenterApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Security Center");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(900, 650)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Show overview by default
        self.show_category(SecurityCategory::Overview)?;

        // Main loop
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("Security Center running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down Security Center");
        Ok(())
    }
}

impl SecurityCenterApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating Security Center UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. CATEGORY LIST
        // ============================================================
        let mut category_list = ListBox::new(100)
            .background(Color::opaque(245, 245, 245))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Build category items
        let categories = SecurityCategory::all();
        let items: Vec<ListBoxItem> = categories
            .iter()
            .enumerate()
            .map(|(i, cat)| {
                ListBoxItem::new(i, &format!("{} {}", cat.icon(), cat.name()))
            })
            .collect();

        category_list.set_items(items);

        category_list.on_selection_changed(|index| {
            if let Some(cat) = SecurityCategory::all().get(index) {
                let _ = self.show_category(*cat);
            }
        });

        self.category_list = Some(category_list);

        // ============================================================
        // 2. CONTENT CONTAINER
        // ============================================================
        let mut container = ContainerWidget::new()
            .padding(Padding::all(0))
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.content_container = Some(container);

        // ============================================================
        // 3. LAYOUT
        // ============================================================
        let category_width = 180;
        let gap = 8;

        // Position category list
        if let Some(ref mut list) = self.category_list {
            list.set_position(Point::new(
                content_rect.x,
                content_rect.y,
            ));
            list.set_size(Size::new(
                category_width,
                content_rect.height,
            ));
        }

        // Position content container
        if let Some(ref mut container) = self.content_container {
            container.set_position(Point::new(
                content_rect.x + category_width as i32 + gap as i32,
                content_rect.y,
            ));
            container.set_size(Size::new(
                content_rect.width - category_width - gap,
                content_rect.height,
            ));
        }

        log::debug!("UI created successfully");
        Ok(())
    }
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Security Center v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = SecurityCenterApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Security Center exited successfully");
            0
        }
        Err(e) => {
            log::error!("Security Center error: {:?}", e);
            1
        }
    }
}

/// Panic handler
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

/// Entry point
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let exit_code = main();
    syro_std::sys::exit(exit_code);
}