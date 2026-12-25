import { app } from './bridge.js';
import { px, wake } from './feel.js';

// Drawing one means reading pixels back from the GPU, so they are drawn a few a frame and kept
const DESIGN_SIZE = 76;
const MOST_PIXELS = 176;
const BUDGET = 5;
const MOST_KEPT = 300;

const kept = new Map();
const waiting = new Map();

function work() {
  const start = performance.now();
  for (const [canvas, [slot, item, a, b, size]] of waiting) {
    waiting.delete(canvas);
    if (!canvas.isConnected) continue;
    const key = [slot, item, a, b, size].join();
    if (!kept.has(key)) {
      if (kept.size > MOST_KEPT) kept.clear();
      const bytes = new Uint8ClampedArray(app.thumbnail(slot, item, a, b, size));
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

export function thumbnail(canvas, slot, item, a, b) {
  const size = Math.min(MOST_PIXELS, Math.round(DESIGN_SIZE * px() * Math.min(devicePixelRatio || 1, 2)));
  waiting.set(canvas, [slot, item, a, b, size]);
  wake(work);
}
