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
- `app-ui` [App UI and editing](sections/app-ui/SECTION.md): How the React frontend holds its state, shows and edits files, handles unsaved changes and conflicts, and renders Markdown safely.
- `build-and-test` [Build, run and test](sections/build-and-test/SECTION.md): Required tools, the commands to develop, test and package the app, where build output goes, and what the tests cover.
- `desktop-shell` [Desktop shell](sections/desktop-shell/SECTION.md): The Tauri app around brain-core, covering its commands, the open project, the recent projects list and what the window is allowed to do.
- `diagram` [Diagram](sections/diagram/SECTION.md): How sections and links are drawn, arranged, connected and kept in view with React Flow, and when node positions are saved.
- `file-changes` [Changing brain files](sections/file-changes/SECTION.md): How brain-core creates, edits, renames and deletes brain files, stays inside the folder, detects conflicts and updates what depends on a change.
- `file-format` [File format](sections/file-format/SECTION.md): What a project_brain folder contains, which three places define its rules and must change together, and how agents generate and update one.
- `reading-and-validation` [Reading and validation](sections/reading-and-validation/SECTION.md): How brain-core reads a project_brain folder into one snapshot and reports problems as issues on the item they affect.
<!-- brain:index:end -->

## Changing these files

- `SECTION.md` and detail docs start with YAML frontmatter. Put values in double quotes.
- A section's `id` equals its folder name. `links` point to the ids of other sections.
- The lists between the `brain:` marker lines repeat titles and summaries from the frontmatter. When you
  add, rename or remove a file, or change a title or summary, update the matching list: sections in
  this file, detail docs in their `SECTION.md`. Keep the marker lines and the sort order.

`docs/FORMAT.md` has the complete rules.
