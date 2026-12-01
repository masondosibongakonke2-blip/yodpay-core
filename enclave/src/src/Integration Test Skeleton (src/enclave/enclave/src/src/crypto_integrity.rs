//! Hybrid post-quantum ready cryptography + content-addressed integrity
//! 
//! - Ed25519 for speed
//! - Trait abstraction ready for ML-DSA / Dilithium
//! - BLAKE3 primary + SHA-256 secondary
//! - Zeroization of sensitive material

use blake3;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("Invalid signature")]
    InvalidSignature,
    #[error("Key generation failed")]
    KeyGenerationFailed,
    #[error("Serialization error")]
    SerializationError,
}

/// Hybrid keypair (Ed25519 + future post-quantum slot)
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct HybridKeypair {
    ed25519: SigningKey,
    // Future: dilithium_sk: ...,
}

impl HybridKeypair {
    /// Generate a new hybrid keypair
    pub fn generate() -> Self {
        let ed25519 = SigningKey::generate(&mut OsRng);
        Self { ed25519 }
    }

    /// Return the Ed25519 verifying key (public)
    pub fn public_key(&self) -> VerifyingKey {
        self.ed25519.verifying_key()
    }

    /// Sign a message with the hybrid scheme
    pub fn sign_hybrid(&self, message: &[u8]) -> HybridSignature {
        let ed_sig = self.ed25519.sign(message);
        HybridSignature {
            ed25519: ed_sig.to_bytes().to_vec(),
            // Future: dilithium signature
        }
    }

    /// Verify a hybrid signature
    pub fn verify_hybrid(
        public_key: &VerifyingKey,
        message: &[u8],
        signature: &HybridSignature,
    ) -> Result<(), CryptoError> {
        let sig = Signature::from_slice(&signature.ed25519)
            .map_err(|_| CryptoError::InvalidSignature)?;
        public_key
            .verify(message, &sig)
            .map_err(|_| CryptoError::InvalidSignature)
    }
}

/// Hybrid signature container
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HybridSignature {
    pub ed25519: Vec<u8>,
    // pub dilithium: Vec<u8>,
}

/// Primary content-addressed hash (BLAKE3)
#[inline]
pub fn content_address(data: &[u8]) -> [u8; 32] {
    *blake3::hash(data).as_bytes()
}

/// Dual hash: BLAKE3 + SHA-256
pub fn dual_hash(data: &[u8]) -> ([u8; 32], [u8; 32]) {
    let blake = content_address(data);
    let mut hasher = Sha256::new();
    hasher.update(data);
    let sha: [u8; 32] = hasher.finalize().into();
    (blake, sha)
}

/// Verify that data matches the expected BLAKE3 content address
#[inline]
pub fn verify_content_address(data: &[u8], expected: &[u8; 32]) -> bool {
    content_address(data) == *expected
}

/// Verify both BLAKE3 and SHA-256
pub fn verify_dual_hash(
    data: &[u8],
    expected_blake: &[u8; 32],
    expected_sha: &[u8; 32],
) -> bool {
    let (blake, sha) = dual_hash(data);
    blake == *expected_blake && sha == *expected_sha
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_address_stability() {
        let data = b"yodpay offline packet";
        let h1 = content_address(data);
        let h2 = content_address(data);
        assert_eq!(h1, h2);
    }

    #[test]
    fn test_hybrid_sign_verify() {
        let kp = HybridKeypair::generate();
        let msg = b"test transaction";
        let sig = kp.sign_hybrid(msg);
        let pk = kp.public_key();
        assert!(HybridKeypair::verify_hybrid(&pk, msg, &sig).is_ok());
    }
      }
