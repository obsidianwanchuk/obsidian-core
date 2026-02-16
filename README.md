# OBSIDIAN

**A privacy-first Layer 1 blockchain with native AI agent support, zk-SNARK privacy, and Bitcoin-anchored finality.**

[![License: MIT](https://img.shields.io/badge/License-MIT-black.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)

---

## Overview

OBSIDIAN is a next-generation blockchain protocol designed from the ground up to solve three fundamental problems in decentralized systems:

1. **Privacy** — First-class zk-SNARK support for confidential transactions and private smart contract execution
2. **AI-Native Agents** — Built-in runtime for autonomous AI agents that can transact, govern, and compose on-chain
3. **Bitcoin-Grade Finality** — Proof-of-Stake consensus with periodic anchoring to Bitcoin for inherited security guarantees

## Architecture

```
┌─────────────────────────────────────────────────┐
│                  obsidian-core                    │
│              (Node Binary / CLI)                  │
├──────────┬──────────┬──────────┬────────────────┤
│ obsidian │ obsidian │ obsidian │   obsidian     │
│    -vm   │-consensus│ -privacy │    -agent      │
│  (zkVM)  │(PoS+BTC) │(zk-SNARK)│  (AI Runtime)  │
├──────────┴──────────┴──────────┴────────────────┤
│               obsidian-network                    │
│              (P2P / libp2p)                       │
├──────────────────────────────────────────────────┤
│               obsidian-types                      │
│          (Shared Types & Primitives)              │
└──────────────────────────────────────────────────┘
```

## Crates

| Crate | Description |
|---|---|
| [`obsidian-core`](crates/obsidian-core) | Main node binary and CLI interface |
| [`obsidian-vm`](crates/obsidian-vm) | Zero-knowledge virtual machine for smart contract execution |
| [`obsidian-consensus`](crates/obsidian-consensus) | Proof-of-Stake consensus with Bitcoin anchoring |
| [`obsidian-privacy`](crates/obsidian-privacy) | zk-SNARK circuit definitions and proof generation |
| [`obsidian-agent`](crates/obsidian-agent) | AI agent runtime and on-chain agent framework |
| [`obsidian-network`](crates/obsidian-network) | Peer-to-peer networking layer built on libp2p |
| [`obsidian-types`](crates/obsidian-types) | Shared types, primitives, and trait definitions |

## Getting Started

### Prerequisites

- Rust 1.85+ (install via [rustup](https://rustup.rs/))
- Git

### Build

```bash
git clone https://github.com/nicetryOP/obsidian-core.git
cd obsidian-core
cargo build --release
```

### Run a Development Node

```bash
cargo run --release -- --dev
```

### Run Tests

```bash
cargo test --workspace
```

## Development

### Project Structure

```
obsidian-core/
├── Cargo.toml              # Workspace root
├── crates/
│   ├── obsidian-core/      # Node binary
│   ├── obsidian-vm/        # Execution engine
│   ├── obsidian-consensus/ # Consensus protocol
│   ├── obsidian-privacy/   # Privacy layer
│   ├── obsidian-agent/     # AI agent runtime
│   ├── obsidian-network/   # P2P networking
│   └── obsidian-types/     # Shared types
├── LICENSE
└── README.md
```

### Contributing

We welcome contributions. Please read the contributing guidelines before submitting a PR.

1. Fork the repo
2. Create your feature branch (`git checkout -b feat/my-feature`)
3. Commit your changes (`git commit -am 'feat: add new feature'`)
4. Push to the branch (`git push origin feat/my-feature`)
5. Open a Pull Request

## Roadmap

- [x] Project scaffolding and workspace setup
- [ ] Core type definitions and primitives
- [ ] Basic block and transaction structures
- [ ] PoS validator selection and block production
- [ ] P2P network layer with gossip protocol
- [ ] zkVM execution engine
- [ ] zk-SNARK proof generation and verification
- [ ] Bitcoin anchoring mechanism
- [ ] AI agent runtime and SDK
- [ ] Testnet launch
- [ ] Mainnet

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

---

**OBSIDIAN** — Privacy. Intelligence. Finality.
