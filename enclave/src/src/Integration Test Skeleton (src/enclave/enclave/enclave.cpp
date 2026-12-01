#include "enclave.hpp"
#include <cstring>
#include <atomic>
#include <vector>
#include <mutex>
#include <random>

struct EnclaveHandle {
    std::atomic<uint64_t> mono_counter{0};
    std::vector<uint8_t> sk;
    std::mutex mtx;
    bool initialized = false;
};

extern "C" {

EnclaveHandle* enclave_create(void) {
    auto* h = new (std::nothrow) EnclaveHandle();
    if (!h) return nullptr;
    h->sk.resize(32);
    std::random_device rd;
    for (auto& b : h->sk) b = static_cast<uint8_t>(rd());
    h->initialized = true;
    return h;
}

void enclave_destroy(EnclaveHandle* handle) {
    if (!handle) return;
    // Best-effort zeroize
    if (!handle->sk.empty()) {
        std::fill(handle->sk.begin(), handle->sk.end(), 0);
    }
    delete handle;
}

EnclaveStatus enclave_generate_keypair(EnclaveHandle* handle,
                                       uint8_t* out_public_key,
                                       size_t* public_key_len) {
    if (!handle || !handle->initialized || !out_public_key || !public_key_len)
        return ENCLAVE_NOT_INITIALIZED;
    // Simulated public key
    std::memset(out_public_key, 0xA5, 32);
    *public_key_len = 32;
    return ENCLAVE_OK;
}

EnclaveStatus enclave_sign(EnclaveHandle* handle,
                           const uint8_t* message,
                           size_t message_len,
                           uint8_t* out_signature,
                           size_t* signature_len,
                           int require_biometric) {
    if (!handle || !handle->initialized) return ENCLAVE_NOT_INITIALIZED;
    if (require_biometric) {
        // In real TEE this would trigger biometric prompt
        // For now we accept
    }
    if (!out_signature || !signature_len) return ENCLAVE_ERROR;
    // Simulated 64-byte signature
    std::memset(out_signature, 0x5A, 64);
    *signature_len = 64;
    return ENCLAVE_OK;
}

EnclaveStatus enclave_get_monotonic_counter(EnclaveHandle* handle, uint64_t* counter) {
    if (!handle || !handle->initialized || !counter) return ENCLAVE_NOT_INITIALIZED;
    *counter = handle->mono_counter.load(std::memory_order_acquire);
    return ENCLAVE_OK;
}

EnclaveStatus enclave_increment_monotonic_counter(EnclaveHandle* handle, uint64_t* new_value) {
    if (!handle || !handle->initialized || !new_value) return ENCLAVE_NOT_INITIALIZED;
    *new_value = handle->mono_counter.fetch_add(1, std::memory_order_acq_rel) + 1;
    return ENCLAVE_OK;
}

EnclaveStatus enclave_attest_device(EnclaveHandle* handle,
                                   uint8_t* out_token,
                                   size_t* token_len) {
    if (!handle || !handle->initialized || !out_token || !token_len)
        return ENCLAVE_NOT_INITIALIZED;
    std::memset(out_token, 0x11, 48);
    *token_len = 48;
    return ENCLAVE_OK;
}

} // extern "C"
