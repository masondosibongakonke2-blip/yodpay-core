//! On-device "Financial Rhythm" Behavioral Fraud Engine
//! 
//! Privacy-preserving anomaly detection using a 16-float baseline vector.
//! Runs entirely on-device. No raw transaction data ever leaves the device.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use thiserror::Error;

/// Risk decision tiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskTier {
    /// Normal behaviour → instant offline signature allowed
    Low,
    /// Unusual → require step-up biometric / PIN + lower offline limit
    Medium,
    /// Highly anomalous → quarantine transaction + soft-lock wallet
    High,
}

#[derive(Debug, Error)]
pub enum BehavioralError {
    #[error("Baseline not initialized")]
    BaselineNotReady,
    #[error("Invalid feature vector length")]
    InvalidVector,
}

/// 16-dimensional feature vector used for cosine similarity
pub type FeatureVector = [f32; 16];

/// Encrypted baseline stored inside the enclave (in real system)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BehavioralBaseline {
    pub vector: FeatureVector,
    pub sample_count: u32,
    pub last_updated: i64, // unix timestamp
}

impl BehavioralBaseline {
    pub fn new() -> Self {
        Self {
            vector: [0.0; 16],
            sample_count: 0,
            last_updated: 0,
        }
    }
}

/// Live signals extracted from a transaction attempt
#[derive(Clone, Debug)]
pub struct TransactionSignals {
    /// Normalised spending velocity (0.0 – 1.0+)
    pub velocity: f32,
    /// Amount relative to user's typical spend
    pub amount_ratio: f32,
    /// Hour of day (0–23 normalised)
    pub hour_of_day: f32,
    /// How familiar is the recipient (0.0 = never seen, 1.0 = very frequent)
    pub peer_familiarity: f32,
    /// Typing / tap cadence variance
    pub biometrics_score: f32,
    /// Closed-loop / structuring indicator
    pub mule_score: f32,
    // Remaining dimensions reserved for future signals
}

impl TransactionSignals {
    /// Convert signals into a 16-float feature vector
    pub fn to_vector(&self) -> FeatureVector {
        let mut v = [0.0f32; 16];
        v[0] = self.velocity;
        v[1] = self.amount_ratio;
        v[2] = self.hour_of_day;
        v[3] = self.peer_familiarity;
        v[4] = self.biometrics_score;
        v[5] = self.mule_score;
        // v[6..15] left as 0.0 for future expansion
        v
    }
}

/// Main behavioral engine
#[derive(Debug)]
pub struct BehavioralEngine {
    baseline: BehavioralBaseline,
    /// Short history for velocity calculation
    recent_amounts: VecDeque<u64>,
    max_history: usize,
}

impl BehavioralEngine {
    pub fn new() -> Self {
        Self {
            baseline: BehavioralBaseline::new(),
            recent_amounts: VecDeque::with_capacity(20),
            max_history: 20,
        }
    }

    /// Update the baseline with a new confirmed legitimate transaction
    pub fn update_baseline(&mut self, signals: &TransactionSignals) {
        let new_vec = signals.to_vector();
        let count = self.baseline.sample_count as f32;

        if self.baseline.sample_count == 0 {
            self.baseline.vector = new_vec;
        } else {
            // Simple moving average
            for i in 0..16 {
                self.baseline.vector[i] =
                    (self.baseline.vector[i] * count + new_vec[i]) / (count + 1.0);
            }
        }
        self.baseline.sample_count += 1;
        self.baseline.last_updated = chrono::Utc::now().timestamp();
    }

    /// Evaluate risk of a new transaction attempt
    pub fn evaluate(&self, signals: &TransactionSignals) -> Result<RiskTier, BehavioralError> {
        if self.baseline.sample_count < 5 {
            // Not enough history yet → treat as Medium for safety
            return Ok(RiskTier::Medium);
        }

        let live = signals.to_vector();
        let similarity = cosine_similarity(&self.baseline.vector, &live);

        // Thresholds (can be tuned later)
        if similarity >= 0.82 {
            Ok(RiskTier::Low)
        } else if similarity >= 0.60 {
            Ok(RiskTier::Medium)
        } else {
            Ok(RiskTier::High)
        }
    }

    /// Record a spend for velocity tracking
    pub fn record_spend(&mut self, amount: u64) {
        if self.recent_amounts.len() >= self.max_history {
            self.recent_amounts.pop_front();
        }
        self.recent_amounts.push_back(amount);
    }
}

/// Cosine similarity between two vectors
fn cosine_similarity(a: &FeatureVector, b: &FeatureVector) -> f32 {
    let mut dot = 0.0;
    let mut norm_a = 0.0;
    let mut norm_b = 0.0;

    for i in 0..16 {
        dot += a[i] * b[i];
        norm_a += a[i] * a[i];
        norm_b += b[i] * b[i];
    }

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot / (norm_a.sqrt() * norm_b.sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity_identical() {
        let v = [1.0f32; 16];
        assert!((cosine_similarity(&v, &v) - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_risk_tiers() {
        let mut engine = BehavioralEngine::new();
        let normal = TransactionSignals {
            velocity: 0.3,
            amount_ratio: 1.0,
            hour_of_day: 0.5,
            peer_familiarity: 0.9,
            biometrics_score: 0.85,
            mule_score: 0.1,
        };

        // Feed some history
        for _ in 0..6 {
            engine.update_baseline(&normal);
        }

        let risk = engine.evaluate(&normal).unwrap();
        assert_eq!(risk, RiskTier::Low);
    }
}
