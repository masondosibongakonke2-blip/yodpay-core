//! active_defense.rs
//! Protocol-Native Active Defense & Mesh Quarantine Engine
//! Legal high-press defense: intercept → quarantine → purge → evidence

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

/// Cryptographically signed fraud proof that can be gossiped to peers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FraudProof {
    pub rogue_public_key: [u8; 32],
    pub reason: FraudReason,
    pub evidence_hash: [u8; 32],
    pub reporter_public_key: [u8; 32],
    pub timestamp: u64,
    pub signature: Vec<u8>, // Ed25519 signature over the above fields
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FraudReason {
    InvalidSignature,
    DoubleSpendAttempt,
    ReplayNonce,
    CanaryTriggered,
    MalformedPayload,
    StateInvariantViolation,
}

/// Sealed forensic receipt for later upload to banks / auditors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForensicReceipt {
    pub receipt_id: [u8; 16],
    pub rogue_public_key: [u8; 32],
    pub reason: FraudReason,
    pub payload_hash: [u8; 32],
    pub hardware_attestation_ok: bool,
    pub timestamp: u64,
    pub reporter_public_key: [u8; 32],
    pub signature: Vec<u8>,
}

/// Local quarantine list + tarpit state
#[derive(Default)]
pub struct ActiveDefense {
    /// Permanently blacklisted public keys (local view)
    pub blacklist: HashSet<[u8; 32]>,
    /// Suspicious peers currently in tarpit
    pub tarpit: HashMap<[u8; 32], TarpitState>,
    /// Collected forensic evidence waiting for uplink
    pub pending_forensics: Vec<ForensicReceipt>,
}

#[derive(Debug, Clone)]
pub struct TarpitState {
    pub challenges_issued: u32,
    pub first_seen: u64,
    pub last_challenge: u64,
}

impl ActiveDefense {
    pub fn new() -> Self {
        Self::default()
    }

    /// Check if a public key is already quarantined
    pub fn is_quarantined(&self, pubkey: &[u8; 32]) -> bool {
        self.blacklist.contains(pubkey)
    }

    /// Immediately quarantine a rogue key and create a FraudProof
    pub fn quarantine(
        &mut self,
        rogue_key: [u8; 32],
        reason: FraudReason,
        evidence: &[u8],
        reporter_key: [u8; 32],
    ) -> FraudProof {
        self.blacklist.insert(rogue_key);

        let evidence_hash = {
            let mut hasher = Sha256::new();
            hasher.update(evidence);
            let result = hasher.finalize();
            let mut out = [0u8; 32];
            out.copy_from_slice(&result);
            out
        };

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Signature left empty here — sign with your crypto module later
        FraudProof {
            rogue_public_key: rogue_key,
            reason: reason.clone(),
            evidence_hash,
            reporter_public_key: reporter_key,
            timestamp,
            signature: vec![],
        }
    }

    /// Put a suspicious peer into a cryptographic tarpit
    pub fn send_to_tarpit(&mut self, peer_key: [u8; 32]) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        self.tarpit
            .entry(peer_key)
            .and_modify(|state| {
                state.challenges_issued += 1;
                state.last_challenge = now;
            })
            .or_insert(TarpitState {
                challenges_issued: 1,
                first_seen: now,
                last_challenge: now,
            });
    }

    /// Generate a simple proof-of-work challenge for tarpitted peers
    pub fn generate_pow_challenge(&self, peer_key: &[u8; 32], difficulty: u32) -> Option<PowChallenge> {
        if !self.tarpit.contains_key(peer_key) {
            return None;
        }

        Some(PowChallenge {
            peer_key: *peer_key,
            nonce_start: rand::random::<u64>(),
            difficulty,
            issued_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        })
    }

    /// Create and store a forensic receipt
    pub fn create_forensic_receipt(
        &mut self,
        rogue_key: [u8; 32],
        reason: FraudReason,
        payload: &[u8],
        hardware_attestation_ok: bool,
        reporter_key: [u8; 32],
    ) -> ForensicReceipt {
        let payload_hash = {
            let mut hasher = Sha256::new();
            hasher.update(payload);
            let result = hasher.finalize();
            let mut out = [0u8; 32];
            out.copy_from_slice(&result);
            out
        };

        let mut receipt_id = [0u8; 16];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut receipt_id);

        let receipt = ForensicReceipt {
            receipt_id,
            rogue_public_key: rogue_key,
            reason,
            payload_hash,
            hardware_attestation_ok,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            reporter_public_key: reporter_key,
            signature: vec![],
        };

        self.pending_forensics.push(receipt.clone());
        receipt
    }

    /// Apply a fraud proof received from a peer (gossip)
    pub fn apply_gossip_proof(&mut self, proof: &FraudProof) {
        // In production you must verify the signature first
        self.blacklist.insert(proof.rogue_public_key);
    }
}

/// Simple proof-of-work challenge used in the tarpit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowChallenge {
    pub peer_key: [u8; 32],
    pub nonce_start: u64,
    pub difficulty: u32, // number of leading zero bits required
    pub issued_at: u64,
}

impl PowChallenge {
    /// Very basic PoW check (for demonstration)
    pub fn verify(&self, nonce: u64) -> bool {
        let mut hasher = Sha256::new();
        hasher.update(&self.peer_key);
        hasher.update(&self.nonce_start.to_le_bytes());
        hasher.update(&nonce.to_le_bytes());
        let result = hasher.finalize();

        let mut zeros = 0;
        for byte in result.iter() {
            if *byte == 0 {
                zeros += 8;
            } else {
                zeros += byte.leading_zeros();
                break;
            }
        }
        zeros >= self.difficulty
    }
         }mod active_defense;

use active_defense::{ActiveDefense, FraudReason};pub struct YodPayNode {
    // ... existing fields
    pub defense: ActiveDefense,
}
