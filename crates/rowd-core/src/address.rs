
use std::fmt;
use std::str::FromStr;

use crate::RowdError;

/// A ROWD account address containing exactly 20 bytes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Address(pub [u8; 20]);

impl Address {
    pub const LENGTH: usize = 20;

    pub const fn new(bytes: [u8; 20]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 20] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        let mut output = String::with_capacity(40);

        for byte in self.0 {
            use fmt::Write;
            write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
        }

        output
    }
}

impl FromStr for Address {
    type Err = RowdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.strip_prefix("0x").unwrap_or(value);

        if value.len() != 40 {
            return Err(RowdError::InvalidAddressLength(value.len()));
        }

        let mut bytes = [0u8; 20];

        for (index, chunk) in value.as_bytes().chunks_exact(2).enumerate() {
            let pair = std::str::from_utf8(chunk)
                .map_err(|_| RowdError::InvalidHex)?;

            bytes[index] = u8::from_str_radix(pair, 16)
                .map_err(|_| RowdError::InvalidHex)?;
        }

        Ok(Self(bytes))
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{}", self.to_hex())
    }
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Address({self})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_hex_round_trip() {
        let address = Address([1u8; 20]);
        let parsed = Address::from_str(&address.to_hex()).unwrap();

        assert_eq!(address, parsed);
    }

    #[test]
    fn address_accepts_prefix() {
        let address = format!("0x{}", "ab".repeat(20));
        let parsed = Address::from_str(&address).unwrap();

        assert_eq!(parsed.0, [0xabu8; 20]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(Address::from_str("abcd").is_err());
    }
}
