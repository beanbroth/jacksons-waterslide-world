import { app, frame, hud, load } from './bridge.js';
import { listen } from './input.js';
import { measure, ratio } from './quality.js';
import './lost.js';

const canvas = document.getElementById('view');

function fit() {
  canvas.width = Math.round(innerWidth * ratio());
  canvas.height = Math.round(innerHeight * ratio());
  app.resize(canvas.width, canvas.height);
}

function show(screen) {
  if (screen === 'title') app.title();
  if (screen === 'wardrobe') app.wardrobe();
}

function race(level) {
  app.start(level);
}

// Runs ahead without waiting for the screen, for tools/shot.mjs
function skip(seconds) {
  for (let t = 0; t < seconds; t += 1 / 60) frame(1 / 60);
}

await load(canvas);
listen(canvas);
fit();
addEventListener('resize', fit);
let last = performance.now();
requestAnimationFrame(function tick(now) {
  const dt = (now - last) / 1000;
  if (measure(dt)) fit();
  frame(Math.min(dt, 0.1));
  last = now;
  requestAnimationFrame(tick);
});
window.game = { ready: true, show, race, skip, hud, app };
