# YODPAY Core

**Offline-first payment protocol for partitioned and constrained networks.**

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

YODPAY is the first product of **Gideon Mesh** — an edge-first architecture designed to keep critical coordination and value transfer alive when central networks and power grids fail.

This repository contains a complete working protocol foundation, including adaptive consensus, cryptographic safety, local mesh abstraction, reconciliation, multi-modal transport, and protocol-native defense.

---

## Core Features

**Adaptive Local Byzantine Consensus**
- 3f+1 → Normal conditions
- 2f+1 → Network partition
- 1f+1 → Extreme isolation (requires human cryptographic approval)

**Transaction Lifecycle**  
`PendingOffline → ConfirmedLocal → Settled`

- Offline spending limits with tiered risk controls  
- Double-spend protection via sequential nonces  
- Ed25519 cryptographic signatures  
- Human cryptographic authority in Extreme mode  
- Edge persistence (SQLite)  
- Telemetry-driven network mode switching  
- Local mesh networking abstraction  
- Deterministic reconciliation layer  
- Structured key management
- 
## Advanced Security, Identity & Orbital Layers (v2)

YODPAY includes a second generation of edge defenses and identity controls designed for real-world constrained environments.

### Hardware-Bound Identity & Offline Risk Controls
- Users receive a human-readable cryptographic handle (e.g. `@thabo.yod`) permanently bound to an Ed25519 keypair inside the device secure enclave.
- Tiered trust model (Standard / Merchant / Enterprise) with configurable offline spend limits and hop-count restrictions.
- Strict hop counters prevent endless peer-to-peer laundering of funds without eventual online or satellite reconciliation.
- Designed to be currency-agnostic — all limits are expressed in abstract units.

### Pre-Execution Immune Filter
- All incoming QR, BLE, and satellite payloads are quarantined in a zero-trust sandbox before they can touch the ledger.
- Deterministic parsers reject malformed or out-of-bounds data.
- Mathematical state invariants verify that every balance change is a valid signed delta.
- Cryptographic canary decoys detect modified clients, emulators, or spoofing attempts.
- Local fraud proofs can be gossiped to neighboring devices for rapid quarantine of rogue keys.

### Edge Janitor (Background Hygiene)
- Continuously vacuums expired temporary buffers and partial handshake state.
- Compacts sequential nonce histories into rolling hash roots to keep storage small.
- Supports automatic rotation of ephemeral session keys.
- Produces signed Hygiene Receipts that can be inspected during security audits.

