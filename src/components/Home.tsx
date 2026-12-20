import { useCallback, useEffect, useState } from "react";
import { api, type SavedProject } from "../api";
import type { DialogSpec } from "./FormDialog";

interface Props {
  onNew: () => void;
  onOpen: (path: string) => void;
  /** Shows the message of a failed action. */
  report: (action: Promise<void>) => void;
  /** Opens a dialog. */
  ask: (spec: DialogSpec) => void;
}

/** The first screen: all saved projects, and a button to add one. */
export function Home({ onNew, onOpen, report, ask }: Props) {
  const [projects, setProjects] = useState<SavedProject[] | null>(null);
  const load = useCallback(() => api.savedProjects().then(setProjects), []);
  useEffect(() => report(load()), [load, report]);

  return (
    <main className="home">
      <header>
        <h1>Projects</h1>
        <button className="primary" onClick={onNew}>
          New project
        </button>
      </header>
      {projects?.length === 0 && (
        <p className="muted">
          No projects yet. Choose the folder of a software project with New project. If it has no
          project_brain folder yet, the app helps you to create one.
        </p>
      )}
      <ul className="cards">
        {projects?.map((project) => (
          <Card
            key={project.path}
            project={project}
            onOpen={() => onOpen(project.path)}
            onRemove={() =>
              ask({
                title: `Remove ${project.name} from the list?`,
                message: `This only removes the project from this list. No files are deleted: the folder ${project.path} stays as it is, and you can add it again with New project.`,
                submit: "Remove from list",
                onSubmit: () => api.removeProject(project.path).then(load),
              })
            }
          />
        ))}
      </ul>
    </main>
  );
}

function Card({
  project: { name, path, missing },
  onOpen,
  onRemove,
}: {
  project: SavedProject;
  onOpen: () => void;
  onRemove: () => void;
}) {
  // Each card loads its own number, so that one folder the app can't read doesn't hold up the rest.
  const [sections, setSections] = useState("…");
  useEffect(() => {
    if (missing) return;
    let current = true;
    api.countSections(path).then(
      (count) => {
        if (!current) return;
        if (count === null) setSections("No brain yet");
        else setSections(count === 1 ? "1 section" : `${count} sections`);
      },
      () => current && setSections("Can't be read"),
    );
    return () => {
      current = false;
    };
  }, [path, missing]);

  return (
    <li className={missing ? "card missing" : "card"}>
      <button className="card-main" disabled={missing} onClick={onOpen}>
        <strong>{name}</strong>
        <span className="card-path" title={path}>
          {path}
        </span>
        <span className="card-state">{missing ? "Folder not found" : sections}</span>
      </button>
      <button
        className="card-remove"
        onClick={onRemove}
        aria-label={`Remove ${name} from the list`}
        title="Remove from the list"
      >
        {missing ? "Remove" : "✕"}
      </button>
    </li>
  );
}
