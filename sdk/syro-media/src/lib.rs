//! Syro OS Media SDK
//!
//! This crate provides media functionality for Syro OS applications including:
//! - Audio playback and recording
//! - Video playback
//! - Image handling (decode, encode, resize)
//! - Media device management
//! - Volume control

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
use core::sync::atomic::{AtomicBool, Ordering};

// Re-export SDK types
pub use syro_sdk::{SdkResult, SdkError};

/// Media version
pub const MEDIA_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Media initialization state
static MEDIA_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the media SDK
pub fn init() -> Result<(), MediaError> {
    if MEDIA_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize media subsystems
    // TODO: Initialize audio, video, image subsystems

    MEDIA_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Media SDK initialized");
    Ok(())
}

/// Shutdown the media SDK
pub fn shutdown() {
    if !MEDIA_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    MEDIA_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Media SDK shutdown");
}

/// Check if the media SDK is initialized
pub fn is_initialized() -> bool {
    MEDIA_INITIALIZED.load(Ordering::Acquire)
}

/// Media error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// Device not found
    DeviceNotFound,
    /// Device not available
    DeviceNotAvailable,
    /// Invalid format
    InvalidFormat,
    /// Invalid data
    InvalidData,
    /// Out of memory
    OutOfMemory,
    /// Permission denied
    PermissionDenied,
    /// I/O error
    IoError,
    /// Not supported
    NotSupported,
    /// NotImplemented
    NotImplemented,
    /// Audio error
    AudioError,
    /// Video error
    VideoError,
    /// Image error
    ImageError,
}

impl core::fmt::Display for MediaError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Media SDK not initialized"),
            Self::AlreadyInitialized => write!(f, "Media SDK already initialized"),
            Self::DeviceNotFound => write!(f, "Media device not found"),
            Self::DeviceNotAvailable => write!(f, "Media device not available"),
            Self::InvalidFormat => write!(f, "Invalid media format"),
            Self::InvalidData => write!(f, "Invalid media data"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::IoError => write!(f, "I/O error"),
            Self::NotSupported => write!(f, "Not supported"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::AudioError => write!(f, "Audio error"),
            Self::VideoError => write!(f, "Video error"),
            Self::ImageError => write!(f, "Image error"),
        }
    }
}

/// Media result type
pub type MediaResult<T> = core::result::Result<T, MediaError>;

/// Convert MediaError to SdkError
impl From<MediaError> for syro_sdk::SdkError {
    fn from(err: MediaError) -> Self {
        match err {
            MediaError::NotInitialized => syro_sdk::SdkError::NotInitialized,
            MediaError::AlreadyInitialized => syro_sdk::SdkError::AlreadyInitialized,
            MediaError::DeviceNotFound => syro_sdk::SdkError::ServiceNotFound,
            MediaError::DeviceNotAvailable => syro_sdk::SdkError::PermissionDenied,
            MediaError::InvalidFormat => syro_sdk::SdkError::InvalidArgument,
            MediaError::InvalidData => syro_sdk::SdkError::InvalidArgument,
            MediaError::OutOfMemory => syro_sdk::SdkError::OutOfMemory,
            MediaError::PermissionDenied => syro_sdk::SdkError::PermissionDenied,
            MediaError::IoError => syro_sdk::SdkError::InvalidState,
            MediaError::NotSupported => syro_sdk::SdkError::NotImplemented,
            MediaError::NotImplemented => syro_sdk::SdkError::NotImplemented,
            MediaError::AudioError => syro_sdk::SdkError::InvalidState,
            MediaError::VideoError => syro_sdk::SdkError::InvalidState,
            MediaError::ImageError => syro_sdk::SdkError::InvalidState,
        }
    }
}

// ============================================================================
// Audio
// ============================================================================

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

impl AudioFormat {
    /// Get the format name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Pcm16 => "PCM16",
            Self::Pcm24 => "PCM24",
            Self::Pcm32 => "PCM32",
            Self::Float32 => "FLOAT32",
            Self::Float64 => "FLOAT64",
            Self::Mp3 => "MP3",
            Self::Aac => "AAC",
            Self::Vorbis => "VORBIS",
            Self::Opus => "OPUS",
            Self::Flac => "FLAC",
        }
    }
}

/// Audio device
#[derive(Debug, Clone)]
pub struct AudioDevice {
    /// Device ID
    pub id: String,
    /// Device name
    pub name: String,
    /// Device description
    pub description: String,
    /// Output flag
    pub output: bool,
    /// Input flag
    pub input: bool,
    /// Default flag
    pub default: bool,
    /// Sample rate
    pub sample_rate: u32,
    /// Channels
    pub channels: u8,
    /// Bit depth
    pub bit_depth: u8,
}

/// Audio playback
pub struct AudioPlayer {
    /// Device ID
    device_id: String,
    /// Volume (0-100)
    volume: u8,
    /// Playing flag
    playing: AtomicBool,
}

