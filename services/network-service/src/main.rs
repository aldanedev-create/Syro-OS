//! Syro OS Network Service
//!
//! This service manages network interfaces and connectivity including:
//! - Network interface discovery and management
//! - IP address configuration
//! - DNS management
//! - Routing table management
//! - Network statistics
//! - DHCP client

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

/// Network interface
#[derive(Debug, Clone)]
pub struct NetworkInterface {
    /// Interface name
    pub name: String,
    /// MAC address
    pub mac_address: String,
    /// Interface type
    pub interface_type: InterfaceType,
    /// Up flag
    pub up: bool,
    /// Loopback flag
    pub loopback: bool,
    /// Speed in Mbps
    pub speed: u32,
    /// IP addresses
    pub ip_addresses: Vec<String>,
    /// Netmask
    pub netmask: String,
    /// Broadcast address
    pub broadcast: String,
    /// Gateway
    pub gateway: Option<String>,
    /// DNS servers
    pub dns_servers: Vec<String>,
    /// MTU
    pub mtu: u32,
}

/// Interface type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceType {
    /// Ethernet
    Ethernet,
    /// WiFi
    WiFi,
    /// Loopback
    Loopback,
    /// Virtual
    Virtual,
    /// Unknown
    Unknown,
}

impl InterfaceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ethernet => "ethernet",
            Self::WiFi => "wifi",
            Self::Loopback => "loopback",
            Self::Virtual => "virtual",
            Self::Unknown => "unknown",
        }
    }
}

/// Interface statistics
#[derive(Debug, Clone)]
pub struct InterfaceStats {
    /// Bytes received
    pub rx_bytes: u64,
    /// Bytes transmitted
    pub tx_bytes: u64,
    /// Packets received
    pub rx_packets: u64,
    /// Packets transmitted
    pub tx_packets: u64,
    /// Receive errors
    pub rx_errors: u64,
    /// Transmit errors
    pub tx_errors: u64,
    /// Receive dropped
    pub rx_dropped: u64,
    /// Transmit dropped
    pub tx_dropped: u64,
}

/// Route entry
#[derive(Debug, Clone)]
pub struct Route {
    /// Destination network
    pub destination: String,
    /// Gateway
    pub gateway: String,
    /// Netmask
    pub netmask: String,
    /// Interface name
    pub interface: String,
    /// Metric
    pub metric: u32,
}

/// Network configuration
#[derive(Debug, Clone)]
pub struct NetworkConfig {
    /// Hostname
    pub hostname: String,
    /// Domain name
    pub domain: String,
    /// DNS servers
    pub dns_servers: Vec<String>,
    /// Default gateway
    pub default_gateway: Option<String>,
    /// DHCP enabled
    pub dhcp_enabled: bool,
    /// Scan interval in seconds
    pub scan_interval: u64,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            hostname: "syro".to_string(),
            domain: "local".to_string(),
            dns_servers: vec!["8.8.8.8".to_string(), "1.1.1.1".to_string()],
            default_gateway: None,
            dhcp_enabled: true,
            scan_interval: 30,
        }
    }
}

/// Network service implementation
pub struct NetworkService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Network configuration
    network_config: NetworkConfig,
    /// Interfaces
    interfaces: syro_service_common::service::Mutex<BTreeMap<String, NetworkInterface>>,
    /// Interface statistics
    stats: syro_service_common::service::Mutex<BTreeMap<String, InterfaceStats>>,
    /// Routes
    routes: syro_service_common::service::Mutex<Vec<Route>>,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
}

