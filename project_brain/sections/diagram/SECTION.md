---
id: "diagram"
title: "Diagram"
summary: "How sections and links are drawn, arranged automatically, connected and kept in view with React Flow, and when node positions are saved."
tech:
  - "React Flow"
  - "React"
  - "TypeScript"
paths:
  - "src/components/Diagram.tsx"
  - "src/layout.ts"
  - "src/arrange.ts"
  - "src/links.ts"
  - "src/components/Tags.tsx"
links:
  - to: "reading-and-validation"
    label: "draws the snapshot from"
---

## What it does

Shows the whole project on one screen: a box for each section, with its summary and technologies, and an
arrow for each link. People arrange the boxes by dragging them, and draw new links between them. It is what
people see when they open a project that has a brain. The home screen of the app is the list of projects.

## Tech

- **React Flow** (`@xyflow/react`): draws nodes and edges and handles zooming, dragging and connecting.
- **React** and **TypeScript**: all code in this section.

## How it works

1. `Diagram` receives the snapshot and measures the space it has. `placeSections` gives every section a position:
   the saved one, or one that it finds. This happens once, when the project is opened. Later changes and
   resizing the window never move a section that is already shown.
2. `SectionNodeView` draws a section with its title, warning count, summary and tags. `countFittingTags` decides
   how many tags fit in two rows; a last tag like `+3` stands for the others.
3. `buildEdges` turns links into curves that avoid other sections, with `routeLinks`.
4. `Diagram` changes nothing itself. It reports every action through a callback that `src/App.tsx` provides:

| User action                                   | Callback     | Result                                  |
| --------------------------------------------- | ------------ | --------------------------------------- |
| Click a node                                  | `onOpen`     | The section opens in the panel.         |
| Drag a node                                   | `onMove`     | Positions are saved.                    |
| Drag from a node's right edge to another node | `onConnect`  | A dialog asks for a label, then adds the link. |
| Click a link                                  | `onOpenLink` | A dialog changes the label or removes the link. |

Nodes are keyed by section id, and links by section id plus the index of the link in the frontmatter. Deleting
with the keyboard is turned off.

Opening a project never writes positions. After a drag, the positions of all nodes are saved, not only the moved one. Otherwise, sections that were
placed automatically could jump the next time the layout is computed. They end up in
`project_brain/.layout.json`, which exists only after the first drag. This repository has one, with the arrangement
shown in `README.md`.

Opening the panel makes the diagram narrower. An effect in `Diagram` then shifts the view just enough to show
the open section. It runs when another section is opened, not while nodes are dragged.

## Key files

- `src/components/Diagram.tsx`: nodes, links, dragging and connecting.
- `src/layout.ts`: which position each section gets: saved, kept or new.
- `src/arrange.ts`: arranges a whole brain that has no saved positions.
- `src/links.ts`: the size of a node, and the curves and label spots of links.
- `src/components/Tags.tsx`: the technology tags and how many fit on a node. Also used in the panel.

## Connections

- **Reading and validation**: produces the snapshot that is drawn, including saved positions and warnings.
- **Viewing and editing**: shows the diagram and carries out the actions it reports.

<!-- brain:docs:start -->
- [Placement and link routing](link-routing.md): How sections without a saved position are placed or arranged as a whole, and how links are drawn as curves that avoid other sections.
<!-- brain:docs:end -->
