---
id: "reading-and-validation"
title: "Reading and validation"
summary: "How brain-core reads a project_brain folder into one snapshot and reports problems as issues on the item they affect."
links:
  - to: "file-format"
    label: "implements"
---

`Brain::open` in `crates/brain-core/src/store.rs` finds the `project_brain` folder of a project, and
`Brain::snapshot` reads all of it. The result is the only view of a brain that the app has.

## From files to snapshot

1. `Brain::read_raw` reads every file into a `RawBrain`. A file that can't be read becomes an `Issue` in
   place of its content. Symbolic links are skipped, and folders inside a section are ignored.
2. `Snapshot::build` in `crates/brain-core/src/model.rs` turns that into sections, links, docs, positions
   and issues, without touching the disk.

`crates/brain-core/src/frontmatter.rs` splits a file into frontmatter and body and parses the YAML.
`crates/brain-core/src/names.rs` holds the naming rules. `crates/brain-core/src/layout.rs` reads node
positions.

There is no cache and no file watcher. Each snapshot reads the whole folder again, and the app takes one
when a project is opened or reloaded and after every change.

## Problems never stop loading

A problem in one file must not hide the rest, so it becomes an `Issue` with a code and a message on the
section, link, doc or `BRAIN.md` it affects. `snapshot` itself fails only if `project_brain/` is gone
or its `sections/` folder can't be listed. A missing `sections/` folder counts as empty.

Sections and docs with an invalid name are included with `usable: false`. They are shown, but no method
opens or changes them.

## Changing the snapshot

The types in `crates/brain-core/src/model.rs` are serialized for the frontend, and `src/api.ts` mirrors
them by hand. Change both together.

<!-- brain:docs:start -->
- [Issue codes](issue-codes.md): Every warning the app can show, what causes it, where it appears and whether Repair can fix it.
<!-- brain:docs:end -->
