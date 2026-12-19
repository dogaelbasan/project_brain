//! This repository's own `project_brain/` folder is the live example of the format.

use std::path::Path;

use brain_core::{Brain, Issue};

#[test]
fn the_example_in_this_repository_is_valid() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let brain = Brain::open(&repository).unwrap().unwrap();
    let snapshot = brain.snapshot().unwrap();

    assert!(!snapshot.sections.is_empty());
    let mut issues: Vec<&Issue> = Vec::new();
    issues.extend(&snapshot.brain.issues);
    issues.extend(&snapshot.layout_issues);
    for section in &snapshot.sections {
        issues.extend(&section.issues);
        issues.extend(section.links.iter().flat_map(|link| &link.issues));
        issues.extend(section.docs.iter().flat_map(|doc| &doc.issues));
    }
    assert!(issues.is_empty(), "{issues:#?}");
}
