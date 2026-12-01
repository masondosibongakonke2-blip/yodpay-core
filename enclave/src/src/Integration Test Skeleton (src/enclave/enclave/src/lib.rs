//! YODPAY Core – Offline-first payment protocol powered by Gideon Mesh
//! 
//! This is the root library crate. All public modules are re-exported here.

pub mod crypto_integrity;
pub mod ledger;
pub mod behavioral_risk;
pub mod handshakes;
pub mod crdt_gossip;
pub mod escrow_liquidity;
pub mod zk_compliance;
pub mod federated_defense;

// Re-exports for convenience
pub use crypto_integrity::{
    content_address, dual_hash, verify_content_address,
    HybridKeypair, HybridSignature,
};
pub use ledger::{OfflineLedger, Transaction, TxOut};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
