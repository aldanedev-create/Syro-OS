//! Package signing and verification for Syro OS packages
//!
//! This module provides cryptographic signing and verification for packages.

use crate::{PackageResult, PackageError};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use sha2::{Sha256, Digest};
use ed25519_dalek::{
    Signature, Signer, Verifier,
    SigningKey as Ed25519SigningKey,
    VerifyingKey as Ed25519VerifyingKey,
};

/// Signature algorithm
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureAlgorithm {
    /// Ed25519 signature algorithm
    Ed25519,
    /// SHA-256 hash (for verification only)
    Sha256,
}

impl fmt::Display for SignatureAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ed25519 => write!(f, "Ed25519"),
            Self::Sha256 => write!(f, "SHA-256"),
        }
    }
}

/// Package signature
#[derive(Debug, Clone)]
pub struct PackageSignature {
    /// Signature algorithm
    pub algorithm: SignatureAlgorithm,
    /// Signature data
    pub signature: Vec<u8>,
    /// Public key (if available)
    pub public_key: Option<Vec<u8>>,
    /// Key ID (fingerprint)
    pub key_id: Option<String>,
    /// Signature timestamp
    pub timestamp: u64,
}

impl PackageSignature {
    /// Create a new package signature
    pub fn new(algorithm: SignatureAlgorithm, signature: Vec<u8>) -> Self {
        Self {
            algorithm,
            signature,
            public_key: None,
            key_id: None,
            timestamp: crate::syscall::user::clock_get(0).unwrap_or(0),
        }
    }

    /// Set the public key
    pub fn public_key(mut self, key: Vec<u8>) -> Self {
        self.public_key = Some(key);
        self
    }

    /// Set the key ID
    pub fn key_id(mut self, key_id: &str) -> Self {
        self.key_id = Some(key_id.to_string());
        self
    }

    /// Get the signature as bytes
    pub fn as_bytes(&self) -> &[u8] {
        &self.signature
    }
}

/// Signing key
#[derive(Debug, Clone)]
pub enum SigningKey {
    /// Ed25519 signing key
    Ed25519(Ed25519SigningKey),
}

impl SigningKey {
    /// Create a new Ed25519 signing key
    pub fn ed25519(key: Ed25519SigningKey) -> Self {
        Self::Ed25519(key)
    }

    /// Generate a new Ed25519 signing key
    pub fn generate_ed25519() -> Self {
        let mut rng = rand::thread_rng();
        let key = Ed25519SigningKey::generate(&mut rng);
        Self::Ed25519(key)
    }

    /// Get the public key
    pub fn public_key(&self) -> VerificationKey {
        match self {
            Self::Ed25519(key) => VerificationKey::Ed25519(key.verifying_key()),
        }
    }

    /// Get the key bytes
    pub fn as_bytes(&self) -> Vec<u8> {
        match self {
            Self::Ed25519(key) => key.to_bytes().to_vec(),
        }
    }

    /// Get the algorithm
    pub fn algorithm(&self) -> SignatureAlgorithm {
        match self {
            Self::Ed25519(_) => SignatureAlgorithm::Ed25519,
        }
    }
}

/// Verification key
#[derive(Debug, Clone, Copy)]
pub enum VerificationKey {
    /// Ed25519 verification key
    Ed25519(Ed25519VerifyingKey),
}

impl VerificationKey {
    /// Create a new Ed25519 verification key
    pub fn ed25519(key: Ed25519VerifyingKey) -> Self {
        Self::Ed25519(key)
    }

    /// Get the key bytes
    pub fn as_bytes(&self) -> Vec<u8> {
        match self {
            Self::Ed25519(key) => key.to_bytes().to_vec(),
        }
    }

    /// Get the algorithm
    pub fn algorithm(&self) -> SignatureAlgorithm {
        match self {
            Self::Ed25519(_) => SignatureAlgorithm::Ed25519,
        }
    }
}

