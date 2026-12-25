import { app } from './bridge.js';
import { px, wake } from './feel.js';

// Drawing one means reading pixels back from the GPU, so they are drawn a few a frame and kept
const DESIGN_SIZE = 76;
const MOST_PIXELS = 176;
const PORTRAIT_SIZE = 200;
const MOST_PORTRAIT = 400;
const BUDGET = 5;
const MOST_KEPT = 300;

const kept = new Map();
const waiting = new Map();

function work() {
  const start = performance.now();
  for (const [canvas, [what, asked, size]] of waiting) {
    waiting.delete(canvas);
    if (!canvas.isConnected) continue;
    const key = [what, asked, size].join();
    if (!kept.has(key)) {
      if (kept.size > MOST_KEPT) kept.clear();
      const bytes = new Uint8ClampedArray(app[what](...asked, size));
      kept.set(key, bytes.some(byte => byte) ? new ImageData(bytes, size, size) : null);
    }
    const picture = kept.get(key);
    canvas.hidden = !picture;
    if (picture) {
      canvas.width = canvas.height = size;
      canvas.getContext('2d').putImageData(picture, 0, 0);
    }
    if (performance.now() - start > BUDGET) break;
  }
  return !waiting.size;
}

function ask(canvas, what, asked, design, most) {
  waiting.set(canvas, [what, asked, Math.min(most, Math.round(design * px() * Math.min(devicePixelRatio || 1, 2)))]);
  wake(work);
}

export const thumbnail = (canvas, ...asked) => ask(canvas, 'thumbnail', asked, DESIGN_SIZE, MOST_PIXELS);

// Of a whole person, from what `sitter` of cast.js gives
export const portrait = (canvas, asked) => ask(canvas, 'portrait', asked, PORTRAIT_SIZE, MOST_PORTRAIT);
