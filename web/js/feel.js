import { play } from './audio.js';

// Lengths are in design pixels, a tenth of a rem each
const GROW = 14;
const TIGHT_GROW = 4;
const GROW_RANGE = [0.02, 0.14];
const WIGGLE = 2.5;
const WIDE = 260;
const SLIDE = 16;
const PRESS_WIDEN = 0.03;
const PRESS_FLATTEN = 0.06;
const KICK_TALL = 0.16;
const KICK_WIDE = -0.09;
const KICK_TURN = 1.5;
const SWELL = 0.2;
const STAGGER = 0.04;
const POP_FROM = 0.6;
const WIDE_POP_FROM = 0.9;
const POP_DROP = 16;
const POP_FADE = 0.06;
const SHAKE = 7;

const HOVER = [5.5, 0.45];
const WIGGLES = [4.5, 0.3];
const PRESS = [16, 0.8];
const RELEASE = [9, 0.5];
const KICKS = [5, 0.32];
const SLIDES = [6, 0.6];
const ENTER = [2.6, 0.72];
const POP = [5.5, 0.5];

const CONTROL = '.btn, .switch, .slider, .feel';
const ENTRANCES = ['in-left', 'in-right', 'in-top', 'in-bottom', 'in-pop'];
const CRITICAL = 0.999;

export const calm = matchMedia('(prefers-reduced-motion: reduce)');
export const clamp = (value, low, high) => Math.min(high, Math.max(low, value));

export class Spring {
  constructor([frequency, damping], value = 0) {
    this.tune = [frequency, damping];
    this.value = value;
    this.velocity = 0;
  }

  // Solved exactly, so the bounce is the same at any frame rate
  step(target, dt, [frequency, damping] = this.tune) {
    const omega = 2 * Math.PI * frequency, zeta = Math.min(damping, 1), decay = Math.exp(-zeta * omega * dt);
    let cos = 1, sin = dt;
    if (zeta < CRITICAL) {
      const damped = omega * Math.sqrt(1 - zeta * zeta);
      cos = Math.cos(damped * dt);
      sin = Math.sin(damped * dt) / damped;
    }
    const offset = this.value - target;
    this.value = target + decay * ((cos + zeta * omega * sin) * offset + sin * this.velocity);
    this.velocity = decay * (-omega * omega * sin * offset + (cos - zeta * omega * sin) * this.velocity);
    return this.value;
  }

  // Sized by how far the swing peaks from rest, not by the speed it adds
  kick(peak, [frequency, damping] = this.tune) {
    const omega = 2 * Math.PI * frequency, zeta = Math.min(damping, 1);
    this.velocity += peak * omega * (zeta < CRITICAL ? Math.exp(zeta * Math.acos(zeta) / Math.sqrt(1 - zeta * zeta)) : Math.E);
  }

  set(value) {
    this.value = value;
    this.velocity = 0;
  }

  rests(target, near) {
    return Math.abs(this.value - target) < near && Math.abs(this.velocity) < near * 10;
  }
}

const awake = new Set();

// `step` gets seconds every frame until it returns true
export function wake(step) {
  awake.add(step);
}

export function tick(dt) {
  // What a step wakes waits for the next frame
  let left = awake.size;
  for (const step of awake) {
    if (!left--) break;
    if (step(dt)) awake.delete(step);
  }
}

let unit = 1;
// Elements that rest away from their place
const slidden = new Set();
const measure = () => {
  unit = parseFloat(getComputedStyle(document.documentElement).fontSize) / 10;
  for (const m of slidden) wake(m.step);
};
measure();
addEventListener('resize', measure);

// Real pixels in a design pixel
export const px = () => unit;

const motions = new WeakMap();
let hovered = null, outer = null, pressed = null, slid = null;

class Motion {
  constructor(element) {
    this.element = element;
    this.knob = element.classList.contains('knob');
    this.tight = element.matches('.tight, .switch');
    this.still = element.closest('.calm') !== null;
    this.grow = new Spring(HOVER);
    this.press = new Spring(PRESS);
    this.tall = new Spring(KICKS);
    this.wide = new Spring(KICKS);
    this.angle = new Spring(WIGGLES);
    this.slide = new Spring(SLIDES);
    this.shake = new Spring(WIGGLES);
    this.x = new Spring(ENTER);
    this.y = new Spring(ENTER);
    this.size = new Spring(POP);
    this.growTo = 0;
    this.pressTo = 0;
    this.slideTo = 0;
    this.enter = null;
    this.step = dt => this.advance(dt);
  }

