---
id: "file-format"
title: "File format"
summary: "What a project_brain folder contains, which three places define its rules and must change together, and how agents generate and update one."
tech:
  - "Markdown"
  - "YAML"
paths:
  - "docs/FORMAT.md"
  - "BRAIN_SETUP.md"
---

## What it does

Defines what a `project_brain` folder looks like, so that agents can write one, other agents can read it, and
the app can show and edit it. It comes with a prompt that users copy into their own project. Their agent
follows it to create or update the folder.

## Tech

- **Markdown**: all content. Plain files that people, agents and Git can work with.
- **YAML**: the frontmatter with ids, titles, summaries, technologies, paths and links.

## How it works

1. A user gets `BRAIN_SETUP.md` into their project, with New project in the app or by copying it, and asks their
   agent to follow it.
2. The agent explores the code, chooses sections named after what the product does, and writes the files: a
   `BRAIN.md`, one folder per section with a `SECTION.md`, and optional detail docs.
3. The agent checks the result and adds a pointer to the `AGENTS.md` or `CLAUDE.md` of the project.
4. Later agents read `BRAIN.md`, choose sections by their summary, and update what they change.

The files on disk are the only source of truth; the app has no database.

### Three copies of the rules

| Where                   | Role                                                                  |
| ----------------------- | --------------------------------------------------------------------- |
| `docs/FORMAT.md`        | The definition: names, frontmatter, body, links, generated lists, validation, renames. |
| `BRAIN_SETUP.md`        | The prompt. It repeats the rules because it travels alone.            |
| `crates/brain-core/src` | The implementation that validates and edits the files.                |

If you change one, change all of them. No test compares the two documents with the code. The app also repeats
a few rules in its texts, such as the name hint in `src/App.tsx` and the setup steps in
`src/components/Setup.tsx`. The template for `BRAIN.md` exists twice: in `BRAIN_SETUP.md`, and as `STARTER` in
`crates/brain-core/src/store.rs` for a `BRAIN.md` that the app creates.

### Decisions worth knowing

- The folder name identifies a section. An `id` that differs is a mistake in the file.
- Links are stored only in the section they start from.
- `BRAIN_SETUP.md` requires `tech`, `paths` and the five headings of a section. The app treats `tech` and
  `paths` as optional and doesn't check headings, so that older brains stay valid.
- Unknown frontmatter keys are allowed, and the app keeps them.
- The app never repairs a generated list on its own. It shows a warning and a Repair button.
- `BRAIN_SETUP.md` tells users they can delete it afterwards. That is about their copy. In this repository it is
  part of the product.

## Key files

- `docs/FORMAT.md`: the definition of the format. Read it before you edit a brain by hand.
- `BRAIN_SETUP.md`: the prompt for agents, with its own copy of the format.

## Connections

- **Reading and validation**: checks files against these rules.
- **File changes**: writes files that follow these rules.

<!-- brain:docs:start -->
_No detail docs yet._
<!-- brain:docs:end -->
