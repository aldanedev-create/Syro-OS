//! Syro OS Audio Service
//!
//! This service manages audio devices and playback including:
//! - Audio device discovery and management
//! - Audio playback and recording
//! - Volume control
//! - Mixing and routing
//! - Audio effects
//! - Audio device enumeration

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

/// Audio device
#[derive(Debug, Clone)]
pub struct AudioDevice {
    /// Device ID
    pub id: String,
    /// Device name
    pub name: String,
    /// Device description
    pub description: String,
    /// Device type
    pub device_type: AudioDeviceType,
    /// Input flag
    pub input: bool,
    /// Output flag
    pub output: bool,
    /// Default flag
    pub default: bool,
    /// Sample rate
    pub sample_rate: u32,
    /// Channels
    pub channels: u8,
    /// Bit depth
    pub bit_depth: u8,
    /// Volume (0-100)
    pub volume: u8,
    /// Muted flag
    pub muted: bool,
    /// Active flag
    pub active: bool,
}

/// Audio device type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioDeviceType {
    /// Built-in audio
    Builtin,
    /// USB audio
    Usb,
    /// Bluetooth audio
    Bluetooth,
    /// HDMI audio
    Hdmi,
    /// Virtual device
    Virtual,
    /// Unknown
    Unknown,
}

impl AudioDeviceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Builtin => "builtin",
            Self::Usb => "usb",
            Self::Bluetooth => "bluetooth",
            Self::Hdmi => "hdmi",
            Self::Virtual => "virtual",
            Self::Unknown => "unknown",
        }
    }
}

/// Audio format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    /// PCM 16-bit
    Pcm16,
    /// PCM 24-bit
    Pcm24,
    /// PCM 32-bit
    Pcm32,
    /// Float 32-bit
    Float32,
    /// Float 64-bit
    Float64,
    /// MP3
    Mp3,
    /// AAC
    Aac,
    /// Vorbis
    Vorbis,
    /// Opus
    Opus,
    /// FLAC
    Flac,
}

/// Audio buffer
#[derive(Debug, Clone)]
pub struct AudioBuffer {
    /// Buffer data
    pub data: Vec<u8>,
    /// Format
    pub format: AudioFormat,
    /// Sample rate
    pub sample_rate: u32,
    /// Channels
    pub channels: u8,
    /// Duration in milliseconds
    pub duration_ms: u64,
}

/// Audio sink trait
pub trait AudioSink: Send + Sync {
    /// Write audio data
    fn write(&self, data: &[u8]) -> ServiceResult<usize>;

    /// Get buffer size
    fn buffer_size(&self) -> usize;

    /// Get remaining space
    fn remaining(&self) -> usize;

    /// Flush the sink
    fn flush(&self) -> ServiceResult<()>;

    /// Close the sink
    fn close(&self) -> ServiceResult<()>;
}

/// Audio service configuration
#[derive(Debug, Clone)]
pub struct AudioConfig {
    /// Default output device
    pub default_output: String,
    /// Default input device
    pub default_input: String,
    /// Default volume (0-100)
    pub default_volume: u8,
    /// Sample rate
    pub sample_rate: u32,
    /// Channels
    pub channels: u8,
    /// Buffer size in milliseconds
    pub buffer_ms: u64,
    /// Master volume
    pub master_volume: u8,
    /// Muted flag
    pub muted: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            default_output: "builtin".to_string(),
            default_input: "builtin".to_string(),
            default_volume: 50,
            sample_rate: 48000,
            channels: 2,
            buffer_ms: 100,
            master_volume: 70,
            muted: false,
        }
    }
}

/// Audio service implementation
pub struct AudioService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Audio configuration
    audio_config: AudioConfig,
    /// Audio devices
    devices: syro_service_common::service::Mutex<BTreeMap<String, AudioDevice>>,
    /// Output devices
    outputs: syro_service_common::service::Mutex<Vec<String>>,
    /// Input devices
    inputs: syro_service_common::service::Mutex<Vec<String>>,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
    /// Device counter
    device_counter: AtomicU64,
    /// Master volume
    master_volume: AtomicU64,
}

