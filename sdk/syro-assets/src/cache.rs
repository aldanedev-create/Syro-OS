//! Thread-safe immutable asset-byte cache.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::{AssetBytes, AssetId};

/// Caches immutable encoded asset data by logical identifier.
#[derive(Default)]
pub struct AssetCache {
    entries: Mutex<HashMap<AssetId, AssetBytes>>,
}

impl AssetCache {
    /// Looks up an asset in the cache.
    pub fn get(&self, id: &AssetId) -> Option<AssetBytes> {
        self.entries.lock().ok()?.get(id).cloned()
    }

    /// Records immutable bytes for an identifier.
    pub fn insert(&self, id: AssetId, bytes: AssetBytes) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.insert(id, bytes);
        }
    }

    /// Returns the number of assets currently cached.
    pub fn len(&self) -> usize {
        self.entries.lock().map_or(0, |entries| entries.len())
    }

    /// Clears every cached byte buffer.
    pub fn clear(&self) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.clear();
        }
    }
}

/// Shared immutable data used by cache entries.
pub(crate) fn shared(bytes: Vec<u8>) -> Arc<[u8]> {
    Arc::from(bytes.into_boxed_slice())
}
