// The about box: a drawing's title block, with the same fields.
import { useEffect, useRef } from 'react';
import { Scroll } from './Scroll';

export function About(props: { version: string; desktop: boolean; close: () => void }) {
  const { version, desktop, close } = props;
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => dialog.current?.showModal(), []);
  const rows: [string, string][] = [
    ['Designation', 'FS-ACHERNAR · SW · TOOL 001'],
    ['Version', version],
    ['Runs in', desktop ? 'Its own window' : 'A browser, on this computer alone'],
    ['Simulator', 'FusionSpace HPR, MIT or Apache 2.0'],
    ['App license', 'FSL-1.1-ALv2'],
    ['Guide', 'hpr.fusionspace.co'],
  ];
  return (
    <dialog ref={dialog} className="about" aria-labelledby="about" onClose={close}>
      <Scroll className="box">
        <h2 id="about">FusionSpace HPR</h2>
        <dl>
          {rows.map(([name, value]) => (
            <div key={name}>
              <dt>{name}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
        <p>
          Every number it shows is simulated, not measured. The motor’s own instructions and the range
          safety officer decide.
        </p>
        <form method="dialog">
          <button type="submit" className="main">
            Close
          </button>
        </form>
      </Scroll>
    </dialog>
  );
}
