import { app, hud, PHASE } from './bridge.js';
import { button, el, iconButton, star, write } from './dom.js';
import { EVENT, on } from './events.js';
import { Spring, calm, clamp, enter, enterAll, kick, px } from './feel.js';
import { fly, middle } from './flight.js';
import { push, top } from './flow.js';
import { icon } from './icons.js';
import { keep, save } from './save.js';
import { BLUE, GREEN, ORANGE, RED, YELLOW } from './sticker.js';
import { streaks } from './streaks.js';
import { calls } from './calls.js';
import { prepare, shout } from './words.js';

const PLACES = ['', 'ST', 'ND', 'RD', 'TH', 'TH', 'TH'];
const FLIP = [2.6, 0.62];
const FOLLOW = [5, 0.8];
const PLUS_POP = [7, 0.4];
const MOST_FLIGHTS = 12;
const PLUS_HOLD = 0.7;
// Metres a second at which streaks begin and are all out
const FAST = [29, 38];
const BOOST_SECONDS = 1.1;
const STEERED = 0.35;
const FORK_SECONDS = 2.2;
const NUMBERS = { 3: RED, 2: ORANGE, 1: YELLOW };
const NUMBER_SIZE = 170;
const GO_SIZE = 150;

export function hudScreen(air) {
  const digit = el('b'), suffix = el('small'), badge = el('div', 'badge', digit, suffix);
  const count = el('span'), purse = el('div', 'counter world', star(), count);
  const run = el('div', 'run', el('i', 'dot')), done = el('i', 'fill');
  const track = el('div', 'progress in-top', el('div', 'track', done), icon('flag'), run);
  const plus = el('div', 'plus world big');
  const stop = iconButton('in-top', 'pause', 'Pause', () => push('pause'));
  stop.tabIndex = -1;
  const name = el('div', 'intro', el('div', 'world title'), el('div', 'world big'));
  const hint = el('div', 'hint', el('span', 'key', icon('left')), el('div', 'hand', icon('hand')), el('span', 'key right', icon('left')));
  const fork = el('div', 'fork', el('span', 'arrow', icon('left')), el('span', 'world big', 'PICK A PATH!'), el('span', 'arrow right', icon('left')));
  const lines = streaks();
  const root = el('section', 'screen', lines.root, el('div', 'hud-left in-top', badge, purse), track, stop, name, hint, fork, plus);
  root.id = 'hud';
  root.hidden = true;
  document.getElementById('ui').prepend(root);

  const flip = new Spring(FLIP), pop = new Spring(PLUS_POP), plusX = new Spring(FOLLOW), plusY = new Spring(FOLLOW);
  const say = calls(air, () => live && !top());
  let shown = 0, target = 0, flights = 0, home = null, place = 0, turning = false, along = -1;
  let chain = 0, quiet = 0, boost = 0, steered = 0, forking = 0, live = false;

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
    if (quiet <= 0) {
      plusX.set(x * innerWidth);
      plusY.set(y * innerHeight - 50 * px());
      pop.set(0.4);
    }
    quiet = PLUS_HOLD;
    plus.at = [x * innerWidth, y * innerHeight - 50 * px()];
    write(plus, '+' + chain);
    pop.kick(0.25);
    say.combo(b);
    if (flights >= MOST_FLIGHTS) return counted(1);
    home ??= middle(purse.firstChild);
    flights++;
    fly(air, { x: x * innerWidth, y: y * innerHeight }, home, () => {
      flights--;
      counted(1);
    });
  });
  on(EVENT.Count, ({ a }) => {
    if (live) shout(air, String(a), { x: 0.5, y: 0.42, size: NUMBER_SIZE, paint: NUMBERS[a], hold: 0.55, rise: 0 });
  });
  on(EVENT.Go, () => {
    if (!live) return;
    shout(air, 'GO!', { x: 0.5, y: 0.42, size: GO_SIZE, paint: GREEN, hold: 0.7, rise: 120 });
    name.classList.add('gone');
  });
  on(EVENT.Boost, () => { boost = BOOST_SECONDS; });
  on(EVENT.Fork, () => {
    if (!live) return;
    forking = FORK_SECONDS;
    fork.hidden = false;
    enter(fork);
  });
  on(EVENT.Path, () => { forking = Math.min(forking, 0.1); });
  on(EVENT.Splash, () => { if (live) shout(air, 'SPLASH!', { x: 0.5, y: 0.34, size: 84, paint: BLUE, hold: 1 }); });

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
    const [x, y] = plus.at;
    plusX.step(x, dt);
    plusY.step(y, dt);
    pop.step(1, dt);
    plus.style.opacity = clamp(quiet / 0.15, 0, 1);
    plus.style.transform = `translate(${plusX.value.toFixed(1)}px, ${plusY.value.toFixed(1)}px) translate(-50%, -50%) scale(${(pop.value * (1 + Math.min(chain, 20) * 0.03)).toFixed(3)})`;
  }

  return {
    open(level) {
      root.hidden = false;
      live = true;
      shown = target = flights = quiet = boost = steered = forking = 0;
      turning = false;
      along = -1;
      home = null;
      plus.style.opacity = 0;
      fork.hidden = true;
      write(count, '0');
      drawPlace(clamp(hud.place, 1, 6));
      name.classList.remove('gone');
      name.firstChild.textContent = `LEVEL ${level}`;
      name.lastChild.textContent = app.theme();
      hint.hidden = save.steered;
      hint.classList.remove('gone');
      prepare([...Object.entries(NUMBERS).map(([text, paint]) => [text, NUMBER_SIZE, paint]), ['GO!', GO_SIZE, GREEN], ...say.words]);
      say.reset();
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
      say.step(dt);
      boost -= dt;
      const running = hud.phase === PHASE.Run;
      const speed = clamp((hud.speed - FAST[0]) / (FAST[1] - FAST[0]), 0, 1);
      lines.step(running ? Math.max(speed, boost > 0 ? 1 : 0) : 0, dt);
      if (forking > 0 && (forking -= dt) <= 0) fork.hidden = true;
      if (save.steered || !running) return;
      if (Math.abs(hud.steer) > 0.2) steered += dt;
      if (steered < STEERED) return;
      save.steered = true;
      keep();
      hint.classList.add('gone');
    },
  };
}
