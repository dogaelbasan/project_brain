import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, toApiError, type FileRef, type Project, type Section } from "./api";
import { Diagram } from "./components/Diagram";
import { FormDialog, type DialogSpec, type Field } from "./components/FormDialog";
import { Home } from "./components/Home";
import { WarningBadge } from "./components/Issues";
import { Panel, type EditMode, type PanelActions } from "./components/Panel";
import { Setup } from "./components/Setup";

const NAME_HINT = "Lowercase letters and digits, separated by single hyphens.";
const SUMMARY_HINT = "One sentence that tells an agent whether to open this file.";

const newItemFields = (name: Field): Field[] => [
  name,
  { name: "title", label: "Title" },
  { name: "summary", label: "Summary", hint: SUMMARY_HINT },
];

export default function App() {
  const [project, setProject] = useState<Project | null>(null);
  const [open, setOpen] = useState<{ file: FileRef; editing: EditMode } | null>(null);
  const [dialog, setDialog] = useState<{ key: number; spec: DialogSpec } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const dirty = useRef(false);
  const dialogKey = useRef(0);

  const ask = useCallback((spec: DialogSpec) => {
    dialogKey.current += 1;
    setDialog({ key: dialogKey.current, spec });
  }, []);

  /** Runs `action` right away, or after confirming that unsaved changes can go. */
  const guard = useCallback(
    (action: () => void) => {
      if (!dirty.current) return action();
      ask({
        title: "Discard unsaved changes?",
        message: "The file you are editing has changes that are not saved.",
        submit: "Discard changes",
        danger: true,
        onSubmit: async () => {
          dirty.current = false;
          setOpen((o) => o && { ...o, editing: null });
          // After this dialog has closed, because the action may open another one.
          setTimeout(action);
        },
      });
    },
    [ask],
  );

  useEffect(() => {
    const appWindow = getCurrentWindow();
    const listening = appWindow.onCloseRequested((event) => {
      if (!dirty.current) return;
      event.preventDefault();
      guard(() => void appWindow.destroy());
    });
    return () => void listening.then((stop) => stop());
  }, [guard]);

  const change = useCallback(async (run: () => Promise<Project>) => {
    try {
      setProject(await run());
      setError(null);
    } catch (e) {
      // The change may have been made in part, so show what is on disk now.
      await api.reload().then(setProject, () => {});
      throw e;
    }
  }, []);

  const report = useCallback((action: Promise<void>) => {
    action.catch((e) => setError(toApiError(e).message));
  }, []);

  const show = (loaded: Project | null) => {
    setProject(loaded);
    setOpen(null);
    setError(null);
  };

  const newProject = async () => {
    const loaded = await api.newProject();
    if (!loaded) return;
    show(loaded);
    if (loaded.setup !== "different") return;
    ask({
      title: "Replace BRAIN_SETUP.md?",
      message:
        "This folder already has a file with that name, and it is not the same as the one that comes with the app. Replacing it can't be undone here.",
      submit: "Replace file",
      danger: true,
      onSubmit: async () => setProject(await api.replaceSetupFile()),
    });
  };

  /** Looks for a brain again. The diagram replaces the setup screen as soon as there is one. */
  const checkAgain = () => {
    const reload = change(api.reload);
    report(reload);
    return reload;
  };

  const snapshot = project?.snapshot ?? null;

  const actions = useMemo<PanelActions>(() => {
    const show = (file: FileRef) => setOpen({ file, editing: null });
    const showSection = (section: string) => show({ kind: "section", section });
    return {
      open: (file) => guard(() => show(file)),
      close: () => guard(() => setOpen(null)),
      setEditing: (editing) => setOpen((o) => o && { ...o, editing }),
      setDirty: (value) => {
        dirty.current = value;
      },
      change,
      repairIndex: () => report(change(api.repairIndex)),
      repairDocs: (section) => report(change(() => api.repairDocs(section))),

      renameSection: ({ id }) =>
        ask({
          title: "Rename section",
          message:
            "This renames the folder and updates every link to the section. Paths written in Markdown text stay as they are.",
          fields: [{ name: "id", label: "Section id", value: id, hint: NAME_HINT }],
          submit: "Rename",
          onSubmit: async (values) => {
            await change(() => api.renameSection(id, values.id));
            showSection(values.id);
          },
        }),
      deleteSection: ({ id, title }) => {
        const incoming = (snapshot?.sections ?? []).flatMap((s) =>
          s.links
            .filter((l) => s.id !== id && l.to === id)
            .map((l) => (s.title ?? s.id) + (l.label ? `: ${l.label}` : "")),
        );
        ask({
          title: `Delete ${title ?? id}?`,
          message:
            `This deletes the folder sections/${id} and everything in it. It can't be undone here.` +
            (incoming.length > 0 ? " These links from other sections are removed too:" : ""),
          items: incoming,
          submit: "Delete section",
          danger: true,
          onSubmit: async () => {
            await change(() => api.deleteSection(id));
            setOpen(null);
          },
        });
      },
      addLink: ({ id, links }) => {
        const taken = new Set([id, ...links.map((l) => l.to)]);
        const options = (snapshot?.sections ?? [])
          .filter((s) => s.usable && !taken.has(s.id))
          .map((s) => ({ value: s.id, label: s.title ?? s.id }));
        if (options.length === 0) {
          setError("There is no other section left to link to.");
          return;
        }
        ask({
          title: "Add link",
          fields: [
            { name: "to", label: "To", options },
            { name: "label", label: "Label", optional: true },
          ],
          submit: "Add link",
          onSubmit: ({ to, label }) => change(() => api.addLink(id, to, label)),
        });
      },
      openLink: (from, link) =>
        guard(() =>
          ask({
            title: `Link from ${from} to ${link.to ?? "nothing"}`,
            fields: [{ name: "label", label: "Label", value: link.label ?? "", optional: true }],
            submit: "Save label",
            onSubmit: ({ label }) => change(() => api.relabelLink(from, link, label)),
            extra: { label: "Remove link", run: () => change(() => api.removeLink(from, link)) },
          }),
        ),

      createDoc: ({ id }) =>
        ask({
          title: "New detail doc",
          fields: newItemFields({ name: "name", label: "File name without .md", hint: NAME_HINT }),
          submit: "Create doc",
          onSubmit: async ({ name, title, summary }) => {
            await change(() => api.createDoc(id, name, title, summary));
            show({ kind: "doc", section: id, doc: name });
          },
        }),
      renameDoc: ({ id }, { name }) =>
        ask({
          title: "Rename file",
          message: "The title of the doc stays the same.",
          fields: [{ name: "name", label: "File name without .md", value: name, hint: NAME_HINT }],
          submit: "Rename",
          onSubmit: async (values) => {
            await change(() => api.renameDoc(id, name, values.name));
            show({ kind: "doc", section: id, doc: values.name });
          },
        }),
      deleteDoc: ({ id }, doc) =>
        ask({
          title: `Delete ${doc.title ?? doc.name}?`,
          message: `This deletes sections/${id}/${doc.name}.md. It can't be undone here.`,
          submit: "Delete doc",
          danger: true,
          onSubmit: async () => {
            await change(() => api.deleteDoc(id, doc.name));
            showSection(id);
          },
        }),
    };
  }, [ask, change, guard, report, snapshot]);

  const createSection = () =>
    guard(() =>
      ask({
        title: "New section",
        fields: newItemFields({ name: "id", label: "Section id", hint: NAME_HINT }),
        submit: "Create section",
        onSubmit: async ({ id, title, summary }) => {
          await change(() => api.createSection(id, title, summary));
          actions.open({ kind: "section", section: id });
        },
      }),
    );

  const connect = (from: string, to: string) =>
    guard(() =>
      ask({
        title: `Link ${titleOf(snapshot?.sections, from)} to ${titleOf(snapshot?.sections, to)}`,
        fields: [{ name: "label", label: "Label", optional: true }],
        submit: "Add link",
        onSubmit: ({ label }) => change(() => api.addLink(from, to, label)),
      }),
    );

  return (
    <div className="app">
      {project && (
        <nav className="toolbar">
          <button
            className="icon-button"
            onClick={() => guard(() => show(null))}
            aria-label="Back to projects"
            title="Back to projects"
          >
            <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
              <path d="M19 12H5M11 6l-6 6 6 6" />
            </svg>
          </button>
          <h1 className="toolbar-title" title={project.path}>
            {project.name}
          </h1>
          {snapshot && (
            <div className="toolbar-actions">
              <button onClick={() => actions.open({ kind: "brain" })}>
                BRAIN.md <WarningBadge count={snapshot.brain.issues.length} />
              </button>
              <button onClick={createSection}>New section</button>
              {/* An editor with unsaved changes keeps them. */}
              <button onClick={() => report(change(api.reload))}>Reload</button>
            </div>
          )}
        </nav>
      )}

      {error && (
        <div className="banner" role="alert">
          <span>{error}</span>
          <button onClick={() => setError(null)}>Dismiss</button>
        </div>
      )}
      {snapshot?.layoutIssues.map((issue) => (
        <div key={issue.message} className="banner warning">
          {issue.message}
        </div>
      ))}

      {!project && (
        <Home
          onNew={() => report(newProject())}
          onOpen={(path) => report(api.openProject(path).then(show))}
          report={report}
          ask={ask}
        />
      )}
      {project && !snapshot && <Setup project={project} onCheck={checkAgain} />}
      {project && snapshot && (
        <div className="workspace">
          <div className="diagram">
            <Diagram
              key={project.path}
              snapshot={snapshot}
              selected={open && open.file.kind !== "brain" ? open.file.section : null}
              onOpen={(section) => actions.open({ kind: "section", section })}
              onMove={(positions) => report(change(() => api.savePositions(positions)))}
              onConnect={connect}
              onOpenLink={actions.openLink}
            />
            {snapshot.sections.length === 0 && (
              <p className="empty">No sections yet. Create one with New section.</p>
            )}
          </div>
          {open && (
            <Panel file={open.file} editing={open.editing} snapshot={snapshot} actions={actions} />
          )}
        </div>
      )}

      {dialog && (
        <FormDialog
          key={dialog.key}
          spec={dialog.spec}
          onClose={() => setDialog((d) => (d?.key === dialog.key ? null : d))}
        />
      )}
    </div>
  );
}

function titleOf(sections: Section[] | undefined, id: string): string {
  return sections?.find((s) => s.id === id)?.title ?? id;
}