impl AudioPlayer {
    /// Create a new audio player
    pub fn new(device_id: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
            volume: 70,
            playing: AtomicBool::new(false),
        }
    }

    /// Play audio data
    pub fn play(&self, data: &[u8], format: AudioFormat, sample_rate: u32, channels: u8) -> MediaResult<()> {
        if !crate::is_initialized() {
            return Err(MediaError::NotInitialized);
        }

        // TODO: Implement audio playback
        log::debug!("Playing audio: {} bytes, {} Hz, {} channels, format: {}",
            data.len(), sample_rate, channels, format.name());

        self.playing.store(true, Ordering::Release);
        Ok(())
    }

    /// Stop playback
    pub fn stop(&self) {
        self.playing.store(false, Ordering::Release);
        log::debug!("Audio playback stopped");
    }

    /// Pause playback
    pub fn pause(&self) {
        self.playing.store(false, Ordering::Release);
        log::debug!("Audio playback paused");
    }

    /// Resume playback
    pub fn resume(&self) {
        self.playing.store(true, Ordering::Release);
        log::debug!("Audio playback resumed");
    }

    /// Set volume
    pub fn set_volume(&mut self, volume: u8) {
        self.volume = volume.min(100);
        log::debug!("Volume set to {}%", self.volume);
    }

    /// Get volume
    pub fn volume(&self) -> u8 {
        self.volume
    }

    /// Check if playing
    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Acquire)
    }

    /// Get the device ID
    pub fn device_id(&self) -> &str {
        &self.device_id
    }
}

/// Audio recorder
pub struct AudioRecorder {
    /// Device ID
    device_id: String,
    /// Recording flag
    recording: AtomicBool,
}

impl AudioRecorder {
    /// Create a new audio recorder
    pub fn new(device_id: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
            recording: AtomicBool::new(false),
        }
    }

    /// Start recording
    pub fn start_recording(&self, format: AudioFormat, sample_rate: u32, channels: u8) -> MediaResult<()> {
        if !crate::is_initialized() {
            return Err(MediaError::NotInitialized);
        }

        // TODO: Implement audio recording
        log::debug!("Starting recording: {} Hz, {} channels, format: {}",
            sample_rate, channels, format.name());

        self.recording.store(true, Ordering::Release);
        Ok(())
    }

    /// Stop recording
    pub fn stop_recording(&self) -> Vec<u8> {
        self.recording.store(false, Ordering::Release);
        log::debug!("Recording stopped");
        Vec::new()
    }

    /// Check if recording
    pub fn is_recording(&self) -> bool {
        self.recording.load(Ordering::Acquire)
    }

    /// Get the device ID
    pub fn device_id(&self) -> &str {
        &self.device_id
    }
}

/// Get audio devices
pub fn get_audio_devices() -> MediaResult<Vec<AudioDevice>> {
    // TODO: Implement device enumeration
    let mut devices = Vec::new();

    devices.push(AudioDevice {
        id: "default".to_string(),
        name: "Default Audio".to_string(),
        description: "Default audio device".to_string(),
        output: true,
        input: true,
        default: true,
        sample_rate: 48000,
        channels: 2,
        bit_depth: 16,
    });

    devices.push(AudioDevice {
        id: "builtin".to_string(),
        name: "Built-in Audio".to_string(),
        description: "Built-in audio device".to_string(),
        output: true,
        input: false,
        default: false,
        sample_rate: 48000,
        channels: 2,
        bit_depth: 16,
    });

    Ok(devices)
}

// ============================================================================
// Image
// ============================================================================

/// Image format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// PNG
    Png,
    /// JPEG
    Jpeg,
    /// GIF
    Gif,
    /// BMP
    Bmp,
    /// TIFF
    Tiff,
    /// WebP
    WebP,
    /// SVG
    Svg,
}

impl ImageFormat {
    /// Get the format name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::Gif => "GIF",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::WebP => "WebP",
            Self::Svg => "SVG",
        }
    }
}

/// Image
#[derive(Debug, Clone)]
pub struct Image {
    /// Width in pixels
    pub width: u32,
    /// Height in pixels
    pub height: u32,
    /// Pixel data (RGBA)
    pub data: Vec<u8>,
}

impl Image {
    /// Create a new image
    pub fn new(width: u32, height: u32) -> Self {
        let data = vec![0; (width * height * 4) as usize];
        Self { width, height, data }
    }