  width() {
    return this.element.offsetWidth / unit;
  }

  hover(on) {
    this.growTo = !on || this.still ? 0 : clamp((this.tight ? TIGHT_GROW : GROW) / (this.width() || Infinity), ...GROW_RANGE);
    wake(this.step);
  }

  advance(dt) {
    this.grow.step(this.knob && this.pressTo ? SWELL : this.growTo, dt);
    this.press.step(this.knob ? 0 : this.pressTo, dt, this.pressTo ? PRESS : RELEASE);
    for (const spring of [this.tall, this.wide, this.angle, this.shake]) spring.step(0, dt);
    this.slide.step(this.slideTo, dt);
    const opacity = this.enter ? this.stepEnter(dt) : 1;

    const press = clamp(this.press.value, 0, 1), grow = 1 + this.grow.value, size = 1 + this.size.value;
    const across = (grow * (1 + (this.tight ? 0 : PRESS_WIDEN * press)) + this.wide.value) * size;
    const down = (grow * (1 - PRESS_FLATTEN * press) + this.tall.value) * size;
    const x = (this.slide.value + this.shake.value) * unit + this.x.value;
    const y = this.y.value;
    const { style } = this.element;
    style.transform = `translate(${x.toFixed(2)}px, ${y.toFixed(2)}px) rotate(${this.angle.value.toFixed(3)}deg) scale(${across.toFixed(4)}, ${down.toFixed(4)})`;
    style.setProperty('--press', press.toFixed(3));
    style.opacity = opacity < 1 ? opacity : '';

    if (!this.element.isConnected) return true;
    const near = 0.001;
    const rests = !this.enter && this.press.rests(this.pressTo, near) && this.grow.rests(this.knob && this.pressTo ? SWELL : this.growTo, near)
      && this.tall.rests(0, near) && this.wide.rests(0, near) && this.angle.rests(0, 0.02) && this.slide.rests(this.slideTo, 0.05)
      && this.shake.rests(0, 0.05);
    if (rests && !this.growTo && !this.pressTo && !this.slideTo) {
      style.transform = '';
      style.removeProperty('--press');
    }
    return rests;
  }

  stepEnter(dt) {
    const { enter } = this;
    if ((enter.delay -= dt) > 0) return 0;
    if (!enter.measured) {
      enter.measured = true;
      const box = this.element.getBoundingClientRect();
      if (enter.from === 'in-left') this.x.set(-box.right);
      if (enter.from === 'in-right') this.x.set(innerWidth - box.left);
      if (enter.from === 'in-top') this.y.set(-box.bottom);
      if (enter.from === 'in-bottom') this.y.set(innerHeight - box.top);
      if (enter.from === 'in-pop') {
        this.size.set((box.width / unit > WIDE ? WIDE_POP_FROM : POP_FROM) - 1);
        this.y.set(POP_DROP * unit);
      }
    }
    const spring = enter.from === 'in-pop' ? POP : ENTER;
    this.x.step(0, dt, spring);
    this.y.step(0, dt, spring);
    this.size.step(0, dt, spring);
    enter.fade = Math.min(1, enter.fade + dt / POP_FADE);
    const { fade } = enter;
    if (this.x.rests(0, 0.05) && this.y.rests(0, 0.05) && this.size.rests(0, 0.001)) {
      this.enter = null;
      for (const s of [this.x, this.y, this.size]) s.set(0);
    }
    return enter.from === 'in-pop' ? fade : 1;
  }
}

function motion(element) {
  if (!motions.has(element)) motions.set(element, new Motion(element));
  return motions.get(element);
}

export function kick(element, strength = 1) {
  if (calm.matches) return;
  const m = motion(element);
  m.tall.kick(KICK_TALL * strength);
  m.wide.kick(KICK_WIDE * strength);
  wake(m.step);
}

// A shake of the head: no
export function refuse(element) {
  const m = motion(element);
  m.shake.kick(SHAKE);
  wake(m.step);
}

