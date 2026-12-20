//! Reads, validates and edits `project_brain/` folders as described in `docs/FORMAT.md`.

mod blocks;
mod error;
mod frontmatter;
mod layout;
mod model;
mod names;
mod store;

pub use error::{Error, Result};
pub use frontmatter::body_of;
pub use layout::Position;
pub use model::{BrainFile, Doc, Issue, IssueCode, Link, Section, Snapshot};
pub use store::{BRAIN_DIR, Brain, Fields, FileRef, FileView};
