use crate::SchemaError;
use frr_core::ContentHash;

pub(crate) fn count(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u64).to_be_bytes());
}

pub(crate) struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], tag: &[u8]) -> Result<Self, SchemaError> {
        bytes
            .strip_prefix(tag)
            .map(Self)
            .ok_or(SchemaError::InvalidEncoding)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], SchemaError> {
        let (value, rest) = self
            .0
            .split_first_chunk()
            .ok_or(SchemaError::InvalidEncoding)?;
        self.0 = rest;
        Ok(*value)
    }
    pub fn byte(&mut self) -> Result<u8, SchemaError> {
        Ok(self.array::<1>()?[0])
    }
    pub fn u64(&mut self) -> Result<u64, SchemaError> {
        Ok(u64::from_be_bytes(self.array()?))
    }
    pub fn digest(&mut self) -> Result<ContentHash, SchemaError> {
        Ok(ContentHash::from_bytes(self.array()?))
    }
    /// Reject counts that cannot fit in the input before allocating.
    pub fn count(&mut self, min_width: usize) -> Result<usize, SchemaError> {
        let n = usize::try_from(self.u64()?).map_err(|_| SchemaError::InvalidEncoding)?;
        (n <= self.0.len() / min_width)
            .then_some(n)
            .ok_or(SchemaError::InvalidEncoding)
    }
    pub fn finish(self) -> Result<(), SchemaError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(SchemaError::InvalidEncoding)
        }
    }
}
