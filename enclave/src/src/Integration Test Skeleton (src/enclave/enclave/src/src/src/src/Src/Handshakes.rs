//! Multi-channel sub-150ms handshakes & verification
//! 
//! Supports:
//! 1. Proximity (BLE / Wi-Fi Direct) mutual challenge-response
//! 2. Dynamic signed QR codes
//! 3. NFC / Ultrasonic pre-staged tokens
//! 4. Online dual-confirmation payloads

use crate::crypto_integrity::{content_address, HybridKeypair, HybridSignature};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum HandshakeError {
    #[error("Challenge expired")]
    ChallengeExpired,
    #[error("Invalid signature")]
    InvalidSignature,
    #[error("Amount mismatch")]
    AmountMismatch,
    #[error("Nonce already used")]
    NonceReuse,
    #[error("Serialization failed")]
    Serialization,
}

/// Common payment intent
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PaymentIntent {
    pub amount: u64,                 // minor units
    pub currency: String,            // e.g. "ZAR", "USD"
    pub recipient_pubkey: [u8; 32],
    pub memo: Option<String>,
    pub created_at: i64,             // unix timestamp
    pub expires_at: i64,
    pub nonce: u64,                  // monotonic
}

/// 1. Proximity Challenge (BLE / Wi-Fi Direct)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProximityChallenge {
    pub challenge_id: Uuid,
    pub intent: PaymentIntent,
    pub challenger_pubkey: [u8; 32],
    pub random_challenge: [u8; 32],
    pub signature: HybridSignature,
}

/// Response to proximity challenge
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProximityResponse {
    pub challenge_id: Uuid,
    pub responder_pubkey: [u8; 32],
    pub random_response: [u8; 32],
    pub signature: HybridSignature,
}

/// 2. Dynamic Signed QR Payload
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SignedQrPayload {
    pub intent: PaymentIntent,
    pub issuer_pubkey: [u8; 32],
    pub signature: HybridSignature,
}

/// 3. Pre-staged NFC / Ultrasonic token
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreStagedToken {
    pub token_id: Uuid,
    pub intent: PaymentIntent,
    pub ephemeral_key: [u8; 32],
    pub expires_at: i64,
    pub signature: HybridSignature,
}

/// 4. Online dual-confirmation payload (WhatsApp / SMS / Email)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DualConfirmationPayload {
    pub transaction_id: Uuid,
    pub amount: u64,
    pub currency: String,
    pub sender_pubkey: [u8; 32],
    pub recipient_pubkey: [u8; 32],
    pub timestamp: i64,
    pub content_hash: [u8; 32],
    pub signature: HybridSignature,
}

impl PaymentIntent {
    pub fn new(
        amount: u64,
        currency: &str,
        recipient_pubkey: [u8; 32],
        nonce: u64,
        validity_secs: i64,
    ) -> Self {
        let now = Utc::now().timestamp();
        Self {
            amount,
            currency: currency.to_string(),
            recipient_pubkey,
            memo: None,
            created_at: now,
            expires_at: now + validity_secs,
            nonce,
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now().timestamp() > self.expires_at
    }
}

/// Create a signed proximity challenge
pub fn create_proximity_challenge(
    intent: PaymentIntent,
    keypair: &HybridKeypair,
    random_challenge: [u8; 32],
) -> Result<ProximityChallenge, HandshakeError> {
    let challenger_pubkey = keypair.public_key().to_bytes();
    let mut payload = intent.clone();
    // Sign the intent + random challenge
    let mut to_sign = bincode::serialize(&payload).map_err(|_| HandshakeError::Serialization)?;
    to_sign.extend_from_slice(&random_challenge);

    let signature = keypair.sign_hybrid(&to_sign);

    Ok(ProximityChallenge {
        challenge_id: Uuid::new_v4(),
        intent,
        challenger_pubkey,
        random_challenge,
        signature,
    })
}

/// Create a time-bound signed QR payload
pub fn create_signed_qr(
    intent: PaymentIntent,
    keypair: &HybridKeypair,
) -> Result<SignedQrPayload, HandshakeError> {
    let issuer_pubkey = keypair.public_key().to_bytes();
    let bytes = bincode::serialize(&intent).map_err(|_| HandshakeError::Serialization)?;
    let signature = keypair.sign_hybrid(&bytes);

    Ok(SignedQrPayload {
        intent,
        issuer_pubkey,
        signature,
    })
}

/// Verify a signed QR payload
pub fn verify_signed_qr(
    payload: &SignedQrPayload,
) -> Result<(), HandshakeError> {
    if payload.intent.is_expired() {
        return Err(HandshakeError::ChallengeExpired);
    }

    let bytes = bincode::serialize(&payload.intent).map_err(|_| HandshakeError::Serialization)?;
    let pk = ed25519_dalek::VerifyingKey::from_bytes(&payload.issuer_pubkey)
        .map_err(|_| HandshakeError::InvalidSignature)?;

    crate::crypto_integrity::HybridKeypair::verify_hybrid(&pk, &bytes, &payload.signature)
        .map_err(|_| HandshakeError::InvalidSignature)
}

/// Create dual-confirmation payload (for when device comes online)
pub fn create_dual_confirmation(
    transaction_id: Uuid,
    amount: u64,
    currency: &str,
    sender_pubkey: [u8; 32],
    recipient_pubkey: [u8; 32],
    keypair: &HybridKeypair,
) -> Result<DualConfirmationPayload, HandshakeError> {
    let timestamp = Utc::now().timestamp();
    let mut data = Vec::new();
    data.extend_from_slice(transaction_id.as_bytes());
    data.extend_from_slice(&amount.to_le_bytes());
    data.extend_from_slice(currency.as_bytes());
    data.extend_from_slice(&sender_pubkey);
    data.extend_from_slice(&recipient_pubkey);
    data.extend_from_slice(&timestamp.to_le_bytes());

    let content_hash = content_address(&data);
    let signature = keypair.sign_hybrid(&content_hash);

    Ok(DualConfirmationPayload {
        transaction_id,
        amount,
        currency: currency.to_string(),
        sender_pubkey,
        recipient_pubkey,
        timestamp,
        content_hash,
        signature,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto_integrity::HybridKeypair;

    #[test]
    fn test_signed_qr_roundtrip() {
        let kp = HybridKeypair::generate();
        let recipient = [7u8; 32];
        let intent = PaymentIntent::new(15_000, "ZAR", recipient, 42, 300);
        let qr = create_signed_qr(intent, &kp).unwrap();
        assert!(verify_signed_qr(&qr).is_ok());
    }
}
