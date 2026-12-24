// The window: one open design, its drawing, and its flight. Everything it shows of a flight comes
// from the engine; the page keeps which design, which configuration and which part.
import { useCallback, useEffect, useRef, useState } from 'react';
import {
  problem,
  replaced,
  type Document,
  type Engine,
  type Preferences,
  type Source,
  type Start as Started,
} from './engine/engine';
import type { Drawing, Flown, Problem } from './engine/types';
import { distance, line, mass, type Units } from './units';
import { About } from './views/About';
import { PartPanel } from './views/PartPanel';
import { PartsTree } from './views/PartsTree';
import { count, Details, ProblemNote, Result, type Ranges } from './views/Result';
import { Scroll } from './views/Scroll';
import { SideView, type Centers } from './views/SideView';
import { SolidView } from './views/SolidView';
import { Start } from './views/Start';

/** What is known of the configuration on screen. Each part is there as soon as it is known. */
interface Shown {
  /** The open file it is of, and the motor configuration. */
  of: { document: number; configuration: string | null } | null;
  drawing: Drawing | null;
  flown: Flown | null;
  ranges: Ranges;
  /** Why it didn't draw or fly, where it didn't. */
  refused: Problem | null;
}

const NOTHING: Shown = {
  of: null,
  drawing: null,
  flown: null,
  ranges: { state: 'flying', done: 0 },
  refused: null,
};

/** What of `shown` is true of the file and the motor chosen now. Another motor in the same design
 *  leaves its drawing up for the moment the new one takes, but no mass and no flight. Another
 *  design leaves nothing, so its picture never stands under this one's name. */
function current(shown: Shown, document: number, configuration: string | null): Shown {
  if (shown.of?.document !== document) return { ...NOTHING, of: { document, configuration } };
  if (shown.of.configuration === configuration) return shown;
  const drawing = shown.drawing && { ...shown.drawing, liftoff_mass_kg: null };
  return { ...NOTHING, of: { document, configuration }, drawing };
}

