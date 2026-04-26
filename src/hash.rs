use std::{fmt, fs, io::Read, path::Path, str::FromStr};

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sha256(pub [u8; 32]);

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }

        Ok(())
    }
}

impl FromStr for Sha256 {
    type Err = ParseSha256Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim();

        if value.len() != 64 {
            return Err(ParseSha256Error);
        }

        let mut bytes = [0; 32];

        for (index, chunk) in value.as_bytes().chunks_exact(2).enumerate() {
            let hex = std::str::from_utf8(chunk).map_err(|_| ParseSha256Error)?;
            bytes[index] = u8::from_str_radix(hex, 16).map_err(|_| ParseSha256Error)?;
        }

        Ok(Self(bytes))
    }
}

#[derive(Debug, Clone, Copy, Error)]
#[error("invalid sha256 hash")]
pub struct ParseSha256Error;

pub fn sha256_from_mapping_file(path: impl AsRef<Path>) -> Result<Sha256, Error> {
    let file = fs::File::open(path)?;
    let mut buffer = String::new();

    file.take(96).read_to_string(&mut buffer)?;

    Ok(buffer.parse()?)
}

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    ParseSha256(#[from] ParseSha256Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
