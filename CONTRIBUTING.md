# Contributing

Thank you for helping. This page explains how to set up the project, check a change and propose it. By taking
part, you agree to follow the [code of conduct](CODE_OF_CONDUCT.md).

Please report security problems privately, as described in [SECURITY.md](SECURITY.md).

## Before you start

- For a bug or an idea, open an issue with one of the forms. For anything larger than a small fix, do this
  before you write code, so that we can agree on the approach.
- Read [project_brain/BRAIN.md](project_brain/BRAIN.md). It explains how this repository works, in the format that
  the project itself defines.

Some things are left out on purpose: the app doesn't contain or call an AI model, has no accounts and no sync,
and reads and writes only inside the `project_brain/` folder of the open project. The only two exceptions
are its own list of projects, and `BRAIN_SETUP.md` in the root of a folder that the user has just chosen with
New project.

## Development setup

You need [Node.js](https://nodejs.org) 20.19 or later in the 20 line, 22.13 or later in the 22 line, or 24 or
later; [Rust](https://rustup.rs) stable, 1.94 or later; and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system.

```sh
npm install
npm run tauri dev
```

Changes in the Rust code rebuild and restart the running app, and unsaved edits in it are lost.

| Path                | Contents                                                                |
| ------------------- | ----------------------------------------------------------------------- |
| `crates/brain-core` | Parsing, validation and all changes to files. Does not depend on Tauri. |
| `src-tauri`         | The Tauri app: commands for the frontend, and the list of projects.     |
| `src`               | The React frontend.                                                     |
| `docs/FORMAT.md`    | The definition of the file format.                                      |
| `BRAIN_SETUP.md`    | The prompt for coding agents.                                           |

## Checks

Run these from the repository root before you open a pull request:

```sh
npm run format:check                                     # Prettier
npm run lint                                             # ESLint
npm run build                                            # type check and frontend build
cargo fmt --check                                        # rustfmt
cargo clippy --workspace --all-targets -- -D warnings    # Clippy
cargo test --workspace                                   # Rust tests
```

`npm run format` and `cargo fmt` fix the format.

There are no frontend tests, so try changes to the interface in the app and say in the pull request what you
tried. Changes to file logic need a test; most belong in `crates/brain-core/tests/store.rs`.

The same checks are in `.github/workflows/ci.yml`. The workflow is started by hand for now and doesn't run on
pull requests.

## Dependencies, notices and icons

`THIRD_PARTY_NOTICES.md` lists the licenses of all npm packages and Rust crates that are built into the app, and is
bundled with it. After adding, removing or updating a dependency, generate it again from the repository root:

```sh
cargo install --locked --features cli cargo-about   # once
npm run notices
```

The script asks Vite which packages end up in the frontend bundle, and cargo-about which crates are compiled
into the app for the targets in `about.toml`. If cargo-about stops because a crate has a license that isn't in
the `accepted` list of `about.toml`, check that license before you add it there.

The app icons in `src-tauri/icons` are generated from `docs/images/logo.svg`:

```sh
npx tauri icon docs/images/logo.svg
rm -r src-tauri/icons/android src-tauri/icons/ios   # the app has no mobile version
```

## Releases

Pushing a tag such as `v0.1.0` starts `.github/workflows/release.yml`. The tag must match the version in
`src-tauri/tauri.conf.json`. The workflow builds unsigned installers for macOS (Apple Silicon and Intel), Windows
and Linux and attaches them to a draft release, which a maintainer checks and publishes by hand.

## Keep these in step

- **The format** is written down three times: in `docs/FORMAT.md`, in `BRAIN_SETUP.md` and in `crates/brain-core`. A
  change to one is a change to all three.
- **`project_brain/`** describes this repository. If your change makes something in it wrong, update it in the
  same pull request. A test checks that the folder is valid, but not that it is true.
- **`CHANGELOG.md`** gets a line under "Unreleased" for every change that users notice.

## Commit messages

Messages follow [Conventional Commits](https://www.conventionalcommits.org):

```
type(scope): subject
```

- `type` is one of `feat`, `fix`, `docs`, `test`, `refactor`, `chore` or `build`.
- `scope` is optional and names the part that changes, such as `core`, `app`, `ui`, `diagram`, `format` or `setup`.
- The subject is imperative and lower case, has no period at the end and stays within about 72 characters.
- Add a body only if the reason for the change isn't obvious.

For example: `fix(core): quote section ids that yaml would not read as text`

Make one logical change per commit.

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Make your change, run the [checks](#checks) and commit.
3. Open a pull request against `main` and fill in the template. Name the operating system you tested on. Reports from
   Windows and Linux are especially welcome, because nobody has tried the app there yet.

By contributing, you agree that your work is published under the [MIT license](LICENSE).
