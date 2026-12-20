// How links are drawn: as curves between the borders of two sections, around the sections in between.
import type { Position } from "./api";

export const NODE_WIDTH = 240;
/** Fits the title, three lines of summary and two rows of tags. */
export const NODE_HEIGHT = 156;

/** Links end this far from a node, because the handle on its right edge would hide the arrowhead. */
const ARROW_GAP = 8;
/** Links keep this distance from the sections they pass, if they can. */
const CLEARANCE = 10;

export interface Curve {
  start: Position;
  control: Position;
  end: Position;
}

/** `labelAt` is how far along the curve the label sits, from 0 to 1. */
export interface Route {
  bend: number;
  labelAt: number;
}

export interface RoutedLink {
  from: string;
  to: string;
  label: string;
}

export function centerOf({ x, y }: Position): Position {
  return { x: x + NODE_WIDTH / 2, y: y + NODE_HEIGHT / 2 };
}

/** Where the line from the center of a node towards `to` is `gap` pixels outside the node. */
function border(from: Position, to: Position, gap = 0): Position {
  const dx = to.x - from.x;
  const dy = to.y - from.y;
  if (dx === 0 && dy === 0) return from;
  const scale =
    1 / Math.max(Math.abs(dx) / (NODE_WIDTH / 2 + gap), Math.abs(dy) / (NODE_HEIGHT / 2 + gap));
  return { x: from.x + dx * scale, y: from.y + dy * scale };
}

/** A curve between the borders of two nodes that bends `bend` pixels to one side. */
export function curveBetween(from: Position, to: Position, bend: number): Curve {
  const a = centerOf(from);
  const b = centerOf(to);
  const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
  const control = {
    x: (a.x + b.x) / 2 - ((b.y - a.y) / length) * bend,
    y: (a.y + b.y) / 2 + ((b.x - a.x) / length) * bend,
  };
  return { start: border(a, control), control, end: border(b, control, ARROW_GAP) };
}

export function pointOn({ start, control, end }: Curve, t: number): Position {
  const [p, q, r] = [(1 - t) ** 2, 2 * t * (1 - t), t ** 2];
  return {
    x: p * start.x + q * control.x + r * end.x,
    y: p * start.y + q * control.y + r * end.y,
  };
}

const CURVE_SAMPLES = Array.from({ length: 48 }, (_, i) => (i + 0.5) / 48);

/** How many samples on a curve are behind one of `nodes`, and how many are there or almost there. */
export function samplesBehind({ start, control, end }: Curve, nodes: Position[]) {
  // A curve stays inside the box around its three points, so most nodes can't touch it.
  const left = Math.min(start.x, control.x, end.x) - NODE_WIDTH - CLEARANCE;
  const right = Math.max(start.x, control.x, end.x) + CLEARANCE;
  const top = Math.min(start.y, control.y, end.y) - NODE_HEIGHT - CLEARANCE;
  const bottom = Math.max(start.y, control.y, end.y) + CLEARANCE;
  const near = nodes.filter((n) => n.x > left && n.x < right && n.y > top && n.y < bottom);

  let behind = 0;
  let close = 0;
  if (near.length === 0) return { behind, close };
  for (const t of CURVE_SAMPLES) {
    // Like pointOn, but without creating an object each time: this runs very often.
    const p = (1 - t) * (1 - t);
    const q = 2 * t * (1 - t);
    const r = t * t;
    const x = p * start.x + q * control.x + r * end.x;
    const y = p * start.y + q * control.y + r * end.y;
    let distance = Infinity;
    for (const n of near) {
      const dx = Math.max(n.x - x, x - n.x - NODE_WIDTH);
      const dy = Math.max(n.y - y, y - n.y - NODE_HEIGHT);
      distance = Math.min(distance, Math.max(dx, dy));
    }
    if (distance < 0) behind += 1;
    if (distance < CLEARANCE) close += 1;
  }
  return { behind, close };
}

/** The item with the lowest cost, and the first one among equals. */
function cheapest<T>(items: T[], cost: (item: T) => number): T {
  let best = items[0];
  let lowest = Infinity;
  for (const item of items) {
    const value = cost(item);
    if (value < lowest) [best, lowest] = [item, value];
  }
  return best;
}

