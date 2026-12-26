import init, { App } from '../pkg/waterslide.js';
import { tell } from './events.js';

// Mirrors Phase in src/game.rs
export const PHASE = Object.freeze({ Count: 0, Run: 1, Pool: 2, Done: 3, Fall: 4, Ground: 5 });
// Mirrors Take in src/intro.rs
export const TAKE = Object.freeze({ Hello: 0, Bend: 1, Jump: 2, Smash: 3, Stars: 4, Wings: 5, Ready: 6 });
// Mirrors Hud in src/hud.rs
const HUD = ['phase', 'progress', 'speed', 'stars', 'place', 'racers', 'airborne', 'time', 'steer', 'length', 'wings', 'soar', 'wet', 'take', 'headX', 'headY'];
const EVENT_FLOATS = 6;

export const hud = Object.fromEntries(HUD.map(name => [name, 0]));
export let app;
let memory;

// `module` is the wasm, as a promise of its Response or bytes, and `models` a promise of the model packs' bytes
export async function load(canvas, module, models) {
  memory = (await init({ module_or_path: module })).memory;
  app = new App(canvas, await models);
  return app;
}

// Runs one frame, then copies its numbers out of wasm memory and passes its events on
export function frame(dt) {
  app.frame(dt);
  const floats = new Float32Array(memory.buffer);
  const at = app.hud() / 4;
  HUD.forEach((name, i) => { hud[name] = floats[at + i]; });
  const count = app.event_floats();
  if (!count) return;
  const from = app.events() / 4;
  const heard = floats.slice(from, from + count);
  for (let i = 0; i < count; i += EVENT_FLOATS)
    tell(heard[i], { a: heard[i + 1], b: heard[i + 2], c: heard[i + 3], x: heard[i + 4], y: heard[i + 5] });
}
