---
id: "file-format"
title: "File format"
summary: "What a project_brain folder contains, which three places define its rules and must change together, and how agents generate and update one."
---

The format is the contract between the app, the agents that write brains and the agents that read them. The
files on disk are the only source of truth; the app has no database.

A brain is a `BRAIN.md`, one folder per section with a `SECTION.md`, and optional detail docs. YAML
frontmatter holds ids, titles, summaries and links. The lists of sections and docs are generated from it
and sit between marker comments.

## Three copies of the rules

| Where                      | Role                                                                  |
| -------------------------- | --------------------------------------------------------------------- |
| `docs/FORMAT.md`           | The definition: names, frontmatter, links, generated lists, validation, renames. |
| `BRAIN_SETUP.md`           | The prompt users copy into their own project. It repeats the rules because it travels alone. |
| `crates/brain-core/src`    | The implementation that validates and edits the files.                |

If you change one, change all of them. No test compares the two documents with the code. The app also
repeats a few rules in its texts, such as the name hint in `src/App.tsx` and the setup steps in
`src/components/Start.tsx`.

The template for `BRAIN.md` also exists twice: in `BRAIN_SETUP.md`, and as `STARTER` in
`crates/brain-core/src/store.rs` for a `BRAIN.md` that the app creates.

`BRAIN_SETUP.md` tells users they can delete it from their project afterwards. That is about their copy.
In this repository it is part of the product.

## Decisions worth knowing

- The folder name identifies a section. An `id` that differs is a mistake in the file, and links resolve
  against the folder name.
- Links are stored only in the section they start from.
- Unknown frontmatter keys are allowed, and the app keeps them.
- The app never repairs a generated list on its own. It shows a warning and a Repair button.
- Text outside the markers belongs to the author.

## Editing a brain by hand

Read `docs/FORMAT.md` first. After changing a title or summary, or adding, renaming or removing a file,
also update the list that shows it, because only changes made in the app do that automatically.

<!-- brain:docs:start -->
_No detail docs yet._
<!-- brain:docs:end -->
