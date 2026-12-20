// Arranges sections that have no saved positions: in centered rows that suit the shape of the
// window, ordered so that links cross each other and run behind sections as little as possible.
import type { Position } from "./api";
import { NODE_HEIGHT, NODE_WIDTH, centerOf, directCurve, hitsNode, labelBox } from "./links";
import { curveBetween, pointOn, routeLinks, samplesBehind, type RoutedLink } from "./links";

/** Distance between the left edges and the top edges of neighbours. Leaves room for link labels. */
export const COLUMN = NODE_WIDTH + 146;
export const ROW = NODE_HEIGHT + 96;
/** The part of the window that a diagram fills when it is fitted. */
const FILL = 0.84;

export interface Size {
  width: number;
  height: number;
}

interface Plan {
  slots: Position[];
  /** The scale at which the diagram fills the window. */
  fit: number;
}

/** All ways to split `count` into `rows` rows that differ by at most two sections. */
function rowSizes(count: number, rows: number): number[][] {
  if (rows === 1) return [[count]];
  // More variety than this makes no visible difference, but takes longer.
  const spread = rows <= 4 && count / rows >= 2 && count <= 24 ? 1 : 0;
  const low = Math.max(1, Math.floor(count / rows) - spread);
  const high = Math.ceil(count / rows) + spread;
  const found: number[][] = [];
  const extend = (sizes: number[], left: number) => {
    const open = rows - sizes.length;
    if (left < open * low || left > open * high || found.length >= 30) return;
    if (open === 0) found.push(sizes);
    else for (let size = high; size >= low; size--) extend([...sizes, size], left - size);
  };
  extend([], count);
  return found;
}

/** Arrangements of rows that make good use of the window, without saying which section goes where. */
function plansFor(count: number, window: Size): Plan[] {
  const plans: Plan[] = [];
  for (let rows = 1; rows <= count; rows++) {
    for (const sizes of rowSizes(count, rows)) {
      // Rows of the same length would line up. Shifting them lets links pass between sections.
      const even = rows > 1 && sizes[0] > 1 && sizes.every((size) => size === sizes[0]);
      for (const shift of even ? [0, COLUMN / 4] : [0]) {
        const slots = sizes.flatMap((size, row) =>
          Array.from({ length: size }, (_, column) => ({
            x: (column - (size - 1) / 2) * COLUMN + (row % 2 === 0 ? -shift : shift),
            y: row * ROW,
          })),
        );
        const width = (Math.max(...sizes) - 1) * COLUMN + 2 * shift + NODE_WIDTH;
        const height = (rows - 1) * ROW + NODE_HEIGHT;
        const fit = Math.min((window.width * FILL) / width, (window.height * FILL) / height);
        plans.push({ slots, fit });
      }
    }
  }
  plans.sort((a, b) => b.fit - a.fit);
  // Diagrams are never enlarged, so beyond 1 it makes no difference how well a plan fits.
  const enough = Math.min(1, plans[0]?.fit ?? 1) * 0.8;
  return plans.filter((plan) => plan.fit >= enough).slice(0, Math.max(5, 240 / count));
}

