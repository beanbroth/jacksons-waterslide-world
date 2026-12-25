import { Spring, calm, wake } from './feel.js';

// A wave sweeps up over the screen, the slow work happens behind it, and it drains away upwards
const RISE = [1.9, 1];
const DRAIN = [1.5, 1];
const SETTLE = 0.08;

const root = document.getElementById('wipe');
let busy = false;

export function cover(action) {
  if (busy) return;
  if (calm.matches) return action();
  busy = true;
  const at = new Spring(RISE, 1);
  let wait = SETTLE, done = false;
  root.hidden = false;
  wake(dt => {
    // The frame that ran the action was a long one, and the wave must not jump
    dt = Math.min(dt, 1 / 30);
    if (!done) {
      at.step(0, dt);
      if (at.value < 0.004) {
        at.set(0);
        if ((wait -= dt) < 0) {
          done = true;
          action();
        }
      }
    } else at.step(-1, dt, DRAIN);
    root.style.transform = `translateY(${(at.value * 100).toFixed(2)}%)`;
    if (!done || at.value > -0.99) return false;
    root.hidden = true;
    busy = false;
    return true;
  });
}
