---
title: "Frontmatter edits"
summary: "How single frontmatter values and links are changed in place, and the check that refuses an edit rather than damage a file."
---

`edit` in `crates/brain-core/src/frontmatter.rs` applies `Edit` values (set a field or a list; add,
retarget, relabel or remove a link) and leaves comments, key order, unknown keys, line endings and the body as they
are.

Two YAML libraries are involved. `serde-saphyr` parses frontmatter into JSON values. `yaml-edit` changes
the YAML text while keeping its formatting. The second is never trusted alone. For each edit:

1. `apply_to_value` makes the change on the parsed value. This is the expected outcome.
2. `apply_to_yaml` makes the change on the text, inside `catch_unwind` in case the library panics.
3. The new text is parsed and must equal the expected outcome. It must also still split into the same
   frontmatter, so a value can't introduce a closing `---` line.

If any check fails, the caller gets an error that asks the user to change the file in the editor, and
nothing is written.

## Pitfalls

- A new kind of edit needs both halves, `apply_to_value` and `apply_to_yaml`.
- Links are addressed by their index in the list. `relabel_link` and `remove_link` in
  `crates/brain-core/src/store.rs` also compare the target, so a list that changed on disk leads to a
  conflict and not to an edit of the wrong link.
- Setting a list (`tech` or `paths`) replaces only the entries between the first and the last difference, so
  that the others keep their quotes and comments. See `set_items`.
- Removing several links from one file has to start with the last one, because each removal moves the
  links after it. `delete_section` does this.
- `yaml-edit` is what puts quotes around values that need them. New sections and docs are therefore
  created from a template with placeholder values that are then replaced through `edit`.
