---
title: "Placement and link routing"
summary: "How sections without a saved position are placed or arranged as a whole, and how links are drawn as curves that avoid other sections."
---

## Which position a section gets

`placeSections` in `src/layout.ts`:

1. A saved position always wins. Otherwise, a section that the diagram already shows stays where it is.
2. If no section has a position, `arrange` places all of them.
3. Otherwise, `spotFor` puts each remaining section on the free spot next to another one where its links are
   shortest and cover nothing.

## Arranging a whole brain

`arrange` in `src/arrange.ts` fills centered rows, because what matters most is that the boxes stay readable in the
shape of the window. Engines that stack sections by the depth of their links can't do that: a chain of seven links
becomes seven rows. dagre and ELK were compared on a brain with 9 sections and 25 links before this was written.

1. `plansFor` lists ways to split the sections into rows and keeps those that fit the window well.
2. `slotCosts` works out what a link between two slots costs: running behind a section, bending, length, and
   pointing up. Every slot is always filled, so this doesn't depend on which section is where.
3. `improve` swaps sections between slots (simulated annealing) to lower that cost and the number of crossings. It
   treats links as straight lines. The random numbers have a fixed seed, so the same brain in the same window
   always looks the same.
4. `judge` routes the links of the best candidates as they will be drawn, and the one with the fewest crossings and
   hidden links wins, weighed against its size.

This took about 0.2 seconds for 9 sections and 1 second for 40, measured in Node.js. `steps` and the number of
candidates limit the time. There are no automated tests for it.

## Drawing links

`NODE_WIDTH` and `NODE_HEIGHT` in `src/links.ts` are used for the layout, the node elements and the links. Links are
computed from these constants and not from the rendered size, so a node has to stay exactly this big. The height
leaves room for three lines of summary and two rows of tags.

React Flow doesn't route these links. `LinkEdgeView` in `src/components/Diagram.tsx` draws each one as a quadratic
curve between the borders of two nodes:

- `curveBetween` aims from center to center, moves the control point sideways by `bend` pixels, and
  cuts the curve off at the border of the first node and `ARROW_GAP` pixels before the second.
- The arrowhead is an HTML element in the label layer and not an SVG marker. The gap keeps it clear of the
  handle on the right edge of a node, and the layer keeps it in front of labels.
- `chooseBend` takes the smallest bend that keeps clear of all other nodes. If there is none, it takes the one that
  comes closest to that.
- A single link tries a straight line first. Links between the same two sections, in either direction or repeated,
  always start bent, so that they stay apart.
- `routeLinks` puts the label near the middle of the curve, where no node and no earlier label is in the way. It
  estimates the label size from its length. `LABEL_WIDTH` has to match `.edge-label` in `src/styles.css`.

Links are routed again whenever a node moves, also while it is being dragged.

## What is not drawn

`drawableLinks` in `src/layout.ts` leaves out links without a target, links to the section itself and links to a
section that doesn't exist. They still count in the warning badge of the section (`countIssues`) and are listed in
its panel.
