//! satellite_ble.rs
//! Compact BLE ↔ Satellite burst-sync support

use serde::{Deserialize, Serialize};

/// Ultra-compact batch for orbital uplink (< 256 bytes target)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SatelliteBatch {
    pub batch_id: [u8; 16],
    pub node_id: [u8; 32],
    pub tx_count: u16,
    pub merkle_root: [u8; 32],
    pub timestamp: u32,
    pub signature: [u8; 64], // Ed25519
}

impl SatelliteBatch {
    pub fn estimated_size(&self) -> usize {
        // Rough fixed size estimate
        16 + 32 + 2 + 32 + 4 + 64
    }

    pub fn is_within_budget(&self) -> bool {
        self.estimated_size() <= 256
    }
}

/// Simple orbital pass window calculator (placeholder ephemeris)
pub struct OrbitalScheduler {
    pub last_pass: u64,
    pub average_pass_interval_secs: u64, // e.g. 5400 for \~90 min LEO
}

impl OrbitalScheduler {
    pub fn new() -> Self {
        Self {
            last_pass: 0,
            average_pass_interval_secs: 5400,
        }
    }

    pub fn is_pass_window_open(&self, now: u64) -> bool {
        // Very simplified: open for 4 minutes every \~90 minutes
        let elapsed = now.saturating_sub(self.last_pass);
        let window_start = (elapsed / self.average_pass_interval_secs) * self.average_pass_interval_secs;
        let offset = elapsed - window_start;
        offset < 240 // 4-minute window
    }

    pub fn mark_pass_used(&mut self, now: u64) {
        self.last_pass = now;
    }
}

/// Pack multiple offline tokens into a compact satellite batch
pub fn pack_batch(
    node_id: [u8; 32],
    merkle_root: [u8; 32],
    tx_count: u16,
    signature: [u8; 64],
) -> SatelliteBatch {
    use rand::RngCore;
    let mut batch_id = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut batch_id);

    SatelliteBatch {
        batch_id,
        node_id,
        tx_count,
        merkle_root,
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as u32,
        signature,
    }
}
