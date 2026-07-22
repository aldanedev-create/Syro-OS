//! Icon asset types.

use std::sync::Arc;

use crate::AssetId;

/// A requested logical icon size in device-independent pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconSize(pub u16);

impl IconSize {
    /// Creates an icon-size request, rejecting zero-sized icons.
    pub fn new(size: u16) -> Option<Self> {
        (size != 0).then_some(Self(size))
    }
}

/// A packaged icon. Raster scaling is intentionally performed by the UI backend.
#[derive(Clone, Debug)]
pub struct Icon {
    /// Logical identifier used to request the icon.
    pub id: AssetId,
    /// Requested display size.
    pub requested_size: IconSize,
    /// Media type determined from the manifest filename.
    pub media_type: &'static str,
    /// Encoded source bytes.
    pub bytes: Arc<[u8]>,
}
