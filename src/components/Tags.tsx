/** Technology names as small tags. `limit` cuts the list short and shows how many are left. */
export function Tags({ tech, limit = tech.length }: { tech: string[]; limit?: number }) {
  if (tech.length === 0) return null;
  return (
    <ul className="tags" title={limit < tech.length ? tech.join(", ") : undefined}>
      {tech.slice(0, limit).map((name, i) => (
        <li key={i} className="tag">
          {name}
        </li>
      ))}
      {limit < tech.length && <li className="tag">+{tech.length - limit}</li>}
    </ul>
  );
}