export function App({ engine, started }: { engine: Engine; started: Started }) {
  const [preferences, setPreferences] = useState(started.preferences);
  const [recent, setRecent] = useState(started.recent);
  const [document_, setDocument] = useState<Document | null>(null);
  const [configuration, setConfiguration] = useState<string | null>(null);
  const [shown, setShown] = useState(NOTHING);
  const [selected, setSelected] = useState<string | null>(null);
  const [view, setView] = useState<'side' | 'solid'>('side');
  const [noSolid, setNoSolid] = useState(false);
  const [fault, setFault] = useState<Problem | null>(null);
  const [about, setAbout] = useState(false);
  const [over, setOver] = useState(false);
  const { units, theme } = preferences;
  const newest = useRef(0);
  const title = useRef<HTMLHeadingElement>(null);

  const open = useCallback(
    async (source: Source) => {
      try {
        const next = await engine.open(source);
        // Answers can pass one another on the way: the engine's highest number is the open file.
        if (!next || next.id < newest.current) return;
        newest.current = next.id;
        setFault(null);
        setSelected(null);
        if (engine.desktop) setRecent(next.recent);
        setDocument(next);
        setConfiguration(next.opened.first ?? null);
      } catch (thrown) {
        // The design that was open stays as it was, behind this.
        const found = problem(thrown);
        if (!replaced(found)) setFault(found);
      }
    },
    [engine],
  );

  const choose = useCallback(
    (change: Partial<Preferences>) =>
      setPreferences((now) => {
        const next = { ...now, ...change };
        engine.savePreferences(next);
        return next;
      }),
    [engine],
  );

  // Menus, drops and a file named on the command line all end in the same few actions.
  useEffect(() => {
    engine.onMenu((id) => {
      const [name, value = '', ...rest] = id.split(':');
      if (name === 'open') void open({ from: 'dialog' });
      if (name === 'example') void open({ from: 'example' });
      if (name === 'recent') {
        void open({ from: 'recent', index: Number(value), name: rest.join(':') });
      }
      if (name === 'units') choose({ units: value as Units });
      if (name === 'theme') choose({ theme: value as Preferences['theme'] });
      if (name === 'about') setAbout(true);
    });
    engine.onDrag((drag) => {
      setOver(drag === 'over');
      if (drag === 'dropped') void open({ from: 'waiting' });
    });
    if (started.waiting) void open({ from: 'waiting' });
  }, [engine, open, choose, started]);

  useEffect(() => {
    const root = document.documentElement;
    if (theme === 'system') delete root.dataset.theme;
    else root.dataset.theme = theme;
  }, [theme]);

  // The first design takes the place of the buttons that opened it. The keyboard goes on from its
  // name, not from the top of the page.
  const opened_ = document_ !== null;
  useEffect(() => {
    if (opened_ && document.activeElement === document.body) title.current?.focus();
  }, [opened_]);

  // Escape closes the part's panel.
  useEffect(() => {
    const escape = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !event.defaultPrevented) setSelected(null);
    };
    addEventListener('keydown', escape);
    return () => removeEventListener('keydown', escape);
  }, []);

  // Draw, then fly, then the ranges. Whatever is chosen next stops what is on its way.
  const choice = document_?.opened.choices.find(({ id }) => id === configuration);
  useEffect(() => {
    if (!document_) return;
    let wanted = true;
    const id = document_.id;
    const update = (change: Partial<Shown>) =>
      wanted && setShown((now) => ({ ...current(now, id, configuration), ...change }));
    const run = async () => {
      update({});
      try {
        update({ drawing: await engine.drawing(id, configuration) });
      } catch (thrown) {
        update({ drawing: null });
        throw thrown;
      }
      if (!wanted) return;
      if (!configuration || !choice || choice.refused) {
        const what = choice ? `${choice.label} isn’t flown` : 'This design has no motor';
        const why = choice?.refused ?? 'Without one there is no flight to show';
        const other = document_.opened.choices.some(({ refused }) => !refused);
        const fix = choice
          ? `The drawing is still the file’s.${other ? ' Another motor configuration may fly.' : ''}`
          : 'Give it a motor in the program that made the file, then open it again.';
        update({ refused: { what, why, fix } });
        return;
      }
      const flown = await engine.fly(id, configuration, started.launch);
      update({ flown, ranges: { state: 'flying', done: 0 } });
      if (!wanted) return;
      if (flown.no_ranges) {
        update({ ranges: { state: 'none', why: flown.no_ranges } });
        return;
      }
      try {
        // The window sends its counts and its answer by different ways, so the last count can come
        // after the answer. It must not take the ranges away again.
        let counting = true;
        const ranges = await engine
          .ranges(id, configuration, started.launch, (done) => {
            if (counting) update({ ranges: { state: 'flying', done } });
          })
          .finally(() => (counting = false));
        update({ ranges: { state: 'given', ranges } });
      } catch (thrown) {
        const found = problem(thrown);
        if (!replaced(found)) update({ ranges: { state: 'none', why: found.why } });
      }
    };
    run().catch((thrown: unknown) => {
      const found = problem(thrown);
      if (!replaced(found)) update({ refused: found });
    });
    return () => {
      wanted = false;
      engine.stopRanges();
    };
  }, [engine, document_, configuration]);

  const overlay = over && <p className="drop">Drop a design file to open it</p>;
  const aboutBox = about && (
    <About version={started.version} desktop={engine.desktop} close={() => setAbout(false)} />
  );
  const faultNote = fault && <ProblemNote problem={fault} close={() => setFault(null)} />;

  if (!document_) {
    return (
      <Scroll className="window empty">
        {faultNote}
        <Start recent={recent} open={(source) => void open(source)} />
        {/* Keyed in both layouts, so a design opening leaves the keyboard on the choice it was at. */}
        <Status key="status" started={started} units={units} desktop={engine.desktop}>
          {!engine.desktop && <Choices key="choices" preferences={preferences} choose={choose} />}
          <button key="about" type="button" className="bare" onClick={() => setAbout(true)}>
            About
          </button>
        </Status>
        {aboutBox}
        {overlay}
      </Scroll>
    );
  }

  const { opened } = document_;
  const { drawing, flown, ranges, refused } = current(shown, document_.id, configuration);
  const part = drawing?.parts.find(({ id }) => id === selected);
  const off = flown?.report.summary.rail_exit_stability;
  const centers: Centers | null = off
    ? { cg_m: off.cg_station_m, cp_m: off.static_margin.cp_station_m ?? null }
    : null;

  return (
    <Scroll className="window">
      <header className="toolbar">
        <h1 title={opened.file_name} ref={title} tabIndex={-1}>
          {opened.name}
        </h1>
        {opened.choices.length > 0 && (
          <label>
            <span>Motor</span>
            <select
              value={configuration ?? ''}
              onChange={(event) => setConfiguration(event.target.value)}
            >
              {opened.choices.map((each) => (
                <option key={each.id} value={each.id}>
                  {each.label}
                  {each.refused ? ' (not flown)' : ''}
                </option>
              ))}
            </select>
          </label>
        )}
        <button type="button" onClick={() => void open({ from: 'dialog' })}>
          Open…
        </button>
      </header>
      {faultNote}
      <div className="panes">
        <Scroll as="nav" className="pane parts" label="parts">
          <h2 id="parts">Parts</h2>
          {drawing && <PartsTree drawing={drawing} selected={selected} select={setSelected} />}
          {opened.notes.length > 0 && (
            <Details title={count(opened.notes.length, 'note', 'notes') + ' from reading the file'}>
              {opened.notes.map((note) => (
                <>
                  {note.message} <span className="where">({breakable(note.at)})</span>
                </>
              ))}
            </Details>
          )}
        </Scroll>
        <Scroll as="main" className="pane drawing">
          <div className="heading">
            <h2>{view === 'side' ? 'Side view' : '3D view'}</h2>
            {/* Not the ones a rocket balanced on the ground shows: it has burned propellant since. */}
            {view === 'side' && centers && <p className="aside">CG and CP as it leaves the rail</p>}
            <div className="switch" role="group" aria-label="View">
              <button type="button" aria-pressed={view === 'side'} onClick={() => setView('side')}>
                Side
              </button>
              <button
                type="button"
                aria-pressed={view === 'solid'}
                disabled={noSolid}
                onClick={() => setView('solid')}
              >
                3D
              </button>
            </div>
          </div>
          {noSolid && (
            <p className="aside">
              This system gives the app no 3D graphics (WebGL 2), so the design is shown from the
              side.
            </p>
          )}
          {drawing && view === 'side' && (
            <SideView
              drawing={drawing}
              centers={centers}
              units={units}
              selected={selected}
              select={setSelected}
            />
          )}
          {drawing && view === 'solid' && (
            <SolidView
              drawing={drawing}
              selected={selected}
              theme={theme}
              unavailable={() => {
                setNoSolid(true);
                setView('side');
              }}
            />
          )}
          {part && <PartPanel part={part} units={units} close={() => setSelected(null)} />}
        </Scroll>
        <Scroll as="aside" className="pane result" label="result">
          <h2 id="result">Result</h2>
          {flown && <Result flown={flown} ranges={ranges} units={units} />}
          {refused && <ProblemNote problem={refused} />}
          {!flown && !refused && <p className="aside">Flying…</p>}
        </Scroll>
      </div>
      <Status key="status" started={started} units={units} desktop={engine.desktop}>
        {drawing?.liftoff_mass_kg != null && (
          <span>{line(mass(drawing.liftoff_mass_kg, units))} at liftoff</span>
        )}
        {!engine.desktop && <Choices key="choices" preferences={preferences} choose={choose} />}
        <button key="about" type="button" className="bare" onClick={() => setAbout(true)}>
          About
        </button>
      </Status>
      {aboutBox}
      {overlay}
    </Scroll>
  );
}

