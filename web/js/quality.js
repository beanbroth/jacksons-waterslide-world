import { app } from './bridge.js';

// Best to worst. `pixels` is the most real pixels drawn per CSS pixel, `shadow` the shadow map's size
const LEVELS = [
  { pixels: 2, shadow: 1024, particles: 1200 },
  { pixels: 1.7, shadow: 1024, particles: 1200 },
  { pixels: 1.45, shadow: 1024, particles: 1200 },
  { pixels: 1.2, shadow: 1024, particles: 1200 },
  { pixels: 1, shadow: 1024, particles: 1200 },
  { pixels: 0.8, shadow: 1024, particles: 1200 },
  { pixels: 0.8, shadow: 512, particles: 1200 },
  { pixels: 0.8, shadow: 0, particles: 700 },
  { pixels: 0.7, shadow: 0, particles: 400 },
  { pixels: 0.6, shadow: 0, particles: 250 },
];
// Drawn from the start on a device nothing is known of yet: a full HD screen
const FIRST_PIXELS = 2_100_000;
const SMOOTH = 1 / 60;
// Seconds. A gap is a hidden tab or a level being built, and says nothing about the device
const GAP = 0.25;
const WINDOW = 1;
const SETTLE = 0.6;
const PATIENCE = 5;
// Shares of the goal's frame time
const SLOW = 1.2, VERY_SLOW = 1.8, FINE = 1.08;
// Climbs that ended in a slide back down before it stops trying
const TRIES = 2;
// If this many levels down is no faster, the browser is holding frames back and quality is not to blame
const HOPELESS = 4, HELPED = 0.92;

const times = new Float32Array(300);
let level = -1, best = 0;
let count = 0, total = 0, settle = SETTLE;
let goal = SMOOTH, calm = 0, patience = PATIENCE, climbed = false, failed = 0;
let from = 0, before = 0;

// Real pixels drawn per CSS pixel
export function ratio() {
  const real = devicePixelRatio || 1;
  const pretty = LEVELS.filter(l => l.shadow === LEVELS[0].shadow);
  // Levels that would draw every real pixel all look the same, so the last of them is the best
  best = Math.max(pretty.filter(l => l.pixels >= real).length - 1, 0);
  if (level < 0) {
    const light = pretty.findIndex(l => innerWidth * innerHeight * Math.min(l.pixels, real) ** 2 <= FIRST_PIXELS);
    level = light < 0 ? pretty.length - 1 : light;
    apply();
  }
  level = Math.max(level, best);
  return Math.min(LEVELS[level].pixels, real);
}

// Called every frame with its length in seconds. True when `ratio` has changed and the canvas needs fitting again
export function measure(dt) {
  if (dt > GAP || document.hidden) {
    rest(SETTLE);
    return false;
  }
  settle -= dt;
  if (settle > 0) return false;
  times[count++] = dt;
  total += dt;
  if (total < WINDOW && count < times.length) return false;
  const frame = typical();
  const long = total;
  rest(0);
  return judge(frame, long);
}

// The mean without the slowest tenth, so a hitch does not pass for a slow device
function typical() {
  const sorted = times.subarray(0, count).sort();
  const kept = Math.ceil(count * 0.9);
  let sum = 0;
  for (let i = 0; i < kept; i++) sum += sorted[i];
  return sum / kept;
}

function judge(frame, long) {
  if (frame < goal * 0.8) goal = Math.max(SMOOTH, frame);
  if (frame > goal * SLOW) {
    calm = 0;
    if (climbed) {
      climbed = false;
      failed++;
      patience *= 6;
      return move(level + 1);
    }
    if (!before) [from, before] = [level, frame];
    const bottom = level === LEVELS.length - 1;
    if ((bottom || level - from >= HOPELESS) && frame > before * HELPED) {
      goal = frame;
      return move(from);
    }
    return !bottom && move(level + (frame > goal * VERY_SLOW ? 2 : 1));
  }
  before = 0;
  calm = frame < goal * FINE ? calm + long : 0;
  if (calm > PATIENCE) climbed = false;
  if (calm < patience || level <= best || failed >= TRIES) return false;
  climbed = true;
  return move(level - 1);
}

function move(to) {
  const old = ratio();
  level = Math.min(Math.max(to, best), LEVELS.length - 1);
  calm = 0;
  apply();
  rest(SETTLE);
  return ratio() !== old;
}

function rest(seconds) {
  count = total = 0;
  settle = seconds;
}

function apply() {
  app.quality(LEVELS[level].shadow, LEVELS[level].particles);
}
