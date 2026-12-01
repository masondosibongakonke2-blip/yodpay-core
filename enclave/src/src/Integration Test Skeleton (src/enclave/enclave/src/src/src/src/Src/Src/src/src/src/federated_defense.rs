//! Federated Threat Intelligence & Device Health Attestation
//!
//! - Generates anonymized, differentially-private gradient updates
//!   when the behavioral engine blocks a new fraud pattern.
//! - Provides hardware integrity attestation tokens.

use crate::behavioral_risk::FeatureVector;
use crate::crypto_integrity::content_address;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FederatedError {
    #[error("Attestation failed")]
    AttestationFailed,
    #[error("Invalid gradient")]
    InvalidGradient,
}

/// Differentially-private gradient update
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GradientUpdate {
    pub model_version: u32,
    pub gradient: FeatureVector, // 16-float update
    pub noise_scale: f32,        // differential privacy noise
    pub sample_weight: f32,
    pub timestamp: i64,
    pub hash: [u8; 32],
}

impl GradientUpdate {
    pub fn new(
        model_version: u32,
        gradient: FeatureVector,
        noise_scale: f32,
        sample_weight: f32,
    ) -> Self {
        let timestamp = chrono::Utc::now().timestamp();
        let mut update = GradientUpdate {
            model_version,
            gradient,
            noise_scale,
            sample_weight,
            timestamp,
            hash: [0u8; 32],
        };
        let bytes = bincode::serialize(&update).unwrap_or_default();
        update.hash = content_address(&bytes);
        update
    }
}

/// Device health + binary integrity attestation
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeviceAttestation {
    pub enclave_token: [u8; 48],
    pub binary_hash: [u8; 32],     // BLAKE3 of the running binary
    pub is_rooted: bool,
    pub os_version: String,
    pub app_version: String,
    pub timestamp: i64,
    pub signature: Vec<u8>,        // signed by enclave
}

impl DeviceAttestation {
    pub fn verify_basic(&self) -> Result<(), FederatedError> {
        if self.is_rooted {
            return Err(FederatedError::AttestationFailed);
        }
        if self.enclave_token.iter().all(|&b| b == 0) {
            return Err(FederatedError::AttestationFailed);
        }
        Ok(())
    }
}

/// Local threat intelligence engine
#[derive(Debug, Default)]
pub struct FederatedDefense {
    pub last_model_version: u32,
}

impl FederatedDefense {
    pub fn new() -> Self {
        Self::default()
    }

    /// Called when behavioral engine blocks a high-risk transaction
    pub fn generate_gradient(
        &self,
        anomaly_vector: FeatureVector,
        weight: f32,
    ) -> GradientUpdate {
        // In production: compute real gradient + add calibrated noise
        GradientUpdate::new(self.last_model_version, anomaly_vector, 0.15, weight)
    }
}
