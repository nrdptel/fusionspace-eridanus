// The empty window: open a design. No tour and no sign-up.
import type { RecentFile, Source } from '../engine/engine';

export function Start(props: { recent: RecentFile[]; open: (source: Source) => void }) {
  const { recent, open } = props;
  return (
    <main className="start">
      <h1>Open a rocket design</h1>
      <p>
        An OpenRocket <code>.ork</code> file, or an HPR <code>.hpr</code> or <code>.hprz</code>{' '}
        file. You can also drop one on this window. It is only read: nothing in it changes.
      </p>
      <div className="buttons">
        <button type="button" className="main" onClick={() => open({ from: 'dialog' })}>
          Open…
        </button>
        <button type="button" onClick={() => open({ from: 'example' })}>
          Open the example rocket
        </button>
      </div>
      {recent.length > 0 && (
        <section aria-labelledby="recent">
          <h2 id="recent">Opened lately</h2>
          <ul className="recent">
            {recent.map((file, index) => (
              <li key={`${file.folder}/${file.name}`}>
                <button
                  type="button"
                  onClick={() => open({ from: 'recent', index, name: file.name })}
                >
                  <span>{file.name}</span>
                  {file.folder && <span className="folder">in {file.folder}</span>}
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </main>
  );
}
