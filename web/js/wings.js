import { app, hud } from './bridge.js';
import { button, el } from './dom.js';
import { EVENT, on } from './events.js';
import { Spring, clamp, enter, kick } from './feel.js';
import { top } from './flow.js';
import { icon } from './icons.js';

const KEYS = ['Space', 'Enter', 'ArrowUp'];
const PULSE_SECONDS = 0.85;
const PULSE = 0.55;
const FILL = [3, 0.6];
const LOW = 0.25;

// The stars that earn the wings: a small bar by the star counter, which drains again in the air, and the big button once
// it is full. `live` tells whether a race is on screen
export function wings(live) {
  const fill = el('i'), meter = el('div', 'wings', icon('wing'), el('div', 'track', fill));
  const press = button('soar feel', event => { if (!event.detail) soar(); }, icon('wing'), el('span', '', 'FLY!'), icon('wing'));
  press.tabIndex = -1;
  press.setAttribute('aria-label', 'Fly');
  const big = el('div', 'ready', press);
  const level = new Spring(FILL);
  let drawn = '', beat = 0;

  const ready = () => live() && !top() && !big.hidden && !big.classList.contains('gone');

  function soar() {
    if (ready()) app.soar();
  }

  // Not on the click, which a second finger never makes
  press.addEventListener('pointerdown', event => {
    if (!event.button) soar();
  });
  addEventListener('keydown', event => {
    if (!KEYS.includes(event.code) || event.repeat || !ready()) return;
    event.preventDefault();
    soar();
  });

  on(EVENT.Wings, () => {
    if (!live()) return;
    big.classList.remove('gone');
    big.hidden = false;
    beat = PULSE_SECONDS;
    enter(press);
    kick(meter, 1);
  });
  on(EVENT.Soar, () => { if (live()) big.classList.add('gone'); });

  return {
    meter,
    big,
    reset() {
      meter.hidden = big.hidden = true;
      level.set(0);
      drawn = '';
    },
    step(dt) {
      const share = hud.soar || hud.wings;
      if (meter.hidden !== !share) {
        meter.hidden = !share;
        if (share) enter(meter);
      }
      if (!big.hidden && !hud.wings) big.classList.add('gone');
      if (!share) return;
      level.step(share, dt);
      const now = `translateX(${(clamp(level.value, 0, 1) * 100 - 100).toFixed(1)}%)`;
      if (now !== drawn) fill.style.transform = drawn = now;
      meter.classList.toggle('low', hud.soar > 0 && hud.soar < LOW);
      if (ready() && (beat -= dt) <= 0) {
        beat = PULSE_SECONDS;
        kick(press, PULSE);
      }
    },
  };
}
