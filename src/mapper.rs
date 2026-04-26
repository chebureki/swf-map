use std::{fs, path::PathBuf};

use thiserror::Error;

use crate::archive::Archive;
use crate::hash::Sha256;
use crate::symlink;

#[derive(Debug)]
pub struct Mapper {
    config: Config,
    archive: Archive,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub target_dir: PathBuf,
}

impl Config {
    pub fn new(target_dir: impl Into<PathBuf>) -> Self {
        Self {
            target_dir: target_dir.into(),
        }
    }
}

impl Mapper {
    pub fn new(config: Config, archive: Archive) -> Result<Self, Error> {
        if config.target_dir.try_exists()? {
            return Err(Error::TargetAlreadyExists(config.target_dir));
        }

        Ok(Self { config, archive })
    }

    pub fn push(
        &mut self,
        target_path: impl Into<PathBuf>,
        target_hash: Sha256,
    ) -> Result<(), Error> {
        let target_path = target_path.into();
        let archive_path =
            self.archive
                .lookup(&target_hash)
                .ok_or_else(|| Error::MissingArchiveEntry {
                    target_path: target_path.clone(),
                    target_hash,
                })?;

        let output_path = self.config.target_dir.join(target_path);

        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }

        symlink::symlink(archive_path, &output_path)?;

        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("target directory already exists: {0}")]
    TargetAlreadyExists(PathBuf),
    #[error("archive does not contain requested hash for {target_path}: {target_hash}")]
    MissingArchiveEntry {
        target_path: PathBuf,
        target_hash: Sha256,
    },
    #[error("failed to link from archive: {0}")]
    Symlink(#[from] symlink::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
