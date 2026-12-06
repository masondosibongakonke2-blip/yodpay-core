//! identity_aml.rs
//! Hardware-bound identity + offline AML / risk controls
//! Currency-agnostic: all limits are in abstract "units"

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use zeroize::Zeroize;

/// Trust tier of a wallet / identity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrustTier {
    /// Default for unverified users
    Standard,
    /// Vouched merchants / small businesses
    Merchant,
    /// Enterprises / highly trusted nodes
    Enterprise,
}

impl TrustTier {
    /// Returns the maximum offline spend limit in abstract units
    pub fn offline_limit_units(&self) -> u64 {
        match self {
            TrustTier::Standard => 20_000,   // e.g. \~$100–200 depending on unit
            TrustTier::Merchant => 200_000,
            TrustTier::Enterprise => 1_000_000,
        }
    }

    pub fn max_hops(&self) -> u8 {
        match self {
            TrustTier::Standard => 2,
            TrustTier::Merchant => 3,
            TrustTier::Enterprise => 4,
        }
    }
}

/// Cryptographic identity bound to hardware
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub handle: String,                    // e.g. "@thabo.yod"
    pub public_key: [u8; 32],              // Ed25519
    pub tier: TrustTier,
    pub created_at: u64,
    pub hop_count: u8,                     // current hop count of last token
}

impl Identity {
    pub fn new(handle: String, public_key: [u8; 32], tier: TrustTier) -> Self {
        Self {
            handle,
            public_key,
            tier,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            hop_count: 0,
        }
    }

    pub fn can_spend(&self, amount: u64) -> bool {
        amount <= self.tier.offline_limit_units()
    }

    pub fn remaining_hops(&self) -> u8 {
        self.tier.max_hops().saturating_sub(self.hop_count)
    }
}

/// Compact offline token that travels via QR / BLE / satellite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineToken {
    pub from_handle: String,
    pub to_handle: String,
    pub amount: u64,                       // abstract units
    pub nonce: u64,
    pub hop_count: u8,
    pub signature: Vec<u8>,
    pub issued_at: u64,
}

impl OfflineToken {
    pub fn is_valid_hops(&self, max_allowed: u8) -> bool {
        self.hop_count <= max_allowed
    }
}

/// Simple in-memory registry (replace with persistent store later)
#[derive(Default)]
pub struct IdentityRegistry {
    identities: HashMap<String, Identity>,
}

impl IdentityRegistry {
    pub fn register(&mut self, identity: Identity) {
        self.identities.insert(identity.handle.clone(), identity);
    }

    pub fn get(&self, handle: &str) -> Option<&Identity> {
        self.identities.get(handle)
    }

    pub fn update_hop_count(&mut self, handle: &str, hops: u8) {
        if let Some(id) = self.identities.get_mut(handle) {
            id.hop_count = hops;
        }
    }
              }
