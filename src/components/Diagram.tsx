import { useEffect, useMemo, useRef } from "react";
import {
  Background,
  BaseEdge,
  Controls,
  EdgeLabelRenderer,
  Handle,
  Position as Side,
  ReactFlow,
  useConnection,
  useInternalNode,
  useNodesState,
  type Edge,
  type EdgeProps,
  type EdgeTypes,
  type FitViewOptions,
  type Node,
  type NodeProps,
  type NodeTypes,
  type ReactFlowInstance,
} from "@xyflow/react";
import type { Link, Position, Section, Snapshot } from "../api";
import { NODE_HEIGHT, NODE_WIDTH, countFittingTags, placeSections } from "../layout";
import { WarningBadge } from "./Issues";
import { Tags } from "./Tags";

type SectionNode = Node<{ section: Section }, "section">;
/** `labelAt` is how far along the line the label sits, from 0 to 1. */
type LinkEdge = Edge<{ link: Link; bend: number; labelAt: number }, "link">;

/** Every problem inside a section, including its links and docs. */
export function countIssues(section: Section): number {
  return [section, ...section.links, ...section.docs].reduce((n, x) => n + x.issues.length, 0);
}

function SectionNodeView({ data: { section } }: NodeProps<SectionNode>) {
  const connecting = useConnection((c) => c.inProgress);
  return (
    <div className="node" style={{ width: NODE_WIDTH, height: NODE_HEIGHT }}>
      <div className="node-head">
        <span className="node-title">{section.title ?? section.id}</span>
        <WarningBadge count={countIssues(section)} />
      </div>
      <p className="node-summary">{section.summary ?? "No summary"}</p>
      <Tags tech={section.tech} limit={countFittingTags(section.tech)} />
      {/* While a link is being drawn, the whole node accepts it. */}
      <Handle
        type="target"
        position={Side.Left}
        isConnectableStart={false}
        className={connecting ? "drop-target active" : "drop-target"}
      />
      <Handle
        type="source"
        position={Side.Right}
        className="link-source"
        title="Drag to another section to link it"
      />
    </div>
  );
}

function center({ x, y }: Position): Position {
  return { x: x + NODE_WIDTH / 2, y: y + NODE_HEIGHT / 2 };
}

/** Links end this far from a node, because the handle on its right edge would hide the arrowhead. */
const ARROW_GAP = 8;

/** Where the line from the center of a node towards `to` is `gap` pixels outside the node. */
function border(from: Position, to: Position, gap = 0): Position {
  const dx = to.x - from.x;
  const dy = to.y - from.y;
  if (dx === 0 && dy === 0) return from;
  const scale =
    1 / Math.max(Math.abs(dx) / (NODE_WIDTH / 2 + gap), Math.abs(dy) / (NODE_HEIGHT / 2 + gap));
  return { x: from.x + dx * scale, y: from.y + dy * scale };
}

interface Curve {
  start: Position;
  control: Position;
  end: Position;
}

/** A curve between the borders of two nodes that bends `bend` pixels to one side. */
function curveBetween(from: Position, to: Position, bend: number): Curve {
  const a = center(from);
  const b = center(to);
  const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
  const control = {
    x: (a.x + b.x) / 2 - ((b.y - a.y) / length) * bend,
    y: (a.y + b.y) / 2 + ((b.x - a.x) / length) * bend,
  };
  return { start: border(a, control), control, end: border(b, control, ARROW_GAP) };
}

function pointOn({ start, control, end }: Curve, t: number): Position {
  const [p, q, r] = [(1 - t) ** 2, 2 * t * (1 - t), t ** 2];
  return {
    x: p * start.x + q * control.x + r * end.x,
    y: p * start.y + q * control.y + r * end.y,
  };
}

const CURVE_SAMPLES = Array.from({ length: 24 }, (_, i) => (i + 0.5) / 24);

