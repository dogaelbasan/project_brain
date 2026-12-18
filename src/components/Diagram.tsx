import { useEffect, useMemo } from "react";
import {
  Background,
  BaseEdge,
  Controls,
  EdgeLabelRenderer,
  Handle,
  MarkerType,
  Position as Side,
  ReactFlow,
  useConnection,
  useInternalNode,
  useNodesState,
  type Edge,
  type EdgeProps,
  type EdgeTypes,
  type InternalNode,
  type Node,
  type NodeProps,
  type NodeTypes,
} from "@xyflow/react";
import type { Link, Position, Section, Snapshot } from "../api";
import { NODE_HEIGHT, NODE_WIDTH, placeSections } from "../layout";
import { WarningBadge } from "./Issues";

type SectionNode = Node<{ section: Section }, "section">;
type LinkEdge = Edge<{ link: Link; bend: number }, "link">;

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

function center(node: InternalNode): Position {
  const { x, y } = node.internals.positionAbsolute;
  return { x: x + NODE_WIDTH / 2, y: y + NODE_HEIGHT / 2 };
}

/** Where the line from the center of a node towards `to` leaves the node. */
function border(from: Position, to: Position): Position {
  const dx = to.x - from.x;
  const dy = to.y - from.y;
  if (dx === 0 && dy === 0) return from;
  const scale = 1 / Math.max(Math.abs(dx) / (NODE_WIDTH / 2), Math.abs(dy) / (NODE_HEIGHT / 2));
  return { x: from.x + dx * scale, y: from.y + dy * scale };
}

/** A line between the nearest borders of two nodes, bent so that links between the same two
 * sections stay apart. */
function LinkEdgeView({ id, source, target, label, data, markerEnd }: EdgeProps<LinkEdge>) {
  const from = useInternalNode(source);
  const to = useInternalNode(target);
  if (!from || !to) return null;

  const a = center(from);
  const b = center(to);
  const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
  const bend = data?.bend ?? 0;
  const control = {
    x: (a.x + b.x) / 2 - ((b.y - a.y) / length) * bend,
    y: (a.y + b.y) / 2 + ((b.x - a.x) / length) * bend,
  };
  const start = border(a, control);
  const end = border(b, control);
  const middle = {
    x: start.x / 4 + control.x / 2 + end.x / 4,
    y: start.y / 4 + control.y / 2 + end.y / 4,
  };
  return (
    <>
      <BaseEdge
        id={id}
        path={`M ${start.x},${start.y} Q ${control.x},${control.y} ${end.x},${end.y}`}
        markerEnd={markerEnd}
        interactionWidth={24}
      />
      {label && (
        <EdgeLabelRenderer>
          <div
            className="edge-label"
            style={{
              transform: `translate(-50%, -50%) translate(${middle.x}px, ${middle.y}px)`,
            }}
          >
            {label}
          </div>
        </EdgeLabelRenderer>
      )}
    </>
  );
}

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

function buildEdges({ sections }: Snapshot): LinkEdge[] {
  const ids = new Set(sections.map((s) => s.id));
  const pairs = new Set(sections.flatMap((s) => s.links.map((l) => `${s.id} ${l.to}`)));
  const drawn = new Map<string, number>();
  return sections.flatMap(({ id, links }) =>
    links.flatMap((link) => {
      // Links without a usable target are listed as warnings on the section.
      if (link.to === null || link.to === id || !ids.has(link.to)) return [];
      const pair = `${id} ${link.to}`;
      const repeat = drawn.get(pair) ?? 0;
      drawn.set(pair, repeat + 1);
      const bend = (pairs.has(`${link.to} ${id}`) ? 50 : 0) + repeat * 50;
      return {
        id: `${id}:${link.index}`,
        type: "link" as const,
        source: id,
        target: link.to,
        label: link.label ?? undefined,
        markerEnd: { type: MarkerType.ArrowClosed, width: 18, height: 18 },
        data: { link, bend },
      };
    }),
  );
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
  const edges = useMemo(() => buildEdges(snapshot), [snapshot]);

  useEffect(() => setNodes(buildNodes(snapshot, selected)), [snapshot, selected, setNodes]);

  return (
    <ReactFlow
      nodes={nodes}
      edges={edges}
      nodeTypes={nodeTypes}
      edgeTypes={edgeTypes}
      onNodesChange={onNodesChange}
      onNodeClick={(_, node) => onOpen(node.id)}
      // Save every position, so that moving one node never makes the others jump later.
      onNodeDragStop={(_, __, dragged) => {
        const moved = new Map(dragged.map((n) => [n.id, n.position]));
        onMove(Object.fromEntries(nodes.map((n) => [n.id, moved.get(n.id) ?? n.position])));
      }}
      onConnect={({ source, target }) => onConnect(source, target)}
      isValidConnection={({ source, target }) => source !== target}
      onEdgeClick={(_, edge) => edge.data && onOpenLink(edge.source, edge.data.link)}
      deleteKeyCode={null}
      minZoom={0.1}
      fitView
      fitViewOptions={{ maxZoom: 1, padding: 0.15 }}
    >
      <Background />
      <Controls showInteractive={false} />
    </ReactFlow>
  );
}
