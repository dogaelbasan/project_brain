import { useCallback, useEffect, useState } from "react";
import { api, toApiError, type FileRef, type Project, type Snapshot } from "../api";
import { MarkdownView } from "./MarkdownView";

interface Draft {
  text: string;
  title: string;
  summary: string;
  /** One entry per line. */
  tech: string;
  paths: string;
}

const EMPTY: Draft = { text: "", title: "", summary: "", tech: "", paths: "" };

interface Props {
  file: FileRef;
  /** `text` edits the whole file, `details` only the frontmatter values that have a field here. */
  mode: "text" | "details";
  snapshot: Snapshot;
  onDirty: (dirty: boolean) => void;
  /** Runs a change and shows the resulting project. */
  onSave: (change: () => Promise<Project>) => Promise<void>;
  onDone: () => void;
}

export function Editor({ file, mode, snapshot, onDirty, onSave, onDone }: Props) {
  // What the file looked like when editing started. Saving over a newer version is a conflict.
  const [base, setBase] = useState<(Draft & { content: string }) | null>(null);
  const [draft, setDraft] = useState<Draft>(EMPTY);
  const [preview, setPreview] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [conflict, setConflict] = useState(false);
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const { content, title, summary, tech, paths } = await api.readFile(file);
      const loaded = {
        text: content,
        title: title ?? "",
        summary: summary ?? "",
        tech: tech.join("\n"),
        paths: paths.join("\n"),
      };
      setBase({ ...loaded, content });
      setDraft(loaded);
      setPreview(null);
      setConflict(false);
      setError(null);
    } catch (e) {
      setError(toApiError(e).message);
    }
  }, [file]);

  // The state is set after the file has been read, not while the effect runs.
  // eslint-disable-next-line react-hooks/set-state-in-effect
  useEffect(() => void load(), [load]);

  const dirty =
    base !== null &&
    (mode === "text"
      ? draft.text !== base.text
      : (["title", "summary", "tech", "paths"] as const).some((key) => draft[key] !== base[key]));
  useEffect(() => {
    onDirty(dirty);
    return () => onDirty(false);
  }, [dirty, onDirty]);

  async function save(overwrite: boolean) {
    if (base === null) return;
    const expected = overwrite ? null : base.content;
    const list = (text: string) => (file.kind === "section" ? text.split("\n") : null);
    setBusy(true);
    setError(null);
    try {
      await onSave(() =>
        mode === "text"
          ? api.saveFile(file, draft.text, expected)
          : api.updateFields(
              file,
              {
                title: draft.title,
                summary: draft.summary,
                tech: list(draft.tech),
                paths: list(draft.paths),
              },
              expected,
            ),
      );
      onDone();
    } catch (e) {
      const { kind, message } = toApiError(e);
      setConflict(kind === "conflict");
      setError(message);
      setBusy(false);
    }
  }

  if (base === null) {
    return error ? <p className="error">{error}</p> : null;
  }

  return (
    <form
      className="editor"
      onSubmit={(e) => {
        e.preventDefault();
        void save(false);
      }}
    >
      {mode === "details" ? (
        <>
          <label>
            <span>Title</span>
            <input
              value={draft.title}
              required
              autoFocus
              onChange={(e) => setDraft({ ...draft, title: e.target.value })}
            />
          </label>
          <label>
            <span>Summary</span>
            <textarea
              className="summary-input"
              value={draft.summary}
              required
              onChange={(e) => setDraft({ ...draft, summary: e.target.value })}
            />
            <small>One sentence that tells an agent whether to open this file.</small>
          </label>
          {file.kind === "section" && (
            <>
              <label>
                <span>Tech</span>
                <textarea
                  className="list-input"
                  value={draft.tech}
                  onChange={(e) => setDraft({ ...draft, tech: e.target.value })}
                />
                <small>Technologies used here, such as PostgreSQL. One per line.</small>
              </label>
              <label>
                <span>Paths</span>
                <textarea
                  className="list-input"
                  value={draft.paths}
                  spellCheck={false}
                  autoCorrect="off"
                  autoCapitalize="off"
                  onChange={(e) => setDraft({ ...draft, paths: e.target.value })}
                />
                <small>Code this section covers, relative to the project root. One per line.</small>
              </label>
            </>
          )}
        </>
      ) : (
        <>
          <div className="tabs">
            <button type="button" aria-pressed={preview === null} onClick={() => setPreview(null)}>
              Write
            </button>
            <button
              type="button"
              aria-pressed={preview !== null}
              onClick={async () => setPreview(await api.previewBody(file, draft.text))}
            >
              Preview
            </button>
          </div>
          {preview === null ? (
            <textarea
              className="raw"
              value={draft.text}
              aria-label="File content"
              spellCheck={false}
              autoCorrect="off"
              autoCapitalize="off"
              autoFocus
              onChange={(e) => setDraft({ ...draft, text: e.target.value })}
            />
          ) : (
            <div className="preview">
              <MarkdownView text={preview} file={file} snapshot={snapshot} onOpen={() => {}} />
            </div>
          )}
        </>
      )}

      {error && (
        <div className="error" role="alert">
          <p>{error}</p>
          {conflict && (
            <>
              <p>Your changes are not saved. Load the version on disk, or replace it with yours.</p>
              <button type="button" onClick={() => void load()}>
                Discard mine and load it
              </button>{" "}
              <button type="button" className="danger" onClick={() => void save(true)}>
                Overwrite it
              </button>
            </>
          )}
        </div>
      )}

      <div className="editor-actions">
        <button type="submit" className="primary" disabled={!dirty || busy}>
          Save
        </button>
        <button type="button" onClick={onDone}>
          {dirty ? "Discard changes" : "Close editor"}
        </button>
      </div>
    </form>
  );
}
