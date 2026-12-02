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

---

## Multi-Modal Transport Layer

YODPAY is designed to move value even when normal internet is unavailable, using multiple complementary channels:

- **Dynamic Signed QR Codes** — Time-bound, cryptographically signed QR payloads that allow two phones with zero internet, Bluetooth, or NFC to transfer signed money optically. Works on every budget smartphone (critical for emerging markets).
- **P2P Local Beaming** — Direct device-to-device transfer over Bluetooth Low Energy (BLE) and Wi-Fi Direct for fast, air-gapped settlement in close proximity.
- **WhatsApp / Email / SMS Tokens** — Dual-confirmation and recovery payloads that can be delivered over existing messaging channels once any connectivity returns.
- **Satellite Burst-Sync** — Integration with the Gideon Satellite Terminal that queues offline state under strict limits and only transmits during real satellite pass windows.

- - **Satellite Burst-Sync (Optional)** — Deep isolation support can be enabled through the [Gideon Satellite Terminal](https://github.com/masondosibongakonke2-blip/gideon-satellite-terminal-), which queues offline state and performs controlled burst synchronization during satellite pass windows.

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