impl NetworkService {
    /// Create a new network service
    pub fn new() -> Self {
        let config = ServiceConfig::new("network")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Network Service")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(10000)
            .shutdown_timeout(5000);

        Self {
            id: "network".to_string(),
            name: "Network Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            network_config: NetworkConfig::default(),
            interfaces: syro_service_common::service::Mutex::new(BTreeMap::new()),
            stats: syro_service_common::service::Mutex::new(BTreeMap::new()),
            routes: syro_service_common::service::Mutex::new(Vec::new()),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/network.toml
        self.network_config = NetworkConfig::default();
        Ok(())
    }

    /// Discover network interfaces
    pub fn discover_interfaces(&self) -> ServiceResult<Vec<NetworkInterface>> {
        let mut interfaces = Vec::new();

        // TODO: Actually discover interfaces from kernel
        // For now, simulate some interfaces

        // Loopback
        interfaces.push(NetworkInterface {
            name: "lo".to_string(),
            mac_address: "00:00:00:00:00:00".to_string(),
            interface_type: InterfaceType::Loopback,
            up: true,
            loopback: true,
            speed: 0,
            ip_addresses: vec!["127.0.0.1".to_string()],
            netmask: "255.0.0.0".to_string(),
            broadcast: "127.255.255.255".to_string(),
            gateway: None,
            dns_servers: Vec::new(),
            mtu: 65536,
        });

        // Ethernet interface
        interfaces.push(NetworkInterface {
            name: "eth0".to_string(),
            mac_address: "00:11:22:33:44:55".to_string(),
            interface_type: InterfaceType::Ethernet,
            up: true,
            loopback: false,
            speed: 1000,
            ip_addresses: vec!["192.168.1.100".to_string()],
            netmask: "255.255.255.0".to_string(),
            broadcast: "192.168.1.255".to_string(),
            gateway: Some("192.168.1.1".to_string()),
            dns_servers: self.network_config.dns_servers.clone(),
            mtu: 1500,
        });

        // Update interface list
        let mut interface_map = self.interfaces.lock();
        interface_map.clear();
        for iface in &interfaces {
            interface_map.insert(iface.name.clone(), iface.clone());
        }

        log::info!("Discovered {} network interfaces", interfaces.len());
        Ok(interfaces)
    }

    /// Get an interface by name
    pub fn get_interface(&self, name: &str) -> Option<NetworkInterface> {
        self.interfaces.lock().get(name).cloned()
    }

    /// Get all interfaces
    pub fn get_interfaces(&self) -> Vec<NetworkInterface> {
        self.interfaces.lock().values().cloned().collect()
    }

    /// Get interface statistics
    pub fn get_interface_stats(&self, name: &str) -> Option<InterfaceStats> {
        self.stats.lock().get(name).cloned()
    }

    /// Bring interface up
    pub fn interface_up(&self, name: &str) -> ServiceResult<()> {
        let mut interfaces = self.interfaces.lock();
        if let Some(iface) = interfaces.get_mut(name) {
            iface.up = true;
            log::info!("Interface {} is up", name);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Bring interface down
    pub fn interface_down(&self, name: &str) -> ServiceResult<()> {
        let mut interfaces = self.interfaces.lock();
        if let Some(iface) = interfaces.get_mut(name) {
            iface.up = false;
            log::info!("Interface {} is down", name);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Set IP address
    pub fn set_ip_address(&self, name: &str, ip: &str, netmask: &str) -> ServiceResult<()> {
        let mut interfaces = self.interfaces.lock();
        if let Some(iface) = interfaces.get_mut(name) {
            iface.ip_addresses = vec![ip.to_string()];
            iface.netmask = netmask.to_string();
            log::info!("Set IP {} on interface {}", ip, name);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Set DNS servers
    pub fn set_dns(&self, dns_servers: &[String]) -> ServiceResult<()> {
        self.network_config.dns_servers = dns_servers.to_vec();

        // Update all interfaces
        let mut interfaces = self.interfaces.lock();
        for iface in interfaces.values_mut() {
            iface.dns_servers = dns_servers.to_vec();
        }

        log::info!("Set DNS servers: {:?}", dns_servers);
        Ok(())
    }

    /// Get DNS servers
    pub fn get_dns(&self) -> Vec<String> {
        self.network_config.dns_servers.clone()
    }

    /// Get routes
    pub fn get_routes(&self) -> Vec<Route> {
        self.routes.lock().clone()
    }

    /// Add a route
    pub fn add_route(&self, route: Route) -> ServiceResult<()> {
        let mut routes = self.routes.lock();
        routes.push(route);
        log::info!("Added route");
        Ok(())
    }

    /// Remove a route
    pub fn remove_route(&self, destination: &str) -> ServiceResult<()> {
        let mut routes = self.routes.lock();
        let index = routes.iter().position(|r| r.destination == destination);
        if let Some(idx) = index {
            routes.remove(idx);
            log::info!("Removed route to {}", destination);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Run DHCP client
    pub fn run_dhcp(&self) -> ServiceResult<()> {
        if !self.network_config.dhcp_enabled {
            return Ok(());
        }

        log::info!("Running DHCP client");

        // TODO: Implement DHCP client
        // For now, use static IP

        // Simulate DHCP response
        let mut interfaces = self.interfaces.lock();
        if let Some(iface) = interfaces.get_mut("eth0") {
            iface.ip_addresses = vec!["192.168.1.100".to_string()];
            iface.netmask = "255.255.255.0".to_string();
            iface.gateway = Some("192.168.1.1".to_string());
        }

        Ok(())
    }

    /// Run the network service main loop
    pub fn run(&self) {
        log::info!("Network service running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Discover interfaces
            if let Err(e) = self.discover_interfaces() {
                log::error!("Interface discovery failed: {:?}", e);
            }

            // Run DHCP if enabled
            if self.network_config.dhcp_enabled {
                let _ = self.run_dhcp();
            }

            // Update statistics
            self.update_stats();

            syro_std::thread::sleep(self.network_config.scan_interval * 1000);
        }

        log::info!("Network service stopping");
    }

    /// Update interface statistics
    fn update_stats(&self) {
        // TODO: Get real statistics from kernel
        let mut stats = self.stats.lock();
        let interfaces = self.interfaces.lock();

        for (name, _) in interfaces.iter() {
            stats.insert(name.clone(), InterfaceStats {
                rx_bytes: 0,
                tx_bytes: 0,
                rx_packets: 0,
                tx_packets: 0,
                rx_errors: 0,
                tx_errors: 0,
                rx_dropped: 0,
                tx_dropped: 0,
            });
        }
    }
}

impl Service for NetworkService {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn service_type(&self) -> ServiceType {
        ServiceType::System
    }

    fn status(&self) -> ServiceStatus {
        *self.status.lock()
    }

    fn start(&self) -> ServiceResult<()> {
        if self.status().is_running() {
            return Err(ServiceError::AlreadyRunning);
        }

        log::info!("Starting network service...");

        *self.status.lock() = ServiceStatus::Starting;

        // Initial interface discovery
        if let Err(e) = self.discover_interfaces() {
            log::error!("Initial interface discovery failed: {:?}", e);
        }

        // Run DHCP
        if let Err(e) = self.run_dhcp() {
            log::error!("DHCP failed: {:?}", e);
        }

        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping network service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: NetworkHealthCheck = NetworkHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Network health check
struct NetworkHealthCheck;

impl HealthCheck for NetworkHealthCheck {
    fn name(&self) -> &str {
        "network_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("network") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Network service is healthy");
            }
        }
        HealthCheckResult::unhealthy("Network service is not running")
    }
}

/// Global network service instance
static NETWORK_SERVICE: NetworkService = NetworkService::new();

/// Initialize the network service
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(NETWORK_SERVICE))
}

/// Discover interfaces
pub fn discover_interfaces() -> ServiceResult<Vec<NetworkInterface>> {
    NETWORK_SERVICE.discover_interfaces()
}

/// Get an interface
pub fn get_interface(name: &str) -> Option<NetworkInterface> {
    NETWORK_SERVICE.get_interface(name)
}

/// Get all interfaces
pub fn get_interfaces() -> Vec<NetworkInterface> {
    NETWORK_SERVICE.get_interfaces()
}

/// Interface up
pub fn interface_up(name: &str) -> ServiceResult<()> {
    NETWORK_SERVICE.interface_up(name)
}

/// Interface down
pub fn interface_down(name: &str) -> ServiceResult<()> {
    NETWORK_SERVICE.interface_down(name)
}

/// Set IP address
pub fn set_ip_address(name: &str, ip: &str, netmask: &str) -> ServiceResult<()> {
    NETWORK_SERVICE.set_ip_address(name, ip, netmask)
}

/// Set DNS
pub fn set_dns(dns_servers: &[String]) -> ServiceResult<()> {
    NETWORK_SERVICE.set_dns(dns_servers)
}

/// Get DNS
pub fn get_dns() -> Vec<String> {
    NETWORK_SERVICE.get_dns()
}

/// Get routes
pub fn get_routes() -> Vec<Route> {
    NETWORK_SERVICE.get_routes()
}

/// Add route
pub fn add_route(route: Route) -> ServiceResult<()> {
    NETWORK_SERVICE.add_route(route)
}

/// Remove route
pub fn remove_route(destination: &str) -> ServiceResult<()> {
    NETWORK_SERVICE.remove_route(destination)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Network Service v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize network service: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("network") {
        log::error!("Failed to start network service: {:?}", e);
        return 1;
    }

    log::info!("Network service started successfully");
    0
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