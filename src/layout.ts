// Where sections go that have no saved position.
import type { Link, Position, Section, Snapshot } from "./api";
import { COLUMN, ROW, arrange, type Size } from "./arrange";
import { NODE_HEIGHT, NODE_WIDTH, curveBetween, samplesBehind, type RoutedLink } from "./links";

/** The smallest distance between an automatically placed section and another one. */
const GAP = 24;

export type SectionLink = RoutedLink & { link: Link };

/** The links that can be drawn. The others are listed as warnings on their section. */
export function drawableLinks(sections: Section[]): SectionLink[] {
  const ids = new Set(sections.map((s) => s.id));
  return sections.flatMap(({ id, links }) =>
    links.flatMap((link) =>
      link.to === null || link.to === id || !ids.has(link.to)
        ? []
        : [{ from: id, to: link.to, label: link.label ?? "", link }],
    ),
  );
}

/**
 * A position for every section. Saved positions come first, then those in `shown`, where the diagram
 * shows sections already. Without any, all sections are arranged to suit the window. Otherwise, only
 * the new ones are placed, next to the sections they are linked to.
 */
export function placeSections(
  { sections, positions }: Snapshot,
  shown: Map<string, Position>,
  window: Size,
): Map<string, Position> {
  const placed = new Map<string, Position>();
  for (const { id } of sections) {
    const position = Object.hasOwn(positions, id) ? positions[id] : shown.get(id);
    if (position) placed.set(id, position);
  }
  const links = drawableLinks(sections);
  const ids = sections.map((s) => s.id);
  if (placed.size === 0) return arrange(ids, links, window);

  const missing = new Set(ids.filter((id) => !placed.has(id)));
  while (missing.size > 0) {
    // The one with the most links to sections that have a place already.
    const known = (id: string) =>
      links.filter(
        ({ from, to }) => (from === id && placed.has(to)) || (to === id && placed.has(from)),
      ).length;
    const next = [...missing].reduce((a, b) => (known(b) > known(a) ? b : a));
    placed.set(next, spotFor(next, links, placed));
    missing.delete(next);
  }
  return placed;
}

/** The free spot next to another section that gives the shortest and clearest links. */
function spotFor(id: string, links: RoutedLink[], placed: Map<string, Position>): Position {
  const others = [...placed.values()];
  const neighbours = links.flatMap(({ from, to }) => {
    const other = from === id ? to : to === id ? from : null;
    return other !== null && placed.has(other) ? [placed.get(other)!] : [];
  });
  const lines = links.flatMap(({ from, to }) =>
    placed.has(from) && placed.has(to) ? [curveBetween(placed.get(from)!, placed.get(to)!, 0)] : [],
  );
  const middle = {
    x: others.reduce((sum, p) => sum + p.x, 0) / others.length,
    y: others.reduce((sum, p) => sum + p.y, 0) / others.length,
  };
  const distance = (a: Position, b: Position) =>
    Math.hypot((a.x - b.x) / COLUMN, (a.y - b.y) / ROW);

  let best = middle;
  let lowest = Infinity;
  for (const { x, y } of others) {
    for (const [column, row] of [-1, 0, 1].flatMap((c) => [-1, 0, 1].map((r) => [c, r]))) {
      const spot = { x: x + column * COLUMN, y: y + row * ROW };
      const taken = others.some(
        (p) =>
          Math.abs(p.x - spot.x) < NODE_WIDTH + GAP && Math.abs(p.y - spot.y) < NODE_HEIGHT + GAP,
      );
      if (taken) continue;
      const cost =
        neighbours.reduce((sum, p) => sum + distance(p, spot), 0) +
        neighbours.filter((p) => samplesBehind(curveBetween(spot, p, 0), others).behind > 4)
          .length +
        lines.filter((line) => samplesBehind(line, [spot]).behind > 0).length * 2 +
        distance(middle, spot) * 0.5;
      if (cost < lowest) [best, lowest] = [spot, cost];
    }
  }
  return best;
}
