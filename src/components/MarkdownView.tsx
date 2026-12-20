import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";
import type { FileRef, Snapshot } from "../api";

/** Finds the brain file a Markdown link in `from` points to, if there is one. */
function resolveLink(href: string, from: FileRef, snapshot: Snapshot): FileRef | null {
  const path = from.kind === "brain" ? [] : ["sections", from.section];
  for (const part of href.split("#")[0].split("/")) {
    if (part === "..") path.pop();
    else if (part !== "." && part !== "") path.push(part);
  }
  if (path.length === 1 && path[0] === "BRAIN.md") return { kind: "brain" };
  const [root, id, file] = path;
  if (path.length !== 3 || root !== "sections") return null;
  const section = snapshot.sections.find((s) => s.id === id);
  if (!section) return null;
  if (file === "SECTION.md") return { kind: "section", section: id };
  const doc = section.docs.find((d) => `${d.name}.md` === file);
  return doc ? { kind: "doc", section: id, doc: doc.name } : null;
}

interface Props {
  text: string;
  file: FileRef;
  snapshot: Snapshot;
  onOpen: (file: FileRef) => void;
}

export function MarkdownView({ text, file, snapshot, onOpen }: Props) {
  return (
    <div className="markdown">
      <Markdown
        remarkPlugins={[remarkGfm]}
        skipHtml
        components={{
          // A normal link would navigate the app window away. Links between brain files open in the
          // app; others show their address on hover.
          a({ href, children }) {
            const target = href && !href.startsWith("#") ? resolveLink(href, file, snapshot) : null;
            if (!target) return <span title={href}>{children}</span>;
            return (
              <a
                href={href}
                onClick={(e) => {
                  e.preventDefault();
                  onOpen(target);
                }}
              >
                {children}
              </a>
            );
          },
          img: ({ alt, src }) => (
            <span title={String(src ?? "")}>[image: {alt || "untitled"}]</span>
          ),
        }}
      >
        {text}
      </Markdown>
    </div>
  );
}
