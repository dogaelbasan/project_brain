import dagre from "@dagrejs/dagre";
import type { Position, Snapshot } from "./api";

export const NODE_WIDTH = 240;
/** Fits the title, three lines of summary and two rows of tags. */
export const NODE_HEIGHT = 156;
const GAP = 24;

/**
 * How many tags fit into the two rows of a node. The estimated widths are a little larger than what
 * .tag renders, because a tag that doesn't fit after all would be cut off.
 */
export function countFittingTags(tech: string[]): number {
  const gap = 4;
  const available = NODE_WIDTH - 26;
  const width = (text: string) => Math.min(available, text.length * 7 + 14);
  const fits = (tags: string[]) => {
    let rows = 1;
    let used = 0;
    for (const tag of tags) {
      if (used > 0 && used + gap + width(tag) > available) {
        rows += 1;
        used = 0;
      }
      used += (used > 0 ? gap : 0) + width(tag);
    }
    return rows <= 2;
  };
  if (fits(tech)) return tech.length;
  let count = tech.length - 1;
  while (count > 0 && !fits([...tech.slice(0, count), `+${tech.length - count}`])) count -= 1;
  return count;
}

function overlaps(a: Position, b: Position) {
  return (
    Math.abs(a.x - b.x) < NODE_WIDTH + GAP && Math.abs(a.y - b.y) < NODE_HEIGHT + GAP
  );
}

/** Saved positions, plus an automatic one for every section that has none. */
export function placeSections({ sections, positions }: Snapshot): Record<string, Position> {
  const placed: Record<string, Position> = {};
  for (const { id } of sections) {
    if (Object.hasOwn(positions, id)) placed[id] = positions[id];
  }
  if (sections.every(({ id }) => Object.hasOwn(placed, id))) return placed;

  const graph = new dagre.graphlib.Graph();
  graph.setDefaultEdgeLabel(() => ({}));
  graph.setGraph({ rankdir: "TB", nodesep: 70, ranksep: 110 });
  for (const { id } of sections) {
    graph.setNode(id, { width: NODE_WIDTH, height: NODE_HEIGHT });
  }
  for (const { id, links } of sections) {
    for (const { to } of links) {
      if (to !== null && to !== id && graph.hasNode(to)) graph.setEdge(id, to);
    }
  }
  dagre.layout(graph);

  for (const { id } of sections) {
    if (Object.hasOwn(placed, id)) continue;
    const { x, y } = graph.node(id);
    const position = { x: x - NODE_WIDTH / 2, y: y - NODE_HEIGHT / 2 };
    // Nodes the user arranged stay where they are, so move out of their way.
    while (Object.values(placed).some((other) => overlaps(position, other))) {
      position.y += NODE_HEIGHT + GAP;
    }
    placed[id] = position;
  }
  return placed;
}
