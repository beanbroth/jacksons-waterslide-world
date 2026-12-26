import { app, hud, PHASE } from './bridge.js';
import { EVENT, on } from './events.js';
import { duck, flow, load, muffle, music as turnTo, play } from './mixer.js';

export { play, volumes } from './mixer.js';

const FAST = 30;
const REFRESH = 50;
const MUFFLE_AFTER = 200;
const WOAH_AFTER = 700;
const PLACE_REST = 600;
const NEAR_END = 0.85;
// Milliseconds from one beat of the wings to the next, as BEAT in src/character/wings.rs
const BEAT = 1000 / 2.7;
// Steps up a major pentatonic scale, in semitones
const SCALE = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21].map(step => 2 ** (step / 12));
// The steps of it that run up when a whole row of stars is caught
const CHIME = [3, 5, 7, 9];
// Swishes on the way up a loop, one after the other in seconds, and how much higher the last one is
const SWISHES = 6;
const SWISH_APART = 0.22;
const SWISH_RISE = 0.9;
// Coming down on the giant trampoline and the throw off it: pitch and volume of the spring
const SPRINGS = [[0.95, 0.9], [1.4, 1]];
const OTHERS = 0.3;
// What each PropKind in src/course/mod.rs sounds like, as sound and pitch
const SMASHES = [
  [['wood', 1]],
  [['ball', 1]],
  [['squeak', 1], ['plastic', 1.1]],
  [['boing', 1]],
  [['pins', 1]],
  [['wood', 0.75], ['plastic', 0.7]],
  [['balloon', 1]],
  [['present', 1]],
  [['plastic', 0.9]],
  [['plastic', 0.6], ['wood', 0.6]],
  [['wood', 1.4], ['pop', 0.8]],
  [['bump', 1.2]],
  [['bump', 1.4]],
  [['squeak', 0.7]],
  [['wood', 0.8], ['pins', 0.8]],
  [['pins', 0.7]],
  [['splash', 1.1], ['pins', 0.6]],
  [['pins', 1.5]],
  [['wood', 1.7]],
  [['pop', 0.6], ['bump', 0.9]],
  [['wood', 1.5]],
  [['pop', 0.7]],
  [['pop', 1.3], ['wood', 1.6]],
  [['pins', 0.8]],
  [['ball', 0.6], ['wood', 0.7]],
  [['boing', 1.2]],
  [['pins', 1.2], ['wood', 1.1]],
  [['bump', 0.7], ['pop', 0.6]],
  [['dodge', 1.2], ['pop', 0.8]],
  [['wood', 1.2]],
];
// What each BumpKind in src/course/hole.rs sounds like, as sound and pitch
const BONKS = [
  [['bump', 0.85]],
  [['wood', 0.75]],
  [['boing', 1.15]],
  [['boing', 0.85]],
  [['plastic', 0.8]],
  [['pins', 0.6]],
  [['wood', 1.1]],
  [['plastic', 0.55], ['wood', 0.6]],
];
const HURT = 0.25;

let racing = false, frames = 0, refreshed = 0;
let clock = 0, aloft = 0, muffled = false, woahed = false, fell = false, dry = false;
let place = 0, placed = 0, flapped = 0, wonders = 0;

// Only every other wonder gets a voice
function woah(how) {
  if (wonders++ % 2 === 0) play('woah', how);
}

export function music(name) {
  racing = name === 'race';
  turnTo(name);
}

