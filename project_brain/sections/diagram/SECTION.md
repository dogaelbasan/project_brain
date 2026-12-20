---
id: "diagram"
title: "Diagram"
summary: "How sections and links are drawn, arranged, connected and kept in view with React Flow, and when node positions are saved."
tech:
  - "React Flow"
  - "dagre"
  - "React"
  - "TypeScript"
paths:
  - "src/components/Diagram.tsx"
  - "src/layout.ts"
  - "src/components/Tags.tsx"
links:
  - to: "reading-and-validation"
    label: "draws the snapshot from"
---

## What it does

Shows the whole project on one screen: a box for each section, with its summary and technologies, and an
arrow for each link. People arrange the boxes by dragging them, and draw new links between them. It is the
home screen of the app.

## Tech

- **React Flow** (`@xyflow/react`): draws nodes and edges and handles zooming, dragging and connecting.
- **dagre** (`@dagrejs/dagre`): places sections that have no saved position.
- **React** and **TypeScript**: all code in this section.

## How it works

1. `Diagram` receives the snapshot. `placeSections` gives every section a position: the saved one, or one
   calculated by dagre.
2. `SectionNodeView` draws a section with its title, warning count, summary and tags. `countFittingTags` decides
   how many tags fit in two rows; a last tag like `+3` stands for the others.
3. `buildEdges` turns links into curves that avoid other sections.
4. `Diagram` changes nothing itself. It reports every action through a callback that `src/App.tsx` provides:

| User action                                   | Callback     | Result                                  |
| --------------------------------------------- | ------------ | --------------------------------------- |
| Click a node                                  | `onOpen`     | The section opens in the panel.         |
| Drag a node                                   | `onMove`     | Positions are saved.                    |
| Drag from a node's right edge to another node | `onConnect`  | A dialog asks for a label, then adds the link. |
| Click a link                                  | `onOpenLink` | A dialog changes the label or removes the link. |

Nodes are keyed by section id, and links by section id plus the index of the link in the frontmatter. Deleting
with the keyboard is turned off.

After a drag, the positions of all nodes are saved, not only the moved one. Otherwise, sections that were
placed automatically could jump the next time the layout is computed. They end up in
`project_brain/.layout.json`, which exists only after the first drag. This repository has one, with the arrangement
shown in `README.md`.

Opening the panel makes the diagram narrower. An effect in `Diagram` then shifts the view just enough to show
the open section. It runs when another section is opened, not while nodes are dragged.

## Key files

- `src/components/Diagram.tsx`: nodes, links, dragging and connecting.
- `src/layout.ts`: the size of a node, automatic placement, and how many tags fit.
- `src/components/Tags.tsx`: the technology tags, also used in the panel.

## Connections

- **Reading and validation**: produces the snapshot that is drawn, including saved positions and warnings.
- **Viewing and editing**: shows the diagram and carries out the actions it reports.

<!-- brain:docs:start -->
- [Placement and link routing](link-routing.md): How sections without a saved position are placed, and how links are drawn as curves that avoid other sections.
<!-- brain:docs:end -->
