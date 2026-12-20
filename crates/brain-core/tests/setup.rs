//! The one file the app may write outside a `project_brain` folder.

use std::fs;
use std::path::Path;

use brain_core::{Error, SetupFile, setup_file, write_setup_file};
use tempfile::TempDir;

const NAME: &str = "BRAIN_SETUP.md";

/// The names of everything in a folder.
fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap();
    let mut names: Vec<String> = entries
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn writes_exactly_the_prompt_of_this_repository() {
    let dir = TempDir::new().unwrap();
    assert_eq!(setup_file(dir.path()).unwrap(), SetupFile::Missing);
    write_setup_file(dir.path(), false).unwrap();

    let original = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(NAME);
    assert_eq!(
        fs::read(dir.path().join(NAME)).unwrap(),
        fs::read(original).unwrap()
    );
    assert_eq!(setup_file(dir.path()).unwrap(), SetupFile::Current);
    assert_eq!(names(dir.path()), [NAME]);
}

#[test]
fn an_existing_file_is_only_replaced_when_asked() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(NAME);
    let other = dir.path().join("hard-link.md");
    fs::write(&other, "mine").unwrap();
    fs::hard_link(&other, &path).unwrap();

    assert_eq!(setup_file(dir.path()).unwrap(), SetupFile::Different);
    assert!(matches!(
        write_setup_file(dir.path(), false),
        Err(Error::AlreadyExists(_))
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), "mine");

    write_setup_file(dir.path(), true).unwrap();
    assert_eq!(setup_file(dir.path()).unwrap(), SetupFile::Current);
    assert_eq!(fs::read_to_string(&other).unwrap(), "mine");
}

#[test]
fn a_project_with_a_brain_gets_no_file() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("project_brain")).unwrap();
    for replace in [false, true] {
        assert!(write_setup_file(dir.path(), replace).is_err());
    }
    assert_eq!(names(dir.path()), ["project_brain"]);
}

#[test]
fn only_an_existing_folder_is_accepted() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("file");
    fs::write(&file, "x").unwrap();
    for project in [dir.path().join("missing"), file] {
        for replace in [false, true] {
            assert!(write_setup_file(&project, replace).is_err(), "{project:?}");
        }
    }
    assert_eq!(names(dir.path()), ["file"]);
}

#[test]
fn a_folder_with_that_name_is_left_alone() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join(NAME)).unwrap();
    fs::write(dir.path().join(NAME).join("keep"), "x").unwrap();
    assert_eq!(setup_file(dir.path()).unwrap(), SetupFile::Different);
    for replace in [false, true] {
        assert!(write_setup_file(dir.path(), replace).is_err());
    }
    assert!(dir.path().join(NAME).join("keep").exists());
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_never_written_through() {
    use std::os::unix::fs::symlink;

    let outside = TempDir::new().unwrap();
    let target = outside.path().join("target.md");
    fs::write(&target, "secret").unwrap();
    for link_to in [&target, &outside.path().join("new.md")] {
        let dir = TempDir::new().unwrap();
        symlink(link_to, dir.path().join(NAME)).unwrap();
        assert_eq!(setup_file(dir.path()).unwrap(), SetupFile::Different);
        for replace in [false, true] {
            assert!(write_setup_file(dir.path(), replace).is_err());
        }
        assert!(dir.path().join(NAME).is_symlink());
    }
    // A project_brain that is a link is refused as everywhere else.
    let dir = TempDir::new().unwrap();
    symlink(outside.path(), dir.path().join("project_brain")).unwrap();
    assert!(write_setup_file(dir.path(), true).is_err());

    assert_eq!(fs::read_to_string(&target).unwrap(), "secret");
    assert_eq!(names(outside.path()), ["target.md"]);
    assert_eq!(names(dir.path()), ["project_brain"]);
}