impl AudioService {
    /// Create a new audio service
    pub fn new() -> Self {
        let config = ServiceConfig::new("audio")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Audio Service")
            .service_type(ServiceType::System)
            .required(false)
            .startup_timeout(5000)
            .shutdown_timeout(3000);

        Self {
            id: "audio".to_string(),
            name: "Audio Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            audio_config: AudioConfig::default(),
            devices: syro_service_common::service::Mutex::new(BTreeMap::new()),
            outputs: syro_service_common::service::Mutex::new(Vec::new()),
            inputs: syro_service_common::service::Mutex::new(Vec::new()),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
            device_counter: AtomicU64::new(1),
            master_volume: AtomicU64::new(70),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/audio.toml
        self.audio_config = AudioConfig::default();
        self.master_volume.store(self.audio_config.master_volume as u64, Ordering::SeqCst);
        Ok(())
    }

    /// Discover audio devices
    pub fn discover_devices(&self) -> ServiceResult<Vec<AudioDevice>> {
        let mut devices = Vec::new();

        // TODO: Actually discover devices from kernel
        // For now, simulate devices

        // Built-in output
        let builtin_out = AudioDevice {
            id: "builtin-out".to_string(),
            name: "Built-in Audio".to_string(),
            description: "Built-in audio output".to_string(),
            device_type: AudioDeviceType::Builtin,
            input: false,
            output: true,
            default: true,
            sample_rate: 48000,
            channels: 2,
            bit_depth: 16,
            volume: self.audio_config.default_volume,
            muted: false,
            active: true,
        };
        devices.push(builtin_out);

        // Built-in input
        let builtin_in = AudioDevice {
            id: "builtin-in".to_string(),
            name: "Built-in Microphone".to_string(),
            description: "Built-in microphone input".to_string(),
            device_type: AudioDeviceType::Builtin,
            input: true,
            output: false,
            default: true,
            sample_rate: 48000,
            channels: 1,
            bit_depth: 16,
            volume: 70,
            muted: false,
            active: true,
        };
        devices.push(builtin_in);

        // USB audio device
        let usb = AudioDevice {
            id: "usb-audio".to_string(),
            name: "USB Audio".to_string(),
            description: "USB audio device".to_string(),
            device_type: AudioDeviceType::Usb,
            input: true,
            output: true,
            default: false,
            sample_rate: 44100,
            channels: 2,
            bit_depth: 16,
            volume: 50,
            muted: false,
            active: false,
        };
        devices.push(usb);

        // Update device list
        let mut device_map = self.devices.lock();
        let mut outputs = self.outputs.lock();
        let mut inputs = self.inputs.lock();

        device_map.clear();
        outputs.clear();
        inputs.clear();

        for dev in &devices {
            device_map.insert(dev.id.clone(), dev.clone());
            if dev.output {
                outputs.push(dev.id.clone());
            }
            if dev.input {
                inputs.push(dev.id.clone());
            }
        }

        log::info!("Discovered {} audio devices", devices.len());
        Ok(devices)
    }

    /// Get a device by ID
    pub fn get_device(&self, id: &str) -> Option<AudioDevice> {
        self.devices.lock().get(id).cloned()
    }

    /// Get all devices
    pub fn get_devices(&self) -> Vec<AudioDevice> {
        self.devices.lock().values().cloned().collect()
    }

    /// Get output devices
    pub fn get_output_devices(&self) -> Vec<AudioDevice> {
        let devices = self.devices.lock();
        let outputs = self.outputs.lock();

        outputs.iter()
            .filter_map(|id| devices.get(id))
            .cloned()
            .collect()
    }

    /// Get input devices
    pub fn get_input_devices(&self) -> Vec<AudioDevice> {
        let devices = self.devices.lock();
        let inputs = self.inputs.lock();

        inputs.iter()
            .filter_map(|id| devices.get(id))
            .cloned()
            .collect()
    }

    /// Get default output device
    pub fn get_default_output(&self) -> Option<AudioDevice> {
        let devices = self.devices.lock();
        devices.values()
            .find(|d| d.output && d.default)
            .cloned()
    }

    /// Get default input device
    pub fn get_default_input(&self) -> Option<AudioDevice> {
        let devices = self.devices.lock();
        devices.values()
            .find(|d| d.input && d.default)
            .cloned()
    }

    /// Set output volume for a device
    pub fn set_volume(&self, device_id: &str, volume: u8) -> ServiceResult<()> {
        let mut devices = self.devices.lock();
        if let Some(device) = devices.get_mut(device_id) {
            device.volume = volume.min(100);
            log::debug!("Set volume for {} to {}%", device_id, volume);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Get output volume for a device
    pub fn get_volume(&self, device_id: &str) -> ServiceResult<u8> {
        let devices = self.devices.lock();
        if let Some(device) = devices.get(device_id) {
            Ok(device.volume)
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Mute a device
    pub fn mute(&self, device_id: &str) -> ServiceResult<()> {
        let mut devices = self.devices.lock();
        if let Some(device) = devices.get_mut(device_id) {
            device.muted = true;
            log::debug!("Muted device {}", device_id);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Unmute a device
    pub fn unmute(&self, device_id: &str) -> ServiceResult<()> {
        let mut devices = self.devices.lock();
        if let Some(device) = devices.get_mut(device_id) {
            device.muted = false;
            log::debug!("Unmuted device {}", device_id);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Check if a device is muted
    pub fn is_muted(&self, device_id: &str) -> ServiceResult<bool> {
        let devices = self.devices.lock();
        if let Some(device) = devices.get(device_id) {
            Ok(device.muted)
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Set master volume
    pub fn set_master_volume(&self, volume: u8) {
        let volume = volume.min(100);
        self.master_volume.store(volume as u64, Ordering::SeqCst);
        self.audio_config.master_volume = volume;
        log::info!("Master volume set to {}%", volume);
    }

    /// Get master volume
    pub fn get_master_volume(&self) -> u8 {
        self.master_volume.load(Ordering::Acquire) as u8
    }

    /// Mute master
    pub fn mute_master(&self) {
        self.audio_config.muted = true;
        log::info!("Master muted");
    }

    /// Unmute master
    pub fn unmute_master(&self) {
        self.audio_config.muted = false;
        log::info!("Master unmuted");
    }

    /// Check if master is muted
    pub fn is_master_muted(&self) -> bool {
        self.audio_config.muted
    }

    /// Play audio data
    pub fn play_audio(&self, data: &[u8], format: AudioFormat, sample_rate: u32, channels: u8) -> ServiceResult<()> {
        if self.is_master_muted() {
            return Ok(());
        }

        // TODO: Actually play audio
        // This would send audio to the default output device

        log::debug!("Playing audio: {} bytes, {} Hz, {} channels", 
            data.len(), sample_rate, channels);

        // Simulate playback delay based on data size
        let duration_ms = (data.len() as u64 * 1000) / (sample_rate as u64 * channels as u64 * 2);
        syro_std::thread::sleep(duration_ms);

        Ok(())
    }

    /// Play a sound from the system sounds
    pub fn play_sound(&self, sound_name: &str) -> ServiceResult<()> {
        // TODO: Load and play system sound
        log::debug!("Playing sound: {}", sound_name);
        
        // Simulate playing a sound
        match sound_name {
            "notify" | "info" | "warning" | "error" => {
                // These are system sounds
                syro_std::thread::sleep(500);
                log::debug!("Played system sound: {}", sound_name);
                Ok(())
            }
            _ => Err(ServiceError::NotFound),
        }
    }

    /// Create an audio sink
    pub fn create_sink(&self, device_id: &str) -> ServiceResult<Box<dyn AudioSink>> {
        // Check if device exists
        let devices = self.devices.lock();
        if !devices.contains_key(device_id) {
            return Err(ServiceError::NotFound);
        }

        // TODO: Create actual audio sink
        // For now, return a dummy sink
        Ok(Box::new(DummyAudioSink))
    }

    /// Run the audio service main loop
    pub fn run(&self) {
        log::info!("Audio service running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Check for new devices periodically
            if let Err(e) = self.discover_devices() {
                log::error!("Device discovery failed: {:?}", e);
            }

            syro_std::thread::sleep(30000);
        }

        log::info!("Audio service stopping");
    }
}

/// Dummy audio sink for testing
struct DummyAudioSink;

impl AudioSink for DummyAudioSink {
    fn write(&self, data: &[u8]) -> ServiceResult<usize> {
        // Simulate writing
        Ok(data.len())
    }

    fn buffer_size(&self) -> usize {
        1024 * 1024 // 1 MB
    }

    fn remaining(&self) -> usize {
        1024 * 1024
    }

    fn flush(&self) -> ServiceResult<()> {
        Ok(())
    }

    fn close(&self) -> ServiceResult<()> {
        Ok(())
    }
}

impl Service for AudioService {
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

        log::info!("Starting audio service...");

        *self.status.lock() = ServiceStatus::Starting;

        // Initial device discovery
        if let Err(e) = self.discover_devices() {
            log::error!("Initial device discovery failed: {:?}", e);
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

        log::info!("Stopping audio service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: AudioHealthCheck = AudioHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Audio health check
struct AudioHealthCheck;

impl HealthCheck for AudioHealthCheck {
    fn name(&self) -> &str {
        "audio_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("audio") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Audio service is healthy");
            }
        }
        HealthCheckResult::unhealthy("Audio service is not running")
    }
}

/// Global audio service instance
static AUDIO_SERVICE: AudioService = AudioService::new();

/// Initialize the audio service
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(AUDIO_SERVICE))
}

/// Discover devices
pub fn discover_devices() -> ServiceResult<Vec<AudioDevice>> {
    AUDIO_SERVICE.discover_devices()
}

/// Get a device
pub fn get_device(id: &str) -> Option<AudioDevice> {
    AUDIO_SERVICE.get_device(id)
}

/// Get all devices
pub fn get_devices() -> Vec<AudioDevice> {
    AUDIO_SERVICE.get_devices()
}

/// Get output devices
pub fn get_output_devices() -> Vec<AudioDevice> {
    AUDIO_SERVICE.get_output_devices()
}

/// Get input devices
pub fn get_input_devices() -> Vec<AudioDevice> {
    AUDIO_SERVICE.get_input_devices()
}

/// Get default output
pub fn get_default_output() -> Option<AudioDevice> {
    AUDIO_SERVICE.get_default_output()
}

/// Get default input
pub fn get_default_input() -> Option<AudioDevice> {
    AUDIO_SERVICE.get_default_input()
}

/// Set volume
pub fn set_volume(device_id: &str, volume: u8) -> ServiceResult<()> {
    AUDIO_SERVICE.set_volume(device_id, volume)
}

/// Get volume
pub fn get_volume(device_id: &str) -> ServiceResult<u8> {
    AUDIO_SERVICE.get_volume(device_id)
}

/// Mute device
pub fn mute(device_id: &str) -> ServiceResult<()> {
    AUDIO_SERVICE.mute(device_id)
}

/// Unmute device
pub fn unmute(device_id: &str) -> ServiceResult<()> {
    AUDIO_SERVICE.unmute(device_id)
}

/// Is muted
pub fn is_muted(device_id: &str) -> ServiceResult<bool> {
    AUDIO_SERVICE.is_muted(device_id)
}

/// Set master volume
pub fn set_master_volume(volume: u8) {
    AUDIO_SERVICE.set_master_volume(volume)
}

/// Get master volume
pub fn get_master_volume() -> u8 {
    AUDIO_SERVICE.get_master_volume()
}

/// Mute master
pub fn mute_master() {
    AUDIO_SERVICE.mute_master()
}

/// Unmute master
pub fn unmute_master() {
    AUDIO_SERVICE.unmute_master()
}

/// Is master muted
pub fn is_master_muted() -> bool {
    AUDIO_SERVICE.is_master_muted()
}

/// Play audio
pub fn play_audio(data: &[u8], format: AudioFormat, sample_rate: u32, channels: u8) -> ServiceResult<()> {
    AUDIO_SERVICE.play_audio(data, format, sample_rate, channels)
}

/// Play sound
pub fn play_sound(sound_name: &str) -> ServiceResult<()> {
    AUDIO_SERVICE.play_sound(sound_name)
}

/// Create sink
pub fn create_sink(device_id: &str) -> ServiceResult<Box<dyn AudioSink>> {
    AUDIO_SERVICE.create_sink(device_id)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Audio Service v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize audio service: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("audio") {
        log::error!("Failed to start audio service: {:?}", e);
        return 1;
    }

    log::info!("Audio service started successfully");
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