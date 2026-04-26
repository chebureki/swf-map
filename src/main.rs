/* NOTE:
 * sorry I can't be bothered with testing on windows lol
 */
#[cfg(not(unix))]
compile_error!("box-node-media currently only supports Unix platforms");

use std::path::{Path, PathBuf};

use clap::Parser;
use thiserror::Error;

pub mod archive;
pub mod file_iter;
pub mod hash;
pub mod mapper;
pub mod symlink;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Error> {
    let args = Args::parse();
    let archive = archive::Archive::from_path(args.archive)?;
    let mut mapper = mapper::Mapper::new(mapper::Config::new(args.target), archive)?;

    for mapping in args.mapping {
        push_mapping(&mut mapper, &mapping)?;
    }

    Ok(())
}

fn push_mapping(mapper: &mut mapper::Mapper, mapping: &Path) -> Result<(), Error> {
    let mapping_root = if mapping.is_dir() {
        mapping
    } else {
        mapping.parent().unwrap_or_else(|| Path::new(""))
    };

    for path in file_iter::FileIter::from_path(mapping) {
        let path = path?;
        let target_path =
            path.strip_prefix(mapping_root)
                .map_err(|source| Error::StripMappingRoot {
                    path: path.clone(),
                    mapping: mapping_root.to_path_buf(),
                    source,
                })?;
        let hash = hash::sha256_from_mapping_file(&path)?;

        mapper.push(target_path, hash)?;
    }

    Ok(())
}

#[derive(Debug, Parser)]
struct Args {
    #[arg(long)]
    archive: PathBuf,
    #[arg(long)]
    target: PathBuf,
    #[arg(long, required = true)]
    mapping: Vec<PathBuf>,
}

#[derive(Debug, Error)]
enum Error {
    #[error("mapping file is not under mapping root: {path}")]
    StripMappingRoot {
        path: PathBuf,
        mapping: PathBuf,
        #[source]
        source: std::path::StripPrefixError,
    },
    #[error(transparent)]
    Archive(#[from] archive::Error),
    #[error(transparent)]
    Hash(#[from] hash::Error),
    #[error(transparent)]
    Mapper(#[from] mapper::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
