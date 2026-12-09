use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use tempfile::NamedTempFile;

use crate::{Error, Project, Proposal, Result, Review, review};

const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn initialize(&self, project: &Project) -> Result<()> {
        project.validate()?;
        let output = self.prepare(project)?;
        output
            .persist_noclobber(&self.path)
            .map_err(|error| io_error(&self.path, error.error))?;
        Ok(())
    }

    pub fn read(&self) -> Result<Project> {
        let project: Project = read_file(&self.path)?;
        project.validate()?;
        Ok(project)
    }

    pub fn review(&self, proposal: &Proposal) -> Result<Review> {
        review(&self.read()?, proposal)
    }

    pub fn apply(&self, proposal: &Proposal) -> Result<Review> {
        // All RadRust writers use the same persistent sidecar as the lock file.
        // Replacing the project file therefore cannot invalidate the lock.
        let mut lock_path = self.path.as_os_str().to_owned();
        lock_path.push(".lock");
        let lock_path = PathBuf::from(lock_path);
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|error| io_error(&lock_path, error))?;
        lock.try_lock()
            .map_err(|error| io_error(&lock_path, error.into()))?;
        let change = self.review(proposal)?;
        if change.before != change.after {
            let output = self.prepare(&change.after)?;
            output
                .persist(&self.path)
                .map_err(|error| io_error(&self.path, error.error))?;
        }
        Ok(change)
    }

    fn prepare(&self, project: &Project) -> Result<NamedTempFile> {
        let directory = self
            .path
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut output =
            NamedTempFile::new_in(directory).map_err(|error| io_error(directory, error))?;
        serde_json::to_writer_pretty(&mut output, project)?;
        output
            .write_all(b"\n")
            .map_err(|error| io_error(&self.path, error))?;
        output
            .as_file()
            .sync_all()
            .map_err(|error| io_error(&self.path, error))?;
        Ok(output)
    }
}

impl Proposal {
    pub fn load(path: &Path) -> Result<Self> {
        read_file(path)
    }

    pub fn from_reader(reader: impl Read) -> Result<Self> {
        read_input(reader)
    }
}

pub fn read_input<T: DeserializeOwned>(reader: impl Read) -> Result<T> {
    read_json(reader, Path::new("<stdin>"))
}

fn read_file<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let file = File::open(path).map_err(|error| io_error(path, error))?;
    read_json(file, path)
}

fn read_json<T: DeserializeOwned>(reader: impl Read, path: &Path) -> Result<T> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io_error(path, error))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(Error::Invalid(format!(
            "{} exceeds the 32 MiB input limit",
            path.display()
        )));
    }
    Ok(serde_json::from_slice(
        bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes),
    )?)
}

fn io_error(path: &Path, source: io::Error) -> Error {
    Error::Io {
        path: path.to_owned(),
        source,
    }
}
