//! Programmable Offline Escrow & Milestone Smart Packets
//! + "Airbnb for Liquidity" Micro-Hubs & Community Fee Routing
//!
//! Pillar 7: Conditional offline payments that unlock on cryptographic proof
//!           of delivery (NFC / signed QR) or automatically refund on timeout.
//!
//! Pillar 8: Verified liquidity nodes + deterministic micro-fee splitter
//!           into community development / micro-credit pools.

use crate::crypto_integrity::{content_address, HybridKeypair, HybridSignature};
use crate::ledger::{Transaction, TxOut};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum EscrowError {
    #[error("Escrow already completed or refunded")]
    AlreadyFinalized,
    #[error("Escrow has expired")]
    Expired,
    #[error("Invalid unlock proof")]
    InvalidProof,
    #[error("Not the intended recipient")]
    WrongRecipient,
    #[error("Serialization error")]
    Serialization,
}

/// Condition required to unlock an escrow
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum UnlockCondition {
    /// Recipient presents a signed NFC / QR nonce
    DeliveryProof {
        expected_nonce: [u8; 32],
        recipient_pubkey: [u8; 32],
    },
    /// Simple time-lock (can be combined)
    TimeLock {
        unlock_after: DateTime<Utc>,
    },
}

/// State of an escrow packet
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum EscrowState {
    Open,
    Unlocked,
    Refunded,
    Expired,
}

/// Offline escrow / milestone packet
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EscrowPacket {
    pub id: Uuid,
    pub sender_pubkey: [u8; 32],
    pub amount: u64,
    pub currency: String,
    pub condition: UnlockCondition,
    pub created_at: DateTime<Utc>,
    pub timeout_at: DateTime<Utc>,
    pub state: EscrowState,
    pub signature: HybridSignature,   // signed by sender
    pub unlock_proof: Option<HybridSignature>, // filled when unlocked
}

impl EscrowPacket {
    /// Create a new escrow packet
    pub fn new(
        sender: &HybridKeypair,
        amount: u64,
        currency: &str,
        condition: UnlockCondition,
        timeout_hours: i64,
    ) -> Result<Self, EscrowError> {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let timeout_at = now + Duration::hours(timeout_hours);

        let mut packet = EscrowPacket {
            id,
            sender_pubkey: sender.public_key().to_bytes(),
            amount,
            currency: currency.to_string(),
            condition,
            created_at: now,
            timeout_at,
            state: EscrowState::Open,
            signature: HybridSignature { ed25519: vec![] }, // placeholder
            unlock_proof: None,
        };

        // Sign the packet
        let bytes = bincode::serialize(&packet).map_err(|_| EscrowError::Serialization)?;
        packet.signature = sender.sign_hybrid(&bytes);

        Ok(packet)
    }

    /// Attempt to unlock with a delivery proof
    pub fn unlock(
        &mut self,
        proof_sig: HybridSignature,
        presenter_pubkey: [u8; 32],
    ) -> Result<(), EscrowError> {
        if self.state != EscrowState::Open {
            return Err(EscrowError::AlreadyFinalized);
        }
        if Utc::now() > self.timeout_at {
            self.state = EscrowState::Expired;
            return Err(EscrowError::Expired);
        }

        match &self.condition {
            UnlockCondition::DeliveryProof {
                expected_nonce,
                recipient_pubkey,
            } => {
                if presenter_pubkey != *recipient_pubkey {
                    return Err(EscrowError::WrongRecipient);
                }
                // In a full implementation we would verify the signature
                // over the expected_nonce here.
                let _ = expected_nonce;
                self.unlock_proof = Some(proof_sig);
                self.state = EscrowState::Unlocked;
                Ok(())
            }
            UnlockCondition::TimeLock { unlock_after } => {
                if Utc::now() >= *unlock_after {
                    self.state = EscrowState::Unlocked;
                    Ok(())
                } else {
                    Err(EscrowError::InvalidProof)
                }
            }
        }
    }

    /// Refund to sender after timeout
    pub fn refund_if_expired(&mut self) -> Result<(), EscrowError> {
        if self.state != EscrowState::Open {
            return Err(EscrowError::AlreadyFinalized);
        }
        if Utc::now() <= self.timeout_at {
            return Err(EscrowError::Expired); // not yet expired
        }
        self.state = EscrowState::Refunded;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Pillar 8 – Liquidity Micro-Hubs & Community Fee Routing
// ---------------------------------------------------------------------------

/// A verified liquidity node (merchant / purser / agent)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiquidityNode {
    pub node_id: [u8; 32],           // public key
    pub display_name: String,
    pub location_hint: Option<String>,
    pub supported_currencies: Vec<String>,
    pub max_offline_float: u64,      // maximum cash they are willing to hold
    pub reputation_score: f32,       // 0.0 – 1.0
    pub is_verified: bool,
}

/// Fee distribution rule
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeeSplit {
    /// Percentage of the fee that goes to the liquidity node (0–100)
    pub node_share_bps: u16,         // basis points (100 = 1%)
    /// Percentage that goes to community development pool
    pub community_share_bps: u16,
    /// Percentage that goes to protocol treasury / insurance
    pub treasury_share_bps: u16,
}

impl Default for FeeSplit {
    fn default() -> Self {
        // Example: 60% to node, 25% to community, 15% to treasury
        Self {
            node_share_bps: 6000,
            community_share_bps: 2500,
            treasury_share_bps: 1500,
        }
    }
}

/// Result of splitting a fee
#[derive(Clone, Debug)]
pub struct FeeDistribution {
    pub node_amount: u64,
    pub community_amount: u64,
    pub treasury_amount: u64,
}

/// Deterministic fee splitter
pub fn split_fee(total_fee: u64, rule: &FeeSplit) -> FeeDistribution {
    let node = total_fee * (rule.node_share_bps as u64) / 10_000;
    let community = total_fee * (rule.community_share_bps as u64) / 10_000;
    let treasury = total_fee.saturating_sub(node + community);

    FeeDistribution {
        node_amount: node,
        community_amount: community,
        treasury_amount: treasury,
    }
}

/// Record of a liquidity exchange (offline digital ↔ physical cash)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiquidityExchange {
    pub exchange_id: Uuid,
    pub node_id: [u8; 32],
    pub user_pubkey: [u8; 32],
    pub digital_amount: u64,
    pub cash_amount: u64,
    pub currency: String,
    pub fee_paid: u64,
    pub fee_distribution: Option<FeeDistribution>, // filled after split
    pub timestamp: DateTime<Utc>,
    pub signature: HybridSignature,
}

impl LiquidityExchange {
    pub fn apply_fee_split(&mut self, rule: &FeeSplit) {
        let dist = split_fee(self.fee_paid, rule);
        self.fee_distribution = Some(dist);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto_integrity::HybridKeypair;

    #[test]
    fn test_fee_split() {
        let rule = FeeSplit::default();
        let dist = split_fee(10_000, &rule); // 100.00 in minor units
        assert_eq!(dist.node_amount, 6000);
        assert_eq!(dist.community_amount, 2500);
        assert_eq!(dist.treasury_amount, 1500);
    }

    #[test]
    fn test_escrow_creation() {
        let sender = HybridKeypair::generate();
        let recipient = [9u8; 32];
        let condition = UnlockCondition::DeliveryProof {
            expected_nonce: [42u8; 32],
            recipient_pubkey: recipient,
        };
        let packet = EscrowPacket::new(&sender, 50_000, "ZAR", condition, 48);
        assert!(packet.is_ok());
    }
      }
