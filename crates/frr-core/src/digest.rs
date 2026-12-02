//! Content identities with exactly one textual representation (BD-0012.1).

use core::{fmt, str::FromStr};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// A BLAKE3 content digest, encoded as 32 raw bytes or 64 lowercase hex digits.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Blake3([u8; 32]);

/// The plan's content-address spelling for the same BLAKE3 value.
pub type ContentHash = Blake3;
/// The plan's generic spelling for the same BLAKE3 value.
pub type Digest = Blake3;

/// A root over canonical line digests, distinct from an arbitrary object hash.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MmrRoot(pub Blake3);

/// A digest boundary rejected a noncanonical representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DigestError {
    Length { expected: usize, actual: usize },
    NonCanonicalHex { offset: usize },
}

impl fmt::Display for DigestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { expected, actual } => {
                write!(f, "digest length {actual}; expected {expected}")
            }
            Self::NonCanonicalHex { offset } => {
                write!(f, "digest requires lowercase hexadecimal at byte {offset}")
            }
        }
    }
}

impl std::error::Error for DigestError {}

impl Blake3 {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn hash(bytes: &[u8]) -> Self {
        Self(*blake3::hash(bytes).as_bytes())
    }

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub const fn to_bytes(self) -> [u8; 32] {
        self.0
    }

    pub fn from_slice(bytes: &[u8]) -> Result<Self, DigestError> {
        let raw = bytes.try_into().map_err(|_| DigestError::Length {
            expected: 32,
            actual: bytes.len(),
        })?;
        Ok(Self(raw))
    }
}

pub(crate) fn write_hex(bytes: &[u8], f: &mut fmt::Formatter<'_>) -> fmt::Result {
    for byte in bytes {
        write!(f, "{byte:02x}")?;
    }
    Ok(())
}

pub(crate) fn parse_hex<const N: usize>(value: &str) -> Result<[u8; N], DigestError> {
    if value.len() != N * 2 {
        return Err(DigestError::Length {
            expected: N * 2,
            actual: value.len(),
        });
    }
    let mut bytes = [0; N];
    for (i, digit) in value.bytes().enumerate() {
        let nibble = match digit {
            b'0'..=b'9' => digit - b'0',
            b'a'..=b'f' => digit - b'a' + 10,
            _ => return Err(DigestError::NonCanonicalHex { offset: i }),
        };
        bytes[i / 2] |= nibble << (4 * (1 - i % 2));
    }
    Ok(bytes)
}

impl FromStr for Blake3 {
    type Err = DigestError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        parse_hex(value).map(Self)
    }
}

impl fmt::Display for Blake3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hex(&self.0, f)
    }
}

impl fmt::Debug for Blake3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Blake3({self})")
    }
}

impl Serialize for Blake3 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            self.0.serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for Blake3 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            let text = String::deserialize(deserializer)?;
            text.parse().map_err(de::Error::custom)
        } else {
            <[u8; 32]>::deserialize(deserializer).map(Self)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_canonical() {
        let value = Blake3::from_bytes([0xab; 32]);
        let canonical = "ab".repeat(32);
        assert_eq!(value.to_string(), canonical, "one lowercase text spelling");
        assert_eq!(canonical.parse::<Blake3>(), Ok(value));
        assert!(canonical.to_uppercase().parse::<Blake3>().is_err());
        assert!("00".repeat(31).parse::<Blake3>().is_err());
        assert!(format!("{}g0", "00".repeat(31)).parse::<Blake3>().is_err());
        assert!(Blake3::from_slice(&[0; 31]).is_err());
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, format!("\"{canonical}\""));
        assert_eq!(serde_json::from_str::<Blake3>(&json).unwrap(), value);
        assert!(
            serde_json::from_str::<Blake3>(&format!("\"{}\"", canonical.to_uppercase())).is_err()
        );
        eprintln!("hex_canonical: uppercase, malformed and short digests refused");
    }

    #[test]
    fn blake3_known_answers() {
        // Public BLAKE3 known-answer vectors, pinned independently of this wrapper.
        assert_eq!(
            Blake3::hash(b"").to_string(),
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );
        assert_eq!(
            Blake3::hash(b"abc").to_string(),
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
        assert_eq!(Blake3::hash(b"abc").to_bytes().len(), 32);
    }
}
