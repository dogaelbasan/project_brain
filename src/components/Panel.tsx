import { useEffect, useState } from "react";
import {
  api,
  toApiError,
  type Doc,
  type FileRef,
  type FileView,
  type Link,
  type Project,
  type Section,
  type Snapshot,
} from "../api";
import { Editor } from "./Editor";
import { Issues, WarningBadge } from "./Issues";
import { MarkdownView } from "./MarkdownView";
import { Tags } from "./Tags";

export type EditMode = "text" | "details" | null;

export interface PanelActions {
  open: (file: FileRef) => void;
  close: () => void;
  setEditing: (mode: EditMode) => void;
  setDirty: (dirty: boolean) => void;
  /** Runs a change, shows the resulting project and rejects if the change fails. */
  change: (run: () => Promise<Project>) => Promise<void>;
  repairIndex: () => void;
  repairDocs: (section: string) => void;
  renameSection: (section: Section) => void;
  deleteSection: (section: Section) => void;
  addLink: (section: Section) => void;
  openLink: (from: string, link: Link) => void;
  createDoc: (section: Section) => void;
  renameDoc: (section: Section, doc: Doc) => void;
  deleteDoc: (section: Section, doc: Doc) => void;
}

interface Props {
  file: FileRef;
  editing: EditMode;
  snapshot: Snapshot;
  actions: PanelActions;
}

export function Panel({ file, editing, snapshot, actions }: Props) {
  const section =
    file.kind === "brain" ? undefined : snapshot.sections.find((s) => s.id === file.section);
  const doc = file.kind === "doc" ? section?.docs.find((d) => d.name === file.doc) : undefined;

  const gone = (file.kind !== "brain" && !section) || (file.kind === "doc" && !doc);
  const usable = file.kind === "brain" || (section?.usable && (doc?.usable ?? true));

  return (
    <aside className="panel">
      <header>
        <div className="panel-title">
          {file.kind === "brain" && <h1>BRAIN.md</h1>}
          {file.kind === "section" && (
            <>
              <h1>{section?.title ?? file.section}</h1>
              <code>{file.section}</code>
            </>
          )}
          {file.kind === "doc" && (
            <>
              <button
                className="back"
                onClick={() => actions.open({ kind: "section", section: file.section })}
              >
                ← {section?.title ?? file.section}
              </button>
              <h1>{doc?.title ?? file.doc}</h1>
              <code>{file.doc}.md</code>
            </>
          )}
        </div>
        <button onClick={actions.close} aria-label="Close panel">
          ✕
        </button>
      </header>

      {gone && editing === null ? (
        <p className="muted">This file is no longer in the project.</p>
      ) : editing !== null ? (
        <Editor
          key={`${JSON.stringify(file)} ${editing}`}
          file={file}
          mode={editing}
          snapshot={snapshot}
          onDirty={actions.setDirty}
          onSave={actions.change}
          onDone={() => actions.setEditing(null)}
        />
      ) : (
        // The key gives each file its own scroll position, so that it opens at the top.
        <div className="panel-body" key={JSON.stringify(file)}>
          {usable && (
            <div className="actions">
              {(file.kind !== "brain" || snapshot.brain.exists) && (
                <button onClick={() => actions.setEditing("text")}>Edit file</button>
              )}
              {file.kind !== "brain" && (
                <button onClick={() => actions.setEditing("details")}>
                  {file.kind === "section" ? "Edit details" : "Edit title and summary"}
                </button>
              )}
              {file.kind === "section" && section && (
                <>
                  <button onClick={() => actions.renameSection(section)}>Rename id</button>
                  <button className="danger" onClick={() => actions.deleteSection(section)}>
                    Delete
                  </button>
                </>
              )}
              {file.kind === "doc" && section && doc && (
                <>
                  <button onClick={() => actions.renameDoc(section, doc)}>Rename file</button>
                  <button className="danger" onClick={() => actions.deleteDoc(section, doc)}>
                    Delete
                  </button>
                </>
              )}
            </div>
          )}

          {file.kind === "brain" && (
            <Issues issues={snapshot.brain.issues} onRepair={actions.repairIndex} canCreate />
          )}
          {file.kind === "section" && section && (
            <Issues
              issues={section.issues}
              onRepair={section.usable ? () => actions.repairDocs(section.id) : undefined}
            />
          )}
          {doc && <Issues issues={doc.issues} />}

          {file.kind !== "brain" && (
            <p className="summary">{(doc ?? section)?.summary ?? "No summary"}</p>
          )}
          {file.kind === "section" && section && (
            <>
              <Tags tech={section.tech} />
              <Paths paths={section.paths} />
            </>
          )}

          {usable && <Content file={file} snapshot={snapshot} onOpen={actions.open} />}
          {file.kind === "section" && section && (
            <>
              <Docs section={section} actions={actions} />
              <Links section={section} snapshot={snapshot} actions={actions} />
            </>
          )}
        </div>
      )}
    </aside>
  );
}

