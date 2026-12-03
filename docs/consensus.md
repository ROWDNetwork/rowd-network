
# ROWD Network Consensus Design

## Status: Proposed — Not Implemented

ROWD Network is considering a Proof of Stake (PoS) consensus model combined with Byzantine Fault Tolerant (BFT) principles.

This is a proposed design only. No consensus algorithm is currently implemented.

## Design Goals

- Reliable block validation
- Validator participation
- Network consistency
- Resistance to malicious or faulty validators
- Deterministic transaction ordering

## Proposed Proof of Stake

Validators may participate in consensus based on a staking mechanism.

The validator selection process, staking rules, rewards, and penalties have not been implemented or finalized.

## Proposed BFT Design

A future BFT-based protocol may allow validators to agree on blocks while tolerating certain faulty participants.

The exact protocol, safety assumptions, fault thresholds, and networking requirements remain undecided.

## Current Implementation

The `rowd-consensus` crate currently provides:

- `ConsensusEngine` trait
- `UnimplementedEngine` placeholder
- `ConsensusError`

No block agreement, validator voting, or block finalization is implemented.
