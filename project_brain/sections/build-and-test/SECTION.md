---
id: "build-and-test"
title: "Build and test"
summary: "Required tools, the commands to develop, test and package the app, where build output goes, and what the tests cover."
tech:
  - "npm"
  - "Cargo"
  - "Vite"
  - "Tauri CLI"
paths:
  - "package.json"
  - "Cargo.toml"
  - "vite.config.ts"
  - "tsconfig.json"
  - "index.html"
  - "crates/brain-core/tests/"
links:
  - to: "projects-and-app-window"
    label: "packages"
---

## What it does

Covers everything between a fresh copy of the repository and a running app: installing, starting the app while
developing, running the checks, and building the app for your own computer. There are no installers to
download and there is no CI configuration. The app has been tested only on macOS with Apple Silicon.

## Tech

- **npm**: installs the frontend packages and runs the scripts in `package.json`.
- **Cargo**: builds and tests the Rust workspace, `crates/brain-core` and `src-tauri`.
- **Vite**: serves the frontend during development and bundles it for a release.
- **Tauri CLI** (`@tauri-apps/cli`): starts both sides together and packages the app.

## How it works

1. Install the tools listed in `README.md`, then run `npm install` in the repository root. `package.json` and the
   `Cargo.toml` files don't enforce a minimum version.
2. Run the commands you need, also from the root:

| Command                                  | What it does                                            |
| ---------------------------------------- | ------------------------------------------------------- |
| `npm run tauri dev`                      | Starts Vite and the app in development mode.            |
| `npm run tauri build`                    | Builds the frontend and packages the app for this OS.   |
| `npm run build`                          | Type-checks with `tsc` and builds the frontend.         |
| `cargo test --workspace`                 | Runs all Rust tests.                                    |
| `cargo clippy --workspace --all-targets` | Lints the Rust code.                                    |

3. In development, Tauri runs `npm run dev` and loads the page from port 1420. Vite is set to fail if that port is
   taken (`strictPort`), because Tauri expects exactly this one. Vite doesn't watch the Rust folders or
   `project_brain/`, so editing a brain doesn't reload the page.
4. For a release, Tauri runs `npm run build` and embeds the `dist` folder. The packaged app ends up in
   `target/release/bundle`.

`dist/`, `target/`, `node_modules/` and `src-tauri/gen/schemas/` are build output and not in Git. Cargo uses one
`target/` folder in the repository root for the whole workspace.

### Tests

- `crates/brain-core/tests/store.rs` runs the public API against temporary folders. It covers reading,
  validation, path safety, conflicts, and every kind of change. Most new behavior belongs here.
- `crates/brain-core/tests/own_brain.rs` loads this repository's own `project_brain/` and fails if it has any
  problem, so a mistake in these files breaks the tests.
- Unit tests sit next to the code, for example in `crates/brain-core/src/frontmatter.rs` and
  `src-tauri/src/recents.rs`.

There are no tests for the frontend or the Tauri commands.

## Key files

- `package.json`: frontend packages and scripts.
- `Cargo.toml`: the Rust workspace.
- `vite.config.ts`: the development server and its port.
- `src-tauri/tauri.conf.json`: connects both builds.
- `crates/brain-core/tests/store.rs`: the main test suite.

## Connections

- **Projects and app window**: is the Tauri app that these commands start and package.

<!-- brain:docs:start -->
_No detail docs yet._
<!-- brain:docs:end -->
