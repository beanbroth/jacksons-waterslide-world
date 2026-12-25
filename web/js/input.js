import { app } from './bridge.js';

const LEFT = ['ArrowLeft', 'KeyA'], RIGHT = ['ArrowRight', 'KeyD'];
const held = new Set();

// Keys and a dragged finger or mouse steer at once. Only drags that start on the canvas count
export function listen(canvas) {
  let pointer = null, x = 0;
  const steer = () => app.steer(RIGHT.some(k => held.has(k)) - LEFT.some(k => held.has(k)));
  addEventListener('keydown', event => { held.add(event.code); steer(); });
  addEventListener('keyup', event => { held.delete(event.code); steer(); });
  addEventListener('blur', () => { held.clear(); steer(); });
  canvas.addEventListener('pointerdown', event => {
    pointer = event.pointerId;
    x = event.clientX;
    canvas.setPointerCapture(pointer);
  });
  canvas.addEventListener('pointermove', event => {
    if (event.pointerId !== pointer) return;
    app.drag((event.clientX - x) / Math.min(innerWidth, innerHeight));
    x = event.clientX;
  });
  for (const end of ['pointerup', 'pointercancel']) canvas.addEventListener(end, () => { pointer = null; });
  addEventListener('contextmenu', event => event.preventDefault());
}