/** The first of `bends` that doesn't run behind another node, or the first one if all of them do. */
function chooseBend(from: Position, to: Position, others: Position[], bends: number[]): number {
  const isFree = (bend: number) => {
    const curve = curveBetween(from, to, bend);
    return CURVE_SAMPLES.every((t) => {
      const { x, y } = pointOn(curve, t);
      return !others.some(
        (n) => x > n.x && x < n.x + NODE_WIDTH && y > n.y && y < n.y + NODE_HEIGHT,
      );
    });
  };
  return bends.find(isFree) ?? bends[0];
}

/** The spot closest to the middle of a curve where the label doesn't end up behind a node. */
function chooseLabelSpot(curve: Curve, label: string, nodes: Position[]): number {
  // Close enough to the rendered size of .edge-label, which never gets wider than 180 pixels.
  const halfWidth = Math.min(180, label.length * 6.5 + 12) / 2;
  const halfHeight = label.length * 6.5 > 168 ? 20 : 11;
  const isFree = (t: number) => {
    const { x, y } = pointOn(curve, t);
    return !nodes.some(
      (n) =>
        x + halfWidth > n.x &&
        x - halfWidth < n.x + NODE_WIDTH &&
        y + halfHeight > n.y &&
        y - halfHeight < n.y + NODE_HEIGHT,
    );
  };
  return [0.5, 0.42, 0.58, 0.34, 0.66, 0.26, 0.74, 0.18, 0.82].find(isFree) ?? 0.5;
}

function LinkEdgeView({ id, source, target, label, data }: EdgeProps<LinkEdge>) {
  const from = useInternalNode(source);
  const to = useInternalNode(target);
  if (!from || !to) return null;

  const curve = curveBetween(
    from.internals.positionAbsolute,
    to.internals.positionAbsolute,
    data?.bend ?? 0,
  );
  const { start, control, end } = curve;
  const labelSpot = pointOn(curve, data?.labelAt ?? 0.5);
  const angle = Math.atan2(end.y - control.y, end.x - control.x);
  return (
    <>
      <BaseEdge
        id={id}
        path={`M ${start.x},${start.y} Q ${control.x},${control.y} ${end.x},${end.y}`}
        interactionWidth={24}
      />
      <EdgeLabelRenderer>
        {label && (
          <div
            className="edge-label"
            style={{
              transform: `translate(-50%, -50%) translate(${labelSpot.x}px, ${labelSpot.y}px)`,
            }}
          >
            {label}
          </div>
        )}
        {/* Not an SVG marker, because labels are drawn on top of those. */}
        <div
          className="edge-arrow"
          style={{
            transform: `translate(${end.x}px, ${end.y}px) translate(-100%, -50%) rotate(${angle}rad)`,
          }}
        />
      </EdgeLabelRenderer>
    </>
  );
}

const FIT_VIEW: FitViewOptions = { maxZoom: 1, padding: "8%" };
const nodeTypes = { section: SectionNodeView } satisfies NodeTypes;
const edgeTypes = { link: LinkEdgeView } satisfies EdgeTypes;

function buildNodes(snapshot: Snapshot, selected: string | null): SectionNode[] {
  const positions = placeSections(snapshot);
  return snapshot.sections.map((section) => ({
    id: section.id,
    type: "section",
    position: positions[section.id],
    data: { section },
    className: section.id === selected ? "open" : undefined,
  }));
}

function buildEdges({ sections }: Snapshot, nodes: SectionNode[]): LinkEdge[] {
  const positions = new Map(nodes.map((n) => [n.id, n.position]));
  const pairs = new Set(sections.flatMap((s) => s.links.map((l) => `${s.id} ${l.to}`)));
  const drawn = new Map<string, number>();
  return sections.flatMap(({ id, links }) =>
    links.flatMap((link) => {
      // Links without a usable target are listed as warnings on the section.
      if (link.to === null || link.to === id) return [];
      const from = positions.get(id);
      const to = positions.get(link.to);
      if (!from || !to) return [];
      const pair = `${id} ${link.to}`;
      const repeat = drawn.get(pair) ?? 0;
      drawn.set(pair, repeat + 1);
      const others = nodes.filter((n) => n.id !== id && n.id !== link.to).map((n) => n.position);
      // Links between the same two sections, in either direction, bend apart from each other.
      const bends =
        pairs.has(`${link.to} ${id}`) || repeat > 0
          ? [1, 4, 7, 10].map((n) => (n + repeat) * 50)
          : [0, 150, -150, 300, -300, 450, -450];
      const bend = chooseBend(from, to, others, bends);
      const labelAt = chooseLabelSpot(
        curveBetween(from, to, bend),
        link.label ?? "",
        nodes.map((n) => n.position),
      );
      return {
        id: `${id}:${link.index}`,
        type: "link" as const,
        source: id,
        target: link.to,
        label: link.label ?? undefined,
        data: { link, bend, labelAt },
      };
    }),
  );
}

