import { useState } from "react";
import type { Project } from "../api";

const SENTENCE = "Read BRAIN_SETUP.md and follow it.";

/** Shown for a project without a brain: what to tell a coding agent so that it creates one. */
export function Setup({ project, onCheck }: { project: Project; onCheck: () => Promise<void> }) {
  const [copied, setCopied] = useState<"yes" | "failed" | null>(null);
  const [checked, setChecked] = useState(false);

  const copy = () =>
    navigator.clipboard.writeText(SENTENCE).then(
      () => setCopied("yes"),
      () => setCopied("failed"),
    );

  return (
    <main className="setup">
      <h1>{project.name} has no brain yet</h1>
      <p>
        Your own coding agent creates it, for example Claude Code, Cursor or Codex. The app only
        shows and edits the result.
      </p>
      {project.setup === "missing" ? (
        <p>
          The instructions for the agent, <code>BRAIN_SETUP.md</code>, are not in this folder. To
          copy them there, go back to your projects with the arrow at the top left, and choose the
          folder again with New project.
        </p>
      ) : (
        <>
          <p>
            The instructions for the agent are in <code>BRAIN_SETUP.md</code> in the project folder.
            {project.setup === "different" &&
              " This file is not the same as the one that comes with this version of the app."}
          </p>
          <p>Open the project in your agent and tell it:</p>
          <div className="sentence">
            <code>{SENTENCE}</code>
            <button onClick={() => void copy()}>{copied === "yes" ? "Copied" : "Copy"}</button>
          </div>
          {copied === "failed" && (
            <p className="error" role="alert">
              Copying didn't work. Select the sentence and copy it yourself.
            </p>
          )}
        </>
      )}
      <p>When the agent is done:</p>
      <button
        className="primary"
        onClick={() =>
          void onCheck().then(
            () => setChecked(true),
            () => setChecked(false),
          )
        }
      >
        Check again
      </button>
      {checked && (
        <p className="muted" role="status">
          There is no <code>project_brain</code> folder in {project.path} yet.
        </p>
      )}
    </main>
  );
}
