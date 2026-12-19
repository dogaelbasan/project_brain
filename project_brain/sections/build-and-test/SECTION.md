---
id: "build-and-test"
title: "Build, run and test"
summary: "Required tools, the commands to develop, test and package the app, where build output goes, and what the tests cover."
links:
  - to: "desktop-shell"
    label: "packages"
---

The repository is an npm package for the frontend (`package.json`) and a Cargo workspace (`Cargo.toml`)
with two members, `crates/brain-core` and `src-tauri`. Run all commands from the repository root.

| Command                                  | What it does                                            |
| ---------------------------------------- | ------------------------------------------------------- |
| `npm install`                            | Installs the frontend packages and the Tauri CLI.       |
| `npm run tauri dev`                      | Starts Vite and the app in development mode.            |
| `npm run tauri build`                    | Builds the frontend and packages the app for this OS.   |
| `npm run build`                          | Type-checks with `tsc` and builds the frontend.         |
| `cargo test --workspace`                 | Runs all Rust tests.                                    |
| `cargo clippy --workspace --all-targets` | Lints the Rust code.                                    |

`README.md` lists the required Node.js and Rust versions and the Tauri prerequisites for each system.
`package.json` and the `Cargo.toml` files don't enforce a minimum version.

## How the parts connect

`src-tauri/tauri.conf.json` ties both builds together. In development, Tauri runs `npm run dev` and loads
the page from port 1420. Vite is set to fail if that port is taken (`strictPort` in `vite.config.ts`),
because Tauri expects exactly this one. For a release, Tauri runs `npm run build` and embeds the `dist`
folder.

Vite doesn't watch the Rust folders or `project_brain/`, so editing a brain doesn't reload the page.

## Generated files

`dist/`, `target/`, `node_modules/` and `src-tauri/gen/schemas/` are build output and not in Git. Cargo
uses one `target/` folder in the repository root for the whole workspace.

## Tests

- `crates/brain-core/tests/store.rs` runs the public API against temporary folders. It covers reading,
  validation, path safety, conflicts, and every kind of change. Most new behavior belongs here.
- `crates/brain-core/tests/own_brain.rs` loads this repository's own `project_brain/` and fails if it has
  any problem, so a mistake in these files breaks the tests.
- Unit tests sit next to the code in `crates/brain-core/src/blocks.rs`, `crates/brain-core/src/frontmatter.rs`,
  `crates/brain-core/src/layout.rs`, `crates/brain-core/src/names.rs` and `src-tauri/src/recents.rs`.

There are no tests for the frontend or the Tauri commands, and there is no CI configuration.

<!-- brain:docs:start -->
_No detail docs yet._
<!-- brain:docs:end -->
