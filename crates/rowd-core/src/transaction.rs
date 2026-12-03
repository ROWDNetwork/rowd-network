
use crate::{Address, Hash, RowdError};

/// A basic transfer transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub from: Address,
    pub to: Address,
    pub amount: u64,
    pub nonce: u64,
}

impl Transaction {
    pub fn new(
        from: Address,
        to: Address,
        amount: u64,
        nonce: u64,
    ) -> Result<Self, RowdError> {
        if amount == 0 {
            return Err(RowdError::InvalidTransaction(
                "amount must be greater than zero".to_string(),
            ));
        }

        Ok(Self {
            from,
            to,
            amount,
            nonce,
        })
    }

    /// Computes a deterministic hash of this transaction.
    pub fn hash(&self) -> Hash {
        let mut data = Vec::with_capacity(56);

        data.extend_from_slice(self.from.as_bytes());
        data.extend_from_slice(self.to.as_bytes());
        data.extend_from_slice(&self.amount.to_be_bytes());
        data.extend_from_slice(&self.nonce.to_be_bytes());

        Hash::digest(&data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_valid_transfer() {
        let tx = Transaction::new(
            Address([1; 20]),
            Address([2; 20]),
            100,
            0,
        );

        assert!(tx.is_ok());
    }

    #[test]
    fn rejects_zero_amount() {
        let tx = Transaction::new(
            Address([1; 20]),
            Address([2; 20]),
            0,
            0,
        );

        assert!(tx.is_err());
    }

    #[test]
    fn transaction_hash_is_deterministic() {
        let tx = Transaction::new(
            Address([1; 20]),
            Address([2; 20]),
            100,
            0,
        ).unwrap();

        assert_eq!(tx.hash(), tx.hash());
    }
}
