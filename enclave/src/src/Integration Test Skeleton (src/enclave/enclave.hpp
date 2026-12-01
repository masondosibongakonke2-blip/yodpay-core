#pragma once
#include <cstdint>
#include <cstddef>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct EnclaveHandle EnclaveHandle;

typedef enum {
    ENCLAVE_OK = 0,
    ENCLAVE_ERROR = 1,
    ENCLAVE_BIOMETRIC_REQUIRED = 2,
    ENCLAVE_COUNTER_OVERFLOW = 3,
    ENCLAVE_NOT_INITIALIZED = 4
} EnclaveStatus;

EnclaveHandle* enclave_create(void);
void enclave_destroy(EnclaveHandle* handle);

EnclaveStatus enclave_generate_keypair(EnclaveHandle* handle,
                                       uint8_t* out_public_key,
                                       size_t* public_key_len);

EnclaveStatus enclave_sign(EnclaveHandle* handle,
                           const uint8_t* message,
                           size_t message_len,
                           uint8_t* out_signature,
                           size_t* signature_len,
                           int require_biometric);

EnclaveStatus enclave_get_monotonic_counter(EnclaveHandle* handle, uint64_t* counter);
EnclaveStatus enclave_increment_monotonic_counter(EnclaveHandle* handle, uint64_t* new_value);

EnclaveStatus enclave_attest_device(EnclaveHandle* handle,
                                   uint8_t* out_token,
                                   size_t* token_len);

#ifdef __cplusplus
}
#endif
