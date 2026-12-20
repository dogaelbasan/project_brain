# project_brain

project_brain turns a software project into a small, linked set of Markdown files that AI coding agents can
read piece by piece. This repository contains the file format, a setup prompt that tells a coding agent how
to write such files, and a desktop app that shows them as an editable diagram. The app runs locally and
contains no AI model.

The app is built with Tauri 2. All file logic is in a Rust library, `crates/brain-core`. `src-tauri` exposes
it to a React and TypeScript frontend in `src`. This folder is the brain of the repository itself.

## How to use this folder

1. Read this file first.
2. Pick the sections you need by their summary in the index below and open their `SECTION.md`.
3. Follow `links` in the frontmatter to related sections, and open detail docs only when you need them.

## Sections

<!-- brain:index:start -->
- `build-and-test` [Build and test](sections/build-and-test/SECTION.md): Required tools, the commands to develop, check and package the app, where build output goes, what the tests cover, the manual CI workflow and the release workflow.
- `diagram` [Diagram](sections/diagram/SECTION.md): How sections and links are drawn, arranged automatically, connected and kept in view with React Flow, and when node positions are saved.
- `file-changes` [File changes](sections/file-changes/SECTION.md): How brain-core creates, edits, renames and deletes brain files, stays inside the folder, detects conflicts and updates what depends on a change.
- `file-format` [File format](sections/file-format/SECTION.md): What a project_brain folder contains, which three places define its rules and must change together, and how agents generate and update one.
- `projects-and-app-window` [Projects and app window](sections/projects-and-app-window/SECTION.md): How the Tauri app keeps a list of projects, sets up new ones, offers brain-core to the frontend as commands, and limits what the window may do.
- `reading-and-validation` [Reading and validation](sections/reading-and-validation/SECTION.md): How brain-core reads a project_brain folder into one snapshot and reports problems as issues on the item they affect.
- `viewing-and-editing` [Viewing and editing](sections/viewing-and-editing/SECTION.md): How the React frontend holds its state, shows and edits files, protects unsaved changes, handles conflicts, and renders Markdown safely.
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

`docs/FORMAT.md` has the complete rules.
