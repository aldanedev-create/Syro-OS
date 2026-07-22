//! Encoded image assets.

use std::sync::Arc;

/// An encoded image supplied by the asset provider.
#[derive(Clone, Debug)]
pub struct ImageAsset {
    /// Media type determined from the manifest filename.
    pub media_type: &'static str,
    /// Source bytes. Decoding is owned by the caller's graphics backend.
    pub bytes: Arc<[u8]>,
}
