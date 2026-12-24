// The design in 3D, turned by dragging, by the arrow keys or by its buttons.
import { useEffect, useRef, useState } from 'react';
import type { Drawing } from '../engine/types';
import type { Solid } from '../solid';
import { useSize } from './useSize';

const STEP = Math.PI / 12;

/** The 3D view on screen, for the self-test to read its pixels. */
export const onScreen: { solid: Solid | null; width: number; height: number } = {
  solid: null,
  width: 0,
  height: 0,
};

export function SolidView(props: {
  drawing: Drawing;
  selected: string | null;
  /** Changes with the theme, so the colors are read again. */
  theme: string;
  /** Called where there is no WebGL 2, with the reason in words. */
  unavailable: () => void;
}) {
  const { drawing, selected, theme, unavailable } = props;
  const [holder, { width, height }] = useSize<HTMLDivElement>();
  const canvas = useRef<HTMLCanvasElement>(null);
  const [solid, setSolid] = useState<Solid | null>(null);
  const system = useDark();
  const drag = useRef<{ x: number; y: number } | null>(null);
  const size = useRef({ width, height });
  size.current = { width, height };

  useEffect(() => {
    let made: Solid | null = null;
    let gone = false;
    // Loaded when first asked for: a launch that shows the side view never waits for it.
    void import('../solid')
      .then(({ Solid }) => {
        if (gone || !canvas.current) return;
        made = new Solid(canvas.current);
        setSolid(made);
      })
      .catch(() => gone || unavailable());
    return () => {
      gone = true;
      onScreen.solid = null;
      made?.free();
    };
  }, []);

  const draw = () => {
    if (solid && size.current.width > 0 && size.current.height > 0) {
      solid.draw(size.current.width, size.current.height);
      Object.assign(onScreen, { solid, ...size.current });
    }
  };

  useEffect(() => {
    if (!solid) return;
    const style = getComputedStyle(document.documentElement);
    const color = (name: string) => style.getPropertyValue(name).trim();
    solid.show(drawing, {
      background: color('--fs-canvas'),
      surface: color('--fs-surface'),
      ink: color('--fs-ink'),
      selected: color('--fs-action'),
    });
    draw();
  }, [solid, drawing, theme, system]);

  useEffect(() => {
    solid?.select(selected);
    draw();
  }, [solid, selected, width, height]);

  const turn = (around: number, over = 0) => {
    if (!solid) return;
    solid.turn += around;
    solid.tilt = Math.min(Math.max(solid.tilt + over, -1.5), 1.5);
    draw();
  };

  return (
    <>
    <div className="picture turning" ref={holder}>
      <canvas
        ref={canvas}
        style={{ width, height }}
        tabIndex={0}
        role="img"
        aria-label={`${drawing.parts[0]?.name ?? 'The rocket'} in 3D, nose up. Turn it with the arrow keys.`}
        onKeyDown={(event) => {
          const move = {
            ArrowLeft: [-STEP, 0],
            ArrowRight: [STEP, 0],
            ArrowUp: [0, STEP],
            ArrowDown: [0, -STEP],
          }[event.key];
          if (!move) return;
          event.preventDefault();
          turn(move[0]!, move[1]);
        }}
        onPointerDown={(event) => {
          event.currentTarget.setPointerCapture(event.pointerId);
          drag.current = { x: event.clientX, y: event.clientY };
        }}
        onPointerMove={(event) => {
          if (!drag.current) return;
          const [dx, dy] = [event.clientX - drag.current.x, event.clientY - drag.current.y];
          drag.current = { x: event.clientX, y: event.clientY };
          turn(-dx * 0.01, dy * 0.01);
        }}
        onPointerUp={() => (drag.current = null)}
        onPointerCancel={() => (drag.current = null)}
      />
    </div>
      <div className="turns">
        <button type="button" onClick={() => turn(-STEP)}>
          Turn left
        </button>
        <button type="button" onClick={() => turn(STEP)}>
          Turn right
        </button>
      </div>
    </>
  );
}

/** Whether the system is set to dark, as it changes. */
function useDark(): boolean {
  const [dark, setDark] = useState(() => matchMedia('(prefers-color-scheme: dark)').matches);
  useEffect(() => {
    const system = matchMedia('(prefers-color-scheme: dark)');
    const change = () => setDark(system.matches);
    system.addEventListener('change', change);
    return () => system.removeEventListener('change', change);
  }, []);
  return dark;
}
