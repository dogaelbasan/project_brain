# project_brain

project_brain turns a software project into a small, linked set of Markdown files that AI coding
agents can read piece by piece, or in full to understand the whole project. It has two parts:

- **A file format.** A `project_brain/` folder inside your own project, with an entry file, one folder
  per section and links between sections. See [docs/FORMAT.md](docs/FORMAT.md).
- **A desktop app.** It shows that folder as a diagram of linked sections and lets you read and edit
  it. Everything stays on your computer.

The app does not contain or call any AI model. Your own coding agent writes the content, following
[BRAIN_SETUP.md](BRAIN_SETUP.md).

## Create a brain for your project

1. Copy [BRAIN_SETUP.md](BRAIN_SETUP.md) into the root folder of your project.
2. Tell your agent (Claude Code, Cursor, Codex or another one): "Read BRAIN_SETUP.md and follow it."
3. Review what it wrote, in the app or in any editor, and commit the `project_brain/` folder.

The agent also adds a pointer to your `AGENTS.md` or `CLAUDE.md`, so that later sessions find the
brain. You can delete `BRAIN_SETUP.md` from your project afterwards.

This repository has its own [project_brain](project_brain/BRAIN.md) folder as an example.

## Run the app

> **Tested only on macOS (Apple Silicon).** Version 1 has been run and tested on that platform and no
> other. Tauri also supports Windows and Linux, so the app may work there, but nobody has tried it.

There are no installers yet, so you build the app from source. You need:

- [Node.js](https://nodejs.org) 20.19 or later in the 20 line, or 22.12 or later;
- [Rust](https://rustup.rs), stable, 1.94 or later;
- the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system.

```sh
npm install
npm run tauri dev      # run in development mode
npm run tauri build    # build the app for your operating system, into target/release/bundle
```

## Use the app

Open the root folder of a project, the one that contains `project_brain/`.

- **Diagram:** each section shows its summary and the technologies it uses. Drag sections to arrange
  them. Positions are saved in `project_brain/.layout.json`.
- **Read:** click a section to see its technologies, code paths, overview, detail docs and links.
- **Link:** drag from the circle on the right edge of a section to another section. Click a line to
  change its label or remove it.
- **Edit:** change the title, summary, technologies and paths, or the whole file with a preview. If the
  file changed on disk in the meantime, the app asks before it overwrites anything.
- **Reload:** reads the folder again after an agent has changed it.

Problems in the files, such as broken links or invalid frontmatter, appear as warnings on the item
they affect. The lists of sections and docs are generated: if one is out of date or has lost its
markers, the app shows a warning with a **Repair** button.

## Develop

| Path                | Contents                                                             |
| ------------------- | -------------------------------------------------------------------- |
| `crates/brain-core` | Parsing, validation and all changes to files. Does not depend on Tauri. |
| `src-tauri`         | The Tauri app: commands for the frontend, and the recent projects list. |
| `src`               | The React frontend.                                                  |

```sh
cargo test --workspace                        # all Rust tests
cargo clippy --workspace --all-targets
npm run build                                 # type-check and build the frontend
```

The app reads and writes only inside the `project_brain/` folder of the open project. The one
exception is its list of recent projects, which is stored in the app's own config folder.
