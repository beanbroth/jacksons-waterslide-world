import { app } from './bridge.js';
import { where } from './flow.js';

const TAP_PIXELS = 10;
const TURN = 0.011;

// On the title and in the wardrobe a tap on the world pokes the character and a drag turns it
export function stage(canvas) {
  let pointer = null, x = 0, y = 0, far = 0;
  canvas.addEventListener('pointerdown', event => {
    if (where() === 'race' || pointer !== null || event.button) return;
    pointer = event.pointerId;
    ({ clientX: x, clientY: y } = event);
    far = 0;
  });
  canvas.addEventListener('pointermove', event => {
    if (event.pointerId !== pointer) return;
    far += Math.abs(event.clientX - x) + Math.abs(event.clientY - y);
    if (far > TAP_PIXELS) app.turn((event.clientX - x) * TURN);
    ({ clientX: x, clientY: y } = event);
  });
  canvas.addEventListener('pointerup', event => {
    if (event.pointerId !== pointer) return;
    pointer = null;
    if (far <= TAP_PIXELS) app.poke();
  });
  canvas.addEventListener('pointercancel', () => { pointer = null; });
}