/** How far to move something at `start` so that it is inside `available` pixels with a margin. */
function shiftIntoView(start: number, size: number, available: number): number {
  const margin = 24;
  if (start < margin) return margin - start;
  return Math.min(0, available - margin - (start + size));
}

interface Props {
  snapshot: Snapshot;
  selected: string | null;
  onOpen: (section: string) => void;
  onMove: (positions: Record<string, Position>) => void;
  onConnect: (from: string, to: string) => void;
  onOpenLink: (from: string, link: Link) => void;
}

export function Diagram({ snapshot, selected, onOpen, onMove, onConnect, onOpenLink }: Props) {
  const [nodes, setNodes, onNodesChange] = useNodesState<SectionNode>(
    buildNodes(snapshot, selected),
  );
  const edges = useMemo(() => buildEdges(snapshot, nodes), [snapshot, nodes]);

  useEffect(() => setNodes(buildNodes(snapshot, selected)), [snapshot, selected, setNodes]);

  // Opening the panel narrows the diagram, and a new section can land outside it. Move the open
  // section into view.
  const container = useRef<HTMLDivElement>(null);
  const flow = useRef<ReactFlowInstance<SectionNode, LinkEdge> | null>(null);
  const openNode = nodes.find((n) => n.id === selected);
  const openIsPlaced = openNode !== undefined;
  useEffect(() => {
    if (!openNode || !flow.current || !container.current) return;
    const { clientWidth, clientHeight } = container.current;
    const { x, y, zoom } = flow.current.getViewport();
    const left = x + openNode.position.x * zoom;
    const top = y + openNode.position.y * zoom;
    const dx = shiftIntoView(left, NODE_WIDTH * zoom, clientWidth);
    const dy = shiftIntoView(top, NODE_HEIGHT * zoom, clientHeight);
    if (dx !== 0 || dy !== 0) {
      void flow.current.setViewport({ x: x + dx, y: y + dy, zoom }, { duration: 200 });
    }
    // Only when another section is opened, not while nodes are being dragged.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selected, openIsPlaced]);

  return (
    <ReactFlow
      ref={container}
      onInit={(instance) => {
        flow.current = instance;
      }}
      nodes={nodes}
      edges={edges}
      nodeTypes={nodeTypes}
      edgeTypes={edgeTypes}
      onNodesChange={onNodesChange}
      onNodeClick={(_, node) => onOpen(node.id)}
      // Save every position, so that moving one node never makes the others jump later.
      onNodeDragStop={(_, __, dragged) => {
        const moved = new Map(dragged.map((n) => [n.id, n.position]));
        const positions = nodes.map((n) => {
          const { x, y } = moved.get(n.id) ?? n.position;
          return [n.id, { x: Math.round(x), y: Math.round(y) }];
        });
        onMove(Object.fromEntries(positions));
      }}
      onConnect={({ source, target }) => onConnect(source, target)}
      isValidConnection={({ source, target }) => source !== target}
      onEdgeClick={(_, edge) => edge.data && onOpenLink(edge.source, edge.data.link)}
      deleteKeyCode={null}
      minZoom={0.1}
      fitView
      fitViewOptions={FIT_VIEW}
    >
      <Background />
      <Controls showInteractive={false} fitViewOptions={FIT_VIEW} />
    </ReactFlow>
  );
}