/** The rendered file. Read again whenever the project is, so it always matches the disk. */
function Content({
  file,
  snapshot,
  onOpen,
}: {
  file: FileRef;
  snapshot: Snapshot;
  onOpen: (file: FileRef) => void;
}) {
  const [view, setView] = useState<FileView | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    api.readFile(file).then(
      (loaded) => {
        if (!current) return;
        setView(loaded);
        setError(null);
      },
      (e) => {
        if (!current) return;
        const { kind, message } = toApiError(e);
        setView(null);
        // A missing file is already among the warnings.
        setError(kind === "notFound" ? null : message);
      },
    );
    return () => {
      current = false;
    };
  }, [file, snapshot]);

  if (error) return <p className="error">{error}</p>;
  return view && <MarkdownView text={view.body} file={file} snapshot={snapshot} onOpen={onOpen} />;
}

function Paths({ paths }: { paths: string[] }) {
  if (paths.length === 0) return null;
  return (
    <ul className="paths" aria-label="Code paths">
      {paths.map((path, i) => (
        <li key={i}>
          <code>{path}</code>
        </li>
      ))}
    </ul>
  );
}

function Docs({ section, actions }: { section: Section; actions: PanelActions }) {
  return (
    <section className="list">
      <div className="list-head">
        <h2>Detail docs</h2>
        {section.usable && <button onClick={() => actions.createDoc(section)}>New doc</button>}
      </div>
      {section.docs.length === 0 && <p className="muted">No detail docs yet.</p>}
      {section.docs.map((doc) => (
        <button
          key={doc.name}
          className="row"
          onClick={() => actions.open({ kind: "doc", section: section.id, doc: doc.name })}
        >
          <strong>{doc.title ?? doc.name}</strong> <WarningBadge count={doc.issues.length} />
          <span>{doc.summary ?? "No summary"}</span>
        </button>
      ))}
    </section>
  );
}

function Links({
  section,
  snapshot,
  actions,
}: {
  section: Section;
  snapshot: Snapshot;
  actions: PanelActions;
}) {
  const title = (id: string | null) =>
    snapshot.sections.find((s) => s.id === id)?.title ?? id ?? "No target";
  return (
    <section className="list">
      <div className="list-head">
        <h2>Links to other sections</h2>
        {section.usable && <button onClick={() => actions.addLink(section)}>Add link</button>}
      </div>
      {section.links.length === 0 && <p className="muted">No links yet.</p>}
      {section.links.map((link) => (
        <div key={link.index}>
          <button
            className="row"
            disabled={!section.usable}
            onClick={() => actions.openLink(section.id, link)}
          >
            <strong>→ {title(link.to)}</strong>
            <span>{link.label ?? "No label"}</span>
          </button>
          <Issues issues={link.issues} />
        </div>
      ))}
    </section>
  );
}
