// The parts, as the design file nests them. One row is in the tab order at a time; the arrows move.
import type { Drawing } from '../engine/types';
import { Icon, iconFor } from '../icons';

export function PartsTree(props: {
  drawing: Drawing;
  selected: string | null;
  select: (part: string | null) => void;
}) {
  const { drawing, selected, select } = props;
  const { parts } = drawing;
  const at = Math.max(parts.findIndex((part) => part.id === selected), 0);
  const focus = (list: HTMLElement, index: number) => {
    const row = list.querySelectorAll<HTMLElement>('[role=treeitem]')[index];
    const part = parts[index];
    if (!row || !part) return;
    select(part.id);
    row.focus();
  };
  return (
    <ul
      className="tree"
      role="tree"
      aria-label="Parts"
      onKeyDown={(event) => {
        const next = {
          ArrowDown: at + 1,
          ArrowUp: at - 1,
          Home: 0,
          End: parts.length - 1,
        }[event.key];
        if (next === undefined) return;
        event.preventDefault();
        focus(event.currentTarget, Math.min(Math.max(next, 0), parts.length - 1));
      }}
    >
      {parts.map((part, index) => (
        <li
          key={part.id}
          role="treeitem"
          aria-level={part.depth + 1}
          aria-selected={part.id === selected}
          tabIndex={index === at ? 0 : -1}
          // Deep nesting stops indenting before a name runs out of room.
          style={{ paddingInlineStart: 8 + 16 * Math.min(part.depth, 5) }}
          onClick={() => select(part.id)}
          onKeyDown={(event) => {
            if (event.key !== 'Enter' && event.key !== ' ') return;
            event.preventDefault();
            select(part.id);
          }}
        >
          <Icon name={iconFor(part.kind)} />
          <span>{part.name}</span>
        </li>
      ))}
    </ul>
  );
}