/** Which side of the line p-q the point r is on, as a positive or negative number. */
function side(p: Position, q: Position, r: Position): number {
  return (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
}

function cross(a: Position, b: Position, c: Position, d: Position): boolean {
  return side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
}

/** Indexes of the sections a link starts from and points to. */
type Pair = [number, number];

/** What a link between two slots costs, whichever sections are in them. */
function slotCosts(slots: Position[]): number[][] {
  return slots.map((from) =>
    slots.map((to) => {
      if (from === to) return 0;
      const others = slots.filter((slot) => slot !== from && slot !== to);
      const curve = directCurve(from, to, others);
      const straight = {
        x: (centerOf(from).x + centerOf(to).x) / 2,
        y: (centerOf(from).y + centerOf(to).y) / 2,
      };
      const bend = Math.hypot(curve.control.x - straight.x, curve.control.y - straight.y);
      const length = Math.hypot((to.x - from.x) / COLUMN, (to.y - from.y) / ROW);
      return (
        (samplesBehind(curve, others).behind > 0 ? 4 : 0) +
        bend / 150 +
        length * 0.3 +
        (to.y < from.y ? 0.25 : 0) // Links should point down.
      );
    }),
  );
}

/** Numbers from 0 to 1 that look random but are the same every time. */
function sequence(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

interface Search {
  slots: Position[];
  costs: number[][];
  pairs: Pair[];
  /** For each section, the indexes of its links in `pairs`. */
  linksOf: number[][];
}

/**
 * Improves `slotOf`, the slot of each section, by swapping two sections again and again (simulated
 * annealing). Returns the total cost.
 */
function improve(search: Search, slotOf: number[], steps: number, random: () => number): number {
  const { slots, costs, pairs, linksOf } = search;
  const centers = slots.map(centerOf);
  const from = Int32Array.from(pairs, (pair) => pair[0]);
  const to = Int32Array.from(pairs, (pair) => pair[1]);
  const seen = new Int32Array(pairs.length);
  let round = 0;

  const crossing = (a: number, b: number, c: number, d: number) =>
    cross(centers[slotOf[a]], centers[slotOf[b]], centers[slotOf[c]], centers[slotOf[d]]);

  /** The cost of all links of two sections. Only these change when the two are swapped. */
  const costOf = (i: number, j: number) => {
    round += 1;
    let cost = 0;
    for (const links of [linksOf[i], linksOf[j]]) {
      for (const link of links) {
        if (seen[link] === round) continue;
        seen[link] = round;
        const [a, b] = [from[link], to[link]];
        cost += costs[slotOf[a]][slotOf[b]];
        for (let k = 0; k < pairs.length; k++) {
          const c = from[k];
          const d = to[k];
          if (seen[k] === round || c === a || c === b || d === a || d === b) continue;
          if (crossing(a, b, c, d)) cost += 1;
        }
      }
    }
    return cost;
  };
  const swap = (i: number, j: number) => {
    [slotOf[i], slotOf[j]] = [slotOf[j], slotOf[i]];
  };

  const count = slots.length;
  for (let step = 0; count > 1 && step < steps; step++) {
    const i = Math.floor(random() * count);
    const j = (i + 1 + Math.floor(random() * (count - 1))) % count;
    const before = costOf(i, j);
    swap(i, j);
    const added = costOf(i, j) - before;
    // Steps that make it worse are accepted often at first and hardly ever at the end.
    const heat = 2 * 0.02 ** (step / steps);
    if (added > 0 && random() >= Math.exp(-added / heat)) swap(i, j);
  }

  let total = 0;
  pairs.forEach(([a, b], k) => {
    total += costs[slotOf[a]][slotOf[b]];
    for (const [c, d] of pairs.slice(0, k)) {
      if (c !== a && c !== b && d !== a && d !== b && crossing(a, b, c, d)) total += 1;
    }
  });
  return total;
}

/** What a layout looks like once its links are drawn. */
function judge(links: RoutedLink[], positions: Map<string, Position>) {
  const routes = routeLinks(links, positions);
  const nodes = [...positions.values()];
  const curves = links.map((link, i) =>
    curveBetween(positions.get(link.from)!, positions.get(link.to)!, routes[i].bend),
  );
  const lines = curves.map((curve) => Array.from({ length: 9 }, (_, i) => pointOn(curve, i / 8)));
  const result = { crossings: 0, behind: 0, labelsBehind: 0 };
  links.forEach(({ from, to, label }, i) => {
    const others = nodes.filter((n) => n !== positions.get(from) && n !== positions.get(to));
    if (samplesBehind(curves[i], others).behind > 0) result.behind += 1;
    if (label && hitsNode(labelBox(curves[i], label, routes[i].labelAt), nodes)) {
      result.labelsBehind += 1;
    }
    for (let k = 0; k < i; k++) {
      if ([links[k].from, links[k].to].some((id) => id === from || id === to)) continue;
      const [a, b] = [lines[i], lines[k]];
      const meet = (m: number) => b.some((p, n) => n > 0 && cross(a[m - 1], a[m], b[n - 1], p));
      if (a.some((_, m) => m > 0 && meet(m))) result.crossings += 1;
    }
  });
  return result;
}

/** Places all sections. The same sections, links and window always give the same result. */
export function arrange(ids: string[], links: RoutedLink[], window: Size): Map<string, Position> {
  const index = new Map(ids.map((id, i) => [id, i]));
  const pairs = links.map((link): Pair => [index.get(link.from)!, index.get(link.to)!]);
  const linksOf = ids.map((_, i) => [...pairs.keys()].filter((k) => pairs[k].includes(i)));
  // Keeps the time in bounds for large brains.
  const steps = Math.min(1000, Math.ceil(4e5 / (1 + (pairs.length * pairs.length) / ids.length)));
  const sizeCost = (fit: number) => 8 / Math.min(1, fit);

  const candidates = plansFor(ids.length, window).map(({ slots, fit }) => {
    const search: Search = { slots, costs: slotCosts(slots), pairs, linksOf };
    const slotOf = [...ids.keys()];
    const cost = improve(search, slotOf, steps / 8, sequence(1)) + sizeCost(fit);
    return { search, slotOf, fit, cost };
  });
  candidates.sort((a, b) => a.cost - b.cost);

  let best = new Map<string, Position>();
  let lowest = Infinity;
  // Which rows work best only shows after a longer search, so try several.
  for (const { search, slotOf, fit } of candidates.slice(0, ids.length > 20 ? 4 : 12)) {
    for (const seed of [2, 3]) {
      const found = [...slotOf];
      improve(search, found, steps, sequence(seed));
      const positions = new Map(ids.map((id, i) => [id, search.slots[found[i]]]));
      const { crossings, behind, labelsBehind } = judge(links, positions);
      const cost = crossings + behind * 4 + labelsBehind * 2 + sizeCost(fit);
      if (cost < lowest) [best, lowest] = [positions, cost];
    }
  }
  return best;
}
