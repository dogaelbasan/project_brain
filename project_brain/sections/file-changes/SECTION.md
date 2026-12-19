---
id: "file-changes"
title: "Changing brain files"
summary: "How brain-core creates, edits, renames and deletes brain files, stays inside the folder, detects conflicts and updates what depends on a change."
links:
  - to: "file-format"
    label: "follows the rules of"
  - to: "reading-and-validation"
    label: "plans changes from"
---

Every change goes through a method of `Brain` in `crates/brain-core/src/store.rs`. The desktop app adds no
file logic of its own.

## Staying inside the folder

Callers name a file by section id and doc name (`FileRef`), never by path. `Brain::resolve` is the only
place that builds paths. It rejects separators and `..`, and any symbolic link on the way, including
`project_brain/` itself. Ids and doc names must also pass `crates/brain-core/src/names.rs` first. New code
must get its paths from `resolve` or from a helper that uses it.

## Conflicts

`save_file` and `update_fields` take `base`, the text the edit started from. If the file on disk is
different, they return `Error::Conflict`. `None` skips the check, for a user who chose to overwrite.

Other changes have no `base`. They read the file right before they write it, so they apply to the latest
version. Changing or removing a link also checks that the link is still the expected one.

## What a change also updates

- Creating, renaming or deleting a section updates the index in `BRAIN.md`. Doing so with a doc updates
  the docs list in its section. Saving a new title or summary updates the list that shows it.
- `rename_section` also changes the `id`, every link to the section and its saved position. It works out
  all new texts before it changes anything, so a file that can't be edited stops the rename early.
- `delete_section` removes the folder and the saved position. Links to the section stay in the other
  files and show up as broken.
- Positions are merged into `.layout.json`. A file that can't be read is only replaced when the user moves
  a node.

## Limits

Files are written in place with `fs::write`, without a temporary file, undo or backup. A rename touches
several files, so a disk error in the middle can leave it half done.

<!-- brain:docs:start -->
- [Frontmatter edits](frontmatter-edits.md): How single frontmatter values and links are changed in place, and the check that refuses an edit rather than damage a file.
- [Generated lists](generated-lists.md): How the section index and the docs lists are rendered, compared, regenerated and repaired, and when each of these happens.
<!-- brain:docs:end -->
