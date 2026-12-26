import { app, hud, PHASE } from './bridge.js';
import { el, iconButton, star, write } from './dom.js';
import { EVENT, on } from './events.js';
import { Spring, clamp, enter, enterAll, kick } from './feel.js';
import { fly, middle } from './flight.js';
import { push, top } from './flow.js';
import { icon } from './icons.js';
import { keep, save } from './save.js';
import { BLUE, GREEN, ORANGE, RED, YELLOW } from './sticker.js';
import { bonkWords, bonks } from './bonks.js';
import { calls } from './calls.js';
import { wings } from './wings.js';
import { prepare, shout } from './words.js';

const PLACES = ['', 'ST', 'ND', 'RD', 'TH', 'TH', 'TH'];
const FLIP = [2.6, 0.62];
const PLUS_POP = [7, 0.4];
const MOST_FLIGHTS = 12;
const PLUS_HOLD = 0.7;
const FLIGHT = { size: 18, burst: 0.4 };
const STEERED = 0.35;
const FORK_SECONDS = 2.2;
const NUMBERS = { 3: RED, 2: ORANGE, 1: YELLOW };
const NUMBER_SIZE = 120;
const GO_SIZE = 90;
const SPLASH_SIZE = 52;
// Shares of the screen, over the rider's head
const ABOVE = [0.5, 0.26];

export function hudScreen(air) {
  const digit = el('b'), suffix = el('small'), badge = el('div', 'badge', digit, suffix);
  const count = el('span'), plus = el('b', 'plus'), purse = el('div', 'counter world', star(), count, plus);
  const run = el('div', 'run', el('i', 'dot')), done = el('i', 'fill');
  const track = el('div', 'progress in-top', el('div', 'track', done), icon('flag'), run);
  const stop = iconButton('in-top', 'pause', 'Pause', () => push('pause'));
  stop.tabIndex = -1;
  const name = el('div', 'intro', el('div', 'chip', el('b'), el('span')));
  const hint = el('div', 'hint', el('span', 'key', icon('left')), el('div', 'hand', icon('hand')), el('span', 'key right', icon('left')));
  const fork = el('div', 'fork', el('span', 'arrow', icon('left')), el('span', 'arrow right', icon('left')));
  const slot = el('div', 'call'), power = wings(() => live);
  const root = el('section', 'screen', el('div', 'hud-left in-top', badge, purse, power.meter), track, stop, slot, name, hint, fork, power.big);
  root.id = 'hud';
  root.hidden = true;
  document.getElementById('ui').prepend(root);

  const flip = new Spring(FLIP), pop = new Spring(PLUS_POP);
  const say = calls(slot, () => live && !top(), () => hud.airborne > 0 || hud.soar > 0);
  let shown = 0, target = 0, flights = 0, home = null, place = 0, turning = false, along = -1;
  let chain = 0, quiet = 0, steered = 0, forking = 0, live = false;

  const flat = () => { home = null; };
  addEventListener('resize', flat);

  function counted(stars) {
    shown = Math.min(target, shown + stars);
    if (write(count, String(shown))) kick(purse, 0.8);
  }

  on(EVENT.Star, ({ a, b, x, y }) => {
    if (!live || top()) return;
    target = a;
    chain = quiet > 0 ? chain + 1 : 1;
    if (quiet <= 0) pop.set(0.4);
    quiet = PLUS_HOLD;
    write(plus, '+' + chain);
    pop.kick(0.25);
    say.combo(b);
    if (flights >= MOST_FLIGHTS) return counted(1);
    home ??= middle(purse.firstChild);
    flights++;
    fly(air, { x: x * innerWidth, y: y * innerHeight }, home, () => {
      flights--;
      counted(1);
    }, FLIGHT);
  });
  on(EVENT.Count, ({ a }) => {
    if (live) shout(air, String(a), { at: ABOVE, size: NUMBER_SIZE, paint: NUMBERS[a], hold: 0.55, rise: 0 });
  });
  on(EVENT.Go, () => {
    if (!live) return;
    shout(air, 'GO!', { at: ABOVE, size: GO_SIZE, paint: GREEN, hold: 0.4 });
    name.classList.add('gone');
  });
  on(EVENT.Fork, () => {
    if (!live) return;
    forking = FORK_SECONDS;
    fork.hidden = false;
    enter(fork);
  });
  on(EVENT.Path, () => { forking = Math.min(forking, 0.1); });
  bonks(air, () => live && !top());
  on(EVENT.Splash, () => { if (live) shout(air, 'SPLASH!', { at: ABOVE, size: SPLASH_SIZE, paint: BLUE }); });

  function drawPlace(now) {
    place = now;
    badge.dataset.place = now;
    digit.textContent = now;
    suffix.textContent = PLACES[now];
  }

  function stepPlace(dt) {
    const now = clamp(hud.place, 1, 6);
    if (now !== place && !turning) {
      turning = true;
      flip.set(0);
    }
    if (!turning) return;
    flip.step(1, dt);
    if (flip.value > 0.5 && place !== now) drawPlace(now);
    const rest = place === now && flip.rests(1, 0.004);
    badge.style.transform = rest ? '' : `perspective(40rem) rotateX(${((flip.value > 0.5 ? flip.value - 1 : flip.value) * 180).toFixed(1)}deg) scale(${(1 + 0.25 * Math.sin(clamp(flip.value, 0, 1) * Math.PI)).toFixed(3)})`;
    if (rest) turning = false;
  }

  function stepPlus(dt) {
    if (quiet <= 0) return;
    quiet -= dt;
    if (quiet <= 0) {
      plus.style.opacity = 0;
      return;
    }
    pop.step(1, dt);
    plus.style.opacity = clamp(quiet / 0.15, 0, 1);
    plus.style.transform = `scale(${pop.value.toFixed(3)})`;
  }

  return {
    open(level) {
      root.hidden = false;
      live = true;
      shown = target = flights = quiet = steered = forking = 0;
      turning = false;
      along = -1;
      home = null;
      plus.style.opacity = 0;
      fork.hidden = true;
      write(count, '0');
      drawPlace(clamp(hud.place, 1, 6));
      name.classList.remove('gone');
      const [number, theme] = name.firstChild.children;
      number.textContent = `LEVEL ${level}`;
      theme.textContent = app.theme();
      hint.hidden = save.steered;
      hint.classList.remove('gone');
      prepare([...Object.entries(NUMBERS).map(([text, paint]) => [text, NUMBER_SIZE, paint]), ['GO!', GO_SIZE, GREEN], ['SPLASH!', SPLASH_SIZE, BLUE], ...say.words, ...bonkWords]);
      say.reset();
      power.reset();
      enterAll(root);
    },
    close() {
      live = false;
      root.hidden = true;
    },
    step(dt) {
      if (!live || top()) return;
      const share = Math.round(hud.progress * 400) / 4;
      if (share !== along) {
        along = share;
        run.style.transform = `translateX(${share}%)`;
        done.style.transform = `translateX(${share - 100}%)`;
      }
      stepPlace(dt);
      stepPlus(dt);
      power.step(dt);
      say.step(dt);
      if (forking > 0 && (forking -= dt) <= 0) fork.hidden = true;
      if (save.steered || hud.phase !== PHASE.Run) return;
      if (Math.abs(hud.steer) > 0.2) steered += dt;
      if (steered < STEERED) return;
      save.steered = true;
      keep();
      hint.classList.add('gone');
    },
  };
}
