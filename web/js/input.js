import { app } from './bridge.js';

const LEFT = ['ArrowLeft', 'KeyA'], RIGHT = ['ArrowRight', 'KeyD'];
const FIELDS = 'input, select, textarea';
const held = new Set();
// Where each finger was last seen. The newest one down steers, and the one before it takes over when it lifts
const fingers = new Map();

function steer() {
  app.steer(RIGHT.some(key => held.has(key)) - LEFT.some(key => held.has(key)));
}

function letGo() {
  held.clear();
  fingers.clear();
  steer();
}

// Keys and a dragged finger or mouse steer at once. Only drags that start on the canvas count
export function listen(canvas) {
  addEventListener('keydown', event => {
    if (event.target.closest?.(FIELDS)) return;
    if (event.code.startsWith('Arrow')) event.preventDefault();
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    held.add(event.code);
    steer();
  });
  addEventListener('keyup', event => { held.delete(event.code); steer(); });

  canvas.style.touchAction = 'none';
  canvas.addEventListener('pointerdown', event => {
    if (event.button > 0) return;
    fingers.set(event.pointerId, event.clientX);
    canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener('pointermove', event => {
    const { pointerId: id, clientX: x } = event;
    if (!fingers.has(id)) return;
    // The mouse button came up where the page could not see it
    if (event.pointerType === 'mouse' && !event.buttons) return fingers.delete(id);
    const from = fingers.get(id) ?? x;
    fingers.set(id, x);
    if ([...fingers.keys()].at(-1) === id) app.drag((x - from) / Math.min(innerWidth, innerHeight));
  });
  for (const end of ['pointerup', 'pointercancel', 'lostpointercapture'])
    canvas.addEventListener(end, event => fingers.delete(event.pointerId));

  // Turning the phone moves the page under a finger that is still down
  addEventListener('resize', () => fingers.forEach((_, id) => fingers.set(id, null)));
  addEventListener('blur', letGo);
  document.addEventListener('visibilitychange', () => document.hidden && letGo());
  addEventListener('contextmenu', event => event.preventDefault());
}
