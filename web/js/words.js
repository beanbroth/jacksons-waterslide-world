import { Spring, calm, clamp, px, wake } from './feel.js';
import { BLUE, GREEN, LAYERS, ORANGE, PINK, RED, YELLOW, advance, cut, letter } from './sticker.js';

const POP = [4.5, 0.42];
const LEAN = 9;
const RISE = 70;
const FADE = 0.16;
const TRACK = 0.02;
const WAVE = 0.045;
const TILT = 0.05;
const PAD = 0.24;

const SETS = [YELLOW, ORANGE, RED, BLUE, GREEN, PINK];
const cache = new Map();
let cached = 0;

// The word as one flat sticker, `size` design pixels high, its letters a little out of line
export function sticker(text, size, paint) {
  const ratio = Math.min(devicePixelRatio || 1, 2) * px(), key = `${text} ${size} ${SETS.indexOf(paint)}`;
  if (ratio !== cached) cache.clear();
  cached = ratio;
  if (cache.has(key)) return cache.get(key);
  const canvas = document.createElement('canvas');
  const shapes = [...text].map(glyph => Object.assign(letter(glyph, size), { paint, across: advance(glyph, size), blank: glyph === ' ' }));
  const width = shapes.reduce((sum, s) => sum + s.across + TRACK * size, 0) + PAD * 2 * size, height = size * (0.72 + PAD * 2);
  canvas.width = Math.ceil(width * ratio);
  canvas.height = Math.ceil(height * ratio);
  canvas.style.width = width / 10 + 'rem';
  canvas.className = 'sticker';
  const pen = canvas.getContext('2d');
  let x = PAD * size;
  const placed = shapes.map((shape, i) => {
    const spot = { x: x + shape.across / 2, y: height / 2 + (i % 2 ? 1 : -1) * WAVE * size * (shapes.length > 1), shape };
    x += shape.across + TRACK * size;
    spot.sheets = shape.blank ? null : cut(shape, ratio, (i % 2 ? 1 : -1) * TILT);
    return spot;
  });
  for (let layer = 0; layer < LAYERS; layer++)
    for (const { x, y, sheets } of placed)
      if (sheets) pen.drawImage(sheets[layer], Math.round(x * ratio - sheets[layer].width / 2), Math.round(y * ratio - sheets[layer].height / 2));
  canvas.wide = width;
  canvas.high = height;
  cache.set(key, canvas);
  return canvas;
}

// Drawing a word takes milliseconds, so the ones a race will want are cut one a frame beforehand
export function prepare(list) {
  const waiting = [...list];
  wake(() => {
    const next = waiting.shift();
    if (next) sticker(...next);
    return !waiting.length;
  });
}

// Pops `text` up in `layer` at a share of the screen, holds it, then lets it float off. Returns a function that ends it
export function shout(layer, text, { x, y, size = 40, paint = YELLOW, hold = 0.7, rise = RISE }) {
  const art = sticker(text, size, paint);
  // The same word twice at once needs a second canvas
  const canvas = art.isConnected ? art.cloneNode() : art;
  if (canvas !== art) canvas.getContext('2d').drawImage(art, 0, 0);
  const halfX = art.wide / 2 * px(), halfY = art.high / 2 * px();
  const left = clamp(x * innerWidth, halfX, innerWidth - halfX) - halfX;
  const top = clamp(y * innerHeight, halfY + 60 * px(), innerHeight - halfY) - halfY;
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
