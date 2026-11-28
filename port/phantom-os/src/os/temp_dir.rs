// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/TempDir.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Runtime temporary directory with delete-on-deinit semantics.

use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Io,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseMode {
    Delete,
    Retain,
}

/// A temporary directory that is destroyed on deinit.
#[derive(Debug)]
pub struct TempDir {
    /// Parent directory path.
    parent: PathBuf,
    /// Name buffer; `name()` returns the basename.
    name_buf: String,
    /// Full path to the created directory (seam field retained from T-0006).
    pub path: String,
    /// Full path to the created directory.
    dir_path: PathBuf,
}

impl TempDir {
    /// Create the temporary directory, retrying on name collisions.
    pub fn init() -> Result<TempDir, Error> {
        let parent = PathBuf::from(super::file::alloc_tmp_dir(&super::environ_map()));
        loop {
            let mut buf = [0u8; super::file::RANDOM_BASENAME_LEN];
            let basename = super::file::random_basename(&mut buf).map_err(|_| Error::Io)?;
            let name = String::from_utf8_lossy(basename).into_owned();
            let path = parent.join(&name);
            match std::fs::create_dir(&path) {
                Ok(()) => {
                    return Ok(TempDir {
                        parent,
                        name_buf: name,
                        path: path.to_string_lossy().into_owned(),
                        dir_path: path,
                    });
                }
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(_) => return Err(Error::Io),
            }
        }
    }

    /// Name is just the basename, not the full path.
    pub fn name(&self) -> &str {
        &self.name_buf
    }

    /// Full path of the temporary directory.
    pub fn path(&self) -> &std::path::Path {
        &self.dir_path
    }

    /// Finish with the temporary directory, deleting all contents by default.
    pub fn deinit(self) {
        self.close(CloseMode::Delete);
    }

    /// Close the directory handle, optionally retaining the directory.
    pub fn close(self, mode: CloseMode) {
        match mode {
            CloseMode::Delete => {
                let _ = std::fs::remove_dir_all(&self.dir_path);
            }
            CloseMode::Retain => {}
        }
    }

    /// Canonicalized path of the directory (mirrors `dir.realPath`).
    pub fn real_path(&self) -> Result<PathBuf, Error> {
        std::fs::canonicalize(&self.dir_path).map_err(|_| Error::Io)
    }

    /// Open a handle to a child of the parent directory.
    pub fn parent_open(&self) -> Result<(), Error> {
        std::fs::metadata(self.parent.join(self.name()))
            .map(|_| ())
            .map_err(|_| Error::Io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: anonymous test in TempDir.zig:81
    #[test]
    fn temp_dir_deinit_deletes() {
        let path;
        {
            let td = TempDir::init().unwrap();
            let nameval = td.name();
            assert!(!nameval.is_empty());

            // Can open a new handle to it, proving it exists.
            td.parent_open().unwrap();
            path = td.real_path().unwrap();

            td.deinit();
        }
        assert!(std::fs::metadata(&path).is_err());
    }

    // upstream test: "close retains temporary directory"
    #[test]
    fn close_retains_temporary_directory() {
        let td = TempDir::init().unwrap();
        let path = td.real_path().unwrap();
        td.close(CloseMode::Retain);

        // A retained directory is still openable.
        assert!(std::fs::metadata(&path).is_ok());
        let _ = std::fs::remove_dir(&path);
    }
}
