//! janitor.rs
//! Edge hygiene / background maintenance daemon

use std::time::{Duration, SystemTime, UNIX_EPOCH};
use zeroize::Zeroize;

#[derive(Debug, Clone)]
pub struct HygieneReceipt {
    pub timestamp: u64,
    pub balances_ok: bool,
    pub nonces_compacted: bool,
    pub keys_rotated: bool,
    pub signature: Vec<u8>,
}

pub struct Janitor {
    last_run: u64,
}

impl Janitor {
    pub fn new() -> Self {
        Self {
            last_run: 0,
        }
    }

    pub fn should_run(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        now - self.last_run > 300 // every 5 minutes
    }

    /// Vacuum dead / expired temporary state
    pub fn vacuum_expired(&mut self, temp_buffers: &mut Vec<Vec<u8>>) {
        for buf in temp_buffers.iter_mut() {
            buf.zeroize();
        }
        temp_buffers.clear();
    }

    /// Compact sequential nonces into a rolling root (simplified)
    pub fn compact_nonces(&self, nonces: &mut Vec<u64>) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        for n in nonces.iter() {
            hasher.update(&n.to_le_bytes());
        }
        let root = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&root);
        nonces.clear();
        out
    }

    /// Generate a signed hygiene receipt (signature left as TODO for your crypto module)
    pub fn create_receipt(
        &mut self,
        balances_ok: bool,
        nonces_compacted: bool,
        keys_rotated: bool,
    ) -> HygieneReceipt {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        self.last_run = timestamp;

        HygieneReceipt {
            timestamp,
            balances_ok,
            nonces_compacted,
            keys_rotated,
            signature: vec![], // fill with Ed25519 signature later
        }
    }
}
