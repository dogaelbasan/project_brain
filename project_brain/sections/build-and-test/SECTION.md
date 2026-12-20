---
id: "build-and-test"
title: "Build and test"
summary: "Required tools, the commands to develop, check and package the app, where build output goes, what the tests cover, the CI workflow and the release workflow."
tech:
  - "npm"
  - "Cargo"
  - "Vite"
  - "Tauri CLI"
  - "ESLint"
  - "Prettier"
  - "GitHub Actions"
  - "cargo-about"
paths:
  - "package.json"
  - "Cargo.toml"
  - "vite.config.ts"
  - "tsconfig.json"
  - "tsconfig.node.json"
  - "eslint.config.js"
  - ".prettierrc.json"
  - ".github/workflows/ci.yml"
  - ".github/workflows/release.yml"
  - "about.toml"
  - "scripts/notices.mjs"
  - "scripts/icons.mjs"
  - "THIRD_PARTY_NOTICES.md"
  - "src-tauri/icons/"
  - "docs/images/logo.svg"
  - "index.html"
  - "crates/brain-core/tests/"
links:
  - to: "projects-and-app-window"
    label: "packages"
---

## What it does

Covers everything between a fresh copy of the repository and a running app: installing, starting the app while
developing, running the checks, building the app for your own computer, and building the installers for a
release. The app has been tested by hand only on macOS with Apple Silicon.

## Tech

- **npm**: installs the frontend packages and runs the scripts in `package.json`.
- **Cargo**: builds and tests the Rust workspace, `crates/brain-core` and `src-tauri`.
- **Vite**: serves the frontend during development and bundles it for a release.
- **Tauri CLI** (`@tauri-apps/cli`): starts both sides together and packages the app.
- **ESLint** and **Prettier**: lint and format the frontend. Clippy and rustfmt do this for Rust.
- **GitHub Actions**: runs all checks on macOS, Windows and Linux for every push and pull request, and builds
  the installers for a release.
- **cargo-about**: lists the licenses of the Rust crates for the notices file.

## How it works

1. Install the tools listed in `README.md`, then run `npm install` in the repository root. `package.json` and the
   `Cargo.toml` files don't enforce a minimum version.
2. Run the commands you need, also from the root:

| Command                                  | What it does                                            |
| ---------------------------------------- | ------------------------------------------------------- |
| `npm run tauri dev`                      | Starts Vite and the app in development mode.            |
| `npm run tauri build`                    | Builds the frontend and packages the app for this OS.   |
| `npm run build`                          | Type-checks with `tsc` and builds the frontend.         |
| `npm run lint`, `npm run format:check`   | Check the frontend with ESLint and Prettier.            |
| `cargo test --workspace`                 | Runs all Rust tests.                                    |
| `cargo clippy --workspace --all-targets` | Lints the Rust code.                                    |
| `cargo fmt --check`                      | Checks the format of the Rust code.                     |
| `npm run notices`                        | Writes `THIRD_PARTY_NOTICES.md`. Needs cargo-about.     |
| `npm run icons`                          | Writes the app icons into `src-tauri/icons`.            |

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
- `crates/brain-core/tests/setup.rs` checks the rules for copying the setup prompt into a project.
- Unit tests sit next to the code, for example in `crates/brain-core/src/frontmatter.rs` and
  `src-tauri/src/projects.rs`.

There are no tests for the frontend or the Tauri commands.

### CI

`.github/workflows/ci.yml` runs the same checks on three systems for every push to `main` and every pull
request, and can also be started by hand. Prettier skips Markdown, which is wrapped by hand, and `.gitattributes`
keeps line endings the same on Windows, where the format check would fail otherwise.

### Release

`.github/workflows/release.yml` starts when a tag such as `v0.1.0` is pushed. One job checks that the tag matches
the version in `src-tauri/tauri.conf.json` and creates a draft release. Then `tauri-action` builds the app for
macOS on Apple Silicon and Intel, Windows and Linux, and attaches the installers to that draft. Someone checks the
draft and publishes it by hand. Nothing is signed with a certificate, so no secrets are needed. macOS builds get an
ad-hoc signature (`signingIdentity: "-"`), without which Macs with Apple Silicon call a downloaded app damaged.

Both workflows pin their actions to commit hashes, with the version in a comment.

### Notices and icons

- `THIRD_PARTY_NOTICES.md` lists the license of every npm package and Rust crate that is built into the app, and is
  bundled with it as a resource. `scripts/notices.mjs` writes it: Vite reports the packages in the frontend
  bundle, and cargo-about the crates for the four release targets in `about.toml`, without build and dev
  dependencies. Run `npm run notices` after changing dependencies.
- The icons in `src-tauri/icons` are generated from `docs/images/logo.svg` by `scripts/icons.mjs`, which runs
  `tauri icon` and deletes the mobile icons, because the app has no mobile version. For `icon.icns` it places the
  logo at 824 by 824 pixels in the middle of 1024 by 1024, like the icon body in Apple's template, so that it has
  the same margin as other macOS icons.

## Key files

- `package.json`: frontend packages and scripts.
- `Cargo.toml`: the Rust workspace.
- `vite.config.ts`: the development server and its port.
- `src-tauri/tauri.conf.json`: connects both builds.
- `eslint.config.js` and `.prettierrc.json`: rules for the frontend code.
- `.github/workflows/ci.yml`: the checks that run on all three systems.
- `.github/workflows/release.yml`: builds the installers into a draft release.
- `scripts/notices.mjs` and `about.toml`: generate `THIRD_PARTY_NOTICES.md`.
- `docs/images/logo.svg` and `scripts/icons.mjs`: the source of the app icons and the script that writes them.
- `CONTRIBUTING.md`: the same checks for people, and the rules for commits.
- `crates/brain-core/tests/store.rs`: the main test suite.

## Connections

- **Projects and app window**: is the Tauri app that these commands start and package.

<!-- brain:docs:start -->
_No detail docs yet._
<!-- brain:docs:end -->
