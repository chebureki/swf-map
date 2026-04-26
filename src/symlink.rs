use std::{fs, path::Path};

use thiserror::Error;

// TODO: add windows support yuck
pub fn symlink(source: &Path, target: &Path) -> Result<(), Error> {
    match std::os::unix::fs::symlink(source, target) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            fs::remove_file(target).map_err(|error| Error::Io {
                source: source.to_path_buf(),
                target: target.to_path_buf(),
                error,
            })?;

            std::os::unix::fs::symlink(source, target).map_err(|error| Error::Io {
                source: source.to_path_buf(),
                target: target.to_path_buf(),
                error,
            })
        }
        Err(error) => Err(Error::Io {
            source: source.to_path_buf(),
            target: target.to_path_buf(),
            error,
        }),
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("failed to create symlink: {source} -> {target}")]
    Io {
        source: std::path::PathBuf,
        target: std::path::PathBuf,
        #[source]
        error: std::io::Error,
    },
}
