# The project_brain format

This document defines the `project_brain/` folder, version 1. The Rust parser in
`crates/brain-core` implements exactly what is written here. `BRAIN_SETUP.md` carries its own
copy of these rules because it travels alone. If you change one of the three, change all of them.

The files on disk are the only source of truth.

## Folder layout

```
project_brain/
  BRAIN.md                  entry point for agents
  .layout.json              node positions, owned by the app; agents ignore it
  sections/
    <section-id>/
      SECTION.md            section overview
      <doc-name>.md         detail doc, zero or more
```

- `project_brain/` sits in the root of the project it describes.
- Every folder directly inside `sections/` is a section. Every `.md` file directly inside a section
  folder, other than `SECTION.md`, is a detail doc. Anything else, including nested folders, is
  ignored.
- Symbolic links inside `project_brain/` are not followed.

## Names

Section ids and doc names (the file name without `.md`) follow the same rules:

- kebab-case: lowercase ASCII letters and digits in groups joined by single hyphens
  (`^[a-z0-9]+(-[a-z0-9]+)*$`);
- 1 to 64 characters;
- not a Windows device name: `con`, `prn`, `aux`, `nul`, `com1` to `com9`, `lpt1` to `lpt9`.

`section` is also not allowed as a doc name, because `section.md` and `SECTION.md` are the same file
on case-insensitive file systems.

## Text files

Files are UTF-8. Both LF and CRLF line endings are valid, and the app keeps the ones a file uses. A
leading byte order mark is accepted and kept.

### Frontmatter

`SECTION.md` and every detail doc start with YAML frontmatter:

- The first line of the file is `---`. Trailing whitespace on this line and the closing one is ignored.
- The frontmatter ends at the next line that is `---`.
- Between them is one YAML mapping with no duplicate keys.
- Everything after the closing line is the body, in Markdown.

Unknown keys are allowed. The app keeps them, along with comments and key order.

Every value described below, including `id` and `to`, must be a YAML string. Values that YAML reads as
something else, such as `404`, `true` or `null`, need quotes.

`BRAIN.md` has no frontmatter.

## SECTION.md

| Key       | Required | Value                                                          |
| --------- | -------- | -------------------------------------------------------------- |
| `id`      | yes      | The section id. Equals the folder name.                        |
| `title`   | yes      | Non-empty string.                                              |
| `summary` | yes      | Non-empty string: one sentence.                                |
| `tech`    | no       | List of non-empty strings: short names of the technologies used here, like `PostgreSQL`. |
| `paths`   | no       | List of non-empty strings: the files and folders this section covers. |
| `links`   | no       | List of links to other sections.                               |

For the optional lists, missing and empty both mean none.

`paths` are relative to the project root, use forward slashes, and name a folder to cover everything in
it. The app shows them but doesn't check that they exist, because it never looks at the code of the
project.

The folder name is the identity of a section. If `id` differs from it, that is a problem to fix in
the file; links still resolve against the folder name.

The title names what this part of the product does, like "Payments", and not a folder.

### Body

