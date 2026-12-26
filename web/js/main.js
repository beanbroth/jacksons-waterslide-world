import { volumes } from './audio.js';
import { app, frame, hud, load } from './bridge.js';
import { attach, calm, tick } from './feel.js';
import { add, onArrive, push, race, show, top, where } from './flow.js';
import { hudScreen } from './hud.js';
import { listen } from './input.js';
import './lost.js';
import { listenKeys } from './keys.js';
import { levels } from './levels.js';
import { intro } from './intro.js';
import { download, loading, sorry } from './loading.js';
import { pause } from './pause.js';
import { models } from './models.js';
import { measure, ratio } from './quality.js';
import { results } from './results.js';
import { save } from './save.js';
import { settings } from './settings.js';
import { stage } from './stage.js';
import { FONT } from './sticker.js';
import { title } from './title.js';
import { dress, wardrobe } from './wardrobe.js';

const LONGEST_FRAME = 0.1;
const canvas = document.getElementById('view');
const air = document.getElementById('air');

function fit() {
  canvas.width = Math.round(innerWidth * ratio());
  canvas.height = Math.round(innerHeight * ratio());
  app.resize(canvas.width, canvas.height);
}

function begin() {
  listen(canvas);
  stage(canvas);
  attach();
  fit();
  addEventListener('resize', fit);
  volumes(save.music, save.sounds);
  app.shake(save.shake && !calm.matches);
  dress();

  const display = hudScreen(air);
  add('intro', intro());
  add('title', title());
  add('wardrobe', wardrobe(air));
  add('levels', levels());
  add('settings', settings(() => { dress(); show('title'); }));
  add('pause', pause());
  add('results', results(air));
  onArrive((place, level) => place === 'race' ? display.open(level) : display.close());

  const rest = () => { if (where() === 'race' && !top()) push('pause'); };
  document.addEventListener('visibilitychange', () => { if (document.hidden) rest(); });
  listenKeys(code => {
    if (!top()) return rest();
    if (code === 'Escape' || top().root.id === 'pause') top().back?.();
  });
  return display;
}

// Runs ahead without waiting for the screen, for tools/shot.mjs
function skip(seconds) {
  for (let t = 0; t < seconds; t += 1 / 60) step(1 / 60);
}

let display = null, last = performance.now();

function step(dt) {
  if (display) {
    frame(dt);
    display.step(dt);
  }
  tick(dt);
}

requestAnimationFrame(function loop(now) {
  const dt = Math.min((now - last) / 1000, LONGEST_FRAME);
  if (display && measure((now - last) / 1000)) fit();
  last = now;
  step(dt);
  requestAnimationFrame(loop);
});

try {
  await document.fonts.load(`40px ${FONT}`).catch(() => {});
  loading();
  if (!document.createElement('canvas').getContext('webgl2')) {
    sorry("This browser can't draw the slides. Try a newer one, or another phone or computer!");
  } else {
    await load(canvas, download(new URL('../pkg/waterslide_bg.wasm', import.meta.url)), models());
    display = begin();
    show('intro');
    window.game = { ready: true, show, race, skip, hud, app };
    if (location.protocol === 'https:') navigator.serviceWorker?.register('sw.js');
  }
} catch (error) {
  sorry("Something went wrong. Check the internet and load the page again!");
  throw error;
}