on(EVENT.Count, () => {
  if (!racing) music('race');
  place = 0;
  play('count');
});
on(EVENT.Go, () => play('go'));
on(EVENT.Star, ({ b, x }) => {
  const step = b > SCALE.length ? SCALE.length - 1 - b % 2 : Math.max(b - 1, 0);
  play('star', { pitch: SCALE[step], volume: 1 - step * 0.04, x });
});
on(EVENT.Bump, ({ a, x }) => play('bump', { volume: 0.5 + a * 0.5, pitch: 1.1 - a * 0.2, x }));
on(EVENT.Dodge, ({ a, x }) => play('dodge', { pitch: 1 + Math.min(a, 6) * 0.06, x }));
on(EVENT.Boost, ({ x }) => play('boost', { x }));
on(EVENT.Fly, ({ a, x }) => play('fly', { volume: 0.6 + 0.4 * Math.min(a / FAST, 1), x }));
on(EVENT.Rim, ({ x }) => {
  play('fly', { volume: 0.7, pitch: 1.2, x });
  play('dodge', { x });
});
on(EVENT.Wings, () => {
  play('present');
  play('buy', { volume: 0.7, pitch: 1.2 });
});
on(EVENT.Soar, ({ x }) => {
  play('boost', { pitch: 0.85, x });
  woah({ wait: 0.15 });
  play('cheer', { volume: 0.5, wait: 0.3 });
});
on(EVENT.Row, ({ x }) => {
  CHIME.forEach((step, i) => play('star', { pitch: SCALE[step], volume: 0.9, wait: 0.06 + i * 0.07, x }));
  play('boost', { volume: 0.35, pitch: 1.3, x });
});
on(EVENT.Loop, ({ x }) => {
  play('fly', { pitch: 0.75, x });
  for (let i = 0; i < SWISHES; i++) {
    const up = i / (SWISHES - 1);
    play('dodge', { volume: 0.35 + 0.4 * up, pitch: 0.6 + SWISH_RISE * up, wait: 0.4 + i * SWISH_APART });
  }
  woah({ pitch: 1.1, wait: 1.5 });
  play('fly', { volume: 0.8, pitch: 1.15, wait: 2.1 });
});
on(EVENT.Bounce, ({ a, c, x }) => {
  const [pitch, volume] = SPRINGS[a] ?? SPRINGS[0];
  play('boing', { pitch, volume: c ? volume * OTHERS : volume, x });
  if (c) return;
  if (a < 1) return play('ball', { pitch: 0.7, volume: 0.7, x });
  play('fly', { pitch: 0.85, x });
  woah({ wait: 0.15 });
});
on(EVENT.Land, ({ a, x }) => play(a < 0.3 ? 'splash' : 'land', { volume: 0.5 + a * 0.5, x }));
on(EVENT.Smash, ({ a, b, x }) => {
  for (const [name, pitch] of SMASHES[a] ?? []) play(name, { volume: 0.6 + b * 0.4, pitch, x });
});
on(EVENT.Place, ({ a }) => {
  const now = performance.now();
  if (place && hud.time > 1 && now - placed > PLACE_REST) {
    play(a < place ? 'ahead' : 'behind');
    placed = now;
  }
  place = a;
});
on(EVENT.Splash, ({ a, x }) => {
  if (a < 0.4) return play('splash', { x });
  play('plunge', { volume: 0.6 + a * 0.4, x });
  play('cheer', { wait: 0.5 });
});
on(EVENT.Finish, ({ a }) => {
  duck(0.2, 3);
  play('fanfare');
  play('cheer', { wait: 0.6, volume: a <= 3 ? 1 : 0.6 });
});
on(EVENT.Ouch, ({ a, b, c, x }) => {
  const volume = (0.5 + a * 0.5) * (c ? 0.45 : 1);
  for (const [name, pitch] of BONKS[b] ?? BONKS[0]) play(name, { volume, pitch, x });
  if (a > HURT) play('ouch', { volume, x, wait: 0.05 });
});
on(EVENT.Thud, ({ a, c, x }) => {
  const volume = (0.6 + a * 0.4) * (c ? 0.4 : 1);
  play('bump', { volume, pitch: 0.6, x });
  play('groan', { volume, x, wait: 0.5 });
  if (c) return;
  play('land', { volume, pitch: 0.7, x });
  play('birds', { wait: 0.8 });
  play('birds', { wait: 2.1 });
  play('cheer', { wait: 1.6, volume: 0.6 });
});
on(EVENT.Poke, ({ x }) => play('squeak', { x }));

function follow(now) {
  const paused = hud.phase === PHASE.Run && hud.time === clock;
  clock = hud.time;
  const live = racing && !paused;
  const flying = live && hud.airborne > 0, soaring = live && hud.soar > 0;
  if (soaring && now - flapped > BEAT) {
    flapped = now;
    play('dodge', { volume: 0.8, pitch: 0.55 });
  }
  if (!flying) {
    aloft = now;
    woahed = false;
  }
  if (flying && !woahed && now - aloft > WOAH_AFTER) {
    woah();
    woahed = true;
  }
  const falling = live && hud.phase === PHASE.Fall;
  if (falling && !fell) {
    play('whistle');
    woah({ pitch: 0.9, wait: 0.2 });
  }
  fell = falling;
  if (hud.phase !== PHASE.Done) dry = falling || hud.phase === PHASE.Ground;
  const muffling = flying && now - aloft > MUFFLE_AFTER;
  if (muffling !== muffled) muffle(muffled = muffling);

  const pace = Math.min(hud.speed / FAST, 1);
  const rush = live && !dry ? (flying || soaring ? 0.12 : 0.18 + 0.5 * pace * pace) : 0;
  flow('water', rush, 0.8 + 0.45 * pace, flying ? 400 : 700 + 9000 * pace, hud.steer * 0.25);
  const gale = live ? (soaring ? 0.7 : flying ? 0.35 + 0.25 * pace : 0.3 * Math.max(0, pace * 2.5 - 1.5)) : 0;
  flow('wind', gale, 0.8 + 0.6 * pace, 9000, 0);
  const swimming = hud.phase === PHASE.Pool || hud.phase === PHASE.Done;
  const deep = hud.phase === PHASE.Fall || hud.phase === PHASE.Ground;
  const near = swimming ? 1 : Math.max(0, (hud.progress - NEAR_END) / (1 - NEAR_END));
  flow('crowd', live ? near * near * (swimming ? 0.45 : deep ? 0.15 : 0.3) : 0, 1, 800 + 11000 * near, 0);
}

requestAnimationFrame(function listen(now) {
  requestAnimationFrame(listen);
  if (app && ++frames === 2) load();
  if (now - refreshed < REFRESH) return;
  refreshed = now;
  follow(now);
});
