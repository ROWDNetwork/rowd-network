
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowdError {
    InvalidAddressLength(usize),
    InvalidHex,
    InvalidTransaction(String),
    InvalidBlock(String),
}

impl fmt::Display for RowdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAddressLength(length) => {
                write!(f, "Invalid address length: expected 40 hex characters, got {length}")
            }
            Self::InvalidHex => write!(f, "Invalid hexadecimal value"),
            Self::InvalidTransaction(message) => {
                write!(f, "Invalid transaction: {message}")
            }
            Self::InvalidBlock(message) => {
                write!(f, "Invalid block: {message}")
            }
        }
    }
}

impl std::error::Error for RowdError {}