/// Sign a package
pub fn sign_package(data: &[u8], key: &SigningKey) -> PackageResult<PackageSignature> {
    match key {
        SigningKey::Ed25519(signing_key) => {
            // Compute hash of the package
            let mut hasher = Sha256::new();
            hasher.update(data);
            let hash = hasher.finalize();

            // Sign the hash
            let signature = signing_key.sign(&hash);

            // Create signature
            Ok(PackageSignature::new(
                SignatureAlgorithm::Ed25519,
                signature.to_bytes().to_vec(),
            ))
        }
    }
}

/// Verify a package signature
pub fn verify_package(
    data: &[u8],
    signature: &PackageSignature,
    key: &VerificationKey,
) -> PackageResult<bool> {
    match (key, &signature.algorithm) {
        (VerificationKey::Ed25519(verifying_key), SignatureAlgorithm::Ed25519) => {
            // Compute hash of the package
            let mut hasher = Sha256::new();
            hasher.update(data);
            let hash = hasher.finalize();

            // Parse signature
            let sig = Signature::from_bytes(&signature.signature.try_into()
                .map_err(|_| PackageError::InvalidSignature)?);

            // Verify the signature
            Ok(verifying_key.verify(&hash, &sig).is_ok())
        }
        _ => Err(PackageError::InvalidSignature),
    }
}

/// Parse a signing key from bytes
pub fn signing_key_from_bytes(algorithm: SignatureAlgorithm, bytes: &[u8]) -> PackageResult<SigningKey> {
    match algorithm {
        SignatureAlgorithm::Ed25519 => {
            let key = Ed25519SigningKey::from_bytes(bytes)
                .map_err(|_| PackageError::InvalidSignature)?;
            Ok(SigningKey::Ed25519(key))
        }
        SignatureAlgorithm::Sha256 => {
            Err(PackageError::InvalidSignature)
        }
    }
}

/// Parse a verification key from bytes
pub fn verification_key_from_bytes(algorithm: SignatureAlgorithm, bytes: &[u8]) -> PackageResult<VerificationKey> {
    match algorithm {
        SignatureAlgorithm::Ed25519 => {
            let key = Ed25519VerifyingKey::from_bytes(bytes.try_into()
                .map_err(|_| PackageError::InvalidSignature)?)
                .map_err(|_| PackageError::InvalidSignature)?;
            Ok(VerificationKey::Ed25519(key))
        }
        SignatureAlgorithm::Sha256 => {
            Err(PackageError::InvalidSignature)
        }
    }
}

/// Generate a key pair
pub fn generate_key_pair() -> (SigningKey, VerificationKey) {
    let signing_key = SigningKey::generate_ed25519();
    let verification_key = signing_key.public_key();
    (signing_key, verification_key)
}

/// Compute the SHA-256 hash of data
pub fn compute_hash(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_generation() {
        let (signing_key, verification_key) = generate_key_pair();

        assert!(matches!(signing_key, SigningKey::Ed25519(_)));
        assert!(matches!(verification_key, VerificationKey::Ed25519(_)));
    }

    #[test]
    fn test_sign_and_verify() {
        let (signing_key, verification_key) = generate_key_pair();
        let data = b"Hello, Syro OS!";

        let signature = sign_package(data, &signing_key).unwrap();

        let result = verify_package(data, &signature, &verification_key).unwrap();
        assert!(result);

        // Test with modified data
        let modified_data = b"Hello, Syro OS! Modified";
        let result = verify_package(modified_data, &signature, &verification_key).unwrap();
        assert!(!result);
    }

    #[test]
    fn test_key_serialization() {
        let (signing_key, verification_key) = generate_key_pair();

        let key_bytes = signing_key.as_bytes();
        let parsed_key = signing_key_from_bytes(signature::SignatureAlgorithm::Ed25519, &key_bytes).unwrap();

        let sig_bytes = signature.as_bytes();
        // TODO: Test key serialization
    }
}