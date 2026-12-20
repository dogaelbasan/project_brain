---
title: "Placement and link routing"
summary: "How sections without a saved position are placed, and how links are drawn as curves that avoid other sections."
---

## Placing sections

`placeSections` in `src/layout.ts` returns a position for every section:

1. Sections with a saved position keep it. If all have one, nothing else runs.
2. Otherwise dagre lays out the whole graph from top to bottom, but its result is used only for
   sections without a saved position.
3. A new section that would overlap one already placed moves down until it is free. Sections the user
   arranged never move.

`NODE_WIDTH` and `NODE_HEIGHT` in the same file are used for the layout, the node elements and the link
geometry. Links are computed from these constants and not from the rendered size, so a node has to stay
exactly this big. The height leaves room for three lines of summary and two rows of tags.

## Drawing links

React Flow doesn't route these links. `LinkEdgeView` in `src/components/Diagram.tsx` draws each one as
a quadratic curve between the borders of two nodes:

- `curveBetween` aims from center to center, moves the control point sideways by `bend` pixels, and
  cuts the curve off at the border of the first node and `ARROW_GAP` pixels before the second.
- The arrowhead is an HTML element in the label layer and not an SVG marker. The gap keeps it clear of the
  handle on the right edge of a node, and the layer keeps it in front of labels.
- `chooseBend` samples 24 points on the curve and takes the first candidate bend that runs behind no
  other node. If every candidate does, it takes the first one.
- `buildEdges` supplies the candidates. A single link tries a straight line first, then growing bends to
  either side. Links between the same two sections, in either direction or repeated, always start bent,
  so that they stay apart.
- `chooseLabelSpot` puts the label in the middle of the curve, or at the nearest spot along it where no
  node hides it. It estimates the label size from its length.

Edges are rebuilt whenever a node moves, so links reroute while a node is being dragged.

## What is not drawn

`buildEdges` skips links without a target, links to the section itself and links to a section that
doesn't exist. They still count in the warning badge of the section (`countIssues`) and are listed in
its panel.
