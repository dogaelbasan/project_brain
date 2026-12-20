# Set up project_brain

You are a coding agent, and this file is your task. Create a `project_brain/` folder in the root of
this project: a small, linked set of Markdown files that explains the project to AI coding agents.
Later agents will read `BRAIN.md` first, then open only the files they need.

Work through the steps in order. This file contains the complete format, so you need nothing else.

- In the project, write only inside `project_brain/`. The one exception is the pointer in step 5.
- If `project_brain/` already exists, update it: correct what is wrong, add what is missing, and keep
  text that is still true. If its sections don't have the structure described here, move that text into it.
- Leave `project_brain/.layout.json` alone if it exists. It belongs to the project_brain app.

## Step 1: Explore the project

Read the code before you write anything. Find out:

- the folder structure, and what is source, generated or third-party;
- the entry points: what starts the program, and how it is built, run and tested;
- the configuration: files, environment variables, flags;
- the main modules and what each is responsible for;
- the data flow: what comes in, how it moves through the modules, where it is stored;
- the external services and libraries the project depends on.

READMEs and comments can be out of date. When they disagree with the code, the code is right.

## Step 2: Choose the sections

A section covers one responsibility, such as "authentication", "payments" or "build and release".

- Choose by responsibility. Don't mirror the folder tree: one section can cover several folders, and
  one folder can belong to several sections.
- Name each section after what the product does there, in words its users or developers would use:
  "Payments" or "Authentication", not "services", "utils" or "src/lib". Name work around the product after
  the task, like "Build and release". The id follows the title.
- Ask what someone would need to understand to make a change. Things that change together belong in
  the same section.
- Most projects need 4 to 12 sections. A very small project can have fewer.
- Cover how the project is built, run and tested somewhere.

Then decide the links. Section A links to section B if understanding or changing A requires knowing
about B: A calls it, reads its data, or is configured by it. Skip links that are merely true but
wouldn't help anyone. Link both ways only if each side really needs the other. Give each link a short
label, such as "reads users" or "sends events to".

## Step 3: Write the files

