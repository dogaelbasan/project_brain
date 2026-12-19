---
title: "Generated lists"
summary: "How the section index and the docs lists are rendered, compared, regenerated and repaired, and when each of these happens."
---

`crates/brain-core/src/blocks.rs` handles both lists with one type, `BlockKind`. `INDEX` is the section
index in `BRAIN.md` and `DOCS` is the docs list in a `SECTION.md`. They differ only in their marker texts
and in the line for an empty list.

- `lines` renders the entries. `index_lines` and `docs_lines` in `crates/brain-core/src/model.rs` choose
  them, leaving out items with invalid names and sections without a `SECTION.md`.
- `find` returns `Valid`, `Missing` or `Broken`. Valid means one start marker followed by one end
  marker, each alone on its line. It does not know about code fences.
- `is_current` compares the list on disk with the expected lines. It ignores blank lines and trailing
  whitespace.
- `regenerate` replaces the lines between valid markers and does nothing otherwise.
- `repair` regenerates if it can. Otherwise it removes stray marker lines and appends a new block at the
  end of the file, so old list lines can stay behind as normal text.

## When lists change

| Trigger                                             | Effect                                        |
| --------------------------------------------------- | --------------------------------------------- |
| A section is created, renamed or deleted in the app | `sync_index`                                  |
| A doc is created, renamed or deleted in the app     | `sync_docs` for its section                   |
| A save in the app changes a title or summary        | `sync_after_edit` calls the matching one      |
| The files are loaded                                | Nothing is written; problems become warnings  |
| The user presses Repair                             | `repair_index` or `repair_docs`               |

`sync_block` does nothing if the file is missing or its markers are not valid. Only Repair may fix
markers or create a missing `BRAIN.md`, for which
`crates/brain-core/src/store.rs` holds the `STARTER` text.

For every file except `BRAIN.md`, markers are searched for in the body only, through `on_body` in
`crates/brain-core/src/store.rs`.

## Sort order

`Brain::list` sorts by name without the `.md` extension, in byte order. So `foo.md` comes before
`foo-bar.md`, although a plain sort of the file names gives the opposite.
