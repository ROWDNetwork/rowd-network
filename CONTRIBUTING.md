
# Contributing to ROWD Network

Thank you for your interest in contributing to ROWD Network.

ROWD Network is an independent Layer 1 blockchain project in early development, primarily written in Rust.

## Getting Started

1. Fork the repository.
2. Clone your fork.
3. Install Rust stable and Cargo.
4. Create a branch for your changes.
5. Make your changes and add tests where appropriate.

## Development Guidelines

- Follow standard Rust formatting.
- Keep code simple, readable, and documented.
- Add unit tests for new functionality.
- Avoid introducing unnecessary dependencies.
- Clearly identify incomplete or experimental features.

## Before Submitting

Run these commands:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Pull Requests

Please include:

- A clear description of your changes.
- The reason for the changes.
- Relevant tests.
- Any known limitations.

## Security

Do not report security vulnerabilities through public issues. Follow the instructions in `SECURITY.md`.

Thank you for helping build ROWD Network.
