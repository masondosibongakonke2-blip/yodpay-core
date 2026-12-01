use crate::crypto_integrity::{content_address, HybridKeypair, HybridSignature};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroize;

#[derive(Clone, Serialize, Deserialize)]
pub struct TxOut {
    pub amount: u64,          // in minor units (cents)
    pub owner: [u8; 32],      // public key
    pub script_hash: [u8; 32],
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: Uuid,
    pub inputs: Vec<Uuid>,    // previous tx ids
    pub outputs: Vec<TxOut>,
    pub nonce: u64,           // hardware monotonic counter
    pub signature: HybridSignature,
    pub timestamp: i64,
}

impl Transaction {
    pub fn content_id(&self) -> [u8; 32] {
        let bytes = bincode::serialize(self).unwrap_or_default();
        content_address(&bytes)
    }
}

#[derive(Default)]
pub struct OfflineLedger {
    pub utxos: std::collections::HashMap<Uuid, TxOut>,
    pub spent: std::collections::HashSet<Uuid>,
}

impl OfflineLedger {
    pub fn apply(&mut self, tx: &Transaction) -> Result<(), String> {
        // Basic double-spend check
        for input in &tx.inputs {
            if self.spent.contains(input) {
                return Err("Double spend detected".into());
            }
        }
        for input in &tx.inputs {
            self.spent.insert(*input);
            self.utxos.remove(input);
        }
        for (i, out) in tx.outputs.iter().enumerate() {
            let id = Uuid::new_v4(); // simplified
            self.utxos.insert(id, out.clone());
        }
        Ok(())
    }
  }