### Bluetooth-to-Satellite Burst-Sync
- Optional integration with the [Gideon Satellite Terminal](https://github.com/masondosibongakonke2-blip/gideon-satellite-terminal-).
- Compresses offline batches into ultra-compact binary frames suitable for BLE-to-LEO uplinks.
- Orbital pass scheduler activates the radio only during short satellite windows to preserve battery.
- Enables true deep-isolation settlement when terrestrial networks are completely unavailable.
- ## Protocol-Native Active Defense & Mesh Quarantine

YODPAY implements a strict, legal high-press defense model designed for auditors and banks:

- **Pre-Execution Intercept** — Every incoming QR, BLE, or satellite packet is held in a zero-trust sandbox. Invalid signatures, nonces, or state transitions are dropped before they can touch the ledger.
- **Gossip Quarantine (Red Card)** — When a node detects fraud (double-spend, invalid signature, canary trigger, etc.), it creates a signed Fraud Proof and gossips it to nearby peers. Honest nodes immediately blacklist the rogue public key.
- **Cryptographic Tarpits** — Suspicious peers can be placed into a tarpit that requires them to solve proof-of-work challenges, exhausting their resources while protecting real users.
- **Forensic Evidence Capture** — Triggered canaries and confirmed attacks generate sealed Forensic Receipts. These are uploaded to partner banks and fraud teams as soon as any connectivity returns.
- **Edge Janitor Purge** — After rejecting malicious input, temporary buffers and tainted state are immediately zeroized.

This design is purely defensive. It never sends attack payloads outward. It traps, isolates, and documents bad actors inside the protocol — the approach security auditors and regulated institutions expect.
---

## Multi-Modal Transport Layer

YODPAY is designed to move value even when normal internet is unavailable, using multiple complementary channels:

- **Dynamic Signed QR Codes** — Time-bound, cryptographically signed QR payloads that allow two phones with zero internet, Bluetooth, or NFC to transfer signed money optically. Works on every budget smartphone (critical for emerging markets).
- **P2P Local Beaming** — Direct device-to-device transfer over Bluetooth Low Energy (BLE) and Wi-Fi Direct for fast, air-gapped settlement in close proximity.
- **WhatsApp / Email / SMS Tokens** — Dual-confirmation and recovery payloads that can be delivered over existing messaging channels once any connectivity returns.
  
- 

- - **Satellite Burst-Sync (Optional)** — Deep isolation support can be enabled through the [Gideon Satellite Terminal](https://github.com/masondosibongakonke2-blip/gideon-satellite-terminal-), which queues offline state and performs controlled burst synchronization during satellite pass windows.
  - 

### Connectivity Coverage

| Connectivity Level              | Transport Method              | How YODPAY Moves Value |
|--------------------------------|-------------------------------|------------------------|
| Total Air-Gap (0% Network)     | Optical QR Codes              | Camera-to-screen scan of Ed25519-signed offline transactions |
| Local Proximity (Off-Grid)     | BLE / Wi-Fi Direct / NFC      | Direct peer-to-peer beaming + adaptive local consensus |
| Intermittent / Low-Bandwidth   | WhatsApp / Chat / Email       | Self-contained cryptographic payment tokens |
| Deep Isolation / Grid Blackout | Gideon Satellite Terminal     | Queued settlements with entropy filtering + orbital burst-sync |

---

## Protocol-Native Defense

Security is built into the protocol itself rather than added as an afterthought:

- **On-Device Behavioral Anomaly Detection** — A local “Financial Rhythm” engine evaluates spending velocity, peer familiarity, and interaction patterns on-device. It can automatically challenge or freeze suspicious offline activity without sending private data to external servers.
- **Hardware Enclave Limits** — Private keys and critical counters are designed to live inside hardware security modules (Android StrongBox / TEE or iOS Secure Enclave), combined with monotonic counters.
- **Tiered Offline Risk Controls** — Spending limits and confirmation requirements automatically tighten as network conditions degrade or behavioral risk rises.

- How the flow works (simple summary)
ImmuneFilter catches dirty packets early (sandbox + canary).
If anything is wrong → ActiveDefense immediately:
Blacklists the rogue public key
Creates a signed Fraud Proof
Creates a Forensic Receipt
Janitor instantly cleans temporary buffers and tainted state.
When the phone later has connectivity, Forensic Receipts can be uploaded to partner banks.
This is the exact “high-press” defensive loop auditors like:
Intercept → Quarantine → Purge → Evidence.

---

## Repository Structure
rust/
├── src/
│   ├── main.rs              # Integrated node implementation
│   ├── crypto.rs            # Ed25519 signatures + human approval
│   ├── persist.rs           # Edge persistence (SQLite)
│   ├── telemetry.rs         # Telemetry parsing + mode influence
│   ├── mesh.rs              # Local mesh networking abstraction
│   ├── reconciliation.rs    # Deterministic online reconciliation
│   └── keystore.rs          # Key management
├── Cargo.toml
cpp/                         # C++ reference implementation
enclave/                     # Hardware enclave related code
gideon_mesh_simulator.py     # Interactive adaptive consensus simulator
Gideon_Mesh_Contrarian_Thesis_and_Architecture.md
README.md

LICENSE
---

## License

This project is licensed under the **MIT License**.  
See the [LICENSE](LICENSE) file for details.

---
