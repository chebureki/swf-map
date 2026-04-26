use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use crate::file_iter;
use crate::hash::Sha256;
use sha2::{Digest, Sha256 as Sha256Hasher};
use thiserror::Error;

#[derive(Debug)]
pub struct Archive(HashMap<Sha256, PathBuf>);

impl Archive {
    pub fn from_path(archive_path: impl Into<PathBuf>) -> Result<Self, Error> {
        let archive_path = archive_path.into();
        let archive_path = fs::canonicalize(archive_path)?;

        if !archive_path.is_dir() {
            return Err(Error::NotDirectory(archive_path));
        }

        let mut map = HashMap::new();
        for path in file_iter::FileIter::from_path(archive_path) {
            let path = path?;
            let hash = hash_file(&path)?;
            map.entry(hash).or_insert(path);
        }

        Ok(Self(map))
    }

    pub fn lookup(&self, hash: &Sha256) -> Option<&PathBuf> {
        self.0.get(&hash)
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("archive path is not a directory: {0}")]
    NotDirectory(PathBuf),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

fn hash_file(path: &Path) -> Result<Sha256, Error> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256Hasher::new();
    let mut buffer = [0; 64 * 1024];

    loop {
        let bytes_read = file.read(&mut buffer)?;

        if bytes_read == 0 {
            break;
        }

        hasher.update(&buffer[..bytes_read]);
    }

    Ok(Sha256(hasher.finalize().into()))
}
