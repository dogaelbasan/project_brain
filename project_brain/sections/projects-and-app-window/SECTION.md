---
id: "projects-and-app-window"
title: "Projects and app window"
summary: "How the Tauri app keeps a list of projects, sets up new ones, offers brain-core to the frontend as commands, and limits what the window may do."
tech:
  - "Tauri"
  - "Rust"
paths:
  - "src-tauri/src/"
  - "src-tauri/tauri.conf.json"
  - "src-tauri/capabilities/default.json"
  - "crates/brain-core/src/setup.rs"
links:
  - to: "file-changes"
    label: "changes files through"
  - to: "reading-and-validation"
    label: "returns snapshots from"
---

## What it does

This is the desktop app around the interface: it opens the window, keeps the list of projects on the home
screen, and prepares a new project so that a coding agent can create its brain. It also carries every request from the interface to the code that reads and
changes files, and makes sure that the interface can't reach anything else on the computer.

## Tech

- **Tauri**: provides the window, the menu bar, the bridge between the web frontend and Rust, and packaging.
  Its dialog plugin (`tauri-plugin-dialog`) shows the folder picker.
- **Rust**: all code in this section.

## How it works

1. `main` calls `run` in `src-tauri/src/lib.rs`, which registers the dialog plugin, the state and the commands.
2. `new_project` shows the folder picker, or `open_project` takes a path from the saved list. The project
   only replaces the open one after it has been read successfully.
3. `OpenProject` holds the path of the open project behind a lock, so the frontend doesn't send a path with
   each command. The lock is held while a command works on the project, so two changes never run at the same
   time.
4. A command passes its arguments to `brain-core` and contains no file logic for brains itself. Commands that
   change something return the whole project again, so the frontend always shows what is on disk.

### The list of projects

`src-tauri/src/projects.rs` keeps the paths in `recent-projects.json` in the app's config folder, which Tauri derives
from the `identifier` in `src-tauri/tauri.conf.json`. The project opened last comes first. Removing one only changes
this file. A damaged list counts as empty. `saved_projects` marks folders that no longer exist. `count_sections` is
called for each card separately, because macOS may first ask the user for access to a folder.

### New projects

If the chosen folder has no brain, `new_project` copies `BRAIN_SETUP.md` into its root. The text is built into the app
from the file in this repository (`crates/brain-core/src/setup.rs`). If another file has that name, nothing happens
until the user agrees and the frontend calls `replace_setup_file`.

### What the app writes outside a `project_brain` folder

Only these two files: the list of projects, and `BRAIN_SETUP.md`. For the second one, strict rules apply:

- The frontend never passes a path for it. `OpenProject` remembers whether the folder was just chosen in the picker
  (`picked`), and `replace_setup_file` works only then. Opening a project from the list never writes anything.
- `write_setup_file` refuses projects that have a brain, and symbolic links or folders with that name.

### Closing

The frontend listens for close requests, so Tauri leaves it to the frontend to destroy the window. On macOS,
the default Quit menu item would end the app without a close request. `src-tauri/src/menu.rs` replaces it with
one that closes the window. Quitting from the Dock or by logging out still skips the question.

### What the window may do

- A folder gets on the list only through the folder picker, which is opened from Rust. `open_project` and
  `count_sections` refuse any path that isn't on the list, so the frontend can't open arbitrary folders.
- `src-tauri/capabilities/default.json` grants only what the close confirmation needs: listening to events,
  stopping to listen, and destroying the window. The app's own commands need no permission. The frontend has
  no direct access to files or dialogs.
- The content security policy in `src-tauri/tauri.conf.json` allows the app's own files and calls to Tauri,
  and no other network access.

## Key files

- `src-tauri/src/lib.rs`: starts the app and registers the commands.
- `src-tauri/src/commands.rs`: the commands and the open project.
- `src-tauri/src/projects.rs`: the list of projects.
- `crates/brain-core/src/setup.rs`: copies the setup prompt into a new project.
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
