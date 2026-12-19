---
id: "desktop-shell"
title: "Desktop shell"
summary: "The Tauri app around brain-core, covering its commands, the open project, the recent projects list and what the window is allowed to do."
links:
  - to: "file-changes"
    label: "changes files through"
  - to: "reading-and-validation"
    label: "returns snapshots from"
---

`src-tauri` is a thin layer between the frontend and `crates/brain-core`. `src-tauri/src/main.rs` calls
`run` in `src-tauri/src/lib.rs`, which registers the dialog plugin, the state and the commands.

## Commands and the open project

The commands in `src-tauri/src/commands.rs` contain no file logic for brains. Commands that change
something return the whole project again, so the frontend always shows what is on disk.

`OpenProject` holds the path of the open project behind a lock. The lock is held while a command works
on the project, so two changes never run at the same time. The frontend doesn't send a project path with
each command. Opening a project only replaces the open one after it has been read successfully.

## Recent projects

`src-tauri/src/recents.rs` keeps up to 10 paths in `recent-projects.json` in the app's config folder,
which Tauri derives from the `identifier` in `src-tauri/tauri.conf.json`. This is the only file the app's
own code writes outside a `project_brain` folder. A damaged list counts as empty.

## What the window may do

- A folder gets on the recent list only through the folder dialog, which is opened from Rust.
  `open_recent` refuses any path that isn't on the list, so the frontend can't open arbitrary folders.
- `src-tauri/capabilities/default.json` grants only Tauri's core defaults. The frontend has no direct
  access to files or dialogs.
- The content security policy in `src-tauri/tauri.conf.json` allows the app's own files and calls to
  Tauri, and no other network access.

Window size and theme, the bundle and its icons are also set in `src-tauri/tauri.conf.json`.

<!-- brain:docs:start -->
- [Tauri commands](commands.md): Every command the frontend can call, what it does and returns, and the steps to add a new one.
<!-- brain:docs:end -->