export interface Box {
  x: number;
  y: number;
  halfWidth: number;
  halfHeight: number;
}

/** Long labels wrap at this width, so that they fit between two sections next to each other. */
export const LABEL_WIDTH = 130;

/** Close enough to the rendered size of .edge-label. */
export function labelBox(curve: Curve, label: string, t: number): Box {
  const { x, y } = pointOn(curve, t);
  const text = label.length * 6.5;
  const lines = Math.ceil(text / (LABEL_WIDTH - 12));
  return {
    x,
    y,
    halfWidth: Math.min(LABEL_WIDTH, text + 12) / 2,
    halfHeight: 1 + lines * 9,
  };
}

export function hitsNode({ x, y, halfWidth, halfHeight }: Box, nodes: Position[]): boolean {
  return nodes.some(
    (n) =>
      x + halfWidth > n.x &&
      x - halfWidth < n.x + NODE_WIDTH &&
      y + halfHeight > n.y &&
      y - halfHeight < n.y + NODE_HEIGHT,
  );
}

export function hitsBox(a: Box, b: Box): boolean {
  return (
    Math.abs(a.x - b.x) < a.halfWidth + b.halfWidth &&
    Math.abs(a.y - b.y) < a.halfHeight + b.halfHeight
  );
}

const ONE_WAY = [0, 40, 80, 120, 160, 200, 250, 300, 375, 450].flatMap((n) => [n, -n]);
/** Links in both directions bend to opposite sides, because the sign follows the direction. */
const TWO_WAY = [50, 80, 110, 150, 190, 240, 300, 375, 450];
const LABEL_SPOTS = [0.5, 0.42, 0.58, 0.34, 0.66, 0.26, 0.74, 0.18, 0.82, 0.12, 0.88];

/**
 * The first of `bends` that keeps clear of `others`, or the one that comes closest to that. `bends`
 * start with the smallest.
 */
function chooseBend(from: Position, to: Position, others: Position[], bends: number[]): number {
  let best = bends[0];
  let lowest = Infinity;
  for (const bend of bends) {
    const { behind, close } = samplesBehind(curveBetween(from, to, bend), others);
    if (close === 0) return bend;
    // Being behind a section is worse than being close to one.
    const cost = behind * 10 + close;
    if (cost < lowest) [best, lowest] = [bend, cost];
  }
  return best;
}

/** The curve of a link that is the only one between two sections. */
export function directCurve(from: Position, to: Position, others: Position[]): Curve {
  return curveBetween(from, to, chooseBend(from, to, others, ONE_WAY));
}

/** Chooses for each link a curve and a label spot that nodes and other labels leave free. */
export function routeLinks(links: RoutedLink[], positions: Map<string, Position>): Route[] {
  const pairs = new Set(links.map((l) => `${l.from} ${l.to}`));
  const drawn = new Map<string, number>();
  const nodes = [...positions.values()];
  const labels: Box[] = [];

  return links.map(({ from, to, label }) => {
    const a = positions.get(from)!;
    const b = positions.get(to)!;
    const pair = `${from} ${to}`;
    const repeat = drawn.get(pair) ?? 0;
    drawn.set(pair, repeat + 1);
    const others = nodes.filter((n) => n !== a && n !== b);
    const bends =
      pairs.has(`${to} ${from}`) || repeat > 0 ? TWO_WAY.map((n) => n + repeat * 50) : ONE_WAY;
    const bend = chooseBend(a, b, others, bends);

    if (!label) return { bend, labelAt: 0.5 };
    const curve = curveBetween(a, b, bend);
    const labelAt = cheapest(LABEL_SPOTS, (t) => {
      const box = labelBox(curve, label, t);
      const overlaps = labels.filter((other) => hitsBox(box, other)).length;
      return (hitsNode(box, nodes) ? 100 : 0) + overlaps * 10 + Math.abs(t - 0.5);
    });
    labels.push(labelBox(curve, label, labelAt));
    return { bend, labelAt };
  });
}
