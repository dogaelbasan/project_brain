import { useEffect, useState } from "react";
import { api, type RecentProject } from "../api";

interface Props {
  onPick: () => void;
  onOpenRecent: (path: string) => void;
}

export function Start({ onPick, onOpenRecent }: Props) {
  const [recent, setRecent] = useState<RecentProject[]>([]);
  useEffect(() => {
    api.recentProjects().then(setRecent, () => setRecent([]));
  }, []);

  return (
    <main className="start">
      <h1>project_brain</h1>
      <p>Open a software project to see its project_brain folder as a diagram.</p>
      <button className="primary" onClick={onPick}>
        Open project folder…
      </button>
      {recent.length > 0 && (
        <section className="list">
          <h2>Recent projects</h2>
          {recent.map((project) => (
            <button key={project.path} className="row" onClick={() => onOpenRecent(project.path)}>
              <strong>{project.name}</strong>
              <span>{project.path}</span>
            </button>
          ))}
        </section>
      )}
    </main>
  );
}

export function NoBrain({ name }: { name: string }) {
  return (
    <main className="start">
      <h1>{name} has no project_brain folder yet</h1>
      <p>Your own coding agent creates it. The app only shows and edits the result.</p>
      <ol>
        <li>
          Copy <code>BRAIN_SETUP.md</code> from the project_brain repository into the root folder of{" "}
          {name}.
        </li>
        <li>
          Tell your agent, for example Claude Code, Cursor or Codex:{" "}
          <q>Read BRAIN_SETUP.md and follow it.</q>
        </li>
        <li>When the agent is done, press Reload.</li>
      </ol>
    </main>
  );
}
