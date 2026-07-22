//! Security policy management
//!
//! This module provides security policy management including:
//! - Policy definition and enforcement
//! - Policy rules
//! - Policy evaluation
//! - Policy updates

use crate::security::{SecurityContext, SecurityResult, SecurityError, SecurityLevel};
use crate::process::Pid;
use crate::security::capability::Capability;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Policy rule type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyRuleType {
    /// Allow access
    Allow,
    /// Deny access
    Deny,
    /// Audit only
    Audit,
    /// Conditional access
    Conditional,
}

/// Policy subject type
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicySubject {
    /// User ID
    User(u32),
    /// Group ID
    Group(u32),
    /// Process ID
    Process(Pid),
    /// Security level
    Level(SecurityLevel),
    /// Label
    Label(String),
    /// All subjects
    All,
}

/// Policy resource type
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyResource {
    /// File path
    File(String),
    /// Directory path
    Directory(String),
    /// Device
    Device(String),
    /// Socket
    Socket(String),
    /// Process
    Process(Pid),
    /// Memory region
    Memory(u64, u64),
    /// System call
    Syscall(u32),
    /// Capability
    Capability(Capability),
    /// IPC channel
    IpcChannel(u64),
    /// All resources
    All,
}

/// Policy operation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyOperation {
    /// Read operation
    Read,
    /// Write operation
    Write,
    /// Execute operation
    Execute,
    /// Create operation
    Create,
    /// Delete operation
    Delete,
    /// Modify operation
    Modify,
    /// Access operation
    Access,
    /// Connect operation
    Connect,
    /// Listen operation
    Listen,
    /// Send operation
    Send,
    /// Receive operation
    Receive,
    /// All operations
    All,
}

/// Security policy rule
#[derive(Debug, Clone)]
pub struct PolicyRule {
    /// Rule ID
    pub id: u64,
    /// Rule type
    pub rule_type: PolicyRuleType,
    /// Subject
    pub subject: PolicySubject,
    /// Resource
    pub resource: PolicyResource,
    /// Operation
    pub operation: PolicyOperation,
    /// Priority (higher = higher priority)
    pub priority: u32,
    /// Description
    pub description: String,
    /// Enabled
    pub enabled: bool,
}

impl PolicyRule {
    /// Create a new policy rule
    pub fn new(
        rule_type: PolicyRuleType,
        subject: PolicySubject,
        resource: PolicyResource,
        operation: PolicyOperation,
    ) -> Self {
        Self {
            id: crate::arch::rdtsc(),
            rule_type,
            subject,
            resource,
            operation,
            priority: 100,
            description: String::new(),
            enabled: true,
        }
    }

    /// Set the priority
    pub fn with_priority(mut self, priority: u32) -> Self {
        self.priority = priority;
        self
    }

    /// Set the description
    pub fn with_description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Check if the rule matches a subject
    pub fn matches_subject(&self, context: &SecurityContext) -> bool {
        match &self.subject {
            PolicySubject::All => true,
            PolicySubject::User(uid) => context.uid == *uid,
            PolicySubject::Group(gid) => context.gid == *gid || context.groups.contains(gid),
            PolicySubject::Process(pid) => context.pid == *pid,
            PolicySubject::Level(level) => context.level == *level,
            PolicySubject::Label(label) => context.has_label(label),
        }
    }

    /// Check if the rule matches a resource
    pub fn matches_resource(&self, resource: &PolicyResource) -> bool {
        match (&self.resource, resource) {
            (PolicyResource::All, _) => true,
            (PolicyResource::File(p1), PolicyResource::File(p2)) => p2.starts_with(p1),
            (PolicyResource::Directory(d1), PolicyResource::File(p2)) => p2.starts_with(d1),
            (PolicyResource::Directory(d1), PolicyResource::Directory(d2)) => d2.starts_with(d1),
            (PolicyResource::Device(d1), PolicyResource::Device(d2)) => d1 == d2,
            (PolicyResource::Socket(s1), PolicyResource::Socket(s2)) => s1 == s2,
            (PolicyResource::Process(p1), PolicyResource::Process(p2)) => p1 == p2,
            (PolicyResource::Capability(c1), PolicyResource::Capability(c2)) => c1 == c2,
            (PolicyResource::IpcChannel(c1), PolicyResource::IpcChannel(c2)) => c1 == c2,
            _ => false,
        }
    }

    /// Check if the rule matches an operation
    pub fn matches_operation(&self, operation: &PolicyOperation) -> bool {
        match (&self.operation, operation) {
            (PolicyOperation::All, _) => true,
            (op1, op2) => op1 == op2,
        }
    }