    /// Get a pixel
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let idx = (y * self.width + x) as usize * 4;
        let mut pixel = [0u8; 4];
        pixel.copy_from_slice(&self.data[idx..idx + 4]);
        Some(pixel)
    }

    /// Set a pixel
    pub fn set_pixel(&mut self, x: u32, y: u32, pixel: [u8; 4]) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }

        let idx = (y * self.width + x) as usize * 4;
        self.data[idx..idx + 4].copy_from_slice(&pixel);
        true
    }

    /// Resize the image
    pub fn resize(&self, new_width: u32, new_height: u32) -> Self {
        // TODO: Implement image resizing (nearest neighbor for now)
        let mut new_image = Image::new(new_width, new_height);
        let x_ratio = self.width as f32 / new_width as f32;
        let y_ratio = self.height as f32 / new_height as f32;

        for y in 0..new_height {
            for x in 0..new_width {
                let src_x = (x as f32 * x_ratio) as u32;
                let src_y = (y as f32 * y_ratio) as u32;
                if let Some(pixel) = self.get_pixel(src_x, src_y) {
                    new_image.set_pixel(x, y, pixel);
                }
            }
        }

        new_image
    }

    /// Encode the image to a format
    pub fn encode(&self, format: ImageFormat) -> MediaResult<Vec<u8>> {
        // TODO: Implement encoding
        log::debug!("Encoding image to: {}", format.name());
        Ok(Vec::new())
    }

    /// Decode an image from data
    pub fn decode(data: &[u8]) -> MediaResult<Self> {
        // TODO: Implement decoding
        log::debug!("Decoding image: {} bytes", data.len());
        Ok(Image::new(100, 100))
    }
}

// ============================================================================
// Video
// ============================================================================

/// Video format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoFormat {
    /// H.264
    H264,
    /// H.265 (HEVC)
    H265,
    /// VP8
    Vp8,
    /// VP9
    Vp9,
    /// AV1
    Av1,
    /// MPEG-4
    Mpeg4,
    /// Theora
    Theora,
}

impl VideoFormat {
    /// Get the format name
    pub fn name(&self) -> &'static str {
        match self {
            Self::H264 => "H.264",
            Self::H265 => "H.265",
            Self::Vp8 => "VP8",
            Self::Vp9 => "VP9",
            Self::Av1 => "AV1",
            Self::Mpeg4 => "MPEG-4",
            Self::Theora => "Theora",
        }
    }
}

/// Video frame
#[derive(Debug, Clone)]
pub struct VideoFrame {
    /// Width in pixels
    pub width: u32,
    /// Height in pixels
    pub height: u32,
    /// Pixel data
    pub data: Vec<u8>,
    /// Timestamp in microseconds
    pub timestamp: u64,
    /// PTS (presentation timestamp)
    pub pts: u64,
}

impl VideoFrame {
    /// Create a new video frame
    pub fn new(width: u32, height: u32) -> Self {
        let data = vec![0; (width * height * 4) as usize];
        Self {
            width,
            height,
            data,
            timestamp: 0,
            pts: 0,
        }
    }
}

/// Video player
pub struct VideoPlayer {
    /// Audio device
    audio_device: String,
    /// Volume
    volume: u8,
    /// Playing flag
    playing: AtomicBool,
}

impl VideoPlayer {
    /// Create a new video player
    pub fn new(audio_device: &str) -> Self {
        Self {
            audio_device: audio_device.to_string(),
            volume: 70,
            playing: AtomicBool::new(false),
        }
    }

    /// Play video
    pub fn play(&self, data: &[u8], format: VideoFormat) -> MediaResult<()> {
        if !crate::is_initialized() {
            return Err(MediaError::NotInitialized);
        }

        // TODO: Implement video playback
        log::debug!("Playing video: {} bytes, format: {}", data.len(), format.name());

        self.playing.store(true, Ordering::Release);
        Ok(())
    }

    /// Stop playback
    pub fn stop(&self) {
        self.playing.store(false, Ordering::Release);
        log::debug!("Video playback stopped");
    }

    /// Pause playback
    pub fn pause(&self) {
        self.playing.store(false, Ordering::Release);
        log::debug!("Video playback paused");
    }

    /// Resume playback
    pub fn resume(&self) {
        self.playing.store(true, Ordering::Release);
        log::debug!("Video playback resumed");
    }

    /// Set volume
    pub fn set_volume(&mut self, volume: u8) {
        self.volume = volume.min(100);
        log::debug!("Volume set to {}%", self.volume);
    }

    /// Get volume
    pub fn volume(&self) -> u8 {
        self.volume
    }

    /// Check if playing
    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_media_init() {
        assert!(!is_initialized());

        let result = init();
        assert!(result.is_ok());
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }

    #[test]
    fn test_audio_format() {
        assert_eq!(AudioFormat::Pcm16.name(), "PCM16");
        assert_eq!(AudioFormat::Mp3.name(), "MP3");
        assert_eq!(AudioFormat::Flac.name(), "FLAC");
    }

    #[test]
    fn test_image() {
        let mut image = Image::new(10, 10);
        assert_eq!(image.width, 10);
        assert_eq!(image.height, 10);

        let pixel = [255, 0, 0, 255];
        image.set_pixel(0, 0, pixel);
        let result = image.get_pixel(0, 0);
        assert_eq!(result, Some(pixel));

        let resized = image.resize(20, 20);
        assert_eq!(resized.width, 20);
        assert_eq!(resized.height, 20);
    }

    #[test]
    fn test_audio_player() {
        let player = AudioPlayer::new("default");
        assert_eq!(player.volume(), 70);
        assert!(!player.is_playing());

        player.set_volume(80);
        assert_eq!(player.volume(), 80);
    }
}