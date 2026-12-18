import type { Issue } from "../api";

const REPAIRABLE = new Set(["markers", "stale"]);

interface Props {
  issues: Issue[];
  /** Called for problems with a generated list. */
  onRepair?: () => void;
  /** Whether a missing file can be repaired too. True for BRAIN.md only. */
  canCreate?: boolean;
}

export function Issues({ issues, onRepair, canCreate = false }: Props) {
  if (issues.length === 0) return null;
  return (
    <ul className="issues">
      {issues.map((issue, i) => (
        <li key={i}>
          <span className="issue-text">{issue.message}</span>
          {onRepair &&
            (REPAIRABLE.has(issue.code) || (canCreate && issue.code === "missingFile")) && (
              <button onClick={onRepair}>Repair</button>
            )}
        </li>
      ))}
    </ul>
  );
}

export function WarningBadge({ count }: { count: number }) {
  if (count === 0) return null;
  const label = count === 1 ? "1 warning" : `${count} warnings`;
  return (
    <span className="badge" title={label} aria-label={label}>
      ⚠ {count}
    </span>
  );
}