    /// Check if the rule matches a context, resource, and operation
    pub fn matches(
        &self,
        context: &SecurityContext,
        resource: &PolicyResource,
        operation: &PolicyOperation,
    ) -> bool {
        self.enabled
            && self.matches_subject(context)
            && self.matches_resource(resource)
            && self.matches_operation(operation)
    }
}

/// Security policy
pub struct SecurityPolicy {
    /// Policy name
    pub name: String,
    /// Policy rules
    pub rules: Vec<PolicyRule>,
    /// Default action (Allow/Deny)
    pub default_allow: bool,
    /// Policy version
    pub version: u32,
}

impl SecurityPolicy {
    /// Create a new security policy
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            rules: Vec::new(),
            default_allow: false,
            version: 1,
        }
    }

    /// Add a rule
    pub fn add_rule(&mut self, rule: PolicyRule) {
        self.rules.push(rule);
        self.version += 1;
    }

    /// Remove a rule
    pub fn remove_rule(&mut self, id: u64) -> bool {
        let index = self.rules.iter().position(|r| r.id == id);
        if let Some(index) = index {
            self.rules.remove(index);
            self.version += 1;
            true
        } else {
            false
        }
    }

    /// Evaluate a security decision
    pub fn evaluate(
        &self,
        context: &SecurityContext,
        resource: &PolicyResource,
        operation: &PolicyOperation,
    ) -> SecurityResult<bool> {
        // Sort rules by priority (highest first)
        let mut sorted_rules = self.rules.clone();
        sorted_rules.sort_by(|a, b| b.priority.cmp(&a.priority));

        // Find the first matching rule
        for rule in &sorted_rules {
            if rule.matches(context, resource, operation) {
                return match rule.rule_type {
                    PolicyRuleType::Allow => Ok(true),
                    PolicyRuleType::Deny => Ok(false),
                    PolicyRuleType::Audit => {
                        // Log audit event and continue
                        crate::security::audit::log_authz(
                            context.pid,
                            context.uid,
                            &format!("Audit: {} on {:?}", rule.description, resource),
                            true,
                        ).unwrap_or(());
                        continue;
                    }
                    PolicyRuleType::Conditional => {
                        // Conditional rules require additional evaluation
                        // For now, default to allow
                        Ok(true)
                    }
                };
            }
        }

        // No matching rule, use default
        if self.default_allow {
            Ok(true)
        } else {
            Err(SecurityError::PermissionDenied)
        }
    }

    /// Check if a context has access to a resource
    pub fn check_access(
        &self,
        context: &SecurityContext,
        resource: &PolicyResource,
        operation: &PolicyOperation,
    ) -> SecurityResult<()> {
        match self.evaluate(context, resource, operation) {
            Ok(true) => Ok(()),
            Ok(false) => Err(SecurityError::PermissionDenied),
            Err(e) => Err(e),
        }
    }
}

/// Policy manager
pub struct PolicyManager {
    /// Active policies
    policies: BTreeMap<String, SecurityPolicy>,
    /// Active policy name
    active_policy: String,
}

impl PolicyManager {
    /// Create a new policy manager
    pub fn new() -> Self {
        Self {
            policies: BTreeMap::new(),
            active_policy: "default".to_string(),
        }
    }

    /// Add a policy
    pub fn add_policy(&mut self, policy: SecurityPolicy) {
        self.policies.insert(policy.name.clone(), policy);
    }

    /// Remove a policy
    pub fn remove_policy(&mut self, name: &str) -> Option<SecurityPolicy> {
        self.policies.remove(name)
    }

    /// Set the active policy
    pub fn set_active_policy(&mut self, name: &str) -> SecurityResult<()> {
        if self.policies.contains_key(name) {
            self.active_policy = name.to_string();
            Ok(())
        } else {
            Err(SecurityError::InvalidPolicy)
        }
    }

    /// Get the active policy
    pub fn active_policy(&self) -> Option<&SecurityPolicy> {
        self.policies.get(&self.active_policy)
    }

    /// Get the active policy (mutable)
    pub fn active_policy_mut(&mut self) -> Option<&mut SecurityPolicy> {
        self.policies.get_mut(&self.active_policy)
    }

    /// Evaluate using the active policy
    pub fn evaluate(
        &self,
        context: &SecurityContext,
        resource: &PolicyResource,
        operation: &PolicyOperation,
    ) -> SecurityResult<bool> {
        let policy = self.active_policy()
            .ok_or(SecurityError::InvalidPolicy)?;
        policy.evaluate(context, resource, operation)
    }

