
# ROWD Network

**POWERING THE NEXT WAVE OF ONCHAIN TRADING.**

Official repository for the ROWD Network — an independent Layer 1 blockchain built primarily in Rust.

**Website:** https://rowdnetwork.grok.me

> **Status: Early Development**
>
> This repository contains foundational types, a node skeleton, and design documentation.
> The network is **not** mainnet-ready. No public network is running. All consensus,
> networking, and execution logic is either unimplemented or in the design stage.

## What is implemented

| Component | Status | Location |
|-----------|--------|----------|
| Core types (Address, Hash, Transaction, Block) | Implemented & tested | `crates/rowd-core` |
| Consensus trait & placeholder | Interface only | `crates/rowd-consensus` |
| Node binary (CLI skeleton) | Skeleton | `crates/rowd-node` |
| Documentation | Complete for current stage | `docs/` |

## What is planned

- Concrete consensus engine
- Peer-to-peer networking
- Transaction execution and state
- Validator set management
- On-chain trading primitives
- Public testnet

See [docs/roadmap.md](docs/roadmap.md) for the development roadmap.

## Repository Structure


## Getting Started

### Prerequisites

- Rust 1.75 or later (stable)
- Cargo

### Build

```bash
cargo build --workspace
```

### Test

```bash
cargo test --workspace
```

### Run the Node CLI

Show available command-line options:

```bash
cargo run -p rowd-node -- --help
```

Run with verbose output:

```bash
cargo run -p rowd-node -- --verbose
```


