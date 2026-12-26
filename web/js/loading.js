import { Spring, wake } from './feel.js';

const FILL = [1.6, 1];
// Roughly the wasm's size, only to pace the bar
const EXPECTED = 1_350_000;

const root = document.querySelector('#intro .loading-bar');
const fill = root.firstElementChild;
const bar = new Spring(FILL);
let share = 0.05;

export function loading() {
  wake(dt => {
    fill.style.transform = `translateX(${(Math.min(bar.step(share, dt), 1) - 1) * 100}%)`;
    return !root.isConnected;
  });
}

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

// Fills the bar up, takes it away and calls `gone`
export function loaded(gone) {
  share = 1;
  wake(() => {
    if (root.isConnected && bar.value < 0.97) return false;
    root.remove();
    gone();
    return true;
  });
}

export function sorry(text) {
  root.hidden = true;
  const words = document.getElementById('sorry');
  words.textContent = text;
  words.hidden = false;
}