// Springs to `x` design pixels from its place and stays there. An element not yet on screen starts there
export function slide(element, x) {
  const m = motion(element);
  m.slideTo = x;
  slidden[x ? 'add' : 'delete'](m);
  if (!element.offsetWidth) m.slide.set(x);
  wake(m.step);
}

export function enter(element, from = 'in-pop', delay = 0) {
  if (calm.matches) return;
  const m = motion(element);
  for (const s of [m.x, m.y, m.size]) s.set(0);
  m.enter = { from, delay, fade: 0, measured: false };
  element.style.opacity = 0;
  wake(m.step);
}

// Everything under `layer` with an entrance class comes in one after the other
export function enterAll(layer, wait = 0) {
  let count = 0;
  for (const element of layer.querySelectorAll(ENTRANCES.map(name => '.' + name).join())) {
    if (!element.offsetWidth) continue;
    enter(element, ENTRANCES.find(name => element.classList.contains(name)), wait + count++ * STAGGER);
  }
}

const usable = control => control && !control.disabled && !control.closest('[inert]') ? control : null;
const moved = control => control.matches('.slider') ? control.querySelector('.knob') : control;

function hover(control, x, quiet) {
  if (control === hovered) return;
  const was = [hovered, outer];
  const under = usable(control?.parentElement?.closest(CONTROL));
  for (const old of was) if (old && old !== control && old !== under) motion(moved(old)).hover(false);
  hovered = control;
  outer = under;
  slideRow(quiet ? null : control);
  if (!control) return;
  if (outer) motion(moved(outer)).hover(true);
  const m = motion(moved(control));
  m.hover(true);
  if (m.still || was.includes(control)) return;
  if (!quiet) play('hover');
  if (m.knob || calm.matches || m.width() > WIDE) return;
  const box = m.element.getBoundingClientRect();
  m.angle.kick(x < box.left + box.width / 2 ? -WIGGLE : WIGGLE);
}

// A hovered row of a .menu-list steps to the right
function slideRow(control) {
  const row = control?.closest('.menu-list > *') ?? null;
  if (row === slid) return;
  if (slid) slide(slid, 0);
  slid = row;
  if (row && !calm.matches) slide(row, SLIDE);
}

function pop(control) {
  const m = motion(moved(control));
  if (m.knob || m.still) return;
  kick(m.element);
  if (!calm.matches && m.width() <= WIDE) m.angle.kick(m.angle.value < 0 ? -KICK_TURN : KICK_TURN);
}

function release(event) {
  if (!pressed) return;
  const control = pressed;
  pressed = null;
  const m = motion(moved(control));
  m.pressTo = 0;
  wake(m.step);
  const box = control.getBoundingClientRect();
  const over = event.clientX >= box.left && event.clientX <= box.right && event.clientY >= box.top - 8 && event.clientY <= box.bottom + 8;
  if (event.type === 'pointerup' && over) pop(control);
}

const keyed = on => document.documentElement.classList.toggle('keys', on);

export function attach() {
  addEventListener('pointerover', event => hover(usable(event.target.closest?.(CONTROL)), event.clientX, event.pointerType !== 'mouse'));
  document.documentElement.addEventListener('pointerleave', () => hover(null));
  addEventListener('pointermove', event => { if (event.movementX || event.movementY) keyed(false); });
  addEventListener('pointerdown', event => {
    keyed(false);
    const control = usable(event.target.closest?.(CONTROL));
    if (!control || event.button) return;
    pressed = control;
    const m = motion(moved(control));
    m.pressTo = 1;
    wake(m.step);
  });
  addEventListener('pointerup', release);
  addEventListener('pointercancel', event => {
    release(event);
    hover(null);
  });
  addEventListener('keydown', event => { if (/^(Arrow|Tab|Enter|Space)/.test(event.code)) keyed(true); });
  addEventListener('focusin', event => {
    if (!document.documentElement.classList.contains('keys')) return;
    const control = usable(event.target.closest(CONTROL));
    if (control) hover(control, control.getBoundingClientRect().right);
  });
  // A click with no pointer behind it is a key or a screen reader
  addEventListener('click', event => {
    const control = usable(event.target.closest?.(CONTROL));
    if (control && !event.detail) pop(control);
  });
}
