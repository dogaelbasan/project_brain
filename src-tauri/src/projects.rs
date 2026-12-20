//! The list of saved projects that the home screen shows.
//!
//! It is one JSON file in the app's own config folder. Removing a project from it never touches the
//! project itself.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use brain_core::{Error, Result};

const FILE: &str = "recent-projects.json";

/// Most recent first. An unreadable list counts as empty, because it can be rebuilt by use.
pub fn load(config_dir: &Path) -> Vec<PathBuf> {
    fs::read(config_dir.join(FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Puts a project at the top of the list.
pub fn remember(config_dir: &Path, project: &Path) -> Result<()> {
    let mut list = load(config_dir);
    list.retain(|p| p != project);
    list.insert(0, project.to_path_buf());
    save(config_dir, &list)
}

pub fn remove(config_dir: &Path, project: &Path) -> Result<()> {
    let mut list = load(config_dir);
    list.retain(|p| p != project);
    save(config_dir, &list)
}

fn save(config_dir: &Path, list: &[PathBuf]) -> Result<()> {
    let write = || {
        fs::create_dir_all(config_dir)?;
        let text = serde_json::to_vec_pretty(list)
            .map_err(|e| std::io::Error::new(ErrorKind::InvalidData, e))?;
        fs::write(config_dir.join(FILE), text)
    };
    write().map_err(|source| Error::Io {
        path: FILE.into(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_project_once_with_the_latest_first() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("not-created-yet");
        assert!(load(&config).is_empty());
        for i in 0..12 {
            remember(&config, Path::new(&format!("/p{i}"))).unwrap();
        }
        remember(&config, Path::new("/p5")).unwrap();
        let list = load(&config);
        assert_eq!(list.len(), 12);
        assert_eq!(list[..2], [PathBuf::from("/p5"), PathBuf::from("/p11")]);
        assert_eq!(list.iter().filter(|p| p.ends_with("p5")).count(), 1);
    }

    #[test]
    fn removing_a_project_leaves_its_folder_alone() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("shop");
        fs::create_dir(&project).unwrap();
        fs::write(project.join("file"), "x").unwrap();
        remember(dir.path(), &project).unwrap();
        remember(dir.path(), Path::new("/other")).unwrap();
        remove(dir.path(), &project).unwrap();
        remove(dir.path(), Path::new("/never-added")).unwrap();
        assert_eq!(load(dir.path()), [PathBuf::from("/other")]);
        assert!(project.join("file").exists());
    }

    #[test]
    fn a_damaged_list_counts_as_empty() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(FILE), "{").unwrap();
        assert!(load(dir.path()).is_empty());
    }
}
