---
id: "app-ui"
title: "App UI and editing"
summary: "How the React frontend holds its state, shows and edits files, handles unsaved changes and conflicts, and renders Markdown safely."
links:
  - to: "desktop-shell"
    label: "calls commands of"
  - to: "diagram"
    label: "shows"
  - to: "reading-and-validation"
    label: "shows warnings from"
---

The frontend is a single React view without a router or a state library. It starts in `src/main.tsx`, which
loads the React Flow styles and then the app's own from `src/styles.css`.

## State

`src/App.tsx` holds everything that is shared: the project, the open file and its edit mode, the current
dialog and an error banner. The project is always the last snapshot a command returned. The UI never
updates it by itself.

- `change` runs a command that modifies files and stores the project it returns. If the command fails, it
  reloads first, because part of the change may already be on disk, and then passes the error on.
- `guard` runs an action right away, or asks first if the open editor has unsaved changes. Everything
  that closes or replaces the editor has to go through it.
- `actions` is the object `src/components/Panel.tsx` uses to trigger changes. Most of them open a
  `FormDialog` (`src/components/FormDialog.tsx`), which stays open and shows the error if the action
  fails.

With no project open, `Start` in `src/components/Start.tsx` shows the recent projects. If the project has
no brain, `NoBrain` in the same file explains how to create one with an agent.

## Reading and editing

`Panel` shows `BRAIN.md`, a section or a detail doc: its actions, warnings, rendered body, docs and links.
Files are read again after every new snapshot. For items with invalid names it shows only the
summary, warnings and lists, without the body or any way to change them.

`src/components/Editor.tsx` edits either the whole file or only title and summary. It remembers the text
it started from and sends it along as `base`. If the file has changed on disk, the save fails with a
`conflict`, and the user chooses between loading the version on disk and overwriting it. Reload does not
touch an open editor.

## Rendering Markdown

`src/components/MarkdownView.tsx` renders with `react-markdown` and skips raw HTML, which also hides the
marker comments. Links between brain files open in the panel. Other links and images are shown as text
only, because following them would navigate the app window away.

There are no frontend tests.

<!-- brain:docs:start -->
_No detail docs yet._
<!-- brain:docs:end -->
