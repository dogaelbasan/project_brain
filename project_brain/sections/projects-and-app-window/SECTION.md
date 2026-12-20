---
id: "projects-and-app-window"
title: "Projects and app window"
summary: "How the Tauri app opens projects, remembers recent ones, offers brain-core to the frontend as commands, and limits what the window may do."
tech:
  - "Tauri"
  - "Rust"
paths:
  - "src-tauri/src/"
  - "src-tauri/tauri.conf.json"
  - "src-tauri/capabilities/default.json"
links:
  - to: "file-changes"
    label: "changes files through"
  - to: "reading-and-validation"
    label: "returns snapshots from"
---

## What it does

This is the desktop app around the interface: it opens the window, lets the user choose a project folder and
remembers the recent ones. It also carries every request from the interface to the code that reads and
changes files, and makes sure that the interface can't reach anything else on the computer.

## Tech

- **Tauri**: provides the window, the menu bar, the bridge between the web frontend and Rust, and packaging.
  Its dialog plugin (`tauri-plugin-dialog`) shows the folder picker.
- **Rust**: all code in this section.

## How it works

1. `main` calls `run` in `src-tauri/src/lib.rs`, which registers the dialog plugin, the state and the commands.
2. `pick_project` shows the folder picker, or `open_recent` takes a path from the recent list. The project
   only replaces the open one after it has been read successfully.
3. `OpenProject` holds the path of the open project behind a lock, so the frontend doesn't send a path with
   each command. The lock is held while a command works on the project, so two changes never run at the same
   time.
4. A command passes its arguments to `brain-core` and contains no file logic for brains itself. Commands that
   change something return the whole project again, so the frontend always shows what is on disk.

### Recent projects

`src-tauri/src/recents.rs` keeps up to 10 paths in `recent-projects.json` in the app's config folder, which
Tauri derives from the `identifier` in `src-tauri/tauri.conf.json`. This is the only file the app's own code
writes outside a `project_brain` folder. A damaged list counts as empty.

### Closing

The frontend listens for close requests, so Tauri leaves it to the frontend to destroy the window. On macOS,
the default Quit menu item would end the app without a close request. `src-tauri/src/menu.rs` replaces it with
one that closes the window. Quitting from the Dock or by logging out still skips the question.

### What the window may do

- A folder gets on the recent list only through the folder picker, which is opened from Rust. `open_recent`
  refuses any path that isn't on the list, so the frontend can't open arbitrary folders.
- `src-tauri/capabilities/default.json` grants Tauri's core defaults and destroying the window. The frontend
  has no direct access to files or dialogs.
- The content security policy in `src-tauri/tauri.conf.json` allows the app's own files and calls to Tauri,
  and no other network access.

## Key files

- `src-tauri/src/lib.rs`: starts the app and registers the commands.
- `src-tauri/src/commands.rs`: the commands and the open project.
- `src-tauri/src/recents.rs`: the list of recent projects.
- `src-tauri/src/menu.rs`: the Quit item on macOS.
- `src-tauri/tauri.conf.json`: window size and theme, security policy, bundle and icons.
- `src-tauri/capabilities/default.json`: what the window may call.

## Connections

- **File changes**: does the work behind every command that edits something.
- **Reading and validation**: builds the snapshot that most commands return.
- **Viewing and editing**: is the only caller of the commands.
- **Build and test**: builds and packages this app.

<!-- brain:docs:start -->
- [Tauri commands](commands.md): Every command the frontend can call, what it does and returns, and the steps to add a new one.
<!-- brain:docs:end -->
