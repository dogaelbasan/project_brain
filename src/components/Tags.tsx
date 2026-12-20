import { NODE_WIDTH } from "../links";

/**
 * How many tags fit into the two rows of a node. The estimated widths are a little larger than what
 * .tag renders, because a tag that doesn't fit after all would be cut off.
 */
export function countFittingTags(tech: string[]): number {
  const gap = 4;
  const available = NODE_WIDTH - 26;
  const width = (text: string) => Math.min(available, text.length * 7 + 14);
  const fits = (tags: string[]) => {
    let rows = 1;
    let used = 0;
    for (const tag of tags) {
      if (used > 0 && used + gap + width(tag) > available) {
        rows += 1;
        used = 0;
      }
      used += (used > 0 ? gap : 0) + width(tag);
    }
    return rows <= 2;
  };
  if (fits(tech)) return tech.length;
  let count = tech.length - 1;
  while (count > 0 && !fits([...tech.slice(0, count), `+${tech.length - count}`])) count -= 1;
  return count;
}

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