/** A path in a file, free to wrap after each step and nowhere else. */
function breakable(path: string): React.ReactNode[] {
  return path.split(/(?<=\/)/).flatMap((step, index) => (index ? [<wbr key={index} />, step] : [step]));
}

/** The line under everything: what the flight starts from, and the units. */
function Status(props: {
  started: Started;
  units: Units;
  desktop: boolean;
  children: React.ReactNode;
}) {
  const { launch } = props.started;
  const wind = launch.wind_speed_m_s === 0 ? 'No wind' : null;
  return (
    <footer className="status">
      <span>
        {line(distance(launch.rail_length_m, props.units))}{' '}
        {launch.inclination_deg === 90 ? 'vertical rail' : 'rail'}
      </span>
      {wind && <span>{wind}</span>}
      {launch.elevation_m === 0 && <span>Sea level</span>}
      {/* In a browser the choice itself stands here. */}
      {props.desktop && <span>{props.units === 'us' ? 'US units' : 'Metric units'}</span>}
      {props.children}
    </footer>
  );
}

/** Units and theme, for a browser: the desktop window has them in its View menu. */
function Choices(props: {
  preferences: Preferences;
  choose: (change: Partial<Preferences>) => void;
}) {
  const { preferences, choose } = props;
  return (
    <>
      <label>
        <span>Units</span>
        <select
          value={preferences.units}
          onChange={(event) => choose({ units: event.target.value as Units })}
        >
          <option value="metric">Metric</option>
          <option value="us">US</option>
        </select>
      </label>
      <label>
        <span>Theme</span>
        <select
          value={preferences.theme}
          onChange={(event) => choose({ theme: event.target.value as Preferences['theme'] })}
        >
          <option value="system">System</option>
          <option value="light">Light</option>
          <option value="dark">Dark</option>
          <option value="field">Field</option>
        </select>
      </label>
    </>
  );
}
