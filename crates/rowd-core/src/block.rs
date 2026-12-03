
use crate::{Hash, Transaction};

/// A basic ROWD block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub height: u64,
    pub previous_hash: Hash,
    pub transactions: Vec<Transaction>,
    pub transactions_root: Hash,
}

impl Block {
    pub fn new(
        height: u64,
        previous_hash: Hash,
        transactions: Vec<Transaction>,
    ) -> Self {
        let transactions_root = Self::calculate_transactions_root(&transactions);

        Self {
            height,
            previous_hash,
            transactions,
            transactions_root,
        }
    }

    /// Calculates a simple hash over the ordered transaction hashes.
    pub fn calculate_transactions_root(transactions: &[Transaction]) -> Hash {
        let mut data = Vec::with_capacity(transactions.len() * Hash::LENGTH);

        for transaction in transactions {
            data.extend_from_slice(transaction.hash().as_bytes());
        }

        Hash::digest(&data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Address;

    #[test]
    fn creates_block_with_transaction_root() {
        let transaction = Transaction::new(
            Address([1; 20]),
            Address([2; 20]),
            100,
            0,
        ).unwrap();

        let block = Block::new(
            1,
            Hash::default(),
            vec![transaction],
        );

        assert_eq!(block.height, 1);
        assert_eq!(
            block.transactions_root,
            Block::calculate_transactions_root(&block.transactions)
        );
    }

    #[test]
    fn empty_block_has_deterministic_root() {
        let first = Block::calculate_transactions_root(&[]);
        let second = Block::calculate_transactions_root(&[]);

        assert_eq!(first, second);
    }
}
