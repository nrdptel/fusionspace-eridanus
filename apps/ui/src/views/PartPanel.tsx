// The selected part's numbers, at most eight. They can be read here and not yet changed.
import type { DrawnPart } from '../engine/types';
import { Icon } from '../icons';
import { line, quantity, type Units } from '../units';

export function PartPanel(props: { part: DrawnPart; units: Units; close: () => void }) {
  const { part, units, close } = props;
  return (
    <section className="panel" aria-labelledby="part-name">
      <header>
        <h2 id="part-name">{part.name}</h2>
        <button type="button" className="bare" aria-label={`Close ${part.name}`} onClick={close}>
          <Icon name="close" />
        </button>
      </header>
      <dl>
        {part.facts.map((fact) => (
          <div key={fact.label}>
            <dt>{fact.label}</dt>
            <dd>{line(quantity(fact.value, units))}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
