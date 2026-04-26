use std::{fs, path::PathBuf};

pub struct FileIter {
    stack: Vec<PathBuf>,
}

impl FileIter {
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        Self {
            stack: vec![path.into()],
        }
    }

    pub fn from_paths(paths: impl IntoIterator<Item = PathBuf>) -> Self {
        Self {
            stack: paths.into_iter().collect(),
        }
    }
}

impl Iterator for FileIter {
    type Item = std::io::Result<PathBuf>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.stack.pop() {
                None => return None,
                Some(path) if path.is_dir() => {
                    let result = fs::read_dir(path).and_then(|entries| {
                        entries
                            .map(|entry| entry.map(|entry| entry.path()))
                            .try_for_each(|path| {
                                self.stack.push(path?);
                                Ok(())
                            })
                    });

                    if let Err(error) = result {
                        self.stack.clear();
                        return Some(Err(error));
                    }
                }
                Some(path) if path.is_file() => return Some(Ok(path)),
                Some(_) => {}
            }
        }
    }
}
