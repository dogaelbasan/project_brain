<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/logo-white.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/images/logo.svg">
    <img src="docs/images/logo.svg" alt="The project_brain logo: four brains on a grid of lines" width="120" height="120">
  </picture>
</p>

# project_brain

Explains a codebase to AI coding agents as linked Markdown files, and shows them as an editable diagram.

[![CI](https://github.com/dogaelbasan/project_brain/actions/workflows/ci.yml/badge.svg)](https://github.com/dogaelbasan/project_brain/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

![The app showing this repository's own brain: seven sections with their summaries and technologies, connected by labelled links](docs/images/diagram.png)

## From overview to detail

- **The diagram is the overview.** It shows which parts a project has and how they depend on each other.
- **Each section is a full description.** Click one to read what it does, which technologies it uses and what for,
  how it works step by step, which files matter, and why it connects to other sections.
- **Detail docs go deeper.** A section can have several, each about one topic.

Take [File changes](project_brain/sections/file-changes/SECTION.md) in this repository's own brain. In the diagram,
it is a box with a summary and three technologies. Opened, it says that `yaml-edit` is there to change single values
without losing comments, and lists the steps of a change, including the check that the file hasn't changed on disk.
Its detail doc [Frontmatter edits](project_brain/sections/file-changes/frontmatter-edits.md) explains how each edit is
verified, and the pitfalls to know before you add a new kind of edit.

A coding agent reads the same files, so you and the agent work from the same description of the project.
[A closer look](#a-closer-look) shows this example in the app.

## What problem it solves

A coding agent that is new to a project has to explore it, and it starts over in every session. That takes time,
and what it misses can lead to wrong changes. A long instructions file doesn't scale: the agent has to read all of
it, even for a small task, and nobody else enjoys reading it either.

project_brain splits that knowledge into small files, one for each thing the product does. An agent reads a
short index, opens only the sections it needs and follows links to related ones. You get the same picture as a
diagram, and can correct it.

## How it works

- **The format:** a `project_brain/` folder in your project, made of plain Markdown with a little YAML. `BRAIN.md` is
  the entry point, and each section has its own folder. The rules are in [docs/FORMAT.md](docs/FORMAT.md).
- **The setup prompt:** your own coding agent writes the content by following [BRAIN_SETUP.md](BRAIN_SETUP.md). It
  explores the code, writes the files, checks them and adds a pointer to your `AGENTS.md` or `CLAUDE.md`, so that
  later sessions find the brain.
- **The app:** a desktop app that shows the folder as a diagram of linked sections and lets you read and edit it. It
  warns about problems such as broken links. It doesn't contain or call an AI model, and everything stays on
  your computer.

This repository has its own [project_brain](project_brain/BRAIN.md) folder as an example. It is the one in the
screenshot.

## Quick start

With the app ([installed](#install) or [built from source](#build-from-source)):

1. Press **New project** and choose the root folder of your project. The app copies `BRAIN_SETUP.md` into it.
2. Tell your coding agent the sentence that the app shows.
3. Press **Check again** when the agent is done. Review what it wrote and commit the `project_brain/` folder.

You don't need the app to create or use a brain. Without it:

1. Copy [BRAIN_SETUP.md](BRAIN_SETUP.md) into the root folder of your project.
2. Tell your coding agent: "Read BRAIN_SETUP.md and follow it."
3. Review what it wrote, in the app or in any editor, and commit the `project_brain/` folder.

You can delete `BRAIN_SETUP.md` from your project afterwards.

The app opens on a home screen with all your projects. In a project, you can:

- **arrange** sections by dragging them. Until you do, the app arranges them to suit the window. Positions are
  saved in `project_brain/.layout.json`;
- **read** a section by clicking it, with its technologies, code paths, detail docs and links;
- **link** sections by dragging from the circle on the right edge of one to another. Click a line to change its
  label or remove it;
- **edit** the title, summary, technologies and paths in a form, or the whole file with a preview. If a file
  changed on disk in the meantime, the app asks before it overwrites anything;
- **reload** the folder after an agent has changed it;
- **repair** the generated lists of sections and docs if they are out of date.

## Install

Download the installer for your system from the
[Releases](https://github.com/dogaelbasan/project_brain/releases) page:

- **macOS with Apple Silicon:** the file ending in `_aarch64.dmg`
- **macOS with an Intel processor:** the file ending in `_x64.dmg`
- **Windows:** the file ending in `_x64-setup.exe`, or the `.msi` file
- **Linux:** the `.AppImage`, `.deb` or `.rpm` file

**The builds are not signed.** They don't come from a developer that Apple or Microsoft has verified, so macOS
and Windows warn you when you open the app for the first time. Open it anyway only if you downloaded it
from the Releases page of this repository.

**The Windows and Linux builds have not been tested by hand.** They are built automatically, but nobody has run
them yet. Please [report](https://github.com/dogaelbasan/project_brain/issues) what you find.

### macOS

Open the `.dmg` and drag project_brain into Applications. Then open the app. macOS shows a warning and doesn't
open it. Close the warning, and then follow Apple's guide
[Open a Mac app from an unknown developer](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unknown-developer-mh40616/mac):

1. Choose Apple menu > **System Settings**, then click **Privacy & Security** in the sidebar.
2. Go to **Security**, then click **Open Anyway**. The button is there for about an hour after you tried to open
   the app.
3. Enter your login password, then click **OK**. If macOS asks again, click **Open**.

macOS remembers this, and the app opens normally from then on. Apple explains the warning in
[Safely open apps on your Mac](https://support.apple.com/en-us/102445).

### Windows

Run the installer. Microsoft Defender SmartScreen shows "Windows protected your PC". Click **More info**, then
**Run anyway**. Microsoft describes this warning for unsigned apps in
[SmartScreen reputation for Windows app developers](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation).

If there is no **Run anyway** button, you can't open the app this way. According to the same page, Smart App
Control on Windows 11 may block unsigned files, and an organisation's policy can turn off the choice to continue.

### Linux

Install the `.deb` or `.rpm` with your package manager, or make the `.AppImage` executable and run it:

```sh
chmod +x project_brain_*.AppImage
./project_brain_*.AppImage
```

## A closer look

These screenshots show the File changes section of this repository's own brain.

### A section

Clicking a section opens it next to the diagram. At the top are its summary, its technologies and the code it covers.
Below that comes the description, under the format's standard headings: What it does, Tech, How it works, Key files
and Connections. Its detail docs and links are listed at the end.

![The File changes section opened next to the diagram, with its summary, the technologies Rust, yaml-edit and serde-saphyr, four code paths, and the headings What it does, Tech and How it works](docs/images/section.png)

### A detail doc

A detail doc opens in the same place, with a link back to its section. This one describes the three steps
that verify every frontmatter edit, followed by the pitfalls.

![The detail doc Frontmatter edits, with a link back to File changes, the three steps that verify an edit, and the start of the Pitfalls list](docs/images/detail-doc.png)

### Editing

**Edit file** opens the whole Markdown file, including the title, summary, technologies, paths and links at the top:

![File changes in the editor's Write tab, showing the Markdown source with title, summary, technologies, paths and links at the top](docs/images/editor.png)

**Preview** shows how the text will look before you save:

![The same file in the editor's Preview tab, showing the formatted headings, technologies and steps](docs/images/editor-preview.png)

## Build from source

You need:

- [Node.js](https://nodejs.org) 20.19 or later in the 20 line, 22.13 or later in the 22 line, or 24 or later;
- [Rust](https://rustup.rs), stable, 1.94 or later;
- the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system.

```sh
git clone https://github.com/dogaelbasan/project_brain.git
cd project_brain
npm install
npm run tauri dev      # run in development mode
npm run tauri build    # build the app for your operating system, into target/release/bundle
```

## Status

This is an early version, 0.1.0.

- **The app has been run and tested only on macOS with Apple Silicon.** The release workflow also builds it for
  Intel Macs, Windows and Linux, but nobody has tried those builds yet.
- **The setup prompt has been tested only with Claude agents,** on this repository and two small Rust libraries.
  It contains nothing specific to Claude, but how well other agents follow it is unknown.
- The format may still change before version 1.0.

[CHANGELOG.md](CHANGELOG.md) lists what exists so far.

The app reads and writes only inside the `project_brain/` folder of the open project, with two exceptions: its own
list of projects, which is stored in the app's config folder, and `BRAIN_SETUP.md`, which it copies into the root
of a folder you choose with **New project** if that folder has no brain yet.

## Contributing

Bug reports, ideas and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains the setup, the checks
and the commit format. Please follow the [code of conduct](CODE_OF_CONDUCT.md), and report security problems
[privately](SECURITY.md).

## License

[MIT](LICENSE)
