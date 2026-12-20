# Security policy

## Supported versions

There are no releases yet. Security fixes go into the `main` branch, so please check that the problem still
exists there before you report it.

| Version          | Supported |
| ---------------- | --------- |
| `main` (0.1.0)   | yes       |
| anything older   | no        |

## Reporting a vulnerability

Please don't open a public issue for a security problem. Report it privately on GitHub instead:

1. Open the [Security tab](https://github.com/dogaelbasan/project_brain/security) of this repository.
2. Choose **Report a vulnerability** and fill in the form.

Only you and the maintainer can see the report. Please include the steps to reproduce the problem, the commit
you tested, your operating system, and what an attacker could do with it.

This project is maintained by one person, so there is no guaranteed response time. You will be told in the
report whether the problem is confirmed, and when it is fixed.

## What matters most here

The app opens project folders that may come from someone else. It should never

- read or write anything outside the `project_brain/` folder of the open project, apart from its own list of
  projects, and `BRAIN_SETUP.md` in the root of a folder that the user has just chosen with New project;
- run content from the files it shows, such as HTML or scripts in Markdown;
- connect to the network.

A way around one of these is a vulnerability, and so is anything similar.
