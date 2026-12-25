import { Spring, wake } from './feel.js';
import { logo } from './logo.js';

const FILL = [1.6, 1];
const GONE = [3, 1];
// Roughly the wasm's size, only to pace the bar
const EXPECTED = 700_000;

const root = document.getElementById('loading');
const fill = root.querySelector('.loading-bar i');
const art = logo(root.querySelector('.logo'));
const bar = new Spring(FILL);
let share = 0.05, over = false;

export function loading() {
  art.open();
  wake(dt => {
    bar.step(share, dt);
    fill.style.transform = `translateX(${(Math.min(bar.value, 1) - 1) * 100}%)`;
    return over;
  });
}

// The file as it comes in, told to the bar
export async function download(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url} ${response.status}`);
  let got = 0;
  const counted = response.body.pipeThrough(new TransformStream({
    transform(chunk, out) {
      got += chunk.length;
      share = 0.05 + 0.85 * Math.min(got / EXPECTED, 1);
      out.enqueue(chunk);
    },
  }));
  return new Response(counted, { headers: { 'content-type': 'application/wasm' } });
}

export function loaded() {
  share = 1;
  const shown = new Spring(GONE, 1);
  wake(dt => {
    if (bar.value < 0.97) return false;
    root.style.opacity = Math.max(0, shown.step(0, Math.min(dt, 1 / 30)));
    if (shown.value > 0.01) return false;
    over = true;
    art.close();
    root.remove();
    return true;
  });
}

export function sorry(text) {
  root.querySelector('.loading-bar').hidden = true;
  const words = document.getElementById('sorry');
  words.textContent = text;
  words.hidden = false;
}
