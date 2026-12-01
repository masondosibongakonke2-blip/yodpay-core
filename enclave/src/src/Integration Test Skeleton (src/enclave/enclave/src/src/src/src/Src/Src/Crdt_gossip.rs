//! Self-Healing CRDT "Gossip-Sync" State Reconciliation
//! 
//! Conflict-Free Replicated Data Types for offline transaction logs.
//! Uses a Grow-Only Set (G-Set) + Last-Writer-Wins elements with
//! BLAKE3 Merkle roots for efficient multi-device merge.

use crate::crypto_integrity::content_address;
use crate::ledger::Transaction;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum CrdtError {
    #[error("Merge conflict that Soft conflict only – should not happen with proper CRDT")]
    MergeConflict,
    #[error("Invalid Merkle proof")]
    InvalidMerkle,
    #[error("Serialization error")]
    Serialization,
}

/// Unique identifier for a transaction in the CRDT
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TxId(pub Uuid);

/// A single CRDT operation (currently we only support adds)
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CrdtOp {
    pub tx_id: TxId,
    pub transaction: Transaction,
    pub timestamp: i64,          // for LWW tie-breaking
    pub node_id: [u8; 32],       // which device created it
}

/// Grow-Only Set of transactions with metadata
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TransactionGSet {
    /// All known transactions (keyed by TxId)
    pub ops: BTreeMap<TxId, CrdtOp>,
}

impl TransactionGSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a transaction (idempotent)
    pub fn add(&mut self, op: CrdtOp) {
        self.ops.entry(op.tx_id.clone()).or_insert(op);
    }

    /// Merge another G-Set into this one (commutative, associative, idempotent)
    pub fn merge(&mut self, other: &TransactionGSet) {
        for (id, op) in &other.ops {
            self.ops.entry(id.clone()).or_insert(op.clone());
        }
    }

    /// Return all transactions sorted by timestamp
    pub fn transactions(&self) -> Vec<&Transaction> {
        let mut ops: Vec<&CrdtOp> = self.ops.values().collect();
        ops.sort_by_key(|op| op.timestamp);
        ops.into_iter().map(|op| &op.transaction).collect()
    }

    /// Number of transactions
    pub fn len(&self) -> usize {
        self.ops.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }
}

/// Merkle root over the current set (BLAKE3)
impl TransactionGSet {
    pub fn merkle_root(&self) -> [u8; 32] {
        if self.ops.is_empty() {
            return [0u8; 32];
        }

        // Deterministic ordering
        let mut hashes = Vec::with_capacity(self.ops.len());
        for (id, op) in &self.ops {
            let mut data = Vec::new();
            data.extend_from_slice(id.0.as_bytes());
            data.extend_from_slice(&op.timestamp.to_le_bytes());
            data.extend_from_slice(&op.node_id);
            // Hash the transaction content as well
            if let Ok(tx_bytes) = bincode::serialize(&op.transaction) {
                data.extend_from_slice(&tx_bytes);
            }
            hashes.push(content_address(&data));
        }

        // Simple binary Merkle tree
        while hashes.len() > 1 {
            let mut next_level = Vec::new();
            for chunk in hashes.chunks(2) {
                if chunk.len() == 2 {
                    let mut combined = [0u8; 64];
                    combined[..32].copy_from_slice(&chunk[0]);
                    combined[32..].copy_from_slice(&chunk[1]);
                    next_level.push(content_address(&combined));
                } else {
                    next_level.push(chunk[0]);
                }
            }
            hashes = next_level;
        }

        hashes[0]
    }
}

/// Compact state summary used during gossip
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GossipSummary {
    pub node_id: [u8; 32],
    pub merkle_root: [u8; 32],
    pub tx_count: u64,
    pub highest_timestamp: i64,
}

impl TransactionGSet {
    pub fn summary(&self, node_id: [u8; 32]) -> GossipSummary {
        let highest = self.ops.values().map(|op| op.timestamp).max().unwrap_or(0);
        GossipSummary {
            node_id,
            merkle_root: self.merkle_root(),
            tx_count: self.ops.len() as u64,
            highest_timestamp: highest,
        }
    }
}

/// Result of comparing two summaries
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncDecision {
    /// Roots match – already in sync
    InSync,
    /// Remote has more data – request full set or delta
    NeedRemote,
    /// We have more data – send our set
    SendLocal,
    /// Divergence – full merge required
    Diverged,
}

/// Decide what to do based on two gossip summaries
pub fn compare_summaries(local: &GossipSummary, remote: &GossipSummary) -> SyncDecision {
    if local.merkle_root == remote.merkle_root {
        return SyncDecision::InSync;
    }

    if local.tx_count > remote.tx_count && local.highest_timestamp >= remote.highest_timestamp {
        SyncDecision::SendLocal
    } else if remote.tx_count > local.tx_count && remote.highest_timestamp >= local.highest_timestamp {
        SyncDecision::NeedRemote
    } else {
        SyncDecision::Diverged
    }
}

/// Full gossip message
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GossipMessage {
    pub from_node: [u8; 32],
    pub summary: GossipSummary,
    /// Optional: full set or delta (for small sets we just send everything)
    pub payload: Option<TransactionGSet>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto_integrity::HybridKeypair;
    use crate::ledger::{Transaction, TxOut};
    use chrono::Utc;
    use uuid::Uuid;

    fn make_dummy_tx(nonce: u64) -> Transaction {
        let kp = HybridKeypair::generate();
        Transaction {
            id: Uuid::new_v4(),
            inputs: vec![],
            outputs: vec![TxOut {
                amount: 1000,
                owner: kp.public_key().to_bytes(),
                script_hash: [0u8; 32],
            }],
            nonce,
            signature: kp.sign_hybrid(b"dummy"),
            timestamp: Utc::now(),
            memo: None,
        }
    }

    #[test]
    fn test_gset_merge_idempotent() {
        let mut a = TransactionGSet::new();
        let mut b = TransactionGSet::new();

        let tx1 = make_dummy_tx(1);
        let op1 = CrdtOp {
            tx_id: TxId(tx1.id),
            transaction: tx1,
            timestamp: 100,
            node_id: [1u8; 32],
        };

        a.add(op1.clone());
        b.add(op1.clone());

        a.merge(&b);
        b.merge(&a);

        assert_eq!(a.len(), 1);
        assert_eq!(b.len(), 1);
        assert_eq!(a.merkle_root(), b.merkle_root());
    }

    #[test]
    fn test_merkle_root_changes() {
        let mut set = TransactionGSet::new();
        let root_root = set.merkle_root();

        let tx = make_dummy_tx(1);
        set.add(CrdtOp {
            tx_id: TxId(tx.id),
            transaction: tx,
            timestamp: 100,
            node_id: [1u8; 32],
        });

        assert_ne!(empty_root, set.merkle_root());
    }
}
