import { play, volumes } from './audio.js';
import { app } from './bridge.js';
import { button, el } from './dom.js';
import { calm, clamp, kick, slide } from './feel.js';
import { icon } from './icons.js';
import { pop } from './flow.js';
import { KINDS } from './maths.js';
import { forget, keep, save } from './save.js';

const STEP = 0.1;
const KNOB = 28;
const ARMED = 4000;

function slider(label, value, changed) {
  const fill = el('i', 'fill'), knob = el('i', 'knob');
  const root = el('div', 'slider', el('div', 'track', fill), knob);
  root.tabIndex = 0;
  root.setAttribute('role', 'slider');
  root.setAttribute('aria-label', label);
  root.setAttribute('aria-valuemin', 0);
  root.setAttribute('aria-valuemax', 100);
  let ticked = 0;
  const set = (to, quiet) => {
    value = clamp(to, 0, 1);
    knob.style.left = value * 100 + '%';
    fill.style.transform = `translateX(${(value - 1) * 100}%)`;
    root.setAttribute('aria-valuenow', Math.round(value * 100));
    if (quiet) return;
    changed(value);
    if (Math.abs(value - ticked) < STEP / 2 && value > 0 && value < 1) return;
    ticked = value;
    play('tick', { pitch: 0.8 + value * 0.6 });
  };
  const at = event => {
    const box = root.getBoundingClientRect();
    set((event.clientX - box.left) / box.width);
  };
  root.addEventListener('pointerdown', event => {
    root.setPointerCapture(event.pointerId);
    at(event);
  });
  root.addEventListener('pointermove', event => { if (root.hasPointerCapture(event.pointerId)) at(event); });
  root.addEventListener('pointerup', keep);
  root.addEventListener('keydown', event => {
    const way = { ArrowLeft: -STEP, ArrowRight: STEP }[event.code];
    if (!way) return;
    set(Math.round((value + way) / STEP) * STEP);
    keep();
  });
  set(value, true);
  return root;
}

function toggle(label, on, changed) {
  const knob = el('i'), root = el('button', 'switch', knob);
  root.type = 'button';
  root.setAttribute('role', 'switch');
  root.setAttribute('aria-label', label);
  const draw = () => {
    root.setAttribute('aria-checked', on);
    slide(knob, on ? KNOB : 0);
  };
  root.addEventListener('click', () => {
    on = !on;
    draw();
    play('click', { pitch: on ? 1.15 : 0.9 });
    changed(on);
    keep();
  });
  draw();
  return root;
}

function row(name, label, control) {
  return el('div', 'setting', icon(name), el('span', 'label', label), control);
}

export function settings(onForget) {
  const heard = () => volumes(save.music, save.sounds);
  const kinds = KINDS.map(kind => button('kind', () => {
    save.maths = kind;
    keep();
    play('click');
    pick();
  }, kind.toUpperCase()));
  const pick = () => kinds.forEach((b, i) => {
    b.classList.toggle('selected', KINDS[i] === save.maths);
    b.setAttribute('aria-pressed', KINDS[i] === save.maths);
  });

  let armed = 0;
  const words = el('span', '', 'RESET PROGRESS');
  const disarm = () => {
    clearTimeout(armed);
    armed = 0;
    reset.classList.remove('armed');
    words.textContent = 'RESET PROGRESS';
  };
  const reset = button('quit reset', () => {
    if (!armed) {
      play('refused');
      reset.classList.add('armed');
      words.textContent = 'SURE? ALL STARS GO!';
      kick(reset);
      armed = setTimeout(disarm, ARMED);
      return;
    }
    play('pop');
    disarm();
    forget();
    onForget();
  }, icon('trash'), words);
  const back = button('primary back', () => { play('click'); pop(); }, 'DONE');
  back.dataset.main = '';

  const shake = row('shake', 'SCREEN SHAKE', toggle('Screen shake', save.shake, on => {
    save.shake = on;
    app.shake(on && !calm.matches);
  }));
  const root = el('section', 'screen wash middle',
    el('div', 'panel sheet snowy in-bottom',
      el('h2', 'title', 'SETTINGS'),
      row('music', 'MUSIC', slider('Music', save.music, value => { save.music = value; heard(); })),
      row('sounds', 'SOUNDS', slider('Sounds', save.sounds, value => { save.sounds = value; heard(); })),
      row('maths', 'MATHS', el('div', 'kinds', ...kinds)),
      shake,
      el('div', 'foot', reset, back),
      el('p', 'credit', 'Menu music: Deck the Halls B by Kevin MacLeod (incompetech.com), CC BY 4.0')));
  return { root, open: pick, close: disarm, back: pop };
}
