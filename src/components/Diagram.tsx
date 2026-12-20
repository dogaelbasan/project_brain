import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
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
import type { Size } from "../arrange";
import { drawableLinks, placeSections } from "../layout";
import { NODE_HEIGHT, NODE_WIDTH, curveBetween, pointOn, routeLinks, type Route } from "../links";
import { WarningBadge } from "./Issues";
import { Tags, countFittingTags } from "./Tags";

type SectionNode = Node<{ section: Section }, "section">;
type LinkEdge = Edge<{ link: Link; route: Route }, "link">;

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

function LinkEdgeView({ id, source, target, label, data }: EdgeProps<LinkEdge>) {
  const from = useInternalNode(source);
  const to = useInternalNode(target);
  if (!from || !to) return null;

  const curve = curveBetween(
    from.internals.positionAbsolute,
    to.internals.positionAbsolute,
    data?.route.bend ?? 0,
  );
  const { start, control, end } = curve;
  const labelSpot = pointOn(curve, data?.route.labelAt ?? 0.5);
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

function buildNodes(
  { sections }: Snapshot,
  positions: Map<string, Position>,
  selected: string | null,
): SectionNode[] {
  return sections.map((section) => ({
    id: section.id,
    type: "section",
    position: positions.get(section.id)!,
    data: { section },
    className: section.id === selected ? "open" : undefined,
  }));
}

function positionsOf(nodes: SectionNode[]): Map<string, Position> {
  return new Map(nodes.map((n) => [n.id, n.position]));
}

function buildEdges({ sections }: Snapshot, nodes: SectionNode[]): LinkEdge[] {
  const positions = positionsOf(nodes);
  // For a moment after a change, the nodes are still those of the snapshot before it.
  const links = drawableLinks(sections).filter((l) => positions.has(l.from) && positions.has(l.to));
  const routes = routeLinks(links, positions);
  return links.map(({ from, to, label, link }, i) => ({
    id: `${from}:${link.index}`,
    type: "link" as const,
    source: from,
    target: to,
    label: label || undefined,
    data: { link, route: routes[i] },
  }));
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

/** Measures the space for the diagram first, because the arrangement of the sections depends on it. */
export function Diagram(props: Props) {
  const box = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<Size | null>(null);
  useLayoutEffect(() => {
    if (box.current) setSize({ width: box.current.clientWidth, height: box.current.clientHeight });
  }, []);
  return (
    <div ref={box} className="canvas">
      {size && <Flow {...props} size={size} />}
    </div>
  );
}

function Flow({
  snapshot,
  selected,
  onOpen,
  onMove,
  onConnect,
  onOpenLink,
  size,
}: Props & { size: Size }) {
  // Sections are arranged once, when the project is opened. After that they stay where they are.
  const [first] = useState(() =>
    buildNodes(snapshot, placeSections(snapshot, new Map(), size), selected),
  );
  const [nodes, setNodes, onNodesChange] = useNodesState<SectionNode>(first);
  const edges = useMemo(() => buildEdges(snapshot, nodes), [snapshot, nodes]);

  useEffect(
    () =>
      setNodes((shown) =>
        buildNodes(snapshot, placeSections(snapshot, positionsOf(shown), size), selected),
      ),
    [snapshot, selected, size, setNodes],
  );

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
