---
id: "viewing-and-editing"
title: "Viewing and editing"
summary: "How the React frontend holds its state, shows and edits files, protects unsaved changes, handles conflicts, and renders Markdown safely."
tech:
  - "React"
  - "TypeScript"
  - "react-markdown"
  - "Tauri API"
paths:
  - "src/App.tsx"
  - "src/main.tsx"
  - "src/api.ts"
  - "src/styles.css"
  - "src/components/Editor.tsx"
  - "src/components/FormDialog.tsx"
  - "src/components/Issues.tsx"
  - "src/components/MarkdownView.tsx"
  - "src/components/Panel.tsx"
  - "src/components/Home.tsx"
  - "src/components/Setup.tsx"
  - "src/components/Tags.tsx"
links:
  - to: "projects-and-app-window"
    label: "calls commands of"
  - to: "diagram"
    label: "shows"
  - to: "reading-and-validation"
    label: "shows warnings from"
---

## What it does

This is the app's interface apart from the diagram. It lets people pick a project, read each section and its
detail docs in a side panel, and change them in a form or as text. It warns about problems in the files, and
asks before it throws away anything that has not been saved.

## Tech

- **React**: the whole interface is one React view, without a router or a state library.
- **TypeScript**: all frontend code.
- **react-markdown**, with `remark-gfm` for tables: renders the Markdown files.
- **Tauri API** (`@tauri-apps/api`): calls the Rust commands and intercepts closing the window.

## How it works

1. `App` in `src/App.tsx` holds everything that is shared: the project, the open file and its edit mode, the
   current dialog and an error banner. With no project open, it shows `Home` with a card for each saved project.
   Removing a card asks first, and says that no files are deleted. For a project without a brain, `Setup` shows
   what to tell a coding agent, and looks for the brain again on request. With a project open, the toolbar has a
   back arrow to `Home`, the project name, and the buttons for `BRAIN.md`, New section and Reload.
2. Clicking a section opens `Panel`. It shows the technologies, paths, warnings, rendered body, docs and links
   of the section, and reads the file again after every new snapshot. Another file always opens at its top.
3. `Editor` edits either the whole file or only the values in its frontmatter (title and summary, and for
   sections also tech and paths). It sends the text it started from along as `base`.
4. Every change goes through `change`, which runs the command and stores the project it returns. The UI never
   updates the project by itself. If the command fails, `change` reloads first, because part of the change
   may already be on disk, and then passes the error on.
5. Most other actions open a `FormDialog`, which stays open and shows the error if the action fails.

### Unsaved changes and conflicts

`guard` runs an action right away, or asks first if the editor has unsaved changes. Everything that closes or
replaces the editor has to go through it: opening another file or project, and closing the window, which
`App` intercepts with `onCloseRequested`. Reload doesn't touch an open editor.

If a file has changed on disk since editing began, the save fails with a `conflict`, and the user chooses
between loading the version on disk and overwriting it.

### Limits

- Raw HTML in Markdown is skipped, which also hides the marker comments. Links between brain files open in
  the panel. Other links and images are shown as text only, because following them would navigate the app
  window away.
- For items with invalid names, the panel shows only frontmatter values, warnings and lists.
- There are no frontend tests.

## Key files

- `src/App.tsx`: state, dialogs, and the `change` and `guard` functions.
- `src/api.ts`: the commands the frontend calls, and hand-written copies of the Rust types.
- `src/components/Panel.tsx`: the side panel with everything about one file.
- `src/components/Editor.tsx`: the text editor and the form, including conflicts.
- `src/components/FormDialog.tsx`: the one dialog used for all forms and confirmations.
- `src/components/MarkdownView.tsx`: rendering and link handling.
- `src/components/Home.tsx` and `src/components/Setup.tsx`: the screens for no project and for a project without a brain.

## Connections

- **Projects and app window**: provides every command this section calls to open, read and change files.
- **Diagram**: is the home screen inside this interface. `App` passes it the snapshot and handles its actions.
- **Reading and validation**: produces the snapshot and the warnings shown here.

<!-- brain:docs:start -->
_No detail docs yet._
<!-- brain:docs:end -->
