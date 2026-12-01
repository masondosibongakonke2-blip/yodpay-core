#pragma once
#include <cstdint>
#include <cstddef>

#ifdef __cplusplus
extern "C" {
#endif

// Opaque handle
typedef struct EnclaveHandle EnclaveHandle;

// Result codes
enum EnclaveStatus {
    ENCLAVE_OK = 0,
    ENCLAVE_ERROR = 1,
    ENCLAVE_BIOMETRIC_REQUIRED = 2,
    ENCLAVE_COUNTER_OVERFLOW = 3,
    ENCLAVE_KEY_NOT_FOUND = 4
};

// Create / destroy
EnclaveHandle* enclave_create();
void enclave_destroy(EnclaveHandle* h);

// Hardware-backed key generation (returns public key)
EnclaveStatus enclave_generate_key(EnclaveHandle* h,
                                   uint8_t* out_pubkey, size_t* pubkey_len);

// Sign only after biometric / physical presence attestation
EnclaveStatus enclave_sign(EnclaveHandle* h,
                           const uint8_t* msg, size_t msg_len,
                           uint8_t* out_sig, size_t* sig_len,
                           bool require_biometric);

// Monotonic spend counter (hardware-backed, non-resettable)
EnclaveStatus enclave_get_counter(EnclaveHandle* h, uint64_t* counter);
EnclaveStatus enclave_increment_counter(EnclaveHandle* h, uint64_t* new_counter);

// Device integrity attestation token
EnclaveStatus enclave_attest(EnclaveHandle* h,
                             uint8_t* out_token, size_t* token_len);

#ifdef __cplusplus
}
#endif
#include "enclave.hpp"
#include <cstring>
#include <atomic>
#include <vector>
#include <mutex>

struct EnclaveHandle {
    std::atomic<uint64_t> mono_counter{0};
    std::vector<uint8_t> private_key;   // In real TEE this never leaves the enclave
    std::mutex mtx;
    bool biometric_present = false;
};

extern "C" {

EnclaveHandle* enclave_create() {
    auto* h = new EnclaveHandle();
    // Simulate key material (in production generated inside TEE)
    h->private_key.resize(32, 0xAB);
    return h;
}

void enclave_destroy(EnclaveHandle* h) {
    if (h) {
        // Zeroize
        std::fill(h->private_key.begin(), h->private_key.end(), 0);
        delete h;
    }
}

EnclaveStatus enclave_generate_key(EnclaveHandle* h,
                                   uint8_t* out_pubkey, size_t* pubkey_len) {
    if (!h || !out_pubkey || !pubkey_len) return ENCLAVE_ERROR;
    // Simplified: return a deterministic public key for demo
    std::memset(out_pubkey, 0xCD, 32);
    *pubkey_len = 32;
    return ENCLAVE_OK;
}

EnclaveStatus enclave_sign(EnclaveHandle* h,
                           const uint8_t* msg, size_t msg_len,
                           uint8_t* out_sig, size_t* sig_len,
                           bool require_biometric) {
    if (!h) return ENCLAVE_ERROR;
    if (require_biometric && !h->biometric_present) {
        return ENCLAVE_BIOMETRIC_REQUIRED;
    }
    // Simulated signature
    std::memset(out_sig, 0xEF, 64);
    *sig_len = 64;
    return ENCLAVE_OK;
}

EnclaveStatus enclave_get_counter(EnclaveHandle* h, uint64_t* counter) {
    if (!h || !counter) return ENCLAVE_ERROR;
    *counter = h->mono_counter.load();
    return ENCLAVE_OK;
}

EnclaveStatus enclave_increment_counter(EnclaveHandle* h, uint64_t* new_counter) {
    if (!h || !new_counter) return ENCLAVE_ERROR;
    *new_counter = h->mono_counter.fetch_add(1) + 1;
    return ENCLAVE_OK;
}

EnclaveStatus enclave_attest(EnclaveHandle* h,
                             uint8_t* out_token, size_t* token_len) {
    if (!h || !out_token || !token_len) return ENCLAVE_ERROR;
    // Simulated attestation token
    std::memset(out_token, 0x11, 48);
    *token_len = 48;
    return ENCLAVE_OK;
}

} // extern "C"



CARGO TML
[package]
name = "yodpay-core"
version = "0.1.0"
edition = "2021"
authors = ["Sibongakonke Masondo <your-email>"]
description = "YODPAY offline-first payment protocol – Gideon Mesh core"

[dependencies]
blake3 = "1.5"
ed25519-dalek = { version = "2.1", features = ["rand_core"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
bincode = "1.3"
zeroize = { version = "1.7", features = ["derive"] }
rand = "0.8"
rand_core = "0.6"
hex = "0.4"
thiserror = "1.0"
log = "0.4"
env_logger = "0.11"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1.8", features = ["v4", "serde"] }
sha2 = "0.10"

# Post-quantum trait abstraction (placeholder for pqcrypto-dilithium or ml-dsa)
# In production replace with a real audited crate
pqcrypto-traits = "0.3"

[build-dependencies]
cc = "1.0"

[profile.release]
lto = true
codegen-units = 1
panic = "abort"
