//! Offline-first double-entry style UTXO ledger
//! 
//! Designed for partitioned operation with monotonic nonces
//! and content-addressed transaction integrity.

use crate::crypto_integrity::{content_address, HybridSignature};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum LedgerError {
    #[error("Double spend detected")]
    DoubleSpend,
    #[error("Invalid transaction")]
    InvalidTransaction,
    #[error("Insufficient funds")]
    InsufficientFunds,
    #[error("Nonce too low (possible rollback)")]
    NonceTooLow,
}

/// Single transaction output
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TxOut {
    pub amount: u64,           // minor units (cents / satoshis equivalent)
    pub owner: [u8; 32],       // public key bytes
    pub script_hash: [u8; 32], // for future script support
}

/// Full offline transaction
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
    pub id: Uuid,
    pub inputs: Vec<Uuid>,             // references to previous outputs
    pub outputs: Vec<TxOut>,
    pub nonce: u64,                    // hardware monotonic counter
    pub signature: HybridSignature,
    pub timestamp: DateTime<Utc>,
    pub memo: Option<String>,
}

impl Transaction {
    /// Content-addressed ID of this transaction
    pub fn content_id(&self) -> [u8; 32] {
        let bytes = bincode::serialize(self).unwrap_or_default();
        content_address(&bytes)
    }

    /// Total output value
    pub fn output_sum(&self) -> u64 {
        self.outputs.iter().map(|o| o.amount).sum()
    }
}

/// Local offline ledger state
#[derive(Debug, Default)]
pub struct OfflineLedger {
    /// Available unspent outputs
    pub utxos: HashMap<Uuid, TxOut>,
    /// Spent transaction IDs (for double-spend protection)
    pub spent: HashSet<Uuid>,
    /// Highest nonce seen (anti-rollback)
    pub highest_nonce: u64,
}

impl OfflineLedger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply a transaction to the local ledger
    pub fn apply(&mut self, tx: &Transaction) -> Result<(), LedgerError> {
        // Basic structural checks
        if tx.inputs.is_empty() || tx.outputs.is_empty() {
            return Err(LedgerError::InvalidTransaction);
        }

        // Nonce must be higher than previously seen (hardware monotonic)
        if tx.nonce <= self.highest_nonce {
            return Err(LedgerError::NonceTooLow);
        }

        // Double-spend check
        for input_id in &tx.inputs {
            if self.spent.contains(input_id) {
                return Err(LedgerError::DoubleSpend);
            }
            if !self.utxos.contains_key(input_id) {
                // In a pure offline setting we may not have the full UTXO set
                // For now we treat missing as invalid
                return Err(LedgerError::InvalidTransaction);
            }
        }

        // Mark inputs as spent
        for input_id in &tx.inputs {
            self.spent.insert(*input_id);
            self.utxos.remove(input_id);
        }

        // Add new outputs
        for output in &tx.outputs {
            let out_id = Uuid::new_v4(); // In production derive deterministically
            self.utxos.insert(out_id, output.clone());
        }

        // Update highest nonce
        self.highest_nonce = tx.nonce;

        Ok(())
    }

    /// Get current balance for a given public key
    pub fn balance_of(&self, owner: &[u8; 32]) -> u64 {
        self.utxos
            .values()
            .filter(|o| o.owner == *owner)
            .map(|o| o.amount)
            .sum()
    }

    /// Number of UTXOs currently held
    pub fn utxo_count(&self) -> usize {
        self.utxos.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto_integrity::HybridKeypair;

    #[test]
    fn test_ledger_apply_basic() {
        let mut ledger = OfflineLedger::new();
        let kp = HybridKeypair::generate();
        let pk_bytes = kp.public_key().to_bytes();

        // Create a coinbase-like output for testing
        let genesis_out = TxOut {
            amount: 1_000_00,
            owner: pk_bytes,
            script_hash: [0u8; 32],
        };
        let genesis_id = Uuid::new_v4();
        ledger.utxos.insert(genesis_id, genesis_out);

        assert_eq!(ledger.balance_of(&pk_bytes), 1_000_00);
    }
}
