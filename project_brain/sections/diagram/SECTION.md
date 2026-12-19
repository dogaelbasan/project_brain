---
id: "diagram"
title: "Diagram"
summary: "How sections and links are drawn, arranged, connected and kept in view with React Flow, and when node positions are saved."
links:
  - to: "reading-and-validation"
    label: "draws the snapshot from"
---

`Diagram` in `src/components/Diagram.tsx` shows one node per section and one curve per link, using React
Flow (`@xyflow/react`). Its input is the snapshot. It changes nothing itself and reports every action
through callbacks that `src/App.tsx` provides.

| User action                           | Callback     | Result                                  |
| ------------------------------------- | ------------ | --------------------------------------- |
| Click a node                          | `onOpen`     | The section opens in the panel.         |
| Drag a node                           | `onMove`     | Positions are saved.                    |
| Drag from a node's right edge to another node | `onConnect` | A dialog asks for a label, then adds the link. |
| Click a link                          | `onOpenLink` | A dialog changes the label or removes the link. |

Nodes are keyed by section id, and links by section id plus the index of the link in the frontmatter.
Deleting with the keyboard is turned off.

## Positions

After a drag, the positions of all nodes are saved, not only the moved one. Otherwise, sections that were
placed automatically could jump the next time the layout is computed. They end up in
`project_brain/.layout.json`, written by `save_positions` in `crates/brain-core/src/store.rs`.

## Keeping the open section in view

Opening the panel makes the diagram narrower. An effect in `Diagram` then shifts the view just enough to
show the open section. It runs when another section is opened, not while nodes are dragged.

<!-- brain:docs:start -->
- [Placement and link routing](link-routing.md): How sections without a saved position are placed, and how links are drawn as curves that avoid other sections.
<!-- brain:docs:end -->
