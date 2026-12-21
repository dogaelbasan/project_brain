# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- Opening a detail doc always starts at its top, no matter how far the section was scrolled.
- The setup screen no longer mentions a Home button, which is now a back arrow.
- This repository's own brain no longer calls the diagram the home screen. The home screen is the list of projects.

## [0.1.0] - 2026-12-21

### Added

- The `project_brain` file format, version 1, defined in `docs/FORMAT.md`: a `BRAIN.md`, one folder per section,
  optional detail docs, links between sections, and generated lists.
- `BRAIN_SETUP.md`, a prompt that a coding agent follows to create or update a `project_brain/` folder.
- A standard for the content of sections: `tech` and `paths` in the frontmatter, and five parts in the body.
- A desktop app that shows a `project_brain/` folder as a diagram of linked sections, with the technologies of
  each section as tags.
- Reading sections and detail docs in a side panel, with links between them.
- Editing files as text with a preview, or only their title, summary, technologies and paths in a form.
- Creating, renaming and deleting sections and detail docs. A new section starts with the
  five standard parts. Links to a renamed section follow it, and links to a deleted one are removed with it.
- Drawing, labelling and removing links in the diagram, and arranging sections by dragging them.
- Warnings for problems in the files, and a Repair button for generated lists.
- Protection against lost work: the app asks before it discards unsaved changes, also when the window is
  closed, and before it overwrites a file that has changed on disk.
- A home screen with all projects, the number of their sections, and a way to take a project off the list after
  confirming that no files are deleted.
- New project: for a folder without a brain, the app copies `BRAIN_SETUP.md` into it and shows what to tell a coding
  agent.
- Automatic layout: sections without saved positions are arranged in rows that suit the window, with as few
  crossing links as it can find, and links and labels keep clear of sections where possible.
- This repository's own `project_brain/` folder as an example.
- Installers for macOS (Apple Silicon and Intel), Windows and Linux, built by a release workflow. They are not
  signed; the README explains how to open them.
- An app icon, made from the project logo.
- `THIRD_PARTY_NOTICES.md` with the licenses of the npm packages and Rust crates in the app, included in the
  installers.

[Unreleased]: https://github.com/dogaelbasan/project_brain/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/dogaelbasan/project_brain/releases/tag/v0.1.0
