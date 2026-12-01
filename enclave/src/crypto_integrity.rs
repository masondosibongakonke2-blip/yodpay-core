use blake3;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct HybridKeypair {
    ed25519: SigningKey,
    // In production: add ML-DSA / Dilithium secret key here
    // dilithium_sk: ...,
}

impl HybridKeypair {
    pub fn generate() -> Self {
        let ed25519 = SigningKey::generate(&mut OsRng);
        Self { ed25519 }
    }

    pub fn public_key(&self) -> VerifyingKey {
        self.ed25519.verifying_key()
    }

    pub fn sign_hybrid(&self, msg: &[u8]) -> HybridSignature {
        let ed_sig = self.ed25519.sign(msg);
        // In production: also produce Dilithium signature
        HybridSignature {
            ed25519: ed_sig.to_bytes().to_vec(),
            // dilithium: ...,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct HybridSignature {
    pub ed25519: Vec<u8>,
    // pub dilithium: Vec<u8>,
}

pub fn content_address(data: &[u8]) -> [u8; 32] {
    *blake3::hash(data).as_bytes()
}

pub fn dual_hash(data: &[u8]) -> ([u8; 32], [u8; 32]) {
    let blake = content_address(data);
    let mut sha = Sha256::new();
    sha.update(data);
    let sha_bytes: [u8; 32] = sha.finalize().into();
    (blake, sha_bytes)
}

pub fn verify_content_address(data: &[u8], expected: &[u8; 32]) -> bool {
    content_address(data) == *expected
}