The body has these parts, in this order, followed by the generated [docs block](#docs-block):

| Heading           | Content                                                                       |
| ----------------- | ----------------------------------------------------------------------------- |
| `## What it does` | Plain language, 2 to 4 sentences that a new developer can follow.             |
| `## Tech`         | Each technology, library or external service used here, and what it is used for. |
| `## How it works` | The main flow, step by step, and its pitfalls.                                |
| `## Key files`    | The most important files, with one line about the role of each.               |
| `## Connections`  | For each section linked in either direction: why this one depends on it, or is used by it. |

Anything deeper goes into detail docs. Together, the parts must tell an agent everything it needs to work
in this area. A part with nothing to list keeps its heading and says so.

This is a standard for the authors of a brain. A section created in the app starts with these headings,
but the app doesn't enforce them.

```markdown
---
id: auth
title: Authentication
summary: Signs users in and issues the session tokens every other section relies on.
tech:
  - Argon2
  - Redis
paths:
  - src/auth/
links:
  - to: database
    label: reads users
  - to: http-api
---

## What it does

Lets people sign in with an email address and a password, and keeps them signed in for two weeks. Every
other part of the shop asks this one who the current user is.

## Tech

- **Argon2** hashes passwords.
- **Redis** stores the active sessions.

## How it works

1. `login` looks up the user and checks the password hash.
2. `createSession` stores a session in Redis and returns its token as a cookie.
3. On later requests, `requireUser` turns the cookie back into a user, or answers with 401.

## Key files

- `src/auth/login.ts`: checks the password and starts a session.
- `src/auth/session.ts`: creates, reads and expires sessions.

## Connections

- **Database**: holds the users and their password hashes.
- **HTTP API**: serves the sign-in endpoints, and calls `requireUser` before every protected one.

<!-- brain:docs:start -->
- [Session lifecycle](session-lifecycle.md): How sessions are created, refreshed and expired.
<!-- brain:docs:end -->
```

### Links

Each entry in `links` has:

| Key     | Required | Value                                   |
| ------- | -------- | --------------------------------------- |
| `to`    | yes      | The id of another existing section.     |
| `label` | no       | Short text describing the relationship. |

- Links are directed and are stored only in the frontmatter of the section they start from. Never add
  a mirrored entry to the target.
- A section links to a given target at most once and never to itself.

## Detail docs

| Key       | Required | Value                           |
| --------- | -------- | ------------------------------- |
| `title`   | yes      | Non-empty string.               |
| `summary` | yes      | Non-empty string: one sentence. |

The body holds the details and references real file paths in the project, written relative to the
project root.

```markdown
---
title: Session lifecycle
summary: How sessions are created, refreshed and expired.
---

Sessions are created in `src/auth/session.ts` ...
```

## BRAIN.md

The entry point. It contains, in this order by convention:

1. a short overview of the project;
2. instructions for agents: read this file first, pick sections by their summary, follow links;
3. the generated [section index](#section-index);
4. short rules for agents that change these files.

## Generated blocks

Two lists are generated from frontmatter. Each sits between a pair of markers:

| Block         | File         | Start marker                 | End marker                 |
| ------------- | ------------ | ---------------------------- | -------------------------- |
| Section index | `BRAIN.md`   | `<!-- brain:index:start -->` | `<!-- brain:index:end -->` |
| Docs block    | `SECTION.md` | `<!-- brain:docs:start -->`  | `<!-- brain:docs:end -->`  |

A line counts as a marker when the marker is the only thing on it, ignoring surrounding whitespace.
This holds even inside a fenced code block, so never put a marker on a line of its own anywhere else
in the same file.

A file's markers are **valid** when it has exactly one start marker followed by exactly one end
marker. Both markers are required, even when the list is empty.

The lines between the markers belong to the generator and may be replaced at any time. Everything
outside them is never touched by it.

Both blocks are sorted by name, without `.md`, in byte order: `log`, `log-rotation`, `log2`, `logger`.

Values are written on one line: every run of whitespace, including line breaks, becomes a single
space. In titles, `\`, `[` and `]` are escaped with a backslash. If a title is missing, the id or doc
name takes its place. If a summary is missing, the line ends before the colon.

Folders and files whose names break the [naming rules](#names) are left out of both blocks, and so are
section folders without a `SECTION.md`.

Blank lines and trailing whitespace between the markers don't make a block out of date.

### Section index

One line per section, sorted by id:

```markdown
<!-- brain:index:start -->
- `auth` [Authentication](sections/auth/SECTION.md): Signs users in and issues the session tokens every other section relies on.
- `database` [Database](sections/database/SECTION.md): Stores users and orders in PostgreSQL.
<!-- brain:index:end -->
```

With no sections, the only line is `_No sections yet._`.

### Docs block

One line per detail doc in the section, sorted by doc name:

```markdown
<!-- brain:docs:start -->
- [Session lifecycle](session-lifecycle.md): How sessions are created, refreshed and expired.
<!-- brain:docs:end -->
```

With no detail docs, the only line is `_No detail docs yet._`.

### When the app regenerates a block

- The section index: when a section is created, renamed or deleted in the app, or its title or
  summary is edited there.
- A docs block: when a doc in that section is created, renamed or deleted in the app, or its title or
  summary is edited there.

This happens only if the markers are valid. If the file is missing, the markers are not valid, or the
block is out of date when the project is read, the app shows a warning and a **Repair** button. It
never repairs a block on its own. Repair does the following:

- `BRAIN.md` is missing: create it with a short starter text and the index.
- The markers are valid but the block is out of date: replace the lines between the markers.
- The markers are missing: append a new block at the end of the file.
- The markers are broken in another way: remove the marker lines, and only those, then append a new
  block at the end of the file. Old generated lines may stay behind as normal text, to be deleted by
  hand.

## .layout.json

Node positions for the app's diagram, keyed by section id:

```json
{
  "version": 1,
  "positions": {
    "auth": { "x": 120, "y": 40 }
  }
}
```

Agents neither read nor write this file. If no section has a position, the app arranges all of them to
suit the window. Otherwise it places only those without one, next to the sections they are linked to. The
positions are saved when the user moves a section. If the file can't be read as described here, the app shows a warning, lays everything out
automatically, and replaces the file the next time a node is moved.

## Validation

None of these stop the rest of the folder from loading. Each is reported on the item it affects.

| Item         | Problem                                                                        |
| ------------ | ------------------------------------------------------------------------------ |
| `BRAIN.md`   | missing or unreadable; index markers not valid; index out of date              |
| Section      | folder name breaks the naming rules; `SECTION.md` missing or unreadable        |
| Section      | frontmatter missing or malformed; `id`, `title` or `summary` missing or not a non-empty string; `id` differs from the folder name |
| Section      | `tech` or `paths` is not a list, or has an entry that is not a non-empty string |
| Section      | docs markers not valid; docs block out of date                                 |
| Link         | `links` is not a list; an entry has no `to`; `label` is not a string           |
| Link         | target does not exist; target is the section itself; target is linked twice    |
| Detail doc   | file name breaks the naming rules; file unreadable                             |
| Detail doc   | frontmatter missing or malformed; `title` or `summary` missing or not a non-empty string |
| `.layout.json` | not readable as described above                                              |

Files and folders whose names break the naming rules are listed with a warning, but the app can't
open or change them.

## Renaming and deleting

Renaming a section changes its folder name, its `id`, every `links` entry in other sections that
points to it, its key in `.layout.json`, and the section index. Renaming a detail doc changes its file
name and the docs block; its `title` stays as it is.

Text written by hand in Markdown bodies is not updated by a rename or a delete.

Deleting a section deletes its whole folder, every `links` entry in other sections that points to it,
its key in `.layout.json`, and its line in the section index. If one of those entries can't be removed,
for example because the folder name of the other section breaks the naming rules, nothing is deleted.