Follow the [format](#format) exactly. Write the detail docs first, then each `SECTION.md`, then
`BRAIN.md`, because each level summarizes the one below it.

Opening one `SECTION.md` must tell an agent everything it needs to start working in that area, and give
a new developer the same picture without digging through files. So every `SECTION.md` has `tech` and `paths`
in its frontmatter and these parts in its body, with exactly these headings, in this order:

1. `## What it does`: 2 to 4 sentences in plain language that a new developer can follow. Say what it is
   good for, not how it is built.
2. `## Tech`: each technology, library or external service used here, and what it is used for.
3. `## How it works`: the main flow, step by step, from what triggers it to what comes out. Pitfalls go at
   the end of this part.
4. `## Key files`: the paths that matter most, with one line about the role of each.
5. `## Connections`: one line for each section that this one links to or that links to this one, saying
   why this section depends on it or is used by it.

Keep the heading of a part that has nothing to list, and say so in one sentence.

Anything deeper goes into detail docs: a data model, a protocol, a tricky algorithm, a list of endpoints.
A section that fits in its `SECTION.md` needs no detail docs.

Rules for the content:

- **Verified only.** Write what you have seen in the code. Leave out guesses. If you conclude something
  important from the code without seeing it stated, say so. If something important is unclear, or only a
  README claims it, say that too.
- **Real paths.** Reference the files you describe, relative to the project root, like
  `src/auth/session.ts`. Check that each one exists. If you mention a file that isn't there, because a
  build or the running program creates it or because this copy of the project leaves it out, say so.
  Name functions and types instead of line numbers, which go out of date quickly.
- **No secrets.** Never copy passwords, keys, tokens, connection strings or personal data, even from
  example files. Name the variable (`DATABASE_URL`) and never its value.
- **Small files.** Each file must make sense when read on its own, and should stay under about 150
  lines. Split a file that grows past that.
- **Useful summaries.** An agent decides from the summary alone whether to open a file. Say what the
  file covers in specific terms, in one sentence of at most about 200 characters.
  - Bad: `Information about authentication.`
  - Good: `How users sign in, how sessions are stored and expire, and where permissions are checked.`
- **Explain, don't repeat.** Describe responsibilities, flows, decisions and pitfalls. Don't paste
  code that the reader can open.

## Step 4: Check your work

Check every point against the files on disk, and fix what fails:

- [ ] Every folder in `project_brain/sections/` has a `SECTION.md`.
- [ ] Every section id and doc name follows the naming rules.
- [ ] The `id` in every `SECTION.md` equals its folder name.
- [ ] Every `SECTION.md` and detail doc has valid YAML frontmatter with all required fields, and none of
      them is empty.
- [ ] Every section is named after what the product does, not after a folder.
- [ ] Every `SECTION.md` has `tech` and `paths`, and the five headings in the right order above the docs
      block. Every entry in `tech` is explained under `## Tech`.
- [ ] `## Connections` covers every link from and to the section, and nothing else.
- [ ] Every entry in `paths` exists.
- [ ] Every `to` in `links` is the id of another existing section. No section links to itself or
      twice to the same target.
- [ ] The index in `BRAIN.md` has exactly one line per section, sorted by id, with the same titles and
      summaries as the `SECTION.md` files.
- [ ] The docs block in every `SECTION.md` has exactly one line per detail doc, sorted by doc name, with
      the same titles and summaries as the docs.
- [ ] Every marker pair is present exactly once, also around empty lists.
- [ ] Every project path you mention exists, or the text says why it doesn't. A script can list the
      candidates, but judge them yourself: not everything with a slash is a path.
- [ ] There are no secrets or personal data in any file.

If you can run scripts, check the mechanical points with a throwaway script instead of by eye. Keep it in
a temporary folder outside the project.

## Step 5: Point agents to it

Add this to the agent instructions file in the project root:

```markdown
## Project brain

`project_brain/BRAIN.md` describes how this project works. Read it before exploring the code, and
open only the sections you need. When you change something it describes, update it in the same change.
```

- If `AGENTS.md` exists, add it there. Otherwise, if `CLAUDE.md` exists, add it there. If neither
  exists, create `AGENTS.md` with only this text.
- If the file already mentions `project_brain/BRAIN.md`, change nothing.
- Keep the rest of the file as it is, even where it contradicts the code. Report such places to the user.

Finally, report which sections you created and anything you could not verify. Mention that the user can
delete their copy of `BRAIN_SETUP.md`, because the project no longer needs it.

## Format

### Folder layout

```
project_brain/
  BRAIN.md                  entry point for agents
  .layout.json              created by the app; never read or write it
  sections/
    <section-id>/
      SECTION.md            section overview
      <doc-name>.md         detail doc, zero or more
```

Put nothing else in these folders. The app treats every other `.md` file in a section folder as a detail
doc.

### Names

Section ids and doc names (the file name without `.md`):

- kebab-case: lowercase ASCII letters and digits in groups joined by single hyphens, like `http-api`;
- at most 64 characters;
- not a Windows device name: `con`, `prn`, `aux`, `nul`, `com1` to `com9`, `lpt1` to `lpt9`.

A detail doc can't be named `section.md`.

### Frontmatter

All files are UTF-8. `SECTION.md` and detail docs start with YAML frontmatter: `---` on the very first
line, one `key: value` mapping, and a closing `---` line. `BRAIN.md` has no frontmatter.

Put every value in double quotes: `title: "Sign-in: passwords"`. Without quotes, YAML misreads many
ordinary values, such as text with a colon, or `404`, `true` and `null`. Inside the quotes, write `\"` for
a quote and `\\` for a backslash.

### SECTION.md

| Key       | Required | Value                                                         |
| --------- | -------- | ------------------------------------------------------------- |
| `id`      | yes      | The section id. Equals the folder name.                       |
| `title`   | yes      | Short human-readable name.                                    |
| `summary` | yes      | One sentence.                                                 |
| `tech`    | yes      | List of the technologies, libraries and external services used here. |
| `paths`   | yes      | List of the files and folders this section covers.            |
| `links`   | no       | List of links to other sections. Leave it out if there are none. |

`tech` holds short names like `Stripe` or `PostgreSQL`, without versions or explanations. List what someone
has to know to work here, including the main language or framework, and not every small dependency. The
app shows these names as tags, the first ones most prominently, so put the most important first.

`paths` are relative to the project root, with forward slashes and without wildcards. Name a folder
(`src/auth/`) if the section covers all of it, and single files otherwise. Paths of different sections
may overlap.

Each entry in `links` has `to` (required, the id of another section) and `label` (optional, short
text). Links have a direction and are stored only in the section they start from. Don't add a second link
to the target just to mirror the first.

The body has the five parts from step 3, followed by the docs block: one line per detail doc between
two markers. The text may link to other brain files with relative paths, but prefer `links`: when a
section or doc is renamed in the app, only `links` and the generated lists are updated.

```markdown
---
id: "auth"
title: "Authentication"
summary: "How users sign in, how sessions are stored and expire, and where permissions are checked."
tech:
  - "TypeScript"
  - "Argon2"
  - "Redis"
paths:
  - "src/auth/"
  - "src/middleware/require-user.ts"
links:
  - to: "database"
    label: "reads users"
  - to: "http-api"
---

## What it does

Lets people sign in with an email address and a password, and keeps them signed in for two weeks. Every
other part of the shop asks this one who the current user is.

## Tech

- **TypeScript**: all code in this section.
- **Argon2**: hashes passwords.
- **Redis**: stores the active sessions.

## How it works

1. `login` looks up the user by email address and checks the password hash.
2. `createSession` stores a session in Redis and returns its token as a cookie.
3. On later requests, `requireUser` turns the cookie back into a user, or answers with 401.

## Key files

- `src/auth/login.ts`: checks the password and starts a session.
- `src/auth/session.ts`: creates, reads and expires sessions.
- `src/middleware/require-user.ts`: protects the endpoints that need a signed-in user.

## Connections

- **Database**: holds the users and their password hashes.
- **HTTP API**: serves the sign-in endpoints, and calls `requireUser` before every protected one.

<!-- brain:docs:start -->
- [Password hashing](password-hashing.md): Which algorithm is used and how old hashes are upgraded.
- [Session lifecycle](session-lifecycle.md): How sessions are created, refreshed and expired.
<!-- brain:docs:end -->
```

### Detail docs

Frontmatter with `title` and `summary`, both required and with the same meaning as above. The body
holds the details.

```markdown
---
title: "Session lifecycle"
summary: "How sessions are created, refreshed and expired."
---

`createSession` in `src/auth/session.ts` stores ...
```

### BRAIN.md

Replace the parts in angle brackets and the example entries. Copy the rest as it is.

```markdown
# <Project name>

<What the project is, who uses it and what it is built with, in one or two short paragraphs.>

## How to use this folder

1. Read this file first.
2. Pick the sections you need by their summary in the index below and open their `SECTION.md`.
3. Follow `links` in the frontmatter to related sections, and open detail docs only when you need them.

## Sections

<!-- brain:index:start -->
- `auth` [Authentication](sections/auth/SECTION.md): How users sign in, how sessions are stored and expire, and where permissions are checked.
- `database` [Database](sections/database/SECTION.md): Stores users and orders in PostgreSQL.
<!-- brain:index:end -->

## Changing these files

- `SECTION.md` and detail docs start with YAML frontmatter. Put values in double quotes.
- A section's `id` equals its folder name. `links` point to the ids of other sections.
- In a `SECTION.md`, `tech` names the technologies used and `paths` the code it covers. The body has the
  parts What it does, Tech, How it works, Key files and Connections, in this order. Keep all of them
  up to date, and put anything deeper into a detail doc.
- The lists between the `brain:` marker lines repeat titles and summaries from the frontmatter. When you
  add, rename or remove a file, or change a title or summary, update the matching list: sections in
  this file, detail docs in their `SECTION.md`. Keep the marker lines and the sort order.
```

### The generated lists

The project_brain app generates the lines between the markers from the frontmatter. It updates them only
after a change made in the app. If it finds a list that is out of date, or markers that are missing or
broken, it shows a warning with a **Repair** button and changes nothing by itself. So write the lists
exactly as the app does:

- Index line: `` - `<id>` [<title>](sections/<id>/SECTION.md): <summary> ``, sorted by id.
- Docs line: `- [<title>](<doc-name>.md): <summary>`, sorted by doc name.
- Sort by the name alone, without `.md`, in plain character order: hyphen, then digits, then letters. So
  `log`, `log-rotation`, `log2`, `logger`.
- Title and summary are the text from the frontmatter, without its quotes and escapes, on one line and
  with single spaces. Only in the title, write `\`, `[` and `]` with a backslash in front.
- With nothing to list, the only line between the markers is `_No sections yet._` in `BRAIN.md` or
  `_No detail docs yet._` in `SECTION.md`. The markers stay.
- Each marker is alone on its line. Never put a marker on a line of its own anywhere else in the same
  file, not even in a code block.
- Write nothing else between the markers. The text outside them is yours.
