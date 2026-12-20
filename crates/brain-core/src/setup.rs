//! Puts the setup prompt into a project that has no brain yet.
//!
//! `BRAIN_SETUP.md` in the root of a project is the only file the app ever writes into a project outside
//! its `project_brain` folder. Nothing here takes a file name: callers only choose the project.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::Path;

use serde::Serialize;

use crate::{Brain, Error, Result};

const SETUP_FILE: &str = "BRAIN_SETUP.md";
/// The prompt as it is in this repository, built into the app.
const SETUP_TEXT: &str = include_str!("../../../BRAIN_SETUP.md");

/// What is at the place of the setup prompt in a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SetupFile {
    Missing,
    /// The same text as the one in the app.
    Current,
    /// Anything else with that name.
    Different,
}

pub fn setup_file(project: &Path) -> Result<SetupFile> {
    let path = project.join(SETUP_FILE);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(SetupFile::Missing),
        Err(e) => Err(io_error(e)),
        Ok(meta) if !meta.is_file() || meta.len() != SETUP_TEXT.len() as u64 => {
            Ok(SetupFile::Different)
        }
        Ok(_) => match fs::read(&path).map_err(io_error)? == SETUP_TEXT.as_bytes() {
            true => Ok(SetupFile::Current),
            false => Ok(SetupFile::Different),
        },
    }
}

/// Writes the setup prompt into the root of `project`, which must be a folder without a brain. A file
/// that is already there is only replaced if `replace` is set, and only if it is a normal file.
pub fn write_setup_file(project: &Path, replace: bool) -> Result<()> {
    // Also fails if the project doesn't exist or its project_brain is a symbolic link.
    if Brain::open(project)?.is_some() {
        return Err(Error::Invalid("This project already has a brain".into()));
    }
    let path = project.join(SETUP_FILE);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(io_error(e)),
        // Writing through a link would change a file somewhere else.
        Ok(meta) if !meta.is_file() => {
            return Err(Error::Invalid(format!(
                "{SETUP_FILE} in this folder is a folder or a symbolic link, so the app leaves it alone"
            )));
        }
        Ok(_) if !replace => return Err(Error::AlreadyExists(SETUP_FILE.into())),
        // Removed and not overwritten, because the file may be a hard link to another one.
        Ok(_) => fs::remove_file(&path).map_err(io_error)?,
    }
    // Fails if something has appeared at that place in the meantime, also if it is a link.
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(io_error)?;
    file.write_all(SETUP_TEXT.as_bytes()).map_err(io_error)
}

fn io_error(source: std::io::Error) -> Error {
    Error::Io {
        path: SETUP_FILE.into(),
        source,
    }
}
