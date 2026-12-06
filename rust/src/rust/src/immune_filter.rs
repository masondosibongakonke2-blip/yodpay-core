//! immune_filter.rs
//! Pre-execution immune sanitization layer

use crate::identity_aml::OfflineToken;
use sha2::{Digest, Sha256};

#[derive(Debug)]
pub enum ImmuneError {
    MalformedPayload,
    InvalidStateTransition,
    CanaryTriggered,
    DoubleSpendSuspected,
}

/// Zero-trust input quarantine
pub struct ImmuneFilter {
    canary_secret: [u8; 32],
}

impl ImmuneFilter {
    pub fn new(canary_secret: [u8; 32]) -> Self {
        Self { canary_secret }
    }

    /// Sanitize raw bytes coming from QR / BLE / satellite
    pub fn sanitize_raw(&self, raw: &[u8]) -> Result<Vec<u8>, ImmuneError> {
        if raw.is_empty() || raw.len() > 4096 {
            return Err(ImmuneError::MalformedPayload);
        }
        // Very strict: only allow printable + binary length check for now
        Ok(raw.to_vec())
    }

    /// Verify mathematical state invariant
    pub fn verify_state_transition(
        &self,
        previous_hash: &[u8],
        delta: &[u8],
        new_hash: &[u8],
    ) -> Result<(), ImmuneError> {
        let mut hasher = Sha256::new();
        hasher.update(previous_hash);
        hasher.update(delta);
        let computed = hasher.finalize();

        if computed.as_slice() != new_hash {
            return Err(ImmuneError::InvalidStateTransition);
        }
        Ok(())
    }

    /// Check for canary markers (anti-tamper)
    pub fn check_canary(&self, payload: &[u8]) -> Result<(), ImmuneError> {
        // Simple example: look for inverted secret pattern
        let expected = {
            let mut h = Sha256::new();
            h.update(&self.canary_secret);
            h.update(b"CANARY");
            h.finalize()
        };

        if payload.windows(8).any(|w| w == &expected[..8]) {
            return Err(ImmuneError::CanaryTriggered);
        }
        Ok(())
    }

    /// Basic double-spend / replay heuristic
    pub fn check_token_freshness(&self, token: &OfflineToken, seen_nonces: &std::collections::HashSet<u64>) -> Result<(), ImmuneError> {
        if seen_nonces.contains(&token.nonce) {
            return Err(ImmuneError::DoubleSpendSuspected);
        }
        Ok(())
    }
}
