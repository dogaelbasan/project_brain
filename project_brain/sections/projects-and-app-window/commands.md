---
title: "Tauri commands"
summary: "Every command the frontend can call, what it does and returns, and the steps to add a new one."
---

The commands are functions in `src-tauri/src/commands.rs`. Except where noted, each returns a
`ProjectView`: the project's name, its path, a fresh snapshot, and for a project without a brain, the state of
its `BRAIN_SETUP.md`.

| Commands                                           | What they do                                    |
| -------------------------------------------------- | ----------------------------------------------- |
| `saved_projects`                                   | Returns the projects on the home screen, and whether their folders exist. |
| `count_sections`                                   | Returns the number of sections of a saved project, or `None` if it has no brain. |
| `remove_project`                                   | Takes a project off the list and returns nothing. |
| `new_project`                                      | Shows the folder picker, saves and opens the choice, and copies the setup prompt if needed. Returns `None` if cancelled. |
| `open_project`                                     | Opens a path, only if it is on the list.        |
| `replace_setup_file`                               | Replaces another file named `BRAIN_SETUP.md` in the folder that was just chosen. |
| `reload`                                           | Reads the open project again.                   |
| `read_file`                                        | Returns a `FileView`: full text, body, title, summary, tech and paths. |
| `preview_body`                                     | Returns the part of an unsaved text to preview. Needs no open project. |
| `save_file`, `update_fields`                       | Save a whole file, or only the frontmatter values in `Fields`. |
| `repair_index`, `repair_docs`                      | Repair a generated list.                        |
| `create_section`, `rename_section`, `delete_section` | Manage section folders. Renaming and deleting also update the links in other sections. |
| `create_doc`, `rename_doc`, `delete_doc`           | Manage detail docs.                             |
| `add_link`, `relabel_link`, `remove_link`          | Edit `links` in the section a link starts from. |
| `save_positions`                                   | Stores diagram positions.                       |

Files are passed as a `FileRef` (`brain`, `section` or `doc`, with ids) and never as a path.

Errors reach the frontend as `{ kind, message }`, serialized in `crates/brain-core/src/error.rs`. The
frontend acts on the kinds `conflict` and `notFound`; the others only show their message.

## Adding a command

1. Put the file logic in `crates/brain-core/src/store.rs`, with a test.
2. Add the function in `src-tauri/src/commands.rs`. Use `OpenProject::change` if it changes files,
   because that returns the new snapshot, and `OpenProject::with` if it only reads.
3. Register it in `generate_handler!` in `src-tauri/src/lib.rs`.
4. Add it to `api` in `src/api.ts`, which also holds hand-written copies of the Rust types. Nothing
   checks that the two sides match. The keys passed to `invoke` must match the argument
   names in Rust.
