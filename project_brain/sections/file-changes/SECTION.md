---
id: "file-changes"
title: "File changes"
summary: "How brain-core creates, edits, renames and deletes brain files, stays inside the folder, detects conflicts and updates what depends on a change."
tech:
  - "Rust"
  - "yaml-edit"
  - "serde-saphyr"
paths:
  - "crates/brain-core/src/store.rs"
  - "crates/brain-core/src/frontmatter.rs"
  - "crates/brain-core/src/blocks.rs"
  - "crates/brain-core/src/names.rs"
links:
  - to: "file-format"
    label: "follows the rules of"
  - to: "reading-and-validation"
    label: "plans changes from"
---

## What it does

Carries out every change the app makes to a brain: saving text, editing titles and links, and creating,
renaming or deleting sections and docs. It keeps everything else in the files as the author wrote it, never
touches anything outside the `project_brain` folder, and updates the lists and links that depend on a change.

## Tech

- **Rust**: all code in this section, in the library `crates/brain-core`.
- **yaml-edit**: changes single values in the frontmatter and keeps comments and formatting.
- **serde-saphyr**: parses the frontmatter again after each edit, to check the result.

## How it works

1. A caller names a file by section id and doc name (`FileRef`), never by path. The names must pass
   `crates/brain-core/src/names.rs`, and `Brain::resolve` turns them into a path.
2. `save_file` and `update_fields` compare the file on disk with `base`, the text the edit started from. If it
   is different, they return `Error::Conflict`. `None` skips the check, for a user who chose to overwrite.
   Other changes read the file right before they write it. Changing or removing a link also checks that the
   link is still the expected one.
3. `edit` in `crates/brain-core/src/frontmatter.rs` applies the change and refuses it if the result isn't
   exactly what was intended.
4. The file is written in place. Then everything that depends on the change is updated.

### What a change also updates

- `create_section` starts a section with the five standard headings and an empty docs list.
- Creating, renaming or deleting a section updates the index in `BRAIN.md`. Doing so with a doc updates the
  docs list in its section. Saving a new title or summary updates the list that shows it.
- `rename_section` also changes the `id`, every link to the section and its saved position.
- `delete_section` also removes every link to the section and its saved position.
- Positions are merged into `.layout.json`. A file that can't be read is only replaced when the user moves a
  node.

`rename_section` and `delete_section` work out all new texts before they change anything, so a file that can't
be edited stops them early. A section with an invalid folder name can't be edited, so a link from it blocks
deleting its target.

### Staying inside the folder

`Brain::resolve` is the only place that builds paths. It rejects separators and `..`, and any symbolic link on
the way, including `project_brain/` itself. New code must get its paths from it or from a helper that uses it.

### Limits

Files are written with `fs::write`, without a temporary file, undo or backup. Renaming or deleting a section
can touch several files, so a disk error in the middle can leave the change half done.

## Key files

- `crates/brain-core/src/store.rs`: `Brain`, with a method for each kind of change, and all file access.
- `crates/brain-core/src/frontmatter.rs`: edits and checks frontmatter.
- `crates/brain-core/src/blocks.rs`: the generated lists.
- `crates/brain-core/src/names.rs`: which ids and doc names are allowed.

## Connections

- **File format**: defines what every changed file must look like afterwards.
- **Reading and validation**: provides the snapshot from which renames, deletes and lists are planned.
- **Projects and app window**: calls these methods, one for each command.

<!-- brain:docs:start -->
- [Frontmatter edits](frontmatter-edits.md): How single frontmatter values and links are changed in place, and the check that refuses an edit rather than damage a file.
- [Generated lists](generated-lists.md): How the section index and the docs lists are rendered, compared, regenerated and repaired, and when each of these happens.
<!-- brain:docs:end -->