    /// Check access using the active policy
    pub fn check_access(
        &self,
        context: &SecurityContext,
        resource: &PolicyResource,
        operation: &PolicyOperation,
    ) -> SecurityResult<()> {
        let policy = self.active_policy()
            .ok_or(SecurityError::InvalidPolicy)?;
        policy.check_access(context, resource, operation)
    }
}

impl Default for PolicyManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Global policy manager
lazy_static! {
    static ref POLICY_MANAGER: Mutex<PolicyManager> =
        Mutex::new(PolicyManager::new());
}

/// Initialize policy system
pub fn init() {
    let mut manager = POLICY_MANAGER.lock();

    // Create default policy
    let mut default_policy = SecurityPolicy::new("default");
    default_policy.default_allow = false;

    // Add default rules
    default_policy.add_rule(
        PolicyRule::new(
            PolicyRuleType::Allow,
            PolicySubject::Level(SecurityLevel::System),
            PolicyResource::All,
            PolicyOperation::All,
        )
        .with_priority(200)
        .with_description("System level has full access"),
    );

    default_policy.add_rule(
        PolicyRule::new(
            PolicyRuleType::Allow,
            PolicySubject::All,
            PolicyResource::File("/tmp/"),
            PolicyOperation::All,
        )
        .with_priority(100)
        .with_description("All users can access /tmp"),
    );

    default_policy.add_rule(
        PolicyRule::new(
            PolicyRuleType::Deny,
            PolicySubject::All,
            PolicyResource::File("/etc/shadow"),
            PolicyOperation::All,
        )
        .with_priority(150)
        .with_description("No access to shadow file"),
    );

    manager.add_policy(default_policy);
    manager.set_active_policy("default").unwrap();

    log::debug!("Policy system initialized with default policy");
}

/// Add a policy
pub fn add_policy(policy: SecurityPolicy) {
    POLICY_MANAGER.lock().add_policy(policy);
}

/// Remove a policy
pub fn remove_policy(name: &str) -> Option<SecurityPolicy> {
    POLICY_MANAGER.lock().remove_policy(name)
}

/// Set the active policy
pub fn set_active_policy(name: &str) -> SecurityResult<()> {
    POLICY_MANAGER.lock().set_active_policy(name)
}

/// Get the active policy
pub fn active_policy() -> Option<SecurityPolicy> {
    POLICY_MANAGER.lock().active_policy().cloned()
}

/// Evaluate using the active policy
pub fn evaluate(
    context: &SecurityContext,
    resource: &PolicyResource,
    operation: &PolicyOperation,
) -> SecurityResult<bool> {
    POLICY_MANAGER.lock().evaluate(context, resource, operation)
}

/// Check access using the active policy
pub fn check_access(
    context: &SecurityContext,
    resource: &PolicyResource,
    operation: &PolicyOperation,
) -> SecurityResult<()> {
    POLICY_MANAGER.lock().check_access(context, resource, operation)
}

/// Create a security context for a process
pub fn create_context(pid: Pid, uid: u32, gid: u32) -> SecurityContext {
    let mut context = SecurityContext::new(pid);
    context.set_uid(uid);
    context.set_gid(gid);
    context
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_policy_rule() {
        let rule = PolicyRule::new(
            PolicyRuleType::Allow,
            PolicySubject::All,
            PolicyResource::All,
            PolicyOperation::All,
        );

        assert_eq!(rule.rule_type, PolicyRuleType::Allow);
        assert!(rule.matches_subject(&SecurityContext::new(1)));
        assert!(rule.matches_resource(&PolicyResource::All));
        assert!(rule.matches_operation(&PolicyOperation::All));
    }

    #[test]
    fn test_security_policy() {
        let mut policy = SecurityPolicy::new("test");
        policy.default_allow = false;

        let rule = PolicyRule::new(
            PolicyRuleType::Allow,
            PolicySubject::All,
            PolicyResource::All,
            PolicyOperation::All,
        );
        policy.add_rule(rule);

        let context = SecurityContext::new(1);
        let result = policy.evaluate(&context, &PolicyResource::All, &PolicyOperation::All);
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_policy_manager() {
        let mut manager = PolicyManager::new();

        let mut policy = SecurityPolicy::new("test");
        policy.default_allow = false;
        policy.add_rule(PolicyRule::new(
            PolicyRuleType::Allow,
            PolicySubject::All,
            PolicyResource::All,
            PolicyOperation::All,
        ));

        manager.add_policy(policy);
        manager.set_active_policy("test").unwrap();

        let context = SecurityContext::new(1);
        let result = manager.evaluate(&context, &PolicyResource::All, &PolicyOperation::All);
        assert!(result.is_ok());
        assert!(result.unwrap());
    }
}