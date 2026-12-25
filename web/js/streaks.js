import { Spring, calm } from './feel.js';

// Streaks rush in from the screen's edge while the rider is fast
const COUNT = 14;
const SPRING = [2, 1];
const SHOWN = 0.02;
const RUSH = 1.7;

export function streaks() {
  const root = document.createElement('div');
  root.className = 'streaks';
  const lines = Array.from({ length: COUNT }, (_, i) => {
    const line = document.createElement('i');
    root.append(line);
    return { line, at: i / COUNT, turn: 0, reach: 0, tall: 0 };
  });
  const level = new Spring(SPRING);
  let shown = false;

  function aim(s) {
    s.turn = Math.random() * Math.PI * 2;
    const x = Math.cos(s.turn), y = Math.sin(s.turn);
    s.reach = Math.min(innerWidth / 2 / Math.max(Math.abs(x), 1e-4), innerHeight / 2 / Math.max(Math.abs(y), 1e-4));
    s.tall = 0.6 + Math.random() * 0.8;
  }

  return {
    root,
    step(to, dt) {
      if (calm.matches) return;
      level.step(to, dt);
      const show = level.value > SHOWN;
      if (show !== shown) {
        shown = show;
        root.style.display = show ? 'block' : 'none';
      }
      if (!show) return;
      for (const s of lines) {
        s.at += RUSH * dt;
        if (s.at > 1 || !s.reach) {
          s.at %= 1;
          aim(s);
        }
        const from = s.reach * (1.05 - 0.25 * s.at);
        s.line.style.transform = `rotate(${s.turn.toFixed(3)}rad) translateX(${from.toFixed(0)}px) scale(${s.tall.toFixed(2)}, ${s.tall.toFixed(2)})`;
        s.line.style.opacity = (Math.sin(s.at * Math.PI) * level.value * 0.75).toFixed(2);
      }
    },
  };
}
