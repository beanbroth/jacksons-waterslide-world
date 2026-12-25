import { Spring, calm, clamp, px, wake } from './feel.js';
import { YELLOW, flat } from './sticker.js';

const POP = [4.5, 0.42];
const LEAN = 9;
const RISE = 70;
const FADE = 0.16;
const cache = new Map();
let cached = 0, cutter = null;

const ratio = () => Math.min(devicePixelRatio || 1, 2) * px();
const name = (text, size, paint) => `${text} ${size} ${paint.face}`;

function store(key, canvas, scale) {
  canvas.className = 'sticker';
  canvas.wide = canvas.width / scale;
  canvas.high = canvas.height / scale;
  canvas.style.width = canvas.wide / 10 + 'rem';
  cache.set(key, canvas);
  return canvas;
}

function freshen() {
  if (ratio() !== cached) cache.clear();
  cached = ratio();
}

export function sticker(text, size, paint) {
  freshen();
  const key = name(text, size, paint);
  return cache.get(key) ?? store(key, flat(text, size, paint, cached), cached);
}

// Cutting a word takes a few frames of a slow phone, so a worker cuts the ones a race will want beforehand
export function prepare(list) {
  freshen();
  const words = list.filter(word => !cache.has(name(...word)));
  if (!words.length || !globalThis.OffscreenCanvas) return;
  cutter ??= start();
  cutter.postMessage({ words, scale: cached });
}

function start() {
  const worker = new Worker(new URL('./cutter.js', import.meta.url), { type: 'module' });
  worker.onmessage = ({ data: { word, scale, bitmap } }) => {
    if (scale !== cached || cache.has(name(...word))) return bitmap.close();
    const canvas = document.createElement('canvas');
    canvas.width = bitmap.width;
    canvas.height = bitmap.height;
    canvas.getContext('bitmaprenderer').transferFromImageBitmap(bitmap);
    store(name(...word), canvas, scale);
  };
  // An old browser cuts each word as it is first shouted instead
  worker.onerror = event => event.preventDefault();
  return worker;
}

// Pops `text` up in `layer`, holds it, then lets it float off. `at` is a share of the screen, without it the layer places
// the word. Returns a function that ends it
export function shout(layer, text, { at, size = 40, paint = YELLOW, hold = 0.7, rise = RISE }) {
  const art = sticker(text, size, paint);
  // The same word twice at once needs a second canvas
  const canvas = art.isConnected ? art.cloneNode() : art;
  if (canvas !== art) canvas.getContext('2d').drawImage(art, 0, 0);
  const halfX = art.wide / 2 * px(), halfY = art.high / 2 * px();
  const left = at ? clamp(at[0] * innerWidth, halfX, innerWidth - halfX) - halfX : 0;
  const top = at ? clamp(at[1] * innerHeight, halfY + 60 * px(), innerHeight - halfY) - halfY : 0;
  const grow = new Spring(POP, calm.matches ? 1 : 0.2), lean = new Spring(POP, calm.matches ? 0 : (Math.random() < 0.5 ? -1 : 1) * LEAN * 2);
  const rest = calm.matches ? 0 : (Math.random() - 0.5) * LEAN;
  let age = 0, gone = false;
  layer.append(canvas);
  wake(dt => {
    age += dt;
    const late = Math.max(0, age - hold), fade = clamp(1 - late / FADE, 0, 1);
    grow.step(1, dt);
    lean.step(rest, dt);
    if (!fade || gone) {
      canvas.remove();
      return true;
    }
    const up = rise * (age * 0.25 + late * 2) * px();
    canvas.style.transform = `translate(${left.toFixed(1)}px, ${(top - up).toFixed(1)}px) rotate(${lean.value.toFixed(2)}deg) scale(${grow.value.toFixed(3)})`;
    canvas.style.opacity = fade;
    return false;
  });
  return () => { gone = true; };
}
