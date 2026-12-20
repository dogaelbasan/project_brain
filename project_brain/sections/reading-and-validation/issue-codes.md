---
title: "Issue codes"
summary: "Every warning the app can show, what causes it, where it appears and whether Repair can fix it."
---

`IssueCode` is defined in `crates/brain-core/src/model.rs` and copied by hand in `src/api.ts`. In the
frontend the names start with a lowercase letter.

| Code            | Shown on             | Cause                                                      |
| --------------- | -------------------- | ---------------------------------------------------------- |
| `InvalidName`   | section, doc         | The folder or file name breaks the naming rules.           |
| `MissingFile`   | `BRAIN.md`, section  | `BRAIN.md` or a `SECTION.md` is not there.                 |
| `Unreadable`    | `BRAIN.md`, section, doc | Not UTF-8, or the system refuses to read it.               |
| `Frontmatter`   | section, doc         | No frontmatter, invalid YAML, or not a mapping.            |
| `MissingField`  | section, doc         | `id`, `title` or `summary` is missing, empty or not text.  |
| `IdMismatch`    | section              | `id` differs from the folder name.                         |
| `InvalidList`   | section              | `tech` or `paths` is not a list, or an entry is empty or not text. |
| `InvalidLink`   | section, link        | `links` is not a list, a target is missing, or a label is not text. |
| `BrokenLink`    | link                 | The target does not exist.                                 |
| `SelfLink`      | link                 | The section links to itself.                               |
| `DuplicateLink` | link                 | The same target appears a second time.                     |
| `Markers`       | `BRAIN.md`, section  | The markers of a generated list are missing or broken.     |
| `Stale`         | `BRAIN.md`, section  | A generated list does not match the frontmatter.           |
| `Layout`        | the whole project    | `.layout.json` can't be read or has another version.       |

Repair is offered for `Markers` and `Stale`, and for `MissingFile` on `BRAIN.md` only. That choice is
made in `src/components/Issues.tsx`.

## Details that are easy to miss

- Unquoted values such as `404`, `true` or `1.5` are not text in YAML. They lead to `MissingField` with a
  hint to add quotes, also for `id`. As a link target they lead to `InvalidLink`.
- An entry in `tech` or `paths` that isn't text is left out of what the app shows. It stays in the file until
  someone changes that list in the form.
- An empty label counts as no label and gives no warning.
- Links are checked against folder names, not against the `id` in the target file.
- A missing `.layout.json` is normal and gives no warning.
