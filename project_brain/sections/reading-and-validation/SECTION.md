---
id: "reading-and-validation"
title: "Reading and validation"
summary: "How brain-core reads a project_brain folder into one snapshot and reports problems as issues on the item they affect."
tech:
  - "Rust"
  - "serde-saphyr"
  - "serde"
paths:
  - "crates/brain-core/src/model.rs"
  - "crates/brain-core/src/store.rs"
  - "crates/brain-core/src/frontmatter.rs"
  - "crates/brain-core/src/layout.rs"
  - "crates/brain-core/src/names.rs"
links:
  - to: "file-format"
    label: "implements"
---

## What it does

Reads all files of a brain and turns them into one picture of the project: its sections, docs, links and
positions. While doing so, it finds mistakes such as a link to a missing section. A mistake in one file never
hides the others; it is shown as a warning on the item it affects.

## Tech

- **Rust**: all code in this section, in the library `crates/brain-core`.
- **serde-saphyr**: parses the YAML frontmatter into JSON values.
- **serde**, with `serde_json`: reads `.layout.json` and passes the result to the frontend.

## How it works

1. `Brain::open` finds the `project_brain` folder of a project.
2. `Brain::read_raw` reads every file into a `RawBrain`. A file that can't be read becomes an `Issue` in place
   of its content. Symbolic links are skipped, and folders inside a section are ignored.
3. `Snapshot::build` turns that into sections, links, docs, positions and issues, without touching the disk.
   This includes comparing the generated lists with what they should contain.

There is no cache and no file watcher. Each snapshot reads the whole folder again, and the app takes one when a
project is opened or reloaded and after every change.

### Problems never stop loading

A problem becomes an `Issue` with a code and a message on the section, link, doc or `BRAIN.md` it affects.
`snapshot` itself fails only if `project_brain/` is gone or its `sections/` folder can't be listed. A missing
`sections/` folder counts as empty.

Sections and docs with an invalid name are included with `usable: false`. They are shown, but no method opens
or changes them.

The `paths` of a section are passed on as plain text. Nothing checks whether they exist, because the app reads
nothing outside `project_brain/`.

### Changing the snapshot

The types in `crates/brain-core/src/model.rs` are serialized for the frontend, and `src/api.ts` mirrors them by
hand. Change both together.

## Key files

- `crates/brain-core/src/model.rs`: the snapshot, all issue codes and the validation.
- `crates/brain-core/src/store.rs`: `Brain::open`, `Brain::snapshot` and reading from disk.
- `crates/brain-core/src/frontmatter.rs`: splits a file into frontmatter and body and parses the YAML.
- `crates/brain-core/src/layout.rs`: reads and writes node positions.
- `crates/brain-core/src/names.rs`: the naming rules.

## Connections

- **File format**: defines the rules that are checked here.
- **File changes**: uses the snapshot to find out what else a change affects.
- **Projects and app window**: returns the snapshot to the frontend.
- **Diagram**: draws the snapshot.
- **Viewing and editing**: shows the sections and their issues.

<!-- brain:docs:start -->
- [Issue codes](issue-codes.md): Every warning the app can show, what causes it, where it appears and whether Repair can fix it.
<!-- brain:docs:end -->
