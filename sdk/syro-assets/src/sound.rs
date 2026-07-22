//! Encoded sound assets.

use std::sync::Arc;

use crate::AssetId;

/// A sound packaged for the audio service.
#[derive(Clone, Debug)]
pub struct SoundAsset {
    /// Logical identifier used to request the sound.
    pub id: AssetId,
    /// Media type determined from the manifest filename.
    pub media_type: &'static str,
    /// Encoded source bytes. The audio service selects a decoder explicitly.
    pub bytes: Arc<[u8]>,
}
