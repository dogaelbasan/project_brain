//! The list of recent projects.
//!
//! This is the only file the app touches outside a `project_brain` folder. It lives in the app's own
//! config folder.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use brain_core::{Error, Result};

const FILE: &str = "recent-projects.json";
const MAX: usize = 10;

/// Most recent first. An unreadable list counts as empty, because it can be rebuilt by use.
pub fn load(config_dir: &Path) -> Vec<PathBuf> {
    fs::read(config_dir.join(FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn remember(config_dir: &Path, project: &Path) -> Result<()> {
    let mut list = load(config_dir);
    list.retain(|p| p != project);
    list.insert(0, project.to_path_buf());
    list.truncate(MAX);
    let save = || {
        fs::create_dir_all(config_dir)?;
        let text = serde_json::to_vec_pretty(&list)
            .map_err(|e| std::io::Error::new(ErrorKind::InvalidData, e))?;
        fs::write(config_dir.join(FILE), text)
    };
    save().map_err(|source| Error::Io {
        path: FILE.into(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_latest_projects_without_duplicates() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("not-created-yet");
        assert!(load(&config).is_empty());
        for i in 0..12 {
            remember(&config, Path::new(&format!("/p{i}"))).unwrap();
        }
        remember(&config, Path::new("/p5")).unwrap();
        let list = load(&config);
        assert_eq!(list.len(), MAX);
        assert_eq!(list[..2], [PathBuf::from("/p5"), PathBuf::from("/p11")]);
        assert_eq!(list.iter().filter(|p| p.ends_with("p5")).count(), 1);
    }

    #[test]
    fn a_damaged_list_counts_as_empty() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(FILE), "{").unwrap();
        assert!(load(dir.path()).is_empty());
    }
}
