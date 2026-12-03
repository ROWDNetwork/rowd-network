
use rowd_core::Block;

/// Interface for a ROWD consensus engine.
///
/// This is an interface only. No consensus algorithm is implemented yet.
pub trait ConsensusEngine {
    fn validate_block(&self, block: &Block) -> Result<(), ConsensusError>;
}

/// Placeholder engine that deliberately does not validate blocks.
pub struct UnimplementedEngine;

impl ConsensusEngine for UnimplementedEngine {
    fn validate_block(&self, _block: &Block) -> Result<(), ConsensusError> {
        Err(ConsensusError::NotImplemented)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsensusError {
    NotImplemented,
}

impl std::fmt::Display for ConsensusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotImplemented => {
                write!(f, "Consensus engine is not implemented")
            }
        }
    }
}

impl std::error::Error for ConsensusError {}
